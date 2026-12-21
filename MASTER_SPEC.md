# SoundEdiThor v0.1

## 1. Misión

Desarrolla SoundEdiThor, un DAW (Digital Audio Workstation) nativo de escritorio, escrito íntegramente en Rust, con identidad visual propia, instrumentos de síntesis procedural y una arquitectura preparada para evolucionar hacia una estación de producción musical profesional.

La aplicación debe permitir producir música desde su primera versión, sin depender de samples externos, plugins comerciales, servicios cloud ni conexiones a Internet.

No construyas una demostración visual ni un prototipo desechable. Construye la primera versión funcional de un producto a largo plazo.

Principios fundamentales:

- Rendimiento.
- Estabilidad.
- Identidad visual.
- Modularidad.
- Calidad sonora.
- Escalabilidad.
- Independencia tecnológica.
- Experiencia de producción musical intuitiva.

## 2. Entorno y stack tecnológico

Plataforma inicial: Windows 11.

Hardware objetivo:

- 8 GB de RAM.
- NVIDIA GTX 1650.
- Procesadores de gama media.
- Pantallas desde 1366 × 768 hasta resoluciones superiores.

Stack recomendado:

- Rust estable.
- CPAL para comunicación con dispositivos de audio.
- egui + eframe para interfaz gráfica nativa.
- wgpu como backend gráfico.
- rtrb o una alternativa apropiada para comunicación lock-free.
- Serde para persistencia y serialización.
- Hound para exportación WAV.
- RustFFT para análisis espectral, si resulta necesario.

Utiliza dependencias adicionales cuando estén técnicamente justificadas.

No utilizar:

- Electron.
- WebView.
- JavaScript.
- HTML/CSS para la interfaz.
- Python como dependencia de ejecución.
- Motores gráficos pesados.
- Servicios externos para generar sonidos.

Todo el procesamiento DSP, síntesis, secuenciación y efectos debe implementarse en Rust.

## 3. Identidad del producto

Nombre oficial: SoundEdiThor.

Versión inicial: 0.1.0.

Mantener la capitalización exacta del nombre.

La identidad debe transmitir precisión, potencia, creatividad musical y tecnología.

Utilizar provisionalmente un wordmark tipográfico con una T distintiva inspirada en un rayo. El logotipo debe ser reemplazable sin modificar la estructura de la interfaz.

No utilizar iconografía mitológica recargada.

## 4. Dirección artística

Utilizar el mockup adjunto como referencia visual principal, no como una plantilla rígida que deba reproducirse píxel por píxel.

La estética debe combinar:

- Equipamiento de audio profesional.
- Minimalismo industrial.
- Interfaces técnicas contemporáneas.
- Oscuridad elegante.
- Detalles futuristas discretos.
- Alta densidad de información sin saturación visual.

Evitar:

- Apariencia genérica de egui.
- Estética de dashboard web.
- Tarjetas excesivamente grandes.
- Bordes exageradamente redondeados.
- Neón intenso.
- Glassmorphism.
- Sombras excesivas.
- Gradientes decorativos innecesarios.
- Imitaciones directas de FL Studio, Ableton o Logic Pro.

SoundEdiThor debe tener una identidad reconocible incluso sin mostrar su logotipo.

## 5. Sistema cromático

Utilizar la siguiente paleta como punto de partida:

| Token | Color |
|---|---|
| Background | #18181A |
| Surface | #202023 |
| Surface elevated | #26262B |
| Control background | #29292D |
| Border | #343438 |
| Grid | #28282D |
| Primary text | #E4E4E7 |
| Secondary text | #85858C |
| Active control | #DADADD |
| Accent | #A78BCE |
| Accent muted | #51445F |
| Recording | #D94B4B |
| Meter normal | #69C58A |
| Meter warning | #D5B65D |
| Meter clipping | #E45C5C |

Colores iniciales de pistas:

- Batería: violeta desaturado.
- Bajo: azul acero.
- Pads: verde petróleo.
- Leads: lavanda grisácea.
- Efectos: gris azulado.

Los colores deben cumplir funciones informativas, no exclusivamente decorativas.

Mantener contraste suficiente entre controles activos, inactivos, seleccionados y deshabilitados.

## 6. Sistema de diseño centralizado

Crear un sistema de diseño independiente de la lógica funcional.

