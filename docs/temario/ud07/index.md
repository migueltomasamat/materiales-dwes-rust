---
hide:
  - navigation
---

# UD7. Desarrollo full-stack con Laravel for Rust

- **Resultado de aprendizaje asociado:** [RA8. Genera páginas web dinámicas analizando y utilizando tecnologías y frameworks del servidor web que añadan código al lenguaje de marcas](../../guia/resultados-aprendizaje/ra8.md) *(8 % del módulo)*
- **Temas clave:** `src/app.rs` · `routing` · `middleware` · `Valid<T>` · `Inertia v3 + React` · `relaciones` · `Authenticatable` · `#[policy]` · `#[factory]` · `mail` · `#[job]` · `#[schedule::tasks]`
- **Proyecto de referencia en clase:** `proyectos-rust/inmobiliaria-laravel-rust` (`DAWmobiliaria Rust`)
- **Práctica relacionada:** [Boletín de ejercicios UD7](../../ejercicios/ud07.md)

!!! tip "Servidor y cliente en un único proyecto"
    En esta unidad conectas la persistencia de [UD6](../ud06/index.md) con el resto del stack web de **Laravel for Rust v0.4 (beta)**: configuración central en `src/app.rs`, validación tipada, autorización por políticas, vistas **MiniJinja** e **Inertia v3 + React**, correo transaccional, colas asíncronas y tareas programadas.

!!! warning "Laravel for Rust v0.4 (beta)"
    Ten presentes las diferencias reales de **Laravel for Rust v0.4 (beta)** frente a **Laravel PHP 13**:

    - **Migraciones *forward-only*:** sin función `down()` ni *rollback*; los cambios se corrigen con nuevas migraciones o `migrate:fresh` en local.
    - **Sin *lazy loading*:** toda relación se precarga con `.with(...)` o `.load(...)`.
    - **Validación en compilación:** no existe `FormRequest`; se usa `#[laravel::input(fills = ...)]` junto con `Valid<T>` y una regla de autorización obligatoria (`anyone`, `authenticated` o `authorize(...)`).
    - **Vistas:** no existe **Blade**; la UI dinámica se construye con **Inertia v3 + React** (TypeScript, Tailwind CSS v4 y Vite Plus) y **MiniJinja** para la vista raíz (`resources/views/app.html`) y correos.
    - **Autorización y API:** permisos con **`#[policy]`** (verificados en compilación al pasar la función) y autenticación API mediante **`RequestGuard`** en lugar de Sanctum.
    - **Dependencias del sistema:** compilar `aws-lc-sys` requiere **`cmake` y compilador C**; el frontend Inertia necesita Node.js (`>=22.18.0` / `24.11.0+` / `>=26`).

    Consulta el estado detallado en **[Dudas de implementación en Rust](../../dudas-rust.md)**.

---

## 1. Ejecución servidor vs cliente y arquitectura full-stack (`CE8a`, `CE8b`)

En una aplicación web moderna conviven dos entornos de ejecución con responsabilidades estrictamente separadas:

| Responsabilidad | Servidor (`Rust` + `Laravel for Rust`) | Cliente (Navegador: `React` + `TypeScript`) |
| :--- | :--- | :--- |
| Enrutado, sesión y seguridad | Valida permisos (`#[policy]`), autentica usuarios, protege CSRF y decide qué datos enviar | Muestra enlaces, oculta botones sin permiso (solo UX) y renderiza la interfaz |
| Validación de formularios | Fuente única de verdad mediante `Valid<T>` (`422` en API / *redirect* con errores en web) | Retroalimentación inmediata y visualización de `errors` (incluyendo **Precognition**) |
| Datos y persistencia | Consulta PostgreSQL/SQLite, ejecuta transacciones y despacha `#[job]` | Recibe *props* JSON serializadas (sin campos `#[serde(skip)]`) |
| Renderizado | Entrega `app.html` en la primera visita y objetos JSON de página en las siguientes | Monta y actualiza los componentes React sin recargar toda la página |

!!! danger "La interfaz nunca sustituye al servidor"
    Ocultar un botón **Eliminar** en React usando una *prop* booleana mejora la experiencia de usuario, pero **no protege el endpoint**. Toda acción mutadora debe verificar autenticación (`Authenticated<User>`) y autorización (`user.authorize(InmueblePolicy::delete, &inmueble).await?`) en el servidor.

---

