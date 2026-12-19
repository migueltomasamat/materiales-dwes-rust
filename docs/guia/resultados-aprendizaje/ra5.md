---
hide:
  - navigation
---

# RA5. Desarrolla aplicaciones web identificando y aplicando mecanismos para separar el código de presentación de la lógica de negocio.

| Propiedad | Valor |
| :--- | :--- |
| **Código** | `RA5` |
| **Peso en el módulo** | **10 %** |
| **Unidad didáctica asociada** | [UD4. Modelado del dominio, Traits, Enums y MVC](../../temario/ud04/index.md) |
| **Boletín de prácticas** | [Boletín UD4](../../ejercicios/ud04.md) |
| **Número de criterios** | 8 |

## Criterios de evaluación

| Código | Criterio de evaluación | Peso en el RA | Peso global en el módulo |
| :---: | :--- | :---: | :---: |
| **CE5a** | Se han identificado las ventajas de separar la lógica de negocio de los aspectos de presentación de la aplicación. | 10 % | 1,00 % |
| **CE5b** | Se han analizado y utilizado mecanismos y frameworks que permiten realizar esta separación y sus características principales. | 10 % | 1,00 % |
| **CE5c** | Se han utilizado objetos y controles en el servidor para generar el aspecto visual de la aplicación web en el cliente. | 15 % | 1,50 % |
| **CE5d** | Se han utilizado formularios generados de forma dinámica para responder a los eventos de la aplicación web. | 10 % | 1,00 % |
| **CE5e** | Se han identificado y aplicado los parámetros relativos a la configuración de la aplicación web. | 10 % | 1,00 % |
| **CE5f** | Se han escrito aplicaciones web con mantenimiento de estado y separación de la lógica de negocio. | 25 % | 2,50 % |
| **CE5g** | Se han aplicado los principios y patrones de diseño de la programación orientada a objetos. | 15 % | 1,50 % |
| **CE5h** | Se ha probado y documentado el código. | 5 % | 0,50 % |
| **Total** | **8 criterios de evaluación** | **100 %** | **10,00 %** |

---

## Rúbrica de evaluación (UD4 · POO idiomática en Rust: `struct`, `enum`, `trait`, `thiserror` y MVC en `netflix-rust`)

!!! info "Escala de consecución"
    Rúbrica alineada con los contenidos de [UD4](../../temario/ud04/index.md), los ejercicios prácticos del [Boletín UD4](../../ejercicios/ud04.md) y la arquitectura modular por capas (`domain/`, `storage/`, `http/`) de **`netflix-rust`** sin herencia clásica de clases.

<div class="rubric-wrap" markdown>