Centralizar:

- Colores.
- Tipografías.
- Tamaños.
- Espaciados.
- Radios.
- Bordes.
- Iconografía.
- Estados interactivos.
- Animaciones.
- Dimensiones mínimas.
- Escalado de interfaz.
- Estilos de pistas y clips.

Implementar componentes reutilizables:

- Knob.
- Fader.
- AudioMeter.
- TransportButton.
- ToggleButton.
- NumericInput.
- ParameterControl.
- TrackHeader.
- TimelineClip.
- StepCell.
- PianoKey.
- NoteBlock.
- PanelHeader.
- TabBar.
- DockPanel.
- WaveformView.
- SpectrumView.
- ContextMenu.
- Tooltip.
- PresetSelector.

Los componentes deben admitir estados normal, hover, pressed, focused, selected y disabled.

Los knobs y faders deben permitir:

- Arrastre preciso.
- Ajuste fino mediante modificadores de teclado.
- Restablecimiento al valor predeterminado.
- Introducción numérica manual.
- Visualización de unidades.

Utilizar custom painting cuando los widgets estándar no permitan alcanzar la identidad visual requerida.

No permitir que cada instrumento o módulo defina arbitrariamente sus propios estilos.

Preparar el sistema para incorporar temas alternativos en futuras versiones.

## 7. Arquitectura de interfaz

No construir una distribución rígida.

Implementar un sistema de paneles acoplables, redimensionables y plegables, con persistencia de sus dimensiones y estados.

La interfaz debe disponer de cinco zonas principales.

### Transporte superior

Siempre accesible:

- Play.
- Pause.
- Stop.
- Record.
- Loop.
- Metrónomo.
- BPM editable.
- Compás.
- Posición musical.
- Tiempo transcurrido.
- Indicador de carga del motor de audio.
- Medidor maestro.
- Volumen maestro.

### Navegador izquierdo

Incluir:

- Buscador.
- Instrumentos.
- Presets.
- Efectos.
- Patrones.
- Proyectos.

Utilizar categorías desplegables, listas compactas e iconografía consistente.

Incorporar opcionalmente un relieve geométrico oscuro y discreto en el espacio inferior vacío del navegador.

Resolver este detalle mediante geometría cacheada o una textura ligera. No sacrificar rendimiento por decoración.

### Área central

Timeline multipista con:

- Regla de compases.
- Playhead.
- Cuadrícula.
- Cabeceras de pistas.
- Clips.
- Zoom.
- Scroll.
- Snap.
- Selección.
- Regiones de loop.

Los clips deben representar datos musicales reales, no gráficos decorativos aleatorios.

### Editor inferior

Panel intercambiable con:

- Step Sequencer.
- Piano Roll.
- Mixer.
- Instrument Editor.

Debe poder ampliarse hasta ocupar prácticamente toda la ventana.

### Inspector derecho

Contextual según la selección:

- Propiedades de pista.
- Instrumento activo.
- Preset.
- Parámetros.
- Cadena de efectos.
- Propiedades del clip.

Debe poder ocultarse sin afectar al funcionamiento de los demás paneles.

## 8. Espacios de trabajo

Preparar la arquitectura para diferentes distribuciones de paneles.

Incluir inicialmente:

- Arrangement: composición multipista.
- Production: patrones, batería y piano roll.
- Mixing: mixer y efectos.
- Sound Design: instrumentos y parámetros DSP.

Estos espacios deben reutilizar los mismos paneles y componentes, sin duplicar interfaces ni lógica.

Guardar las preferencias de distribución del usuario.

No mostrar pestañas correspondientes a funcionalidades que todavía no estén implementadas.

## 9. Motor de audio

Construir un motor independiente de la interfaz gráfica.

Requisitos:

- Procesamiento interno f32.
- Salida estéreo.
- Soporte para 44.1 y 48 kHz.
- Adaptación a las configuraciones compatibles del dispositivo.
- Tamaño de buffer configurable cuando el dispositivo lo permita.
- Reloj musical basado en muestras.
- Reproducción precisa de eventos.
- Polifonía.
- Gestión de voces.
- Suavizado de parámetros.
- Mezcla por pistas.
- Control de clipping.
- Manejo de cambios de dispositivo.
- Recuperación controlada ante errores de audio.

