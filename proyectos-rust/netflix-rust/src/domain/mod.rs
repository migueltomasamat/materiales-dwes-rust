use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

/// Errores tipados del dominio audiovisual (reemplaza jerarquías de excepciones en PHP).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErrorCatalogo {
    #[error("No se encontró el contenido con id {0}")]
    NoEncontrado(u64),

    #[error("Error de validación: {0}")]
    Validacion(String),

    #[error("Credenciales de acceso incorrectas")]
    CredencialesInvalidas,

    #[error("Acceso denegado: se requiere el rol {0}")]
    NoAutorizado(String),

    #[error("El correo electrónico '{0}' ya está registrado")]
    UsuarioDuplicado(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Genero {
    Accion,
    SciFi,
    Drama,
    Comedia,
    Thriller,
    Documental,
}

impl Genero {
    pub const TODOS: [Genero; 6] = [
        Genero::Accion,
        Genero::SciFi,
        Genero::Drama,
        Genero::Comedia,
        Genero::Thriller,
        Genero::Documental,
    ];
}

impl fmt::Display for Genero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let txt = match self {
            Genero::Accion => "Acción",
            Genero::SciFi => "Ciencia Ficción",
            Genero::Drama => "Drama",
            Genero::Comedia => "Comedia",
            Genero::Thriller => "Thriller",
            Genero::Documental => "Documental",
        };
        write!(f, "{txt}")
    }
}

impl FromStr for Genero {
    type Err = ErrorCatalogo;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "accion" | "acción" => Ok(Genero::Accion),
            "scifi" | "sci-fi" | "ciencia ficcion" | "ciencia ficción" => Ok(Genero::SciFi),
            "drama" => Ok(Genero::Drama),
            "comedia" => Ok(Genero::Comedia),
            "thriller" => Ok(Genero::Thriller),
            "documental" => Ok(Genero::Documental),
            otro => Err(ErrorCatalogo::Validacion(format!(
                "Género no reconocido: '{otro}'"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clasificacion {
    TP,
    Mas7,
    Mas12,
    Mas16,
    Mas18,
}

impl fmt::Display for Clasificacion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Clasificacion::TP => "TP",
            Clasificacion::Mas7 => "+7",
            Clasificacion::Mas12 => "+12",
            Clasificacion::Mas16 => "+16",
            Clasificacion::Mas18 => "+18",
        };
        write!(f, "{label}")
    }
}

/// Contrato polimórfico (equivalente a una interfaz/clase abstracta en POO clásica).
pub trait ContenidoAudiovisual: Send + Sync {
    fn id(&self) -> u64;
    fn titulo(&self) -> &str;
    fn genero(&self) -> Genero;
    fn anio(&self) -> u16;
    fn duracion_total_minutos(&self) -> u32;
    fn tipo_etiqueta(&self) -> &'static str;

    /// Método por defecto (similar a un Trait/método heredado en PHP).
    fn resumen(&self) -> String {
        format!(
            "[{}] {} ({}) · {} · {} min",
            self.tipo_etiqueta(),
            self.titulo(),
            self.anio(),
            self.genero(),
            self.duracion_total_minutos()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pelicula {
    pub id: u64,
    pub titulo: String,
    pub director: String,
    pub genero: Genero,
    pub clasificacion: Clasificacion,
    pub anio: u16,
    pub duracion_min: u32,
    pub sinopsis: String,
}

impl Pelicula {
    #[allow(clippy::too_many_arguments)]
    pub fn nueva(
        id: u64,
        titulo: impl Into<String>,
        director: impl Into<String>,
        genero: Genero,
        clasificacion: Clasificacion,
        anio: u16,
        duracion_min: u32,
        sinopsis: impl Into<String>,
    ) -> Result<Self, ErrorCatalogo> {
        let titulo = titulo.into().trim().to_string();
        let director = director.into().trim().to_string();
        if titulo.is_empty() {
            return Err(ErrorCatalogo::Validacion(
                "El título de la película es obligatorio".into(),
            ));
        }
        if !(1895..=2100).contains(&anio) {
            return Err(ErrorCatalogo::Validacion(format!(
                "Año fuera de rango válido: {anio}"
            )));
        }
        if duracion_min == 0 || duracion_min > 600 {
            return Err(ErrorCatalogo::Validacion(format!(
                "Duración inválida ({duracion_min} min)"
            )));
        }
        Ok(Self {
            id,
            titulo,
            director,
            genero,
            clasificacion,
            anio,
            duracion_min,
            sinopsis: sinopsis.into().trim().to_string(),
        })
    }
}

impl ContenidoAudiovisual for Pelicula {
    fn id(&self) -> u64 {
        self.id
    }
    fn titulo(&self) -> &str {
        &self.titulo
    }
    fn genero(&self) -> Genero {
        self.genero
    }
    fn anio(&self) -> u16 {
        self.anio
    }
    fn duracion_total_minutos(&self) -> u32 {
        self.duracion_min
    }
    fn tipo_etiqueta(&self) -> &'static str {
        "Película"
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Serie {
    pub id: u64,
    pub titulo: String,
    pub genero: Genero,
    pub clasificacion: Clasificacion,
    pub anio: u16,
    pub temporadas: u16,
    pub episodios_totales: u16,
    pub duracion_media_ep: u32,
    pub sinopsis: String,
}

impl ContenidoAudiovisual for Serie {
    fn id(&self) -> u64 {
        self.id
    }
    fn titulo(&self) -> &str {
        &self.titulo
    }
    fn genero(&self) -> Genero {
        self.genero
    }
    fn anio(&self) -> u16 {
        self.anio
    }
    fn duracion_total_minutos(&self) -> u32 {
        u32::from(self.episodios_totales) * self.duracion_media_ep
    }
    fn tipo_etiqueta(&self) -> &'static str {
        "Serie"
    }
}

/// Polimorfismo cerrado mediante Enum (muy idiomático y serializable en Rust).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo")]
pub enum ItemCatalogo {
    Pelicula(Pelicula),
    Serie(Serie),
}

impl ItemCatalogo {
    pub fn como_contenido(&self) -> &dyn ContenidoAudiovisual {
        match self {
            ItemCatalogo::Pelicula(p) => p,
            ItemCatalogo::Serie(s) => s,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rol {
    Admin,
    Suscriptor,
}

impl fmt::Display for Rol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rol::Admin => write!(f, "Admin"),
            Rol::Suscriptor => write!(f, "Suscriptor"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usuario {
    pub id: u64,
    pub nombre: String,
    pub email: String,
    pub password_hash: String,
    pub rol: Rol,
    pub favoritos: Vec<u64>,
    pub creado_en: DateTime<Utc>,
}
