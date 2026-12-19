---
hide:
  - navigation
---

# Decisiones y dudas de implementación (Rust + Laravel Rust beta)

!!! success "Revisión docente completada (`v0.1.0-alpha.2` · horizonte enero 2028)"
    Las **7 decisiones pedagógicas y técnicas** para migrar **DWES (2.º DAW)** hacia **Rust 1.100 (Edition 2024)** y **Laravel for Rust v0.4 (beta)** han sido validadas con el profesorado y aplicadas en `v0.1.0-alpha.2`. Primera impartición prevista: **enero de 2028**.

## Mapa de decisiones cerradas

| # | Área | UD / RA | Estado | Decisión aplicada en `v0.1.0-alpha.2` |
| :-: | :--- | :--- | :---: | :--- |
| 1 | [POO sin herencia de clases](#1-poo-sin-herencia-de-clases-ud4-ra5) | UD4 / RA5 (10 %) | ✅ Cerrada | Composición + `enum ItemCatalogo` + `trait` + `Result`/`thiserror` |
| 2 | [Ownership, Borrowing y Lifetimes](#2-curva-de-ownership-borrowing-y-lifetimes-ud2ud4) | UD2–UD4 / RA2–RA5 | ✅ Cerrada | `.clone()` permitido en UD2–UD4, cero `'a`, `Arc<RwLock>` encapsulado |
| 3 | [Ubicación de `async/await` y Tokio](#3-ubicacion-de-la-asincronia-asyncawait-future-tokio) | UD5→UD6 / RA4–RA6 | ✅ Cerrada | **1 sesión comparativa con JS** al arranque de UD6 (fuera de UD5) |
| 4 | [UD6: `rusqlite`, Laravel Rust y NoSQL](#4-ud6-con-laravel-rust-beta-frente-a-sql-de-bajo-nivel) | UD6 / RA6 (10 %) | ✅ Cerrada | **1–2 sesiones de `rusqlite`** en `netflix-rust` + Laravel Rust + columnas JSON |
| 5 | [Laravel Rust beta (horizonte 2028)](#5-inmadurez-beta-de-laravel-for-rust-v04-ud6ud9) | UD6–UD9 / RA6–RA9 | ✅ Cerrada | **Inertia v3 + React** en UD7 + apuesta directa por Laravel Rust (sin plan B) |
| 6 | [`TcpListener` y plantillas MiniJinja](#6-servidor-http-sin-framework-en-ud2ud5) | UD2–UD5 / RA2–RA5 | ✅ Cerrada | `std::net::TcpListener` puro + **`minijinja`** desde UD3 (`templates/*.html`) |
| 7 | [Evaluación, aula y `clippy`](#7-evaluacion-rubricas-y-riesgos-operativos-en-el-aula) | UD1–UD9 / RA1–RA9 | ✅ Cerrada | Cargo Workspace + Docker `--offline` + esqueleto precompilado + `clippy` progresivo |

---

## 1. POO sin herencia de clases (UD4 / RA5)

- **Decisión cerrada (Opción A):** en `netflix-rust` (`src/domain/mod.rs`) se enseñan los principios de POO con `struct`+`impl`, **`enum ItemCatalogo`** para polimorfismo cerrado (`Pelicula` / `Serie`), **`trait`** (`ContenidoAudiovisual`, `RepositorioCatalogo`) para contratos y puertos abiertos, y **`Result<T, ErrorCatalogo>` + `thiserror`** en lugar de `try/catch`. Los ejercicios clásicos de herencia profunda y métodos mágicos (`__get`/`__set`) se reconvierten a composición, `Display` y `TryFrom`.

## 2. Curva de Ownership, Borrowing y Lifetimes (UD2–UD4)

- **Decisión cerrada:** para evitar bloqueos con alumnado de nivel medio-bajo:
  1. **`.clone()` permitido sin penalización en UD2–UD4** y **cero *lifetimes* explícitos (`'a`)** evaluables en todo el curso.
  2. Prohibido `.unwrap()` sobre entradas HTTP desde UD3.
  3. **`Arc<RwLock<...>>`** viene encapsulado en la plantilla base de `netflix-rust` (`AlmacenMemoria`) para no refactorizar el servidor a mitad de trimestre, explicándose en detalle al llegar a UD5.

## 3. Ubicación de la asincronía (`async/await`, `Future`, Tokio)

- **Decisión cerrada (Opción B):** se retira el puente de Tokio de UD5/RA4 para no dispersar sesiones. La asincronía se introduce en **1 sesión práctica al arrancar UD6**, comparando `async/await` de Rust directamente con `Promise`/`async/await` de JavaScript (DWEC) y las 3 reglas prácticas (sin entrar en `Pin`, `Waker` ni `Future::poll`).

## 4. UD6 con Laravel Rust beta frente a SQL de bajo nivel

- **Decisión cerrada (4.1 Opción B + 4.2 Opción 1):**
  - **Arranque de UD6 (1–2 sesiones):** persistencia SQLite de bajo nivel con **`rusqlite`** en `netflix-rust` (`src/storage/sqlite.rs` implementando el mismo `trait RepositorioCatalogo` de UD4), practicando sentencias preparadas `?1`, prueba real de SQL Injection (`' OR '1'='1`) y columna `BLOB`.
  - **Resto de UD6:** salto a **`inmobiliaria-laravel-rust`** (Laravel for Rust v0.4: migraciones *forward-only*, `#[model]`, `.with(...)` sin N+1, `db::query!` y transacciones ACID).
  - **NoSQL:** comparativa teórica + columnas **JSON** (`db::Json`) en UD6; arquitectura políglota reservada para UD9.

## 5. Inmadurez beta de Laravel for Rust v0.4 (UD6–UD9)

- **Decisión cerrada (5.1 Opción A + 5.2 Opción 2):**
  - **UD7 (`RA8`):** se mantiene **Inertia v3 + React** como protagonista (con referencia a las vistas SSR MiniJinja nativas del framework).
  - **Horizonte de impartición (enero de 2028):** apuesta directa por **Laravel for Rust** sin plan B de Axum. Antes de iniciar el curso 2027/28 se actualizará a la versión estable vigente (revisando `MANTENIMIENTO_CURSOS.md`) y se congelará `Cargo.lock` durante todo el año académico.

## 6. Servidor HTTP sin framework en UD2–UD5

- **Decisión cerrada (Opción B):** se mantiene `std::net::TcpListener` puro (sin framework web), incorporando **`minijinja`** desde **UD3** con archivos HTML limpios en `proyectos-rust/netflix-rust/templates/` (`base.html`, `catalogo.html`, `login.html`, `mensaje.html`) y **auto-escape XSS automático** (UD2 permanece en Rust puro con `escapar_html`).

## 7. Evaluación, rúbricas y riesgos operativos en el aula

- **Decisiones cerradas (7.1 + 7.2 + 7.3):**
  1. **Entorno de aula:** Cargo Workspace / `CARGO_TARGET_DIR` compartido + imagen Docker/devcontainer pre-horneada con soporte `--offline`.
  2. **Exámenes prácticos:** entrega obligatoria de un **repositorio esqueleto precompilado** con `Cargo.lock` bloqueado y ejercicios/tests independientes (ver [Pruebas objetivas](guia/instrumentos/pruebas-objetivas.md)).
  3. **Política progresiva de `cargo clippy`:** informativo en UD2–UD4 (exigiendo solo `cargo fmt` y compilación limpia); **`cargo clippy --all-targets -- -D warnings`** exigible desde UD5 y UD7–UD9.
