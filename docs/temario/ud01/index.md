---
hide:
  - navigation
---

# UD1. Arquitecturas web y ecosistema Rust

- **Resultado de aprendizaje asociado:** [RA1. Selecciona las arquitecturas y tecnologías de programación web en entorno servidor](../../guia/resultados-aprendizaje/ra1.md) *(2 % del módulo)*
- **Temas clave:** `arquitecturas` · `ssr-spa` · `3-capas` · `mvc` · `servidores-web` · `rustup` · `cargo-workspace` · `docker` · `rust-analyzer`
- **Práctica relacionada:** [Boletín de ejercicios UD1](../../ejercicios/ud01.md)

!!! tip "Fundamentos independientes del lenguaje + *stack* Rust del curso"
    Los primeros bloques de esta unidad (**Cliente/Servidor**, **Páginas dinámicas**, **SSR vs. SPA**, **Arquitectura de 3 capas**, **MVC**, **Servidores web y de aplicaciones** y **Docker**) aplican por igual a PHP, Java, Python, Node.js, Go o Rust. En la segunda mitad aterrizamos el entorno profesional del curso: **Rust 1.100.1 (Edition 2024)**, **Cargo**, **Cargo Workspace**, **RustRover vs. VS Code (`rust-analyzer` + CodeLLDB)** y la imagen Docker **`rust:1.100-bookworm`**.

---

## 1. Cliente / Servidor

En una aplicación web, uno o varios clientes (normalmente navegadores web) envían peticiones HTTP (*request*, por ejemplo `GET /` o `POST /login` a través de los puertos `80`/`443`) y un servidor procesa cada solicitud para devolver una respuesta HTTP (*response*) con código de estado, cabeceras y cuerpo.

En arquitecturas en producción, el servidor único suele sustituirse por un **balanceador de carga** o *proxy* inverso para que *N* instancias del servidor atiendan a *M* clientes con alta disponibilidad y tolerancia a fallos.

<iframe class="anatomy-embed" src="../../assets/ud01/cliente-servidor.html" title="Animación interactiva del modelo Cliente / Servidor" loading="lazy"></iframe>

| Extremo | Dónde se ejecuta | Tecnologías habituales | Responsabilidad principal |
| :--- | :--- | :--- | :--- |
| **Cliente (*Front-end*)** | Navegador web | HTML, CSS, JavaScript / TypeScript | Renderizar la interfaz, capturar eventos y validar la experiencia de usuario (nunca la seguridad real). |
| **Servidor (*Back-end*)** | Máquina o contenedor en red | Rust, PHP, Java, Node.js (TS), Python, Go, C#/.NET | Autenticar, autorizar, validar entradas, consultar bases de datos y emitir respuestas HTML o JSON. |

---

## 2. Página web dinámica

Si un servidor entrega archivos HTML y CSS sin modificarlos, hablamos de una **página estática**. Cuando el contenido varía en función del usuario, la hora, los parámetros de la URL o los datos almacenados, necesitamos una **página dinámica**:

- Generada directamente en el **servidor** (SSR, *Server-Side Rendering*), integrando plantillas o código HTML con datos del negocio y de la base de datos.
- Generada en el **cliente** consumiendo **APIs REST / JSON** expuestas por el servidor.

<iframe class="anatomy-embed" src="../../assets/ud01/pagina-dinamica.html" title="Animación interactiva: Página estática vs. Página dinámica" loading="lazy"></iframe>

Ventajas principales de la generación dinámica en servidor:

- **Personalización:** dos usuarios en la misma ruta `/` ven contenidos distintos (por ejemplo, el saludo de sesión y los botones de administración solo para el rol `Admin`).
- **Datos actualizados:** no hace falta reescribir HTML a mano cada vez que se añade una película o un inmueble; basta actualizar el almacén de datos.
- **Mantenimiento centralizado:** la cabecera, la navegación y las reglas de escape XSS se definen en un único punto del servidor.

!!! info "Perfil *Full-stack*"
    Un perfil *full-stack* domina tanto la interfaz del cliente (HTML/CSS/TS, como Inertia + React en UD7) como la lógica, persistencia y seguridad del servidor (Rust y SQL en UD2–UD9).

---

## 3. *Single Page Application* (SPA) frente a SSR tradicional

En el desarrollo web moderno conviven dos modelos principales para construir la interfaz: el **renderizado en servidor (SSR)** clásico —que aplicaremos en `netflix-rust` durante UD2–UD5— y las aplicaciones de página única (**SPA**), donde el navegador descarga una aplicación JavaScript/TypeScript y solo intercambia datos JSON con el servidor.

