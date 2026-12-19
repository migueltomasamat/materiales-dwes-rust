---
hide:
  - navigation
---

# Control de versiones (`materiales-dwes-rust`)

Los apuntes de **Desarrollo Web en Entorno Servidor (Edición Rust · 2.º DAW)** siguen [Versionado Semántico (SemVer)](https://semver.org/lang/es/) (`MAJOR.MINOR.PATCH[-prerelease]`).

- **Versión actual:** **`v0.1.0-alpha.3`** *(19 de diciembre de 2026)* — **Rust 1.100.1 (Edition 2024)** y **Laravel for Rust v0.4.0 (beta)**.
- **Edición anterior de referencia (PHP 8.6 + Laravel 13):** [materiales-dwes `v1.0.0`](https://migueltomasamat.github.io/materiales-dwes/).

## Historial de publicaciones

### `v0.1.0-alpha.3` — 19 de diciembre de 2026

- **Contenidos mínimos en la guía didáctica:** definidos los contenidos mínimos exigibles para los 9 RAs (`UD1`–`UD9`), condiciones transversales mínimas de calidad/seguridad y frontera con los niveles Notable y Excelente en `docs/guia/index.md`.

### `v0.1.0-alpha.2` — 19 de diciembre de 2026

- **Plantillas MiniJinja en `netflix-rust` (UD3–UD5):** añadidos `templates/{base,catalogo,login,mensaje}.html` con herencia de plantillas y auto-escape XSS automático (`6/6` tests en verde y `0` avisos de Clippy).
- **Arranque SQL de bajo nivel en UD6 (`rusqlite`):** implementado `RepositorioSqlite` sobre el mismo `trait RepositorioCatalogo` de UD4 en `netflix-rust` (`src/storage/sqlite.rs`), con sentencias preparadas `?1`, prueba anti-SQLi y `BLOB` para las primeras sesiones de UD6.
- **Reubicación de `async/await` y Tokio:** introducción práctica de `async/await` comparada con JavaScript al arranque de UD6 (`docs/assets/ud06/async-tokio-eventloop.html`), dejando UD5 centrada en cookies, sesiones, Argon2id, roles, pruebas y `tracing`.
- **Habilitados iconos SVG (`pymdownx.emoji`):** renderizado limpio de iconos en tarjetas y enlaces de navegación.

### `v0.1.0-alpha.1` — 19 de diciembre de 2026

- **Proyectos compilables y verificados (`cargo test`):**
  - `proyectos-rust/netflix-rust/` (UD2–UD5): servidor HTTP propio sobre `std::net::TcpListener` sin framework, con dominio idiomático en Rust, sesiones concurrentes y Argon2id.
  - `proyectos-rust/inmobiliaria-laravel-rust/` (UD6–UD9): aplicación **DAWmobiliaria** sobre **Laravel for Rust v0.4.0** con SQLite/PostgreSQL, `#[model]`, `Valid<T>`, `#[policy]`, `#[job]`, `#[workflow]`, consulta analítica BI y pruebas `#[laravel::test]`.
- **Contenidos completos:** Guía del módulo, 9 rúbricas `RA1`–`RA9` (66 criterios × 5 niveles) adaptadas a Rust, unidades didácticas **UD1–UD9**, **9 boletines de ejercicios**, figuras interactivas HTML específicas de Rust y sección de **Recursos** (bibliografía, manuales Rust/Cargo/Tokio/Laravel Rust y repositorios).
