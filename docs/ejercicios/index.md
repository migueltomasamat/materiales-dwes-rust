---
hide:
  - navigation
---

# Boletines de ejercicios · DWES (Rust)

Cada unidad didáctica cuenta con un boletín práctico progresivo alineado explícitamente con los criterios de evaluación oficiales (`CE`) de su Resultado de Aprendizaje (`RA`). En el bloque sin framework (`UD1`–`UD5`), las prácticas giran en torno al proyecto compilable **`netflix-rust`** y se verifican mediante **`cargo test`**, **`cargo clippy`** y comprobaciones HTTP reales.

| UD | Boletín | RA asociado | Peso | Proyecto base | Verificación principal |
| :-: | :--- | :-: | :-: | :--- | :--- |
| **UD1** | [Boletín UD1 · Arquitecturas web y ecosistema Rust](ud01.md) | [RA1](../guia/resultados-aprendizaje/ra1.md) | 2 % | Entorno + Docker + `netflix-rust` | `rustup`, `docker compose`, `cargo test`, `curl` |
| **UD2** | [Boletín UD2 · Fundamentos de Rust y HTTP](ud02.md) | [RA2](../guia/resultados-aprendizaje/ra2.md) | 10 % | `netflix-rust` | `cargo test` + `cargo clippy` |
| **UD3** | [Boletín UD3 · Colecciones, iteradores y formularios](ud03.md) | [RA3](../guia/resultados-aprendizaje/ra3.md) | 20 % | `netflix-rust` | `cargo test` + `cargo doc` |
| **UD4** | [Boletín UD4 · Dominio, Traits, Enums y MVC](ud04.md) | [RA5](../guia/resultados-aprendizaje/ra5.md) | 10 % | `netflix-rust` | `cargo test` + `cargo clippy` |
| **UD5** | [Boletín UD5 · Estado, autenticación, pruebas y trazabilidad](ud05.md) | [RA4](../guia/resultados-aprendizaje/ra4.md) | 15 % | `netflix-rust` | `cargo test` + `clippy -D warnings` |
| **UD6** | [Boletín UD6 · Acceso a datos: `rusqlite` y Laravel Rust](ud06.md) | [RA6](../guia/resultados-aprendizaje/ra6.md) | 10 % | `netflix-rust` → `inmobiliaria-laravel-rust` | `cargo test` + `#[laravel::test]` |
| **UD7** | [Boletín UD7 · Desarrollo full-stack con Laravel Rust](ud07.md) | [RA8](../guia/resultados-aprendizaje/ra8.md) | 8 % | `inmobiliaria-laravel-rust` | `#[laravel::test]` |
| **UD8** | [Boletín UD8 · Servicios web y APIs REST](ud08.md) | [RA7](../guia/resultados-aprendizaje/ra7.md) | 15 % | `inmobiliaria-laravel-rust` | `#[laravel::test]` + `curl` |
| **UD9** | [Boletín UD9 · Arquitectura empresarial, System Design y BI](ud09.md) | [RA9](../guia/resultados-aprendizaje/ra9.md) | 10 % | `inmobiliaria-laravel-rust` | `#[laravel::test]` + Docker |

!!! tip "Flujo recomendado en cada ejercicio (UD2–UD5)"
    1. Lee el código real de `proyectos-rust/netflix-rust/src/` indicado en el enunciado.
    2. Implementa el cambio pedido respetando las reglas de la unidad (`.clone()` permitido en UD2–UD4; prohibido `.unwrap()` en rutas HTTP desde UD3; `clippy -D warnings` exigible desde UD5).
    3. Añade al menos un test en `tests/` (o en `#[cfg(test)]`) y valida todo el proyecto con `cargo test && cargo clippy --all-targets`.

[:lucide-arrow-left: Volver al inicio](../index.md) · [Ver mapa del temario](../temario/index.md)
