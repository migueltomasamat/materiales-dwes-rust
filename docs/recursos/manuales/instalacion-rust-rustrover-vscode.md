# Instalación de Rust, RustRover y VS Code

← [Volver a Manuales adicionales](index.md)

## 1. Instalación de la cadena de herramientas (`rustup`)

En Linux, macOS y WSL2 (Windows), instala la cadena oficial con `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version   # rustc 1.100.1+
cargo --version   # cargo 1.100.1+
rustup component add clippy rustfmt
```

!!! warning "Prerrequisito nativo para Laravel for Rust (`aws-lc-sys`)"
    **Laravel for Rust v0.4** compila criptografía nativa (`aws-lc-rs`). Asegúrate de disponer de compilador C y **`cmake`**:
    - **Ubuntu / Debian / WSL2:** `sudo apt install build-essential cmake pkg-config`
    - **macOS:** `xcode-select --install && brew install cmake`
    - **Windows nativo:** Visual Studio Build Tools (C++) + CMake (en aula se recomienda **WSL2** o **Docker**).

## 2. IDE principal de aula: JetBrains RustRover (y alternativa VS Code)

!!! info "Elección de IDE en el aula"
    En clase utilizaremos **JetBrains RustRover** (gratuito con licencia educativa o uso no comercial) para trabajar con un IDE especializado distinto a VS Code. **VS Code** (`rust-analyzer` + `CodeLLDB`) sigue siendo una alternativa válida y ligera para equipos con menos memoria RAM.

| Criterio | JetBrains RustRover *(IDE principal de aula)* | Visual Studio Code *(alternativa ligera)* |
| :--- | :--- | :--- |
| **Licencia para alumnado** | Gratuita con correo educativo (JetBrains Education) / uso no comercial | 100 % gratuito y abierto |
| **Análisis de código** | Motor propio de JetBrains con refactorizaciones y macros muy integradas | Extensión oficial **`rust-analyzer`** |
| **Depuración paso a paso** | Integrada de serie (LLDB/GDB) | Extensión **`CodeLLDB`** |
| **Consumo de RAM** | Medio-alto (recomendado 16 GB RAM) | Ligero-medio (funciona bien desde 8 GB RAM) |
| **Extensiones clave** | Ya integradas (`Cargo`, `TOML`, `Docker`, `SQL`) | `rust-analyzer`, `CodeLLDB`, `Even Better TOML`, `Error Lens` |
