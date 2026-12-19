# `netflix-rust` — Proyecto de aula UD2–UD5 (sin framework web)

Aplicación web de catálogo audiovisual en **Rust 1.100 (Edition 2024)** construida sobre `std::net::TcpListener` sin framework web, utilizando únicamente *crates* base (`serde`, `serde_json`, `argon2`, `rand`, `chrono`, `thiserror`, `tracing`).

## Qué se trabaja en cada unidad

- **UD2 (`RA2`):** sintaxis Rust 2024, `Option`/`Result`, *ownership & borrowing* y servidor HTTP/1.1 en `src/http/mod.rs`.
- **UD3 (`RA3`):** colecciones (`Vec`, `HashMap`), iteradores, formularios `GET`/`POST`, serialización JSON con `serde` y saneamiento XSS (`escapar_html`).
- **UD4 (`RA5`):** modelado idiomático sin herencia (`src/domain/mod.rs`: `struct`, `enum ItemCatalogo`, `trait ContenidoAudiovisual`, `trait RepositorioCatalogo`, `ErrorCatalogo` con `thiserror`) y separación MVC.
- **UD5 (`RA4`):** cookies `HttpOnly`/`SameSite=Lax`, sesiones concurrentes (`Arc<RwLock<...>>`), hash Argon2id (`src/auth/mod.rs`), control por roles (`Admin`/`Suscriptor`) y pruebas automatizadas (`tests/catalogo_tests.rs`).

## Ejecución y pruebas

```bash
cargo test
cargo clippy --all-targets
cargo run
# http://127.0.0.1:8080
```
