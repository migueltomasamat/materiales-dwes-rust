---
hide:
  - navigation
---

# UD5. Estado, autenticación, pruebas y trazabilidad

- **Resultado de aprendizaje asociado:** [RA4. Desarrolla aplicaciones web embebidas en lenguajes de marcas analizando e incorporando funcionalidades según especificaciones](../../guia/resultados-aprendizaje/ra4.md) *(15 % del módulo)*
- **Temas clave:** `cookies` · `sesiones` · `arc-rwlock` · `argon2id` · `roles-403` · `cargo-test` · `clippy` · `tracing`
- **Proyecto base:** `proyectos-rust/netflix-rust/` (con plantillas MiniJinja)
- **Práctica relacionada:** [Boletín de ejercicios UD5](../../ejercicios/ud05.md)

---

## 1. HTTP es sin estado: cookies frente a sesiones

HTTP es un protocolo ***stateless***: cada petición (`GET /`, `POST /peliculas`) es independiente y el servidor no recuerda quién envió la anterior. Para mantener identidad, preferencias y permisos entre peticiones combinamos dos mecanismos:

| Mecanismo | Dónde se guardan los datos | Qué viaja en HTTP | Uso correcto |
| :--- | :--- | :--- | :--- |
| **Cookie** | En el navegador del cliente (límite ~4 KB). | Cabeceras `Set-Cookie` (servidor → cliente) y `Cookie` (cliente → servidor). | Preferencias no sensibles o **únicamente el identificador opaco** de sesión (`DWES_SID`). |
| **Sesión de servidor** | En la memoria/BD del servidor (`HashMap`, Redis, PostgreSQL). | Solo el token aleatorio (`DWES_SID=<64 hex>`). | Identidad del usuario (`user_id`), caducidad (`expira_en`) y mensajes *flash*. |

!!! danger "Nunca guardes roles ni identidad directamente en una cookie legible"
    Un usuario puede modificar cualquier cookie en las DevTools del navegador. El rol (`Rol::Admin` vs. `Rol::Suscriptor`) se resuelve **siempre en el servidor** buscando el `user_id` asociado al token de sesión válido.

### Atributos de seguridad en `HttpResponse::con_cookie`

En `src/http/mod.rs`:

```rust
pub fn con_cookie(mut self, nombre: &str, valor: &str, max_age: i64) -> Self {
    self.headers.push((
        "Set-Cookie".into(),
        format!("{nombre}={valor}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}"),
    ));
    self
}
```

- **`Path=/`:** la cookie se envía en todas las rutas del sitio.
- **`HttpOnly`:** bloquea el acceso desde `document.cookie` en JavaScript (mitiga robo de sesión vía XSS).
- **`SameSite=Lax`:** reduce el riesgo de ataques CSRF en envíos cruzados entre sitios.
- **`Max-Age={max_age}`:** `7200` segundos (2 horas) al hacer login; **`0`** al hacer `POST /logout` para expirar inmediatamente la cookie en el navegador.
- **`Secure` (en producción con HTTPS):** añade siempre `; Secure` cuando el servidor publique detrás de TLS.

---

## 2. Sesiones concurrentes en memoria: `Arc<RwLock<...>>`

Como `src/main.rs` atiende cada conexión entrante en un hilo independiente (`thread::spawn`), múltiples peticiones leen y escriben a la vez el catálogo, los usuarios y las sesiones. Rust **prohíbe en compilación** compartir un `HashMap` mutable sin sincronización.

La solución idiomática de UD5 combina dos primitivas de `std::sync`:

- **`Arc<T>` (*Atomic Reference Counting*):** puntero compartido con contador atómico para que cada hilo posea un handle ligero (`Arc::clone(&almacen)`) al mismo `AlmacenMemoria`.
- **`RwLock<T>` (*Read-Write Lock*):** permite **múltiples lectores simultáneos** (`.read()`) **o un único escritor exclusivo** (`.write()`).

