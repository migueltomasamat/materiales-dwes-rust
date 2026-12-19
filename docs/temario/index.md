---
hide:
  - navigation
---

# Temario · Desarrollo Web en Entorno Servidor (Rust)

El temario del módulo **Desarrollo Web en Entorno Servidor (2.º DAW)** está estructurado en **9 unidades didácticas** alineadas con los 9 Resultados de Aprendizaje oficiales (`RA1`–`RA9`). Esta edición piloto (`v0.1.0-alpha.2`) sustituye PHP 8.6 + Laravel 13 por **Rust 1.100.1 (Edition 2024)** y **Laravel for Rust v0.4.0 (beta)**.

!!! info "Dos proyectos reales y compilables a lo largo del curso"
    - **Bloque I (UD2–UD5 + arranque de UD6 · Sin framework):** [`netflix-rust`](ud02/index.md#7-el-servidor-http-base-en-netflix-rust) — servidor HTTP/1.1 propio sobre `std::net::TcpListener`, plantillas HTML **MiniJinja** desde UD3, modelado del dominio con `struct`/`enum`/`trait`, colecciones, iteradores, formularios `GET`/`POST`, sesiones concurrentes con `Arc<RwLock<...>>`, Argon2id, `cargo test`, `tracing` y persistencia inicial SQLite con **`rusqlite`** al abrir UD6.
    - **Bloque II (UD6–UD9 · Framework full-stack):** `inmobiliaria-laravel-rust` (**DAWmobiliaria**) — aplicación full-stack sobre **Laravel for Rust v0.4.0 (beta)** con puente `async/await` desde JavaScript, SQLite/PostgreSQL, Inertia v3 + React, APIs REST, Bearer Guards, colas y *workflows* duraderos.

---

## Mapa completo de unidades didácticas

| UD | Unidad Didáctica | Proyecto base | RA | Peso | Enfoque principal | Boletín |
| :-: | :--- | :--- | :-: | :-: | :--- | :-: |
| **[UD1](ud01/index.md)** | Arquitecturas web y ecosistema Rust | Entorno local + Docker | [RA1](../guia/resultados-aprendizaje/ra1.md) | 2 % | Cliente/Servidor, SSR vs SPA, 3 capas, MVC, Cargo Workspace, Docker `rust:1.100-bookworm`, RustRover vs VS Code | [Boletín UD1](../ejercicios/ud01.md) |
| **[UD2](ud02/index.md)** | Fundamentos de Rust y servidor HTTP | `netflix-rust` | [RA2](../guia/resultados-aprendizaje/ra2.md) | 10 % | Edition 2024, tipos, `Option`/`Result`, `match`, Ownership & Borrowing, `TcpListener` HTTP/1.1 | [Boletín UD2](../ejercicios/ud02.md) |
| **[UD3](ud03/index.md)** | Colecciones, iteradores, formularios y MiniJinja | `netflix-rust` | [RA3](../guia/resultados-aprendizaje/ra3.md) | 20 % | `Vec`, `HashMap`, `&[T]`, iteradores, *closures*, `String`/`&str`, `chrono`, formularios, **MiniJinja**, `serde`, XSS y `cargo doc` | [Boletín UD3](../ejercicios/ud03.md) |
| **[UD4](ud04/index.md)** | Dominio, Traits, Enums y MVC | `netflix-rust` | [RA5](../guia/resultados-aprendizaje/ra5.md) | 10 % | POO idiomática sin herencia: `struct`+`impl`, `enum`, `trait`, genéricos, `thiserror` y MVC con `templates/` | [Boletín UD4](../ejercicios/ud04.md) |
| **[UD5](ud05/index.md)** | Estado, autenticación, pruebas y trazabilidad | `netflix-rust` | [RA4](../guia/resultados-aprendizaje/ra4.md) | 15 % | Cookies seguras, `Arc<RwLock>`, Argon2id, roles (`403`), `cargo test`, `clippy -D warnings` y `tracing` | [Boletín UD5](../ejercicios/ud05.md) |
| **[UD6](ud06/index.md)** | Acceso a datos: `rusqlite` y Laravel Rust | `netflix-rust` → `inmobiliaria-laravel-rust` | [RA6](../guia/resultados-aprendizaje/ra6.md) | 10 % | 1–2 sesiones `rusqlite` (`?1`, SQLi, `BLOB`), puente `async/await` + Tokio, `#[model]`, migraciones *forward-only*, `db::query!` y JSON | [Boletín UD6](../ejercicios/ud06.md) |
| **[UD7](ud07/index.md)** | Desarrollo full-stack con Laravel Rust | `inmobiliaria-laravel-rust` | [RA8](../guia/resultados-aprendizaje/ra8.md) | 8 % | Rutas, `Valid<T>`, Inertia v3 + React, `#[policy]`, sesiones y testing | [Boletín UD7](../ejercicios/ud07.md) |
| **[UD8](ud08/index.md)** | Servicios web y APIs REST | `inmobiliaria-laravel-rust` | [RA7](../guia/resultados-aprendizaje/ra7.md) | 15 % | Endpoints JSON, Bearer Guards, errores HTTP, consumo de APIs externas | [Boletín UD8](../ejercicios/ud08.md) |
| **[UD9](ud09/index.md)** | Arquitectura empresarial, System Design y BI | `inmobiliaria-laravel-rust` | [RA9](../guia/resultados-aprendizaje/ra9.md) | 10 % | Colas, `#[job]`, `#[workflow]` duradero, caché, observabilidad y escalabilidad | [Boletín UD9](../ejercicios/ud09.md) |

---

## Progresión pedagógica del bloque Rust puro (UD1–UD5)

Para que la curva de aprendizaje de Rust no frene la adquisición de competencias web, el curso aplica una **escalera en 3 peldaños** detallada en [Dudas de implementación en Rust](../dudas-rust.md):

1. **UD2–UD4 (*Sin pelea con el borrow checker*):** priorizamos `String`, `Vec`, iteradores y `Option`/`Result`. **`.clone()` está permitido sin penalización en UD2–UD4**, **no se escriben *lifetimes* explícitos (`'a`)** y `cargo clippy` es informativo. Desde UD3 incorporamos **MiniJinja** y queda prohibido usar `.unwrap()` en rutas HTTP.
2. **UD4 (*Diseño modular e idiomático*):** introducimos `struct` + `impl`, `enum ItemCatalogo`, `trait ContenidoAudiovisual`, `trait RepositorioCatalogo`, errores tipados con `thiserror` y separación MVC con `templates/`.
3. **UD5 (*Concurrencia segura y calidad estricta*):** trabajamos el patrón **`Arc<RwLock<T>>`** (ya encapsulado en la plantilla base), Argon2id, roles, `tracing` y exigimos `cargo clippy --all-targets -- -D warnings`. En **UD6** arrancamos con 1–2 sesiones de **`rusqlite`** y **1 sesión puente de `async/await` (desde JS hacia Tokio)** antes de abrir Laravel for Rust.

---

## Secuencia del bloque sin framework (57 % del módulo)

```text
UD1 (RA1 · 2 %)   ──► Arquitecturas web, Docker, Cargo Workspace y flujo de compilación
UD2 (RA2 · 10 %)  ──► Sintaxis Rust 2024, Ownership/Borrowing y servidor HTTP sobre TcpListener
UD3 (RA3 · 20 %)  ──► Vec/HashMap, iteradores, formularios GET/POST, serde, XSS y cargo doc
UD4 (RA5 · 10 %)  ──► Structs, Enums, Traits, Genéricos, thiserror y separación MVC
UD5 (RA4 · 15 %)  ──► Cookies, Arc<RwLock>, Argon2id, roles, cargo test, clippy y tracing
UD6 (RA6 · 10 %)  ──► rusqlite (1–2 sesiones) + puente async/await (JS → Tokio) + Laravel Rust BD
```

[:lucide-arrow-left: Volver al inicio](../index.md) · [Ver boletines de ejercicios](../ejercicios/index.md) · [Dudas de implementación (Beta)](../dudas-rust.md)
