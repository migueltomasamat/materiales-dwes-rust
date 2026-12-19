---
hide:
  - navigation
---

# RA7. Desarrolla servicios web reutilizables y accesibles mediante protocolos web, verificando su funcionamiento.

| Propiedad | Valor |
| :--- | :--- |
| **Código** | `RA7` |
| **Peso en el módulo** | **15 %** |
| **Unidad didáctica asociada** | [UD8. Servicios web, APIs REST, Bearer Guards y consumo HTTP](../../temario/ud08/index.md) |
| **Boletín de prácticas** | [Boletín UD8](../../ejercicios/ud08.md) |
| **Número de criterios** | 8 |

## Criterios de evaluación

| Código | Criterio de evaluación | Peso en el RA | Peso global en el módulo |
| :---: | :--- | :---: | :---: |
| **CE7a** | Se han reconocido las características propias y el ámbito de aplicación de los servicios web. | 5 % | 0,75 % |
| **CE7b** | Se han reconocido las ventajas de utilizar servicios web para proporcionar acceso a funcionalidades incorporadas a la lógica de negocio de una aplicación. | 5 % | 0,75 % |
| **CE7c** | Se han identificado las tecnologías y los protocolos implicados en el consumo de servicios web. | 10 % | 1,50 % |
| **CE7d** | Se han utilizado los estándares y arquitecturas más difundidos e implicados en el desarrollo de servicios web. | 25 % | 3,75 % |
| **CE7e** | Se ha programado un servicio web. | 15 % | 2,25 % |
| **CE7f** | Se ha verificado el funcionamiento del servicio web. | 20 % | 3,00 % |
| **CE7g** | Se ha consumido el servicio web. | 15 % | 2,25 % |
| **CE7h** | Se ha documentado un servicio web. | 5 % | 0,75 % |
| **Total** | **8 criterios de evaluación** | **100 %** | **15,00 %** |

---

## Rúbrica de evaluación (UD8 · API REST, `RequestGuard`, `laravel::http::client` y `#[laravel::test]` en `inmobiliaria-laravel-rust`)

!!! info "Escala de consecución"
    Rúbrica alineada con los contenidos de [UD8](../../temario/ud08/index.md), los ejercicios prácticos del [Boletín UD8](../../ejercicios/ud08.md) y la API RESTful de **DAWmobiliaria (`inmobiliaria-laravel-rust`)** sobre **Laravel for Rust v0.4.0 (beta)**.

<div class="rubric-wrap" markdown>

