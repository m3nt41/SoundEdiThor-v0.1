# Estado del desarrollo

## Batch 01 · Verificado en Windows

- Ventana nativa con egui y eframe 0.38.1, renderer `wgpu` y soporte de accesibilidad AccessKit. Tema oscuro, wordmark propio, cabeceras compactas, cuadrícula y estados vacíos basados en el mockup.
- Barra superior de vista, navegador, arreglo, editor e inspector. Los divisores admiten arrastre, foco con `Tab` y ajuste con flechas. El editor se puede expandir y restaurar, y los paneles laterales se pueden ocultar e intercambiar.
- Preferencias versionadas de dimensiones, visibilidad, expansión, orden y escala. Los valores fuera de rango se ajustan y los datos ilegibles vuelven a los valores iniciales.

### Comprobaciones

| Comprobación | Resultado |
| --- | --- |
| `cargo fmt --all -- --check` | Correcto. |
| `cargo check --workspace --locked --offline --jobs 1` | Correcto. |
| `cargo clippy --workspace --all-targets --locked --offline --jobs 1 -- -D warnings` | Correcto. |
| `cargo test --workspace --locked --offline --jobs 1` | Seis pruebas, incluidos arrastre y ajuste con teclado mediante eventos egui, atajos de paneles, adaptación del espacio y lectura de preferencias. |
| Arranque nativo `wgpu` | Captura del área cliente a 1366 × 768 con los paneles iniciales. |
| Reapertura nativa | A 1480 × 780 se cargó una configuración de prueba al 115 %, con el navegador a la derecha, inspector oculto y dimensiones modificadas. El cierre conservó los valores. |

Para la primera compilación de la interfaz se usó un trabajo y se omitieron los símbolos de depuración durante la verificación. El contraste calculado del texto secundario sobre el fondo elevado es 5,82:1. La prueba nativa cubrió arranque y restauración de un archivo de preferencias de prueba. La interacción de teclado y ratón se verificó mediante eventos de egui. La [guía de validación manual](README.md#validación) describe cómo repetir el flujo.

## Batch 00 · Verificado localmente

- Workspace Cargo de edición 2024 con `soundedithor-app`, `Cargo.lock` y ejecutable de arranque versionado en 0.1.0.
- Configuración local de dos jobs e incremental en el perfil de desarrollo.
- Especificación maestra conservada íntegra. Arquitectura, roadmap, reglas de trabajo, sistema de diseño y mockup documentados.

### Entorno comprobado

Windows x64, compilación 26300, 12 procesadores lógicos visibles y aproximadamente 7,9 GB disponibles para el cálculo de memoria de .NET. El valor es un dato del entorno y no una medición del producto. Se usaron Rust y Cargo 1.100.1 para `x86_64-pc-windows-msvc`, MSVC 14.44.35207 y Windows SDK 10.0.22621.0 de instalaciones existentes. Rust y el enlazador se incorporaron al entorno del proceso de verificación.

### Comprobaciones

| Comprobación | Resultado |
| --- | --- |
| `cargo generate-lockfile --offline` | Generó el lockfile sin dependencias externas. |
| `cargo check --workspace --locked --offline` | Correcto. |
| `cargo fmt --all -- --check` | Correcto. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Correcto. |
| `cargo test --workspace --locked --offline` | Correcto. El workspace todavía tiene cero pruebas automatizadas. |
| `cargo run --locked --offline -p soundedithor-app` | Terminó correctamente e imprimió `SoundEdiThor 0.1.0`. |

La validación manual se puede repetir desde una consola nativa x64 siguiendo [README.md](README.md).

## Siguiente batch

Batch 02, pendiente de autorización. Introducirá la salida CPAL, el reloj de audio y la conexión del transporte a datos reales. El [roadmap](ROADMAP.md) contiene sus criterios de aceptación.