## 2. Arranque central en `src/app.rs` y ciclo de vida (`CE8c`, `CE8g`)

A diferencia de aplicaciones que reparten la configuración en múltiples archivos de arranque, **`inmobiliaria-laravel-rust`** declara toda su composición en `src/app.rs`:

```rust title="src/app.rs"
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
```

<iframe class="anatomy-embed" src="../../assets/ud07/ciclo-laravel-rust.html" title="Ciclo de vida de una petición HTTP en Laravel Rust" loading="lazy"></iframe>

Cuando llega una petición HTTP, atraviesa en orden:

1. **Kernel HTTP:** elimina cabeceras *forwarded* no confiables, asigna un **Request ID** para correlación de logs y prepara el contexto (`laravel::config()`, reloj, URL).
2. **Middleware global:** valida `Host`, gestiona CORS, recorta espacios en cadenas y transforma campos vacíos a `null`, además del *method spoofing* de formularios HTML (`POST` → `PUT`/`DELETE`).
3. **Router:** decide si coincide con `src/routes/web.rs`, `src/routes/api.rs`, un fichero estático en `public/` o el `fallback` (`404`).
4. **Grupo de middleware del fichero de rutas:**
   - Las rutas `web` descifran cookies, inician sesión, validan CSRF y ejecutan `HandleInertiaRequests`.
   - Las rutas `api` **no** ejecutan sesión ni cookies ni CSRF (son *stateless*).
5. **Middleware específico de ruta y *extractors*:** por ejemplo `Throttle::per_minute(60)`, `Authenticate::via::<ApiTokens>()`, `Query<T>`, `Valid<T>` y *Route Model Binding*.
6. **Handler y respuesta:** si el handler devuelve `Err(...)` o entra en pánico, Laravel lo convierte en respuesta HTTP (`404`, `422`, `403`, `500`) y el flujo vuelve hacia atrás por los middlewares antes de responder.

### Rutas web y middleware propio

```rust title="src/routes/web.rs"
use laravel::prelude::*;

use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.fallback(async || laravel::abort(404));
}
```

Un middleware propio se declara con la macro `#[middleware]`, como `example_middleware` en `src/http/middleware/mod.rs`:

```rust title="src/http/middleware/mod.rs"
use laravel::http::{Next, middleware};
use laravel::prelude::*;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
```

---

## 3. Validación tipada con `#[laravel::input]`, `Valid<T>` y `Query<T>` (`CE8e`)

En lugar de validar arrays dinámicos o clases `FormRequest`, Laravel for Rust define **structs de entrada** que se deserializan, transforman, autorizan y validan **antes** de que se ejecute el cuerpo del handler.

En `src/http/handlers/inmuebles.rs` tienes los dos extractors reales:

```rust title="src/http/handlers/inmuebles.rs (Query<T> y Valid<T>)"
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
```

Por qué este diseño previene errores de seguridad clásicos:

1. **Autorización obligatoria en compilación:** todo struct validado desde HTTP debe declarar `#[validate(anyone)]`, `#[validate(authenticated)]`, `#[validate(authorize(Policy::metodo, route))]` o implementar `ValidatesRequest`. Sin eso, **no compila**.
2. **Protección contra *Mass Assignment*:** `fills = Inmueble` indica las únicas columnas que puede rellenar `create!(Inmueble { user_id: user.id, ..form })`. Si el atacante envía `"user_id": 1` o `"disponible": false` en el cuerpo JSON, se ignoran.
3. **Transformación previa:** `#[transform(uppercase)]` normaliza `referencia_catastral` *antes* de comprobar `unique(Inmueble::referencia_catastral)` y de entregar el valor al handler.
4. **Respuesta adaptativa:** si falla `Valid<T>`, una ruta `api` (o petición que espera JSON) recibe `422 Unprocessable Content` con `message` y `errors`; un formulario `web` o Inertia redirige atrás conservando errores e *old input*.
5. **Orden de parámetros:** `Valid<T>` consume el cuerpo de la petición, por lo que debe ser el **último argumento** del handler. Si además necesitas leer `Request`, utiliza `ValidRequest<T>`.

---

## 4. Vistas MiniJinja e Inertia v3 + React (`CE8c`, `CE8d`, `CE8f`)

En `inmobiliaria-laravel-rust` no existe Blade. Tienes dos mecanismos complementarios:

- **Vistas MiniJinja (`resources/views/*.html`):** sintaxis Jinja con **auto-escape HTML** (`{{ name }}`). Se usan para la **vista raíz** de Inertia (`resources/views/app.html`), plantillas de correo (`mail.rs`) o páginas servidor ligeras (con `view("nombre", data! { ... })`).
- **Inertia v3 + React (`resources/js/pages/*.tsx`):** tu handler de Rust devuelve un `Page` con `inertia::render(...)` y React recibe esas *props* directamente sin tener que construir una API paralela para la web.

### Piezas reales de Inertia en `inmobiliaria-laravel-rust`

**1. Middleware que comparte estado global (`src/http/middleware/handle_inertia_requests.rs`):**

```rust title="src/http/middleware/handle_inertia_requests.rs"
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
```

**2. Vista raíz MiniJinja (`resources/views/app.html`):**

```html title="resources/views/app.html"
<!DOCTYPE html>
<html lang="en">
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        {{ vite_react_refresh() }}
        {{ vite("resources/js/app.tsx", "resources/js/pages/" ~ page.component ~ ".tsx") }}
        {{ inertia_head }}
    </head>
    <body class="antialiased">
        {{ inertia }}
    </body>
</html>
```

**3. Handler en Rust (`src/http/handlers/welcome.rs`):**

```rust title="src/http/handlers/welcome.rs"
use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("Welcome", props! { laravelVersion => laravel::VERSION })
}
```

**4. Página React (`resources/js/pages/Welcome.tsx` + TypeScript):**

El paquete `package.json` combina `@inertiajs/react` (`^3.11.0`), `react` (`^19.3.0`), `tailwindcss` (`^4.3.3`) y `vite-plus`. El componente recibe `{ laravelVersion }` tipado con TypeScript.

### Carga diferida y formularios en Inertia v3

- **Props diferidas y bajo demanda:** para datos pesados (como analíticas o listados largos), envuelve la consulta en `inertia::defer(async move || { ... })` con `<Deferred data="...">` en React, o en `inertia::optional(...)` con `<WhenVisible>`.
- **Formularios con errores automáticos:** `<Form action="/inmuebles" method="post">` recibe `errors` directamente tras una redirección de validación fallida, y `useForm` soporta validación en vivo **Precognition** activando `.precognitive()` en la ruta.
- **Entorno de desarrollo conjunto:** `npm run dev` lanza en paralelo servidor Rust (`nodemon` + `cargo run`), *worker* de colas (`cargo run --quiet -- queue:work`) y Vite (`vp dev`).

!!! note "Fuentes externas en la plantilla inicial"
    La plantilla de arranque de `laravel-rust` en `resources/views/app.html` incluye un enlace a `fonts.bunny.net`. En aulas o redes aisladas sin acceso externo, puedes eliminarlo o alojar las tipografías en `public/`.

---

## 5. Relaciones 1:1, 1:N y N:M (`CE8c`, `CE8f`)

En `inmobiliaria-laravel-rust` ya están implementadas relaciones **1:1** y **1:N**:

- **1:1 (`Inmueble` ↔ `Perfil`):** en `inmuebles`, `#[has_one] pub perfil: HasOne<Option<Perfil>>`; en `perfiles`, `inmueble_id` lleva restricción `.unique()` y `#[belongs_to] pub inmueble: BelongsTo<Inmueble>`.
- **1:N (`Provincia` → `Ciudad` → `Inmueble` y `User` → `Inmueble` / `Oferta`):** el lado padre declara `#[has_many]` y el lado hijo `#[belongs_to]`.

### Extensión N:M con `#[belongs_to_many]`

Si deseas añadir etiquetas a los inmuebles (p. ej. `terraza`, `piscina`, `cerca-metro`), define una tabla pivote en orden alfabético (`etiqueta_inmueble`) y declara `#[belongs_to_many]`:

```rust title="Ejemplo de extensión N:M (no incluida aún en el repo base)"
// Migración: database/migrations/2026_12_20_100000_create_etiquetas_tables.rs
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("etiquetas", |table| {
            table.id();
            table.string("nombre").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("etiqueta_inmueble", |table| {
            table.foreign_id("etiqueta_id").references("etiquetas").cascade_on_delete();
            table.foreign_id("inmueble_id").references("inmuebles").cascade_on_delete();
            table.unique(["etiqueta_id", "inmueble_id"]);
        })
        .await
}

// En src/models/inmueble.rs:
// #[belongs_to_many]
// pub etiquetas: BelongsToMany<Etiqueta>,
//
// Uso:
// inmueble.etiquetas().attach(&etiqueta).await?;
// inmueble.etiquetas().sync(&ids_etiquetas).await?;
// let etiquetas = inmueble.etiquetas().query().order_by(Etiqueta::nombre).get().await?;
```

