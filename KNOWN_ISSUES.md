# Limitaciones conocidas

- Los ajustes de Kinetik y los patrones se conservan durante la sesión. El guardado de proyectos y la colocación de patrones en el arreglo tienen batches propios. El [roadmap](ROADMAP.md) recoge estas capacidades.
- Los sintetizadores reciben los cambios de timbre del inspector al iniciar una voz. El teclado es para tocar en directo. La edición de notas y su grabación tienen batches propios.
- La corrección PolyBLEP reduce el aliasing de sierra y cuadrada. Las pruebas aún miden residuo al generar tonos agudos. El suavizado de los parámetros en movimiento y las transiciones de voces al reutilizar ranuras corresponden a cada instrumento.
- El contador de interrupciones depende de los avisos que exponga el backend de CPAL. La posición refleja el audio renderizado y puede adelantarse a lo que se oye por la latencia del dispositivo.
- Rust y MSVC no estaban disponibles en el `PATH` de la sesión. Para compilar se reutilizó una instalación local configurada en el proceso. El repositorio usa una configuración portable y el [README](README.md) indica sus requisitos.
- Los objetivos de hardware de la GTX 1650, memoria, latencia y fluidez con una composición representativa siguen pendientes de medición.
