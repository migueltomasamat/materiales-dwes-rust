# Repositorios de clase (Rust)

En esta edición en Rust el módulo se articula alrededor de **dos proyectos reales y compilables** incluidos en la carpeta `proyectos-rust/` del propio repositorio [`materiales-dwes-rust`](https://github.com/migueltomasamat/materiales-dwes-rust).

| Proyecto | Unidades | Stack técnico | Pruebas automatizadas | Código fuente |
| :--- | :---: | :--- | :--- | :--- |
| **`netflix-rust`** | UD2–UD5 | Rust 1.100 (Edition 2024), `std::net::TcpListener` (sin framework), `serde`, `argon2`, `chrono`, `thiserror`, `tracing` | `cargo test` (4 pruebas de integración) | [`proyectos-rust/netflix-rust/`](https://github.com/migueltomasamat/materiales-dwes-rust/tree/main/proyectos-rust/netflix-rust) |
| **`inmobiliaria-laravel-rust`** (DAWmobiliaria) | UD6–UD9 | **Laravel for Rust v0.4.0 (beta)**, Tokio + Axum, SQLite (`testing`) / PostgreSQL 18, `#[model]`, `Valid<T>`, `#[policy]`, `RequestGuard`, `#[job]`, `#[workflow]` | `cargo test` (`#[laravel::test]`, 8 pruebas verdes sin servidor externo) | [`proyectos-rust/inmobiliaria-laravel-rust/`](https://github.com/migueltomasamat/materiales-dwes-rust/tree/main/proyectos-rust/inmobiliaria-laravel-rust) |

## Arranque rápido en local

### Proyecto 1 · `netflix-rust` (UD2–UD5)

```bash
cd proyectos-rust/netflix-rust
cargo test
cargo run
# Abrir http://127.0.0.1:8080
```

### Proyecto 2 · `inmobiliaria-laravel-rust` (UD6–UD9)

```bash
cd proyectos-rust/inmobiliaria-laravel-rust
cargo test          # Usa SQLite en memoria automáticamente (src/testing.rs)
cargo clippy --all-targets
```

!!! tip "Edición de referencia en PHP 8.6 + Laravel 13"
    Si quieres comparar soluciones con los proyectos originales en PHP, puedes consultar los repositorios del curso anterior en [`materiales-dwes`](https://migueltomasamat.github.io/materiales-dwes/recursos/repositorios/).
