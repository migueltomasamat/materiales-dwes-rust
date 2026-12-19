---
hide:
  - navigation
---

# Control de versiones (`materiales-dwes-rust`)

Los apuntes de **Desarrollo Web en Entorno Servidor (Edición Rust · 2.º DAW)** siguen [Versionado Semántico (SemVer)](https://semver.org/lang/es/) (`MAJOR.MINOR.PATCH[-prerelease]`).

- **Versión actual:** **`v0.1.0-alpha.1`** *(19 de diciembre de 2026)* — primera versión piloto completa sobre **Rust 1.100.1 (Edition 2024)** y **Laravel for Rust v0.4.0 (beta)**.
- **Edición estable de referencia (PHP 8.6 + Laravel 13):** [materiales-dwes `v1.0.0`](https://migueltomasamat.github.io/materiales-dwes/).
- **Decisiones pedagógicas y dudas abiertas para revisión docente:** consultar [Dudas de implementación en Rust](dudas-rust.md).

!!! warning "Edición experimental en fase *alpha* (Laravel for Rust beta)"
    **Laravel for Rust (`0.4.x`)** se encuentra en desarrollo activo (*beta*) y puede introducir cambios incompatibles entre versiones menores `0.x`. Antes de iniciar cada curso, revisa el documento de mantenimiento (`MANTENIMIENTO_CURSOS.md`) y fija las versiones en `Cargo.lock`.

## Historial de publicaciones

### `v0.1.0-alpha.1` — 19 de diciembre de 2026

- **Proyectos compilables y verificados (`cargo test`):**
  - `proyectos-rust/netflix-rust/` (UD2–UD5): servidor HTTP propio sobre `std::net::TcpListener` sin framework, con dominio idiomático en Rust, sesiones concurrentes y Argon2id.
  - `proyectos-rust/inmobiliaria-laravel-rust/` (UD6–UD9): aplicación **DAWmobiliaria** sobre **Laravel for Rust v0.4.0** con SQLite/PostgreSQL, `#[model]`, `Valid<T>`, `#[policy]`, `#[job]`, `#[workflow]`, consulta analítica BI y pruebas `#[laravel::test]`.
- **Contenidos completos:** Guía del módulo, 9 rúbricas `RA1`–`RA9` (66 criterios × 5 niveles) adaptadas a Rust, unidades didácticas **UD1–UD9**, **9 boletines de ejercicios**, figuras interactivas HTML específicas de Rust y sección de **Recursos** (bibliografía, manuales Rust/Cargo/Tokio/Laravel Rust y repositorios).
- **Revisión pedagógica:** publicación de [Dudas de implementación en Rust](dudas-rust.md) (`DUDAS_IMPLEMENTACION_RUST.md`) para validar con el profesorado los puntos clave de la transición PHP → Rust.
