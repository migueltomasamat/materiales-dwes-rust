---
hide:
  - navigation
---

# UD2. Fundamentos de Rust y servidor HTTP

- **Resultado de aprendizaje asociado:** [RA2. Escribe sentencias ejecutables por un servidor web reconociendo y aplicando procedimientos de integración del código en lenguajes de marcas](../../guia/resultados-aprendizaje/ra2.md) *(10 % del módulo)*
- **Temas clave:** `edition-2024` · `let-mut` · `tipos` · `option-result` · `match` · `ownership` · `borrowing` · `tcp-listener` · `http`
- **Proyecto base:** `proyectos-rust/netflix-rust/` (Rust `1.100.1`, Edition `2024`, sin framework web)
- **Práctica relacionada:** [Boletín de ejercicios UD2](../../ejercicios/ud02.md)

!!! warning "Regla pedagógica explícita para UD2 y UD3"
    Tal como se detalla en [Dudas de implementación en Rust](../../dudas-rust.md#2-curva-de-ownership-borrowing-y-lifetimes-ud2ud4), en **UD2 y UD3**:

    - **`.clone()` está permitido sin penalización** cuando necesites duplicar un `String` o un `Vec` para resolver un error del *borrow checker* y seguir avanzando con la lógica web.
    - **No escribimos *lifetimes* explícitos (`'a`)**: aprovechamos la elisión automática del compilador y tipos propietarios (`String`) en las estructuras.
    - El objetivo prioritario es **entender el modelo mental** (*stack* vs. *heap*, *move*, `&T`, `&mut T`, `Option`/`Result`) y levantar respuestas HTTP reales desde Rust.

---

## 1. De «código embebido» a servidor compilado en Rust

En lenguajes interpretados como PHP, el código se mezcla en archivos `.php` con etiquetas `<?php ... ?>` que el servidor evalúa en cada visita. En **Rust**, no incrustamos bloques ejecutables dentro de un fichero HTML estático servido por Apache: el **programa compilado recibe la petición HTTP, ejecuta la lógica tipada y construye el documento HTML UTF-8** que viaja al navegador.

| Concepto RA2 | PHP clásico | **Rust en `netflix-rust`** |
| :--- | :--- | :--- |
| **Generación de marcas (`CE2a`/`CE2c`)** | `<?php echo $titulo; ?>` dentro de `.php`. | `format!("<h1>{}</h1>", escapar_html(titulo))` en `src/http/mod.rs`. |
| **Directiva estricta (`CE2f`)** | `declare(strict_types=1);` por fichero. | Tipado estático obligatorio + `edition = "2024"` y `rust-version = "1.99"` en `Cargo.toml`. |
| **Punto de entrada (`CE2b`)** | `index.php` en el *DocumentRoot*. | `fn main() -> std::io::Result<()>` en `src/main.rs` escuchando con `TcpListener`. |
| **Bloques y ámbitos (`CE2h`)** | Ámbito de función, `global`, superglobales `$_GET`. | Ámbito léxico estricto (`{ ... }`), cero variables globales implícitas, datos pasados por parámetro. |

---

## 2. Anatomía del `Cargo.toml` de `netflix-rust` (Edition 2024)

Todo el proyecto de UD2–UD5 se apoya en un único manifiesto `Cargo.toml`:

```toml
[package]
name = "netflix-rust"
version = "0.1.0"
edition = "2024"
rust-version = "1.99"
description = "Proyecto de clase DWES (UD2-UD5) en Rust sin framework web: catálogo audiovisual, POO idiomática con traits/enums, formularios, sesiones y autenticación Argon2id"
```

Aspectos relevantes de **Edition 2024** que conviene conocer desde el primer día:

- **`let` / `let-else` y `is_none_or`:** usamos patrones concisos como `let Ok(mut stream) = stream else { continue };` (`src/main.rs`) y `filtro_genero.is_none_or(|g| c.genero() == g)` (`src/storage/mod.rs`).
- **Seguridad reforzada en `std::env`:** funciones como `std::env::set_var` pasan a ser `unsafe` en Edition 2024 porque modificar el entorno global en un proceso multihilo puede causar condiciones de carrera; leer variables con `std::env::var("BIND_ADDR")` sigue siendo seguro.
- **Palabra reservada `gen`:** queda reservada para futuros generadores; evita nombrar variables `gen` (en `netflix-rust` usamos `genero` o `g`).
- **Despliegue de `lib.rs` + `main.rs`:** `src/lib.rs` expone los módulos (`auth`, `domain`, `http`, `storage`) para poder importarlos tanto desde `src/main.rs` como desde los tests de integración en `tests/catalogo_tests.rs`.

---

## 3. Variables, inmutabilidad por defecto, constantes y *shadowing*

En Rust **toda variable es inmutable por defecto**. Si necesitas modificar su valor, debes declararlo explícitamente con `mut`:

```rust
let titulo = "Interstellar";          // inmutable (&str)
let mut visitas: u32 = 0;             // mutable
visitas += 1;

const COOKIE_SESION: &str = "DWES_SID"; // constante conocida en compilación (src/http/mod.rs)

// Shadowing: redeclarar el mismo nombre transformando incluso su tipo
let anio_texto = "2014";
let anio: u16 = anio_texto.parse().unwrap_or(0);
```

| Declaración | ¿Reasignable? | ¿Puede cambiar de tipo? | Tipo obligatorio | Uso habitual en `netflix-rust` |
| :--- | :---: | :---: | :---: | :--- |
| `let x = ...;` | No | Solo con nuevo `let` (*shadowing*) | Inferido o explícito | Valores de petición, resultados de búsqueda. |
| `let mut x = ...;` | Sí | No | Inferido o explícito | Buffers (`String`, `Vec`), contadores, `i` en `decode_pct`. |
| `const X: T = ...;` | Nunca | No | **Sí** | `COOKIE_SESION` (`src/http/mod.rs`), `Genero::TODOS`. |

---

## 4. Tipos escalares, compuestos y operadores

Rust distingue el tamaño y el signo de cada número para evitar desbordamientos silenciosos y conversiones implícitas:

| Categoría | Tipos principales | Ejemplo en `netflix-rust` |
| :--- | :--- | :--- |
| **Enteros sin signo** | `u8`, `u16`, `u32`, `u64`, `usize` | `id: u64`, `anio: u16`, `duracion_min: u32`, `status: u16`, `content_len: usize`. |
| **Enteros con signo** | `i8`, `i16`, `i32`, `i64`, `isize` | `max_age: i64` en `HttpResponse::con_cookie`. |
| **Coma flotante** | `f32`, `f64` | Promedios o valoraciones numéricas. |
| **Booleano y carácter** | `bool`, `char` (escalar Unicode de 4 bytes) | `ch` en `for ch in texto.chars()` (`escapar_html`). |
| **Cadenas** | `&str` (vista prestada UTF-8) y `String` (propia en *heap*) | `titulo: String` en `Pelicula`, `titulo(&self) -> &str` en `ContenidoAudiovisual`. |
| **Tuplas y arrays fijos** | `(T1, T2)`, `[T; N]` | `(req.method.as_str(), req.path.as_str())`, `let mut bytes = [0u8; 32];`. |

!!! note "Conversiones explícitas (sin coerción silenciosa)"
    Rust **no suma** un `u16` y un `u32` automáticamente. Observa cómo `src/domain/mod.rs` calcula la duración total de una serie con `From`:
    ```rust
    u32::from(self.episodios_totales) * self.duracion_media_ep
    ```
    Al usar `u32::from(...)`, el compilador garantiza que la conversión no pierde bits ni provoca truncados inesperados.

### Operadores clave y expresiones

En Rust casi todo es una **expresión** que devuelve un valor (la última línea sin `;` es el valor retornado):

```rust
let clasificacion_texto = if anio >= 2020 { "Estreno reciente" } else { "Catálogo clásico" };
let rango_valido = (1895..=2100).contains(&anio); // rango inclusivo (usado en Pelicula::nueva)
```

---

## 5. Estructuras de control, `Option`, `Result` y `match` exhaustivo

Rust **elimina el valor `null`**. En su lugar, el compilador obliga a modelar la ausencia y el fallo con dos `enum` de la biblioteca estándar:

- **`Option<T>`:** puede ser `Some(valor)` o `None`.
- **`Result<T, E>`:** puede ser `Ok(valor)` o `Err(error)`.

### Coincidencia de patrones (`match`)

`match` es **exhaustivo**: si olvidas una variante o un caso, el código **no compila**. Así lo usa `src/domain/mod.rs` para formatear `Genero` y `src/http/mod.rs` para enrutar peticiones:

```rust
match self {
    Genero::Accion => "Acción",
    Genero::SciFi => "Ciencia Ficción",
    Genero::Drama => "Drama",
    Genero::Comedia => "Comedia",
    Genero::Thriller => "Thriller",
    Genero::Documental => "Documental",
}
```

### `if let` y `let ... else`

Cuando solo te interesa un caso (y en el resto quieres salir pronto con `return` o `continue`), `let ... else` evita anidar bloques:

```rust
// src/main.rs
for stream in listener.incoming() {
    let Ok(mut stream) = stream else { continue };
    // Aquí `stream` ya está desempaquetado y listo para usar
}

// src/http/mod.rs (ruta POST /peliculas)
let Some(u) = usuario else {
    return HttpResponse::redirect("/login");
};
```

### Bucles en Rust

- **`for x in coleccion`:** el más habitual y seguro (sin riesgo de índice fuera de rango), usado en `for item in items` o `for ch in texto.chars()`.
- **`while condicion`:** usado en `decode_pct` (`while i < bytes.len()`) cuando el índice avanza de forma variable (`+1` o `+3`).
- **`loop`:** bucle infinito explícito con salida controlada mediante `break`, usado en `parse_request` al leer cabeceras HTTP línea a línea hasta la línea vacía `\r\n`.

---

## 6. Ownership y Borrowing (propiedad y préstamos)

Rust garantiza seguridad de memoria **en tiempo de compilación, sin recolector de basura (GC)**, gracias a tres reglas sencillas:

1. Cada valor tiene un **único propietario** (*owner*).
2. Cuando el propietario sale de su ámbito (`}`), Rust libera la memoria automáticamente (`drop`).
3. Puedes **prestar** un valor mediante referencias cumpliendo la regla de *aliasing*: **o varias referencias inmutables (`&T`) a la vez, o una única referencia mutable (`&mut T`)**.

<iframe class="anatomy-embed" src="../../assets/ud02/ownership-borrowing.html" title="Ownership y Borrowing en Rust" loading="lazy"></iframe>

### *Copy* (*stack*) frente a *Move* (*heap*)

```rust
// Tipos pequeños en el stack implementan Copy: se copian gratis
let anio: u16 = 2014;
let anio_copia = anio;
println!("{anio} y {anio_copia}"); // OK: ambos siguen válidos

// Tipos con memoria en el heap (String, Vec) se MUEVEN al asignar
let titulo = String::from("Interstellar");
let otro = titulo;
// println!("{titulo}"); // Error E0382: value borrowed here after move

// Solución 1 (preferida cuando solo lees): préstamo inmutable (&String / &str)
let titulo2 = String::from("Parásitos");
let prestado: &str = &titulo2;
println!("{titulo2} ({prestado})"); // OK: `titulo2` sigue siendo dueño

// Solución 2 (permitida en UD2–UD3 sin penalización): clonar explícitamente
let copia = titulo2.clone();
println!("{titulo2} / {copia}"); // OK: dos String independientes
```

### Ejemplo real en `netflix-rust`

Observa la diferencia entre pasar por valor y por préstamo en `src/http/mod.rs`:

- `pub fn parse_request(stream: &mut TcpStream) -> Option<HttpRequest>`: toma un **préstamo mutable** del socket para leer la petición sin destruir el socket (después `res.escribir(&mut stream)` volverá a usarlo para escribir la respuesta).
- `pub fn manejar_peticion(req: &HttpRequest, almacen: &Arc<AlmacenMemoria>) -> HttpResponse`: toma **préstamos inmutables**, de modo que nunca destruye ni duplica la petición completa.
- `let nav = match usuario { Some(u) => ..., None => ... };`: en `render_pagina(..., usuario: Option<&Usuario>)` se presta el usuario solo para generar el HTML de la barra superior.

---

## 7. El servidor HTTP base en `netflix-rust`

En `src/main.rs` y `src/http/mod.rs`, `netflix-rust` construye un servidor HTTP/1.1 real sin ningún framework web:

```rust
// src/main.rs
use netflix_rust::http::{manejar_peticion, parse_request};
use netflix_rust::storage::AlmacenMemoria;
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;
use tracing::info;

fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = TcpListener::bind(&addr)?;
    let almacen = Arc::new(AlmacenMemoria::con_datos_demo());

    info!("Netflix Rust (sin framework) escuchando en http://{addr}");

    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let almacen = Arc::clone(&almacen);
        thread::spawn(move || {
            if let Some(req) = parse_request(&mut stream) {
                let res = manejar_peticion(&req, &almacen);
                let _ = res.escribir(&mut stream);
            }
        });
    }

    Ok(())
}
```

### Ciclo completo de una petición HTTP/1.1 en `src/http/mod.rs`

1. **Lectura de la línea de petición:** `BufReader::new(stream).read_line(&mut request_line)` extrae el método (`GET`, `POST`) y el objetivo (`/`, `/login`, `/?genero=scifi&q=dark`).
2. **Separación de ruta y *query string*:** `raw_target.split_once('?')` divide `/?genero=scifi&q=dark` en `path` y `query_str`.
3. **Lectura de cabeceras y límite de seguridad:** se guardan en minúsculas en un `HashMap<String, String>` y se acota `content-length` a `64 * 1024` bytes (`64 KiB`) con `.min(64 * 1024)` para evitar lecturas descontroladas.
4. **Enrutado con `match` sobre tupla:**
   ```rust
   match (req.method.as_str(), req.path.as_str()) {
       ("GET", "/") => { /* catálogo */ }
       ("GET", "/login") => { /* formulario */ }
       ("POST", "/login") => { /* autenticación */ }
       ("POST", "/logout") => { /* cierre de sesión */ }
       ("POST", "/peliculas") => { /* alta protegida para Admin */ }
       _ => HttpResponse::html(404, "Not Found", ...),
   }
   ```
5. **Escritura de la respuesta:** `HttpResponse::escribir` emite la línea de estado `HTTP/1.1 {status} {reason}\r\n`, `Content-Length`, `Connection: close`, cada cabecera (incluidas `Content-Type` o `Set-Cookie`), una línea en blanco `\r\n` y los bytes del cuerpo HTML UTF-8.

!!! tip "Comprobación manual con `curl`"
    Arranca el proyecto con `cargo run` y prueba:
    ```bash
    curl -i http://127.0.0.1:8080/
    curl -i http://127.0.0.1:8080/ruta-inexistente   # devuelve 404 Not Found
    ```

---

## 8. Diagnóstico rápido de errores del compilador

El compilador `rustc` es tu mejor aliado en UD2. Aprende a leer sus tres mensajes más frecuentes:

| Código | Qué significa | Solución rápida en UD2–UD3 |
| :--- | :--- | :--- |
| **`E0308`** | *Mismatched types* (`String` vs `&str`, `u16` vs `u32`). | Revisa si falta `.to_string()`, `&` o `u32::from(...)`. |
| **`E0382`** | *Borrow of moved value* (usaste una variable ya movida). | Pásala prestada (`&x`) o usa `.clone()`. |
| **`E0384`** | *Cannot assign twice to immutable variable*. | Añade `mut` (`let mut x = ...`) si realmente debe cambiar. |
| **`E0502`** | Coexistencia de préstamo inmutable y mutable a la vez. | Termina de usar la referencia inmutable (o clona el dato) antes de mutar. |

---

[:lucide-arrow-left: Anterior: UD1 · Arquitecturas web y Rust](../ud01/index.md) · [Ir al Boletín UD2](../../ejercicios/ud02.md) · [Siguiente: UD3 · Colecciones y formularios](../ud03/index.md)
