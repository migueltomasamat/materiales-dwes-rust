---
hide:
  - navigation
---

# RA3. Escribe bloques de sentencias embebidos en lenguajes de marcas, seleccionando y utilizando las estructuras de programación.

| Propiedad | Valor |
| :--- | :--- |
| **Código** | `RA3` |
| **Peso en el módulo** | **20 %** |
| **Unidad didáctica asociada** | [UD3. Colecciones, iteradores, formularios y `serde`](../../temario/ud03/index.md) |
| **Boletín de prácticas** | [Boletín UD3](../../ejercicios/ud03.md) |
| **Número de criterios** | 7 |

## Criterios de evaluación

| Código | Criterio de evaluación | Peso en el RA | Peso global en el módulo |
| :---: | :--- | :---: | :---: |
| **CE3a** | Se han utilizado mecanismos de decisión en la creación de bloques de sentencias. | 5 % | 1,00 % |
| **CE3b** | Se han utilizado bucles y se ha verificado su funcionamiento. | 15 % | 3,00 % |
| **CE3c** | Se han utilizado matrices (arrays) para almacenar y recuperar conjuntos de datos. | 20 % | 4,00 % |
| **CE3d** | Se han creado y utilizado funciones. | 20 % | 4,00 % |
| **CE3e** | Se han utilizado formularios web para interactuar con el usuario del navegador web. | 15 % | 3,00 % |
| **CE3f** | Se han empleado métodos para recuperar la información introducida en el formulario. | 20 % | 4,00 % |
| **CE3g** | Se han añadido comentarios al código. | 5 % | 1,00 % |
| **Total** | **7 criterios de evaluación** | **100 %** | **20,00 %** |

---

## Rúbrica de evaluación (UD3 · Colecciones, iteradores, formularios, `serde` y saneamiento en `netflix-rust`)

!!! info "Escala de consecución"
    Rúbrica alineada con los contenidos de [UD3](../../temario/ud03/index.md), los ejercicios prácticos del [Boletín UD3](../../ejercicios/ud03.md) y la gestión del catálogo de películas/series, búsqueda por filtros, serialización JSON y formularios seguros en **`netflix-rust`** (con prohibición expresa de `.unwrap()` en rutas HTTP).

<div class="rubric-wrap" markdown>

