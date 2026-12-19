# Registro de cambios (`materiales-dwes-rust`)

Este proyecto sigue [Versionado Semántico 2.0.0](https://semver.org/lang/es/). Al encontrarse **Laravel for Rust v0.4** todavía en fase **beta**, las publicaciones iniciales emplean etiquetas *pre-release* (`0.1.0-alpha.x` / `0.1.0-beta.x`) hasta validar el temario completo en el aula.

## [0.1.0-alpha.3] - 2026-12-19

### Añadido

- **Contenidos mínimos exigibles (`docs/guia/index.md`):** tabla por unidad y RA (`UD1`–`UD9` / `RA1`–`RA9`), condiciones transversales mínimas de calidad y seguridad, y delimitación respecto a los contenidos de ampliación (niveles Notable y Excelente).

## [0.1.0-alpha.2] - 2026-12-19

### Cambiado (revisión docente de los 7 puntos pedagógicos)

- **Punto 1 (UD4 · POO sin herencia):** confirmada **Opción A** (`struct`+`impl`, `enum ItemCatalogo`, `trait ContenidoAudiovisual`/`RepositorioCatalogo`, `Result`+`thiserror`, ejercicios de herencia/métodos mágicos reconvertidos).
- **Punto 2 (UD2–UD4 · Ownership/Borrowing):** confirmado **`.clone()` permitido sin penalización en UD2–UD4**, cero *lifetimes* explícitos `'a` evaluables y `Arc<RwLock<...>>` encapsulado en la plantilla base de `netflix-rust`.
- **Punto 3 (Asincronía / Tokio):** aplicada **Opción B** — el puente de `async/await` + Tokio se traslada de UD5 al **arranque de UD6** en **1 sesión comparativa con `async/await` de JavaScript (DWEC)** (`docs/assets/ud06/async-tokio-eventloop.html`), dejando UD5/RA4 centrada 100 % en cookies, sesiones, Argon2id, roles, pruebas y `tracing`.
- **Punto 4 (UD6 · Acceso a datos):** aplicada **Opción B + Opción 1** — añadida implementación real **`RepositorioSqlite` (`rusqlite` bundled)** en `proyectos-rust/netflix-rust/src/storage/sqlite.rs` (sentencias preparadas `?1`, prueba anti-SQLi `' OR '1'='1` y columna `BLOB`) para las **1–2 sesiones iniciales de UD6** antes de saltar a `inmobiliaria-laravel-rust`; NoSQL queda en UD6 como comparativa teórica + columnas JSON (`db::Json`).
- **Punto 5 (Laravel Rust beta · horizonte enero 2028):** confirmadas **Inertia v3 + React** como base de UD7 y apuesta directa por **Laravel for Rust** sin plan B de Axum (congelando `Cargo.lock` en el curso de impartición a partir de enero de 2028).
- **Punto 6 (UD3–UD5 · Plantillas HTML):** aplicada **Opción B** — incorporado **`minijinja = "2"`** en `proyectos-rust/netflix-rust/` con `templates/{base,catalogo,login,mensaje}.html` y auto-escape XSS verificado mediante `cargo test` (**6/6 tests OK, 0 warnings de Clippy**).
- **Punto 7 (Aula y exámenes):** documentadas oficialmente las 3 pautas de aula: Cargo Workspace/`CARGO_TARGET_DIR` + Docker `--offline`, exámenes prácticos sobre **esqueleto precompilado con `Cargo.lock` bloqueado y tests independientes** (`docs/guia/instrumentos/pruebas-objetivas.md`), y política progresiva de **`cargo clippy`** (informativo en UD2–UD4; `-D warnings` desde UD5/UD7).

## [0.1.0-alpha.1] - 2026-12-19

### Añadido

- **Repositorio independiente en Rust (`materiales-dwes-rust`)** desacoplado de la edición estable PHP 8.6 + Laravel 13 (`materiales-dwes` v1.0.0).
- **Dos proyectos Rust reales y verificados con `cargo test`** dentro de `proyectos-rust/`:
  - `proyectos-rust/netflix-rust/` (UD2–UD5): catálogo audiovisual en **Rust 1.100.1 (Edition 2024)** sin framework web (`std::net::TcpListener`, `serde`, `argon2`, `chrono`, `thiserror`, `tracing`), con polimorfismo idiomático (`trait ContenidoAudiovisual` + `enum ItemCatalogo`), sesiones concurrentes (`Arc<RwLock<...>>`), hash Argon2id y control de acceso por roles.
  - `proyectos-rust/inmobiliaria-laravel-rust/` (UD6–UD9): portal inmobiliario **DAWmobiliaria** sobre **Laravel for Rust v0.4.0 (beta)** (Tokio + Axum), con migraciones *forward-only*, modelos tipados (`#[model]`), eager loading `.with(...)` sin N+1, validación `Valid<T>`, autorización `#[policy]`, colas asíncronas `#[job]`, workflow duradero `#[workflow]`, consulta analítica BI con CTE + `RANK() OVER (...)` y suite `#[laravel::test]`.
- **Documento de revisión docente (`DUDAS_IMPLEMENTACION_RUST.md` y `docs/dudas-rust.md`)** con el análisis detallado de 7 decisiones pedagógicas y técnicas delicadas (POO sin herencia, curva de *ownership/borrowing*, ubicación de `async/await` y Tokio, UD6 con Laravel Rust beta vs SQL bajo nivel, inmadurez beta de Laravel Rust v0.4, `TcpListener` puro vs `minijinja`/Axum, y evaluación/entorno de aula).
- **Temario completo (UD1–UD9) y 9 boletines de ejercicios** adaptados a Rust 1.100.1 y Laravel Rust v0.4, alineados con los 9 Resultados de Aprendizaje y 66 Criterios de Evaluación de 2.º DAW.
- **9 rúbricas de evaluación detalladas (`RA1`–`RA9`)** de 5 niveles de consecución adaptadas al ecosistema Rust, Cargo, Clippy, Tokio y Laravel Rust.
- **Figuras interactivas HTML autocontenidas** para Rust (ecosistema Rust, *ownership & borrowing*, *traits & enums* vs POO clásica, *async/await* + Tokio, modelos y migraciones *forward-only* en Laravel Rust, ciclo HTTP Laravel Rust y arquitectura a escala en Rust), junto a las figuras agnósticas de UD1.
- **Sección de Recursos** adaptada a Rust, Cargo, Clippy, RustRover/VS Code, Tokio y Laravel Rust, más exportación a PDF desde el navegador y flujo CI/CD hacia GitHub Pages.
