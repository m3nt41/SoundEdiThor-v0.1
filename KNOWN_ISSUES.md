# Limitaciones conocidas

- El ejecutable actual verifica el arranque mediante una salida de consola. La ventana nativa comienza en el Batch 01 y el audio en el Batch 02. El [roadmap](ROADMAP.md) recoge el resto de capacidades.
- Rust y MSVC no estaban disponibles en el `PATH` de la sesión. Para compilar se reutilizó una instalación local configurada en el proceso. El repositorio usa una configuración portable y el [README](README.md) indica sus requisitos.
- CIM no permitió consultar la GPU durante la inspección. La compatibilidad con la GTX 1650, el escalado, las resoluciones y los objetivos de memoria, latencia y fluidez quedan pendientes de medición cuando existan interfaz y audio.
