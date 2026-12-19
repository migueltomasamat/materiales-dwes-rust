---
hide:
  - navigation
---

# UD3. Colecciones, iteradores, formularios y `serde`

- **Resultado de aprendizaje asociado:** [RA3. Escribe bloques de sentencias embebidos en lenguajes de marcas, seleccionando y utilizando las estructuras de programación](../../guia/resultados-aprendizaje/ra3.md) *(20 % del módulo — mayor peso del bloque sin framework)*
- **Temas clave:** `vec` · `hashmap` · `slices` · `iteradores` · `closures` · `string-vs-str` · `chrono` · `formularios-get-post` · `minijinja` · `serde` · `xss` · `no-unwrap` · `cargo-doc`
- **Proyecto base:** `proyectos-rust/netflix-rust/`
- **Práctica relacionada:** [Boletín de ejercicios UD3](../../ejercicios/ud03.md)

!!! info "Continuidad de la regla pedagógica"
    En UD3 seguimos sin escribir *lifetimes* explícitos (`'a`) y **`.clone()` sigue permitido**. Sin embargo, a partir de esta unidad entra en vigor una regla profesional obligatoria en aplicaciones servidor: **queda prohibido usar `.unwrap()` o `.expect()` en el manejo de rutas HTTP y datos de formularios**.

---

## 1. Colecciones en memoria: `Vec<T>`, `HashMap<K, V>` y *slices* `&[T]`

A diferencia del `array` universal de PHP (que mezcla lista indexada y mapa asociativo), Rust separa las colecciones según su propósito y coste en memoria:

| Tipo | Equivalente mental | Dónde vive | Uso real en `netflix-rust` |
| :--- | :--- | :--- | :--- |
| **`[T; N]`** | Array fijo conocido en compilación | *Stack* | `Genero::TODOS: [Genero; 6]`, `let mut bytes = [0u8; 32];`. |
| **`Vec<T>`** | Lista dinámica redimensionable (`ArrayList`) | *Heap* | `items: RwLock<Vec<ItemCatalogo>>`, `favoritos: Vec<u64>`. |
| **`&[T]`** | *Slice*: vista prestada de parte o todo un `Vec`/array | Referencia (puntero + longitud) | `fn render_catalogo(items: &[ItemCatalogo], ...)`. |
| **`HashMap<K, V>`** | Mapa clave → valor en tiempo medio *O(1)* | *Heap* | `query`, `headers`, `cookies` en `HttpRequest`; `sesiones` en `AlmacenMemoria`. |

!!! tip "Acepta `&[T]` en lugar de `&Vec<T>`"
    En `src/http/mod.rs`, `render_catalogo` recibe `items: &[ItemCatalogo]` en lugar de `&Vec<ItemCatalogo>`. Gracias a la coerción *deref* de Rust, puedes llamarla pasando `&vec` **y también** pasando un fragmento `&vec[..2]` o un array `&[item]`, sin copiar nada.

### Operaciones habituales sobre `Vec` y `HashMap`

```rust
use std::collections::HashMap;

let mut favoritos: Vec<u64> = vec![1, 3];
favoritos.push(4);
assert!(favoritos.contains(&3));

let mut query: HashMap<String, String> = HashMap::new();
query.insert("genero".into(), "scifi".into());
let termino = query.get("q").map(String::as_str).unwrap_or("");
```

---

## 2. `String` frente a `&str`

Es la distinción más frecuente al escribir código web en Rust:

- **`String`:** cadena **propietaria, mutable y en el *heap***. Úsala en campos de `struct` (`Pelicula.titulo`), respuestas generadas (`render_catalogo`) o cuando construyes texto dinámicamente (`escapar_html`).
- **`&str`:** *slice* de texto UTF-8 **inmutable y prestado** (incluye literales como `"Drama"` con duración `'static`). Úsala en **parámetros de funciones** que solo leen texto (`busqueda: Option<&str>`, `escapar_html(texto: &str)`).

