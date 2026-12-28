# Registro de cambios

## 0.1.0 en desarrollo

### Revisión del flujo tras el Batch 09

- Creación y edición de patrones desde una pista, con colocación explícita de patrones existentes y copias independientes para variaciones.
- Timbre por pista y separación de los pads programados en pistas mezclables.
- Reproducción del patrón del editor activo en Pattern y de los clips del arreglo en Song.

### Batch 09

- Mixer de pistas y master con faders en dB, paneo, mute, solo de pista y medidores estéreo de pico, RMS y clipping.
- Ajustes de mezcla por ID de pista con transiciones suaves durante la reproducción.
- Panel inferior de mezcla con master fijo y acceso desde la barra de vista.

### Batch 08

- Pistas de batería y sintetizador con clips editables, snap, zoom, desplazamiento y regiones de loop.
- Modos Pattern y Song con reproducción sincronizada de patrones y clips.
- Pestañas independientes para Sequencer y Piano Roll, con acceso directo al patrón desde un clip.

### Batch 07

- Piano Roll de cuatro compases con teclado vertical, edición de notas y velocity, selección múltiple, copiar, pegar, duplicar y cuantizar.
- Snap regulable, zoom por eje, desplazamiento y previsualización con ratón o teclado del ordenador.
- Reproducción de la melodía con los sintetizadores nativos y el reloj del secuenciador de batería.

### Ajustes del secuenciador tras el Batch 06

- Clic derecho para borrar pasos y `Shift` + clic para editar velocity. El menú Manage permite vaciar el patrón y deshacer el borrado.
- El ritmo de ejemplo se llama **Starter beat** y puede cargarse en un patrón nuevo desde Manage. El indicador de reproducción tiene una sola marca sobre la rejilla.

### Batch 06

- Sub Core 808 con glide monofónico y legato, Astra Synth polifónico y Graphite Atmos con modulación estéreo.
- Teclado de previsualización, registro configurable y controles de sintetizador definidos por metadatos.
- Treinta presets de fábrica y persistencia de presets de usuario con guardado, duplicado, renombrado y restauración.

### Batch 05

- Secuenciador Kinetik de 16, 32 y 64 pasos, con velocity editable, swing, mute, solo y selección de canal.
- Patrón inicial y gestión de patrones durante la sesión. Play reproduce el patrón y el indicador del paso sigue al motor de audio.
- El tono de diagnóstico se activa desde **Audio**.

### Batch 04

- Kinetik Drums con diez sonidos procedurales, 24 voces, velocidades, paneo y corte suave entre hi-hats.
- Pads con ratón y teclado en el editor y ocho parámetros con restauración por pad en el inspector.
- Previsualización estéreo por la salida CPAL con el transporte detenido.

### Batch 03

- Crate DSP independiente con osciladores PolyBLEP para sierra y cuadrada, ruido reproducible, LFO, envolventes y suavizado por muestras.
- Filtro resonante y bloqueador de DC, saturación, conversión de ganancia, delay fraccionario y asignación de voces con identificadores por asignación.
- El tono de prueba y el metrónomo reutilizan los osciladores y rampas DSP.

### Batch 02

- Salida de audio CPAL con negociación de frecuencia, formato, canales y búfer. Reconexión por cambios del dispositivo predeterminado o errores del stream.
- Reproducción del tono de prueba con reloj de muestras, controles de reproducción, loop de cuatro compases, metrónomo y ganancia con rampa.
- Medidor maestro de pico y RMS, posición, tiempo transcurrido y carga real del callback.

### Batch 01

- Ventana nativa con egui y renderer `wgpu`, tema oscuro y wordmark propio.
- Paneles redimensionables, laterales intercambiables, editor expandible y atajos de vista.
- Persistencia de anchuras, altura, visibilidad, orden, expansión y escala de la interfaz.

### Batch 00

- Workspace Rust para Windows y ejecutable de arranque que muestra el nombre y versión.
- Compilación incremental de desarrollo, límite local de dos trabajos y lockfile.
- Especificación maestra, roadmap, arquitectura, sistema de diseño, mockup y documentación de contribución y validación.
