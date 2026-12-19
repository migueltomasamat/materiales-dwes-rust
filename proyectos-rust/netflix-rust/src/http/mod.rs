use crate::domain::{Clasificacion, Genero, ItemCatalogo, Rol, Usuario};
use crate::storage::{AlmacenMemoria, RepositorioCatalogo};
use minijinja::{Environment, context};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::str::FromStr;
use std::sync::{Arc, OnceLock};
use tracing::{info, warn};

const COOKIE_SESION: &str = "DWES_SID";

#[derive(Debug)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub query: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub cookies: HashMap<String, String>,
    pub body: String,
}

pub struct HttpResponse {
    pub status: u16,
    pub reason: &'static str,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl HttpResponse {
    pub fn html(status: u16, reason: &'static str, body: String) -> Self {
        Self {
            status,
            reason,
            headers: vec![("Content-Type".into(), "text/html; charset=utf-8".into())],
            body,
        }
    }

    pub fn redirect(location: &str) -> Self {
        Self {
            status: 303,
            reason: "See Other",
            headers: vec![("Location".into(), location.into())],
            body: String::new(),
        }
    }

    pub fn con_cookie(mut self, nombre: &str, valor: &str, max_age: i64) -> Self {
        self.headers.push((
            "Set-Cookie".into(),
            format!("{nombre}={valor}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}"),
        ));
        self
    }

    pub fn escribir(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        write!(stream, "HTTP/1.1 {} {}\r\n", self.status, self.reason)?;
        write!(stream, "Content-Length: {}\r\n", self.body.len())?;
        write!(stream, "Connection: close\r\n")?;
        for (k, v) in &self.headers {
            write!(stream, "{k}: {v}\r\n")?;
        }
        write!(stream, "\r\n")?;
        stream.write_all(self.body.as_bytes())
    }
}

pub fn parse_request(stream: &mut TcpStream) -> Option<HttpRequest> {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).ok()? == 0 {
        return None;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let raw_target = parts.next()?.to_string();
    let (path, query_str) = match raw_target.split_once('?') {
        Some((p, q)) => (p.to_string(), q),
        None => (raw_target, ""),
    };

    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).ok()? == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_lowercase(), v.trim().to_string());
        }
    }

    let cookies = headers
        .get("cookie")
        .map(|raw| {
            raw.split(';')
                .filter_map(|par| {
                    let (k, v) = par.trim().split_once('=')?;
                    Some((k.trim().to_string(), v.trim().to_string()))
                })
                .collect()
        })
        .unwrap_or_default();

    let content_len: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
        .min(64 * 1024);

    let mut body_bytes = vec![0u8; content_len];
    if content_len > 0 {
        let _ = reader.read_exact(&mut body_bytes);
    }

    Some(HttpRequest {
        method,
        path,
        query: parse_urlencoded(query_str),
        headers,
        cookies,
        body: String::from_utf8_lossy(&body_bytes).to_string(),
    })
}

pub fn parse_urlencoded(input: &str) -> HashMap<String, String> {
    input
        .split('&')
        .filter(|s| !s.is_empty())
        .filter_map(|par| {
            let (k, v) = par.split_once('=')?;
            Some((decode_pct(k), decode_pct(v)))
        })
        .collect()
}

