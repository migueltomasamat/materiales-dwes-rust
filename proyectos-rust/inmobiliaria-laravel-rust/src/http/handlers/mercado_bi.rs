use laravel::db;
use laravel::prelude::*;
use serde::Serialize;

#[derive(Debug, db::FromRow, Serialize)]
pub struct ResumenCiudadBi {
    pub ciudad: String,
    pub provincia: String,
    pub total_inmuebles: i64,
    pub precio_medio: f64,
    pub precio_m2_medio: f64,
    pub ranking_precio: i64,
}

/// Consulta analítica de Business Intelligence (UD9 · CE9g) con CTE y función de ventana.
pub async fn resumen() -> laravel::Result<Json<Vec<ResumenCiudadBi>>> {
    let filas: Vec<ResumenCiudadBi> = db::query!(
        "WITH metricas AS (
            SELECT
                c.nombre AS ciudad,
                p.nombre AS provincia,
                COUNT(i.id) AS total_inmuebles,
                ROUND(AVG(CAST(i.precio AS REAL)), 2) AS precio_medio,
                ROUND(AVG(CAST(i.precio AS REAL) / NULLIF(i.metros_cuadrados, 0)), 2) AS precio_m2_medio
            FROM inmuebles i
            INNER JOIN ciudades c ON c.id = i.ciudad_id
            INNER JOIN provincias p ON p.id = c.provincia_id
            WHERE i.disponible = true
            GROUP BY c.id, c.nombre, p.nombre
        )
        SELECT
            ciudad,
            provincia,
            total_inmuebles,
            precio_medio,
            precio_m2_medio,
            RANK() OVER (ORDER BY precio_m2_medio DESC) AS ranking_precio
        FROM metricas
        ORDER BY ranking_precio ASC, ciudad ASC"
    )
    .select_as::<ResumenCiudadBi>()
    .await?;

    Ok(Json(filas))
}
