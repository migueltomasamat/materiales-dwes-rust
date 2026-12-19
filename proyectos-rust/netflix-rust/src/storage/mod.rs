pub mod sqlite;
pub use sqlite::RepositorioSqlite;

use crate::auth::{generar_token_sesion, hash_password, verificar_password};
use crate::domain::{
    Clasificacion, ErrorCatalogo, Genero, ItemCatalogo, Pelicula, Rol, Serie, Usuario,
};
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
use std::path::Path;
use std::sync::RwLock;

/// Contrato de persistencia desacoplado (UD4 / RA5: separación entre negocio y almacenamiento).
pub trait RepositorioCatalogo: Send + Sync {
    fn listar(&self, filtro_genero: Option<Genero>, busqueda: Option<&str>) -> Vec<ItemCatalogo>;
    fn buscar_por_id(&self, id: u64) -> Result<ItemCatalogo, ErrorCatalogo>;
    #[allow(clippy::too_many_arguments)]
    fn agregar_pelicula(
        &self,
        titulo: &str,
        director: &str,
        genero: Genero,
        clasificacion: Clasificacion,
        anio: u16,
        duracion_min: u32,
        sinopsis: &str,
    ) -> Result<Pelicula, ErrorCatalogo>;
}

#[derive(Debug, Clone)]
pub struct Sesion {
    pub id: String,
    pub user_id: u64,
    pub expira_en: DateTime<Utc>,
    pub flash: Option<String>,
}

pub struct AlmacenMemoria {
    items: RwLock<Vec<ItemCatalogo>>,
    usuarios: RwLock<Vec<Usuario>>,
    sesiones: RwLock<HashMap<String, Sesion>>,
    siguiente_item_id: RwLock<u64>,
    siguiente_user_id: RwLock<u64>,
}

impl AlmacenMemoria {
    /// Inicializa el catálogo de ejemplo inspirado en ProyectoNetflix26-27.
    pub fn con_datos_demo() -> Self {
        let items = vec![
            ItemCatalogo::Pelicula(
                Pelicula::nueva(
                    1,
                    "Interstellar",
                    "Christopher Nolan",
                    Genero::SciFi,
                    Clasificacion::Mas12,
                    2014,
                    169,
                    "Un grupo de exploradores viaja a través de un agujero de gusano para asegurar el futuro de la humanidad.",
                )
                .expect("dato demo válido"),
            ),
            ItemCatalogo::Pelicula(
                Pelicula::nueva(
                    2,
                    "Parásitos",
                    "Bong Joon-ho",
                    Genero::Thriller,
                    Clasificacion::Mas16,
                    2019,
                    132,
                    "Dos familias de mundos opuestos entrelazan sus destinos con consecuencias imprevisibles.",
                )
                .expect("dato demo válido"),
            ),
            ItemCatalogo::Serie(Serie {
                id: 3,
                titulo: "Dark".into(),
                genero: Genero::SciFi,
                clasificacion: Clasificacion::Mas16,
                anio: 2017,
                temporadas: 3,
                episodios_totales: 26,
                duracion_media_ep: 55,
                sinopsis: "La desaparición de dos niños en Winden destapa secretos intergeneracionales.".into(),
            }),
            ItemCatalogo::Pelicula(
                Pelicula::nueva(
                    4,
                    "Dune: Parte Dos",
                    "Denis Villeneuve",
                    Genero::Accion,
                    Clasificacion::Mas12,
                    2024,
                    166,
                    "Paul Atreides se une a los Fremen en Arrakis mientras afronta el futuro del imperio.",
                )
                .expect("dato demo válido"),
            ),
        ];

        let usuarios = vec![
            Usuario {
                id: 1,
                nombre: "Admin DWES".into(),
                email: "admin@netflix-dwes.local".into(),
                password_hash: hash_password("Admin2026!").expect("hash demo"),
                rol: Rol::Admin,
                favoritos: vec![1, 3],
                creado_en: Utc::now(),
            },
            Usuario {
                id: 2,
                nombre: "Alumnado DAW".into(),
                email: "alumno@netflix-dwes.local".into(),
                password_hash: hash_password("Alumno2026!").expect("hash demo"),
                rol: Rol::Suscriptor,
                favoritos: vec![2],
                creado_en: Utc::now(),
            },
        ];

        Self {
            items: RwLock::new(items),
            usuarios: RwLock::new(usuarios),
            sesiones: RwLock::new(HashMap::new()),
            siguiente_item_id: RwLock::new(5),
            siguiente_user_id: RwLock::new(3),
        }
    }

