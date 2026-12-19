# Registro de cambios (`materiales-dwes-rust`)

Este proyecto sigue [Versionado Semántico 2.0.0](https://semver.org/lang/es/). Al encontrarse **Laravel for Rust v0.4** todavía en fase **beta**, las publicaciones iniciales emplean etiquetas *pre-release* (`0.1.0-alpha.x` / `0.1.0-beta.x`) hasta validar el temario completo en el aula.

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
