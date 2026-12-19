use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{inmuebles, mercado_bi};

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({ "laravel": laravel::VERSION, "proyecto": "DAWmobiliaria Rust" }))
    });

    route.middleware(Throttle::per_minute(60)).group(|route| {
        route.get("/inmuebles", inmuebles::index);
        route.get("/inmuebles/{inmueble}", inmuebles::show);
        route.get("/bi/mercado", mercado_bi::resumen);

        route
            .middleware(Authenticate::via::<ApiTokens>())
            .group(|route| {
                route.post("/inmuebles", inmuebles::store);
                route.delete("/inmuebles/{inmueble}", inmuebles::destroy);
            });
    });
}
