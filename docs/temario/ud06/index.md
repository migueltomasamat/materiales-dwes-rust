---
hide:
  - navigation
---

# UD6. Acceso a datos: `rusqlite` y Laravel for Rust

- **Resultado de aprendizaje asociado:** [RA6. Desarrolla aplicaciones web de acceso a almacenes de datos, aplicando medidas para mantener la seguridad y la integridad de la información](../../guia/resultados-aprendizaje/ra6.md) *(10 % del módulo)*
- **Temas clave:** `rusqlite` · `sentencias-preparadas` · `async-await` · `sqlite` · `postgresql` · `migraciones-forward-only` · `#[model]` · `db::query!` · `eager-loading` · `transacciones-acid` · `json-nosql`
- **Proyectos de referencia en clase:** `proyectos-rust/netflix-rust/` *(1–2 sesiones iniciales con `rusqlite`)* → `proyectos-rust/inmobiliaria-laravel-rust/` (`DAWmobiliaria Rust`)
- **Práctica relacionada:** [Boletín de ejercicios UD6](../../ejercicios/ud06.md)

!!! tip "Itinerario en 3 fases de UD6"
    1. **1–2 sesiones de SQL directo sin ORM (`rusqlite` en `netflix-rust`):** sustituimos `AlmacenMemoria` por `RepositorioSqlite` usando el mismo `trait RepositorioCatalogo` de UD4, practicando sentencias preparadas (`?1`), defensa real frente a SQL Injection y columnas `BLOB`.
    2. **1 sesión puente de `async/await` y Tokio:** comparamos `async/await` de JavaScript (DWEC) con `.await?` en Rust antes de abrir Laravel for Rust.
    3. **Resto de UD6 en `inmobiliaria-laravel-rust` (Laravel for Rust v0.4):** migraciones *forward-only*, modelos tipados `#[model]`, carga `.with(...)` sin N+1, `db::query!`, transacciones ACID y columnas JSON (`db::Json`) frente a NoSQL.

---

## 0. Arranque práctico: `rusqlite` en `netflix-rust` y puente `async/await`

### 0.1 Persistencia SQLite de bajo nivel con `rusqlite` (`CE6a`, `CE6b`, `CE6c`, `CE6f`)

Antes de usar un ORM, conviene ver qué ocurre en la capa más cercana a SQL. Gracias a que en **UD4** desacoplamos el catálogo detrás del contrato **`trait RepositorioCatalogo`**, podemos añadir **`rusqlite` (SQLite embebido y síncrono, cero Docker)** en `proyectos-rust/netflix-rust/src/storage/sqlite.rs` sin cambiar una sola línea de `domain/`:

```rust title="proyectos-rust/netflix-rust/src/storage/sqlite.rs (sentencias preparadas y BLOB)"
pub struct RepositorioSqlite {
    conn: Mutex<Connection>,
}

// 1. Sentencia preparada con parámetros ?1 y ?2 (inmune a SQL Injection "' OR '1'='1")
let mut stmt = conn.prepare(
    "SELECT id, titulo, director, genero, clasificacion, anio, duracion_min, sinopsis
     FROM peliculas
     WHERE (?1 IS NULL OR genero = ?1)
       AND (?2 IS NULL OR LOWER(titulo) LIKE ?2)
     ORDER BY id ASC",
)?;
let filas = stmt.query_map(params![gen_param, q_param], |row| { /* ... */ })?;

// 2. Inserción parametrizada + columna BLOB para carátulas
conn.execute(
    "UPDATE peliculas SET caratula = ?1 WHERE id = ?2",
    params![bytes, id as i64],
)?;
```

- **Nunca concatenes texto del usuario en SQL (`format!("... WHERE titulo = '{q}'")`):** un valor como `' OR '1'='1` altera la consulta y vuelca toda la tabla. Al pasar `params![gen_param, q_param]`, SQLite trata el texto siempre como **dato literal**, nunca como instrucción SQL (verificado en `tests/catalogo_tests.rs::repositorio_sqlite_sentencias_preparadas_y_blob`).
- **Columna `BLOB` frente a ficheros en disco:** `guardar_caratula` demuestra cómo almacenar bytes binarios en una tabla, aunque en producción (`inmobiliaria-laravel-rust`) preferiremos guardar las imágenes en disco/almacenamiento y almacenar solo la ruta en la base de datos.

### 0.2 Puente rápido (1 sesión): de `async/await` en JavaScript a Tokio en Rust

