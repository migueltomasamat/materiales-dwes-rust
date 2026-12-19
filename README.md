# DWES · Desarrollo Web en Entorno Servidor (Edición Rust · `v0.1.0-alpha.2`)

Apuntes públicos, boletines de ejercicios, rúbricas de evaluación (`RA1`–`RA9`) y proyectos reales en **Rust 1.100 (Edition 2024)** y **Laravel for Rust v0.4 (beta)** para **2.º DAW** *(primera impartición prevista: **enero de 2028**)*, construidos con **Zensical** y desplegados en **GitHub Pages**.

- **Web de apuntes:** <https://migueltomasamat.github.io/materiales-dwes-rust/>
- **Decisiones pedagógicas cerradas:** [`DUDAS_IMPLEMENTACION_RUST.md`](./DUDAS_IMPLEMENTACION_RUST.md)
- **Mantenimiento curso a curso:** [`MANTENIMIENTO_CURSOS.md`](./MANTENIMIENTO_CURSOS.md)
- **Edición estable de referencia (PHP 8.6 + Laravel 13):** [`materiales-dwes` v1.0.0](https://migueltomasamat.github.io/materiales-dwes/)

## Proyectos compilables incluidos (`proyectos-rust/`)

1. **[`proyectos-rust/netflix-rust/`](./proyectos-rust/netflix-rust/)** *(UD2–UD5 + arranque de UD6)* — Catálogo audiovisual en **Rust puro sin framework web** (`std::net::TcpListener`, plantillas **`minijinja`**, **`rusqlite`** para SQLite/BLOB en UD6, `serde`, `argon2`, `chrono`, `thiserror`, `tracing` — **6/6 tests OK**).
2. **[`proyectos-rust/inmobiliaria-laravel-rust/`](./proyectos-rust/inmobiliaria-laravel-rust/)** *(UD6–UD9)* — Portal inmobiliario **DAWmobiliaria** sobre **Laravel for Rust v0.4.0 (beta)** (SQLite en memoria en tests + PostgreSQL 18 en producción, `#[model]`, `Valid<T>`, `#[policy]`, `RequestGuard`, `#[job]`, `#[workflow]`, consulta analítica BI y `#[laravel::test]` — **8/8 tests OK**).

## Desarrollo local

```bash
# Compilar y comprobar los dos proyectos Rust
(cd proyectos-rust/netflix-rust && cargo test)
(cd proyectos-rust/inmobiliaria-laravel-rust && cargo test)

# Servir los apuntes en local con Zensical
uvx zensical serve
```
