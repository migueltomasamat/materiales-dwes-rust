---
hide:
  - navigation
---

# RA2. Escribe sentencias ejecutables por un servidor web reconociendo y aplicando procedimientos de integración del código en lenguajes de marcas.

| Propiedad | Valor |
| :--- | :--- |
| **Código** | `RA2` |
| **Peso en el módulo** | **10 %** |
| **Unidad didáctica asociada** | [UD2. Fundamentos de Rust, Ownership y servidor HTTP](../../temario/ud02/index.md) |
| **Boletín de prácticas** | [Boletín UD2](../../ejercicios/ud02.md) |
| **Número de criterios** | 8 |

## Criterios de evaluación

| Código | Criterio de evaluación | Peso en el RA | Peso global en el módulo |
| :---: | :--- | :---: | :---: |
| **CE2a** | Se han reconocido los mecanismos de generación de páginas web a partir de lenguajes de marcas con código embebido. | 5 % | 0,50 % |
| **CE2b** | Se han identificado las principales tecnologías asociadas. | 5 % | 0,50 % |
| **CE2c** | Se han utilizado etiquetas para la inclusión de código en el lenguaje de marcas. | 10 % | 1,00 % |
| **CE2d** | Se ha reconocido la sintaxis del lenguaje de programación que se ha de utilizar. | 30 % | 3,00 % |
| **CE2e** | Se han escrito sentencias simples y se han comprobado sus efectos en el documento resultante. | 20 % | 2,00 % |
| **CE2f** | Se han utilizado directivas para modificar el comportamiento predeterminado. | 5 % | 0,50 % |
| **CE2g** | Se han utilizado los distintos tipos de variables y operadores disponibles en el lenguaje. | 20 % | 2,00 % |
| **CE2h** | Se han identificado los ámbitos de utilización de las variables. | 5 % | 0,50 % |
| **Total** | **8 criterios de evaluación** | **100 %** | **10,00 %** |

---

## Rúbrica de evaluación (UD2 · Rust Edition 2024, Ownership y servidor HTTP base en `netflix-rust`)

!!! info "Escala de consecución"
    Rúbrica alineada con los contenidos de [UD2](../../temario/ud02/index.md), los ejercicios prácticos del [Boletín UD2](../../ejercicios/ud02.md) y el servidor HTTP base sobre `std::net::TcpListener` en **`netflix-rust`**. En UD2–UD3 se permite el uso puntual de `.clone()` para afianzar el modelo mental de *Ownership* y *Borrowing*.

<div class="rubric-wrap" markdown>

