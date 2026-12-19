---
hide:
  - navigation
---

# RA4. Desarrolla aplicaciones web embebidas en lenguajes de marcas analizando e incorporando funcionalidades según especificaciones.

| Propiedad | Valor |
| :--- | :--- |
| **Código** | `RA4` |
| **Peso en el módulo** | **15 %** |
| **Unidad didáctica asociada** | [UD5. Estado, sesiones, Argon2id, tests y Tokio (`async`)](../../temario/ud05/index.md) |
| **Boletín de prácticas** | [Boletín UD5](../../ejercicios/ud05.md) |
| **Número de criterios** | 6 |

## Criterios de evaluación

| Código | Criterio de evaluación | Peso en el RA | Peso global en el módulo |
| :---: | :--- | :---: | :---: |
| **CE4a** | Se han identificado los mecanismos disponibles para el mantenimiento de la información que concierne a un cliente web concreto y se han señalado sus ventajas. | 10 % | 1,50 % |
| **CE4b** | Se han utilizado mecanismos para mantener el estado de las aplicaciones web. | 20 % | 3,00 % |
| **CE4c** | Se han utilizado mecanismos para almacenar información en el cliente web y para recuperar su contenido. | 15 % | 2,25 % |
| **CE4d** | Se han identificado y caracterizado los mecanismos disponibles para la autentificación de usuarios. | 15 % | 2,25 % |
| **CE4e** | Se han escrito aplicaciones que integren mecanismos de autentificación de usuarios. | 30 % | 4,50 % |
| **CE4f** | Se han utilizado herramientas y entornos para facilitar la programación, prueba y depuración del código. | 10 % | 1,50 % |
| **Total** | **6 criterios de evaluación** | **100 %** | **15,00 %** |

---

## Rúbrica de evaluación (UD5 · Cookies, sesiones concurrentes, Argon2id, tests y puente Tokio en `netflix-rust`)

!!! info "Escala de consecución"
    Rúbrica alineada con los contenidos de [UD5](../../temario/ud05/index.md), los ejercicios prácticos del [Boletín UD5](../../ejercicios/ud05.md) y la implementación de sesiones concurrentes, autenticación Argon2id, roles, pruebas, depuración y puente hacia `async/await` + **Tokio** en **`netflix-rust`**.

<div class="rubric-wrap" markdown>