Al pasar de `netflix-rust` (síncrono) a **`inmobiliaria-laravel-rust`** (**Laravel for Rust** sobre **Tokio + Axum**), verás `async fn` y `.await?` en casi todos los handlers, migraciones y consultas. Si ya conoces `async`/`await` y `Promise` en **JavaScript (DWEC)**, el salto es inmediato:

| Concepto | JavaScript (DWEC) | Rust + Tokio (UD6–UD9) |
| :--- | :--- | :--- |
| Función asíncrona | `async function listar() { ... }` | `pub async fn index() -> laravel::Result<...>` |
| Esperar resultado | `const res = await fetch('/api');` | `let filas = Inmueble::all().await?;` *(el `.await` va al final)* |
| Cuándo empieza | `Promise` empieza en cuanto se llama (**eager**). | `Future` es **perezoso** (*lazy*): no hace nada hasta `.await` (el compilador avisa si lo olvidas). |
| Hilos | 1 hilo (*event loop*). | Varios hilos *worker* compartidos por miles de tareas ligeras. |

<iframe class="anatomy-embed" src="../../assets/ud06/async-tokio-eventloop.html" title="De async/await en JavaScript a Tokio en Rust" loading="lazy"></iframe>

**Las 3 reglas prácticas para UD6–UD9 (sin entrar en `Pin`, `Waker` ni `Future::poll`):**

1. **No bloquees el hilo de Tokio:** dentro de un `async fn`, nunca llames a `std::thread::sleep` ni cálculos CPU pesados directamente; usa `tokio::time::sleep` o `tokio::task::spawn_blocking`.
2. **No cruces un `.await` con un candado de `std::sync` abierto:** libera el *guard* (`drop(guard)`) antes de hacer `.await`.
3. **Recuerda `.await?`:** si llamas a `Inmueble::query().get()` sin `.await`, la consulta nunca llega a enviarse a la base de datos.

---

!!! warning "Laravel for Rust v0.4 (beta)"
    **Laravel for Rust v0.4** está en fase **beta** (en este proyecto se fija la serie `0.4` en `Cargo.toml` y `Cargo.lock`). Ten muy presentes sus diferencias reales frente a **Laravel PHP 13**:

    - **Migraciones *forward-only*:** no existe método `down()` ni comando de *rollback*; en producción los cambios se corrigen con una nueva migración hacia delante (en local se reconstruye con `migrate:fresh`).
    - **Sin *lazy loading*:** las relaciones nunca se cargan mágicamente en segundo plano al leer un campo; debes pedirlas de forma explícita con `.with(...)` (o `.load(...)`).
    - **Drivers nativos (sin `sqlx`):** desde v0.3 el framework no usa `sqlx`, sino drivers nativos activados mediante *features* de Cargo (`database-postgres`, `database-sqlite`, `database-mysql`).
    - **Validación y autorización en compilación:** los formularios usan `Valid<T>` + `#[laravel::input(fills = ...)]` y los permisos usan `#[policy]` (se tratan en UD7).
    - **API *stateless*:** en lugar de Sanctum, la API emplea `RequestGuard` con `Authenticate::via::<...>()` (se trata en UD8).
    - **Compilación nativa:** `aws-lc-sys` (TLS/criptografía) requiere tener instalados **`cmake` y un compilador C** en el equipo o contenedor Docker.

    Consulta todas las decisiones pedagógicas y riesgos de la beta en **[Dudas de implementación en Rust](../../dudas-rust.md)**.

---

## 1. Tecnologías de acceso a almacenes de datos (`CE6a`)

Una aplicación web en servidor necesita persistir información más allá del ciclo de vida de una petición o de la memoria RAM del proceso. En **`inmobiliaria-laravel-rust`** elegimos el motor de base de datos mediante ***features* de Cargo** en `Cargo.toml` para compilar únicamente los drivers que realmente utiliza la aplicación:

```toml title="proyectos-rust/inmobiliaria-laravel-rust/Cargo.toml (fragmento)"
[package]
name = "inmobiliaria-laravel-rust"
version = "0.1.0"
edition = "2024"
rust-version = "1.99"
publish = false

[lib]
name = "app"

[dependencies]
laravel-rust = { version = "0.4", features = ["database-postgres", "database-sqlite", "redis", "sqs"] }
```

