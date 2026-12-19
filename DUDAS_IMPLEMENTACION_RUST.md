# Dudas pedagógicas y técnicas de implementación — `materiales-dwes-rust` (`v0.1.0-alpha.1`)

> Documento de revisión docente para la primera migración de **DWES (2.º DAW · 160 h · 9 RAs / 66 CEs)** desde PHP 8.6 + Laravel 13 (`materiales-dwes` v1.0.0) hacia **Rust 1.100.1 (Edition 2024)** y **Laravel for Rust v0.4.0 (beta)**.
>
> **Alcance de los dos proyectos compilables incluidos en `proyectos-rust/`:**
> - **Proyecto 1 (UD2–UD5):** `proyectos-rust/netflix-rust/` — sin framework web (`std::net::TcpListener`, `serde`, `argon2`, `rand`, `chrono`, `thiserror`, `tracing`).
> - **Proyecto 2 (UD6–UD9):** `proyectos-rust/inmobiliaria-laravel-rust/` — portal **DAWmobiliaria** sobre **Laravel for Rust v0.4.0 beta** (Tokio + Axum, `#[model]`, migraciones *forward-only*, `Valid<T>`, `#[policy]`, Inertia v3 + React, `#[job]`, `#[workflow]`, `#[laravel::test]`).
>
> *Nota estructural respecto a la edición PHP:* en `materiales-dwes` (`v1.0.0`), **UD6** pertenecía todavía a `ProyectoNetflix26-27` (PDO + MariaDB 11 + SQLite + MongoDB 7) y Laravel entraba en **UD7** (`inmobiliariaDWES25-26`). Adelantar **Laravel for Rust** a UD6 reduce la fricción de mantener dos capas de acceso a datos distintas, pero abre el dilema curricular analizado en el punto 4.

## Mapa rápido de decisiones pendientes

| # | Área | UD / RA | Riesgo en aula | Impacto en rúbricas | Decisión en `v0.1.0-alpha.1` |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | POO sin herencia de clases | UD4 / RA5 (10 %) | Medio | Alto (`CE5c`, `CE5g`) | Composición + `enum` + `trait`/`dyn Trait` + `Result`/`thiserror` |
| 2 | Ownership, Borrowing y Lifetimes | UD2–UD4 / RA2–RA5 | **Alto** | Medio (curva de bloqueo) | Escalera en 3 peldaños (`String`/`.clone()` primero; `Arc`/`RwLock` en UD5) |
| 3 | Ubicación de `async/await` y Tokio | UD5–UD6 / RA4–RA6 | **Alto** | Medio | Sección puente al cierre de UD5 antes de abrir Laravel Rust en UD6 |
| 4 | UD6 con Laravel Rust beta vs SQL bajo nivel | UD6 / RA6 (10 %) | Medio-Alto | **Alto** (`CE6a`, `CE6c`, `CE6e`, `CE6f`) | Entrada con `#[model]`, migraciones *forward-only* y `db::query!` parametrizado |
| 5 | Inmadurez beta de Laravel Rust v0.4 | UD6–UD9 / RA6–RA9 | **Alto** | Medio | Fijar `0.4.x` en `Cargo.lock` + avisos comparativos frente a Laravel PHP 13 |
| 6 | `TcpListener` puro vs `minijinja` / Axum | UD2–UD5 / RA2–RA5 | Medio-Alto | **Alto** (`CE2c`, `CE3e`, `CE3f`, `CE5c`) | `std::net::TcpListener` puro con helper `src/http/mod.rs` + `escapar_html` |
| 7 | Evaluación, rúbricas y logística de aula | UD1–UD9 / RA1–RA9 | **Alto** | **Alto** (todos los RAs) | Rúbricas adaptadas a Rust + Cargo Workspace + Docker con caché |

---

## 1. POO sin herencia de clases (UD4 / RA5)

### (a) Qué pide el currículo / RA

- **RA5 (10 % · UD4):** *«Desarrolla aplicaciones web identificando y aplicando mecanismos para separar el código de presentación de la lógica de negocio.»*
- Criterios clave: **`CE5c` (15 % del RA)** (objetos y controles en servidor para generar la vista), **`CE5f` (25 %)** (mantenimiento de estado y separación de lógica de negocio), **`CE5g` (15 %)** (principios y patrones de diseño de la POO) y **`CE5h` (5 %)** (pruebas y documentación).
- El decreto curricular **no exige herencia de clases (`extends`)** en el texto legal, pero las rúbricas originales en PHP sí evaluaban `extends`, `abstract`, `implements`, `traits` de PHP y jerarquías `try/catch`.