Si la tabla pivote guarda columnas extra (como un valor o prioridad), puedes definir un modelo intermedio con `BelongsToMany<Etiqueta, MiPivote>` y actualizarla con `update_join_row(..., joined!(...))`.

---

## 6. Autenticación (`Authenticatable`) y autorización (`#[policy]`) (`CE8d`, `CE8e`)

### 6.1. Modelo `User` seguro por diseño

```rust title="src/models/user.rs"
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub role: String,
    #[serde(skip)]
    pub api_token: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub inmuebles: HasMany<Inmueble>,
}
```

- Ni `PasswordHash` ni `RememberToken` implementan `Serialize`: el proyecto **no compila** si olvidas `#[serde(skip)]`, impidiendo fugas accidentales de hashes en respuestas JSON o *props* de Inertia.
- El *guard* de sesión se registra en `src/app.rs` con `auth.session::<model::Users<User>>()`. En formularios de login usa `auth.attempt(&form.email, &form.password).remember(form.remember).throttle(Limit::per_minute(5)).await?`, y al cerrar sesión `auth.logout().await?` junto con `inertia.clear_history()`.
- Para las rutas protegidas por sesión se añade el middleware `Authenticate` (y `RedirectIfAuthenticated` para `/login` y `/register`), anotando los handlers de referencia con `#[laravel::auth::page(login)]` y `#[laravel::auth::page(home)]`.

### 6.2. Autorización tipada con `#[policy]`

Las reglas de acceso sobre modelos se agrupan en un bloque `impl` anotado con `#[policy]`:

```rust title="src/models/inmueble.rs (InmueblePolicy)"
pub struct InmueblePolicy;

#[policy]
impl InmueblePolicy {
    pub fn before(user: &User) -> Option<bool> {
        if user.es_admin() {
            Some(true)
        } else {
            None
        }
    }

    pub fn create(user: &User) -> bool {
        user.role == "agente"
    }

    pub fn update(user: &User, inmueble: &Inmueble) -> bool {
        user.id == inmueble.user_id
    }

    pub fn delete(user: &User, inmueble: &Inmueble) -> bool {
        user.id == inmueble.user_id
    }
}
```

- `before` devuelve `Some(true)` para administradores (acceso directo), `Some(false)` para denegar o `None` para delegar en el método concreto (`create`, `update`, `delete`).
- En un handler se comprueba pasando **la propia función**: `user.authorize(InmueblePolicy::delete, &inmueble).await?` (o `user.can(...)` para compartir booleanos con Inertia). Un nombre de permiso mal escrito es un error de compilación.
- También puedes autorizar directamente un formulario con `#[validate(authorize(InmueblePolicy::update, route("inmueble")))]` y devolver mensajes personalizados o `404` encubierto mediante `Access::deny("...")` o `Access::deny_as_not_found()`.

---

## 7. Factorías (`#[factory]`) y *seeders* reproducibles (`CE8g`)

Las factorías generan datos sintéticos consistentes para pruebas y carga inicial de desarrollo:

```rust title="src/models/user.rs (UserFactory con estados)"
#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: "agente",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role("admin"))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
```

Y el *seeder* por defecto vive en `database/seeders/mod.rs`:

```rust title="database/seeders/mod.rs"
use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}
```

En `inmobiliaria-laravel-rust` también tienes `ProvinciaFactory`, `CiudadFactory` e `InmuebleFactory` (esta última genera referencias catastrales de 20 caracteres únicas).

---

## 8. Correo transaccional, colas `#[job]` y tareas `#[schedule::tasks]` (`CE8f`, `CE8g`)

### 8.1. Correo transaccional (`laravel::mail`)

Un correo se modela como un `struct` que deriva `Mailable` y renderiza una plantilla MiniJinja en `resources/views/mail/<nombre-en-kebab-case>.html` (generando automáticamente la versión en texto plano):

