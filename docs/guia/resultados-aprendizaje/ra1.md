---
hide:
  - navigation
---

# RA1. Selecciona las arquitecturas y tecnologías de programación web en entorno servidor, analizando sus capacidades y características propias.

| Propiedad | Valor |
| :--- | :--- |
| **Código** | `RA1` |
| **Peso en el módulo** | **2 %** |
| **Unidad didáctica asociada** | [UD1. Selección de arquitecturas web y ecosistema Rust](../../temario/ud01/index.md) |
| **Boletín de prácticas** | [Boletín UD1](../../ejercicios/ud01.md) |
| **Número de criterios** | 7 |

## Criterios de evaluación

| Código | Criterio de evaluación | Peso en el RA | Peso global en el módulo |
| :---: | :--- | :---: | :---: |
| **CE1a** | Se han caracterizado y diferenciado los modelos de ejecución de código en el servidor y en el cliente web. | 15 % | 0,30 % |
| **CE1b** | Se han reconocido las ventajas que proporciona la generación dinámica de páginas. | 15 % | 0,30 % |
| **CE1c** | Se han identificado los mecanismos de ejecución de código en los servidores web. | 15 % | 0,30 % |
| **CE1d** | Se han reconocido las funcionalidades que aportan los servidores de aplicaciones y su integración con los servidores web. | 15 % | 0,30 % |
| **CE1e** | Se han identificado y caracterizado los principales lenguajes y tecnologías relacionados con la programación web en entorno servidor. | 20 % | 0,40 % |
| **CE1f** | Se han verificado los mecanismos de integración de los lenguajes de marcas con los lenguajes de programación en entorno servidor. | 10 % | 0,20 % |
| **CE1g** | Se han reconocido y evaluado las herramientas y frameworks de programación en entorno servidor. | 10 % | 0,20 % |
| **Total** | **7 criterios de evaluación** | **100 %** | **2,00 %** |

---

## Rúbrica de evaluación (UD1 · Arquitecturas web, Docker y entorno Rust 1.100.1)

!!! info "Escala de consecución"
    Cada criterio de evaluación se valora en 5 niveles progresivos aplicados a los contenidos, prácticas del [Boletín UD1](../../ejercicios/ud01.md) y la configuración del entorno **Rust 1.100.1 (Edition 2024)**, **Cargo**, **Docker (`rust:1.100-bookworm`)** e IDE (**RustRover** o **VS Code** con `rust-analyzer`).

<div class="rubric-wrap" markdown>

