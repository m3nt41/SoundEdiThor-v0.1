# Limitaciones conocidas

- Las pistas, los clips, los ajustes de Kinetik, los patrones y sus niveles de mezcla se conservan durante la sesión. El guardado de proyectos está previsto en el Batch 11. El [roadmap](ROADMAP.md) recoge estas capacidades.
- El arreglo admite 16 pistas activas y una línea de tiempo de 256 compases. Los clips de una misma pista se colocan sin solaparse. La opción de separar pads requiere espacio para las pistas resultantes. El hi-hat cerrado corta la cola del abierto cuando comparten una pista de Kinetik Drums.
- Cada melodía del Piano Roll dura cuatro compases. Al cambiar el patrón o timbre que se está reproduciendo, el motor vuelve a disparar las notas que abarcan el cursor. La grabación desde el teclado está prevista en el Batch 12.
- En **Song**, los faders corresponden a las pistas del Arrangement. En **Pattern**, la reproducción y las previsualizaciones se controlan con **Master**. La cadena de efectos por canal está prevista en el Batch 10.
- La corrección PolyBLEP reduce el aliasing de sierra y cuadrada. Las pruebas aún miden residuo al generar tonos agudos. El suavizado de los parámetros en movimiento y las transiciones de voces al reutilizar ranuras corresponden a cada instrumento.
- El contador de interrupciones depende de los avisos que exponga el backend de CPAL. La posición refleja el audio renderizado y puede adelantarse a lo que se oye por la latencia del dispositivo.
- Rust y MSVC no estaban disponibles en el `PATH` de la sesión. Para compilar se reutilizó una instalación local configurada en el proceso. El repositorio usa una configuración portable y el [README](README.md) indica sus requisitos.
- Los objetivos de hardware de la GTX 1650, memoria, latencia y fluidez con una composición representativa siguen pendientes de medición.