La interfaz gráfica nunca debe bloquear el procesamiento de audio.

Dentro del callback de audio queda prohibido:

- Asignar memoria dinámicamente.
- Utilizar mutex bloqueantes.
- Acceder al sistema de archivos.
- Ejecutar operaciones de interfaz.
- Realizar logging bloqueante.
- Ejecutar tareas de duración impredecible.

Preasignar buffers, voces y estructuras necesarias.

Utilizar colas de mensajes acotadas y comunicación lock-free cuando corresponda.

La UI debe recibir snapshots ligeros de:

- Playhead.
- Picos.
- RMS.
- Estado de reproducción.
- Carga del motor.
- Underruns detectables.

No confundir carga del callback de audio con consumo total de CPU del proceso.

La estabilidad sonora tiene prioridad absoluta sobre la frecuencia de redibujado de la interfaz.

## 10. Arquitectura DSP

Implementar primitivas DSP reutilizables:

- Osciladores.
- Generadores de ruido.
- Envolventes ADSR.
- Envolventes de pitch.
- LFO.
- Filtros.
- Saturación.
- Delay lines.
- Interpolación.
- Parameter smoothing.
- Voice allocation.
- Gain staging.

Utilizar técnicas apropiadas de reducción de aliasing, especialmente en ondas cuadradas y diente de sierra.

Prevenir:

- NaN.
- Infinitos.
- Inestabilidad de filtros.
- Denormales problemáticos.
- DC offset excesivo.
- Clicks por cambios abruptos.
- Crecimiento incontrolado de amplitud.

Los algoritmos deben poder probarse independientemente del dispositivo de audio y de la interfaz.

## 11. Instrumentos nativos

Todos los instrumentos deben generar sonido mediante algoritmos escritos en Rust.

No utilizar archivos WAV ocultos, bancos de samples descargados ni sintetizadores externos.

### Kinetik Drums

Drum machine procedural.

Sonidos iniciales:

- Classic 808 Kick.
- Punch Kick.
- Deep Kick.
- Snare.
- Clap.
- Closed Hi-Hat.
- Open Hi-Hat.
- Rimshot.
- Tom.
- Metallic Percussion.

Métodos de síntesis:

- Kick: oscilador sinusoidal, pitch envelope y saturación.
- Snare: ruido filtrado y componentes tonales.
- Hi-hats: osciladores metálicos, ruido y filtros pasaaltos.
- Clap: ráfagas de ruido con envolventes escalonadas.
- Toms: osciladores tonales con caída de frecuencia.

Parámetros ajustables según instrumento:

- Pitch.
- Decay.
- Tone.
- Attack.
- Drive.
- Noise.
- Volume.
- Pan.

Incluir choke groups para hi-hats abiertos y cerrados.

### Sub Core 808

Sintetizador monofónico especializado en bajos.

Características:

- Oscilador sinusoidal.
- Subgrave.
- Pitch envelope.
- Saturación.
- Generación de armónicos.
- Glide.
- Legato.
- Control de duración.
- Envolvente de amplitud.

El glide debe funcionar musicalmente entre notas superpuestas.

### Astra Synth

Sintetizador polifónico de propósito general.

Características:

- Dos osciladores principales.
- Suboscilador.
- Generador de ruido.
- Ondas sine, triangle, square y saw.
- Detune.
- Mezcla de osciladores.
- ADSR.
- Filtro resonante.
- Low-pass y high-pass.
- LFO.
- Glide.
- Polifonía configurable.
- Gestión de voces.

### Graphite Atmos

Sintetizador especializado en texturas atmosféricas.

Priorizar:

- Pads etéreos.
- Drones.
- Texturas oscuras.
- Sonidos cinematográficos.
- Modulación lenta.
- Movimiento estéreo.
- Desafinación controlada.
- Ataques suaves.
- Releases prolongados.
- Evolución sonora.

Reutilizar las primitivas DSP del motor y evitar duplicar algoritmos.

No implementar un motor granular completo en esta versión si compromete la estabilidad.

## 12. Presets originales

Crear presets que sean realmente diferentes entre sí, no simples variaciones de volumen.

### Drum kits

- Classic 808.
- Dark Trap.
- Industrial Pulse.
- Soft Electronic.
- Deep Techno.
- Minimal Circuit.

### Bass