| Criterio (Peso) | Nivel 1 · No iniciado / Insuficiente (0–2) | Nivel 2 · En desarrollo / Básico (3–4) | Nivel 3 · Adecuado / Suficiente (5–6) | Nivel 4 · Avanzado / Notable (7–8) | Nivel 5 · Excelente / Sobresaliente (9–10) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CE3a** *(5 %)*<br>Mecanismos de decisión | No plantea correctamente condiciones lógicas o produce ramas inalcanzables, errores de tipos en `if` o `match` no exhaustivos. | Utiliza `if/else` básicos, pero se bloquea con condiciones compuestas, `Option`/`Result` o rutas HTTP con varias ramas. | Implementa decisiones correctas usando **`if` / `else if` / `else`**, **`match`** exhaustivo, `if let` y `let ... else` adaptados a la lógica del catálogo y del enrutado. | Elige la estructura de decisión más expresiva (`match` sobre tuplas `(method, path)`, guardas de patrón y retornos tempranos para reducir anidamiento), evitando **`.unwrap()`** en rutas HTTP. | Diseña flujos condicionales limpios, exhaustivos y sin *panics* en tiempo de ejecución, validando precondiciones explícitamente y garantizando que el compilador verifique todos los casos posibles. |
| **CE3b** *(15 %)*<br>Bucles, iteradores y verificación | No logra construir bucles funcionales o provoca bucles infinitos e índices fuera de rango (`panic!`). | Emplea `for` o `while` de forma rígida sobre índices numéricos, con errores en la condición de parada o mutaciones innecesarias. | Utiliza correctamente **`loop`**, **`while`** y **`for`** sobre colecciones y rangos, además de cadenas básicas de **iteradores** (`.iter()`, `.map()`, `.filter()`, `.collect()`) para recorrer y filtrar el catálogo. | Combina adaptadores de iteradores (`.filter()`, `.map()`, `.find()`, `.any()`, `.filter_map()`) y bucles anidados controlando `break`/`continue`, verificando siempre el comportamiento con colecciones vacías. | Optimiza recorridos con *zero-cost abstractions* (iteradores perezosos, préstamos sin copias innecesarias y `.with_capacity()` cuando procede), contrastando claridad frente a rendimiento en casos límite. |
| **CE3c** *(20 %)*<br>Colecciones (`Vec`, `HashMap`, slices) y `serde` | No sabe declarar, indexar ni recorrer `Vec<T>`, `HashMap<K, V>` ni slices `&[T]`, o provoca *panics* al acceder con `[i]`. | Maneja vectores simples, pero falla con `HashMap`, acceso seguro (`.get()`), `String` vs `&str`, fechas o serialización JSON. | Crea, consulta y modifica **`Vec<T>`**, **`HashMap<K, V>`** y **slices `&[T]`** en `netflix-rust`, maneja texto con **`String`/`&str`** y fechas con **`chrono`**, y serializa datos con **`serde` / `serde_json`**. | Domina operaciones combinadas sobre colecciones (`entry()`, ordenación con `.sort_by()`, filtrado con iteradores), `chrono::DateTime<Utc>` y persistencia JSON legible (`serde_json::to_string_pretty`). | Modela estructuras de datos limpias, coherentes y tipadas (derivando `Serialize`/`Deserialize` sin pérdida de invariantes), con acceso siempre seguro (`.get()`), manejo de UTF-8 y serialización robusta en `netflix-rust`. |
| **CE3d** *(20 %)*<br>Creación y uso de funciones y *closures* | Escribe todo el servidor en una única función monolítica sin modularizar responsabilidades. | Define funciones básicas, pero con firmas rígidas, responsabilidades mezcladas (HTML + lógica) o abuso de copias innecesarias. | Crea funciones bien tipadas con parámetros por valor o préstamo (`&T`, `&mut T`, `&str`, `&[T]`), retorno explícito de `Option`/`Result` y ***closures*** sencillos (<code>&#124;x&#124; ...</code>) en iteradores. | Modulariza la lógica en funciones cohesivas y puras, aprovechando *closures* con captura de entorno, firmas idiomáticas (`&str` frente a `String`, `impl Into<String>`) y reutilización entre rutas HTTP. | Diseña APIs funcionales limpias, comprobables y sin efectos secundarios ocultos, separando cálculo de renderizado HTML y facilitando las pruebas unitarias de cada función en `netflix-rust`. |
| **CE3e** *(15 %)*<br>Formularios web interactivos | No construye formularios HTML válidos o configura erróneamente `action`, `method` o los atributos `name`. | Crea formularios sencillos, pero omite etiquetas `<label>`, tipos de entrada HTML5 o confunde cuándo usar `GET` frente a `POST`. | Diseña formularios HTML5 accesibles (**`GET`** para filtros y búsqueda; **`POST`** para altas y login) con controles variados (`text`, `number`, `select`, `email`, `password`) conectados a las rutas de `netflix-rust`. | Implementa formularios interactivos completos que conservan valores tras errores de validación (*sticky forms*), muestran mensajes claros por campo y aplican el patrón **PRG** (`303 See Other`). | Construye flujos completos de interacción (alta/filtrado de películas, feedback claro y accesible, límite de tamaño de cuerpo HTTP) con respuestas HTTP semánticas (`200`, `303`, `422`) y cero reenvíos duplicados. |
| **CE3f** *(20 %)*<br>Recuperación, validación y saneamiento | Lee query/cuerpo asumiendo claves presentes con **`.unwrap()`** (riesgo de *panic* DoS) o inserta entrada de usuario en HTML sin escapar (XSS). | Decodifica parcialmente los parámetros `GET`/`POST`, pero falla con `application/x-www-form-urlencoded`, caracteres percent-encoded o validaciones de rango. | Recupera de forma segura datos `GET` y `POST` (`parse_urlencoded` + decodificación UTF-8 con `HashMap::get`), valida campos obligatorios/numéricos sin **`.unwrap()`**, y escapa toda salida HTML con **`escapar_html`**. | Implementa validación completa en servidor (rangos de año y duración, listas blancas de género, límite de `Content-Length`, cero `.unwrap()` en rutas HTTP) devolviendo `422 Unprocessable Entity` con mensajes claros. | Construye una capa de entrada y salida blindada: parsing resiliente ante cuerpos malformados o inválidos UTF-8, validación estricta en servidor, escape sistemático anti-XSS (`&`, `<`, `>`, `"`, `'`) y pruebas automáticas de seguridad. |
| **CE3g** *(5 %)*<br>Comentarios y documentación (`cargo doc`) | No añade comentarios o deja código muerto comentado que dificulta la lectura. | Añade comentarios triviales que repiten literalmente una línea obvia sin aportar contexto ni propósito. | Incluye comentarios claros en bloques no triviales y **comentarios de documentación `///`** sobre las funciones, tipos y módulos principales de `netflix-rust`. | Genera y revisa la documentación HTML con **`cargo doc`**, documentando contratos, errores devueltos (`Result`), argumentos clave y ejemplos breves sin ruido innecesario. | Mantiene documentación técnica precisa y actualizada (`//!` de módulo + `///` en ítems públicos sin avisos de `cargo doc`), explicando únicamente el «por qué» de reglas de negocio y decisiones de validación. |

</div>

---

[:lucide-arrow-left: Volver a resultados de aprendizaje](index.md) · [Guía didáctica](../index.md#resultados-de-aprendizaje)
