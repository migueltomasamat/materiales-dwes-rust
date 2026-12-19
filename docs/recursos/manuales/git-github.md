# Flujo de trabajo con Git y GitHub para proyectos Rust

← [Volver a Manuales adicionales](index.md)

## 1. `.gitignore` obligatorio en cualquier repositorio Rust / Laravel Rust

Nunca subas artefactos compilados (`target/`), dependencias de Node (`node_modules/`), bases de datos locales SQLite ni secretos (`.env`):

```gitignore
target/
node_modules/
public/build/
.env
*.sqlite
*.sqlite-wal
*.sqlite-shm
```

!!! important "¿Se sube `Cargo.lock` a Git?"
    - **Sí en aplicaciones ejecutables** (`netflix-rust`, `inmobiliaria-laravel-rust`): garantiza builds reproducibles entre tu equipo, el aula y el servidor de CI/CD.
    - **No en librerías públicas** destinadas a publicarse en crates.io.

## 2. Flujo recomendado de ramas y verificación previa al `commit`

```bash
git switch -c feat/filtro-inmuebles
cargo fmt
cargo clippy --all-targets
cargo test
git add src/ tests/ Cargo.toml Cargo.lock
git commit -m "feat(inmuebles): añade filtro por precio máximo y tests"
git push -u origin feat/filtro-inmuebles
```
