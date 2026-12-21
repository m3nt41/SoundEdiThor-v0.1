# SoundEdiThor

Estación de trabajo de audio de escritorio para Windows, escrita en Rust y centrada en la síntesis procedural. La versión de desarrollo es **0.1.0**. El Batch 00 entrega el workspace, un ejecutable de arranque que imprime la versión y la documentación del producto.

## Compilar y ejecutar en Windows

Usa Rust estable con el target `x86_64-pc-windows-msvc`, MSVC Build Tools y un SDK de Windows. Abre una consola **x64 Native Tools Command Prompt** con Cargo disponible y ejecuta desde la raíz del repositorio:

```text
cargo check --workspace --locked
cargo run --locked -p soundedithor-app
```

La salida esperada es `SoundEdiThor 0.1.0`. El workspace compila sin dependencias de terceros. Cargo limita la compilación a dos trabajos y usa compilación incremental en desarrollo. Usa `--jobs 1` si necesitas reducir el consumo de memoria.

## Validación

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Los comandos de formato y análisis requieren los componentes `rustfmt` y `clippy`. La prueba manual del Batch 00 consiste en ejecutar el binario, confirmar el nombre y la versión y comprobar que termina correctamente.

## Documentación

- [Especificación maestra](MASTER_SPEC.md)
- [Roadmap y criterios por batch](ROADMAP.md)
- [Estado y comprobaciones](PROGRESS.md)
- [Arquitectura](ARCHITECTURE.md)
- [Sistema de diseño](DESIGN_SYSTEM.md)
- [Reglas de trabajo](AGENTS.md)
- [Registro de cambios](CHANGELOG.md)
- [Limitaciones conocidas](KNOWN_ISSUES.md)
