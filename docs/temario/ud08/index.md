---
hide:
  - navigation
---

# UD8. Servicios web y APIs REST con Laravel for Rust

- **Resultado de aprendizaje asociado:** [RA7. Desarrolla servicios web reutilizables y accesibles mediante protocolos web, verificando su funcionamiento](../../guia/resultados-aprendizaje/ra7.md) *(15 % del módulo)*
- **Temas clave:** `rest` · `graphql` · `soap` · `api.rs` · `Json<T>` · `Throttle` · `RequestGuard` · `sha256-bearer` · `http-client` · `cors` · `#[laravel::test]` · `cargo-doc` · `openapi`
- **Proyecto de referencia en clase:** `proyectos-rust/inmobiliaria-laravel-rust` (`DAWmobiliaria Rust`)
- **Práctica relacionada:** [Boletín de ejercicios UD8](../../ejercicios/ud08.md)

!!! tip "Una única lógica de negocio para múltiples clientes"
    En UD7 construiste una aplicación web interactiva con sesión e Inertia. En UD8 expones el dominio de **`inmobiliaria-laravel-rust`** como un **servicio web RESTful *stateless*** consumible desde SPAs, aplicaciones móviles, scripts o integraciones B2B, verificándolo con *fakes* deterministas sin depender de Internet.

!!! warning "Laravel for Rust v0.4 (beta)"
    Ten presentes estas diferencias reales de **Laravel for Rust v0.4 (beta)** frente a **Laravel PHP 13** al diseñar APIs:

    - **Autenticación *stateless*:** no existe **Sanctum**; se implementa el trait **`RequestGuard`** (en `src/http/guards.rs`) y se conecta con **`Authenticate::via::<ApiTokens>()`**.
    - **Serialización de modelos:** en lugar de `JsonResource` obligatorio, los modelos derivan `Serialize` y ocultan campos sensibles con **`#[serde(skip)]`** (obligatorio para `PasswordHash` y `RememberToken`, y aplicado a `api_token`).
    - **Validación y permisos:** `Valid<T>` (`422` JSON automático en `api`) y `#[policy]` (`403`), en lugar de `FormRequest` y Spatie.
    - **Migraciones *forward-only* y sin *lazy loading*:** añade `api_token` con migración hacia delante y precarga relaciones con `.with(...)` antes de devolver `Json<Vec<Inmueble>>`.
    - **Entorno de compilación:** `aws-lc-sys` requiere **`cmake` y compilador C**.

    Revisa el listado completo en **[Dudas de implementación en Rust](../../dudas-rust.md)**.

---

## 1. Servicios web: características y ventajas (`CE7a`, `CE7b`)

Un **servicio web** expone operaciones de la lógica de negocio a través de HTTP/HTTPS para que otros sistemas intercambien datos estructurados (habitualmente **JSON**) sin depender del HTML ni del lenguaje del cliente:

- **Interoperabilidad:** un backend en Rust sirve por igual a una app móvil en Kotlin/Swift, un frontend React/Vue o una integración en Python.
- **Naturaleza *stateless* (sin estado):** cada petición incluye toda la información necesaria para autenticarla (`Authorization: Bearer <token>`) sin cookies de sesión en el servidor, lo que facilita el escalado horizontal.
- **Única fuente de verdad:** reglas como `ReferenciaCatastral::parse`, `Valid<CrearInmueble>` y `InmueblePolicy` se ejecutan en un solo lugar, nunca duplicadas en cada cliente.

---

## 2. Estándares y arquitecturas: REST vs GraphQL vs SOAP (`CE7d`)