| Feature de `laravel-rust` | Motores soportados | Uso habitual en `DAWmobiliaria Rust` |
| :--- | :--- | :--- |
| `database-sqlite` | **SQLite** (embebida, archivo único o `:memory:`) | Desarrollo rápido en aula y tests paralelos aislados (`src/testing.rs`) |
| `database-postgres` | **PostgreSQL** (cliente-servidor ACID completo) | Entorno Docker y producción con alta concurrencia y consultas analíticas |
| `database-mysql` | **MySQL y MariaDB** (usar esquema `mariadb://` para MariaDB) | Compatibilidad con infraestructuras heredadas |
| `redis` | **Redis** (clave-valor en memoria) | Caché compartida, *rate limiting* distribuido y colas de alta velocidad |

!!! note "¿Por qué SQLite en tests y PostgreSQL en producción?"
    **SQLite** almacena toda la base de datos en un único fichero o en memoria (`sqlite::memory:`) sin levantar ningún servidor externo. **PostgreSQL** añade bloqueo por fila (`SELECT ... FOR UPDATE`), índices parciales/concurrentes (`online()`), tipos `TIMESTAMPTZ`/`NUMERIC`/`JSONB` nativos y réplicas de lectura. Mantener ambas *features* activas permite ejecutar decenas de pruebas en milisegundos sin perder rigor en el entorno real.

---

## 2. Configuración y conexiones en `inmobiliaria-laravel-rust` (`CE6b`)

La configuración de conexiones vive en `src/config/database.rs` y parte de `Database::from_env(env)` para leer `DB_CONNECTION`, `DATABASE_URL`, `DB_MAX_CONNECTIONS` y `DB_TIME_PRECISION` desde las variables de entorno o `.env`:

```rust title="src/config/database.rs"
use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel"),
        )
        .apply_env(env);

    database
}
```

### Variables de entorno habituales

```ini title="Ejemplo de configuración .env"
# PostgreSQL (Docker / producción)
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres:password@127.0.0.1:5432/laravel
DB_MAX_CONNECTIONS=20

# SQLite local en archivo (modo lectura/escritura/creación + WAL)
# DB_CONNECTION=sqlite
# DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal
```

- El **pool de conexiones** mantiene hasta **10 conexiones** por defecto y se abre de forma **perezosa** en la primera consulta (un servidor de BD caído no impide arrancar la aplicación hasta que algo consulta).
- En los **tests automatizados** (`src/testing.rs`), la aplicación sobreescribe `DB_CONNECTION=sqlite` y `DATABASE_URL=sqlite::memory:` junto a `.refresh_database()`, garantizando aislamiento total entre pruebas ejecutadas en paralelo.
- El framework selecciona el driver a partir del esquema de la URL (`postgres://`, `mysql://`, `mariadb://` o `sqlite:`).

!!! danger "Credenciales y modo depuración"
    Nunca subas `.env` ni contraseñas reales a Git. Usa `.env.example` como plantilla sin secretos y verifica que `APP_DEBUG=false` en producción para que los errores internos de BD no se filtren al cliente HTTP.

---

## 3. Migraciones *forward-only* compiladas en el binario (`CE6e`, `CE6g`)

En Laravel for Rust, cada migración es un **fichero `.rs` dentro de `database/migrations/`** que se **compila directamente dentro del binario** de la aplicación mediante la macro `laravel::db::migrations!`:

```rust title="src/app.rs (registro de migraciones y schema dump)"
laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        // ...
}
```

Para que Cargo detecte migraciones recién añadidas o eliminadas, el proyecto incluye `build.rs` con `cargo::rerun-if-changed=database/migrations` (y `database/schema`).

<iframe class="anatomy-embed" src="../../assets/ud06/laravel-rust-modelos-migraciones.html" title="Migraciones forward-only y modelos tipados en Laravel Rust" loading="lazy"></iframe>

### ¿Por qué son *forward-only* (sin `down()`)?

Deshacer una migración en producción eliminando tablas o columnas arriesga datos reales de clientes. Por eso **no existe función `down()` ni comando de *rollback***. Cuando necesitas cambiar o revertir un cambio ya desplegado:

1. **En producción o rama compartida:** nunca edites ni renombres una migración ya ejecutada (Laravel las identifica por su nombre de fichero sin `.rs`). Crea una nueva migración correctiva con `laravel make:migration`.
2. **En desarrollo local antes del despliegue:** puedes editar la migración y reconstruir toda la BD desde cero con `laravel migrate:fresh --seed`.