```rust title="Ejemplo de Mailable en src/mail.rs"
use laravel::mail::{self, Mailable};

#[derive(Mailable)]
#[mail(subject = "Nueva oferta recibida para {titulo_inmueble}")]
pub struct OfertaRecibida {
    pub titulo_inmueble: String,
    pub importe: i64,
}

// Envío desde handler o job (con MAIL_MAILER=log se registra sin enviar):
// mail::to(&agente).send(OfertaRecibida { titulo_inmueble, importe }).await?;
```

!!! warning "Sin transporte SMTP integrado por defecto"
    A diferencia de PHP Laravel, `laravel-rust` v0.4 **no incluye transporte SMTP** de fábrica. Incluye los *mailers* **`log`** (por defecto en local y tests), **`resend`** (`RESEND_API_KEY`), **`ses`** (*feature* `ses`) y **`failover`** (intenta un proveedor secundario si el primero falla). Si necesitas SMTP en producción, debes implementar un transporte propio.

### 8.2. Colas asíncronas con `#[job]`

Las operaciones lentas o dependientes de servicios externos no deben bloquear la respuesta HTTP. En `inmobiliaria-laravel-rust`, al crear un inmueble se despacha `SincronizarCatastro`:

```rust title="src/jobs/sincronizar_catastro.rs"
use laravel::http::client;
use laravel::queue::{Queueable, job};
use laravel::time::ToSpan;

#[derive(Queueable)]
pub struct SincronizarCatastro {
    pub inmueble_id: i64,
    pub referencia_catastral: String,
}

#[job]
impl SincronizarCatastro {
    pub async fn handle(self) -> laravel::Result<()> {
        let url = format!(
            "https://catastro.ejemplo.daw/api/v1/parcelas/{}",
            self.referencia_catastral
        );

        let respuesta = client::get(&url).timeout(5.seconds()).await?;

        tracing::info!(
            inmueble_id = self.inmueble_id,
            referencia = %self.referencia_catastral,
            status = respuesta.status().as_u16(),
            "Sincronización catastral completada"
        );

        Ok(())
    }
}
```

- El backend de cola se elige con `QUEUE_CONNECTION` (`database`, `redis`, `sqs`, `sync` o `discard`). La tabla `jobs` (y `failed_jobs`, `job_batches`) se crea mediante `laravel::queue::tables!()` en la migración `000003`.
- En desarrollo/tests se usa `QUEUE_CONNECTION=sync` (o `queue::fake()` en tests). En producción se ejecuta un proceso *worker* independiente con `./inmobiliaria-laravel-rust queue:work` (o `cargo run --quiet -- queue:work`).

### 8.3. Tareas programadas con `#[schedule::tasks]`

En `src/console/mod.rs` puedes definir tareas recurrentes en código versionado en Git (sin mantener decenas de líneas en el *crontab* del servidor):

```rust title="Ejemplo de planificación en src/console/mod.rs"
use laravel::db;
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(desactivar_ofertas_expiradas).daily_at("03:00");
    // También admite schedule.job(MiJob).hourly() o schedule.command("...").daily()
}

async fn desactivar_ofertas_expiradas() -> laravel::Result<()> {
    db::query!("UPDATE ofertas SET estado = 'expirada' WHERE estado = 'pendiente'")
        .update()
        .await?;
    Ok(())
}
```

Para inspeccionar y ejecutar el planificador: `laravel schedule:list`, `laravel schedule:work` (en local) y una única entrada cron `* * * * * cd /ruta && ./app schedule:run` en producción (todas las frecuencias se evalúan en **UTC**).

---

## Resumen de la unidad

- Has comprendido el reparto de responsabilidades servidor/cliente y el ciclo completo de una petición en `src/app.rs`.
- Has aplicado validación tipada (`Valid<T>`, `#[laravel::input(fills = ...)]`, `Query<T>`) con autorización obligatoria en tiempo de compilación.
- Has integrado **MiniJinja** e **Inertia v3 + React** compartiendo estado desde `HandleInertiaRequests`.
- Has reforzado la seguridad con `Authenticatable` (`#[serde(skip)]`) y `#[policy]`, y aprendido a modelar factorías, *seeders*, correo (`Mailable`), colas (`#[job]`) y tareas (`#[schedule::tasks]`).
- **Siguiente paso:** practica estos conceptos en el [Boletín UD7](../../ejercicios/ud07.md) y avanza hacia las APIs REST en [UD8](../ud08/index.md).