| Criterio (Peso) | Nivel 1 · No iniciado / Insuficiente (0–2) | Nivel 2 · En desarrollo / Básico (3–4) | Nivel 3 · Adecuado / Suficiente (5–6) | Nivel 4 · Avanzado / Notable (7–8) | Nivel 5 · Excelente / Sobresaliente (9–10) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CE2a** *(5 %)*<br>Generación de páginas desde código servidor | No comprende cómo el servidor `TcpListener` en Rust transforma una petición HTTP en una respuesta HTML enviada al cliente. | Reconoce el proceso de forma vaga, pero confunde el código Rust compilado en el servidor con el documento HTML que recibe el navegador. | Explica y demuestra cómo un servidor HTTP base con `std::net::TcpListener` lee la petición, genera HTML dinámico y devuelve únicamente marcas al cliente. | Contrasta el modelo clásico de código embebido en marcas con el enfoque compilado de Rust (funciones de renderizado y sustitución de marcadores en plantillas parciales), evitando duplicar cabeceras y pies. | Diseña una composición modular y limpia de respuestas HTML (`render_pagina` + cabeceras `Content-Type` y `Content-Length`), garantizando separación clara entre cálculo en servidor y marcado HTML5 semántico. |
| **CE2b** *(5 %)*<br>Tecnologías asociadas | No identifica las tecnologías implicadas en el desarrollo web con Rust en entorno servidor. | Reconoce Rust y HTML, pero desconoce el papel de TCP/HTTP, Cargo, `rustfmt`, Clippy o la codificación UTF-8. | Identifica correctamente las tecnologías asociadas al entorno **Rust 1.100.1 (Edition 2024)** (`std::net::TcpListener`, HTTP/1.1, Cargo, HTML5, CSS y UTF-8) y su función en `netflix-rust`. | Relaciona con precisión cómo interactúan el binario compilado, el protocolo HTTP/1.1 (`parse_request`, `HttpResponse`), el navegador y las variables de entorno en el flujo de `netflix-rust`. | Justifica la elección y configuración de cada tecnología de soporte (perfiles de Cargo, registros con `RUST_LOG`, cabeceras HTTP correctas y separación desarrollo vs. producción) con rigor profesional. |
| **CE2c** *(10 %)*<br>Integración de código y marcado HTML | Genera salidas HTML mal formadas, sin cabecera `<!doctype html>`, o incapaces de interpretarse correctamente en el navegador. | Mezcla concatenaciones desordenadas de cadenas y etiquetas HTML rotas al incrustar datos dinámicos desde Rust. | Integra correctamente valores dinámicos en el documento HTML5 utilizando `format!` y marcadores de sustitución limpios, comprendiendo por qué Rust compilado no usa etiquetas ejecutables en tiempo de petición como un lenguaje interpretado. | Organiza la generación en funciones de vista cohesivas (`render_pagina`) y plantillas/fragmentos HTML reutilizables, manteniendo el marcado legible y saneando cualquier salida dinámica. | Logra una integración impecable entre lógica Rust y HTML5 semántico: cero interpolaciones inseguras, marcado válido, uso adecuado de *raw string literals* (`r#"..."#`) y estilo uniforme verificado con `cargo fmt`. |
| **CE2d** *(30 %)*<br>Sintaxis de Rust Edition 2024 | El código no compila por errores sintácticos constantes (llaves, `;`, retornos implícitos, tipos o macros) sin saber interpretar al compilador. | Consigue compilar programas triviales tras varios intentos, pero comete errores frecuentes con `let`/`mut`, expresiones, `Option`/`Result` o `match`. | Escribe código **Rust 2024** sintácticamente válido con **`let` / `let mut`**, **`Option`**, **`Result`**, **`match`** exhaustivo y expresiones que compilan limpiamente con Cargo. | Aplica con soltura los fundamentos de **Ownership y Borrowing** (movimiento de propiedad, préstamos `&T`/`&mut T`, uso consciente y acotado de `.clone()`), *pattern matching* y propagación con `?`. | Produce código Rust 2024 idiomático, legible y libre de advertencias de `rustc` y `cargo clippy`, eligiendo la construcción sintáctica más expresiva y comprendiendo por qué el compilador rechaza programas inseguros. |
| **CE2e** *(20 %)*<br>Sentencias simples y verificación de efectos | No escribe sentencias funcionales o no comprueba el resultado HTTP/HTML generado por `netflix-rust`. | Ejecuta salidas básicas en consola o texto plano, pero no verifica el código de estado, cabeceras ni el documento HTML final. | Escribe sentencias de asignación, expresión y respuesta HTTP en `std::net::TcpListener`, comprobando en el navegador o `curl` que la salida coincide con lo pedido. | Verifica sistemáticamente el HTML fuente, las cabeceras (`Content-Length`, `Connection`, `Content-Type`) y depura valores intermedios con `dbg!()` y trazas controladas por `RUST_LOG`. | Contrasta cada sentencia frente a casos límite (peticiones vacías, caracteres especiales/UTF-8, rutas desconocidas `404`), garantizando marcado HTML5 válido y respuestas HTTP conformes al estándar. |
| **CE2f** *(5 %)*<br>Directivas de configuración y perfiles | Desconoce cómo modificar el comportamiento predeterminado del compilador o de la ejecución (`Cargo.toml`, `.env`, atributos). | Copia directivas o atributos (`#[allow(...)]`) sin entender su efecto ni por qué deben justificarse. | Utiliza correctamente directivas y perfiles clave: **`edition = "2024"`** y perfiles en **`Cargo.toml`**, variables en **`.env`** / **`RUST_LOG`**, y atributos puntuales como **`#[allow(...)]`** o `#[derive(...)]`. | Configura de forma consciente `[profile.dev]` (depuración rápida) y `[profile.release]` (optimización), `RUST_LOG` para el nivel de trazas y justifica cada `#[allow(...)]` sin silenciar advertencias reales. | Aprovecha los perfiles de Cargo, atributos de compilación (`#[warn(...)]` / `#[deny(...)]`) y variables de entorno de forma coherente en todo el proyecto, asegurando compilaciones reproducibles y comportamiento determinista. |
| **CE2g** *(20 %)*<br>Tipos de datos, Ownership y operadores | Confunde tipos básicos (`i32`, `u32`, `f64`, `bool`, `String`, `&str`), omite conversiones explícitas o mezcla asignación con comparación. | Maneja variables simples, pero falla al operar con tipos numéricos distintos, referencias `&`, `Option`/`Result` o métodos de `String` y `&str`. | Utiliza correctamente tipos escalares, compuestos (tuplas/arrays), **`Option<T>`**, **`Result<T, E>`**, constantes (`const`), operadores aritméticos, lógicos, de comparación y *casting* explícito (`as` / `From`). | Aplica con seguridad **Ownership y Borrowing** al pasar valores a funciones (moviendo o prestando con `&T`/`&mut T`, recurriendo a `.clone()` solo cuando resulta claro en UD2–UD3) y opera con `match` y operadores sin coerciones implícitas. | Domina el sistema de tipos estricto de Rust 2024 (`i64`, `u16`, `usize`, `String`/`&str`, `Option`/`Result`, tuplas, `const`, precedencia exacta y conversiones seguras sin pérdida de datos) en la lógica de `netflix-rust`. |
| **CE2h** *(5 %)*<br>Ámbitos y visibilidad de variables | No comprende la vida ni el alcance de las variables en bloques `{ ... }`, funciones o ramas, generando errores constantes de ámbito y *borrow*. | Usa parámetros y retornos de forma desordenada, confunde *shadowing* con mutabilidad (`let` vs `let mut`) o recurre a estado global innecesario. | Diferencia correctamente el **ámbito de bloque** (`{ ... }`), las variables locales, el ***shadowing*** (`let x = ...`), los parámetros por valor o préstamo y los módulos básicos. | Mantiene ámbitos acotados que liberan recursos y préstamos a tiempo (`drop` automático), evita variables globales mutables y comparte configuración explícitamente entre funciones del servidor HTTP. | Diseña funciones y bloques con ámbitos mínimos, explícitos y predecibles, aprovechando el alcance léxico y el sistema de *lifetimes*/propiedad de Rust para prevenir efectos secundarios ocultos. |

</div>

---

[:lucide-arrow-left: Volver a resultados de aprendizaje](index.md) · [Guía didáctica](../index.md#resultados-de-aprendizaje)
