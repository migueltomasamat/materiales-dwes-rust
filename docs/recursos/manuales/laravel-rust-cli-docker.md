# Laravel for Rust CLI, SQLite y Docker

← [Volver a Manuales adicionales](index.md)

!!! warning "Framework en fase beta (`v0.4.0`)"
    Fija siempre la versión en `Cargo.lock` durante el curso y verifica `cmake` + compilador C instalados antes de compilar por primera vez.

## 1. Instalar el instalador `laravel` CLI y crear un proyecto Rust

```bash
laravel --version          # Laravel CLI 0.5.2+
laravel new mi-proyecto --rust
cd mi-proyecto
```

## 2. Configurar SQLite para desarrollo y pruebas sin demonio externo

Activa la *feature* `database-sqlite` junto a `database-postgres` en `Cargo.toml`:

```toml
laravel-rust = { version = "0.4", features = ["database-postgres", "database-sqlite", "redis", "sqs"] }
```

En `src/testing.rs`, apunta `DB_CONNECTION=sqlite` y `DATABASE_URL=sqlite::memory:` junto a `.refresh_database()`. Así `cargo test` crea las tablas en memoria y ejecuta toda la suite en milisegundos sin arrancar PostgreSQL.

## 3. Contenedor PostgreSQL 18 + Redis para prácticas de producción (UD6–UD9)

```yaml
services:
  postgres:
    image: postgres:18-alpine
    environment:
      POSTGRES_DB: dawmobiliaria
      POSTGRES_USER: daw
      POSTGRES_PASSWORD: daw_secret_password
    ports:
      - "5432:5432"
  redis:
    image: redis:8-alpine
    ports:
      - "6379:6379"
```

```bash
docker compose up -d
# En .env:
# DB_CONNECTION=postgres
# DATABASE_URL=postgres://daw:daw_secret_password@127.0.0.1:5432/dawmobiliaria
laravel migrate
```