| Aspecto | Laravel PHP 13 | Laravel for Rust v0.4 beta |
| :--- | :--- | :--- |
| Formato de migración | Clases PHP interpretadas (`up()` / `down()`) | Funciones Rust `pub async fn migrate(tx: &mut Transaction<'_>)` compiladas en el binario |
| Reversión | `php artisan migrate:rollback` | **Sin `rollback`:** nueva migración correctiva hacia delante |
| Tablas del framework | Archivos publicados/copiados | Macros directas: `laravel::queue::tables!()`, `laravel::cache::tables!()`, `laravel::session::table!()`, `laravel::workflow::tables!()` |
| Migración no transaccional | `$withinTransaction = false` | Aceptar `db: &Connection` en lugar de `tx: &mut Transaction<'_>` (útil para `.online()` en PostgreSQL) |
| Aplastar migraciones (*squash*) | `schema:dump` en disco | `laravel schema:dump --prune` embebido con `laravel::db::schema!("database/schema")` |

### Esquema real de `inmobiliaria-laravel-rust`

Las migraciones `000000`–`000003` crean las tablas base del framework (`users`, `sessions`, `cache`, `jobs`). La migración de dominio `0001_01_01_000004_create_inmobiliaria_tables.rs` amplía `users` y define las cinco tablas de la inmobiliaria dentro de una **única transacción**:

```rust title="database/migrations/0001_01_01_000004_create_inmobiliaria_tables.rs"
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("agente");
            table.string("api_token").length(64).nullable().unique();
        })
        .await?;

    tx.schema()
        .create("provincias", |table| {
            table.id();
            table.string("nombre").unique();
            table.string("codigo_ine").length(2).unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("ciudades", |table| {
            table.id();
            table
                .foreign_id("provincia_id")
                .references("provincias")
                .cascade_on_delete();
            table.string("nombre");
            table.string("codigo_postal").length(5);
            table.timestamps();

            table.index(["provincia_id", "nombre"]);
        })
        .await?;

    tx.schema()
        .create("inmuebles", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("ciudad_id")
                .references("ciudades")
                .cascade_on_delete();
            table.string("referencia_catastral").length(20).unique();
            table.string("titulo");
            table.text("descripcion").nullable();
            table.string("tipo").default("piso");
            table.string("operacion").default("venta");
            table.big_integer("precio");
            table.integer("metros_cuadrados");
            table.integer("habitaciones").default(2);
            table.boolean("disponible").default(true);
            table.timestamps();

            table.index(["ciudad_id", "operacion", "precio"]);
        })
        .await?;

    tx.schema()
        .create("perfiles", |table| {
            table.id();
            table
                .foreign_id("inmueble_id")
                .unique()
                .references("inmuebles")
                .cascade_on_delete();
            table.string("certificado_energetico").length(2).default("C");
            table.string("orientacion").default("sur");
            table.boolean("garaje").default(false);
            table.boolean("ascensor").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("ofertas", |table| {
            table.id();
            table
                .foreign_id("inmueble_id")
                .references("inmuebles")
                .cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("importe");
            table.string("estado").default("pendiente");
            table.text("comentario").nullable();
            table.timestamps();

            table.index(["inmueble_id", "estado"]);
        })
        .await
}
```

Observa dos detalles importantes de diseño:

1. **Integridad referencial:** las claves foráneas usan `.references("...")` (necesario cuando el plural español no sigue la regla inglesa) o `.constrained()` (para `users`), con `.cascade_on_delete()`.
2. **Índices compuestos desde el inicio:** `["ciudad_id", "operacion", "precio"]` en `inmuebles` y `["inmueble_id", "estado"]` en `ofertas` aceleran los filtros más frecuentes.

### Comandos habituales de migración

```bash
# Ejecutar migraciones pendientes (en producción usar el binario compilado con --force)
laravel migrate
./inmobiliaria-laravel-rust migrate --force

# Consultar qué migraciones se han ejecutado y en qué lote (batch)
laravel migrate:status

# Reconstruir la base de datos local desde cero y ejecutar el seeder por defecto
laravel migrate:fresh --seed

# Crear una nueva migración con marca temporal UTC
laravel make:migration add_planta_to_inmuebles_table

# Compactar migraciones acumuladas en database/schema/<conexion>-schema.sql
laravel schema:dump --prune
```

