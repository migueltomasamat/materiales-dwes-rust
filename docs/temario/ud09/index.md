---
hide:
  - navigation
---

# UD9. Ingeniería backend empresarial con Rust y Laravel for Rust

- **Resultado de aprendizaje asociado:** [RA9. Desarrolla aplicaciones web híbridas seleccionando y utilizando tecnologías, frameworks servidor y repositorios heterogéneos de información](../../guia/resultados-aprendizaje/ra9.md) *(10 % del módulo)*
- **Temas clave:** `solid` · `arquitectura-hexagonal` · `ddd` · `system-design` · `#[workflow]` · `idempotencia` · `circuit-breaker` · `observabilidad` · `bi-sql` · `cte` · `window-functions` · `ci-cd` · `owasp-top-10`
- **Proyecto de referencia en clase:** `proyectos-rust/inmobiliaria-laravel-rust` (`DAWmobiliaria Rust`)
- **Práctica relacionada:** [Boletín de ejercicios UD9](../../ejercicios/ud09.md)

!!! tip "Del proyecto de clase a grado de producción"
    En UD6–UD8 has construido la persistencia, la capa full-stack y la API REST de **`inmobiliaria-laravel-rust`**. En UD9 incorporas arquitectura limpia, los **20 conceptos fundamentales de System Design**, flujos duraderos (**`#[workflow]`**), **Business Intelligence con SQL analítico**, *pipeline* de **CI/CD con Cargo** y auditoría **OWASP Top 10**.

!!! warning "Laravel for Rust v0.4 (beta)"
    Recuerda las diferencias reales frente a **Laravel PHP 13** que condicionan la arquitectura en producción:

    - **Migraciones *forward-only*:** sin `down()` ni *rollback*; los despliegues multiserver deben ejecutar `./app migrate --force` desde **una única instancia o paso previo** (sin bloqueo distribuido automático).
    - **Sin *lazy loading*:** `.with(...)` obligatorio en consultas de modelos.
    - **Validación y políticas:** `Valid<T>` y `#[policy]` con comprobación en compilación.
    - **API *stateless*:** `RequestGuard` (`Authenticate::via::<ApiTokens>()`) en lugar de Sanctum.
    - **Workflows duraderos:** `#[workflow]` exige que **toda E/S** y lógica no determinista viva dentro de `run.step(...)`.
    - **Compilación nativa:** la imagen Docker/CI necesita **`cmake` y compilador C** para `aws-lc-sys` (y Node.js para compilar Inertia/React).

    Consulta el documento completo en **[Dudas de implementación en Rust](../../dudas-rust.md)**.

---

## 1. Reutilización, SOLID, Arquitectura Hexagonal y DDD (`CE9a`)

Cuando una aplicación crece, mezclar reglas de negocio dentro de los handlers HTTP provoca duplicación entre rutas web, endpoints API, trabajos en cola y comandos de consola. La solución es aplicar los **principios SOLID** y aislar el dominio puro:

| Principio | Significado práctico en Rust |
| :--- | :--- |
| **S · Responsabilidad única** | `src/domain/` valida invariantes; `src/http/handlers/` traduce HTTP; `src/jobs/` ejecuta E/S asíncrona |
| **O · Abierto/cerrado** | Extender comportamiento añadiendo nuevas implementaciones de un `trait` sin tocar el caso de uso |
| **L · Sustitución de Liskov** | Cualquier adaptador de un puerto (`trait`) respeta su contrato y errores |
| **I · Segregación de interfaces** | Traits pequeños y enfocados en lugar de interfaces gigantes |
| **D · Inversión de dependencias** | El dominio no importa `laravel::http` ni `laravel::db`; la infraestructura implementa lo que el dominio necesita |

### Dominio puro real en `inmobiliaria-laravel-rust`

El fichero `src/domain/mod.rs` implementa un **Value Object DDD** (`ReferenciaCatastral`) y una función de negocio pura (`precio_por_metro_cuadrado`) sin ninguna dependencia del framework web ni de la base de datos:

```rust title="src/domain/mod.rs"
use thiserror::Error;

/// Errores del dominio puro (sin acoplamiento a HTTP ni a la base de datos).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErrorDominio {
    #[error("la referencia catastral debe tener exactamente 20 caracteres alfanuméricos")]
    ReferenciaCatastralInvalida,
    #[error("el precio del inmueble debe ser mayor que cero")]
    PrecioInvalido,
}

/// Value Object DDD: Referencia Catastral española (20 caracteres alfanuméricos en mayúsculas).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenciaCatastral(String);

impl ReferenciaCatastral {
    pub fn parse(valor: &str) -> Result<Self, ErrorDominio> {
        let normalizada = valor.trim().to_ascii_uppercase();
        if normalizada.len() != 20 || !normalizada.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(ErrorDominio::ReferenciaCatastralInvalida);
        }
        Ok(Self(normalizada))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Calcula el precio por metro cuadrado redondeado al euro.
pub fn precio_por_metro_cuadrado(precio_euros: i64, metros: i32) -> Result<i64, ErrorDominio> {
    if precio_euros <= 0 || metros <= 0 {
        return Err(ErrorDominio::PrecioInvalido);
    }
    Ok(precio_euros / i64::from(metros))
}
```

Al ser **funciones puras**, se prueban instantáneamente sin arrancar HTTP ni SQLite (`#[laravel::test] fn referencia_catastral_y_precio_m2_validan_invariantes()` en `tests/inmuebles_api.rs`). Y en el adaptador de entrada (`src/http/handlers/inmuebles.rs`), el handler valida la petición con `ReferenciaCatastral::parse(&form.referencia_catastral)` antes de persistir y despachar el job.

En **Arquitectura Hexagonal (puertos y adaptadores)**, el siguiente paso consiste en definir *ports* (`pub trait ClienteCatastro` o `pub trait RepositorioInmuebles`) para intercambiar implementaciones reales (`laravel::http::client`) por adaptadores de prueba sin tocar el dominio.

---

## 2. Los 20 conceptos de System Design aplicados a `DAWmobiliaria Rust` (`CE9b`, `CE9c`, `CE9d`, `CE9e`, `CE9f`)

<iframe class="anatomy-embed" src="../../assets/ud09/arquitectura-escala-rust.html" title="Arquitectura web escalable con Rust y Laravel Rust" loading="lazy"></iframe>

Esta guía resume las 20 piezas esenciales al llevar un backend Rust a escala de producción:

### Capa de red, entrada y cómputo (1–6)

| # | Concepto | Qué problema resuelve | Aplicación real en `inmobiliaria-laravel-rust` |
| :-: | :--- | :--- | :--- |
| 1 | **DNS** | Traduce dominios (`api.dawmobiliaria.es`) a IPs y permite enrutado geográfico o *failover* | Registros `A`/`AAAA`/`CNAME` con TTL equilibrado frente a cambios de despliegue |
| 2 | **Balanceo de carga** | Reparte tráfico HTTP entre varias instancias y retira nodos caídos | *Reverse proxy* / LB (Nginx, Caddy, ALB) consultando `/up` con `SERVER_HOST=0.0.0.0` y proxies de confianza |
| 3 | **CDN** | Acerca recursos estáticos (`public/build/*.js`, fotos) al usuario reduciendo latencia | Caché en borde para los *assets* compilados por `npm run build` |
| 4 | **Caché** | Evita repetir consultas lentas o llamadas externas frecuentes | `laravel::cache` (`CACHE_STORE=memory\|database\|redis\|failover`) y `cache::remember("mercado:bi", 10.minutes(), ...)` |
| 5 | **Rate Limiting** | Protege contra abuso, fuerza bruta y picos de tráfico (`429`) | `Throttle::per_minute(60)` en `src/routes/api.rs` (*token bucket*, `X-RateLimit-*`, `Retry-After`) |
| 6 | **Escalado horizontal** | Añade más réplicas del binario compilado en lugar de solo agrandar una máquina | Posible porque la API es *stateless* (`ApiTokens`) y sesiones/caché/colas pueden vivir en PostgreSQL o Redis |

### Capa de datos y sistemas distribuidos (7–15)

