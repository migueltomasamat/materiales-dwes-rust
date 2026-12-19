---
hide:
  - navigation
---

# Control de versiones (`materiales-dwes-rust`)

Los apuntes de **Desarrollo Web en Entorno Servidor (Edición Rust · 2.º DAW)** siguen [Versionado Semántico (SemVer)](https://semver.org/lang/es/) (`MAJOR.MINOR.PATCH[-prerelease]`).

- **Versión actual:** **`v0.1.0-alpha.2`** *(19 de diciembre de 2026)* — primera versión revisada con las **7 decisiones pedagógicas cerradas** (horizonte de primera impartición: **enero de 2028**) sobre **Rust 1.100.1 (Edition 2024)** y **Laravel for Rust v0.4.0 (beta)**.
- **Edición estable de referencia (PHP 8.6 + Laravel 13):** [materiales-dwes `v1.0.0`](https://migueltomasamat.github.io/materiales-dwes/).
- **Registro de decisiones pedagógicas cerradas:** consultar [Decisiones y dudas de implementación en Rust](dudas-rust.md).

!!! warning "Edición piloto en fase *alpha* (horizonte de impartición: enero de 2028)"
    **Laravel for Rust (`0.4.x`)** se encuentra en desarrollo activo (*beta*) y evolucionará antes de enero de 2028. Antes de iniciar cada curso, actualiza a la versión estable vigente siguiendo `MANTENIMIENTO_CURSOS.md` y congela `Cargo.lock`.

## Historial de publicaciones

### `v0.1.0-alpha.2` — 19 de diciembre de 2026

- **Plantillas MiniJinja en `netflix-rust` (UD3–UD5):** añadidos `templates/{base,catalogo,login,mensaje}.html` con herencia de plantillas y auto-escape XSS verificado (`6/6` tests en verde y `0` avisos de Clippy).
- **Arranque SQL de bajo nivel en UD6 (`rusqlite`):** implementado `RepositorioSqlite` sobre el mismo `trait RepositorioCatalogo` de UD4 en `netflix-rust` (`src/storage/sqlite.rs`), con sentencias preparadas `?1`, prueba anti-SQLi y `BLOB` para las 1–2 sesiones iniciales de UD6.
- **Reubicación de `async/await` y Tokio:** retirado de UD5/RA4 y movido al inicio de UD6 en **1 sesión práctica comparativa con JavaScript (DWEC)** (`docs/assets/ud06/async-tokio-eventloop.html`).
- **Decisiones pedagógicas cerradas:** `.clone()` sin penalización en UD2–UD4, Inertia v3 + React como base de UD7, apuesta directa por Laravel for Rust sin plan B de Axum, exámenes con esqueleto precompilado (`docs/guia/instrumentos/pruebas-objetivas.md`) y política progresiva de `cargo clippy`.

### `v0.1.0-alpha.1` — 19 de diciembre de 2026

- **Proyectos compilables y verificados (`cargo test`):**
  - `proyectos-rust/netflix-rust/` (UD2–UD5): servidor HTTP propio sobre `std::net::TcpListener` sin framework, con dominio idiomático en Rust, sesiones concurrentes y Argon2id.
  - `proyectos-rust/inmobiliaria-laravel-rust/` (UD6–UD9): aplicación **DAWmobiliaria** sobre **Laravel for Rust v0.4.0** con SQLite/PostgreSQL, `#[model]`, `Valid<T>`, `#[policy]`, `#[job]`, `#[workflow]`, consulta analítica BI y pruebas `#[laravel::test]`.
- **Contenidos completos:** Guía del módulo, 9 rúbricas `RA1`–`RA9` (66 criterios × 5 niveles) adaptadas a Rust, unidades didácticas **UD1–UD9**, **9 boletines de ejercicios**, figuras interactivas HTML específicas de Rust y sección de **Recursos** (bibliografía, manuales Rust/Cargo/Tokio/Laravel Rust y repositorios).
- **Revisión pedagógica:** publicación de [Dudas de implementación en Rust](dudas-rust.md) (`DUDAS_IMPLEMENTACION_RUST.md`) para validar con el profesorado los puntos clave de la transición PHP → Rust.
