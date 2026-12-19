---
hide:
  - navigation
---

# RA6. Desarrolla aplicaciones web de acceso a almacenes de datos, aplicando medidas para mantener la seguridad y la integridad de la información.

| Propiedad | Valor |
| :--- | :--- |
| **Código** | `RA6` |
| **Peso en el módulo** | **10 %** |
| **Unidad didáctica asociada** | [UD6. Acceso a datos: `rusqlite` y Laravel for Rust](../../temario/ud06/index.md) |
| **Boletín de prácticas** | [Boletín UD6](../../ejercicios/ud06.md) |
| **Número de criterios** | 7 |

## Criterios de evaluación

| Código | Criterio de evaluación | Peso en el RA | Peso global en el módulo |
| :---: | :--- | :---: | :---: |
| **CE6a** | Se han analizado las tecnologías que permiten el acceso mediante programación a la información disponible en almacenes de datos. | 5 % | 0,50 % |
| **CE6b** | Se han creado aplicaciones que establezcan conexiones con bases de datos. | 10 % | 1,00 % |
| **CE6c** | Se ha recuperado información almacenada en bases de datos. | 20 % | 2,00 % |
| **CE6d** | Se ha publicado en aplicaciones web la información recuperada. | 20 % | 2,00 % |
| **CE6e** | Se han utilizado conjuntos de datos para almacenar la información. | 10 % | 1,00 % |
| **CE6f** | Se han creado aplicaciones web que permitan la actualización y la eliminación de información disponible en una base de datos. | 25 % | 2,50 % |
| **CE6g** | Se han probado y documentado las aplicaciones web. | 10 % | 1,00 % |
| **Total** | **7 criterios de evaluación** | **100 %** | **10,00 %** |

---

## Rúbrica de evaluación (UD6 · `rusqlite` en `netflix-rust` + puente `async/await` + `inmobiliaria-laravel-rust`)

!!! info "Escala de consecución"
    Rúbrica alineada con los contenidos de [UD6](../../temario/ud06/index.md), los ejercicios prácticos del [Boletín UD6](../../ejercicios/ud06.md), el arranque con **`rusqlite`** en `netflix-rust` (`RepositorioSqlite`, sentencias preparadas y `BLOB`), el puente `async/await` + Tokio y la capa de persistencia tipada de **`inmobiliaria-laravel-rust` (DAWmobiliaria)** sobre **Laravel for Rust v0.4.0 (beta)**.

<div class="rubric-wrap" markdown>

