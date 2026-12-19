# Vídeos explicativos recomendados

Selección de canales y listas en vídeo para reforzar los conceptos más exigentes de **Rust**, **concurrencia asíncrona** y **arquitectura backend**.

## Fundamentos de Rust y Ownership (UD1–UD4)

- **Let's Get Rusty** — Serie paso a paso recorriendo capítulo a capítulo *The Rust Programming Language* (ideal para repasar *ownership*, *borrowing*, `Option`/`Result` y *traits*).
- **No Boilerplate** — Explicaciones visuales muy condensadas sobre por qué Rust elimina *null*, excepciones y carreras de datos mediante el sistema de tipos.
- **Jon Gjengset (*Crust of Rust*)** — Sesiones profundas (recomendadas para ampliación en UD4–UD5) sobre *lifetimes*, iteradores, punteros inteligentes (`Arc`/`RwLock`) y *dispatch* estático vs dinámico.

## Asincronía, Tokio y servicios web (UD5–UD8)

- **Tokio & `async/await` en Rust** — Comparativa práctica entre hilos del sistema operativo y tareas cooperativas sobre el planificador *work-stealing* de Tokio.
- **Serde, HTTP y APIs tipadas** — Serialización/deserialización segura, códigos HTTP semánticos, autenticación *stateless* con *Bearer tokens* y pruebas de integración.

## Arquitectura empresarial y System Design (UD9)

- **ByteByteGo** — Animaciones concisas sobre los 20 pilares de diseño de sistemas trabajados en UD9 (DNS, CDN, balanceo de carga, caché, *rate limiting*, *sharding*, *consistent hashing*, CAP, colas y *circuit breakers*).
- **Arquitectura Hexagonal y DDD en Rust** — Desacoplamiento mediante *traits* como puertos, *Value Objects* tipados y pruebas unitarias sin infraestructura.
