# `inmobiliaria-laravel-rust` (DAWmobiliaria) — Proyecto de aula UD6–UD9

Portal inmobiliario **DAWmobiliaria** implementado sobre **Laravel for Rust v0.4.0 (beta)** (`laravel-rust = "0.4"`, Edition 2024, Tokio + Axum).

## Qué se trabaja en cada unidad

- **UD6 (`RA6`):** migraciones *forward-only* (`database/migrations/0001_01_01_000004_create_inmobiliaria_tables.rs`), modelos `#[model]` (`Provincia`, `Ciudad`, `Inmueble`, `Perfil`, `Oferta`, `User`), eager loading `.with(...)` sin N+1 y consultas parametrizadas `db::query!`.
- **UD7 (`RA8`):** `src/app.rs`, validación `Valid<CrearInmueble>` (`#[laravel::input(fills = Inmueble)]`), filtros `Query<FiltroInmuebles>`, autorización `#[policy]` (`InmueblePolicy`), Inertia v3 + React, factories y colas `#[job]` (`SincronizarCatastro`).
- **UD8 (`RA7`):** API REST (`src/routes/api.rs`), `Throttle::per_minute(60)`, autenticación *stateless* con `RequestGuard` (`Authenticate::via::<ApiTokens>()` + hash SHA-256), cliente HTTP externo (`laravel::http::client`) y tests `#[laravel::test]` (`tests/inmuebles_api.rs`).
- **UD9 (`RA9`):** dominio puro Hexagonal/DDD (`src/domain/mod.rs` · `ReferenciaCatastral`), workflow duradero `#[workflow]` (`src/workflows/publicar_inmueble.rs`), consulta analítica BI con CTE + `RANK() OVER (...)` (`GET /api/bi/mercado`) y observabilidad (`/up`, `tracing`).

## Pruebas automatizadas (sin configuración externa)

`src/testing.rs` activa `database-sqlite` en memoria (`sqlite::memory:`) con `.refresh_database()`, permitiendo ejecutar toda la suite sin levantar PostgreSQL:

```bash
cargo test
cargo clippy --all-targets
```

Para entorno de producción/Docker con PostgreSQL 18, configura `DB_CONNECTION=postgres` y `DATABASE_URL` en `.env`.