<iframe class="anatomy-embed" src="../../assets/ud01/spa-vs-tradicional.html" title="Comparativa interactiva: Arquitectura tradicional vs. Single Page Application (SPA)" loading="lazy"></iframe>

| Criterio | SSR (*Server-Side Rendering*) | SPA (*Single Page Application*) | Enfoque híbrido (UD7 · Inertia v3) |
| :--- | :--- | :--- | :--- |
| **Primera carga** | Muy rápida: entrega HTML listo para pintar. | Más pesada: descarga primero el *bundle* JS/TS y luego pide JSON. | Rápida y predecible: el servidor enruta y entrega los *props* iniciales. |
| **SEO e indexación** | Excelente de serie. | Requiere prerrenderizado o SSR adicional. | Compatible con SSR cuando el proyecto lo exige. |
| **Navegación posterior** | Recarga la página completa en cada petición. | Muy fluida: actualiza solo el DOM necesario vía JSON. | Navegación SPA sin escribir una API REST separada para cada vista. |
| **Dónde lo usamos** | `netflix-rust` (UD2–UD5). | APIs REST puras consumidas desde cliente (UD8). | `inmobiliaria-laravel-rust` con React 19 (UD7). |

---

## 4. Arquitectura de 3 capas (*Tier* vs. *Layer*)

Es fundamental no confundir **capas físicas** (*tiers*) con **capas lógicas** (*layers*).

### 4.1 Capas físicas (*3-tier*) y clústeres

Una capa física (*tier*) representa un nodo, servidor o contenedor separado en la red. Las capas más alejadas de Internet (como la base de datos) se protegen mediante subredes internas, *firewalls* o VPN sin exponer puertos al exterior.

Ejemplo típico de **3-tier**:

1. **Capa web / proxy inverso:** Nginx, Caddy o balanceador de carga con TLS.
2. **Capa de aplicación:** binario compilado en Rust (`netflix-rust` o `inmobiliaria-laravel-rust`).
3. **Capa de datos:** PostgreSQL 18 y/o Redis 8 en una red Docker privada.

<iframe class="anatomy-embed" src="../../assets/ud01/tier3.html" title="Animación interactiva: Arquitectura de tres capas físicas (3-Tier) y clúster" loading="lazy"></iframe>

En entornos con mucho tráfico, una misma capa física puede replicarse formando un **clúster** (escalabilidad horizontal) para repartir carga y evitar un único punto de fallo (*SPOF*).

### 4.2 Capas lógicas (*3-layer*)

Las capas lógicas (*layers*) separan el código según su **responsabilidad**, aunque todo resida en un mismo binario o servidor:

- **Presentación:** rutas HTTP, formularios, plantillas HTML o respuestas JSON (`src/http/`).
- **Negocio / Dominio:** entidades, validaciones, reglas de autorización y casos de uso (`src/domain/`, `src/auth/`).
- **Datos / Persistencia:** acceso a memoria, ficheros o base de datos (`src/storage/`).

<iframe class="anatomy-embed" src="../../assets/ud01/layer3.html" title="Diagrama interactivo: Arquitectura de tres capas lógicas (3-Layer)" loading="lazy"></iframe>

Un mismo proyecto puede desplegar las 3 capas lógicas en 1, 2 o 3 capas físicas según el tamaño del sistema:

<iframe class="anatomy-embed" src="../../assets/ud01/tierlayer.html" title="Modelo 3D interactivo: 3 capas físicas (Tier) en 3 capas lógicas (Layer)" loading="lazy"></iframe>

---

## 5. Patrón MVC (Modelo-Vista-Controlador)

<iframe class="anatomy-embed" src="../../assets/ud01/mvc.html" title="Animación interactiva: Funcionamiento del patrón Modelo-Vista-Controlador (MVC)" loading="lazy"></iframe>

**MVC** desacopla los datos y reglas del negocio respecto a la interfaz de usuario y la coordinación de peticiones:

| Componente | Responsabilidad | Equivalente en `netflix-rust` (UD2–UD5) |
| :--- | :--- | :--- |
| **Modelo** | Entidades, invariantes de dominio y acceso a datos. | `src/domain/mod.rs` (`Pelicula`, `Serie`, `ItemCatalogo`, `Usuario`) + `src/storage/mod.rs` (`AlmacenMemoria`). |
| **Controlador** | Recibe la petición HTTP, valida, comprueba rol/sesión y coordina el modelo. | `manejar_peticion()` en `src/http/mod.rs`. |
| **Vista** | Transforma los datos ya preparados en HTML seguro (escapado frente a XSS). | `render_catalogo()`, `render_login()` y `render_pagina()` en `src/http/mod.rs`. |