### (b) El conflicto o duda real

El alumnado proviene de **1.º DAW (Java)** y espera `class Contenido`, `abstract class`, `extends`, `instanceof`, `try/catch` y diagramas de herencia. En Rust no existe herencia de datos ni excepciones:

- Emular herencia con `Deref` o *structs* anidados con *getters/setters* artificiales es un **antipatrón** en Rust.
- Forzar `Box<dyn Trait>` en todas las colecciones añade complejidad innecesaria (*dyn-compatibilidad*, dificultades con `Serialize`/`PartialEq`) cuando un `enum` algebraico es más idiomático y seguro.
- Las excepciones desaparecen en favor de `Result<T, E>` + `?` + `thiserror`, y los *namespaces* + autoload PSR-4 se sustituyen por el árbol de módulos (`mod` / `use`) comprobado en compilación.

### (c) Decisión adoptada en `v0.1.0-alpha.1`

Mapear los **principios** de la POO a los modismos reales de Rust en `netflix-rust` (`src/domain/mod.rs` y `src/storage/mod.rs`):

| Concepto clásico (Java / PHP 8.6) | Equivalente adoptado en Rust 1.100.1 | Regla pedagógica |
| :--- | :--- | :--- |
| Clase + encapsulación (`private`/`public`) | `struct` + campos privados + `impl` + constructor `new() -> Result<Self, E>` | Visibilidad por **módulo** (`pub` / `pub(crate)`), no por clase |
| Herencia de catálogo cerrado (`Pelicula`, `Serie`) | Composición + `enum ItemCatalogo { Pelicula(Pelicula), Serie(Serie) }` | `match` exhaustivo en lugar de `instanceof` |
| Interfaz / contrato y clase abstracta | `trait ContenidoAudiovisual` (métodos obligatorios + por defecto) | Polimorfismo estático (`impl Trait` / genéricos) por defecto; `dyn Trait` para puertos abiertos (`RepositorioCatalogo`) |
| Excepciones (`try/catch`, `Exception`) | `Result<T, ErrorCatalogo>` + `?` + `#[derive(thiserror::Error)]` | `panic!` solo para bugs irrecuperables; nunca para reglas de negocio |
| *Namespaces* y autoload PSR-4 | Módulos `mod` / `pub use` / `Cargo.toml` | Validado en compilación sin autocarga en ejecución |
| Separación MVC | `domain/` (dominio puro), `storage/` (persistencia), `http/` (controlador + vistas) | El dominio no conoce HTTP ni almacenamiento |

### (d) Alternativa para revisar con el docente

- **Opción A (recomendada — mantener decisión actual):** enseñar `enum` para polimorfismo cerrado y `trait` + `&dyn Trait`/`Box<dyn Trait>` únicamente para puertos extensibles, abriendo UD4 con una tabla explícita *«De Java/PHP a Rust»*.
- **Opción B (puente con `Box<dyn Contenido>` primero):** priorizar *trait objects* para imitar el UML clásico de `ProyectoNetflix26-27`, asumiendo mayor fricción con `serde` y mensajes de error del compilador.
- **Punto a validar:** confirmar qué ejercicios clásicos de UD4 (p. ej. *métodos mágicos* `__get`/`__set`) se reconvierten definitivamente a *traits* estándar de Rust (`Display`, `From`/`TryFrom`, `Default`, `Iterator`).

---

## 2. Curva de aprendizaje de Ownership, Borrowing y Lifetimes (UD2–UD4)

### (a) Qué pide el currículo / RA

- **RA2 (`CE2g`, `CE2h`):** variables, tipos, operadores y ámbitos de utilización.
- **RA3 (`CE3c`, `CE3d`):** colecciones y funciones.
- **RA4 (`CE4b`, `CE4e`):** mantenimiento de estado y autenticación.
- El currículo oficial **no evalúa gestión de memoria manual ni *lifetimes* explícitos**, pero en Rust son imprescindibles para que el código compile.

### (b) El conflicto o duda real

El *borrow checker* es el mayor riesgo de bloqueo en 2.º DAW (160 h anuales compartidas con HTTP, BBDD, seguridad, APIs y frameworks). Exigir cero `.clone()`, *lifetimes* explícitos (`struct Vista<'a>`) o concurrencia `Arc<RwLock<...>>` desde UD2 haría perder semanas con errores `E0382`, `E0502` y `E0106` a costa de **RA2 + RA3 (30 % del módulo)**.

