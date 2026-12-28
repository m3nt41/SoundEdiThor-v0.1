# Roadmap

El orden permite verificar una aplicación compilable al cerrar cada batch. [PROGRESS.md](PROGRESS.md) registra el estado comprobado. La [especificación maestra](MASTER_SPEC.md) gobierna los requisitos completos.

| Batch | Depende de | Entrega y aceptación |
| --- | --- | --- |
| 00 · Arquitectura y entorno · Completado | — | Workspace, arranque verificable en Windows, límite de dos jobs, documentación permanente y referencia visual. |
| 01 · Diseño e interfaz base · Completado | 00 | Ventana nativa, tema común, componentes iniciales y paneles redimensionables con preferencias. |
| 02 · Audio básico · Completado | 01 | Salida CPAL en Windows, reloj por muestras, tono de prueba, transporte y lecturas reales. Verificadas la negociación a 44,1 y 48 kHz y la reapertura del dispositivo. |
| 03 · Primitivas DSP · Completado | 02 | Primitivas DSP independientes, reutilizadas en el transporte. Pruebas de estabilidad, aliasing, timing, delay y asignación de voces. |
| 04 · Kinetik Drums · Completado | 03 | Diez sonidos procedurales distinguibles, pads con ratón y teclado, parámetros por pad y choke de hi-hats. Verificados a 44,1 y 48 kHz. |
| 05 · Step Sequencer · Completado | 04 | Patrones de 16, 32 y 64 pasos con velocity, swing, mute, solo, copiar, pegar, duplicar y eliminar. Reproducción comprobada con el reloj de audio y la salida WASAPI. |
| 06 · Sintetizadores y presets · Completado | 03, 05 | Sub Core 808 con legato y glide, Astra, Graphite, 30 presets de fábrica y presets de usuario editables y persistentes. |
| 07 · Piano Roll · Completado | 06 | Crear y transformar notas con snap, zoom y velocity, editar selección múltiple y previsualizar con teclado. Verificadas la liberación de notas al perder el foco y la reproducción sincronizada con Kinetik. |
| 08 · Arrangement · Completado | 05, 07 | Revisión de diseño y navegación. Acceso independiente a Step Sequencer y Piano Roll. Pistas y clips editables, patrón y canción, scroll, zoom, snap y regiones de loop. Verificadas la sincronía y las operaciones sobre IDs estables. |
| 09 · Mixer · Completado | 08 | Canales por pista y maestro, fader en dB, pan, mute, solo de pista, nivel estéreo y clipping reales. Verificada la mezcla con múltiples pistas. |
| Revisión del flujo de composición · Completada | 09 | Crear y abrir patrones desde el Arrangement, reutilizar clips o crear variaciones, editar el timbre por pista y separar pads para mezclarlos. |
| 10 · Efectos | 03, 09 | Delay, reverb, chorus, saturación, filtro y limitador nativos. Editar el orden y bypass. Verificar medidores, forma de onda y FFT fuera del callback. |
| 11 · Persistencia | 08, 10 | Nuevo, abrir y guardar `.sedth`, recientes, historial y recuperación. Probar round trip y recuperación segura después de una escritura interrumpida. |
| 12 · Grabación | 07, 08, 11 | Captura de notas y patrones, overdub en loop y cuantización opcional. Verificar cruces del punto de loop. |
| 13 · Exportación | 10, 11 | WAV offline 44,1/48 kHz en PCM16, PCM24 o float32, progreso, cancelación y colas de efectos. Comparar el renderizado con el motor compartido. |
| 14 · Optimización y distribución | 12, 13 | Completar Midnight Circuit, medir en el equipo objetivo, validar el flujo musical completo y generar la distribución de Windows y documentación final. |

## Plan del Batch 01

1. Crear `soundedithor-ui` y conectar la ventana nativa desde `soundedithor-app`. Usar `eframe` y `egui` con backend `wgpu`. Seleccionar versiones compatibles con Rust estable y comprobar el arranque en Windows antes de añadir paneles.
2. Implementar tema, escalas, iconos y wordmark reemplazable según [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md). Centralizar las cadenas de la interfaz en inglés. Crear primero cabeceras, botones, entradas y divisores reutilizables donde ya haya una interacción real.
3. Construir el marco de cinco zonas. Verificar plegado lateral, redimensionado y ampliación del editor, foco y uso con teclado. Usar estados vacíos donde aún no existan datos editables. Incorporar las pestañas de cada editor al entrar su función en el roadmap.
4. Persistir preferencias propias de layout como anchuras, alturas y visibilidad. Comprobar restauración al reabrir, valores ausentes o inválidos y adaptación al cambiar tamaño o DPI. Dejar los perfiles de trabajo preparados para activar sus paneles a medida que se implementen.
5. Ejecutar formato, check, análisis y pruebas con el límite de Cargo. Validar el arranque, contraste, navegación, densidad y reinicio a 1366 × 768 y una resolución superior. Registrar las comprobaciones de hardware que puedan realizarse y actualizar el estado del batch.

## Plan del Batch 08

1. Antes de implementar el Arrangement, revisar el recorrido de elegir un sonido, editar un patrón y colocarlo en la línea de tiempo. Usar FL Studio como referencia para la ubicación de las zonas y la navegación entre ellas. Mantener la identidad visual de SoundEdiThor y las reglas de [composición y navegación](DESIGN_SYSTEM.md#navegación-entre-editores).
2. Dar a **Step Sequencer** y **Piano Roll** accesos propios, disponibles sin seleccionar un sonido en el **Browser**. Cambiar de sonido conserva el editor activo. Abrir un clip desde el **Arrangement** lleva al editor correspondiente.
3. Una vez que el arreglo admita clips, probar el recorrido completo con un ritmo y una melodía. Comprobar que se pueda volver a cada editor, cambiar el sonido y retomar el trabajo en el arreglo.
