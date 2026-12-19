use crate::domain::{Clasificacion, ErrorCatalogo, Genero, ItemCatalogo, Pelicula};
use crate::storage::RepositorioCatalogo;
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;
use std::str::FromStr;
use std::sync::Mutex;

/// Implementación SQLite sobre `rusqlite` para las 1–2 sesiones iniciales de UD6 (RA6):
/// demuestra el mismo contrato `RepositorioCatalogo` de UD4 usando sentencias preparadas (`?1`),
/// prevención real de SQL Injection y almacenamiento opcional de carátulas `BLOB`.
pub struct RepositorioSqlite {
    conn: Mutex<Connection>,
}

impl RepositorioSqlite {
    pub fn en_memoria() -> rusqlite::Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::inicializar(conn)
    }

    pub fn abrir(ruta: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(ruta)?;
        Self::inicializar(conn)
    }

    fn inicializar(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS peliculas (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                titulo TEXT NOT NULL,
                director TEXT NOT NULL,
                genero TEXT NOT NULL,
                clasificacion TEXT NOT NULL,
                anio INTEGER NOT NULL,
                duracion_min INTEGER NOT NULL,
                sinopsis TEXT NOT NULL,
                caratula BLOB
            );",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Guarda los bytes de una carátula en la columna `BLOB` mediante sentencia preparada.
    pub fn guardar_caratula(&self, id: u64, bytes: &[u8]) -> Result<(), ErrorCatalogo> {
        let conn = self.conn.lock().expect("lock sqlite");
        let afectadas = conn
            .execute(
                "UPDATE peliculas SET caratula = ?1 WHERE id = ?2",
                params![bytes, id as i64],
            )
            .map_err(|e| ErrorCatalogo::Validacion(e.to_string()))?;
        if afectadas == 0 {
            return Err(ErrorCatalogo::NoEncontrado(id));
        }
        Ok(())
    }

    pub fn leer_caratula(&self, id: u64) -> Result<Option<Vec<u8>>, ErrorCatalogo> {
        let conn = self.conn.lock().expect("lock sqlite");
        conn.query_row(
            "SELECT caratula FROM peliculas WHERE id = ?1",
            params![id as i64],
            |row| row.get::<_, Option<Vec<u8>>>(0),
        )
        .optional()
        .map_err(|e| ErrorCatalogo::Validacion(e.to_string()))?
        .ok_or(ErrorCatalogo::NoEncontrado(id))
    }
}

fn genero_a_texto(g: Genero) -> &'static str {
    match g {
        Genero::Accion => "accion",
        Genero::Drama => "drama",
        Genero::SciFi => "scifi",
        Genero::Comedia => "comedia",
        Genero::Thriller => "thriller",
        Genero::Documental => "documental",
    }
}

fn clasificacion_a_texto(c: Clasificacion) -> &'static str {
    match c {
        Clasificacion::TP => "TP",
        Clasificacion::Mas7 => "+7",
        Clasificacion::Mas12 => "+12",
        Clasificacion::Mas16 => "+16",
        Clasificacion::Mas18 => "+18",
    }
}

fn texto_a_clasificacion(s: &str) -> Clasificacion {
    match s {
        "TP" => Clasificacion::TP,
        "+7" => Clasificacion::Mas7,
        "+16" => Clasificacion::Mas16,
        "+18" => Clasificacion::Mas18,
        _ => Clasificacion::Mas12,
    }
}

impl RepositorioCatalogo for RepositorioSqlite {
    fn listar(&self, filtro_genero: Option<Genero>, busqueda: Option<&str>) -> Vec<ItemCatalogo> {
        let conn = self.conn.lock().expect("lock sqlite");
        let gen_param = filtro_genero.map(genero_a_texto);
        let q_param = busqueda
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s.to_lowercase()));

        let mut stmt = conn
            .prepare(
                "SELECT id, titulo, director, genero, clasificacion, anio, duracion_min, sinopsis
                 FROM peliculas
                 WHERE (?1 IS NULL OR genero = ?1)
                   AND (?2 IS NULL OR LOWER(titulo) LIKE ?2)
                 ORDER BY id ASC",
            )
            .expect("sentencia preparada válida");

        stmt.query_map(params![gen_param, q_param], |row| {
            let gen_str: String = row.get(3)?;
            let clas_str: String = row.get(4)?;
            Ok(Pelicula {
                id: row.get::<_, i64>(0)? as u64,
                titulo: row.get(1)?,
                director: row.get(2)?,
                genero: Genero::from_str(&gen_str).unwrap_or(Genero::Drama),
                clasificacion: texto_a_clasificacion(&clas_str),
                anio: row.get::<_, i64>(5)? as u16,
                duracion_min: row.get::<_, i64>(6)? as u32,
                sinopsis: row.get(7)?,
            })
        })
        .expect("consulta preparada")
        .filter_map(Result::ok)
        .map(ItemCatalogo::Pelicula)
        .collect()
    }

    fn buscar_por_id(&self, id: u64) -> Result<ItemCatalogo, ErrorCatalogo> {
        let conn = self.conn.lock().expect("lock sqlite");
        let fila = conn
            .query_row(
                "SELECT id, titulo, director, genero, clasificacion, anio, duracion_min, sinopsis
                 FROM peliculas WHERE id = ?1",
                params![id as i64],
                |row| {
                    let gen_str: String = row.get(3)?;
                    let clas_str: String = row.get(4)?;
                    Ok(Pelicula {
                        id: row.get::<_, i64>(0)? as u64,
                        titulo: row.get(1)?,
                        director: row.get(2)?,
                        genero: Genero::from_str(&gen_str).unwrap_or(Genero::Drama),
                        clasificacion: texto_a_clasificacion(&clas_str),
                        anio: row.get::<_, i64>(5)? as u16,
                        duracion_min: row.get::<_, i64>(6)? as u32,
                        sinopsis: row.get(7)?,
                    })
                },
            )
            .optional()
            .map_err(|e| ErrorCatalogo::Validacion(e.to_string()))?;

        fila.map(ItemCatalogo::Pelicula)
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
        let mut pelicula = Pelicula::nueva(
            0,
            titulo,
            director,
            genero,
            clasificacion,
            anio,
            duracion_min,
            sinopsis,
        )?;
        let conn = self.conn.lock().expect("lock sqlite");
        conn.execute(
            "INSERT INTO peliculas (titulo, director, genero, clasificacion, anio, duracion_min, sinopsis)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                pelicula.titulo,
                pelicula.director,
                genero_a_texto(pelicula.genero),
                clasificacion_a_texto(pelicula.clasificacion),
                i64::from(pelicula.anio),
                i64::from(pelicula.duracion_min),
                pelicula.sinopsis,
            ],
        )
        .map_err(|e| ErrorCatalogo::Validacion(e.to_string()))?;

        pelicula.id = conn.last_insert_rowid() as u64;
        Ok(pelicula)
    }
}