- Deep 808.
- Gliding Sub.
- Distorted Core.
- Soft Sub.
- Hollow Bass.
- Analog Pulse.

### Synth

- Glass Keys.
- Dream Pluck.
- Analog Lead.
- Distant Organ.
- Velvet Keys.
- Digital Bell.
- Neon Arp.
- Soft Triangle.

### Atmospheres

- Ethereal Pad.
- Frozen Atmosphere.
- Dark Drone.
- Ghost Texture.
- Submerged.
- Distant Strings.
- Endless Horizon.
- Celestial Drift.
- Black Nebula.
- Silent Orbit.

Los presets deben consistir en parámetros serializables.

Permitir:

- Seleccionarlos.
- Editarlos.
- Guardarlos.
- Duplicarlos.
- Renombrarlos.
- Restaurar sus valores originales.

Incluir control de ganancia adecuado para evitar diferencias extremas de volumen entre presets.

Dar especial importancia a la calidad sonora de los bajos 808 y las texturas etéreas.

## 13. Sistema extensible de parámetros

Cada instrumento y efecto debe exponer metadatos tipados.

Cada parámetro debe poder describir:

- Identificador estable.
- Nombre visible.
- Valor predeterminado.
- Rango.
- Unidad.
- Curva lineal o logarítmica.
- Grupo.
- Tipo de control recomendado.
- Capacidad de automatización futura.
- Requisitos de suavizado.

La interfaz debe poder construir controles a partir de estos metadatos.

Los instrumentos pueden disponer de editores personalizados cuando sea necesario, pero deben reutilizar los componentes y tokens visuales existentes.

Añadir un instrumento nuevo no debe requerir reescribir el inspector, mixer o motor de audio.

## 14. Step Sequencer

Implementar un secuenciador de patrones con:

- 16, 32 y 64 pasos.
- Activación individual.
- Velocity por paso.
- Swing.
- Selección de canales.
- Mute.
- Solo.
- Duplicación de patrones.
- Copiar y pegar.
- Borrado de patrones.
- Indicador del paso actual.
- Reproducción sincronizada con el transporte.

Agrupar visualmente los pasos por pulsos.

Permitir crear ritmos inmediatamente después de abrir SoundEdiThor.

## 15. Piano Roll

Implementar un piano roll funcional.

Características:

- Teclado vertical.
- Cuadrícula temporal.
- Creación de notas.
- Eliminación.
- Desplazamiento.
- Redimensionamiento.
- Velocity.
- Selección múltiple.
- Copiar y pegar.
- Duplicación.
- Cuantización.
- Snap configurable.
- Zoom horizontal y vertical.
- Scroll.
- Previsualización sonora.
- Grabación de notas.

Los eventos deben almacenarse con precisión musical independiente de la resolución gráfica.

Permitir tocar instrumentos mediante el teclado del ordenador.

Incluir cambio de octava y protección contra notas sostenidas accidentalmente al perder el foco de la ventana.

## 16. Timeline y Arrangement

Implementar una composición multipista basada en clips y patrones.

Características:

- Crear pistas.
- Eliminar pistas.
- Renombrar pistas.
- Reordenar pistas.
- Asignar instrumentos.
- Cambiar colores.
- Insertar patrones.
- Mover clips.
- Duplicar clips.
- Eliminar clips.
- Ajustar duración.
- Reproducir regiones.
- Snap.
- Zoom.
- Scroll.

Soportar inicialmente hasta 16 pistas activas como objetivo de rendimiento, sin convertir ese número en un límite estructural permanente.

Diferenciar entre:

- Pattern playback.
- Song playback.

El transporte debe mantener sincronizados todos los instrumentos y patrones.

Preparar el modelo de datos para incorporar clips de audio y automatizaciones en futuras versiones.

## 17. Mixer

Implementar un mixer con canales asociados a las pistas.

Cada canal debe disponer de:

- Nombre.
- Color.
- Fader.
- Paneo.
- Mute.
- Solo.
- Medidor estéreo.
- Indicador de clipping.
- Cadena de efectos.

Incluir canal maestro.

Los medidores deben reflejar datos reales del motor de audio.

Implementar una escala de decibelios apropiada para los faders.

Permitir reordenar, activar, desactivar y eliminar efectos.

El procesamiento de audio no debe depender del orden visual de los paneles.

## 18. Efectos DSP nativos

