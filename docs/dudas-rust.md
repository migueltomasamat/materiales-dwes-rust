---
hide:
  - navigation
---

# Dudas pedagógicas y técnicas de implementación (Rust + Laravel Rust beta)

!!! info "Documento vivo de revisión docente (`v0.1.0-alpha.1`)"
    Esta página publica el contenido sincronizado de `DUDAS_IMPLEMENTACION_RUST.md` para revisar paso a paso las decisiones tomadas al migrar **DWES (2.º DAW)** desde **PHP 8.6 + Laravel 13** hacia **Rust 1.100.1 (Edition 2024)** y **Laravel for Rust v0.4.0 (beta)**.

## Mapa rápido de decisiones pendientes

| # | Área | UD / RA | Riesgo en aula | Impacto en rúbricas | Decisión en `v0.1.0-alpha.1` |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | [POO sin herencia de clases](#1-poo-sin-herencia-de-clases-ud4-ra5) | UD4 / RA5 (10 %) | Medio | Alto (`CE5c`, `CE5g`) | Composición + `enum` + `trait`/`dyn Trait` + `Result`/`thiserror` |
| 2 | [Ownership, Borrowing y Lifetimes](#2-curva-de-ownership-borrowing-y-lifetimes-ud2ud4) | UD2–UD4 / RA2–RA5 | **Alto** | Medio | Escalera en 3 peldaños (`String`/`.clone()` primero; `Arc`/`RwLock` en UD5) |
| 3 | [Ubicación de `async/await` y Tokio](#3-ubicacion-de-la-asincronia-asyncawait-future-tokio) | UD5–UD6 / RA4–RA6 | **Alto** | Medio | Sección puente al cierre de UD5 antes de abrir Laravel Rust en UD6 |
| 4 | [UD6 con Laravel Rust beta vs SQL bajo nivel](#4-ud6-con-laravel-rust-beta-frente-a-sql-de-bajo-nivel) | UD6 / RA6 (10 %) | Medio-Alto | **Alto** (`CE6a`, `CE6c`, `CE6e`, `CE6f`) | Entrada con `#[model]`, migraciones *forward-only* y `db::query!` parametrizado |
| 5 | [Inmadurez beta de Laravel Rust v0.4](#5-inmadurez-beta-de-laravel-for-rust-v04-ud6ud9) | UD6–UD9 / RA6–RA9 | **Alto** | Medio | Fijar `0.4.x` en `Cargo.lock` + avisos comparativos frente a Laravel PHP 13 |
| 6 | [`TcpListener` puro vs `minijinja` / Axum](#6-servidor-http-sin-framework-en-ud2ud5) | UD2–UD5 / RA2–RA5 | Medio-Alto | **Alto** (`CE2c`, `CE3e`, `CE3f`, `CE5c`) | `std::net::TcpListener` puro con helper `src/http/mod.rs` + `escapar_html` |
| 7 | [Evaluación, rúbricas y logística de aula](#7-evaluacion-rubricas-y-riesgos-operativos-en-el-aula) | UD1–UD9 / RA1–RA9 | **Alto** | **Alto** | Rúbricas adaptadas a Rust + Cargo Workspace + Docker con caché |

---

## 1. POO sin herencia de clases (UD4 / RA5)

- **Qué pide RA5 (10 %):** separar presentación y lógica de negocio (`CE5a`–`CE5f`) y aplicar principios y patrones de diseño de la POO (`CE5g`). El decreto legal **no exige herencia de clases (`extends`)**.
- **Duda real:** el alumnado llega de Java (1.º DAW) esperando `extends`, `abstract`, `instanceof` y `try/catch`. Emular herencia en Rust es un antipatrón, y forzar `Box<dyn Trait>` en todo complica `serde` y `PartialEq`.
- **Decisión adoptada en `v0.1.0-alpha.1`:** usar `struct` + `impl` (encapsulación por módulo), `enum ItemCatalogo` para polimorfismo cerrado (`Pelicula`, `Serie`), `trait ContenidoAudiovisual` / `trait RepositorioCatalogo` para contratos y puertos abiertos (`&dyn Trait` / genéricos), y `Result<T, ErrorCatalogo>` con `thiserror` en lugar de excepciones.
- **Alternativa a revisar:** priorizar `Box<dyn Contenido>` para asemejarse más al UML tradicional de `ProyectoNetflix26-27`, y confirmar qué ejercicios del boletín PHP (como métodos mágicos `__get`/`__set`) se reconvierten definitivamente a `Display`, `TryFrom` e `Iterator`.

## 2. Curva de Ownership, Borrowing y Lifetimes (UD2–UD4)

- **Qué piden RA2–RA5:** ámbitos de variables (`CE2h`), colecciones (`CE3c`), funciones (`CE3d`) y mantenimiento de estado (`CE4b`). No evalúan *lifetimes* explícitos (`'a`).
- **Duda real:** exigir cero `.clone()` y *lifetimes* explícitos desde UD2 bloquea al alumnado con el *borrow checker* y compromete RA2+RA3 (30 % del módulo).
- **Decisión adoptada en `v0.1.0-alpha.1`:** progresión en 3 peldaños:
  1. **UD2–UD3:** *stack* vs *heap*, *move*, `&T` / `&mut T`, `Option`/`Result`. **`.clone()` permitido sin penalización** en UD2–UD3; `.unwrap()` prohibido en entradas HTTP desde UD3; **sin `'a` explícitos**.
  2. **UD4:** préstamos `&T`/`&mut T` y *slices* `&[T]` aprovechando *lifetime elision*; solo lectura básica de `'a` para comprender diagnósticos.
  3. **UD5:** patrón único **`Arc<RwLock<T>>`** para sesiones y estado concurrente, explicando `Send + Sync` conceptualmente.
- **Alternativa a revisar:** mantener el servidor monohilo en UD2–UD4 para posponer `Arc<RwLock<T>>` completamente hasta UD5.

## 3. Ubicación de la asincronía (`async/await`, `Future`, Tokio)

- **Contexto:** ningún RA cita asincronía, pero **Laravel for Rust v0.4** (UD6–UD9) ejecuta handlers, modelos, colas, workflows y tests sobre **Tokio** (`async fn` + `.await`).
- **Decisión adoptada en `v0.1.0-alpha.1`:** incluir una **sección puente de 2–3 sesiones al cierre de UD5** (sin reescribir `netflix-rust` a Tokio) cubriendo hilos del SO vs tareas cooperativas, `Future` perezoso, `async/await` y las 3 reglas de oro (no bloquear el *runtime*, no cruzar `.await` con un `std::sync` *lock*, `Send`). Quedan fuera `Pin`, `Waker` y `Future::poll`.
- **Alternativa a revisar:** abrir UD6 con una única sesión comparativa frente a `Promise` y `async/await` de JavaScript (ya visto en DWEC).

## 4. UD6 con Laravel Rust beta frente a SQL de bajo nivel

- **Dilema:** en PHP, UD6 seguía con `ProyectoNetflix26-27` (PDO crudo + MariaDB + SQLite + MongoDB + `BLOB`). Entrar con **`inmobiliaria-laravel-rust`** en UD6 evita dos stacks de acceso a datos distintos, pero puede ocultar cómo funciona una sentencia preparada y una inyección SQL real.
- **Realidad técnica de Laravel Rust v0.4:** el framework **eliminó `sqlx` en v0.3** y usa drivers nativos (`tokio-postgres`, `mysql_async`, `rusqlite`) mediante *features* de Cargo; además, sus migraciones son ***forward-only*** (sin `down()` ni `rollback`) y **no existe *lazy loading*** implícito (exige `.with(...)`).
- **Decisión adoptada en `v0.1.0-alpha.1`:** usar `inmobiliaria-laravel-rust` desde UD6 combinando `#[model]`, migraciones *forward-only*, `db::query!` con parámetros enlazados (anti-SQLi) y transacciones ACID (`database-sqlite` para aula/tests + `database-postgres` para Docker/producción); tratar MongoDB como comparativa y trasladar la persistencia políglota real a UD9.
- **Alternativa muy recomendable a revisar:** dedicar **1–2 sesiones iniciales de UD6** a **`rusqlite` síncrono** sobre `netflix-rust` (CRUD preparado, demo de SQLi y `BLOB`) antes de saltar a `inmobiliaria-laravel-rust`.

## 5. Inmadurez beta de Laravel for Rust v0.4 (UD6–UD9)

| Aspecto | Laravel PHP 13 | Laravel for Rust v0.4 beta | Impacto docente |
| :--- | :--- | :--- | :--- |
| Migraciones | `up()`/`down()`, `rollback` | *Forward-only* compiladas en el binario | Usar `migrate:fresh` en local o migraciones correctivas |
| Relaciones | *Lazy loading* por defecto | **Sin *lazy loading*** (`.with(...)` obligatorio) | Evita N+1 desde el diseño |
| Validación | `FormRequest` | `#[laravel::input(fills = ...)]` + `Valid<T>` | Regla de autorización obligatoria en compilación |
| Vistas / UI | Blade + opcional Inertia | **Inertia v3 + React** (sin Blade) | Requiere Node/Vite junto a Cargo |
| Colas / Flujos | `Queue` / `Job` | `#[job]` + `#[workflow]` duradero | Todo I/O en `#[workflow]` debe ir en `run.step(...)` |
| Dependencias de sistema | Sin compilación | `aws-lc-sys` requiere **`cmake` y compilador C** | Validar imagen Docker y equipos Windows/WSL2 del aula |

- **Decisión adoptada en `v0.1.0-alpha.1`:** fijar `0.4.x` en `Cargo.lock`, incluir avisos claros en UD6–UD9 y usar SQLite en memoria en `src/testing.rs` para pruebas inmediatas.
- **Alternativa de contingencia:** si la prueba piloto en equipos de aula fallara por bugs de la beta, mantener **Axum + `minijinja` + `tokio-postgres`** como *fallback* estable para UD6–UD8.

## 6. Servidor HTTP sin framework en UD2–UD5

- **Decisión adoptada en `v0.1.0-alpha.1`:** servidor HTTP/1.1 sobre `std::net::TcpListener` en `netflix-rust` con un módulo guiado `src/http/mod.rs` y saneamiento obligatorio `escapar_html`.
- **Alternativa a revisar:** incorporar **`minijinja`** desde UD3 (una única dependencia Rust pura sin framework web) para obtener auto-escape XSS y sintaxis de plantillas (`{% for %}`, `{{ var }}`) alineada con `CE2c` y `CE5a`.

## 7. Evaluación, rúbricas y riesgos operativos en el aula

- **Rúbricas adaptadas:** las 9 rúbricas (`RA1`–`RA9`) mantienen los 66 CEs oficiales y sus pesos exactos, sustituyendo PHP/Composer/Xdebug/PDO/Pest/Laravel 13 por Rust 1.100.1, Cargo, `rust-analyzer`+CodeLLDB, `cargo clippy`, `tracing`, `#[model]` y `#[laravel::test]`.
- **Logística de aula a validar:**
  1. Usar un **Cargo Workspace** y `CARGO_TARGET_DIR` compartido por evaluación para no duplicar gigabytes de `target/`.
  2. Preparar una **imagen Docker pre-horneada** (`rust:1.100`, `cmake`, compilador C, Node.js LTS, caché `--offline`).
  3. Diseñar las pruebas prácticas presenciales sobre un **repositorio esqueleto que ya compila** para evaluar lógica por apartados sin penalizaciones totales por un único error de tipos.
