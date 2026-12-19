# Guía de Cargo, Workspaces, Clippy y `rustfmt`

← [Volver a Manuales adicionales](index.md)

## 1. Comandos diarios imprescindibles

| Comando | Para qué sirve |
| :--- | :--- |
| `cargo check` | Comprueba tipos y *borrow checker* sin generar binario (el más rápido al programar). |
| `cargo test` | Compila y ejecuta pruebas unitarias, de integración y *doc-tests*. |
| `cargo run` | Compila y arranca el binario del proyecto (`--release` para versión optimizada). |
| `cargo fmt --check` | Verifica el formato oficial del código fuente (`cargo fmt` lo corrige). |
| `cargo clippy --all-targets` | Analizador estático oficial que detecta antipatrones, copias innecesarias y posibles fallos. |
| `cargo doc --open` | Genera y abre la documentación HTML a partir de los comentarios `///`. |

## 2. Ahorro de disco y tiempo en el aula (`Cargo Workspace` y `CARGO_TARGET_DIR`)

Cada proyecto Rust independiente recompila sus dependencias en su propia carpeta `target/`, que puede superar **1–3 GB** al usar `laravel-rust`. Para evitar saturar el disco del aula:

1. **Agrupa ejercicios de un boletín en un Cargo Workspace** (`Cargo.toml` raíz con `members = ["ej01", "ej02", ...]`) para compartir un único `target/` y un único `Cargo.lock`.
2. **O define un directorio `target` compartido** en tu sesión:

```bash
export CARGO_TARGET_DIR="$HOME/.cache/cargo-target-dwes"
```

3. **Modo sin conexión en pruebas prácticas:** si los *crates* ya están descargados en la imagen del aula, ejecuta `cargo test --offline`.

## 3. Política progresiva de `cargo clippy` y `.clone()` en el módulo

- **UD2–UD4:** `cargo fmt` y compilación limpia son obligatorios; `.clone()` está permitido sin penalización y `cargo clippy` se usa como ayuda didáctica (no penaliza).
- **UD5 y UD7–UD9:** se exige `cargo clippy --all-targets -- -D warnings` limpio además de `cargo test` y `cargo fmt --check`.
