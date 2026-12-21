# Sistema de diseño

El [mockup aportado](assets/branding/interface-reference.png) define la referencia visual. De él se toman la densidad de la retícula, la jerarquía de transporte y edición, los faders lineales, los indicadores discretos y la codificación por pistas. El producto se llama **SoundEdiThor** y su interfaz inicial usa inglés. El wordmark tipográfico con `T` inspirada en un rayo se podrá sustituir como una unidad.

## Paleta

| Token | Valor | Uso |
| --- | --- | --- |
| Background | `#18181A` | Fondo de ventana |
| Surface | `#202023` | Paneles |
| Surface elevated | `#26262B` | Cabeceras y superficies superpuestas |
| Control background | `#29292D` | Entradas y controles |
| Border | `#343438` | Separadores y contornos |
| Grid | `#28282D` | Cuadrícula temporal y de edición |
| Primary text | `#E4E4E7` | Etiquetas y lecturas principales |
| Secondary text | `#85858C` | Contexto secundario |
| Active control | `#DADADD` | Control activo |
| Accent | `#A78BCE` | Selección y foco |
| Accent muted | `#51445F` | Fondo de selección |
| Recording | `#D94B4B` | Grabación |
| Meter normal | `#69C58A` | Nivel normal |
| Meter warning | `#D5B65D` | Nivel alto |
| Meter clipping | `#E45C5C` | Clipping |

Colores iniciales de pistas para validar en el Batch 01. Batería `#8569A4`, bajo `#587A94`, pads `#45878A`, lead `#8C83A7` y efectos `#687782`. Úsalos en bandas, bordes y rellenos de baja intensidad. Conserva etiquetas y formas para distinguir estados y categorías también sin color.

## Tipografía y geometría

La propuesta inicial usa sans serif legible para controles y monoespaciada para tiempo y valores que cambian durante la reproducción. Tamaños base en puntos lógicos de egui: 12 para labels secundarios, 13 para controles, 15 para títulos y 24 para la posición musical. Espaciado base de 4, 8 y 12 puntos, bordes de 1 punto y radios de 3 o 4 puntos. Valida los mínimos con escalado de Windows y ventana de 1366 × 768. Las zonas laterales son plegables y el área central gana espacio al cerrarlas.

## Controles

- Centraliza paleta, tipografía, métricas, iconos, animación y estilos mediante el tema de la UI. Modela estados normal, hover, pressed, focused, selected y disabled con contraste verificable.
- Usa `PanelHeader`, `TabBar` y `DockPanel` para navegación, foco y redimensionado. Comparte `TransportButton`, `ToggleButton`, `NumericInput`, `ContextMenu` y `Tooltip` entre vistas.
- `Knob`, `Fader` y `ParameterControl` comparten contrato de valor, rango, unidades, paso fino con Shift, restablecimiento a valor inicial y edición numérica. `PresetSelector` consume presets reales.
- `TrackHeader`, `TimelineClip`, `StepCell`, `PianoKey` y `NoteBlock` representan entidades musicales. Usa estilos de selección visibles y valores accesibles desde el teclado.
- `AudioMeter`, `WaveformView` y `SpectrumView` consumen datos medidos. Los estados vacíos describen el contexto sin simular señal.

## Composición

Transporte fijo arriba, navegador lateral izquierdo, arreglo central, editor inferior e inspector derecho. Prioriza el arreglo al abrir en una pantalla pequeña y deja que el usuario amplíe el editor. Usa superficies planas, separadores finos y relieve discreto. Preserva el foco al cambiar de panel y limita el redibujado al trabajo visible. Los controles de reproducción, automatización, clips, instrumentos y mezcla aparecen cuando su función esté disponible.