| # | Concepto | Qué problema resuelve | Aplicación real en `inmobiliaria-laravel-rust` |
| :-: | :--- | :--- | :--- |
| 7 | **SQL vs NoSQL** | Elige el motor según integridad, consultas y patrón de acceso | PostgreSQL/SQLite para dominio ACID; Redis para caché/colas/rate limit; documental (MongoDB/JSONB) para eventos variables |
| 8 | **Indexación** | Evita *full table scans* en tablas grandes | Índices compuestos en migración `000004` (`["ciudad_id", "operacion", "precio"]`, `["inmueble_id", "estado"]`); medir con `EXPLAIN ANALYZE` |
| 9 | **Transacciones ACID** | Garantiza atomicidad, consistencia, aislamiento y durabilidad | `db::transaction`, `db::transaction_with_attempts(3, ...)`, `lock_for_update()` y `skip_locked()` |
| 10 | **Replicación** | Separa lecturas (`SELECT`) hacia réplicas y escrituras al nodo primario | `DB_READ_HOSTS`, `DB_WRITE_URL`, `DB_STICKY=true`, `.use_write_connection()` y middleware `PreventStaleDatabaseReads` |
| 11 | **Sharding** | Divide horizontalmente tablas masivas entre varios nodos por clave | Conexiones dinámicas/múltiples con `DatabaseManager` y `db::using_connection("tenant_42", ...)` |
| 12 | **Hashing consistente** | Minimiza la reasignación de claves cuando entra o sale un nodo de caché/shard | Aplicado por clústeres Redis y particionado con anillo virtual frente a `hash % N` |
| 13 | **Teorema CAP** | Ante una partición de red (`P`), un sistema elige consistencia fuerte (`C`) o disponibilidad (`A`) | Transacciones de ofertas priorizan **CP**; caché de listados y métricas BI aceptan **AP** temporalmente |
| 14 | **Consistencia eventual** | Permite que réplicas o proyecciones converjan en segundos sin bloquear escrituras | `SincronizarCatastro` en cola, réplicas de lectura y vistas materializadas refrescadas periódicamente |
| 15 | **Consenso** | Mantiene un único líder o estado acordado ante fallos de nodos (Raft / Paxos) | Subyacente en coordinación distribuida (clústeres HA de PostgreSQL/etcd/Redis Sentinel) |

### Asincronía, resiliencia, arquitectura y observabilidad (16–20)

| # | Concepto | Qué problema resuelve | Aplicación real en `inmobiliaria-laravel-rust` |
| :-: | :--- | :--- | :--- |
| 16 | **Colas de mensajes + `#[workflow]` duradero** | Desacopla trabajo largo y coordina procesos de varios pasos/días | `#[job] SincronizarCatastro` (`QUEUE_CONNECTION=database\|redis\|sqs`) y `#[workflow] PublicarInmueble` con `run.step(...)` |
| 17 | **Idempotencia** | Reintentar una petición o job no duplica efectos secundarios | `upsert` en BD, cabecera `Idempotency-Key` en altas críticas y `.start().unique("clave")` en `#[workflow]` |
| 18 | **Monolito modular vs Microservicios** | Equilibra simplicidad operativa frente a independencia de despliegue | `inmobiliaria-laravel-rust` arranca como **monolito modular** bien separado; extraer microservicios solo con límites de equipo/escala reales (documentado en un ADR) |
| 19 | **Circuit Breaker** | Corta llamadas a un servicio externo caído para evitar fallos en cascada | Estados `CLOSED` → `OPEN` → `HALF-OPEN` usando `laravel::cache` (en producción compartido vía Redis) + *timeouts* y *fallback* a cola |
| 20 | **Observabilidad** | Permite detectar qué falla y dónde se va la latencia (logs, métricas y trazas) | `tracing::info!`, `#[tracing::instrument]`, `LOG_FORMAT=json`, `request_id`, *feature* `opentelemetry` (OTLP / W3C `traceparent`) y health check `.health("/up")` |

### Flujo duradero con `#[workflow]` y `run.step`

Cuando un proceso dura varios pasos, minutos o días —validar referencia catastral, esperar revisión externa, publicar en portales—, encadenar jobs a mano se vuelve frágil. **`#[workflow]`** persiste el resultado de cada paso en las tablas `workflow_*` (o en memoria en tests): si el *worker* se reinicia, **reproduce instantáneamente los pasos ya completados** sin repetir su E/S.