| Criterio (Peso) | Nivel 1 · No iniciado / Insuficiente (0–2) | Nivel 2 · En desarrollo / Básico (3–4) | Nivel 3 · Adecuado / Suficiente (5–6) | Nivel 4 · Avanzado / Notable (7–8) | Nivel 5 · Excelente / Sobresaliente (9–10) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CE1a** *(15 %)*<br>Modelos cliente vs. servidor | No distingue qué código se ejecuta en el navegador y cuál en el servidor, o confunde HTML/JS con el binario Rust. | Reconoce de forma superficial que el servidor procesa peticiones HTTP, pero comete errores al situar validaciones, sesiones o renderizado. | Diferencia correctamente el modelo Cliente/Servidor, el flujo petición-respuesta HTTP y qué tecnologías se ejecutan en cada extremo (HTML/CSS/JS/React vs. servidor Rust). | Analiza y compara con precisión modelos **SSR, SPA, Inertia y arquitectura en 3 capas/MVC**, justificando responsabilidades de seguridad y rendimiento en cliente y servidor. | Diseña y argumenta decisiones arquitectónicas completas (SSR vs. SPA vs. arquitectura híbrida), anticipando implicaciones de SEO, seguridad, latencia y escalabilidad. |
| **CE1b** *(15 %)*<br>Generación dinámica de páginas | No comprende la diferencia entre contenido estático y contenido generado dinámicamente por el servidor. | Explica de forma genérica que las páginas dinámicas cambian su contenido, sin relacionarlo con datos de usuario o almacenes de datos. | Identifica y explica las ventajas principales de la generación dinámica (personalización, datos en tiempo real desde BD, mantenimiento centralizado) mediante ejemplos claros. | Contrasta con criterio cuándo conviene generar HTML dinámico desde el servidor Rust frente a servir recursos estáticos, relacionándolo con plantillas, peticiones HTTP y acceso a datos. | Evalúa de forma crítica costes y beneficios de la generación dinámica (caché, uso de CPU/memoria, experiencia de usuario y seguridad), proponiendo estrategias híbridas bien justificadas. |
| **CE1c** *(15 %)*<br>Mecanismos de ejecución en servidores web | Desconoce cómo un servidor web recibe una petición HTTP y ejecuta código compilado en entorno servidor. | Nombra algún servidor o proxy (Nginx, Caddy), pero no explica cómo se diferencia un intérprete tradicional frente a un **binario nativo compilado con `rustc`**. | Explica correctamente el flujo de ejecución en un servidor web Rust (compilación anticipada con `rustc`, binario HTTP autónomo con hilos o runtime **Tokio**) y verifica la respuesta en local. | Analiza el despliegue detrás de un **proxy inverso** (Nginx/Caddy) gestionando TLS, cabeceras, archivos estáticos y registros de acceso/error, diagnosticando estados HTTP (`404`, `500`, `502`). | Domina y compara modelos de ejecución (CGI/FastCGI/procesos dinámicos frente a binarios nativos asíncronos sobre Tokio), optimizando perfiles `release` y configuración de proxy en Docker. |
| **CE1d** *(15 %)*<br>Servidores de aplicaciones e integración | Confunde proxy inverso, servidor de aplicaciones compilado y SGBD, o desconoce la función de cada pieza. | Reconoce que un servicio web puede delegar peticiones a un proceso interno, pero no explica cómo cooperan en red ni cómo se gestiona la concurrencia. | Describe las funciones de un servidor de aplicaciones (gestión de conexiones, concurrencia en **Tokio**, ciclo de vida y lógica de negocio) y su integración tras un proxy inverso. | Configura e integra servicios cooperando en red mediante `docker-compose.yml` con la imagen oficial **`rust:1.100-bookworm`**, base de datos relacional (PostgreSQL/SQLite) y volúmenes persistentes. | Orquesta pilas multicontenedor limpias, reproducibles y desacopladas (proxy inverso, binario Rust *multistage*, PostgreSQL, Redis y *healthchecks*), justificando aislamiento de redes y tamaño mínimo de imagen. |
| **CE1e** *(20 %)*<br>Lenguajes y tecnologías de servidor | No identifica lenguajes de servidor relevantes ni sus características básicas. | Nombra algunos lenguajes (Rust, Go, Java, C#/.NET, Node.js, Python, PHP) sin diferenciar su modelo de ejecución, tipado ni casos de uso. | Caracteriza correctamente los principales lenguajes y *stacks* de servidor señalando fortalezas, tipado y ámbitos de aplicación, situando **Rust 1.100.1 (Edition 2024)**. | Compara con rigor técnico rendimiento, seguridad de memoria sin *garbage collector*, tipado estático, ecosistema **crates.io** y curva de aprendizaje de Rust frente a otras plataformas servidor. | Realiza análisis comparativos fundamentados para seleccionar el *stack* idóneo según requisitos del proyecto (latencia, concurrencia, mantenibilidad, despliegue y ecosistema), incluyendo madurez de herramientas beta. |
| **CE1f** *(10 %)*<br>Integración marcas + código servidor | No logra compilar ni arrancar un servidor Rust mínimo que devuelva HTML al navegador. | Consigue servir un texto estático tras ayuda, pero comete errores de cabeceras `Content-Type`, codificación UTF-8 o rutas HTTP. | Verifica correctamente la integración entre el código Rust y la salida HTML5 generada en el entorno Docker `rust:1.100-bookworm`, comprobando que el cliente recibe únicamente marcado procesado. | Inspecciona mediante DevTools, Postman o `curl` las cabeceras HTTP (`Content-Type: text/html; charset=utf-8`), los códigos de estado y el HTML resultante sin exponer detalles internos del servidor. | Valida y depura la integración completa controlando variables de entorno (`.env`, `BIND_ADDR`, `RUST_LOG`), garantizando salida HTML válida, codificación UTF-8 y configuración limpia de desarrollo vs. producción. |
| **CE1g** *(10 %)*<br>Herramientas y frameworks de servidor | No instala ni configura el entorno (`rustup`, Cargo, Docker o IDE) ni logra compilar el proyecto base. | Instala parcialmente la *toolchain* con incidencias frecuentes en `rustup`, Docker o `rust-analyzer` sin saber resolverlas. | Configura y utiliza adecuadamente **`rustup`**, **Cargo** (`Cargo.toml`, `Cargo.lock`), **`cargo clippy`**, **`cargo fmt`** (`rustfmt`), Docker y **RustRover** o **VS Code** con **`rust-analyzer`**. | Aprovecha de forma autónoma el flujo profesional completo: compilación y caché de dependencias en Docker (`rust:1.100-bookworm`), advertencias estrictas de **Clippy**, formato con **rustfmt** y visión panorámica de **Tokio** y **Laravel for Rust v0.4.0 (beta)**. | Evalúa críticamente herramientas del ecosistema (RustRover vs. VS Code + `rust-analyzer`, Cargo, Clippy, `rustfmt`, Tokio, Laravel for Rust v0.4 frente a otros frameworks Rust), automatiza un entorno 100 % reproducible y documenta su arranque. |

</div>

---

[:lucide-arrow-left: Volver a resultados de aprendizaje](index.md) · [Guía didáctica](../index.md#resultados-de-aprendizaje)
