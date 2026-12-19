use netflix_rust::auth::{escapar_html, hash_password, verificar_password};
use netflix_rust::domain::{Clasificacion, ErrorCatalogo, Genero};
use netflix_rust::http::{manejar_peticion, HttpRequest};
use netflix_rust::storage::{AlmacenMemoria, RepositorioCatalogo, RepositorioSqlite};
use std::collections::HashMap;
use std::sync::Arc;

#[test]
fn filtra_catalogo_por_genero_y_busqueda() {
    let almacen = AlmacenMemoria::con_datos_demo();
    let scifi = almacen.listar(Some(Genero::SciFi), None);
    assert_eq!(scifi.len(), 2);

    let dark = almacen.listar(Some(Genero::SciFi), Some("dark"));
    assert_eq!(dark.len(), 1);
    assert_eq!(dark[0].como_contenido().tipo_etiqueta(), "Serie");
    assert_eq!(dark[0].como_contenido().duracion_total_minutos(), 26 * 55);
}

#[test]
fn valida_invariantes_al_crear_pelicula() {
    let almacen = AlmacenMemoria::con_datos_demo();
    let err = almacen
        .agregar_pelicula("", "Dir", Genero::Drama, Clasificacion::TP, 2025, 100, "")
        .unwrap_err();
    assert!(matches!(err, ErrorCatalogo::Validacion(_)));

    let ok = almacen
        .agregar_pelicula(
            "El Padrino",
            "Francis Ford Coppola",
            Genero::Drama,
            Clasificacion::Mas18,
            1972,
            175,
            "Clásico del cine.",
        )
        .unwrap();
    assert_eq!(ok.titulo, "El Padrino");
    assert!(almacen.buscar_por_id(ok.id).is_ok());
}

#[test]
fn autenticacion_argon2id_y_sesion_con_roles() {
    let hash = hash_password("Secreto2026!").unwrap();
    assert!(verificar_password("Secreto2026!", &hash));
    assert!(!verificar_password("Incorrecta", &hash));

    let almacen = Arc::new(AlmacenMemoria::con_datos_demo());
    let (admin, sesion) = almacen
        .autenticar("admin@netflix-dwes.local", "Admin2026!")
        .unwrap();
    assert_eq!(admin.nombre, "Admin DWES");

    let mut cookies = HashMap::new();
    cookies.insert("DWES_SID".into(), sesion.id.clone());
    let req_ok = HttpRequest {
        method: "POST".into(),
        path: "/peliculas".into(),
        query: HashMap::new(),
        headers: HashMap::new(),
        cookies,
        body: "titulo=Blade+Runner&director=Ridley+Scott&genero=scifi&anio=1982&duracion=117".into(),
    };
    let res = manejar_peticion(&req_ok, &almacen);
    assert_eq!(res.status, 303);

    // Usuario suscriptor recibe 403 Forbidden al intentar crear una película
    let (_, sesion_alumno) = almacen
        .autenticar("alumno@netflix-dwes.local", "Alumno2026!")
        .unwrap();
    let mut cookies_alumno = HashMap::new();
    cookies_alumno.insert("DWES_SID".into(), sesion_alumno.id);
    let req_403 = HttpRequest {
        method: "POST".into(),
        path: "/peliculas".into(),
        query: HashMap::new(),
        headers: HashMap::new(),
        cookies: cookies_alumno,
        body: "titulo=Intento&anio=2025&duracion=90".into(),
    };
    let res_403 = manejar_peticion(&req_403, &almacen);
    assert_eq!(res_403.status, 403);
}

#[test]
fn escapa_html_para_evitar_xss() {
    let entrada = "<script>alert('xss')</script>";
    assert_eq!(
        escapar_html(entrada),
        "&lt;script&gt;alert(&#x27;xss&#x27;)&lt;/script&gt;"
    );
}

#[test]
fn renderiza_catalogo_con_minijinja_y_auto_escape_xss() {
    let almacen = Arc::new(AlmacenMemoria::con_datos_demo());
    almacen
        .agregar_pelicula(
            "<script>alert(1)</script>",
            "Director Demo",
            Genero::Drama,
            Clasificacion::TP,
            2025,
            95,
            "Prueba de auto-escape en MiniJinja.",
        )
        .unwrap();

    let req = HttpRequest {
        method: "GET".into(),
        path: "/".into(),
        query: HashMap::new(),
        headers: HashMap::new(),
        cookies: HashMap::new(),
        body: String::new(),
    };
    let res = manejar_peticion(&req, &almacen);
    assert_eq!(res.status, 200);
    assert!(res.body.contains("<!doctype html>"));
    assert!(!res.body.contains("<script>alert(1)</script>"));
    assert!(res.body.contains("&lt;script&gt;alert(1)&lt;"));
}

#[test]
fn repositorio_sqlite_sentencias_preparadas_y_blob() {
    let repo = RepositorioSqlite::en_memoria().unwrap();
    let peli = repo
        .agregar_pelicula(
            "Arrival",
            "Denis Villeneuve",
            Genero::SciFi,
            Clasificacion::Mas12,
            2016,
            116,
            "Lingüista contacta con naves extraterrestres.",
        )
        .unwrap();

    assert_eq!(repo.listar(Some(Genero::SciFi), None).len(), 1);
    assert_eq!(
        repo.buscar_por_id(peli.id).unwrap().como_contenido().titulo(),
        "Arrival"
    );

    // Intento de SQL Injection neutralizado gracias a parámetros preparados (?1 / ?2)
    let intento_sqli = repo.listar(None, Some("' OR '1'='1"));
    assert!(intento_sqli.is_empty());

    // Almacenamiento y recuperación de carátula BLOB
    let bytes_png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A];
    repo.guardar_caratula(peli.id, &bytes_png).unwrap();
    assert_eq!(repo.leer_caratula(peli.id).unwrap(), Some(bytes_png));
}