```rust title="src/workflows/publicar_inmueble.rs"
use laravel::queue::Queueable;
use laravel::workflow::{Run, workflow};

#[derive(Queueable)]
pub struct PublicarInmueble {
    pub inmueble_id: i64,
    pub referencia_catastral: String,
}

/// Workflow duradero (UD9): cada operación con E/S vive dentro de `run.step(...)`.
#[workflow]
impl PublicarInmueble {
    async fn handle(self, run: &Run) -> laravel::Result<String> {
        let verificado = run
            .step("validar_referencia", async {
                Ok::<bool, laravel::Error>(self.referencia_catastral.len() == 20)
            })
            .await?;

        if !verificado {
            return Ok("rechazado".to_string());
        }

        let estado = run
            .step("publicar_en_portal", async {
                tracing::info!(inmueble_id = self.inmueble_id, "Inmueble publicado en portales");
                Ok::<String, laravel::Error>("publicado".to_string())
            })
            .await?;

        Ok(estado)
    }
}
```

!!! note "Puesta en marcha real del workflow en producción"
    En `src/testing.rs`, los tests usan `WORKFLOW_STORE=memory`. Para ejecutar `PublicarInmueble` en producción con `WORKFLOW_STORE=database` debes añadir una migración *forward-only* que ejecute `laravel::workflow::tables!()`, asignar un `#[workflow(name = "inmuebles.publicar")]` estable antes de desplegar y mantener un *worker* `queue:work` activo. Además, `run.sleep(3.days()).await?` libera el *worker* sin consumir recursos mientras duerme.

### Observabilidad con `tracing`, OpenTelemetry y `/up`

- **Logs estructurados en JSON:** con `LOG_FORMAT=json`, cada línea de `tracing::info!` incluye automáticamente `time`, `level`, `message`, `target`, `request.id` (o `job`/`workflow`) y `trace_id`/`span_id` si OpenTelemetry está activo.
- **Health check `/up`:** configurado en `src/app.rs` (`.health("/up")`) para que el balanceador de carga o Docker compruebe la disponibilidad sin contaminar las trazas.
- **OpenTelemetry:** activa la *feature* `"opentelemetry"` en `Cargo.toml` y define `OTEL_SERVICE_NAME` y `OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318` (por ejemplo con Jaeger en Docker). Laravel traza automáticamente peticiones HTTP, consultas SQL (sustituyendo literales por `?`), caché, Redis, jobs, workflows y llamadas HTTP salientes, propagando cabeceras W3C `traceparent`. Usa `#[tracing::instrument(skip_all, fields(inmueble.id = inmueble.id))]` para no filtrar datos personales en tus spans.

---

## 3. Business Intelligence con SQL analítico (`CE9d`, `CE9g`)

Calcular medias, agrupaciones y rankings trayendo miles de filas a memoria en Rust desperdicia red y CPU. El motor SQL está diseñado para resolver esas agregaciones con **CTEs (*Common Table Expressions*)** y **funciones de ventana (*window functions*)**:

```rust title="src/http/handlers/mercado_bi.rs"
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
```

- **Protección numérica:** `NULLIF(i.metros_cuadrados, 0)` evita errores de división por cero.
- **Portabilidad SQLite vs PostgreSQL:** la consulta real funciona en SQLite (validada por `endpoint_bi_mercado_calcula_ranking_por_ciudad`). Al ejecutarla sobre **PostgreSQL**, ten en cuenta que `ROUND(valor, 2)` requiere tipo `NUMERIC` (`CAST(... AS NUMERIC)`), no `REAL`/`double precision`; compruébalo en tu entorno Docker o bifurca según `connection.driver()`.
- **Separación OLTP / Read Model:** para no penalizar el tráfico transaccional cuando el catálogo crezca, cachea `/api/bi/mercado` con `cache::remember(...)` o crea una **vista materializada** en PostgreSQL refrescada mediante `#[schedule::tasks]`.

---

## 4. CI/CD con Cargo y frontend (`CE9h`)

El repositorio `inmobiliaria-laravel-rust` ya incluye un *workflow* real en `.github/workflows/ci.yml` que levanta **PostgreSQL 18 Alpine** como servicio y verifica tanto el backend Rust como el frontend React:

```yaml title=".github/workflows/ci.yml (extracto de pasos clave)"
# Job Rust (con servicio postgres:18-alpine y DATABASE_URL)
- run: cargo fmt --check
- run: cargo clippy --all-targets -- -D warnings
- run: cargo test

# Job Frontend (Node 24)
- run: npm ci
- run: npm run types:check
- run: npm run check
- run: npm run build
```

