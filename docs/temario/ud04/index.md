---
hide:
  - navigation
---

# UD4. Modelado del dominio, Traits, Enums y MVC (POO idiomática en Rust)

- **Resultado de aprendizaje asociado:** [RA5. Desarrolla aplicaciones web identificando y aplicando mecanismos para separar el código de presentación de la lógica de negocio](../../guia/resultados-aprendizaje/ra5.md) *(10 % del módulo)*
- **Temas clave:** `struct-impl` · `enum` · `trait` · `dyn-trait` · `generics` · `thiserror` · `mod-use` · `mvc` · `config-env`
- **Proyecto base:** `proyectos-rust/netflix-rust/`
- **Práctica relacionada:** [Boletín de ejercicios UD4](../../ejercicios/ud04.md)
- **Nota de diseño pedagógico:** consulta [POO sin herencia de clases (UD4 / RA5)](../../dudas-rust.md#1-poo-sin-herencia-de-clases-ud4-ra5) para entender por qué Rust no tiene `extends` ni jerarquías de clases clásicas.

!!! info "Nota sobre el orden RA5 antes de RA4 y política pedagógica"
    Igual que en la edición PHP del módulo, **UD4 imparte RA5** (arquitectura MVC con plantillas **MiniJinja** en `templates/`, modelado del dominio y separación de responsabilidades) y **UD5 imparte RA4** (cookies, sesiones concurrentes, autenticación Argon2id, pruebas y trazabilidad). En UD4 **`.clone()` sigue permitido sin penalización** y `cargo clippy` es todavía informativo.

---

## 1. De Java / PHP a la POO idiomática en Rust

Rust **no tiene herencia de clases (`extends`) ni excepciones (`try/catch`)**. Sin embargo, cubre todos los principios de diseño orientado a objetos —encapsulación, abstracción, polimorfismo, composición sobre herencia y SOLID— con herramientas más seguras y explícitas.

<iframe class="anatomy-embed" src="../../assets/ud04/traits-enums-vs-poo.html" title="Structs, Enums y Traits frente a POO clásica" loading="lazy"></iframe>

### Tabla de equivalencias Java / PHP → Rust

| Concepto en Java / PHP | Equivalente idiomático en Rust (`netflix-rust`) | Ventaja clave en Rust |
| :--- | :--- | :--- |
| **`class Pelicula { ... }`** | `pub struct Pelicula { ... }` + `impl Pelicula { ... }` | Separa claramente los datos (`struct`) del comportamiento (`impl`). |
| **Constructor `__construct` / `new`** | Función asociada `Pelicula::nueva(...) -> Result<Self, ErrorCatalogo>` | Un constructor puede fallar y devolver un error tipado sin lanzar excepciones. |
| **Visibilidad `private` / `public`** | Privado por defecto en el módulo; `pub` para exponer | La frontera de encapsulación es el módulo (`src/domain/mod.rs`). |
| **Herencia cerrada (`extends`)** | **`enum ItemCatalogo { Pelicula(Pelicula), Serie(Serie) }`** | `match` exhaustivo en compilación y serialización limpia con `serde`. |
| **Interfaz / clase abstracta** | **`trait ContenidoAudiovisual`** y **`trait RepositorioCatalogo`** | Permite métodos por defecto (`resumen(&self)`) y contratos desacoplados. |
| **`implements` múltiple** | Varios bloques `impl Trait for Tipo` | Incluso puedes implementar tus *traits* sobre tipos ajenos o estándar. |
| **`instanceof` / casting** | `match item { ItemCatalogo::Pelicula(p) => ..., ... }` | Imposible olvidar un subtipo o provocar `ClassCastException`. |
| **`try / catch` y excepciones** | **`Result<T, ErrorCatalogo>` + `thiserror`** + operador `?` | Los errores forman parte de la firma de cada función. |
| **Autoloading PSR-4 / `namespace`** | Sistema de módulos **`mod` / `use`** desde `src/lib.rs` | El compilador verifica todos los imports antes de ejecutar nada. |
| **Métodos mágicos (`__toString`, etc.)** | *Traits* estándar (`Display`, `FromStr`, `PartialEq`, `Clone`) | Contratos explícitos y verificados por el compilador. |

---

## 2. Encapsulación con `struct`, `impl` e invariantes de dominio

En `src/domain/mod.rs`, `Pelicula` encapsula su creación mediante `Pelicula::nueva(...)` para garantizar que no existan películas sin título, con año fuera de `1895..=2100` o con duración `0` o superior a `600` minutos:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pelicula {
    pub id: u64,
    pub titulo: String,
    pub director: String,
    pub genero: Genero,
    pub clasificacion: Clasificacion,
    pub anio: u16,
    pub duracion_min: u32,
    pub sinopsis: String,
}

impl Pelicula {
    pub fn nueva(
        id: u64,
        titulo: impl Into<String>,
        director: impl Into<String>,
        genero: Genero,
        clasificacion: Clasificacion,
        anio: u16,
        duracion_min: u32,
        sinopsis: impl Into<String>,
    ) -> Result<Self, ErrorCatalogo> {
        let titulo = titulo.into().trim().to_string();
        if titulo.is_empty() {
            return Err(ErrorCatalogo::Validacion(
                "El título de la película es obligatorio".into(),
            ));
        }
        // Validación de rango de año y duración...
        Ok(Self { id, titulo, director: director.into().trim().to_string(), genero, clasificacion, anio, duracion_min, sinopsis: sinopsis.into().trim().to_string() })
    }
}
```

Además, `Genero` y `Clasificacion` son **`enum` sin datos internos** (similares a los *Backed Enums* de PHP 8 y los `enum` de Java), con `Display` y `FromStr` para convertir limpiamente desde formularios HTTP a tipos seguros.

---

## 3. Polimorfismo doble: `enum` cerrado vs. `trait` abierto

En `netflix-rust` convivimos con **ambas** formas idiomáticas de polimorfismo para aprovechar lo mejor de cada una:

### 3.1 `trait ContenidoAudiovisual` (contrato + método por defecto)

```rust
/// Contrato polimórfico (equivalente a una interfaz/clase abstracta en POO clásica).
pub trait ContenidoAudiovisual: Send + Sync {
    fn id(&self) -> u64;
    fn titulo(&self) -> &str;
    fn genero(&self) -> Genero;
    fn anio(&self) -> u16;
    fn duracion_total_minutos(&self) -> u32;
    fn tipo_etiqueta(&self) -> &'static str;

    /// Método por defecto (similar a un Trait/método heredado en PHP).
    fn resumen(&self) -> String {
        format!(
            "[{}] {} ({}) · {} · {} min",
            self.tipo_etiqueta(),
            self.titulo(),
            self.anio(),
            self.genero(),
            self.duracion_total_minutos()
        )
    }
}
```

- `impl ContenidoAudiovisual for Pelicula` devuelve `self.duracion_min` y `"Película"`.
- `impl ContenidoAudiovisual for Serie` calcula `u32::from(self.episodios_totales) * self.duracion_media_ep` y devuelve `"Serie"`.
- **Ninguna** de las dos reescribe `resumen(&self)`: ambas reutilizan la implementación por defecto del *trait*.

### 3.2 `enum ItemCatalogo` (catálogo heterogéneo y serializable)

Cuando el conjunto de variantes es conocido dentro del dominio (`Pelicula` y `Serie`), `enum ItemCatalogo` ofrece despacho estático, `Clone`, `PartialEq`, `Eq` y `Serialize`/`Deserialize` directos, y expone un puente hacia el *trait object* `&dyn ContenidoAudiovisual`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo")]
pub enum ItemCatalogo {
    Pelicula(Pelicula),
    Serie(Serie),
}

impl ItemCatalogo {
    pub fn como_contenido(&self) -> &dyn ContenidoAudiovisual {
        match self {
            ItemCatalogo::Pelicula(p) => p,
            ItemCatalogo::Serie(s) => s,
        }
    }
}
```

| Necesidad | Mejor elección | Motivo |
| :--- | :--- | :--- |
| Tipos cerrados de tu dominio (se serializan en JSON o BD) | **`enum`** (`ItemCatalogo`) | `match` exhaustivo, `serde` inmediato, sin indirección `Box`. |
| Contrato abierto extensible por terceros o mocks de test | **`trait`** (`RepositorioCatalogo`) | Desacopla la lógica de negocio del motor de persistencia. |
| Colección heterogénea sin cerrar el conjunto de tipos | **`&dyn Trait` / `Box<dyn Trait>`** | Despacho dinámico en tiempo de ejecución. |

---

## 4. Genéricos y *trait bounds*

Los genéricos permiten escribir funciones reutilizables que el compilador especializa sin coste en ejecución (*monomorfización*):

- **`impl Into<String>`** (azúcar sintáctico para `<S: Into<String>>`): permite invocar `Pelicula::nueva(1, "Dune", ...)` tanto con un literal `&str` como con un `String` sin obligar al llamante a escribir `.to_string()`.
- **Inyección de dependencias por *trait*:** si una función de controlador o servicio recibe `<R: RepositorioCatalogo>(repo: &R, ...)`, puede trabajar hoy contra `AlmacenMemoria` y mañana contra un repositorio SQLite/PostgreSQL o un *mock* de prueba sin tocar su lógica.

```rust
// Ejemplo de función genérica desacoplada de la implementación concreta
pub fn total_minutos_genero<R: RepositorioCatalogo>(repo: &R, genero: Genero) -> u32 {
    repo.listar(Some(genero), None)
        .iter()
        .map(|item| item.como_contenido().duracion_total_minutos())
        .sum()
}
```

!!! note "Qué significa `: Send + Sync` en nuestros *traits*"
    Tanto `ContenidoAudiovisual` como `RepositorioCatalogo` exigen `: Send + Sync`. Eso garantiza en compilación que cualquier implementación puede compartirse de forma segura entre los hilos atendidos por `thread::spawn` en `src/main.rs`. Profundizaremos en ello en **UD5**.

---

## 5. Manejo de errores con `Result` y `thiserror`

En lugar de lanzar excepciones invisibles (`throw new ElementoNoEncontradoException()`), `src/domain/mod.rs` define un único `enum` de errores de dominio anotado con `thiserror = "2"`:

```rust
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErrorCatalogo {
    #[error("No se encontró el contenido con id {0}")]
    NoEncontrado(u64),

    #[error("Error de validación: {0}")]
    Validacion(String),

    #[error("Credenciales de acceso incorrectas")]
    CredencialesInvalidas,

    #[error("Acceso denegado: se requiere el rol {0}")]
    NoAutorizado(String),

    #[error("El correo electrónico '{0}' ya está registrado")]
    UsuarioDuplicado(String),
}
```

Ventajas frente a `try/catch`:

1. **Contrato visible en la firma:** `fn buscar_por_id(&self, id: u64) -> Result<ItemCatalogo, ErrorCatalogo>`.
2. **Propagación limpia con `?`:** en `AlmacenMemoria::agregar_pelicula`, `let pelicula = Pelicula::nueva(...)?;` devuelve inmediatamente `Err(ErrorCatalogo::Validacion(_))` si falla una invariante, antes de incrementar el ID ni insertar nada.
3. **Traducción HTTP exacta en la capa `http`:**
   - `Validacion(_)` → `422 Unprocessable Entity`
   - `CredencialesInvalidas` → `401 Unauthorized`
   - `NoAutorizado(_)` → `403 Forbidden`
   - `NoEncontrado(_)` → `404 Not Found`

---

## 6. Arquitectura MVC y separación de capas (`mod` / `use`)

En Rust no usamos `composer.json` ni PSR-4: la raíz de librería `src/lib.rs` declara explícitamente la estructura de módulos del proyecto:

```rust
// src/lib.rs
pub mod auth;
pub mod domain;
pub mod http;
pub mod storage;
```

```text
netflix-rust/src/
├── lib.rs             ← Declara y exporta la arquitectura modular
├── main.rs            ← Arranque, configuración (BIND_ADDR), tracing y TcpListener
├── domain/mod.rs      ← MODELO (Entidades, Enums, ContenidoAudiovisual, ErrorCatalogo)
├── storage/mod.rs     ← PERSISTENCIA (trait RepositorioCatalogo, AlmacenMemoria, Sesion)
├── auth/mod.rs        ← SEGURIDAD (Argon2id, tokens criptográficos, escapar_html)
└── http/mod.rs        ← CONTROLADOR + VISTA (HttpRequest, HttpResponse, manejar_peticion, render_*)
```

### Contrato de repositorio desacoplado (`RepositorioCatalogo`)

```rust
pub trait RepositorioCatalogo: Send + Sync {
    fn listar(&self, filtro_genero: Option<Genero>, busqueda: Option<&str>) -> Vec<ItemCatalogo>;
    fn buscar_por_id(&self, id: u64) -> Result<ItemCatalogo, ErrorCatalogo>;
    fn agregar_pelicula(
        &self,
        titulo: &str,
        director: &str,
        genero: Genero,
        clasificacion: Clasificacion,
        anio: u16,
        duracion_min: u32,
        sinopsis: &str,
    ) -> Result<Pelicula, ErrorCatalogo>;
}
```

### Configuración externa por variables de entorno (`CE5e`)

No se codifican puertos ni credenciales de despliegue rígidamente en el dominio. En `src/main.rs`:

```rust
let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
```

En local escucha en `127.0.0.1:8080`; en Docker o producción basta pasar `BIND_ADDR=0.0.0.0:8080` sin recompilar el binario.

---

## 7. Revisión pedagógica: ¿por qué no emular herencia?

En Rust, intentar imitar `class Pelicula extends Contenido` con trucos de *Deref* o `struct` base anidados produce código frágil y difícil de leer. Si quieres consultar los argumentos didácticos y las alternativas evaluadas para 2.º DAW (incluido el debate entre `enum ItemCatalogo` y `Box<dyn ContenidoAudiovisual>`), lee la sección dedicada en [Dudas de implementación en Rust · POO sin herencia](../../dudas-rust.md#1-poo-sin-herencia-de-clases-ud4-ra5).

---

[:lucide-arrow-left: Anterior: UD3 · Colecciones y formularios](../ud03/index.md) · [Ir al Boletín UD4](../../ejercicios/ud04.md) · [Siguiente: UD5 · Estado, autenticación y Tokio](../ud05/index.md)