---

## 6. Servidores web, servidores de aplicaciones y despliegue Rust

Históricamente, los servidores web como **Apache** o **Nginx** servían archivos estáticos y delegaban la ejecución dinámica mediante módulos o protocolos puente:

- **PHP:** Apache (`mod_php`) o Nginx + **PHP-FPM** (FastCGI), ejecutando un intérprete por petición.
- **Java EE:** un servidor de aplicaciones (como Tomcat, Jetty o WildFly) gestiona un contenedor de *servlets*, *pools* de hilos, transacciones y seguridad.

<iframe class="anatomy-embed" src="../../assets/ud01/javaee.html" title="Arquitectura de servidor de aplicaciones (referencia Java EE)" loading="lazy"></iframe>

### ¿Cómo cambia el modelo en Rust?

En **Rust** no existe un intérprete externo ni una máquina virtual que instalar en producción: `cargo build --release` genera **un único binario nativo** que incluye su propio servidor HTTP (en UD2–UD5 sobre `std::net::TcpListener`, y en UD6–UD9 sobre Hyper/Tokio dentro de Laravel for Rust).

| Aspecto | PHP (Apache / PHP-FPM) | Java (Tomcat / JVM) | **Rust (binario nativo)** |
| :--- | :--- | :--- | :--- |
| **Ejecución** | Interpretado (estado reconstruido en cada petición). | *Bytecode* sobre la JVM con recolector de basura (GC). | Binario nativo compilado AOT, **sin GC** y sin runtime externo. |
| **Estado en memoria** | Efímero (requiere BD/Redis para compartir estado). | Persistente entre peticiones en el proceso JVM. | Persistente y seguro entre hilos mediante `Arc<RwLock<T>>`. |
| **Huella típica de memoria** | Media (varios *workers* PHP-FPM). | Alta (arranque y *heap* de la JVM). | **Muy baja** (pocos megabytes en reposo). |
| **En producción** | Nginx → PHP-FPM → script `.php`. | Nginx → Tomcat (puerto `8080`). | **Nginx / Caddy (TLS, estáticos, compresión) → binario Rust (`127.0.0.1:8080`)**. |

!!! note "Papel del *proxy* inverso en producción"
    Aunque un servidor Rust puede aceptar conexiones HTTP directamente, en despliegues reales se coloca **Nginx o Caddy delante** como *reverse proxy* para terminar HTTPS/TLS, limitar el tamaño de las peticiones, servir archivos estáticos con caché HTTP y balancear carga entre varias réplicas del binario.

---

## 7. El ecosistema Rust para desarrollo web en servidor

El ecosistema de Rust gira en torno a **Cargo** (su gestor de paquetes, compilador, ejecutor de tests y generador de documentación integrado) y al registro central **crates.io**.

<iframe class="anatomy-embed" src="../../assets/ud01/rust-ecosistema.html" title="Ecosistema Rust para desarrollo web en servidor" loading="lazy"></iframe>

| Necesidad del módulo | PHP 8.6 (edición clásica) | **Rust 1.100.1 (esta edición)** |
| :--- | :--- | :--- |
| **Gestión de dependencias** | Composer + `composer.json` + Packagist | **Cargo** + `Cargo.toml` + `Cargo.lock` + crates.io |
| **Organización de código** | Namespaces + autoloading PSR-4 | Módulos (`mod` / `use`) y *crates* (`src/lib.rs`) |
| **Análisis estático y formato** | PHPStan / PHP-CS-Fixer | **`cargo clippy`** y **`cargo fmt`** (integrados) |
| **Depuración paso a paso** | Xdebug | **CodeLLDB** (VS Code) / depurador nativo (RustRover) |
| **Pruebas automatizadas** | PHPUnit / Pest | **`cargo test`** (integrado) |
| **Documentación de API** | PHPDoc | **`///` doc-comments + `cargo doc`** (integrado) |
| **Asincronía y HTTP prod.** | PHP-FPM / Swoole | **Tokio** + frameworks (Laravel for Rust, Axum, Actix Web) |

### Comparativa rápida de lenguajes de servidor (`CE1e`)

