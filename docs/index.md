---
hide:
  - navigation
  - toc
---

# Desarrollo Web en Entorno Servidor · Edición Rust

**2.º Curso · Ciclo Formativo de Grado Superior en Desarrollo de Aplicaciones Web (DAW)** · **Versión [`v0.1.0-alpha.2`](versiones.md)**

!!! warning "Edición piloto en Rust 1.100 + Laravel for Rust v0.4 (beta · horizonte enero 2028)"
    Esta es la versión piloto (**`v0.1.0-alpha.2`**) de los apuntes de DWES migrados a **Rust 1.100 (Edition 2024)** y **Laravel for Rust v0.4 (beta)**, con las **7 decisiones pedagógicas ya validadas con el docente** (horizonte de primera impartición: **enero de 2028**). Para la edición estable en PHP 8.6 + Laravel 13, consulta [`materiales-dwes` v1.0.0](https://migueltomasamat.github.io/materiales-dwes/). Consulta el registro de decisiones en **[Decisiones y dudas (Beta)](dudas-rust.md)**.

## Anuncios

!!! info "Gestión de grupo y entregas"
    Los aspectos particulares de cada grupo (calendario de sesiones, fechas de pruebas objetivas, entregas de prácticas y proyecto de evaluación) se publican y gestionan exclusivamente a través de **Aules**.

---

## Acceso rápido

<div class="grid cards" markdown>

-   **Guía del Módulo**

    ---

    Objetivos, resultados de aprendizaje (`RA1`–`RA9`), **rúbricas detalladas de 5 niveles** adaptadas a Rust, instrumentos de evaluación y contacto docente.

    [:octicons-arrow-right-24: Abrir guía didáctica](guia/index.md)

-   **Temario (UD1–UD9)**

    ---

    Unidades completas con dos proyectos reales compilables: **`netflix-rust`** (UD2–UD5 sin framework) e **`inmobiliaria-laravel-rust`** (UD6–UD9 con Laravel Rust v0.4).

    [:octicons-arrow-right-24: Ver mapa de unidades](temario/index.md)

-   **Boletines de Ejercicios**

    ---

    9 boletines prácticos alineados con los criterios de evaluación (`CE1a`–`CE9h`), con tests verificables mediante `cargo test` y `#[laravel::test]`.

    [:octicons-arrow-right-24: Ir a los boletines](ejercicios/index.md)

-   **Recursos y Dudas (Beta)**

    ---

    Repositorios Rust, bibliografía, manuales de Cargo/Clippy/Tokio/Laravel Rust y el documento de **revisión pedagógica** de la migración a Rust.

    [:octicons-arrow-right-24: Centro de recursos](recursos/index.md) · [:octicons-arrow-right-24: Dudas beta](dudas-rust.md)

</div>

---

## Mapa rápido de unidades

| UD | Unidad Didáctica | Proyecto base | RA asociado | Peso | Apuntes | Boletín |
| :-: | :--- | :--- | :-: | :-: | :-: | :-: |
| **UD1** | Selección de arquitecturas web y ecosistema Rust | Entorno local + Docker | [RA1](guia/resultados-aprendizaje/ra1.md) | 2 % | [Ver UD1](temario/ud01/index.md) | [Boletín](ejercicios/ud01.md) |
| **UD2** | Fundamentos de Rust, Ownership y servidor HTTP | `netflix-rust` (sin framework) | [RA2](guia/resultados-aprendizaje/ra2.md) | 10 % | [Ver UD2](temario/ud02/index.md) | [Boletín](ejercicios/ud02.md) |
| **UD3** | Colecciones, iteradores, formularios y MiniJinja | `netflix-rust` (sin framework) | [RA3](guia/resultados-aprendizaje/ra3.md) | 20 % | [Ver UD3](temario/ud03/index.md) | [Boletín](ejercicios/ud03.md) |
| **UD4** | Modelado del dominio, Traits, Enums y MVC | `netflix-rust` (sin framework) | [RA5](guia/resultados-aprendizaje/ra5.md) | 10 % | [Ver UD4](temario/ud04/index.md) | [Boletín](ejercicios/ud04.md) |
| **UD5** | Estado, sesiones, Argon2id, pruebas y trazabilidad | `netflix-rust` (sin framework) | [RA4](guia/resultados-aprendizaje/ra4.md) | 15 % | [Ver UD5](temario/ud05/index.md) | [Boletín](ejercicios/ud05.md) |
| **UD6** | Acceso a datos: `rusqlite`, `async/await` y Laravel Rust | `netflix-rust` → `inmobiliaria-laravel-rust` | [RA6](guia/resultados-aprendizaje/ra6.md) | 10 % | [Ver UD6](temario/ud06/index.md) | [Boletín](ejercicios/ud06.md) |
| **UD7** | Desarrollo full-stack con Laravel Rust (Inertia + Policies) | `inmobiliaria-laravel-rust` | [RA8](guia/resultados-aprendizaje/ra8.md) | 8 % | [Ver UD7](temario/ud07/index.md) | [Boletín](ejercicios/ud07.md) |
| **UD8** | Servicios web, APIs REST, Bearer Guards y consumo HTTP | `inmobiliaria-laravel-rust` | [RA7](guia/resultados-aprendizaje/ra7.md) | 15 % | [Ver UD8](temario/ud08/index.md) | [Boletín](ejercicios/ud08.md) |
| **UD9** | Arquitectura empresarial, System Design, Workflows y BI | `inmobiliaria-laravel-rust` | [RA9](guia/resultados-aprendizaje/ra9.md) | 10 % | [Ver UD9](temario/ud09/index.md) | [Boletín](ejercicios/ud09.md) |
