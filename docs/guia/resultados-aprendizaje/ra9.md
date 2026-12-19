---
hide:
  - navigation
---

# RA9. Desarrolla aplicaciones web híbridas seleccionando y utilizando tecnologías, frameworks servidor y repositorios heterogéneos de información.

| Propiedad | Valor |
| :--- | :--- |
| **Código** | `RA9` |
| **Peso en el módulo** | **10 %** |
| **Unidad didáctica asociada** | [UD9. Arquitectura empresarial, System Design, Workflows y BI](../../temario/ud09/index.md) |
| **Boletín de prácticas** | [Boletín UD9](../../ejercicios/ud09.md) |
| **Número de criterios** | 8 |

## Criterios de evaluación

| Código | Criterio de evaluación | Peso en el RA | Peso global en el módulo |
| :---: | :--- | :---: | :---: |
| **CE9a** | Se han reconocido las ventajas que proporciona la reutilización de código y el aprovechamiento de información ya existente. | 5 % | 0,50 % |
| **CE9b** | Se han identificado tecnologías y frameworks aplicables en la creación de aplicaciones web híbridas. | 5 % | 0,50 % |
| **CE9c** | Se ha creado una aplicación web que recupere y procese repositorios de información ya existentes. | 20 % | 2,00 % |
| **CE9d** | Se han creado repositorios específicos a partir de información existente en almacenes de información. | 15 % | 1,50 % |
| **CE9e** | Se han utilizado librerías de código y frameworks para incorporar funcionalidades específicas a una aplicación web. | 15 % | 1,50 % |
| **CE9f** | Se han programado servicios y aplicaciones web utilizando como base información y código generados por terceros. | 20 % | 2,00 % |
| **CE9g** | Se han analizado y utilizado librerías de código relacionadas con Big Data e inteligencia de negocios, para incorporar análisis e inteligencia de datos proveniente de repositorios. | 15 % | 1,50 % |
| **CE9h** | Se han probado, depurado y documentado las aplicaciones generadas. | 5 % | 0,50 % |
| **Total** | **8 criterios de evaluación** | **100 %** | **10,00 %** |

---

## Rúbrica de evaluación (UD9 · Arquitectura Hexagonal, System Design, `#[workflow]`, BI SQL y CI/CD en `inmobiliaria-laravel-rust`)

!!! info "Escala de consecución"
    Rúbrica alineada con los contenidos de [UD9](../../temario/ud09/index.md), los retos empresariales del [Boletín UD9](../../ejercicios/ud09.md) y la evolución a grado de producción de **DAWmobiliaria (`inmobiliaria-laravel-rust`)** sobre **Rust 1.100.1 + Laravel for Rust v0.4.0 (beta)**.

<div class="rubric-wrap" markdown>