| Criterio (Peso) | Nivel 1 · No iniciado / Insuficiente (0–2) | Nivel 2 · En desarrollo / Básico (3–4) | Nivel 3 · Adecuado / Suficiente (5–6) | Nivel 4 · Avanzado / Notable (7–8) | Nivel 5 · Excelente / Sobresaliente (9–10) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CE7a** *(5 %)*<br>Características y ámbito de los servicios web | No distingue una API web de una aplicación web tradicional que devuelve HTML ni reconoce su carácter interoperable. | Describe de forma vaga que una API intercambia datos, pero confunde autenticación *stateless* con sesiones de navegador o desconoce sus ámbitos de uso. | Reconoce y explica las propiedades clave de los servicios web (**interoperabilidad**, diseño ***stateless***, desacople cliente/servidor, intercambio JSON/XML) y su ámbito (apps móviles, SPA/Inertia, integraciones). | Contrasta con precisión casos reales de servicios web (APIs públicas como el Catastro o servicios meteorológicos frente a APIs privadas de negocio) identificando contrato, versionado y seguridad. | Evalúa de forma crítica el papel de las APIs en arquitecturas modernas (multiplataforma, B2B, microservicios), anticipando implicaciones de latencia, evolución de contratos y compatibilidad hacia atrás. |
| **CE7b** *(5 %)*<br>Ventajas de exponer la lógica de negocio | No identifica por qué conviene exponer la lógica de negocio mediante servicios web en lugar de permitir acceso directo a la BD. | Menciona la reutilización de forma genérica sin vincularla con validación centralizada, autorización ni independencia de clientes. | Explica las ventajas de centralizar reglas de negocio, validaciones (`Valid<CrearInmueble>`), políticas (`InmueblePolicy`) y sincronizaciones externas (Catastro) detrás de una API reutilizable. | Argumenta cómo una única API en **Laravel for Rust v0.4** sirve simultáneamente a la interfaz web Inertia/React, clientes móviles e integraciones externas con una única fuente de verdad. | Propone estrategias de diseño reutilizables con contratos desacoplados del esquema físico de BD, serialización explícita (`Json<T>`), autorización homogénea y encolado asíncrono de efectos secundarios. |
| **CE7c** *(10 %)*<br>Tecnologías y protocolos de consumo | Desconoce la estructura de peticiones/respuestas HTTP (`Accept`, `Content-Type`, `Authorization`) o cómo probar una API. | Realiza alguna petición `GET` simple, pero omite cabeceras clave, desconoce **CORS** o confunde los códigos de estado HTTP. | Identifica y usa correctamente HTTP/HTTPS, JSON, verbos estándar, cabeceras (`Accept`, `Content-Type`, `Authorization: Bearer`) y clientes HTTP (**Postman**, **Bruno**, **Insomnia** o `curl`). | Configura variables en clientes HTTP, ajusta **CORS** en `src/config/cors.rs` para consumos *cross-origin* desde navegadores y distingue con exactitud `401` vs. `403` vs. `422` vs. `429`. | Domina el protocolo completo de consumo: negociación de contenido, CORS seguro por lista blanca de orígenes, *timeouts*, reintentos y manejo robusto de errores de red tanto en cliente como en servidor. |
| **CE7d** *(25 %)*<br>Estándares y arquitecturas (REST, GraphQL, SOAP) | No distingue REST, GraphQL ni SOAP, o diseña endpoints arbitrarios con verbos en las URLs y respuestas `200 OK` para errores. | Aplica REST de forma parcial, exponiendo campos sensibles sin `#[serde(skip)]` y usando códigos de estado incoherentes. | Compara correctamente **REST**, **GraphQL** y **SOAP** (XML/WSDL) y aplica principios **RESTful** en **`src/routes/api.rs`** (verbos `GET/POST/DELETE`, respuestas **`Json<T>`**, códigos `200/201/204/401/403/404/422/429`). | Protege datos sensibles con **`#[serde(skip)]`** (`password`, `remember_token`, `api_token`), aplica **`Throttle::per_minute(60)`** y autenticación *stateless* con **`RequestGuard`** (`Authenticate::via::<ApiTokens>()`). | Diseña contratos RESTful impecables: filtrado por *query params*, serialización estricta sin fuga de secretos, hash **SHA-256** de tokens Bearer, *rate limiting* y códigos HTTP semánticamente exactos. |
| **CE7e** *(15 %)*<br>Programación del servicio web | No logra implementar endpoints funcionales en `src/routes/api.rs` o la API falla con errores `500` al consultar o mutar recursos. | Programa endpoints básicos de lectura, pero falla al integrar validación `Valid<T>`, políticas de autorización o protección mediante `RequestGuard`. | Programa la API RESTful de **`inmobiliaria-laravel-rust`** (`GET /api/version`, `GET /api/inmuebles`, `GET /api/inmuebles/{inmueble}`, `POST /api/inmuebles`, `DELETE /api/inmuebles/{inmueble}`) con **`Throttle`** y **`ApiTokens`**. | Integra `Valid<CrearInmueble>` (`422`), `InmueblePolicy` (`403` en borrado ajeno y bypass de `admin`), *eager loading* `.with(...)`, validación adicional con `ReferenciaCatastral` y despacho del job `SincronizarCatastro`. | Entrega una API completa, limpia y segura en **Laravel for Rust v0.4**: handlers finos, `Json<T>` + `#[serde(skip)]`, guard *stateless* `ApiTokens` con SHA-256, `Throttle`, cero N+1 y cola asíncrona integrada. |
| **CE7f** *(20 %)*<br>Verificación del servicio web | No verifica los endpoints ni prueba casos de error; asume que la API funciona sin evidencias reproducibles. | Realiza pruebas manuales aisladas del *camino feliz* sin comprobar autenticación Bearer, permisos `403` ni errores `422`. | Verifica todos los endpoints mediante **Postman/Bruno/`curl`** (variables de entorno para URL base y token) y pruebas básicas en **`#[laravel::test]`** cubriendo casos de éxito y error (`200`, `201`, `401`, `404`, `422`). | Automatiza pruebas completas en **`tests/inmuebles_api.rs`** con **`#[laravel::test]`**: `.acting_as()`, `.token()`, `.assert_created()`, `.assert_unprocessable()`, `.assert_invalid()`, `.assert_forbidden()`, `.assert_no_content()`, **`client::fake()`** y **`queue::fake()`**. | Combina colecciones reproducibles con una suite `#[laravel::test]` exhaustiva y 100 % determinista (sin depender de Internet gracias a `client::fake()` y `queue::fake()`), verificando cada contrato y código de estado. |
| **CE7g** *(15 %)*<br>Consumo del servicio web | No consigue consumir ni la API propia ni un servicio externo desde Rust o JavaScript. | Realiza una petición `GET` básica, pero falla al enviar `Authorization: Bearer`, deserializar JSON o controlar errores HTTP. | Consume servicios externos desde el servidor con **`laravel::http::client`** (`client::get(&url).timeout(5.seconds()).await?`) y/o desde cliente JavaScript con **`fetch` + `async/await`**, procesando la respuesta JSON. | Implementa consumo completo (autenticación Bearer, listado filtrado y alta `POST` en frontend `fetch`), gestionando **CORS**, *timeouts* en `laravel::http::client` y errores `401`/`422`/`5xx` en interfaz de usuario. | Construye integraciones desacopladas y resilientes (`SincronizarCatastro` con `client::get` probado vía `client::fake()`, configuración externa en `src/config/services.rs` y cliente `fetch` limpio con estados de carga y error). |
| **CE7h** *(5 %)*<br>Documentación del servicio web | No documenta las funciones/handlers ni el contrato de endpoints, obligando a inspeccionar el código fuente para consumir la API. | Añade comentarios mínimos o una lista informal de URLs sin parámetros, cabeceras de autenticación ni códigos de respuesta. | Documenta handlers, structs de entrada/salida y guards con **`///` (`cargo doc`)** y exporta una colección documentada de **Postman/Bruno** o especificación **OpenAPI**. | Entrega especificación **OpenAPI** sincronizada con los endpoints (`Bearer`, esquemas de `CrearInmueble`/`Inmueble`, códigos `200/201/204/401/403/404/422/429`) junto a **`cargo doc`** sin avisos. | Proporciona documentación lista para integración por terceros: **`cargo doc`** completo, OpenAPI/colección Postman exportada con ejemplos reales de éxito y error, y guía rápida de autenticación con tokens Bearer. |

</div>

---

[:lucide-arrow-left: Volver a resultados de aprendizaje](index.md) · [Guía didáctica](../index.md#resultados-de-aprendizaje)
