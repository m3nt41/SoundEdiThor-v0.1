# SoundEdiThor

Estación de trabajo de audio de escritorio para Windows, escrita en Rust y centrada en la síntesis procedural. La versión de desarrollo es **0.1.0**. El Batch 01 incorpora la ventana nativa con el tema de SoundEdiThor y la distribución editable de paneles.

## Compilar y ejecutar en Windows

Usa Rust estable con el target `x86_64-pc-windows-msvc`, MSVC Build Tools, un SDK de Windows y un adaptador compatible con `wgpu`. Abre una consola **x64 Native Tools Command Prompt** con Cargo disponible y ejecuta desde la raíz del repositorio:

```text
cargo check --workspace --locked
cargo run --locked -p soundedithor-app
```

Cargo descarga dependencias durante la primera compilación. Con la caché preparada puedes añadir `--offline`. La aplicación se ejecuta localmente. Cargo limita la compilación a dos trabajos y usa compilación incremental en desarrollo. Usa `--jobs 1` si necesitas reducir el consumo de memoria.

Para consultar la versión desde la consola, ejecuta `cargo run --locked -p soundedithor-app -- --version`.

## Distribución de paneles

- Usa **Browser**, **Editor** e **Inspector** en la barra superior o `Ctrl+1`, `Ctrl+2` y `Ctrl+3`. En una ventana estrecha los controles se agrupan en **View**.
- Arrastra los divisores para cambiar el ancho o la altura. También puedes enfocarlos con `Tab` y ajustar con las flechas. Mantén pulsado `Shift` para un ajuste fino.
- Pulsa **Expand editor** o `Ctrl+Shift+E` para ocupar el área de trabajo. Usa **Restore layout** o el mismo atajo para volver a la distribución anterior.
- **View** permite intercambiar los paneles laterales, ajustar la escala o restablecer la distribución. La aplicación conserva las preferencias al cerrar y reabrir.

## Validación

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Los comandos de formato y análisis requieren los componentes `rustfmt` y `clippy`. Para la prueba manual, abre la aplicación, redimensiona los divisores, oculta el inspector, expande y restaura el editor. Cierra y vuelve a abrir para confirmar las dimensiones y la visibilidad. Repite con una ventana de 1366 × 768 y con otra mayor. Cambia la escala desde **View** y verifica que el área central y los controles sigan accesibles. **Reset layout** devuelve los valores iniciales.

## Documentación

- [Especificación maestra](MASTER_SPEC.md)
- [Roadmap y criterios por batch](ROADMAP.md)
- [Estado y comprobaciones](PROGRESS.md)
- [Arquitectura](ARCHITECTURE.md)
- [Sistema de diseño](DESIGN_SYSTEM.md)
- [Reglas de trabajo](AGENTS.md)
- [Registro de cambios](CHANGELOG.md)
- [Limitaciones conocidas](KNOWN_ISSUES.md)