!!! info "Nota sobre DDL en MySQL/MariaDB"
    En PostgreSQL y SQLite, si `migrate(tx)` falla a mitad, toda la migración se revierte limpiamente. En MySQL/MariaDB, sentencias DDL como `CREATE TABLE` provocan un *commit* implícito, por lo que conviene dejar un solo cambio de tabla por fichero de migración.

---

## 4. Modelos tipados con `#[model]` (`CE6c`, `CE6e`)

En lugar de clases dinámicas con propiedades mágicas, cada tabla se representa con un `struct` de Rust anotado con `#[model]`. La macro deriva automáticamente `Clone`, `Debug` y `Serialize`, y genera **constantes de columna tipadas** (`Inmueble::precio`, `Inmueble::operacion`, `Inmueble::disponible`): si intentas comparar `Inmueble::precio.le("barato")`, **el código no compila**.

```rust title="src/models/inmueble.rs (modelo y relaciones)"
use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::time::Timestamp;

use crate::models::{Ciudad, Oferta, Perfil, User};

#[model(table = "inmuebles")]
pub struct Inmueble {
    pub id: i64,
    pub user_id: i64,
    pub ciudad_id: i64,
    pub referencia_catastral: String,
    pub titulo: String,
    pub descripcion: Option<String>,
    #[default]
    pub tipo: String,
    #[default]
    pub operacion: String,
    pub precio: i64,
    pub metros_cuadrados: i32,
    #[default]
    pub habitaciones: i32,
    #[default]
    pub disponible: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,

    #[belongs_to]
    pub ciudad: BelongsTo<Ciudad>,

    #[has_one]
    pub perfil: HasOne<Option<Perfil>>,

    #[has_many]
    pub ofertas: HasMany<Oferta>,
}
```

- **`#[model(table = "...")]`:** obligatorio cuando la pluralización automática en inglés no coincide con el español (p. ej. `ciudades`, `provincias`, `inmuebles`, `perfiles`, `ofertas`).
- **`#[default]`:** marca columnas con valor por defecto en la BD para poder omitirlas en `create!` y recibir de vuelta el valor asignado por el motor.
- **`Option<T>`:** mapea columnas `NULL` de forma segura sin valores mágicos.
- **Campos de relación:** `BelongsTo<T>`, `HasOne<Option<T>>` y `HasMany<T>` no son columnas físicas; permanecen sin cargar hasta que se solicitan con `.with(...)` o `.load(...)`.
- **Timestamps automáticos:** `created_at` y `updated_at` (`laravel::time::Timestamp`) se rellenan en `create!` y `updated_at` se actualiza en cada modificación del modelo.

### Relaciones y modelos del proyecto

| Modelo | Tabla | Relaciones declaradas | Otros atributos |
| :--- | :--- | :--- | :--- |
| `User` | `users` | `#[has_many] inmuebles: HasMany<Inmueble>` | `#[derive(Authenticatable)]`, `#[serde(skip)]` en `password`, `remember_token`, `api_token` |
| `Provincia` | `provincias` | `#[has_many] ciudades: HasMany<Ciudad>` | `ProvinciaFactory` |
| `Ciudad` | `ciudades` | `#[belongs_to] provincia`, `#[has_many] inmuebles` | `CiudadFactory` |
| `Inmueble` | `inmuebles` | `#[belongs_to] user`, `ciudad`; `#[has_one] perfil`; `#[has_many] ofertas` | `InmueblePolicy`, `InmuebleFactory` |
| `Perfil` | `perfiles` | `#[belongs_to] inmueble: BelongsTo<Inmueble>` | Ficha técnica 1:1 opcional |
| `Oferta` | `ofertas` | `#[belongs_to] inmueble`, `#[belongs_to] user` | Propuestas económicas sobre un inmueble |

---

## 5. Consultas seguras, *eager loading* y CRUD (`CE6c`, `CE6d`, `CE6f`)

### 5.1. Consultas fluidas y *eager loading* (sin N+1)

Cuando listas 25 inmuebles y necesitas mostrar el nombre de su ciudad y su certificado energético (`perfil`), cargar cada relación dentro de un bucle dispararía `1 + 25 + 25 = 51` consultas (*problema N+1*). **Laravel for Rust prohíbe el *lazy loading* implícito**, obligando a declarar de antemano las relaciones mediante `.with(...)`.

Así funciona el listado real en `src/http/handlers/inmuebles.rs`:

```rust title="src/http/handlers/inmuebles.rs (index y show)"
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

pub async fn show(inmueble: Inmueble) -> laravel::Result<Json<Inmueble>> {
    let inmueble = Inmueble::query()
        .with((Inmueble::ciudad, Inmueble::perfil))
        .find_or_fail(inmueble.id)
        .await?;

    Ok(Json(inmueble))
}
```

- Cada `filter(...)` se envuelve automáticamente entre paréntesis al generar el SQL, evitando que un `|` (*OR*) rompa restricciones previas.
- `.contains(texto)` genera un `LIKE` con los comodines `%`, `_` y `\` **escapados automáticamente**.
- `.with((Inmueble::ciudad, Inmueble::perfil))` ejecuta únicamente **3 consultas en total** (inmuebles, ciudades e `IN (...)` de perfiles), independientemente de cuántos registros haya.
- También puedes anidar cargas con `Ciudad::provincia` (`Inmueble::ciudad.with(Ciudad::provincia)`), calcular agregados sin hidratar filas (`.with_count(Inmueble::ofertas)`, `.with_max(Inmueble::ofertas, Oferta::importe)`) o paginar con `.paginate(15)` / `.cursor_paginate(15)`.

!!! tip "Depuración del SQL generado"
    Antes de ejecutar una consulta compleja del *query builder* (`db::table(...)` o `Model::query()`), puedes inspeccionar su SQL y parámetros con `.to_sql()?` sin tocar la base de datos.

### 5.2. Operaciones de escritura: `create!`, `update!` y `delete()`

Las mutaciones tipadas en Laravel for Rust emplean macros que comprueban en compilación que no faltan columnas obligatorias y que cada valor tiene el tipo correcto:

```rust title="Alta, actualización y borrado tipados con modelos"
use laravel::model::{create, update};

// CREATE: las columnas #[default] pueden omitirse; created_at/updated_at son automáticos
let mut piso = create!(Inmueble {
    user_id: agente.id,
    ciudad_id: ciudad.id,
    referencia_catastral: "1111111AB2222C0001DE",
    titulo: "Ático luminoso centro Alicante",
    descripcion: Some("Terraza 40 m2".to_string()),
    tipo: "atico",
    operacion: "venta",
    precio: 240_000_i64,
    metros_cuadrados: 96,
    habitaciones: 3,
})
.await?;

// UPDATE: solo escribe las columnas indicadas y refresca updated_at
update!(piso {
    precio: 229_000_i64,
    disponible: false,
})
.await?;

// DELETE: elimina la fila identificada por su clave primaria
piso.delete().await?;
```

Cuando trabajes con el *query builder* (`db::table`), usa `values!` con `insert`, `update`, `upsert` o `delete`. Para procesar miles de filas sin agotar la RAM, emplea `chunk_by_id(100)` en lugar de `all()`.

---

## 6. SQL parametrizado con `db::query!` y protección anti-SQLi (`CE6c`, `CE6f`)

Cuando una consulta requiere SQL nativo —un informe agregado, una función de ventana o una inserción especial—, utiliza la macro **`db::query!`**. Cualquier variable o campo entre llaves (`{ciudad_id}`, `{precio_max}`) se envía como **parámetro enlazado** (*prepared statement*), jamás concatenado en la cadena SQL:

```rust title="Consulta SQL parametrizada mapeada a struct con db::FromRow"
use laravel::db;
use serde::Serialize;

#[derive(Debug, db::FromRow, Serialize)]
pub struct InmuebleResumen {
    pub id: i64,
    pub titulo: String,
    pub precio: i64,
}