| Lenguaje | Tipado | Ejecución | Puntos fuertes | Uso típico en *backend* |
| :--- | :--- | :--- | :--- | :--- |
| **Rust** | Estático fuerte + *ownership* | Nativo (sin GC) | Seguridad de memoria en compilación, rendimiento extremo, concurrencia sin *data races*. | APIs de alta concurrencia, microservicios, CLIs, infraestructura web y sistemas críticos. |
| **Go** | Estático | Nativo (GC ligero) | Simplicidad y *goroutines*; compilación muy rápida. | Servicios cloud, proxies, herramientas DevOps. |
| **TypeScript / Node.js** | Estático opcional (JS en ejecución) | V8 (*event loop*) | Un mismo lenguaje en cliente y servidor; ecosistema npm inmenso. | BFFs, aplicaciones tiempo real, SSR con metaframeworks. |
| **Java / C#** | Estático | JVM / CLR (GC) | Ecosistemas empresariales maduros (Spring Boot, ASP.NET Core). | Banca, grandes sistemas corporativos y ERPs. |
| **PHP** | Dinámico con tipos graduales | Intérprete + OPcache | Despliegue sencillo y gran madurez web (Laravel, Symfony). | CMS, comercio electrónico y aplicaciones SSR clásicas. |
| **Python** | Dinámico con *type hints* | Intérprete | Sintaxis muy legible y liderazgo en IA/ciencia de datos (Django, FastAPI). | APIs rápidas de desarrollar y servicios de datos/ML. |

---

## 8. Instalación y puesta en marcha con `rustup`

La herramienta oficial para instalar y actualizar el *toolchain* de Rust es **`rustup`**. Permite gestionar varias versiones del compilador (`stable`, `beta`, `nightly`), componentes (`rustfmt`, `clippy`, `rust-analyzer`) y objetivos de compilación.

```bash
# Linux / macOS / WSL2 (Ubuntu recomendado en Windows)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Verificar versiones del curso
rustc --version   # rustc 1.100.1 (...)
cargo --version   # cargo 1.100.1 (...)

# Asegurar componentes de calidad y autocompletado
rustup component add rustfmt clippy rust-analyzer
```

!!! warning "En Windows utiliza WSL2"
    Aunque Rust funciona de forma nativa en Windows, para trabajar en clase con Docker, `cmake`, enlaces nativos y **Laravel for Rust v0.4** (`aws-lc-sys`), es mucho más estable compilar dentro de **WSL2 (Ubuntu)** o directamente en el **contenedor Docker** del curso.

---

## 9. IDE: RustRover (IDE de aula) frente a VS Code (`rust-analyzer` + CodeLLDB)

!!! info "IDE principal del módulo: JetBrains RustRover"
    En clase utilizaremos **JetBrains RustRover** (gratuito para alumnado con licencia educativa o uso no comercial) para conocer un IDE profesional alternativo a VS Code con depurador LLDB, gestor de Cargo, SQL y refactorizaciones de macros integrados de serie. **VS Code** (`rust-analyzer` + `CodeLLDB`) permanece como alternativa ligera y de código abierto.

| Criterio | **RustRover** (JetBrains · IDE de aula) | **VS Code** (`rust-analyzer` + CodeLLDB · alternativa) |
| :--- | :--- | :--- |
| **Licencia** | Gratis para uso no comercial y estudiantil (licencia JetBrains educativa). | 100 % código abierto y gratuito. |
| **Configuración inicial** | Todo integrado (depurador, tests, Cargo, Docker, refactorizaciones). | Requiere instalar 3 extensiones: `rust-lang.rust-analyzer`, `vadimcn.vscode-lldb` y `tamasfe.even-better-toml`. |
| **Consumo de RAM** | Mayor (IDE completo de la familia IntelliJ). | Ligero y rápido de abrir incluso en equipos modestos de aula. |
| **Depuración paso a paso** | Excelente de fábrica (puntos de ruptura, inspección de `Vec`/`HashMap`/`Enum`). | Muy buena mediante **CodeLLDB** con un `launch.json` básico. |
| **Contenedores (*Dev Containers*)** | Soporte bueno mediante integración Docker. | Soporte excelente con la extensión *Dev Containers*. |
| **Recomendación para 2.º DAW** | Ideal si vienes de IntelliJ IDEA / PhpStorm en 1.º y 2.º DAW. | Ideal si buscas ligereza, *Dev Containers* y control directo del terminal. |

---

## 10. Entorno Docker reproducible (`rust:1.100-bookworm` + `cmake`)