| Criterio (Peso) | Nivel 1 · No iniciado / Insuficiente (0–2) | Nivel 2 · En desarrollo / Básico (3–4) | Nivel 3 · Adecuado / Suficiente (5–6) | Nivel 4 · Avanzado / Notable (7–8) | Nivel 5 · Excelente / Sobresaliente (9–10) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **CE6a** *(5 %)*<br>Tecnologías de acceso a almacenes de datos | Desconoce las diferencias entre bases de datos relacionales (SQL) y NoSQL o entre SQLite y PostgreSQL. | Nombra SQLite, PostgreSQL, MongoDB y Redis, pero no explica ventajas, garantías ACID ni cuándo conviene elegir cada uno. | Compara correctamente **SQLite** (`database-sqlite`, ideal para desarrollo/tests), **PostgreSQL** (`database-postgres`, producción) y almacenes **NoSQL** (**MongoDB** documental / **Redis** clave-valor). | Analiza los *feature flags* de **Laravel for Rust v0.4** en `Cargo.toml`, las migraciones compiladas *forward-only* y los criterios técnicos para elegir modelo relacional frente a NoSQL en DAWmobiliaria. | Fundamenta arquitecturas de almacenamiento políglota (PostgreSQL ACID para inmuebles/ofertas + Redis para caché/colas o MongoDB para documentos flexibles), evaluando integridad, rendimiento y escalabilidad. |
| **CE6b** *(10 %)*<br>Conexión y migraciones *forward-only* | No logra configurar la conexión ni ejecutar migraciones, o expone credenciales y detalles internos en el código fuente. | Configura una conexión rígida sin `.env` o edita tablas manualmente fuera de las migraciones compiladas del proyecto. | Configura **`database-sqlite`** / **`database-postgres`** mediante `.env` y `src/config/database.rs`, y registra **migraciones *forward-only*** compiladas en el binario (`laravel::db::migrations!`, `tx.schema().create(...)`). | Diseña migraciones limpias (`0001_01_01_000004_create_inmobiliaria_tables.rs`) con claves foráneas (`references`, `cascade_on_delete`), restricciones `unique` e índices compuestos, además de manejo seguro de errores con `?`. | Mantiene una configuración multicapa fiable entre SQLite en memoria (tests), SQLite/PostgreSQL local y producción, gestionando pools, evolución de esquema *forward-only* sin pérdidas y recuperación limpia ante fallos de red. |
| **CE6c** *(20 %)*<br>Recuperación segura y sin N+1 | No consigue recuperar registros o construye consultas SQL concatenando cadenas con entrada de usuario (vulnerable a **SQLi**). | Recupera filas básicas sin filtros parametrizados, incurre en consultas ***N+1*** al leer relaciones o no controla resultados vacíos. | Recupera información mediante sentencias preparadas (`?1` en **`rusqlite`** y **`db::query!`**) y modelos **`#[model]`** (`Inmueble::query().filter(...).get().await?`), precargando relaciones con **`.with(...)`**. | Aplica **eager loading obligatorio** (`.with((Inmueble::ciudad, Inmueble::perfil))`), filtros condicionales (`.when_some(...)`), `find_or_fail`, mapeo tipado **`#[derive(db::FromRow)]`** + `.select_as::<T>()` y pruebas de neutralización de SQLi (`' OR '1'='1`). | Optimiza lecturas eliminando cualquier consulta N+1 y columnas innecesarias, verificando planes de consulta con índices y garantizando protección total contra inyección SQL tanto en `rusqlite` como en Laravel Rust. |
| **CE6d** *(20 %)*<br>Publicación web de la información recuperada | No publica en la aplicación web los datos obtenidos de la BD o renderiza respuestas rotas/inseguras. | Devuelve datos sin estructurar, omite el manejo de listados vacíos o expone campos sensibles (`password`, `api_token`). | Publica los resultados en respuestas web/JSON de **`inmobiliaria-laravel-rust`** ocultando secretos (`#[serde(skip)]`), gestionando `404` mediante `find_or_fail` / *Route Model Binding* y mostrando estados vacíos adecuadamente. | Integra búsqueda por texto, filtros (`Query<FiltroInmuebles>` por operación y `precio_max`), vistas de detalle con relaciones precargadas y separación clara entre modelos, handlers y presentación. | Presenta la información con contratos de salida consistentes, escape automático en interfaz reactiva, control riguroso de privacidad de atributos, códigos HTTP exactos (`200`, `404`) y cero vulnerabilidades XSS. |
| **CE6e** *(10 %)*<br>Modelos tipados y conjuntos de datos | No sabe mapear resultados SQL a estructuras Rust ni crear registros desde tipos validados. | Maneja valores dispersos sin aprovechar `#[model]` ni estructuras tipadas (`create!`, `Vec<T>`, `FromRow`). | Modela entidades tipadas en compilación con **`#[model(table = "...")]`** (`Provincia`, `Ciudad`, `Inmueble`, `Perfil`, `Oferta`, `User`) y usa **`create!`** / **`update!`** para almacenar y transportar colecciones. | Encapsula transformaciones entre filas SQL (`db::FromRow`) y DTOs/modelos tipados, aprovecha `#[default]` y `Option<T>` para columnas anulables y gestiona relaciones `1:1`, `1:N` de forma coherente. | Diseña una capa de persistencia limpia, fuertemente tipada y verificada en compilación (cero campos fantasma o nulos inesperados), evitando filtrar detalles físicos del motor SQL hacia el dominio puro. |
| **CE6f** *(25 %)*<br>Actualización, borrado y transacciones ACID | No implementa inserciones, actualizaciones ni borrados, o altera/elimina registros sin filtro ni control de integridad. | Implementa CRUD parcial con fallos de validación, sin respetar claves foráneas (`UNIQUE`/FK) o sin comprobar permisos del usuario. | Implementa el ciclo **CRUD completo** (`create!`, `update!`, `inmueble.delete().await?`) con validación previa, restricciones `unique`/`foreign_id` y propagación controlada de errores `laravel::Result`. | Encapsula mutaciones compuestas dentro de **transacciones ACID** (**`db::transaction`**) garantizando atomicidad (*commit* o *rollback* automático ante error) y protege modificaciones/borrados verificando propiedad del recurso. | Garantiza integridad transaccional y seguridad completa en todas las mutaciones: transacciones ACID en operaciones multi-tabla, restricciones de integridad referencial en migraciones, autorización por política y cero condiciones de carrera. |
| **CE6g** *(10 %)*<br>Pruebas `#[laravel::test]` y documentación | No documenta el esquema ni verifica las consultas, migraciones o casos de error en acceso a datos. | Solo realiza pruebas manuales aisladas del *camino feliz*, sin comprobar SQLi, duplicados ni errores de restricción. | Documenta las migraciones y la configuración `.env.example`, y ejecuta pruebas básicas con **`#[laravel::test]`** sobre SQLite en memoria verificando operaciones CRUD en **`inmobiliaria-laravel-rust`**. | Automatiza pruebas **`#[laravel::test]`** que verifican filtros, *eager loading*, unicidad de `referencia_catastral`, rollbacks en `db::transaction`, resistencia a SQLi y errores `404`/`422`, junto a `cargo doc` del acceso a datos. | Entrega una suite de integración determinista y rápida (migraciones ejecutadas desde cero en cada test aislado), documentación clara del diagrama entidad-relación/NoSQL y guía reproducible para arrancar con SQLite o PostgreSQL. |

</div>

---

[:lucide-arrow-left: Volver a resultados de aprendizaje](index.md) · [Guía didáctica](../index.md#resultados-de-aprendizaje)