### (c) Decisión adoptada en `v0.1.0-alpha.1`

Aplicar una **escalera en 3 peldaños**:

1. **UD2–UD3 (`RA2`–`RA3`):** ámbito (*scope*), *stack* vs *heap* visual (`String` vs `&str`), *move semantics*, préstamos `&T` y `&mut T` (regla «múltiples lectores o un único escritor»), `Option` y `Result`. **Regla anti-bloqueo explícita:** en UD2–UD3 se permite usar `String` propios y `.clone()` sin penalización para avanzar en lógica web; sí se prohíbe `.unwrap()` sobre entradas del usuario desde UD3. **Sin *lifetimes* explícitos (`'a`).**
2. **UD4 (`RA5`):** paso habitual por referencia (`&Pelicula`, `&mut AlmacenMemoria`) y retorno de *slices* (`&[ItemCatalogo]`) apoyados en *lifetime elision*; solo 1 ejemplo de lectura de `'a` para interpretar errores del compilador.
3. **UD5 (`RA4`):** introducción de un único patrón de estado compartido concurrente (`Arc<RwLock<T>>`) para el gestor de sesiones y el almacén en `netflix-rust`, con explicación conceptual de `Send + Sync`.

### (d) Alternativa para revisar con el docente

- **Opción A (actual — 3 peldaños + `.clone()` permitido en UD2–UD3):** protege el ritmo del currículo y permite retos opcionales de optimización en UD4–UD5.
- **Opción B (servidor monohilo en UD2–UD4):** retrasa `Arc<RwLock<T>>` completamente hasta UD5 (requiere refactorizar la firma del bucle `TcpListener` al entrar en sesiones).
- **Punto a validar:** fijar la política de evaluación en rúbricas: penalizar `.unwrap()` en rutas HTTP desde UD3, pero no penalizar `.clone()` hasta UD5/UD9.

---

## 3. Ubicación de la asincronía (`async/await`, `Future`, Tokio)

### (a) Qué pide el currículo / RA

Ningún RA cita programación asíncrona ni *event loops*, pero a partir de **UD6**, **Laravel for Rust v0.4** (sobre Tokio + Axum) exige `async fn` y `.await` en prácticamente todos los handlers, migraciones, consultas `#[model]`, `#[job]`, `#[workflow]` y `#[laravel::test]`.

### (b) El conflicto o duda real

Pasar de un `netflix-rust` síncrono (hilos del SO con `std::thread::spawn`) a handlers `async fn` en UD6 sin explicación previa convierte `async`/`.await` en «palabras mágicas» y provoca errores graves en aula: bloquear el *executor* con `std::thread::sleep` o mantener un `std::sync::RwLockGuard` cruzando un `.await` (`Future is not Send`).

### (c) Decisión adoptada en `v0.1.0-alpha.1`

Incluir una **sección puente de Asincronía y Tokio al cierre de UD5** (2–3 sesiones), manteniendo `netflix-rust` síncrono:

- **Sí se enseña:** hilos del SO vs tareas cooperativas en Tokio, `Future` perezoso (no se ejecuta sin `.await`), `async fn` + `.await` + `?`, paralelismo básico con `tokio::join!` y las **3 reglas de oro** (no bloquear el *runtime*, no cruzar `.await` con un *lock* síncrono, entender `Send` en tareas).
- **Queda fuera:** `Future::poll`, `Pin<Box<...>>`, `Waker` y detalles internos del planificador *work-stealing*.

### (d) Alternativa para revisar con el docente

- **Opción A (actual — cierre de UD5):** el alumnado entra en UD6 entendiendo `async fn` y `.await` desde el primer día.
- **Opción B (apertura de UD6 comparando con JavaScript de DWEC):** aprovechar que en 2.º DAW ya conocen `Promise` y `async/await` en JS para condensar el puente en 1 sesión comparativa (`Promise` *eager* monohilo vs `Future` *lazy* multihilo Tokio).

---

## 4. UD6 (Acceso a datos / RA6) con Laravel Rust beta frente a SQL de bajo nivel

### (a) Qué pide el currículo / RA

**RA6 (10 % · UD6):** acceso a almacenes de datos, conexiones (`CE6b`), recuperación (`CE6c`), publicación web (`CE6d`), conjuntos de datos (`CE6e`), actualización/eliminación segura e integridad (`CE6f`) y pruebas (`CE6g`).

### (b) El conflicto o duda real