Para evitar diferencias entre los sistemas operativos del aula y preparar desde el primer día tanto `netflix-rust` como el compilado futuro de **Laravel for Rust v0.4** (cuya dependencia criptográfica `aws-lc-sys` necesita `cmake` y un compilador C), utilizamos una imagen base Debian Bookworm con Rust 1.100:

```dockerfile
# Dockerfile de desarrollo para DWES (Rust 1.100 + herramientas nativas)
FROM rust:1.100-bookworm

RUN apt-get update && apt-get install -y --no-install-recommends \
        cmake \
        pkg-config \
        libssl-dev \
        libsqlite3-dev \
        clang \
        curl \
    && rm -rf /var/lib/apt/lists/*

# Componentes de calidad integrados en el contenedor
RUN rustup component add rustfmt clippy

WORKDIR /workspace
```

Archivo `compose.yaml` mínimo para trabajar con caché persistente de Cargo y **no redescargar ni recompilar crates** en cada reinicio del contenedor:

```yaml
services:
  dev:
    build: .
    working_dir: /workspace
    volumes:
      - .:/workspace
      - cargo-registry:/usr/local/cargo/registry
      - cargo-target:/cargo-target
    environment:
      CARGO_TARGET_DIR: /cargo-target
      BIND_ADDR: "0.0.0.0:8080"
    ports:
      - "8080:8080"
    command: ["cargo", "run", "-p", "netflix-rust"]

volumes:
  cargo-registry:
  cargo-target:
```

!!! tip "Por qué `BIND_ADDR=0.0.0.0:8080` en Docker"
    En `src/main.rs` de `netflix-rust`, la dirección por defecto es `127.0.0.1:8080`. Dentro de un contenedor, `127.0.0.1` solo escucha en la interfaz *loopback* interna; para acceder desde el navegador del host mediante el mapeo `8080:8080`, debemos pasar `BIND_ADDR=0.0.0.0:8080`.

---

## 11. Cargo Workspace: evitar multiplicar carpetas `target/` en el aula

En Rust, cada proyecto independiente genera su propia carpeta `target/` con artefactos compilados que puede ocupar fácilmente entre **500 MB y varios GB**. Si un alumno crea 10 ejercicios sueltos con `cargo new`, acabará multiplicando dependencias (`serde`, `chrono`, `tokio`, `argon2`) y llenando el disco del aula.

La solución estándar es agrupar los proyectos del bloque en un **Cargo Workspace** con un único `Cargo.lock` y una única carpeta `target/` compartida:

```toml
# Cargo.toml en la raíz del espacio de trabajo de prácticas
[workspace]
resolver = "3"
members = [
    "netflix-rust",
    "ud02-ejercicios",
    "ud03-ejercicios",
]
```

Además, puedes fijar una caché global de compilación en tu terminal o contenedor:

```bash
export CARGO_TARGET_DIR="$HOME/.cache/cargo-target-dwes"
cargo test -p netflix-rust
cargo run -p netflix-rust
```

| Estrategia | Carpetas `target/` | Recompilación de `serde`/`chrono` | Espacio típico en disco |
| :--- | :---: | :--- | :---: |
| Proyectos sueltos (`cargo new` × 10) | 10 independientes | Completa en cada carpeta | Muy alto (varios GB) |
| **Cargo Workspace + `CARGO_TARGET_DIR`** | **1 compartida** | **Una sola vez** para todo el workspace | Optimizado |

!!! info "Nota sobre resolver 3 en Edition 2024"
    Edition 2024 introduce `resolver = "3"` por defecto en nuevos *workspaces*, que tiene en cuenta la versión mínima de Rust (`rust-version`) al seleccionar versiones compatibles de dependencias en `crates.io`.

---

## 12. Comprobación rápida antes de pasar a UD2

Ejecuta estos comandos sobre el proyecto real `proyectos-rust/netflix-rust`:

```bash
cd proyectos-rust/netflix-rust
cargo test
cargo clippy --all-targets
cargo run
```

Abre `http://127.0.0.1:8080` en tu navegador (o usa `curl -i http://127.0.0.1:8080`) para confirmar el código de estado `HTTP/1.1 200 OK`, la cabecera `Content-Type: text/html; charset=utf-8` y el catálogo dinámico servido por el binario compilado.

---

[:lucide-arrow-left: Volver al temario](../index.md) · [Ir al Boletín UD1](../../ejercicios/ud01.md) · [Siguiente: UD2 · Fundamentos de Rust y HTTP](../ud02/index.md)