pub async fn buscar_por_ciudad_y_tope(
    ciudad_id: i64,
    precio_max: i64,
    texto_usuario: &str,
) -> laravel::Result<Vec<InmuebleResumen>> {
    let patron = format!("%{texto_usuario}%");

    let filas = db::query!(
        "SELECT id, titulo, precio
         FROM inmuebles
         WHERE ciudad_id = {ciudad_id}
           AND precio <= {precio_max}
           AND titulo LIKE {patron}
         ORDER BY precio ASC"
    )
    .select_as::<InmuebleResumen>()
    .await?;

    Ok(filas)
}
```

| Método de `db::query!` | Resultado |
| :--- | :--- |
| `.select()` / `.select_as::<T>()` | Todas las filas (`Vec<Row>` o `Vec<T>` con `db::FromRow`) |
| `.select_one()` / `.select_one_as::<T>()` | Primera fila o `None` |
| `.scalar::<T>()` | Un único valor (p. ej. `SELECT COUNT(*)`) |
| `.insert()` / `.update()` / `.delete()` | Ejecuta la escritura (devuelve filas afectadas en `update`/`delete`) |
| `.insert_returning_id()` | Devuelve `Option<i64>` (usar `RETURNING id` en PostgreSQL/SQLite) |
| `.statement()` | Sentencias DDL sin resultado (`CREATE`, `DROP`) |

### ¿Por qué es inmune a inyección SQL?

Si un atacante envía `texto_usuario = "' OR '1'='1"`, el motor **no reinterpreta la consulta SQL**: la estructura de la sentencia ya está compilada por el SGBD y el valor malicioso viaja en el canal de parámetros como un literal de texto que no coincide con ningún título.

!!! warning "Dos reglas que `db::query!` NO sustituye"
    1. **Listas y nombres dinámicos:** `db::query!` enlaza *valores*, no nombres de columnas ni `ASC`/`DESC`. Si el usuario elige por qué columna ordenar, valídala siempre contra una **lista blanca** explícita (`match`).
    2. **Verificación en ejecución:** a diferencia de los modelos `#[model]`, `db::query!` **no valida** el SQL contra el esquema en tiempo de compilación; un nombre de columna mal escrito falla en tiempo de ejecución (por eso debes cubrirlo con tests `#[laravel::test]`).

### Clasificación portable de errores de integridad

Para devolver respuestas HTTP limpias ante claves duplicadas o referencias inválidas sin acoplarte a códigos numéricos de un único SGBD, usa los helpers de `laravel::db`:

```rust
use laravel::db;

match db::query!("INSERT INTO provincias (nombre, codigo_ine) VALUES ({nombre}, {codigo})")
    .insert()
    .await
{
    Ok(_) => {}
    Err(error) if db::is_unique_violation(&error) => {
        // 409 Conflict o error de validación
    }
    Err(error) if db::is_foreign_key_violation(&error) => {
        // Clave foránea inexistente
    }
    Err(error) => return Err(error),
}
```

También dispones de `db::is_check_violation(&error)` y `db::is_lost_connection(&error)`.

---

## 7. Transacciones ACID y concurrencia (`CE6f`)

Cuando una operación de negocio implica **varias escrituras indivisibles** —por ejemplo, aceptar una oferta sobre un inmueble, marcar el inmueble como no disponible y rechazar el resto de ofertas pendientes—, todas deben confirmarse juntas o revertirse juntas.

**`db::transaction`** abre una transacción en la conexión por defecto, hace **`COMMIT`** si el *closure* devuelve `Ok(...)` y ejecuta **`ROLLBACK`** automáticamente si devuelve `Err(...)` o entra en pánico:

```rust title="Aceptación atómica de oferta con transacción ACID y bloqueo pesimista"
use laravel::db::{self, col, values};

pub async fn aceptar_oferta(inmueble_id: i64, oferta_id: i64) -> laravel::Result<()> {
    db::transaction_with_attempts(3, async |_tx| {
        // En PostgreSQL, lock_for_update() bloquea la fila hasta el COMMIT
        // impidiendo que dos peticiones acepten ofertas distintas a la vez.
        let disponible: Option<bool> = db::table("inmuebles")
            .filter(col("id").eq(inmueble_id))
            .lock_for_update()
            .value("disponible")
            .await?;

        if disponible != Some(true) {
            return Err(laravel::abort(409));
        }

        db::table("inmuebles")
            .filter(col("id").eq(inmueble_id))
            .update(values! { disponible: false })
            .await?;

        db::table("ofertas")
            .filter(col("id").eq(oferta_id) & col("inmueble_id").eq(inmueble_id))
            .update(values! { estado: "aceptada" })
            .await?;

        db::table("ofertas")
            .filter(col("inmueble_id").eq(inmueble_id) & col("id").ne(oferta_id))
            .update(values! { estado: "rechazada" })
            .await?;

        Ok(())
    })
    .await
}
```

Detalles clave del comportamiento transaccional en Laravel for Rust:

- **Propagación automática:** dentro del *closure* de `db::transaction`, tanto `db::query!` como `db::table(...)`, las consultas de modelos (`#[model]`), los trabajos en cola despachados y los eventos esperan/participan en la misma transacción.
- **Reintentos ante *deadlock*:** `db::transaction_with_attempts(3, ...)` reintenta automáticamente la transacción si ocurre un interbloqueo o *lock wait timeout* (el *closure* debe ser `Clone` y no contener efectos externos como enviar correos).
- **Savepoints anidados:** llamar a `db::transaction` dentro de otra transacción crea un *SAVEPOINT* automático.
- **Trabajo *after-commit*:** para registrar logs o notificaciones solo si la transacción realmente se confirmó, usa `db::after_commit(async move || { ... })`. Para efectos duraderos, despacha un `#[job]` (los jobs despachados dentro de una transacción solo se envían tras el `COMMIT`).
- **Particularidad de SQLite:** SQLite no implementa bloqueos por fila, pero permite un único escritor simultáneo; usar `transaction_with_attempts` protege igualmente frente a contención puntual.

---

## 8. Relacional (SQL) frente a NoSQL (MongoDB / Redis) y columnas JSON (`CE6a`)

En la edición PHP del módulo se estudiaba MongoDB en UD6 junto a MariaDB. En `inmobiliaria-laravel-rust`, el núcleo transaccional (inmuebles, usuarios, ofertas) **debe** residir en un motor relacional ACID (PostgreSQL/SQLite), mientras que las necesidades documentales o clave-valor se abordan de forma híbrida:

| Criterio | Relacional (`PostgreSQL` / `SQLite`) | Documental (`MongoDB`) | Clave-Valor (`Redis`) |
| :--- | :--- | :--- | :--- |
| Modelo de datos | Tablas normalizadas, claves foráneas y esquema rígido | Colecciones de documentos JSON/BSON flexibles | Pares clave-valor con TTL, listas, *sets*, *streams* |
| Integridad y transacciones | **ACID completo**, `JOIN` nativo, restricciones `UNIQUE`/`FK` | Documentos autocontenidos; transacciones más costosas | Operaciones atómicas por clave |
| Caso ideal en `DAWmobiliaria Rust` | `users`, `provincias`, `ciudades`, `inmuebles`, `perfiles`, `ofertas` | Auditoría heterogénea, históricos de eventos, catálogos muy variables | Caché de listados, *rate limiting*, colas (`QUEUE_CONNECTION=redis`) |
| Alternativa integrada en SQL | Columnas JSON tipadas (`#[derive(db::Json)]` y `col("datos->clave")`) | Sin necesidad de un motor extra si el volumen es moderado | Almacén `database` en `cache` / `jobs` para proyectos pequeños |

```rust title="Alternativa semi-estructurada dentro de PostgreSQL/SQLite con db::Json"
use laravel::db;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct ExtrasInmueble {
    pub piscina: bool,
    pub orientacion_terraza: String,
}
// En la migración: table.jsonb("extras").nullable() o table.json("extras").nullable()
// En consultas: col("extras->piscina").eq(true)
```

---

## 9. Verificación y pruebas automatizadas (`CE6g`)

Antes de pasar a la capa web completa de UD7, toda operación de datos se verifica con `cargo test` usando `#[laravel::test]` sobre SQLite en memoria (configurado en `src/testing.rs`):

```bash
# Ejecutar toda la batería de pruebas de inmobiliaria-laravel-rust
cd proyectos-rust/inmobiliaria-laravel-rust
cargo test

# Filtrar únicamente el test de listado y eager loading
cargo test listar_inmuebles_filtra_y_precarga_relaciones
```

Como ejemplo real, el test `listar_inmuebles_filtra_y_precarga_relaciones` en `tests/inmuebles_api.rs` crea datos aislados con `User::factory()`, `Provincia::factory()`, `create!(Ciudad { ... })`, `create!(Inmueble { ... })` y `create!(Perfil { ... })`, y comprueba que las relaciones precargadas llegan serializadas en la respuesta JSON.

---

## Resumen de la unidad

- Has activado los motores de BD con *features* de Cargo (`database-sqlite`, `database-postgres`) y comprendido su configuración por entorno en `src/config/database.rs`.
- Has diseñado tablas, índices y claves foráneas con **migraciones *forward-only*** compiladas en el binario (`database/migrations/`).
- Has modelado entidades tipadas con `#[model]`, evitando el problema *N+1* mediante **eager loading explícito** (`.with(...)`) al no existir *lazy loading*.
- Has asegurado tus consultas nativas con **`db::query!` parametrizado** y protegido mutaciones compuestas con **`db::transaction` / `db::transaction_with_attempts`**.
- **Siguiente paso:** realiza los 8 retos del [Boletín UD6](../../ejercicios/ud06.md) y continúa con el desarrollo full-stack en [UD7](../ud07/index.md).