| Criterio (Peso) | Nivel 1 · No iniciado / Insuficiente (0–2) | Nivel 2 · En desarrollo / Básico (3–4) | Nivel 3 · Adecuado / Suficiente (5–6) | Nivel 4 · Avanzado / Notable (7–8) | Nivel 5 · Excelente / Sobresaliente (9–10) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CE4a** *(10 %)*<br>Mecanismos de mantenimiento de estado | Desconoce por qué HTTP es sin estado (*stateless*) y confunde cookies con sesiones almacenadas en servidor. | Enumera cookies y sesiones de forma superficial, sin indicar dónde reside cada dato ni sus implicaciones de seguridad. | Explica con claridad el funcionamiento de **cookies** (cliente) frente a **sesiones en servidor** (identificador opaco `DWES_SID` + mapa concurrente), detallando ventajas, límites y casos de uso. | Compara con precisión cookies, sesiones en memoria (`Arc<RwLock<...>>`), almacenamiento web y tokens *stateless*, justificando qué datos permanecen siempre en el servidor (identidad, rol) y cuáles en cliente (preferencias no sensibles). | Analiza riesgos asociados al estado (*session hijacking*, *session fixation*, robo XSS de cookies, carreras de datos entre hilos) y justifica defensas concretas (`HttpOnly`, `Secure`, `SameSite`, entropía CSPRNG y rotación de ID). |
| **CE4b** *(20 %)*<br>Mantenimiento de estado concurrente en servidor | No logra crear, consultar ni cerrar sesiones entre peticiones, o provoca bloqueos mutuos (*deadlocks*) y condiciones de carrera. | Guarda sesiones sin sincronización segura o sin controlar caducidad, cierre real ni acceso concurrente desde múltiples hilos HTTP. | Gestiona el ciclo completo de sesiones en **`netflix-rust`** con estado compartido concurrente **`Arc<RwLock<...>>`** (`GestorSesiones` / `AlmacenMemoria`): creación con token aleatorio (`OsRng`), lectura, expiración y cierre (`cerrar_sesion`). | Implementa mensajes ***flash*** de un solo uso (`consumir_flash`), caducidad temporal con `chrono::Duration`, liberación temprana del *guard* de lectura antes de operaciones costosas y rotación de identificador al autenticar. | Diseña un gestor de sesiones concurrente robusto, encapsulado y sin riesgo de *deadlock* (separando lectura/escritura bajo `RwLock`, limpieza de sesiones caducadas y cero fugas de estado entre usuarios) preparando el paso a almacenes externos. |
| **CE4c** *(15 %)*<br>Almacenamiento y recuperación en cliente (cookies) | No consigue enviar ni parsear cabeceras `Set-Cookie` / `Cookie`, o almacena datos sensibles o roles en texto plano en el cliente. | Envía cookies simples sin `Path`, `Max-Age` ni borrado real al cerrar sesión, o falla al leer varias cookies separadas por `;`. | Emite, lee, actualiza y expira cookies correctamente (`Set-Cookie`, `Max-Age=0` al cerrar sesión) con los atributos **`HttpOnly`** y **`SameSite=Lax`**, aplicándolas al ID de sesión opaco y preferencias no sensibles. | Configura cookies con buenas prácticas (`HttpOnly`, `SameSite=Lax`, `Path=/`, criterio para `Secure` en HTTPS) y valida/sanea siempre cualquier valor leído de la cabecera `Cookie` como entrada no confiable. | Aplica políticas integrales de cookies seguras: solo identificadores opacos de alta entropía (32 bytes en `OsRng`), atributos defensivos completos, caducidad coherente y degradación controlada si el navegador bloquea cookies. |
| **CE4d** *(15 %)*<br>Caracterización de mecanismos de autenticación | Confunde autenticación (*quién eres*) con autorización (*qué puedes hacer*) y propone guardar contraseñas en texto plano o con MD5/SHA-1/SHA-256 rápido. | Reconoce el flujo de usuario y contraseña, pero desconoce por qué son imprescindibles la sal aleatoria (*salt*) y los algoritmos lentos resistentes a GPU. | Diferencia autenticación y autorización, explica el registro/login seguro y justifica el uso de **Argon2id** (`argon2` + `SaltString` con `OsRng`) frente a *hashes* rápidos inseguros. | Caracteriza múltiples mecanismos (sesiones con cookie, tokens *Bearer*, OAuth2, 2FA) y detalla medidas frente a fuerza bruta, enumeración de usuarios y fijación de sesión. | Evalúa de forma crítica la arquitectura completa de identidad (parámetros de memoria/coste de Argon2id, formato PHC, verificación en tiempo constante, roles/permisos y trazabilidad de intentos fallidos). |
| **CE4e** *(30 %)*<br>Integración de autenticación, Argon2id y roles | La aplicación no autentica usuarios, permite acceder a rutas protegidas sin login o almacena contraseñas sin cifrar. | Implementa un login básico con fallos graves (bypass de rutas `POST`, sin verificación real de contraseña o sin cierre de sesión). | Integra registro, login con **`argon2`** (`hash_password` / `verificar_password`), protección de rutas privadas, cierre de sesión limpio y control de acceso por roles (**`Rol::Admin` vs `Rol::Suscriptor`**, respuesta **`403`**). | Garantiza mensajes de error genéricos (`CredencialesInvalidas`) sin filtrar si el email existe, aplica `HttpOnly` + `SameSite=Lax` + redirección a `/login`, y registra intentos fallidos con `tracing::warn!` sin volcar contraseñas. | Entrega un flujo de autenticación y autorización de calidad profesional: protección uniforme en todas las acciones, respuestas exactas (`303`, `401`, `403`), sesiones concurrentes seguras y pruebas automáticas de todos los escenarios en `tests/catalogo_tests.rs`. |
| **CE4f** *(10 %)*<br>Depuración, tests, calidad y puente Tokio (`async`) | No utiliza depurador, pruebas automatizadas ni análisis estático; tampoco comprende el salto del modelo síncrono al asíncrono. | Ejecuta alguna comprobación manual puntual, pero no mantiene tests con `cargo test`, omite `cargo clippy` o no estructura trazas con `tracing`. | Configura y utiliza **`rust-analyzer` + CodeLLDB** (depuración paso a paso), **`cargo test`** (unitarias y de integración), **`cargo clippy`**, logs con **`tracing`** y comprende los conceptos base de **`async/await`**, **`Future`** y **Tokio**. | Aplica el ciclo **TDD** en **`netflix-rust`** (catálogo, Argon2id, roles `403` y `escapar_html`), usa breakpoints con CodeLLDB, filtra trazas estructuradas con `EnvFilter` y explica cómo un runtime **Tokio** reemplaza `thread::spawn` por tareas ligeras. | Mantiene una suite automatizada rápida y exhaustiva (`cargo test` + `cargo clippy` sin avisos), trazabilidad estructurada sin datos sensibles y domina el puente conceptual/práctico hacia servidores **`async/await`** sobre **Tokio** para afrontar Laravel for Rust. |

</div>

---

[:lucide-arrow-left: Volver a resultados de aprendizaje](index.md) · [Guía didáctica](../index.md#resultados-de-aprendizaje)