Implementar inicialmente:

### Delay

- Time.
- Feedback.
- Mix.
- Sincronización opcional con BPM.

### Reverb

- Size.
- Decay.
- Damping.
- Mix.

### Chorus

- Rate.
- Depth.
- Mix.

### Saturation

- Drive.
- Tone.
- Output.

### Filter

- Low-pass.
- High-pass.
- Cutoff.
- Resonance.

### Master Limiter

- Ceiling.
- Release.
- Indicador de reducción de ganancia.

Utilizar algoritmos estables y apropiados para procesamiento en tiempo real.

Crear una interfaz común para todos los efectos.

Los nuevos efectos deben poder registrarse sin modificar el núcleo del mixer.

## 19. Visualización de audio

Implementar:

- Peak meters.
- RMS meters.
- Visualización de forma de onda.
- Analizador de espectro.

El analizador FFT debe ejecutarse fuera del callback de audio.

Utilizar buffers y snapshots apropiados para transferir datos.

Limitar la frecuencia de actualización de visualizadores cuando sea necesario.

Suspender visualizaciones innecesarias cuando sus paneles estén ocultos.

No utilizar animaciones falsas que simulen actividad de audio.

## 20. Grabación

Implementar inicialmente:

- Grabación de notas mediante teclado del ordenador.
- Grabación de patrones.
- Grabación sobre loops.
- Overdub de eventos musicales.
- Cuantización opcional después de grabar.

La grabación de loops en esta versión se refiere principalmente a eventos musicales reproducidos mediante instrumentos nativos.

La grabación de audio externo mediante micrófono y la edición avanzada de formas de onda quedan para versiones posteriores.

## 21. Proyectos y persistencia

Crear un formato de proyecto propio.

Extensión sugerida: .sedth

El formato debe almacenar:

- Versión del esquema.
- BPM.
- Compás.
- Pistas.
- Instrumentos.
- Parámetros.
- Presets.
- Patrones.
- Notas.
- Clips.
- Mixer.
- Efectos.
- Regiones de loop.

Implementar:

- Nuevo proyecto.
- Guardar.
- Guardar como.
- Abrir.
- Proyectos recientes.
- Autosave.
- Recuperación ante cierre inesperado.
- Undo/redo para operaciones principales.

Utilizar escritura segura de archivos para reducir el riesgo de corrupción.

Preparar mecanismos de migración entre versiones del formato.

Separar las preferencias globales de la aplicación del contenido musical del proyecto.

## 22. Exportación

Implementar exportación offline a WAV.

Opciones:

- 44.1 kHz.
- 48 kHz.
- PCM de 16 bits.
- PCM de 24 bits.
- Float de 32 bits.

La exportación debe reutilizar el mismo procesamiento DSP empleado durante la reproducción.

Debe respetar:

- Tempo.
- Patrones.
- Instrumentos.
- Efectos.
- Mixer.
- Automatización futura.
- Cola sonora de reverbs y delays.

No exigir reproducción en tiempo real para exportar una composición.

Mostrar progreso y permitir cancelar la exportación de forma segura.

## 23. Arquitectura del código

Organizar el proyecto mediante un workspace Cargo con módulos o crates claramente separados.

Estructura orientativa:

```text
SoundEdiThor/
├── Cargo.toml
├── crates/
│   ├── soundedithor-app/
│   ├── soundedithor-core/
│   ├── soundedithor-audio/
│   ├── soundedithor-dsp/
│   ├── soundedithor-instruments/
│   ├── soundedithor-effects/
│   ├── soundedithor-sequencer/
│   ├── soundedithor-project/
│   └── soundedithor-ui/
├── assets/
│   ├── icons/
│   └── branding/
├── presets/
├── examples/
├── tests/
├── docs/
└── README.md
```

Adaptar esta estructura si existe una justificación técnica.

Evitar sobreingeniería y abstracciones innecesarias.

Separar:

- Modelo de proyecto.
- Estado de UI.
- Estado de audio.
- Procesamiento DSP.
- Comandos.
- Historial.
- Persistencia.
- Renderizado.
- Transporte.
- Secuenciación.

Utilizar identificadores estables para pistas, instrumentos, patrones, clips y parámetros.

No utilizar índices visuales como identificadores persistentes.

## 24. Escalabilidad futura