| Situación | Tipo recomendado | Ejemplo en `netflix-rust` |
| :--- | :--- | :--- |
| Campo guardado dentro de una entidad | `String` | `pub titulo: String` en `Pelicula` y `Serie`. |
| Parámetro de solo lectura | `&str` | `pub fn escapar_html(texto: &str) -> String`. |
| Parámetro flexible que acepta ambos | `impl Into<String>` | `titulo: impl Into<String>` en `Pelicula::nueva`. |
| Valor devuelto sin asignar memoria | `&str` | `fn titulo(&self) -> &str` en `ContenidoAudiovisual`. |

!!! note "Cuidado con UTF-8 al indexar cadenas"
    En Rust no puedes escribir `texto[0]` porque un carácter como `"á"` o `"ñ"` ocupa varios bytes en UTF-8. Recorre caracteres con `.chars()` (como hace `escapar_html` en `src/auth/mod.rs`) o trabaja sobre bytes ASCII explícitos con `.as_bytes()` (como hace `decode_pct` en `src/http/mod.rs`).

---

## 3. Iteradores y *closures*

Los **iteradores** de Rust son **perezosos** (*lazy*) y de coste cero: encadenan transformaciones mediante ***closures*** (`|param| expresión`) y solo ejecutan el trabajo cuando un consumidor final (`.collect()`, `.find()`, `.count()`, `.any()`) recorre los elementos.

Observa el filtrado real del catálogo en `src/storage/mod.rs`:

```rust
fn listar(&self, filtro_genero: Option<Genero>, busqueda: Option<&str>) -> Vec<ItemCatalogo> {
    let q = busqueda
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty());

    self.items
        .read()
        .expect("lock items")
        .iter()
        .filter(|item| {
            let c = item.como_contenido();
            let ok_gen = filtro_genero.is_none_or(|g| c.genero() == g);
            let ok_q = q
                .as_deref()
                .is_none_or(|needle| c.titulo().to_lowercase().contains(needle));
            ok_gen && ok_q
        })
        .cloned()
        .collect()
}
```

### Transformadores y consumidores clave

| Método | Tipo | Para qué sirve | Ejemplo en `netflix-rust` |
| :--- | :--- | :--- | :--- |
| `.iter()` | Inicio | Recorre referencias `&T` sin mover la colección. | `usuarios.iter().find(...)`. |
| `.filter(\|x\| ...)` | Adaptador | Conserva solo los elementos que cumplen la condición. | Filtrado por género y búsqueda; `.filter(\|s\| !s.is_empty())`. |
| `.map(\|x\| ...)` | Adaptador | Transforma cada elemento en otro valor. | `bytes.iter().map(\|b\| format!("{b:02x}"))`. |
| `.filter_map(\|x\| ...)` | Adaptador | Combina `filter` + `map` descartando los `None`. | `parse_urlencoded`: ignora pares sin `'='`. |
| `.find(\|x\| ...)` | Consumidor | Devuelve `Option<&T>` con la primera coincidencia. | `buscar_por_id`. |
| `.any(\|x\| ...)` | Consumidor | Comprueba si algún elemento cumple la condición. | Evitar correo duplicado en `registrar_usuario`. |
| `.collect()` | Consumidor | Construye un `Vec`, `HashMap` o `String` según el tipo esperado. | Generar `query` y `cookies` en `src/http/mod.rs`. |

---

## 4. Funciones bien diseñadas en `netflix-rust`

Separar la lógica en funciones pequeñas y tipadas hace que cada pieza sea fácil de probar con `cargo test`:

- **Funciones puras de transformación:** `escapar_html(&str) -> String`, `parse_urlencoded(&str) -> HashMap<String, String>`.
- **Constructores con validación:** `Pelicula::nueva(...) -> Result<Self, ErrorCatalogo>`.
- **Funciones de renderizado:** `render_catalogo(items: &[ItemCatalogo], usuario: Option<&Usuario>, flash: Option<&str>) -> String`.