| Criterio (Peso) | Nivel 1 · No iniciado / Insuficiente (0–2) | Nivel 2 · En desarrollo / Básico (3–4) | Nivel 3 · Adecuado / Suficiente (5–6) | Nivel 4 · Avanzado / Notable (7–8) | Nivel 5 · Excelente / Sobresaliente (9–10) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CE9a** *(5 %)*<br>Reutilización, SOLID, Hexagonal y DDD | Duplica lógica de negocio entre handlers web, API y jobs sin aplicar reutilización ni justificar decisiones de diseño. | Reconoce teóricamente los principios SOLID, pero mantiene las reglas de negocio acopladas a HTTP y a los modelos de BD. | Aplica principios **SOLID**, reutiliza funciones y tipos compartidos de **`src/domain/mod.rs`** (*Value Object* **`ReferenciaCatastral`**, `precio_por_metro_cuadrado`, `ErrorDominio`) y documenta decisiones en un **ADR**. | Diseña módulos desacoplados con **Arquitectura Hexagonal** y **DDD táctico** (dominio puro sin acoplar a BD/HTTP, **puertos `trait`** y **adaptadores** intercambiables para HTTP/SQL/cola), evitando duplicación entre canales. | Documenta decisiones arquitectónicas rigurosas (**ADRs** comparando **monolito modular vs. microservicios**) y verifica el aislamiento del dominio mediante pruebas automáticas y fronteras estrictas entre crates o módulos. |
| **CE9b** *(5 %)*<br>System Design (20 conceptos) y apps híbridas | Desconoce qué piezas arquitectónicas intervienen al escalar una aplicación web en producción. | Nombra alguna pieza suelta (caché, cola, Docker) sin comprender cómo se relaciona con el resto del sistema. | Identifica y conecta los fundamentos de **System Design**: **DNS**, **Load Balancer**, **CDN**, **Caché** (Redis), **Rate Limiting** (`Throttle`), **escalado *stateless***, **SQL vs. NoSQL**, **índices** y **ACID**. | Domina los 20 conceptos aplicándolos a DAWmobiliaria: además de los anteriores, **replicación**, ***sharding***, **hashing consistente**, **Teorema CAP** (CP vs. AP), **consistencia eventual**, **consenso** y **monolito modular vs. microservicios**. | Integra el mapa completo de **System Design** (**colas** + **durable `#[workflow]`**, **idempotencia**, **Circuit Breaker** y **observabilidad** con `tracing`/OpenTelemetry/`/up`), dimensionando soluciones proporcionadas sin sobreingeniería prematura. |
| **CE9c** *(20 %)*<br>Recuperación y procesamiento de repositorios existentes | No consigue recuperar ni procesar información procedente de almacenes propios o APIs externas. | Consulta un origen externo de forma síncrona y frágil, bloqueando la petición HTTP ante *timeouts* o caídas remotas. | Recupera y procesa datos desde repositorios existentes (BD relacional de DAWmobiliaria + servicio externo del Catastro) integrándolos funcionalmente mediante `laravel::http::client`. | Desacopla la integración con **adaptadores** detrás de puertos `trait`, **colas asíncronas** (`#[job] SincronizarCatastro` con *timeout*) y procesamiento SQL analítico sobre datos heterogéneos. | Orquesta flujos multietapa tolerantes a fallos mediante **durable `#[workflow]`** (**`PublicarInmueble`** con pasos persistidos **`run.step(...)`**), *timeouts* estrictos, **Circuit Breaker** y trazabilidad de extremo a extremo. |
| **CE9d** *(15 %)*<br>Repositorios derivados, índices y caché | No crea almacenes derivados, índices ni caché; ejecuta consultas pesadas sin optimizar directamente sobre tablas OLTP. | Añade una caché puntual sin política de invalidación o un índice sin comprobar su impacto real en el plan de ejecución. | Crea repositorios específicos derivados: **caché Redis** (*Cache-Aside* con invalidación) y/o **índices compuestos** en migraciones junto a vistas materializadas para lecturas agregadas. | Combina optimización transaccional (**índices verificados con `EXPLAIN ANALYZE`** y **transacciones ACID**) con separación **OLTP / Read Model** (caché Redis y refresco periódico con `#[schedule::tasks]`). | Diseña una estrategia políglota completa y medida (PostgreSQL optimizado con `EXPLAIN ANALYZE`, Redis con invalidación coherente y *Read Models* / vistas materializadas), cuantificando mejoras de latencia y considerando replicación/*sharding*. |
| **CE9e** *(15 %)*<br>Librerías y capacidades empresariales del stack | No incorpora mecanismos avanzados de Rust ni de Laravel for Rust para seguridad, resiliencia o observabilidad. | Configura alguna utilidad o crate parcialmente sin integrarlo de forma efectiva en el flujo de la aplicación. | Incorpora funcionalidades clave de **Laravel for Rust v0.4** y el ecosistema Rust: **`Throttle::per_minute`**, feature **`redis`**, **colas `#[job]`**, **durable `#[workflow]`**, **`db::transaction`** y **`tracing`**. | Integra **idempotencia** en operaciones críticas y pasos de *workflow*, **Circuit Breaker** para dependencias externas, **health check `/up`** y métricas preparadas para **OpenTelemetry**. | Aprovecha de forma idiomática, auditable y sin dependencias superfluas el stack completo de Rust 1.100 + Laravel for Rust v0.4, logrando binarios seguros, eficientes y listos para producción. |
| **CE9f** *(20 %)*<br>Servicios resilientes basados en terceros | No protege llamadas a servicios de terceros ni controla fallos, reintentos o duplicados. | Integra una API o librería externa de forma acoplada, sin *timeouts*, sin *fallback*, sin `Throttle` ni control de **idempotencia**. | Programa servicios que combinan datos y librerías de terceros (Catastro, Redis, Chart.js/Apache ECharts) con validación, control de errores y protección frente a abuso (`Throttle::per_minute`). | Implementa servicios resilientes: **Circuit Breaker** (`CLOSED` → `OPEN` → `HALF-OPEN`) con *fallback* en cola, **idempotencia** (`Idempotency-Key` / `run.step` en **`#[workflow]`**) y consistencia **ACID** frente a concurrencia. | Entrega flujos críticos verificados ante fallos simulados (`client::fake()` devolviendo errores `503`), reintentos duplicados y caídas de proceso a mitad de *workflow*, garantizando cero duplicados y degradación elegante. |
| **CE9g** *(15 %)*<br>Inteligencia de negocio (BI) con SQL analítico | No realiza análisis agregado de los datos ni expone indicadores de negocio sobre el repositorio inmobiliario. | Calcula únicamente medias o conteos en memoria Rust iterando toda la tabla sin aprovechar el motor SQL analítico. | Implementa consultas analíticas SQL con **CTE** (`WITH metricas AS (...)`) y función de ventana **`RANK() OVER (ORDER BY precio_m2_medio DESC)`** (`ResumenCiudadBi`), exponiendo **`/api/bi/mercado`**. | Integra los indicadores BI (total de inmuebles, precio medio, precio medio/m² y ranking por ciudad/provincia) en un **cuadro de mando visual** (**Chart.js / Apache ECharts**) con exportación a CSV/JSON. | Diseña una solución BI eficiente y extensible (repositorio analítico separado de OLTP, `db::query!` tipado con `#[derive(db::FromRow, Serialize)]`, manejo seguro de `NULLIF`, visualización interactiva y criterio de escalado analítico). |
| **CE9h** *(5 %)*<br>Observabilidad, OWASP Top 10 y CI/CD Cargo | No incluye observabilidad, revisión de seguridad ni pipeline automatizado de calidad antes de desplegar. | Añade logs desestructurados o algún test aislado, omitiendo Clippy, `rustfmt`, auditoría de dependencias o verificación de `/up`. | Configura **`tracing`** estructurado (preparado para **OpenTelemetry**), verifica el endpoint **`/up`**, y ejecuta **`cargo fmt`**, **`cargo clippy`**, **`cargo audit`** y **`cargo test`** de forma documentada. | Automatiza el **pipeline CI/CD** (GitHub Actions) con **`cargo fmt --check`**, **`cargo clippy -- -D warnings`**, **`cargo audit`** y **`cargo test`**, acompañado de revisión **OWASP Top 10** y pruebas `#[laravel::test]` en `/api/bi/mercado`. | Consolida ingeniería lista para producción: observabilidad completa (`tracing` JSON correlado, trazas OpenTelemetry y `/up`), suite unitaria/integración/workflow en verde, auditoría **OWASP Top 10**, ADRs actualizados y CI/CD Cargo reproducible. |

</div>

---

[:lucide-arrow-left: Volver a resultados de aprendizaje](index.md) · [Guía didáctica](../index.md#resultados-de-aprendizaje)