fn decode_pct(s: &str) -> String {
    let bytes = s.replace('+', " ").into_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex, 16)
        {
            out.push(val);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn manejar_peticion(req: &HttpRequest, almacen: &Arc<AlmacenMemoria>) -> HttpResponse {
    let sid = req.cookies.get(COOKIE_SESION).map(String::as_str);
    let usuario = sid.and_then(|s| almacen.usuario_desde_sesion(s));
    let flash = sid.and_then(|s| almacen.consumir_flash(s));

    info!(method = %req.method, path = %req.path, "peticion_http");

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => {
            let genero = req.query.get("genero").and_then(|g| Genero::from_str(g).ok());
            let q = req.query.get("q").map(String::as_str);
            let items = almacen.listar(genero, q);
            HttpResponse::html(
                200,
                "OK",
                render_catalogo(&items, usuario.as_ref(), flash.as_deref()),
            )
        }
        ("GET", "/login") => {
            HttpResponse::html(200, "OK", render_login(None))
        }
        ("POST", "/login") => {
            let form = parse_urlencoded(&req.body);
            let email = form.get("email").map(String::as_str).unwrap_or("");
            let pass = form.get("password").map(String::as_str).unwrap_or("");
            match almacen.autenticar(email, pass) {
                Ok((_, sesion)) => HttpResponse::redirect("/").con_cookie(COOKIE_SESION, &sesion.id, 7200),
                Err(err) => {
                    warn!(email = %email, "login_fallido");
                    HttpResponse::html(401, "Unauthorized", render_login(Some(&err.to_string())))
                }
            }
        }
        ("POST", "/logout") => {
            if let Some(s) = sid {
                almacen.cerrar_sesion(s);
            }
            HttpResponse::redirect("/").con_cookie(COOKIE_SESION, "", 0)
        }
        ("POST", "/peliculas") => {
            let Some(u) = usuario else {
                return HttpResponse::redirect("/login");
            };
            if u.rol != Rol::Admin {
                return HttpResponse::html(
                    403,
                    "Forbidden",
                    render_mensaje(
                        "Acceso denegado",
                        "Solo el rol Admin puede añadir películas.",
                        Some(&u),
                    ),
                );
            }
            let form = parse_urlencoded(&req.body);
            let genero = form
                .get("genero")
                .and_then(|g| Genero::from_str(g).ok())
                .unwrap_or(Genero::Drama);
            let anio: u16 = form.get("anio").and_then(|v| v.parse().ok()).unwrap_or(0);
            let duracion: u32 = form.get("duracion").and_then(|v| v.parse().ok()).unwrap_or(0);

            match almacen.agregar_pelicula(
                form.get("titulo").map(String::as_str).unwrap_or(""),
                form.get("director").map(String::as_str).unwrap_or("Desconocido"),
                genero,
                Clasificacion::Mas12,
                anio,
                duracion,
                form.get("sinopsis").map(String::as_str).unwrap_or(""),
            ) {
                Ok(_) => HttpResponse::redirect("/"),
                Err(e) => HttpResponse::html(
                    422,
                    "Unprocessable Entity",
                    render_mensaje("Error de validación", &e.to_string(), Some(&u)),
                ),
            }
        }
        _ => HttpResponse::html(
            404,
            "Not Found",
            render_mensaje("404", "Ruta no encontrada en Netflix Rust.", usuario.as_ref()),
        ),
    }
}

fn motor_plantillas() -> &'static Environment<'static> {
    static ENV: OnceLock<Environment<'static>> = OnceLock::new();
    ENV.get_or_init(|| {
        let mut env = Environment::new();
        env.add_template("base.html", include_str!("../../templates/base.html"))
            .expect("plantilla base.html válida");
        env.add_template("catalogo.html", include_str!("../../templates/catalogo.html"))
            .expect("plantilla catalogo.html válida");
        env.add_template("login.html", include_str!("../../templates/login.html"))
            .expect("plantilla login.html válida");
        env.add_template("mensaje.html", include_str!("../../templates/mensaje.html"))
            .expect("plantilla mensaje.html válida");
        env
    })
}

fn usuario_ctx(usuario: Option<&Usuario>) -> Option<minijinja::Value> {
    usuario.map(|u| {
        context! {
            nombre => &u.nombre,
            rol => u.rol.to_string(),
        }
    })
}

fn render_catalogo(items: &[ItemCatalogo], usuario: Option<&Usuario>, flash: Option<&str>) -> String {
    let resumenes: Vec<String> = items
        .iter()
        .map(|item| item.como_contenido().resumen())
        .collect();
    motor_plantillas()
        .get_template("catalogo.html")
        .expect("catalogo.html")
        .render(context! {
            titulo => "Catálogo · Netflix Rust (sin framework)",
            usuario => usuario_ctx(usuario),
            flash => flash,
            resumenes => resumenes,
        })
        .expect("render catalogo")
}

fn render_login(error: Option<&str>) -> String {
    motor_plantillas()
        .get_template("login.html")
        .expect("login.html")
        .render(context! {
            titulo => "Iniciar sesión",
            usuario => Option::<minijinja::Value>::None,
            error => error,
        })
        .expect("render login")
}

fn render_mensaje(titulo: &str, mensaje: &str, usuario: Option<&Usuario>) -> String {
    motor_plantillas()
        .get_template("mensaje.html")
        .expect("mensaje.html")
        .render(context! {
            titulo => titulo,
            usuario => usuario_ctx(usuario),
            mensaje => mensaje,
        })
        .expect("render mensaje")
}