1. **Adelanto del framework:** en PHP, UD6 seguía en `ProyectoNetflix26-27` con PDO crudo y SQL manual. Entrar con Laravel Rust en UD6 acelera el proyecto `inmobiliaria-laravel-rust`, pero corre el riesgo de que el alumnado **no vea nunca de cerca una sentencia preparada ni un ataque SQL Injection real** (`' OR '1'='1`).
2. **Arquitectura real de Laravel Rust v0.4:** el framework **eliminó `sqlx` en v0.3.0** y utiliza drivers nativos (`tokio-postgres`, `mysql_async`, `rusqlite`) activados por *features* de Cargo (`database-sqlite`, `database-postgres`, `database-mysql`). No debe enseñarse `sqlx` como motor interno de Laravel Rust.
3. **Migraciones *forward-only*:** en Laravel Rust las migraciones se compilan en el binario y **no tienen `down()` ni `migrate:rollback`**. Solo existe avance con nuevas migraciones o reconstrucción local con `migrate:fresh`.
4. **MongoDB y BLOBs:** en PHP se cubrían MariaDB 11 + SQLite + MongoDB 7 + `MEDIUMBLOB`. En Laravel Rust, NoSQL requiere un crate separado (`laravel-mongodb`) o driver nativo, y las columnas `BYTEA`/`BLOB` suelen sustituirse por almacenamiento en disco/objeto + ruta en BD.

### (c) Decisión adoptada en `v0.1.0-alpha.1`

- Utilizar **`inmobiliaria-laravel-rust`** desde UD6 con `database-sqlite` (pruebas y desarrollo inmediato sin demonio externo) y `database-postgres` (PostgreSQL 18 en Docker), migraciones *forward-only*, modelos **`#[model]`**, *eager loading* explícito con `.with(...)` (sin *lazy loading* por diseño) y **consultas SQL parametrizadas con `db::query!`** y transacciones ACID explícitas (`db::transaction`).
- Tratar **NoSQL (MongoDB / Redis)** como comparativa arquitectónica + demostración guiada, reservando la persistencia políglota completa para **UD9 (`RA9`)**.

### (d) Alternativa para revisar con el docente

- **Opción A (actual — Laravel Rust directo en UD6):** evita un tercer proyecto intermedio y maximiza el tiempo de consolidación de `inmobiliaria-laravel-rust` (UD6–UD9).
- **Opción B (híbrida muy recomendable):** abrir UD6 con **1–2 sesiones breves de `rusqlite` síncrono** sobre `netflix-rust` (CRUD con sentencias preparadas `?1`, prueba real de SQL Injection con `format!` vs parámetros, `JOIN` y `BLOB` de carátula) antes de saltar a `inmobiliaria-laravel-rust`.
- **Punto a validar:** decidir si MongoDB sigue siendo práctica obligatoria en UD6 o se consolida oficialmente en UD9.

---

## 5. Inmadurez beta de Laravel for Rust v0.4 (UD6–UD9)

### (a) Qué pide el currículo / RA

- **RA8 (8 % · UD7):** desarrollo web con frameworks de servidor (`CE8a`–`CE8g`).
- **RA7 (15 % · UD8):** servicios web REST, autenticación, consumo y verificación (`CE7a`–`CE7h`).
- **RA9 (10 % · UD9):** aplicaciones híbridas, escalabilidad, resiliencia y BI (`CE9a`–`CE9h`).

### (b) El conflicto o duda real

**Laravel for Rust v0.4.0** (diciembre 2026) está en **beta** y presenta *breaking changes* frecuentes entre versiones `0.x` y diferencias importantes frente a **Laravel PHP 13** que pueden confundir al alumnado si busca tutoriales en internet:

| Característica | Laravel PHP 13 | Laravel for Rust v0.4 beta | Riesgo / nota docente |
| :--- | :--- | :--- | :--- |
| Migraciones | Reversibles (`up`/`down`, `rollback`) | ***Forward-only*** compiladas en el binario | Usar `migrate:fresh` en local y nuevas migraciones en producción |
| Relaciones ORM | *Lazy loading* por defecto | **Sin *lazy loading***; `.with(...)` obligatorio | Previene N+1 por diseño, pero exige pensar en carga desde el inicio |
| Validación | `FormRequest` | `#[laravel::input(fills = ...)]` + `Valid<T>` (último argumento del handler) | El compilador exige `#[validate(anyone / authenticated / authorize)]` |
| Autorización | `Policy` + Spatie Permission | `#[policy]` junto al modelo (`user.authorize(...)`) | No existe equivalente maduro de `spatie/laravel-permission` |
| Vistas / Frontend | Blade + opcional Inertia | **Inertia v3 + React** (sin Blade; también vistas HTML ligeras) | Exige Node/Vite además de Cargo; tensión con texto literal de `CE8c` |
| Autenticación API | Sanctum | **Guards de sesión y Bearer tokens / request guards** | Distinto al ecosistema Sanctum de PHP |
| Colas y flujos | `Queue` / `Job` | `#[job]` + **`#[workflow]` duradero** | En `#[workflow]`, *todo* el I/O debe ir dentro de `run.step(...)` |
| Compilación TLS | No compila | `aws-lc-rs` (`aws-lc-sys`) requiere **`cmake` y compilador C** | Puede fallar en Windows/contenedores mínimos sin build tools |
| Testing | Pest / PHPUnit | **`#[laravel::test]`** con `refresh_database()`, `queue::fake()`, `client::fake()` | Excelente ergonomía, pero enlazado inicial lento |

### (c) Decisión adoptada en `v0.1.0-alpha.1`

- Adoptar **Laravel for Rust `0.4.0`** con `Cargo.lock` congelado y pruebas `cargo test` ejecutables con **cero configuración externa** gracias a `database-sqlite` en `src/testing.rs` (`sqlite::memory:`), manteniendo `database-postgres` listo para producción/Docker.
- Advertir explícitamente de la fase beta y de las diferencias con Laravel PHP 13 en UD6–UD9.

### (d) Alternativa para revisar con el docente

- **Opción A (actual):** congelar `0.4.x` al inicio de curso en una imagen Docker preconstruida del aula (nunca subir de `0.4` a `0.5` a mitad de curso).
- **Opción B (plan de contingencia):** si una prueba piloto en equipos de aula (Windows + WSL2 / 8–16 GB RAM) muestra bloqueos graves con `laravel-rust` o `aws-lc-sys`, mantener **Axum + `minijinja` + `tokio-postgres`** como *fallback* estable para UD6–UD8 y dejar Laravel Rust como laboratorio en UD9.

---

## 6. Servidor HTTP sin framework en UD2–UD5 (`TcpListener` puro vs `minijinja` / Axum)

### (a) Qué pide el currículo / RA

- **RA2 (`CE2c`):** integración de código servidor en lenguajes de marcas.
- **RA3 (`CE3e`, `CE3f`):** generación de formularios y recuperación de datos enviados por el usuario.
- **RA4 (`CE4b`, `CE4c`, `CE4e`):** estado, cookies y autenticación.
- **RA5 (`CE5a`, `CE5c`):** separación entre presentación y lógica de negocio.

### (b) El conflicto o duda real

Construir un servidor HTTP/1.1 sobre **`std::net::TcpListener`** ofrece una transparencia didáctica excelente (el alumnado lee las cabeceras HTTP reales, `Set-Cookie`, `302 Found` PRG y el cuerpo `application/x-www-form-urlencoded`), pero:

- Un parser HTTP manual completo (`multipart/form-data`, *chunked*, *keep-alive*, `/favicon.ico`) puede distraer del temario si el alumnado tiene que programarlo desde cero.
- Generar HTML con `format!(...)` sin motor de plantillas aumenta el riesgo de **XSS accidental** y complica la separación visual frente a `CE2c` y `CE5a`.

### (c) Decisión adoptada en `v0.1.0-alpha.1`

Mantener `std::net::TcpListener` puro en `netflix-rust`, encapsulando el parseo HTTP y el escape XSS (`escapar_html`) en `src/http/mod.rs` como capa base entregada y explicada por el profesor, mientras el alumnado se centra en el dominio, colecciones, formularios, sesiones y autenticación.

### (d) Alternativa para revisar con el docente

- **Opción A (actual):** `TcpListener` puro + `src/http/mod.rs` guiado + `escapar_html` obligatorio.
- **Opción B (recomendación a valorar para `v0.2`):** añadir únicamente **`minijinja`** desde UD3 manteniendo `TcpListener` (1 sola dependencia Rust pura): aporta auto-escape XSS, herencia de plantillas (`{% extends %}`, `{% for %}`, `{{ var }}`) y encaje directo con el texto literal de `CE2c` y `CE5a`.
- **Opción C:** pasar a `tiny_http` o Axum en UD3 (evita el parseo HTTP, pero duplica frameworks antes de Laravel Rust en UD6).

---

## 7. Evaluación, rúbricas (`RA1`–`RA9`) y riesgos operativos en el aula

