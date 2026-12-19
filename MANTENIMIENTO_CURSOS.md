# Mantenimiento curso a curso (`materiales-dwes-rust`)

Esta guía registra todos los puntos susceptibles de actualización al iniciar cada curso escolar o al evolucionar **Rust** y **Laravel for Rust** (actualmente en fase **beta `v0.4.0`**).

## Versiones vigentes (`v0.1.0-alpha.1`)

| Componente | Versión actual | Dónde se referencia |
| :--- | :--- | :--- |
| **Rust / Cargo** | `1.100.1` · Edition `2024` (`rust-version = "1.99"`) | `proyectos-rust/*/Cargo.toml`, UD1–UD9, Recursos |
| **Laravel for Rust** | `0.4.0` (beta) + `laravel` CLI `0.5.2` | `proyectos-rust/inmobiliaria-laravel-rust/Cargo.toml`, UD6–UD9 |
| **Docker base Rust** | `rust:1.100-bookworm` + `cmake` + `pkg-config` | UD1, UD6, UD9, Manuales |
| **Bases de datos** | SQLite (dev/tests) + PostgreSQL `18` (Docker/prod) + Redis `8` | UD6–UD9, `inmobiliaria-laravel-rust` |
| **Frontend Inertia** | Inertia v3 + React 19 + Vite | UD7, `inmobiliaria-laravel-rust` |
| **Versión de apuntes** | `0.1.0-alpha.2` *(primera impartición prevista: enero 2028)* | `VERSION`, `CHANGELOG.md`, `docs/versiones.md`, `docs/index.md`, `zensical.toml` |

## Checklist de revisión anual (o al actualizar Laravel for Rust `0.4` → `0.5+`)

1. **Actualización previa a enero de 2028 y congelación anual:** antes de iniciar el curso 2027/28, actualizar `laravel-rust` a la versión estable vigente (apuesta directa sin plan B), validar en la imagen Docker del aula (`rust` + `cmake` + Node.js LTS) y congelar `Cargo.lock` durante todo el año académico.
2. **Revisar breaking changes de `laravel-rust`:** comprobar cambios en `#[model]`, `Valid<T>`, `#[policy]`, `RequestGuard`, `#[job]`, `#[workflow]`, migraciones *forward-only* y `#[laravel::test]`.
3. **Ejecutar las suites reales:**
   - `cd proyectos-rust/netflix-rust && cargo test && cargo clippy --all-targets`
   - `cd proyectos-rust/inmobiliaria-laravel-rust && cargo test && cargo clippy --all-targets`
4. **Actualizar decisiones cerradas** en `DUDAS_IMPLEMENTACION_RUST.md` y `docs/dudas-rust.md`.
5. **Compilar y auditar Zensical:** `uvx zensical build --clean` y `audit_site.py audit`.
6. **Publicar nueva versión SemVer:** actualizar `VERSION`, `CHANGELOG.md`, `docs/versiones.md`, `docs/index.md`, `zensical.toml` y etiquetar con `git tag -a vX.Y.Z -m "..."`.