```rust
// src/storage/mod.rs
#[derive(Debug, Clone)]
pub struct Sesion {
    pub id: String,
    pub user_id: u64,
    pub expira_en: DateTime<Utc>,
    pub flash: Option<String>,
}

pub struct AlmacenMemoria {
    items: RwLock<Vec<ItemCatalogo>>,
    usuarios: RwLock<Vec<Usuario>>,
    sesiones: RwLock<HashMap<String, Sesion>>,
    siguiente_item_id: RwLock<u64>,
    siguiente_user_id: RwLock<u64>,
}
```

### Detalle clave de concurrencia real en `AlmacenMemoria`

Observa dos buenas prácticas presentes en `src/storage/mod.rs`:

1. **`drop(usuarios);` antes de `verificar_password(...)`:** Argon2id es intencionadamente lento (decenas de milisegundos). Liberar el *lock* de lectura antes de verificar el hash evita bloquear innecesariamente el registro de nuevos usuarios mientras otra persona inicia sesión.
2. **`drop(sesiones);` antes de bloquear `usuarios`:** evita mantener dos bloqueos simultáneos y reduce el riesgo de interbloqueos (*deadlocks*).
3. **Mensajes *flash* de un solo uso:** `consumir_flash` usa `.and_then(|s| s.flash.take())` para leer y borrar el mensaje `"Bienvenido, ..."` de forma atómica en una única operación.
4. **Tokens impredecibles:** `generar_token_sesion()` en `src/auth/mod.rs` rellena `[0u8; 32]` desde el generador criptográfico del SO (`OsRng`), obteniendo 64 caracteres hexadecimales (256 bits de entropía).

---

## 3. Autenticación segura con Argon2id (`src/auth/mod.rs`)

**Nunca** almacenes contraseñas en texto plano ni con *hashes* rápidos como MD5 o SHA-256 (vulnerables a fuerza bruta masiva con GPUs). `netflix-rust` utiliza **`argon2 = "0.5"`** (Argon2id con sal aleatoria única en formato PHC, equivalente a `password_hash()` / `password_verify()` en PHP):

```rust
/// Genera un hash seguro Argon2id con sal aleatoria (equivalente a `password_hash()` en PHP).
pub fn hash_password(password_plano: &str) -> Result<String, ErrorCatalogo> {
    if password_plano.len() < 8 {
        return Err(ErrorCatalogo::Validacion(
            "La contraseña debe tener al menos 8 caracteres".into(),
        ));
    }
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password_plano.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| ErrorCatalogo::Validacion(format!("No se pudo cifrar la contraseña: {e}")))
}

/// Verifica una contraseña en texto plano frente a su hash PHC (equivalente a `password_verify()`).
pub fn verificar_password(password_plano: &str, hash_guardado: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash_guardado) else {
        return false;
    };
    Argon2::default()
        .verify_password(password_plano.as_bytes(), &parsed)
        .is_ok()
}
```

Cuentas de demostración cargadas en `AlmacenMemoria::con_datos_demo()`:

| Correo | Contraseña | Rol | Permiso en `POST /peliculas` |
| :--- | :--- | :---: | :--- |
| `admin@netflix-dwes.local` | `Admin2026!` | `Rol::Admin` | Permitido (`303 See Other` → `/` o `422` si faltan datos) |
| `alumno@netflix-dwes.local` | `Alumno2026!` | `Rol::Suscriptor` | Denegado (**`403 Forbidden`**) |

!!! tip "Mensajes genéricos anti-enumeración"
    Si falla el correo **o** la contraseña, `autenticar` devuelve exactamente el mismo error `ErrorCatalogo::CredencialesInvalidas` (`401 Unauthorized`). Así un atacante no puede averiguar qué correos están registrados en la plataforma.

---

## 4. Autorización por roles (`Admin` vs. `Suscriptor` → `403`)

Es fundamental distinguir **autenticación** (*quién eres* → `401` si fallan credenciales o redirección a `/login` si falta sesión) de **autorización** (*qué puedes hacer* → `403 Forbidden`).

