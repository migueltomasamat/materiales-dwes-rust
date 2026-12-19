# Instrucciones para agentes de IA (`materiales-dwes-rust`)

Este repositorio contiene la **edición en Rust 1.100 + Laravel for Rust (beta)** de los apuntes públicos del módulo **Desarrollo Web en Entorno Servidor (DWES · 2.º DAW)**, construida con **Zensical** y desplegada en **GitHub Pages** (`.github/workflows/docs.yml`).

## Reglas editoriales y técnicas del proyecto

1. **Mantenimiento curso a curso y seguimiento beta:** antes de actualizar versiones de Rust, Edition, crates o **Laravel for Rust** (`0.4.x` → `0.5+`), consulta siempre [`MANTENIMIENTO_CURSOS.md`](./MANTENIMIENTO_CURSOS.md) y [`DUDAS_IMPLEMENTACION_RUST.md`](./DUDAS_IMPLEMENTACION_RUST.md).
2. **Proyectos Rust reales en `proyectos-rust/`:**
   - `proyectos-rust/netflix-rust/` (UD2–UD5): Rust puro sin framework web (`TcpListener` + crates mínimos). Debe compilar y pasar `cargo test` siempre.
   - `proyectos-rust/inmobiliaria-laravel-rust/` (UD6–UD9): aplicación **DAWmobiliaria** sobre **Laravel for Rust v0.4.0** (SQLite en memoria en tests + PostgreSQL en producción). Debe compilar y pasar `cargo test` siempre.
   - **Nunca inventar APIs de Laravel for Rust** copiando PHP Laravel: contrastar siempre con el código y los tests compilados en `proyectos-rust/inmobiliaria-laravel-rust/`.
3. **Estructura de páginas:**
   - La **Guía del módulo** (`docs/guia/index.md`), cada **Unidad Didáctica** (`docs/temario/udXX/index.md`), cada **Boletín** (`docs/ejercicios/udXX.md`), `docs/dudas-rust.md` y `docs/versiones.md` se consolidan en **una sola página** con `hide: [navigation]`.
   - No crear los apartados *Temporalización*, *Recuperación*, *Horarios* ni *Proyecto de 2ª evaluación* (se gestionan en **Aules**).
4. **Estilos globales (`docs/stylesheets/extra.css`):** todas las tablas ocupan el **100 % del ancho** con encabezado azul marino adaptado a modo claro y oscuro.
5. **Figuras interactivas (`docs/assets/udXX/*.html`):** HTML 100 % autocontenido (sin CDNs), con `anatomy-theme`, `anatomy-resize` + `ResizeObserver` sobre `.wrap`, controles por clic, botón **`▶ Play`** (2 s por paso), contraste verificado en modo claro y oscuro (`--ok-fg: #052e16` en oscuro).
6. **Recursos locales:** cero imágenes apuntando a servidores externos.
7. **Control de versiones (SemVer):** sincronizar `VERSION`, `CHANGELOG.md`, `docs/versiones.md`, `docs/index.md` y `copyright` de `zensical.toml`.
8. **Verificación antes de `commit`/`push`:** ejecutar `cargo test` en ambos proyectos Rust y `uvx zensical build --clean` (`No issues found`) + auditoría `audit_site.py audit`.
