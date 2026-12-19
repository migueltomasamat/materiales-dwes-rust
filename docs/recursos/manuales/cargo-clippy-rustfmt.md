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
