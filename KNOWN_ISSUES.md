# Limitaciones conocidas

- La ventana del Batch 01 presenta las áreas de producción en estado vacío. El transporte y el audio comienzan en el Batch 02. El [roadmap](ROADMAP.md) recoge el resto de capacidades.
- Rust y MSVC no estaban disponibles en el `PATH` de la sesión. Para compilar se reutilizó una instalación local configurada en el proceso. El repositorio usa una configuración portable y el [README](README.md) indica sus requisitos.
- Los objetivos de hardware de la GTX 1650, memoria, latencia y fluidez siguen pendientes de medición con el motor de audio y un proyecto representativo.