    pub fn autenticar(&self, email: &str, password: &str) -> Result<(Usuario, Sesion), ErrorCatalogo> {
        let email_norm = email.trim().to_lowercase();
        let usuarios = self.usuarios.read().expect("lock usuarios");
        let usuario = usuarios
            .iter()
            .find(|u| u.email == email_norm)
            .cloned()
            .ok_or(ErrorCatalogo::CredencialesInvalidas)?;
        drop(usuarios);

        if !verificar_password(password, &usuario.password_hash) {
            return Err(ErrorCatalogo::CredencialesInvalidas);
        }

        let sesion = self.crear_sesion(usuario.id, Some(format!("Bienvenido, {}", usuario.nombre)));
        Ok((usuario, sesion))
    }

    pub fn registrar_usuario(
        &self,
        nombre: &str,
        email: &str,
        password: &str,
    ) -> Result<Usuario, ErrorCatalogo> {
        let nombre = nombre.trim().to_string();
        let email_norm = email.trim().to_lowercase();
        if nombre.is_empty() || !email_norm.contains('@') {
            return Err(ErrorCatalogo::Validacion(
                "Nombre y correo electrónico válido son obligatorios".into(),
            ));
        }

        let mut usuarios = self.usuarios.write().expect("lock usuarios");
        if usuarios.iter().any(|u| u.email == email_norm) {
            return Err(ErrorCatalogo::UsuarioDuplicado(email_norm));
        }

        let mut next_id = self.siguiente_user_id.write().expect("lock user id");
        let id = *next_id;
        *next_id += 1;

        let nuevo = Usuario {
            id,
            nombre,
            email: email_norm,
            password_hash: hash_password(password)?,
            rol: Rol::Suscriptor,
            favoritos: Vec::new(),
            creado_en: Utc::now(),
        };
        usuarios.push(nuevo.clone());
        Ok(nuevo)
    }

    pub fn crear_sesion(&self, user_id: u64, flash: Option<String>) -> Sesion {
        let sid = generar_token_sesion();
        let sesion = Sesion {
            id: sid.clone(),
            user_id,
            expira_en: Utc::now() + Duration::hours(2),
            flash,
        };
        self.sesiones
            .write()
            .expect("lock sesiones")
            .insert(sid, sesion.clone());
        sesion
    }

    pub fn usuario_desde_sesion(&self, sid: &str) -> Option<Usuario> {
        let mut sesiones = self.sesiones.write().expect("lock sesiones");
        let sesion = sesiones.get(sid)?;
        if sesion.expira_en < Utc::now() {
            sesiones.remove(sid);
            return None;
        }
        let uid = sesion.user_id;
        drop(sesiones);

        self.usuarios
            .read()
            .expect("lock usuarios")
            .iter()
            .find(|u| u.id == uid)
            .cloned()
    }

    pub fn consumir_flash(&self, sid: &str) -> Option<String> {
        self.sesiones
            .write()
            .expect("lock sesiones")
            .get_mut(sid)
            .and_then(|s| s.flash.take())
    }

    pub fn cerrar_sesion(&self, sid: &str) {
        self.sesiones.write().expect("lock sesiones").remove(sid);
    }

    pub fn exportar_catalogo_json(&self, ruta: &Path) -> std::io::Result<()> {
        let items = self.items.read().expect("lock items");
        let json = serde_json::to_string_pretty(&*items)?;
        std::fs::write(ruta, json)
    }
}

impl RepositorioCatalogo for AlmacenMemoria {
    fn listar(&self, filtro_genero: Option<Genero>, busqueda: Option<&str>) -> Vec<ItemCatalogo> {
        let q = busqueda.map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());
        self.items
            .read()
            .expect("lock items")
            .iter()
            .filter(|item| {
                let c = item.como_contenido();
                let ok_gen = filtro_genero.is_none_or(|g| c.genero() == g);
                let ok_q = q
                    .as_deref()
                    .is_none_or(|needle| c.titulo().to_lowercase().contains(needle));
                ok_gen && ok_q
            })
            .cloned()
            .collect()
    }

    fn buscar_por_id(&self, id: u64) -> Result<ItemCatalogo, ErrorCatalogo> {
        self.items
            .read()
            .expect("lock items")
            .iter()
            .find(|item| item.como_contenido().id() == id)
            .cloned()
            .ok_or(ErrorCatalogo::NoEncontrado(id))
    }

    #[allow(clippy::too_many_arguments)]
    fn agregar_pelicula(
        &self,
        titulo: &str,
        director: &str,
        genero: Genero,
        clasificacion: Clasificacion,
        anio: u16,
        duracion_min: u32,
        sinopsis: &str,
    ) -> Result<Pelicula, ErrorCatalogo> {
        let mut next_id = self.siguiente_item_id.write().expect("lock item id");
        let id = *next_id;
        let pelicula = Pelicula::nueva(
            id,
            titulo,
            director,
            genero,
            clasificacion,
            anio,
            duracion_min,
            sinopsis,
        )?;
        *next_id += 1;
        self.items
            .write()
            .expect("lock items")
            .push(ItemCatalogo::Pelicula(pelicula.clone()));
        Ok(pelicula)
    }
}
