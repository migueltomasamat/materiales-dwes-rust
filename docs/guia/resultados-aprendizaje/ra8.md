---
hide:
  - navigation
---

# RA8. Genera páginas web dinámicas analizando y utilizando tecnologías y frameworks del servidor web que añadan código al lenguaje de marcas.

| Propiedad | Valor |
| :--- | :--- |
| **Código** | `RA8` |
| **Peso en el módulo** | **8 %** |
| **Unidad didáctica asociada** | [UD7. Desarrollo full-stack con Laravel Rust (Inertia + Policies)](../../temario/ud07/index.md) |
| **Boletín de prácticas** | [Boletín UD7](../../ejercicios/ud07.md) |
| **Número de criterios** | 7 |

## Criterios de evaluación

| Código | Criterio de evaluación | Peso en el RA | Peso global en el módulo |
| :---: | :--- | :---: | :---: |
| **CE8a** | Se han identificado las diferencias entre la ejecución de código en el servidor y en el cliente web. | 10 % | 0,80 % |
| **CE8b** | Se han reconocido las ventajas de unir ambas tecnologías en el proceso de desarrollo de programas. | 15 % | 1,20 % |
| **CE8c** | Se han identificado las tecnologías y frameworks relacionadas con la generación por parte del servidor de páginas web con guiones embebidos. | 15 % | 1,20 % |
| **CE8d** | Se han utilizado estas tecnologías y frameworks para generar páginas web que incluyan interacción con el usuario. | 15 % | 1,20 % |
| **CE8e** | Se han utilizado estas tecnologías y frameworks, para generar páginas web que incluyan verificación de formularios. | 15 % | 1,20 % |
| **CE8f** | Se han utilizado estas tecnologías y frameworks para generar páginas web que incluyan modificación dinámica de su contenido y su estructura. | 15 % | 1,20 % |
| **CE8g** | Se han aplicado estas tecnologías y frameworks en la programación de aplicaciones web. | 15 % | 1,20 % |
| **Total** | **7 criterios de evaluación** | **100 %** | **8,00 %** |

---

## Rúbrica de evaluación (UD7 · Laravel for Rust v0.4.0, Inertia v3 + React, Policies, Jobs y Schedule en `inmobiliaria-laravel-rust`)

!!! info "Escala de consecución"
    Rúbrica alineada con los contenidos de [UD7](../../temario/ud07/index.md), los ejercicios prácticos del [Boletín UD7](../../ejercicios/ud07.md) y la aplicación *full-stack* **DAWmobiliaria (`inmobiliaria-laravel-rust`)** construida con **Laravel for Rust v0.4.0 (beta)**.

<div class="rubric-wrap" markdown>

