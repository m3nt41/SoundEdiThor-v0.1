# Limitaciones conocidas

- El transporte reproduce un tono de prueba. El arreglo, el navegador y los editores mantienen sus estados vacíos hasta sus respectivos batches. El [roadmap](ROADMAP.md) recoge el resto de capacidades.
- El contador de interrupciones depende de los avisos que exponga el backend de CPAL. La posición refleja el audio renderizado y puede adelantarse a lo que se oye por la latencia del dispositivo.
- Rust y MSVC no estaban disponibles en el `PATH` de la sesión. Para compilar se reutilizó una instalación local configurada en el proceso. El repositorio usa una configuración portable y el [README](README.md) indica sus requisitos.
- Los objetivos de hardware de la GTX 1650, memoria, latencia y fluidez con una composición representativa siguen pendientes de medición.