Preparar puntos de extensión para:

- Nuevos sintetizadores.
- Síntesis FM.
- Wavetable synthesis.
- Síntesis granular.
- Sampler.
- Grabación de audio externo.
- Automatizaciones.
- MIDI externo.
- Routing avanzado.
- Buses.
- Sidechain.
- Plugins externos.
- VST3.
- Time stretching.
- Nuevos temas visuales.
- Nuevos espacios de trabajo.

No implementar estas funcionalidades todavía.

No crear botones ficticios para ellas.

Documentar cómo podrían incorporarse sin reconstruir el motor o la interfaz.

## 25. Objetivos de rendimiento

Priorizar el funcionamiento en equipos modestos.

Objetivos orientativos, sujetos a mediciones reales:

- Interfaz fluida a 60 FPS durante interacción.
- Consumo reducido en reposo.
- Redibujado bajo demanda.
- Arranque rápido.
- Memoria inferior a 200 MB en proyectos pequeños, cuando sea viable.
- Reproducción estable de 16 pistas con instrumentos nativos.
- Latencia baja sin comprometer estabilidad.
- Ausencia de crecimiento progresivo de memoria.

Implementar mediciones reales y documentar los resultados.

No inventar métricas.

Si un objetivo no puede alcanzarse, identificar el cuello de botella y registrar las limitaciones.

## 26. Experiencia de usuario

Implementar atajos básicos:

- Space: reproducción y pausa.
- Ctrl+S: guardar.
- Ctrl+Shift+S: guardar como.
- Ctrl+O: abrir.
- Ctrl+Z: undo.
- Ctrl+Y: redo.
- Delete: eliminar selección.
- Ctrl+C: copiar.
- Ctrl+V: pegar.
- Ctrl+D: duplicar.

Evitar conflictos entre atajos globales y el teclado utilizado como instrumento.

Incluir tooltips informativos.

Mostrar mensajes de error claros.

No interrumpir la producción musical con diálogos innecesarios.

El idioma inicial de la interfaz será inglés, manteniendo los textos centralizados para facilitar futuras traducciones.

## 27. Proyecto de demostración

Incluir una composición original llamada Midnight Circuit.

Debe utilizar exclusivamente instrumentos y efectos nativos de SoundEdiThor.

Incluir:

- Batería 808.
- Bajo con glide.
- Pad etéreo.
- Melodía.
- Percusión secundaria.
- Reverb.
- Delay.
- Mezcla básica.

La demostración debe permitir comprobar inmediatamente el motor, timeline, secuenciador, piano roll, mixer y calidad sonora.

No utilizar contenido musical protegido ni archivos de audio externos.

## 28. Desarrollo incremental por batches

SoundEdiThor es un proyecto de desarrollo a largo plazo. No debe implementarse íntegramente en una sola sesión.

La especificación maestra define el objetivo global del producto, no el alcance de cada ejecución.

### Roadmap inicial

- Batch 00: arquitectura, entorno y documentación.
- Batch 01: sistema de diseño e interfaz base.
- Batch 02: motor de audio y reproducción básica.
- Batch 03: primitivas DSP.
- Batch 04: drum machine procedural.
- Batch 05: step sequencer.
- Batch 06: sintetizadores, 808, presets y glide.
- Batch 07: piano roll.
- Batch 08: timeline y arrangement.
- Batch 09: mixer.
- Batch 10: efectos DSP.
- Batch 11: persistencia y recuperación.
- Batch 12: grabación de eventos musicales.
- Batch 13: exportación WAV.
- Batch 14: optimización y distribución.

Cada batch podrá subdividirse cuando su complejidad lo justifique.

### Reglas de ejecución

- Trabajar exclusivamente en el batch autorizado.
- Mantener autonomía dentro del batch.
- No comenzar el siguiente batch sin autorización explícita.
- No implementar anticipadamente funcionalidades de etapas posteriores.
- Mantener una aplicación compilable al finalizar cada etapa.
- Priorizar funcionalidades reales frente a interfaces simuladas.
- No modificar módulos estables sin justificación técnica.
- No eliminar requisitos de la especificación maestra.
- Crear un commit independiente al finalizar cada batch.

### Gestión de recursos

El ordenador de desarrollo dispone de 8 GB de RAM y debe permanecer disponible para otras actividades durante el desarrollo.

