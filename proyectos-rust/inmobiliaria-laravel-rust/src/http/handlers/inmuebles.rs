use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;

use crate::domain::ReferenciaCatastral;
use crate::jobs::SincronizarCatastro;
use crate::models::{Ciudad, Inmueble, InmueblePolicy, User};

#[laravel::query]
pub struct FiltroInmuebles {
    pub operacion: Option<String>,
    pub precio_max: Option<i64>,
    pub q: Option<String>,
}

#[laravel::input(fills = Inmueble)]
#[validate(authenticated)]
pub struct CrearInmueble {
    #[validate(required, exists(Ciudad::id))]
    pub ciudad_id: i64,
    #[transform(uppercase)]
    #[validate(required, min_length(20), max_length(20), unique(Inmueble::referencia_catastral))]
    pub referencia_catastral: String,
    #[validate(required, min_length(5), max_length(160))]
    pub titulo: String,
    #[validate(max_length(2000))]
    pub descripcion: Option<String>,
    #[validate(required, one_of(["piso", "chalet", "atico", "local"]))]
    pub tipo: String,
    #[validate(required, one_of(["venta", "alquiler"]))]
    pub operacion: String,
    #[validate(min_value(100))]
    pub precio: i64,
    #[validate(min_value(15))]
    pub metros_cuadrados: i32,
    #[validate(min_value(0), max_value(20))]
    pub habitaciones: i32,
}

/// GET /api/inmuebles — lista inmuebles disponibles con eager loading (sin N+1).
pub async fn index(Query(filtro): Query<FiltroInmuebles>) -> laravel::Result<Json<Vec<Inmueble>>> {
    let inmuebles = Inmueble::query()
        .filter(Inmueble::disponible.eq(true))
        .when_some(filtro.operacion, |query, op| {
            query.filter(Inmueble::operacion.eq(op))
        })
        .when_some(filtro.precio_max, |query, max| {
            query.filter(Inmueble::precio.le(max))
        })
        .when_some(filtro.q, |query, texto| {
            query.filter(Inmueble::titulo.contains(texto))
        })
        .with((Inmueble::ciudad, Inmueble::perfil))
        .order_by(Inmueble::precio.asc())
        .get()
        .await?;

    Ok(Json(inmuebles))
}

/// GET /api/inmuebles/{inmueble} — Route Model Binding tipado.
pub async fn show(inmueble: Inmueble) -> laravel::Result<Json<Inmueble>> {
    let inmueble = Inmueble::query()
        .with((Inmueble::ciudad, Inmueble::perfil))
        .find_or_fail(inmueble.id)
        .await?;

    Ok(Json(inmueble))
}

/// POST /api/inmuebles — alta validada con `Valid<CrearInmueble>` y cola asíncrona.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CrearInmueble>,
) -> laravel::Result<(StatusCode, Json<Inmueble>)> {
    user.authorize(InmueblePolicy::create, ()).await?;

    // Verificación adicional con el Value Object del dominio puro (UD9)
    let referencia = ReferenciaCatastral::parse(&form.referencia_catastral)
        .map_err(|_| laravel::abort(422))?;

    let inmueble = create!(Inmueble {
        user_id: user.id,
        ..form
    })
    .await?;

    SincronizarCatastro {
        inmueble_id: inmueble.id,
        referencia_catastral: referencia.as_str().to_string(),
    }
    .dispatch()
    .await?;

    Ok((StatusCode::CREATED, Json(inmueble)))
}

/// DELETE /api/inmuebles/{inmueble} — autorizado vía `InmueblePolicy::delete`.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    inmueble: Inmueble,
) -> laravel::Result<StatusCode> {
    user.authorize(InmueblePolicy::delete, &inmueble).await?;
    inmueble.delete().await?;

    Ok(StatusCode::NO_CONTENT)
}