Flujo exacto de `POST /peliculas` en `src/http/mod.rs`:

```rust
("POST", "/peliculas") => {
    let Some(u) = usuario else {
        return HttpResponse::redirect("/login");
    };
    if u.rol != Rol::Admin {
        return HttpResponse::html(
            403,
            "Forbidden",
            render_pagina("Acceso denegado", "<p>Solo el rol Admin puede añadir películas.</p>", Some(&u)),
        );
    }
    // ... lectura del formulario y almacen.agregar_pelicula(...)
}
```

---

## 5. Pruebas (`cargo test`), calidad (`cargo clippy`) y logs (`tracing`)

### 5.1 Suite de integración en `tests/catalogo_tests.rs`

`cargo test` ejecuta tanto los tests unitarios (`#[cfg(test)]` dentro de `src/`) como los de integración (`tests/catalogo_tests.rs`). Los tests incluidos en `netflix-rust` verifican:

1. `filtra_catalogo_por_genero_y_busqueda`: filtrado por `Genero::SciFi` y búsqueda insensible a mayúsculas (`"dark"`), más cálculo polimórfico `26 * 55`.
2. `valida_invariantes_al_crear_pelicula`: título vacío devuelve `ErrorCatalogo::Validacion(_)`; alta válida se recupera con `buscar_por_id`.
3. `autenticacion_argon2id_y_sesion_con_roles`: hash/verificación Argon2id, `POST /peliculas` como `Admin` → **`303`**, y como `Suscriptor` → **`403`**.
4. `escapa_html_para_evitar_xss` y `renderiza_catalogo_con_minijinja_y_auto_escape_xss`: `<script>alert(...)</script>` queda completamente neutralizado tanto en `escapar_html` como automáticamente en las plantillas MiniJinja (`templates/catalogo.html`).

!!! info "Política progresiva de `cargo clippy`"
    Mientras que en UD2–UD4 `cargo clippy` se utiliza de forma informativa, a partir de **UD5** pasa a exigirse limpio (`cargo clippy --all-targets -- -D warnings`) junto a `cargo fmt --check`.

```bash
cargo test                                # ejecuta toda la suite
cargo test autenticacion_argon2id         # ejecuta un único test
cargo clippy --all-targets -- -D warnings # linter estático estricto desde UD5
cargo fmt --check                         # comprueba formato estándar
```

### 5.2 Trazabilidad estructurada con `tracing`

Sustituimos `println!` desordenados por `tracing` + `tracing-subscriber` (equivalente a Monolog en PHP):

```rust
// src/main.rs
tracing_subscriber::fmt()
    .with_env_filter("info")
    .init();

// src/http/mod.rs
info!(method = %req.method, path = %req.path, "peticion_http");
warn!(email = %email, "login_fallido");
```

!!! warning "Cero secretos en los registros"
    Observa que `warn!(email = %email, "login_fallido")` registra el evento y el correo, **nunca** la contraseña ni el token de sesión `DWES_SID`. Con `RUST_LOG=debug cargo run` puedes subir el nivel de detalle sin recompilar.

!!! success "Cierre del bloque sin framework (`netflix-rust`)"
    Con **Ownership básico**, **`enum`/`trait`/`Result`**, **plantillas MiniJinja**, **`Arc<RwLock>`**, **Argon2id**, **`cargo test`** y **`tracing`**, has completado toda la base de Rust en entorno servidor sin framework. En **UD6** arrancaremos guardando el catálogo de `netflix-rust` en SQLite con **`rusqlite`** (1–2 sesiones) y daremos el salto a **`async/await` + Laravel for Rust** (`inmobiliaria-laravel-rust`).

---

[:lucide-arrow-left: Anterior: UD4 · Dominio, Traits, Enums y MVC](../ud04/index.md) · [Ir al Boletín UD5](../../ejercicios/ud05.md) · [Siguiente: UD6 · Acceso a datos (rusqlite y Laravel Rust)](../ud06/index.md)