Por tanto:

- Limitar Cargo a dos trabajos simultáneos como máximo.
- Reducir a un trabajo si existe presión significativa de memoria.
- Utilizar compilación incremental.
- Priorizar cargo check durante el desarrollo.
- Evitar compilaciones release innecesarias.
- No ejecutar agentes paralelos.
- No ejecutar simultáneamente compilaciones y pruebas pesadas.
- Instalar dependencias únicamente cuando sean necesarias.
- Cerrar procesos de prueba iniciados por el agente cuando ya no sean necesarios.
- No ejecutar benchmarks prolongados sin autorización.
- Evitar limpiar la caché de compilación salvo necesidad justificada.
- No modificar configuraciones globales de Windows ni del sistema de desarrollo.

Configurar los límites de compilación localmente en el proyecto.

### Documentación permanente

Crear y mantener:

- MASTER_SPEC.md: especificación maestra.
- ROADMAP.md: batches, dependencias y criterios de aceptación.
- PROGRESS.md: estado real del desarrollo.
- ARCHITECTURE.md: arquitectura y decisiones técnicas.
- DESIGN_SYSTEM.md: identidad visual.
- AGENTS.md: reglas permanentes de desarrollo.
- CHANGELOG.md: cambios realizados.
- KNOWN_ISSUES.md: errores y limitaciones pendientes.

Estos documentos deben permitir continuar el desarrollo en nuevas sesiones sin depender del historial de conversaciones.

### Cierre de cada batch

Al finalizar:

- Ejecutar las comprobaciones correspondientes.
- Actualizar la documentación.
- Registrar funcionalidades implementadas.
- Registrar errores y limitaciones.
- Proporcionar instrucciones de validación manual.
- Indicar el siguiente batch recomendado.
- Detener la ejecución y esperar autorización.

No considerar el tiempo empleado ni la cantidad de código generado como indicadores de éxito.

Utiliza esta especificación como documento maestro permanente.

En esta primera sesión, ejecuta exclusivamente el Batch 00.

Inspecciona el entorno, establece la arquitectura, configura los límites de recursos, inicializa el workspace y crea la documentación necesaria.

No comiences la implementación del Batch 01.

Al finalizar, presenta los resultados, las decisiones técnicas, las limitaciones detectadas y el plan detallado del siguiente batch.

Espera mi autorización antes de continuar.

## 30. Criterios de aceptación

SoundEdiThor v0.1 estará funcionalmente completo cuando el usuario pueda:

- Abrir la aplicación.
- Escuchar el proyecto de demostración.
- Crear un proyecto vacío.
- Añadir una drum machine.
- Crear un patrón rítmico.
- Seleccionar sonidos 808.
- Añadir un bajo con glide.
- Seleccionar un preset atmosférico.
- Tocar instrumentos con el teclado.
- Crear melodías en el piano roll.
- Grabar notas.
- Organizar clips en el timeline.
- Mezclar pistas.
- Aplicar efectos.
- Guardar y recuperar el proyecto.
- Exportar la composición a WAV.
- Personalizar la distribución de paneles.

La interfaz debe mantener una identidad visual coherente con el mockup de referencia.

No se considerará terminada una función únicamente porque su interfaz exista.

## 31. Entrega final

Entregar:

- Código fuente completo.
- Cargo.lock.
- Ejecutable release cuando el entorno permita generarlo.
- README con instrucciones de compilación y ejecución.
- Documentación de arquitectura.
- Documentación del sistema de diseño.
- Documentación de extensión de instrumentos y efectos.
- Formato de proyecto documentado.
- Proyecto de demostración.
- Presets iniciales.
- Resultados de pruebas.
- Limitaciones conocidas.
- Recomendaciones para la siguiente versión.

Crear un documento ARCHITECTURE.md que sirva como referencia para futuras sesiones de desarrollo.

Crear un documento DESIGN_SYSTEM.md que preserve la identidad visual y las reglas de componentes.

Crear un documento ROADMAP.md que distinga claramente las funcionalidades implementadas de las futuras.

El objetivo final no es producir la mayor cantidad posible de código, sino establecer una base estable, musicalmente funcional, visualmente diferenciada y preparada para crecer.

Comienza la implementación y continúa hasta completar el alcance definido o encontrar un bloqueo técnico real.