| Criterio (Peso) | Nivel 1 · No iniciado / Insuficiente (0–2) | Nivel 2 · En desarrollo / Básico (3–4) | Nivel 3 · Adecuado / Suficiente (5–6) | Nivel 4 · Avanzado / Notable (7–8) | Nivel 5 · Excelente / Sobresaliente (9–10) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CE5a** *(10 %)*<br>Ventajas de separar negocio y presentación | Mezcla almacenamiento, reglas de validación y generación de cadenas HTML dentro de un mismo `main.rs` sin percibir el acoplamiento. | Reconoce teóricamente la separación de responsabilidades, pero mantiene validaciones o consultas incrustadas en funciones de renderizado HTML. | Explica y aplica las ventajas de separar lógica de negocio y presentación (mantenibilidad, reutilización, testabilidad) dividiendo **`netflix-rust`** en **`domain/`**, **`storage/`** y **`http/`**. | Refactoriza código monolítico hacia una separación **MVC** limpia donde `http/` solo adapta peticiones/respuestas y renderiza vistas, sin acceder directamente a los contenedores internos de `AlmacenMemoria`. | Defiende la independencia del dominio (`src/domain/mod.rs` sin acoplamiento a `TcpStream` ni HTML), reduciendo el acoplamiento y permitiendo probar toda la lógica sin levantar red ni navegador. |
| **CE5b** *(10 %)*<br>Mecanismos de separación modular en Rust | No organiza el proyecto en módulos ni expone correctamente `lib.rs`, dejando todo el código en un único archivo. | Crea archivos sueltos con declaraciones `mod` inconsistentes o hace todo `pub` sin controlar las fronteras entre capas. | Estructura módulos y visibilidad idiomática (**`mod`**, **`pub`**, **`pub(crate)`**, reexportaciones desde `src/lib.rs`) y desacopla almacenamiento mediante el trait **`RepositorioCatalogo`**. | Combina módulos cohesivos, *trait bounds* / genéricos e inyección de dependencias por constructor o parámetro (`&dyn RepositorioCatalogo` / `Arc<AlmacenMemoria>`), preparando el salto a frameworks como Laravel for Rust. | Diseña una arquitectura modular de librería + binario (`lib.rs` + `main.rs`) extensible, con visibilidad mínima por capa, contratos claros y cero dependencias circulares entre `domain/`, `storage/` y `http/`. |
| **CE5c** *(15 %)*<br>Estructuras y enums para generar la vista | No modela entidades del dominio ni aprovecha tipos de Rust para representar los datos mostrados en pantalla. | Define `struct` anémicos sin métodos y construye HTML concatenando campos sueltos sin escapar ni dar formato uniforme. | Modela entidades del dominio (**`Pelicula`**, **`Serie`**, **`Usuario`**) con bloques **`impl`**, constructores validados (`Pelicula::nueva`) y métodos que suministran datos listos para las vistas HTML. | Aprovecha **`enum ItemCatalogo`** (polimorfismo cerrado), enums de dominio (**`Genero`**, **`Clasificacion`**, **`Rol`**) con `Display`/`FromStr` y el método por defecto `resumen()` del trait `ContenidoAudiovisual`. | Diseña tipos de dominio cohesivos y componentes de vista reutilizables que generan HTML5 semántico, accesible y escapado frente a XSS (`escapar_html`) sin filtrar lógica de negocio a las plantillas. |
| **CE5d** *(10 %)*<br>Formularios dinámicos y despacho de eventos | No genera formularios dinámicos desde los tipos de dominio ni despacha acciones hacia el manejador HTTP adecuado. | Crea formularios estáticos fijos duplicando listas de géneros o clasificaciones en vez de derivarlos de los enums del dominio. | Genera formularios dinámicamente desde el servidor (p. ej. opciones `<select>` iterando `Genero::TODOS`, formularios de edición precargados) y despacha eventos `GET`/`POST` en `manejar_peticion`. | Gestiona el ciclo completo de creación y edición conservando valores tras errores de validación (`ErrorCatalogo::Validacion`) y traduciendo cada variante de error a su código HTTP (`422`, `404`, `401`, `403`). | Implementa flujos interactivos desacoplados: generación dinámica desde enums/entidades, parseo seguro con `FromStr`, redirecciones PRG (`303 See Other`) y feedback claro y escapado en la vista. |
| **CE5e** *(10 %)*<br>Parámetros de configuración de la aplicación | Deja direcciones, puertos, rutas de exportación o secretos fijados a fuego dentro del código fuente. | Agrupa alguna constante suelta, pero mantiene valores dependientes del entorno mezclados en la lógica del dominio o sube `.env` al repositorio. | Centraliza los parámetros de ejecución mediante variables de entorno (`BIND_ADDR`, `RUST_LOG`), perfiles de `Cargo.toml` y `.env.example` versionado junto a `.gitignore`. | Carga y valida la configuración al arranque con valores por defecto seguros en desarrollo y fallo explícito ante valores inválidos en producción, sin acoplar `domain/` a `std::env`. | Construye una configuración tipada, desacoplada y validada al inicio (*fail-fast*), garantizando portabilidad total de `netflix-rust` entre equipos locales y contenedores Docker. |
| **CE5f** *(25 %)*<br>Aplicación con estado y separación de negocio | No integra estado, capas ni modelado de dominio de forma funcional; mezcla toda la aplicación en lógica procedural frágil. | Construye módulos aislados (`struct` o vistas sueltas) que no llegan a integrarse en el flujo real de `netflix-rust` con estado persistente. | Desarrolla **`netflix-rust`** integrando `domain/`, `storage/` y `http/`, mantenimiento de estado de sesión y manejo de errores mediante **`Result<T, ErrorCatalogo>`** sin `try/catch` ni `.unwrap()` en rutas. | Combina **`thiserror`** (`ErrorCatalogo`), `RepositorioCatalogo`, vistas separadas y estado de sesión concurrente, propagando fallos limpiamente con el operador **`?`** hasta la frontera HTTP. | Entrega una aplicación de arquitectura MVC idiomática en Rust: dominio puro y expresivo, cero duplicación, manejo exhaustivo de cada variante de `ErrorCatalogo` y experiencia de usuario fluida. |
| **CE5g** *(15 %)*<br>POO idiomática sin herencia clásica | Intenta imitar herencia de clases sin comprender el modelo de Rust, o crea `struct` sin encapsulación, invariantes ni contratos. | Usa `struct` + `impl` básicos, pero confunde cuándo emplear un `enum` frente a un `trait` o duplica métodos entre `Pelicula` y `Serie`. | Aplica correctamente **encapsulación por módulo** (`pub` / `pub(crate)`), **composición** (`struct` + `impl`), **polimorfismo cerrado** (`enum ItemCatalogo`), **traits** (`ContenidoAudiovisual`, `RepositorioCatalogo`) y **`Result` + `thiserror`**. | Demuestra polimorfismo abierto y cerrado con rigor: **genéricos** (`impl Trait` / `<T: ContenidoAudiovisual>`), **trait objects** (`&dyn ContenidoAudiovisual` con `Send + Sync`), métodos por defecto en traits y errores tipados con `thiserror`. | Aplica principios **SOLID** y patrones idiomáticos de Rust (*Repository*, *Newtype / Value Object*, conversión `From`/`FromStr`/`Display`), justificando con criterio la composición y `enum`/`trait` frente a la herencia clásica. |
| **CE5h** *(5 %)*<br>Pruebas y documentación del código | No prueba las estructuras, invariantes ni errores del dominio, ni documenta módulos, traits o uso del proyecto. | Realiza solo comprobaciones manuales informales con comentarios escasos o desactualizados. | Documenta structs, enums, traits y variantes de `ErrorCatalogo` con **`///` (`cargo doc`)** y escribe pruebas en **`cargo test`** (`tests/catalogo_tests.rs`) cubriendo casos válidos e inválidos. | Añade documentación `cargo doc` limpia sin advertencias, pruebas unitarias y de integración automatizadas (verificando variantes de `ErrorCatalogo` con `matches!`) y un `README.md` claro de arquitectura. | Mantiene documentación precisa (`cargo doc` + diagrama de módulos/capas) y una suite automatizada que garantiza contratos de traits, invariantes de dominio y ausencia de regresiones en `netflix-rust`. |

</div>

---

[:lucide-arrow-left: Volver a resultados de aprendizaje](index.md) · [Guía didáctica](../index.md#resultados-de-aprendizaje)