| Criterio (Peso) | Nivel 1 · No iniciado / Insuficiente (0–2) | Nivel 2 · En desarrollo / Básico (3–4) | Nivel 3 · Adecuado / Suficiente (5–6) | Nivel 4 · Avanzado / Notable (7–8) | Nivel 5 · Excelente / Sobresaliente (9–10) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CE8a** *(10 %)*<br>Diferencias entre ejecución servidor y cliente | Confunde qué lógica se ejecuta en **Laravel for Rust** (servidor) y qué parte se ejecuta en el navegador (React/JS). | Distingue de forma superficial backend y frontend, pero delega validaciones críticas o permisos exclusivamente al cliente React. | Diferencia con claridad la ejecución en servidor (**Laravel for Rust v0.4**: `src/app.rs`, rutas, middleware, modelos, validación, policies, sesión) de la ejecución en cliente (**Inertia v3 + React**). | Explica con precisión el ciclo de una petición HTTP (`src/app.rs` → `with_routing` → `with_middleware` → handler → respuesta HTML o JSON Inertia) y cuándo usar SSR frente a componentes interactivos React. | Argumenta decisiones arquitectónicas entre páginas web server-driven (**Inertia v3 + React**), endpoints API REST y vistas HTML, garantizando que toda regla de negocio y seguridad se impone siempre en el servidor. |
| **CE8b** *(15 %)*<br>Ventajas de combinar servidor y cliente | No integra el backend de Laravel Rust con el frontend ni comprende cómo cooperan ambos lados para ofrecer interactividad fluida. | Renderiza HTML básico sin aprovechar **Inertia v3**, *props* compartidas ni compilación de activos con Vite (`resources/js/app.tsx`). | Reconoce y aplica la integración de **Laravel for Rust v0.4** con **`inertia::middleware(HandleInertiaRequests)`**, `resources/views/app.html` y páginas **React** para crear flujos fluidos sin duplicar una SPA independiente. | Aprovecha con soltura el puente servidor-cliente en **`inmobiliaria-laravel-rust`**: *props* tipadas, navegación sin recargas completas, middleware personalizado y activos empaquetados con Vite. | Diseña flujos *full-stack* equilibrados que aprovechan el tipado estático de Rust en el backend y la reactividad de React/Inertia v3 en el cliente sin duplicar validaciones ni comprometer rendimiento ni seguridad. |
| **CE8c** *(15 %)*<br>Tecnologías del framework Laravel for Rust v0.4 | Desconoce la estructura de **`inmobiliaria-laravel-rust`** (`src/app.rs`, `src/routes/`, `src/models/`, `resources/`) o no consigue compilarla. | Configura rutas o modelos de forma parcial y desordenada sin respetar las convenciones de **Laravel for Rust v0.4.0 (beta)**. | Configura correctamente **`src/app.rs`** (`Application::configure()`, `with_migrations`, `with_auth`, `with_routing`, `with_middleware`), rutas **`web.rs` / `api.rs`**, modelos `#[model]` y vistas **Inertia v3 + React**. | Domina relaciones tipadas (**`#[belongs_to]`**, **`#[has_many]`**, **`#[has_one]`** con `BelongsTo`, `HasMany`, `HasOne<Option<T>>`), **`Query<T>`** (`#[laravel::query]`), *Route Model Binding* y `.health("/up")`. | Aprovecha el ecosistema completo de **Laravel for Rust v0.4** manteniendo código limpio, idiomático y compilado sin advertencias en rutas (`web.rs`/`api.rs`/`channels.rs`), modelos, autenticación, políticas, colas y consola. |
| **CE8d** *(15 %)*<br>Interacción con el usuario y autenticación | No implementa navegación, listados ni páginas interactivas funcionales, o permite acciones protegidas sin sesión ni rol. | Crea vistas básicas que muestran datos, pero sin componentes React reutilizables, sin filtros ni controles adaptados al usuario autenticado. | Implementa páginas interactivas en **Inertia v3 + React** conectadas a `web.rs`/`api.rs`, integrando **`#[derive(Authenticatable)]`** (`auth.session::<model::Users<User>>()`, `RememberToken`) y controles según sesión. | Incorpora autorización declarativa mediante **`#[policy]`** (**`InmueblePolicy`**: `before`, `create`, `update`, `delete`) invocada con `user.authorize(...)`, filtros dinámicos (`Query<FiltroInmuebles>`) y vistas de detalle con relaciones precargadas. | Ofrece una experiencia de usuario modular, accesible y blindada: componentes React reutilizables, escape seguro de salidas, estados vacíos/error cuidados y coherencia total entre la interfaz y las políticas del servidor. |
| **CE8e** *(15 %)*<br>Verificación de formularios (`Valid<T>`) | Los formularios no validan en servidor, aceptan datos inconsistentes o devuelven errores `500` ante entradas inválidas. | Añade comprobaciones manuales sueltas en el handler sin usar `Valid<T>` ni devolver errores estructurados `422` por campo. | Valida los datos de entrada con **`Valid<T>`** (**`#[laravel::input(fills = Inmueble)]`** + **`#[validate(...)]`**) aplicando reglas declarativas (`required`, `min_length`, `max_length`, `min_value`, `max_value`) y mostrando errores en el formulario. | Aprovecha validación avanzada con **`#[validate(authenticated)]`**, **`#[transform(uppercase)]`**, **`exists(Ciudad::id)`**, **`unique(Inmueble::referencia_catastral)`** y **`one_of([...])`**, más invariantes adicionales del dominio (`ReferenciaCatastral`). | Garantiza formularios blindados frente a asignación masiva y manipulación del cliente: validación y normalización declarativa en Rust, autorización previa vía `InmueblePolicy` y feedback claro campo a campo en Inertia/React. |
| **CE8f** *(15 %)*<br>Modificación dinámica, colas y planificación | No realiza operaciones dinámicas persistentes ni refleja cambios en el estado de la aplicación ni en tareas en segundo plano. | Implementa altas o lecturas parciales, pero falla al actualizar/eliminar registros o bloquea peticiones HTTP con tareas lentas. | Ejecuta mutaciones dinámicas completas en **`inmobiliaria-laravel-rust`** (alta, consulta, actualización y borrado con `InmueblePolicy`), reflejando los cambios en las vistas y en las respuestas JSON. | Despacha trabajo asíncrono mediante colas **`#[job]`** (**`SincronizarCatastro`** con `#[derive(Queueable)]` y `.dispatch().await?`) para operaciones externas sin bloquear la respuesta al usuario. | Coordina mutaciones de datos, vistas Inertia v3, colas **`#[job]`** y tareas periódicas con **`#[schedule::tasks]`** (`src/console/mod.rs`), verificando el correcto encadenamiento asíncrono mediante `#[laravel::test]` y `queue::fake()`. |
| **CE8g** *(15 %)*<br>Aplicación integral del framework | No logra integrar las distintas piezas de **Laravel for Rust v0.4** en una aplicación reproducible y compilable. | El proyecto arranca con incidencias, carece de *factories*/datos semilla reproducibles o presenta fallos al ejecutar `cargo test`. | Integra en **`inmobiliaria-laravel-rust`**: `src/app.rs`, rutas `web.rs`/`api.rs`, relaciones `#[model]`, `Authenticatable`, `#[policy]` y **`#[factory]`** (`InmuebleFactory`, `UserFactory`) reconstruibles con migraciones y seeders. | Combina *factories* con estados personalizados (`UserFactory::admin()`, `.unverified()`, `Faker::unique()`), colas `#[job]`, planificación `#[schedule::tasks]`, Inertia v3 + React y pruebas **`#[laravel::test]`** en verde. | Entrega una aplicación **Laravel for Rust v0.4.0** completa, limpia y 100 % reproducible desde Git (`cargo test` y `cargo clippy` limpios), alineada con el código real del framework beta y sin inventar APIs inexistentes. |

</div>

---

[:lucide-arrow-left: Volver a resultados de aprendizaje](index.md) · [Guía didáctica](../index.md#resultados-de-aprendizaje)