### (a) Qué pide el currículo / RA

Se preservan íntegramente los **9 RAs, los 66 CEs oficiales y todos sus porcentajes** (100 % del módulo), adaptando sus evidencias técnicas de PHP/Composer/Xdebug/PDO/Laravel 13 a **Rust/Cargo/`rust-analyzer`+CodeLLDB/`cargo clippy`/`#[model]`/`#[laravel::test]`/Laravel Rust v0.4**.

### (b) El conflicto o duda real

1. **Textos literales heredados de PHP/JSP:** `CE2c` (*etiquetas para incluir código en marcas*), `CE2f` (*directivas del servidor como `php.ini`*) y `CE8c` (*páginas con guiones embebidos*) deben mapearse con criterio a plantillas/renderizado SSR, perfiles `Cargo.toml`/`.env`/`RUST_LOG`, e Inertia v3 + React (comparado con plantillas SSR clásicas).
2. **Tiempos de compilación y cuota de disco (`target/`):** cada proyecto Rust independiente con `laravel-rust` puede generar varios GB en `target/`. En un aula con 25–30 ordenadores o discos limitados, compilar 10 boletines separados satura el disco y la red.
3. **Exámenes prácticos de tiempo limitado (1–2 sesiones):** en Rust, un único error de *borrow checker* o tipos impide compilar todo el proyecto y puede provocar un suspenso artificial si no se parte de un esqueleto precompilado y tests parciales.

### (c) Decisión adoptada en `v0.1.0-alpha.1`

- Todas las rúbricas (`docs/guia/resultados-aprendizaje/ra1.md`..`ra9.md`) se han reescrito en 5 niveles para Rust 1.100.1 y Laravel Rust v0.4 conservando las ponderaciones oficiales.
- `cargo fmt`, `cargo clippy`, `tracing` y `cargo test` sustituyen a Pint, Larastan, Monolog y Pest.

### (d) Recomendaciones operativas para revisar antes de clase

1. **Cargo Workspace único + `CARGO_TARGET_DIR` compartido** por evaluación (y enlazador rápido `mold`/`lld` + `sccache`).
2. **Imagen Docker / devcontainer pre-horneada** con `rust:1.100`, `cmake`, compilador C, Node.js LTS y dependencias cacheadas (modo `--offline` para pruebas prácticas).
3. **Política progresiva de `clippy`:** `cargo fmt` desde UD2; `cargo clippy -- -D warnings` exigible desde UD5/UD7 y en CI de UD9.
4. **Exámenes sobre repositorio esqueleto precompilado:** con `Cargo.lock` bloqueado y módulos independientes para permitir evaluación parcial de la lógica aunque un apartado no compile.

---

## Lista de decisiones prioritarias para validar con el docente

- [ ] **UD2–UD4 / Plantillas (`minijinja`):** ¿mantener HTML en funciones Rust con `escapar_html` o incorporar `minijinja` desde UD3?
- [ ] **UD2–UD3 / Política de `.clone()` y `.unwrap()`:** ¿confirmar `.clone()` permitido en UD2–UD3 y `.unwrap()` prohibido en rutas HTTP desde UD3?
- [ ] **UD4 / POO idiomática:** ¿aprobar el enfoque `enum` (cerrado) + `trait`/`dyn Trait` (abierto) y la reconversión de ejercicios clásicos de herencia/métodos mágicos?
- [ ] **UD5–UD6 / Puente `async`:** ¿mantener 2–3 sesiones al cierre de UD5 o condensarlo en 1 sesión comparativa con `Promise`/`async` de JS al abrir UD6?
- [ ] **UD6 / SQL de bajo nivel:** ¿añadir 1–2 sesiones iniciales con `rusqlite` puro (sentencias preparadas + prueba SQLi + `BLOB`) en `netflix-rust` antes de iniciar `inmobiliaria-laravel-rust`?
- [ ] **UD6 / NoSQL (MongoDB):** ¿dejar MongoDB como práctica opcional en UD6 (`laravel-mongodb`) o moverlo íntegramente a UD9 (`RA9`)?
- [ ] **UD6–UD9 / Prueba piloto de Laravel Rust v0.4:** validar compilación (`cmake` + `aws-lc-sys` + Node/Vite) en un PC real del aula antes de inicio de curso y acordar criterio de *fallback* (Axum) si fuera necesario.
- [ ] **Infraestructura de aula:** estandarizar Cargo Workspace + imagen Docker con caché `--offline` + exámenes con esqueleto precompilado.