Observa cómo `parse_urlencoded` funciona igual para el *query string* de un `GET` (`?genero=scifi&q=dark`) y para el cuerpo `application/x-www-form-urlencoded` de un `POST`:

```rust
// src/http/mod.rs
pub fn parse_urlencoded(input: &str) -> HashMap<String, String> {
    input
        .split('&')
        .filter(|s| !s.is_empty())
        .filter_map(|par| {
            let (k, v) = par.split_once('=')?;
            Some((decode_pct(k), decode_pct(v)))
        })
        .collect()
}
```

---

## 5. Fechas y horas con `chrono`

Para fechas, marcas de alta y expiración de sesiones, `netflix-rust` incluye `chrono = { version = "0.4", features = ["serde"] }`:

```rust
use chrono::{DateTime, Duration, Utc};

// Alta de usuario (src/storage/mod.rs)
creado_en: Utc::now(),

// Caducidad de sesión: 2 horas a partir de ahora
expira_en: Utc::now() + Duration::hours(2),

// Comprobación al validar la cookie de sesión
if sesion.expira_en < Utc::now() {
    sesiones.remove(sid);
    return None;
}
```

Gracias a la *feature* `serde` de `chrono`, el campo `creado_en: DateTime<Utc>` de `Usuario` se serializa automáticamente en formato ISO 8601 / RFC 3339 (por ejemplo `"2026-12-19T16:40:00Z"`).

---

## 6. Formularios web `GET` y `POST` + patrón PRG

| Método | Dónde viajan los datos | Cuándo se usa | Ejemplo en `netflix-rust` |
| :--- | :--- | :--- | :--- |
| **`GET`** | *Query string* en la URL (`/?genero=scifi&q=dark`) | Búsquedas, filtros y enlaces compartibles (idempotente). | `req.query.get("genero")` y `req.query.get("q")` en `GET /`. |
| **`POST`** | Cuerpo HTTP (`req.body`, `application/x-www-form-urlencoded`) | Crear recursos, iniciar/cerrar sesión (cambia estado). | `POST /login`, `POST /logout`, `POST /peliculas`. |

El **patrón PRG (*Post / Redirect / Get*)** evita que recargar el navegador tras enviar un formulario `POST` vuelva a enviar la película o las credenciales:

1. El navegador envía `POST /peliculas` (o `POST /login`).
2. Si todo es válido, el servidor responde **`303 See Other`** con cabecera `Location: /` (`HttpResponse::redirect("/")`).
3. El navegador realiza automáticamente `GET /`, mostrando el catálogo actualizado.
4. Si la validación falla, el servidor responde **`422 Unprocessable Entity`** (o `401 Unauthorized` en login fallido) con el mensaje de error escapado.

### Decodificación porcentual (`decode_pct`)

En `application/x-www-form-urlencoded`, los espacios llegan como `+` y los caracteres especiales o tildes como secuencias `%XX` en hexadecimal (por ejemplo, `Ciencia+Ficci%C3%B3n`). En `src/http/mod.rs`, `decode_pct` reemplaza `+` por espacio, interpreta pares hexadecimales con `u8::from_str_radix(hex, 16)` y convierte el resultado con `String::from_utf8_lossy(&out)` para no provocar *panic* aunque lleguen bytes UTF-8 inválidos.

---

## 7. Serialización y exportación JSON con `serde` y `serde_json`

Con `serde = { version = "1", features = ["derive"] }` y `serde_json = "1"`, convertir estructuras Rust a JSON o leer JSON desde disco requiere únicamente una anotación `#[derive(Serialize, Deserialize)]`.

