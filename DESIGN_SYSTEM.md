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
| Secondary text | `#A0A0AB` | Contexto secundario y etiquetas de estados vacíos |
| Active control | `#DADADD` | Control activo |
| Accent | `#A78BCE` | Selección y foco |
| Accent muted | `#51445F` | Fondo de selección |
| Recording | `#D94B4B` | Grabación |
| Meter normal | `#69C58A` | Nivel normal |
| Meter warning | `#D5B65D` | Nivel alto |
| Meter clipping | `#E45C5C` | Clipping |

Colores iniciales de pistas para validar en el Batch 01. Batería `#8569A4`, bajo `#587A94`, pads `#45878A`, lead `#8C83A7` y efectos `#687782`. Úsalos en bandas, bordes y rellenos de baja intensidad. Conserva etiquetas y formas para distinguir estados y categorías también sin color.

## Tipografía y geometría

La interfaz usa la sans serif incluida con egui para controles y la monoespaciada para la versión y futuras lecturas de transporte. Tamaños base en puntos lógicos: 12 para etiquetas secundarias, 13 para controles, 15 para títulos y 24 previstos para la posición musical. Espaciado base de 4, 8 y 12 puntos, bordes de 1 punto y radios de 4 puntos. Las zonas laterales son plegables y el área central gana espacio al cerrarlas. El secundario se aclara respecto a la paleta inicial para que se lea sobre las superficies elevadas.

## Controles

- Centraliza paleta, tipografía, métricas, iconos, animación y estilos mediante el tema de la UI. Modela estados normal, hover, pressed, focused, selected y disabled con contraste verificable.
- Usa `PanelHeader`, `TabBar` y `DockPanel` para navegación, foco y redimensionado. Comparte `TransportButton`, `ToggleButton`, `NumericInput`, `ContextMenu` y `Tooltip` entre vistas.
- `Knob`, `Fader` y `ParameterControl` comparten contrato de valor, rango, unidades, paso fino con Shift, restablecimiento a valor inicial y edición numérica. `PresetSelector` consume presets reales.
- `TrackHeader`, `TimelineClip`, `StepCell`, `PianoKey` y `NoteBlock` representan entidades musicales. Usa estilos de selección visibles y valores accesibles desde el teclado.
- `AudioMeter`, `WaveformView` y `SpectrumView` consumen datos medidos. Los estados vacíos describen el contexto sin simular señal.

## Composición

Transporte fijo arriba, navegador lateral izquierdo, arreglo central, editor inferior e inspector derecho. Prioriza el arreglo al abrir en una pantalla pequeña y deja que el usuario amplíe el editor. Usa superficies planas, separadores finos y relieve discreto. Preserva el foco al cambiar de panel y limita el redibujado al trabajo visible. Los controles de reproducción, automatización, clips, instrumentos y mezcla aparecen cuando su función esté disponible.

El tema se aplica a la barra de vista, cabeceras, menús y divisores. El navegador incorpora un relieve geométrico de seis facetas y la cuadrícula del área central es un fondo de trabajo. El transporte usa botones compactos, lecturas monoespaciadas y un medidor estéreo donde la barra representa RMS y la línea marca el pico. Al reducir el ancho, **Audio** reúne el nivel maestro y las lecturas detalladas de la salida.

Los pads de Kinetik muestran el nombre del sonido y su tecla. El acento marca el pad cuyos parámetros aparecen en el inspector. La rejilla se adapta al ancho del editor y el inspector pasa a una columna cuando sus valores necesitan más espacio.

El secuenciador separa los grupos de cuatro pasos por pulso. El relleno destaca las celdas activas y muestra su velocidad. Una marca violeta sobre la primera fila indica el paso que reproduce el reloj de audio. Cada fila permite seleccionar su canal y alternar mute y solo.

El Piano Roll alinea el teclado vertical con las filas y mantiene la regla de compases visible al desplazar la cuadrícula. El relleno de las notas varía con la velocity. Un borde claro indica selección y una marca en el extremo derecho indica dónde arrastrar para cambiar la duración. La regla muestra el cursor de pegado en violeta y el cursor de reproducción en claro.

## Navegación entre editores

La revisión inicial del Batch 08 tomó del flujo de FL Studio la línea de tiempo como zona de composición y la apertura del editor desde un clip. SoundEdiThor conserva sus paneles y presenta una asignación de instrumento por pista. El tema, la tipografía y los componentes siguen su sistema visual. [Playlist en el manual de Image-Line](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/playlist.htm)

- **Sequencer** y **Piano Roll** tienen pestañas fijas en el panel inferior y recuerdan qué clip se abrió en cada una. **Pads** y **Keys** son vistas del instrumento dentro de esas pestañas. En ventanas estrechas, **More** reúne los controles de la pestaña activa.
- El **Browser** permite explorar sonidos. Seleccionar una pista muestra su instrumento y sus parámetros en **Inspector**. El editor identifica la pista a la que pertenece el clip abierto.
- El **Arrangement** mantiene los nombres de pista y la regla a la vista durante el desplazamiento. Cada clip lleva el nombre de su patrón y toma el color de la pista. **New clip** crea y abre un patrón vacío. **Place pattern** coloca copias vinculadas y **Make unique** desvincula un clip para editarlo por separado.
- **Pattern** reproduce el patrón del editor activo. **Song** usa los clips de la línea de tiempo. El transporte muestra el modo elegido y el arreglo dibuja el cursor y la región de loop.

## Mixer

**Mixer** ocupa el panel inferior a todo lo ancho. El **Arrangement** queda a la vista y el **Master** se mantiene a la derecha mientras se recorren los canales horizontalmente. Al volver a **Editor**, se recupera la pestaña activa de edición.

Cada tira usa el nombre y el color de la pista. El fader vertical asigna más recorrido a los niveles cercanos a 0 dB y el valor numérico permite ajustes finos. Los medidores muestran dos lados en dBFS. El relleno indica RMS, la línea marca el pico y **Clip** queda encendido brevemente al alcanzar escala completa. Los controles M y S mantienen el aspecto y las etiquetas del secuenciador.