Además de los pasos de `.github/workflows/ci.yml`, en equipos profesionales conviene incorporar **`cargo audit`** para detectar vulnerabilidades conocidas (CVEs) en dependencias de `Cargo.lock`, y compilar el artefacto de despliegue con:

```bash
cargo build --release
npm run build
# En el servidor: binario + public/ + resources/views/ + storage/
# Ejecutar migraciones una sola vez antes de abrir tráfico:
./inmobiliaria-laravel-rust migrate --force
```

---

## 5. Auditoría OWASP Top 10 aplicada a `inmobiliaria-laravel-rust` (`CE9h`)

| Riesgo OWASP Top 10 | Qué ofrece Rust + Laravel for Rust v0.4 | Qué debes vigilar tú |
| :--- | :--- | :--- |
| **A01 · Control de acceso roto** | `#[policy]`, `#[validate(authenticated)]` / `authorize(...)` obligatorios en compilación | Llamar siempre a `user.authorize(...)` en cada mutación; no confiar en botones ocultos de React |
| **A02 · Fallos criptográficos** | `PasswordHash` (Bcrypt), `#[serde(skip)]`, `aws-lc-sys` TLS, tokens API con hash SHA-256 | Nunca guardar contraseñas en plano ni tokens sin hashear; rotar `APP_KEY` y usar HTTPS |
| **A03 · Inyección (SQLi / XSS)** | `db::query!` enlaza parámetros `{var}`; columnas tipadas `#[model]`; MiniJinja y React auto-escapan | Listas blancas para columnas dinámicas en `ORDER BY`; evitar `dangerouslySetInnerHTML` |
| **A04 · Diseño inseguro** | `ReferenciaCatastral` (DDD), `Throttle::per_minute(60)`, transacciones ACID y `#[workflow]` | Aplicar `Idempotency-Key` y `lock_for_update()` en ofertas y pagos críticos |
| **A05 · Configuración insegura** | `APP_DEBUG=false`, cabeceras y *trusted proxies* gestionados por el kernel | Restringir **`src/config/cors.rs`** (sustituir `Allowed::Any` por orígenes concretos) y no subir `.env` |
| **A06 · Componentes vulnerables** | `Cargo.lock` reproducible y mínima superficie con *features* de Cargo | Ejecutar **`cargo audit`** y `npm audit` en CI; vigilar actualizaciones de la beta `laravel-rust` `0.4.x` |
| **A07 · Fallos de autenticación** | Regeneración de sesión, `throttle` en `auth.attempt(...)`, `RememberToken`, `RequestGuard` | Exigir `BCRYPT_ROUNDS` adecuado en producción (≥ 10–12; `4` solo en tests) |
| **A08 · Integridad de software y datos** | `#[laravel::input(fills = ...)]` anti *mass assignment*, migraciones *forward-only* | Validar integridad de webhooks externos y no ejecutar migraciones concurrentes desde varios nodos |
| **A09 · Logs y monitorización** | `tracing` JSON con `request_id`, OpenTelemetry (sin parámetros SQL literales), `/up` | No incluir contraseñas, tokens ni datos personales en URLs, claves de caché o mensajes de log |
| **A10 · SSRF** | Cliente `laravel::http::client` explícito con `timeout()` | Nunca pasar URLs sin validar provenientes del usuario directamente a `client::get(...)` |

---

## Resumen de la unidad

- Has aislado reglas de negocio puras en `src/domain/mod.rs` siguiendo **SOLID**, **Arquitectura Hexagonal** y **DDD** (`ReferenciaCatastral`).
- Has relacionado los **20 conceptos de System Design** con piezas concretas del stack (`Throttle`, `laravel::cache`, `DB_READ_HOSTS`, `db::transaction`, `#[job]`, `#[workflow]` duradero, `tracing`/OpenTelemetry y `/up`).
- Has construido analítica **BI con SQL** (CTE + `RANK() OVER`) en `/api/bi/mercado`, revisado el pipeline **CI/CD** (`cargo fmt`, `clippy`, `audit`, `test`) y auditado la aplicación frente a **OWASP Top 10**.
- **Siguiente paso:** aborda los 7 retos finales de grado empresarial en el [Boletín UD9](../../ejercicios/ud09.md).