| Característica | **REST** *(usado en `inmobiliaria-laravel-rust`)* | **GraphQL** | **SOAP** |
| :--- | :--- | :--- | :--- |
| Formato habitual | JSON (también XML, CSV) | JSON sobre un único endpoint (`/graphql`) | XML estricto con contrato **WSDL** |
| Verbos y contrato | Semántica HTTP (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`) y códigos `2xx`/`4xx`/`5xx` | `POST` con consultas/mutaciones tipadas (`schema`) | Habitualmente `POST` con sobre SOAP |
| Puntos fuertes | Simplicidad, caché HTTP nativa, ecosistema universal, OpenAPI | Evita *over-fetching* y *under-fetching* en grafos complejos | Tipado formal y estándares WS-Security (banca/administración) |
| Puntos débiles | Varias llamadas si el cliente necesita recursos heterogéneos | Mayor complejidad de caché, *rate limiting* y N+1 | Alto tamaño de mensaje y rigidez de integración |
| Soporte en el repo base | Nativo (`src/routes/api.rs` + `Json<T>`) | Solo teórico / vía crates externos (no incluido en el proyecto) | Solo teórico / integraciones *legacy* |

### Convenciones RESTful y códigos de estado en `DAWmobiliaria Rust`

| Acción | Verbo y URL | Éxito | Errores principales |
| :--- | :--- | :---: | :--- |
| Listar inmuebles filtrables | `GET /api/inmuebles?operacion=venta&precio_max=250000` | `200 OK` | `429 Too Many Requests` |
| Ver detalle (con *Route Model Binding*) | `GET /api/inmuebles/{inmueble}` | `200 OK` | `404 Not Found` |
| Crear inmueble (requiere Bearer + rol `agente` o `admin`) | `POST /api/inmuebles` | `201 Created` | `401`, `403`, `422`, `429` |
| Eliminar inmueble (requiere propietario o `admin`) | `DELETE /api/inmuebles/{inmueble}` | `204 No Content` | `401`, `403`, `404`, `429` |
| Ranking analítico BI de mercado | `GET /api/bi/mercado` | `200 OK` | `429 Too Many Requests` |
| Versión del servicio | `GET /api/version` | `200 OK` | — |

---

## 3. Rutas API, `Throttle` y respuestas `Json<T>` (`CE7d`, `CE7e`)

Laravel monta automáticamente el fichero `src/routes/api.rs` bajo el prefijo **`/api`**, sin middleware de sesión, cookies ni CSRF:

```rust title="src/routes/api.rs"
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
```

### Limitación de tasa con `Throttle`

`Throttle::per_minute(60)` aplica un algoritmo ***token bucket*** respaldado por el `CACHE_STORE` configurado (en producción debe ser `database` o `redis` para compartir contadores entre instancias):

- Cada respuesta incluye las cabeceras `X-RateLimit-Limit: 60` y `X-RateLimit-Remaining: ...`.
- Al superar la cuota, responde **`429 Too Many Requests`** con `Retry-After` en segundos **antes** de ejecutar el handler.
- Para clientes autenticados, la clave del contador es el ID del usuario (por eso en rutas sensibles conviene aplicar `Throttle` *después* de `Authenticate::via::<ApiTokens>()` si quieres limitar por usuario en lugar de por IP). En `api.rs`, colocar `Throttle` fuera protege también las rutas públicas de lectura contra *scraping* masivo.

### Serialización segura con `Json<T>` y `#[serde(skip)]`

Los handlers devuelven `Json(inmuebles)` o `(StatusCode::CREATED, Json(inmueble))`. Para evitar filtrar secretos en JSON, cualquier campo sensible del modelo **debe** marcarse con `#[serde(skip)]`, exactamente como hace `User` en `src/models/user.rs`:

```rust title="src/models/user.rs (campos ocultos en JSON)"
#[serde(skip)]
pub password: PasswordHash,
#[serde(skip)]
pub remember_token: Option<RememberToken>,
#[default]
pub role: String,
#[serde(skip)]
pub api_token: Option<String>,
```

Si en un endpoint necesitas una proyección distinta al modelo (p. ej. un DTO con campos calculados o un resumen), define un `struct` dedicado con `#[derive(Serialize)]`, como `ResumenCiudadBi` en `src/http/handlers/mercado_bi.rs`.

### Alta y borrado en el handler API

```rust title="src/http/handlers/inmuebles.rs (store y destroy)"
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

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    inmueble: Inmueble,
) -> laravel::Result<StatusCode> {
    user.authorize(InmueblePolicy::delete, &inmueble).await?;
    inmueble.delete().await?;

    Ok(StatusCode::NO_CONTENT)
}
```

Observa la diferencia exacta entre errores: **`401 Unauthorized`** (no hay token válido), **`403 Forbidden`** (token válido, pero `InmueblePolicy` lo deniega), **`404 Not Found`** (el `{inmueble}` del *Route Model Binding* no existe) y **`422 Unprocessable Content`** (fallo en `Valid<CrearInmueble>` o en `ReferenciaCatastral::parse`).

---

## 4. Autenticación *stateless* con `RequestGuard` y Bearer SHA-256 (`CE7d`, `CE7e`)

En lugar de almacenar tokens en texto plano (lo que expondría todas las sesiones API ante un volcado de BD), `inmobiliaria-laravel-rust` guarda únicamente el **hash SHA-256** en `users.api_token` (64 caracteres hexadecimales, índice `UNIQUE`).

```rust title="src/http/guards.rs"
use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::User;

#[singleton]
pub struct ApiTokens;

impl ApiTokens {
    pub fn hash_token(token_plano: &str) -> String {
        hex::encode(Sha256::digest(token_plano.as_bytes()))
    }
}

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let hash = Self::hash_token(token);
        User::first_where(User::api_token.eq(hash)).await
    }
}
```

- Al usar `#[singleton]`, el guard se registra automáticamente en el contenedor de dependencias.
- `request.bearer_token()` extrae `<token>` de la cabecera `Authorization: Bearer <token>`.
- Si no hay cabecera o el hash no existe, devuelve `Ok(None)` y `Authenticate::via::<ApiTokens>()` responde `401`. Si quieres añadir la cabecera `WWW-Authenticate: Bearer`, puedes devolver `Err(laravel::abort(401).with_header("WWW-Authenticate", "Bearer"))`.
- Para combinaciones avanzadas, el framework permite `.or::<OtroGuard>()`, `.or_session()` (en rutas con sesión) y `.optional()` (endpoints públicos que personalizan la respuesta si llega token).

!!! danger "Diferencia entre contraseñas y tokens API de alta entropía"
    **Nunca** uses SHA-256 para contraseñas de usuarios (para eso `laravel::hash` usa **Bcrypt** con coste configurable en `BCRYPT_ROUNDS`, o Argon2id en UD5). SHA-256 sí es adecuado para *tokens* aleatorios largos (≥ 256 bits de entropía) porque el espacio de búsqueda impide ataques de diccionario y la verificación por petición resulta rapidísima.

---

## 5. Consumo de servicios externos (`laravel::http::client`), `fetch` y CORS (`CE7c`, `CE7g`)

### 5.1. Consumo desde servidor con `laravel::http::client`

El cliente HTTP integrado se basa en `reqwest` y vive en `laravel::http::client`. El job `SincronizarCatastro` realiza una petición saliente con un *timeout* explícito de 5 segundos para evitar bloquear *workers*:

```rust title="src/jobs/sincronizar_catastro.rs (fragmento)"
let url = format!(
    "https://catastro.ejemplo.daw/api/v1/parcelas/{}",
    self.referencia_catastral
);

let respuesta = client::get(&url).timeout(5.seconds()).await?;
```

Operaciones habituales del cliente:

- **Verbos:** `client::get`, `post`, `put`, `patch`, `delete`, `head`.
- **Autenticación saliente:** `.token("secreto")` (añade `Authorization: Bearer secreto`), `.basic_auth(usuario, clave)`.
- **Datos:** `.query([("operacion", "venta")])`, `.json(json!({ ... }))`, `.accept_json()`.
- **Inspección de respuesta:** `respuesta.status()`, `respuesta.successful()`, `respuesta.failed()`, `respuesta.json::<MiDto>()?`, `respuesta.text()`. Recuerda que los códigos `404`/`500` devuelven `Ok(response)`: comprueba `respuesta.successful()` antes de deserializar.

### 5.2. Consumo desde el navegador con `fetch` y configuración CORS

Cuando un cliente JavaScript en otro origen (por ejemplo `https://app.ejemplo.com` llamando a `https://api.ejemplo.com/api/inmuebles`) usa `fetch`, el navegador aplica la política del mismo origen (*Same-Origin Policy*) y exige cabeceras **CORS**:

```ts title="Ejemplo de consumo desde navegador con fetch + Bearer"
async function crearInmueble(baseUrl: string, token: string, payload: object) {
    const res = await fetch(`${baseUrl}/api/inmuebles`, {
        method: "POST",
        headers: {
            Accept: "application/json",
            "Content-Type": "application/json",
            Authorization: `Bearer ${token}`,
        },
        body: JSON.stringify(payload),
    });

    if (res.status === 422) {
        const errores = await res.json();
        throw new Error(`Validación fallida: ${errores.message}`);
    }
    if (!res.ok) {
        throw new Error(`Error HTTP ${res.status}`);
    }
    return res.json();
}
```

La configuración CORS del proyecto reside en `src/config/cors.rs`:

```rust title="src/config/cors.rs"
use laravel::config;
use laravel::config::cors::{Allowed, Cors};
use laravel::time::ToSpan;

#[config::section]
fn cors() -> Cors {
    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::Any,
        origins: Allowed::Any,
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: false,
    }
}
```

!!! warning "Endurece CORS antes de salir a producción"
    La plantilla inicial usa `origins: Allowed::Any` (`*`) para facilitar las pruebas locales. En producción sustituye `Allowed::Any` por una lista blanca explícita (`Allowed::only(["https://tu-frontend.es"])`) y ajusta `methods` y `headers` a los estrictamente necesarios.

---

## 6. Verificación automatizada con `#[laravel::test]` y *fakes* (`CE7f`)

Las pruebas de integración en `tests/inmuebles_api.rs` ejecutan el *pipeline* completo (middleware, `Throttle`, `RequestGuard`, `Valid<T>`, `#[policy]`, BD SQLite en memoria) **sin abrir ningún puerto de red**.

```rust title="tests/inmuebles_api.rs (401, 422, 201 con Bearer y queue::fake)"
#[laravel::test]
async fn crear_inmueble_valida_y_encola_sincronizacion_catastro(
    app: Application,
) -> laravel::Result<()> {
    let queue = queue::fake();
    let agente = User::factory().create().await?;
    let provincia = Provincia::factory().create().await?;
    let ciudad = create!(Ciudad {
        provincia_id: provincia.id,
        nombre: "Elche",
        codigo_postal: "03201",
    })
    .await?;

    // 1. Invitado no autenticado recibe 401
    app.post("/api/inmuebles")
        .json(json!({ "titulo": "Sin sesión" }))
        .await
        .assert_unauthorized();

    // 2. Datos inválidos reciben 422
    app.post("/api/inmuebles")
        .acting_as(&agente)
        .json(json!({
            "ciudad_id": ciudad.id,
            "referencia_catastral": "INVALIDA",
            "titulo": "No",
            "tipo": "castillo",
            "operacion": "permuta",
            "precio": -50,
            "metros_cuadrados": 5,
            "habitaciones": 1
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["referencia_catastral", "titulo", "tipo", "operacion", "precio"]);

    // 3. Alta válida con Bearer token real crea registro y encola SincronizarCatastro
    let mut agente = agente;
    let token_plano = "dawmobiliaria-token-prueba-2026";
    let token_hash = ApiTokens::hash_token(token_plano);
    update!(agente { api_token: Some(token_hash) }).await?;

    app.post("/api/inmuebles")
        .token(token_plano)
        .json(json!({
            "ciudad_id": ciudad.id,
            "referencia_catastral": "9872023vh5797s0001wx",
            "titulo": "Dúplex reformado junto al palmeral",
            "descripcion": "Incluye plaza de garaje",
            "tipo": "piso",
            "operacion": "venta",
            "precio": 195000,
            "metros_cuadrados": 105,
            "habitaciones": 3
        }))
        .await
        .assert_created()
        .assert_json_path("referencia_catastral", "9872023VH5797S0001WX")
        .assert_json_path("user_id", agente.id);

    queue.assert_pushed_where::<SincronizarCatastro>(|job| {
        job.referencia_catastral == "9872023VH5797S0001WX"
    });

    Ok(())
}
```

Y para simular APIs externas como el Catastro de forma determinista y sin salir a Internet, **`client::fake()`**:

```rust title="tests/inmuebles_api.rs (client::fake)"
#[laravel::test]
async fn job_sincronizar_catastro_consume_api_externa_falsa(
    app: Application,
) -> laravel::Result<()> {
    let http = client::fake().with(
        "catastro.ejemplo.daw/api/v1/parcelas/*",
        json!({ "verificado": true, "superficie": 105 }),
    );

    app.job(SincronizarCatastro {
        inmueble_id: 1,
        referencia_catastral: "9872023VH5797S0001WX".to_string(),
    })
    .await
    .assert_succeeded();

    http.assert_sent(|req| req.url().contains("9872023VH5797S0001WX"));

    Ok(())
}
```

También puedes probar el API manualmente con `curl`, **Bruno**, **Postman** o **Insomnia** usando variables `{{base_url}}` y `{{token}}`:

```bash
# Consulta pública con filtros y cabeceras explícitas
curl -sS -H "Accept: application/json" \
  "http://127.0.0.1:8000/api/inmuebles?operacion=venta&precio_max=250000"

# Alta autenticada con token Bearer
curl -sS -i -X POST "http://127.0.0.1:8000/api/inmuebles" \
  -H "Accept: application/json" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer dawmobiliaria-token-prueba-2026" \
  -d '{"ciudad_id":1,"referencia_catastral":"9872023vh5797s0001wx","titulo":"Ático luminoso","tipo":"atico","operacion":"venta","precio":240000,"metros_cuadrados":96,"habitaciones":3}'
```

---

## 7. Documentación de código y contratos API (`CE7h`)

Una API sin documentación obliga a leer el servidor para poder consumirla. Combina dos niveles complementarios:

1. **Documentación Rust (`cargo doc`):** redacta *doc comments* (`///`) sobre handlers, DTOs, guards y errores de dominio. Genera la web HTML local con:

```bash
cargo doc --no-deps --open
```

2. **Contrato HTTP (`OpenAPI 3.1` / colección Postman o Bruno):** Laravel for Rust v0.4 **no incluye un generador OpenAPI automático integrado** (como ocurre en algunos paquetes externos de PHP), así que conviene mantener un fichero `docs/openapi.yaml` versionado en el repositorio (esquema `securitySchemes.bearerAuth`, parámetros de *query*, ejemplos `200`/`201`/`401`/`403`/`404`/`422`/`429`) junto a una colección exportada de Postman o Bruno reproducible por cualquier integrante del equipo.

---

## Resumen de la unidad

- Has comparado **REST**, **GraphQL** y **SOAP** y diseñado rutas RESTful limpias en `src/routes/api.rs` con `Throttle::per_minute(60)`.
- Has asegurado la salida JSON con `#[serde(skip)]` y autenticado peticiones *stateless* con **`RequestGuard`** (`ApiTokens`) + SHA-256 sobre tokens Bearer.
- Has consumido servicios externos con **`laravel::http::client`** (y *timeout*) y clientes navegador con `fetch` + **CORS**.
- Has verificado la API con **`#[laravel::test]`**, `queue::fake()` y `client::fake()`, y documentado el código y el contrato con `cargo doc` + OpenAPI/Bruno/Postman.
- **Siguiente paso:** completa el [Boletín UD8](../../ejercicios/ud08.md) y cierra el recorrido en [UD9](../ud09/index.md).
