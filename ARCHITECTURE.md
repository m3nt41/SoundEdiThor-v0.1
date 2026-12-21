# Arquitectura de SoundEdiThor

## Workspace

`soundedithor-app` configura el viewport nativo y selecciona el renderer `wgpu` de eframe. `soundedithor-ui` construye el workspace egui con módulos para distribución, estilos, textos y componentes. Los demás módulos se separarán cuando cuenten con código y consumidores reales.

Las preferencias de vista se serializan con Serde bajo `workspace_layout_v1` en el almacenamiento de eframe. Conservan medidas preferidas, visibilidad, orden lateral, expansión del editor y escala. La geometría efectiva se ajusta al viewport en cada frame y reserva espacio para el arreglo. Los futuros espacios de trabajo pueden reutilizar los mismos docks aplicando un conjunto distinto de preferencias.

| Componente previsto | Responsabilidad | Dependencias internas previstas |
| --- | --- | --- |
| `core` | Identificadores estables, unidades musicales y metadatos de parámetros | — |
| `sequencer` | Patrones, notas, clips y traducción de tiempo musical a eventos de reproducción | `core` |
| `dsp` | Osciladores, envolventes, filtros, suavizado y bloques de procesamiento | — |
| `instruments` | Voces, parámetros y presets nativos | `core`, `dsp` |
| `effects` | Procesadores y parámetros de cadenas de efectos | `core`, `dsp` |
| `audio` | I/O CPAL, transporte por muestras y grafo de mezcla y procesamiento reutilizable | `core`, `sequencer`, `dsp`, `instruments`, `effects` |
| `project` | Modelo editable, comandos, historial, persistencia y migraciones | `core`, `sequencer` |
| `ui` | Estado visual, paneles y componentes egui | `core`, `project` y contratos de control del motor |
| `app` | Arranque, configuración y conexión de los componentes | `ui`, `project`, `audio` |

## Audio en tiempo real

El procesamiento interno será estéreo `f32`. CPAL negocia frecuencia, canales, formato y buffer con el dispositivo y adapta la salida cuando haga falta. El transporte se deriva del número de muestras procesadas. Los eventos se despachan por desplazamiento dentro de cada bloque y el motor aplica el tempo y la región de loop a partir de ese reloj.

La UI edita un modelo de proyecto y envía cambios al motor mediante colas SPSC acotadas. La preparación de grafos, buffers de delay y representaciones de secuencias ocurre fuera del callback. Para cambiar el grafo, el callback recibe una instancia preparada en un límite de bloque y devuelve la anterior para su liberación fuera del hilo de audio. La capacidad de la cola de devolución se reserva antes de publicar cada recambio. El productor gestiona la saturación de colas y conserva una ruta para cancelar voces activas.

El callback trabaja sobre buffers, voces y memoria de efectos preasignados. Publica lecturas acotadas de posición, picos, RMS y duración de procesamiento. Las indicaciones de interrupción dependen de los datos que exponga el backend. Los bloques para forma de onda y FFT viajan por un canal de capacidad fija y pueden descartarse si el consumidor se retrasa.

El procesamiento por bloques se comparte entre CPAL y el exportador offline. Un archivo WAV se renderiza con una instancia independiente del grafo que recibe el proyecto, frecuencia de salida y cola de efectos.

## Datos musicales

El tiempo musical se representa con posiciones enteras de pulso y una resolución del proyecto. La conversión a muestras se realiza al preparar la secuencia. Los clips referencian patrones mediante identificadores estables. El orden de pistas pertenece al arreglo y puede cambiar sin alterar referencias. Los comandos editables alimentan el historial y generan las actualizaciones de reproducción necesarias.

El formato `.sedth` llevará versión de esquema y migraciones explícitas. Guardado y exportación usan archivos temporales en el directorio de destino y consolidan el archivo tras completar la escritura. Las preferencias de interfaz y dispositivo viven por separado. El autosave conserva una copia de recuperación independiente del guardado manual.

## Extensión

Los instrumentos y efectos se registrarán mediante identificadores estables, fábricas y metadatos de parámetros. El inspector genérico consume esos metadatos. Los editores especializados reutilizan los controles del sistema de diseño. Los procesadores nuevos se preparan con los mismos contratos de muestras, parámetros y buffers. Las ampliaciones de arreglo, routing e I/O podrán incorporar tipos de evento, nodos de grafo o adaptadores conforme a los batches correspondientes.