En `src/domain/mod.rs`, `ItemCatalogo` añade un discriminador JSON explícito:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo")]
pub enum ItemCatalogo {
    Pelicula(Pelicula),
    Serie(Serie),
}
```

Y en `src/storage/mod.rs`, `exportar_catalogo_json` persiste el catálogo formateado:

```rust
pub fn exportar_catalogo_json(&self, ruta: &Path) -> std::io::Result<()> {
    let items = self.items.read().expect("lock items");
    let json = serde_json::to_string_pretty(&*items)?;
    std::fs::write(ruta, json)
}
```

Resultado JSON generado para una película y una serie:

```json
[
  {
    "tipo": "Pelicula",
    "id": 1,
    "titulo": "Interstellar",
    "director": "Christopher Nolan",
    "genero": "SciFi",
    "clasificacion": "Mas12",
    "anio": 2014,
    "duracion_min": 169,
    "sinopsis": "Un grupo de exploradores viaja a través de un agujero de gusano..."
  },
  {
    "tipo": "Serie",
    "id": 3,
    "titulo": "Dark",
    "genero": "SciFi",
    "clasificacion": "Mas16",
    "anio": 2017,
    "temporadas": 3,
    "episodios_totales": 26,
    "duracion_media_ep": 55,
    "sinopsis": "La desaparición de dos niños en Winden..."
  }
]
```

---

## 8. Plantillas HTML con MiniJinja (`templates/*.html`) y saneamiento XSS

En **UD2** construimos respuestas HTML sencillas directamente en Rust (aprendiendo a escapar caracteres con `escapar_html`). A partir de **UD3**, para evitar mezclar HTML largo dentro de `format!(...)` y prevenir fallos **XSS** (*Cross-Site Scripting*) por despiste, **`netflix-rust`** incorpora **`minijinja = "2"`** (una única librería ligera, sin introducir ningún framework web).

### 8.1 Herencia de plantillas y auto-escape XSS automático

Los archivos HTML viven separados en `proyectos-rust/netflix-rust/templates/` (`base.html`, `catalogo.html`, `login.html`, `mensaje.html`):

```html title="templates/base.html"
<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>{{ titulo }}</title>
</head>
<body>
  <header>
    <a href="/"><strong>Netflix Rust</strong></a> ·
    {% if usuario %}
      <span>{{ usuario.nombre }} ({{ usuario.rol }})</span>
      <form style="display:inline" method="POST" action="/logout">
        <button type="submit">Salir</button>
      </form>
    {% else %}
      <a href="/login">Iniciar sesión</a>
    {% endif %}
  </header>
  <main>
    <h1>{{ titulo }}</h1>
    {% block content %}{% endblock %}
  </main>
</body>
</html>
```

```html title="templates/catalogo.html"
{% extends "base.html" %}
{% block content %}
  {% if flash %}
    <p style="color:green"><strong>{{ flash }}</strong></p>
  {% endif %}
  <ul>
    {% for resumen in resumenes %}
      <li>{{ resumen }}</li>
    {% endfor %}
  </ul>
{% endblock %}
```

En `src/http/mod.rs`, `motor_plantillas()` carga las plantillas una sola vez en `OnceLock<Environment<'static>>` mediante `include_str!` (compiladas dentro del binario) y **MiniJinja escapa automáticamente cualquier variable `{{ ... }}` en archivos `.html`**:

```rust title="src/http/mod.rs (renderizado seguro con MiniJinja)"
fn render_catalogo(items: &[ItemCatalogo], usuario: Option<&Usuario>, flash: Option<&str>) -> String {
    let resumenes: Vec<String> = items
        .iter()
        .map(|item| item.como_contenido().resumen())
        .collect();
    motor_plantillas()
        .get_template("catalogo.html")
        .expect("catalogo.html")
        .render(context! {
            titulo => "Catálogo · Netflix Rust (sin framework)",
            usuario => usuario_ctx(usuario),
            flash => flash,
            resumenes => resumenes,
        })
        .expect("render catalogo")
}
```

### 8.2 Cómo funciona el escape XSS por debajo (`escapar_html`)

Para entender qué hace MiniJinja internamente (y como apoyo cuando generamos texto sin motor de plantillas), `src/auth/mod.rs` mantiene `escapar_html`, equivalente a `htmlspecialchars(..., ENT_QUOTES)` en PHP:

```rust
/// Escapa caracteres especiales HTML para prevenir XSS (equivalente a `htmlspecialchars()`).
pub fn escapar_html(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    for ch in texto.chars() {
        match ch {
            '&' => salida.push_str("&amp;"),
            '<' => salida.push_str("&lt;"),
            '>' => salida.push_str("&gt;"),
            '"' => salida.push_str("&quot;"),
            '\'' => salida.push_str("&#x27;"),
            otro => salida.push(otro),
        }
    }
    salida
}
```

El test `renderiza_catalogo_con_minijinja_y_auto_escape_xss` en `tests/catalogo_tests.rs` comprueba que un título `<script>alert(1)</script>` se convierte automáticamente en `&lt;script&gt;alert(1)&lt;...`. Además, **MiniJinja es el mismo motor de plantillas** que emplea Laravel for Rust internamente para vistas y correos en UD6–UD9.

---

## 9. Prohibido `.unwrap()` en rutas HTTP

En Rust, `.unwrap()` ante un `None` o `Err` **provoca un *panic*** que aborta el hilo que atiende la petición del usuario (el navegador recibe una conexión cerrada sin respuesta HTTP válida).

!!! danger "Regla estricta desde UD3"
    En `src/http/mod.rs` y en cualquier controlador o manejador de formularios **está prohibido usar `.unwrap()`**. Usa siempre una alternativa segura:

| Patrón peligroso (evitar) | Alternativa segura en `netflix-rust` |
| :--- | :--- |
| `req.query.get("anio").unwrap().parse().unwrap()` | `form.get("anio").and_then(\|v\| v.parse().ok()).unwrap_or(0)` |
| `let u = usuario.unwrap();` | `let Some(u) = usuario else { return HttpResponse::redirect("/login"); };` |
| `let p = almacen.agregar_pelicula(...).unwrap();` | `match almacen.agregar_pelicula(...) { Ok(_) => ..., Err(e) => HttpResponse::html(422, ...) }` |
| `Genero::from_str(g).unwrap()` | `Genero::from_str(g).ok()` (devuelve `Option<Genero>`) |

> En **tests** (`tests/catalogo_tests.rs`) o datos semilla estáticos al arrancar (`con_datos_demo()`), `.unwrap()` / `.expect("motivo")` sí es aceptable porque un fallo indica un error del propio test o del programador y debe detectarse de inmediato.

---

## 10. Documentación integrada: doc-comments (`///`) y `cargo doc`

Rust incluye soporte nativo para documentación técnica (`CE3g`). Los comentarios `///` aceptan Markdown y se convierten en un sitio HTML navegable con:

```bash
cargo doc --no-deps --open
```

```rust
/// Genera un hash seguro Argon2id con sal aleatoria (equivalente a `password_hash()` en PHP).
pub fn hash_password(password_plano: &str) -> Result<String, ErrorCatalogo> { ... }

/// Escapa caracteres especiales HTML para prevenir XSS (equivalente a `htmlspecialchars()`).
pub fn escapar_html(texto: &str) -> String { ... }
```

- Usa **`//`** solo para explicar **por qué** existe una decisión no evidente (no para repetir lo que ya dice el código).
- Usa **`///`** en funciones, `struct`, `enum`, `trait` y variantes públicas (`pub`).

---

[:lucide-arrow-left: Anterior: UD2 · Fundamentos de Rust y HTTP](../ud02/index.md) · [Ir al Boletín UD3](../../ejercicios/ud03.md) · [Siguiente: UD4 · Dominio, Traits, Enums y MVC](../ud04/index.md)
