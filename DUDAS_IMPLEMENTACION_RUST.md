# Decisiones y dudas de implementación — `materiales-dwes-rust` (`v0.1.0-alpha.2`)

> Registro pedagógico y técnico de la migración de **DWES (2.º DAW · 160 h · 9 RAs / 66 CEs)** desde PHP 8.6 + Laravel 13 hacia **Rust 1.100.1 (Edition 2024)** y **Laravel for Rust v0.4.0 (beta)**.
>
> **Horizonte de primera impartición:** **enero de 2028** (perfil medio de alumnado de nivel moderado → prioridad máxima a evitar bloqueos innecesarios con el *borrow checker* o configuración de aula).
>
> **Estado de revisión docente (19 de diciembre de 2026):** **7 de 7 decisiones validadas y aplicadas en `v0.1.0-alpha.2`**.

## Mapa de decisiones cerradas

| # | Área | UD / RA | Estado | Decisión final aplicada en `v0.1.0-alpha.2` |
| :-: | :--- | :--- | :---: | :--- |
| 1 | POO sin herencia de clases | UD4 / RA5 (10 %) | ✅ Cerrada | **Opción A:** `struct`+`impl`, `enum ItemCatalogo` (polimorfismo cerrado), `trait` para contratos/puertos (`ContenidoAudiovisual`, `RepositorioCatalogo`) y `Result`+`thiserror`. Ejercicios clásicos reconvertidos a `Display`/`TryFrom`/composición. |
| 2 | Ownership, Borrowing y Lifetimes | UD2–UD4 / RA2–RA5 | ✅ Cerrada | **`.clone()` permitido sin penalización en UD2–UD4**, cero *lifetimes* `'a` evaluables en todo el curso, prohibido `.unwrap()` en rutas HTTP desde UD3, y **Opción A:** `Arc<RwLock<...>>` encapsulado en la plantilla base de `netflix-rust`. |
| 3 | Ubicación de `async/await` y Tokio | UD5→UD6 / RA4–RA6 | ✅ Cerrada | **Opción B:** se retira el bloque de Tokio de UD5/RA4 y se imparte en **1 sesión práctica al inicio de UD6** comparándolo directamente con `async/await` de JavaScript (DWEC). |
| 4 | UD6: `rusqlite`, Laravel Rust y NoSQL | UD6 / RA6 (10 %) | ✅ Cerrada | **4.1 Opción B + 4.2 Opción 1:** 1–2 sesiones iniciales con **`rusqlite`** síncrono sobre `netflix-rust` (`RepositorioSqlite`, sentencias preparadas `?1`, prueba SQLi y `BLOB`), salto a `inmobiliaria-laravel-rust`, y NoSQL como comparativa + columnas JSON (`db::Json`) dejando lo políglota para UD9. |
| 5 | Fase beta de Laravel Rust v0.4 | UD6–UD9 / RA6–RA9 | ✅ Cerrada | **5.1 Opción A + 5.2 Opción 2:** **Inertia v3 + React** como protagonista en UD7 y apuesta directa por **Laravel for Rust** sin plan B de Axum (actualizando antes de **enero de 2028** y congelando `Cargo.lock` durante el curso). |
| 6 | `TcpListener` y plantillas HTML | UD2–UD5 / RA2–RA5 | ✅ Cerrada | **Opción B:** `std::net::TcpListener` puro (sin framework) + **`minijinja`** desde **UD3** (`templates/*.html`, herencia `{% extends %}` y auto-escape XSS automático; UD2 se mantiene en Rust puro). |
| 7 | Evaluación, aula y `clippy` | UD1–UD9 / RA1–RA9 | ✅ Cerrada | **7.1** Cargo Workspace/`CARGO_TARGET_DIR` + Docker `--offline`; **7.2** exámenes sobre esqueleto precompilado con `Cargo.lock` bloqueado y tests independientes; **7.3** `clippy` progresivo (informativo en UD2–UD4; `-D warnings` desde UD5/UD7). |

---

## Seguimiento técnico antes de enero de 2028

Aunque las 7 decisiones pedagógicas quedan cerradas en `v0.1.0-alpha.2`, al acercarse el curso 2027/28 (antes de enero de 2028) deberá realizarse una revisión técnica de mantenimiento:

- [ ] Actualizar `laravel-rust` de `0.4.x` a la versión estable vigente (probablemente `1.x` en 2027/28) y congelar `Cargo.lock` para el curso.
- [ ] Verificar que `proyectos-rust/netflix-rust` (`cargo test` + `clippy`) y `proyectos-rust/inmobiliaria-laravel-rust` (`#[laravel::test]` + `clippy`) pasan al 100 % en la imagen Docker del aula (`rust` + `cmake` + Node.js LTS).
- [ ] Preparar la imagen Docker / devcontainer del aula con caché `--offline` de Cargo para pruebas prácticas presenciales.
