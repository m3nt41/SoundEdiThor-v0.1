# Arquitectura de SoundEdiThor

## Workspace

`soundedithor-app` configura el viewport nativo y selecciona el renderer `wgpu` de eframe. `soundedithor-ui` construye el workspace egui con módulos para distribución, estilos, textos, componentes y transporte. `soundedithor-audio` contiene el reloj de muestras, el motor y la conexión a CPAL. `soundedithor-dsp` contiene las primitivas compartidas y `soundedithor-instruments` implementa Kinetik Drums.

Las preferencias de vista se serializan con Serde bajo `workspace_layout_v1` en el almacenamiento de eframe. Conservan medidas preferidas, visibilidad, orden lateral, expansión del editor y escala. La geometría efectiva se ajusta al viewport en cada frame y reserva espacio para el arreglo. Los futuros espacios de trabajo pueden reutilizar los mismos docks aplicando un conjunto distinto de preferencias.

| Componente | Responsabilidad | Dependencias internas previstas |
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

El motor de prueba procesa un bus estéreo `f32` y convierte PCM al formato de salida elegido por CPAL. El adaptador escribe en el primer par de canales o en el canal mono disponible. Conserva en silencio los canales adicionales. El hilo de gestión abre, detiene y crea dispositivos fuera del callback y de la UI. Detecta cambios del dispositivo predeterminado y reconstruye un stream invalidado. Cada apertura crea un transporte detenido, con colas nuevas y lecturas independientes.

El callback consume órdenes de transporte y golpes manuales en una cola SPSC acotada y lee los valores de BPM, loop, metrónomo y ganancia mediante atómicos. Publica snapshots pequeños en otra cola SPSC. Si el consumidor se retrasa, se descartan las nuevas lecturas hasta que vuelva a haber espacio. El callback no espera a la UI y el cambio de configuración se entrega al hilo de gestión mediante un canal acotado. La detección de dispositivo y la entrega del estado de conexión usan sincronización fuera del callback.

El transporte cuenta frames procesados y acumula pulsos en enteros. Cada frame incrementa el acumulador por el BPM y cada pulso usa un denominador de frecuencia de muestreo por 60. Así conserva la fracción de pulso al cambiar el tempo o cruzar el loop y dispara el metrónomo en el frame correspondiente. La posición publicada corresponde a audio generado, sin compensar el búfer del dispositivo. La carga mide una media del tiempo de cómputo respecto a la duración del bloque. Las interrupciones se cuentan si CPAL las informa.

## Primitivas DSP

`soundedithor-dsp` procesa muestras `f32` y se prueba sin CPAL ni egui. El tono de prueba y el metrónomo usan `Oscillator`, `LinearRamp` y `clip_sample` en la ruta de reproducción existente.

| Componente | Contrato de procesamiento |
| --- | --- |
| `Oscillator`, `Lfo`, `WhiteNoise` | Seno, triángulo, sierra y cuadrada. La fase se conserva al cambiar frecuencia. El LFO entrega modulación bipolar con profundidad configurable y el ruido se puede reproducir a partir de una semilla. |
| `LinearRamp`, `Adsr`, `PitchEnvelope` | Transiciones contadas en muestras, ataque desde el nivel actual y caída de pitch en semitonos. Configurar un objetivo de rampa repetido conserva su avance. |
| `StateVariableFilter`, `DcBlocker` | Paso bajo, banda y alto con Q y corte acotados, y eliminación de DC en un bus de audio. Los estados pequeños se llevan a cero. |
| `DelayLine`, `lerp` | Almacenamiento circular de tamaño fijo y lecturas fraccionarias por interpolación lineal. Reserva y limpia delays largos fuera del callback. |
| `VoiceAllocator` | Capacidad fijada al crear el pool. Prefiere ranuras libres, luego la voz liberada más antigua y, al final, la activa más antigua. Los identificadores de una asignación anterior se rechazan al reutilizar su ranura. |
| `db_to_gain`, `gain_to_db`, `soft_clip`, `clip_sample` | Conversión de ganancia, saturación suave simétrica y límite de salida con aviso de pico. |

La sierra y la cuadrada corrigen sus discontinuidades con PolyBLEP. El filtro resonante usa integración trapezoidal y limita el estado ante entradas o cambios de control extremos. Las fuentes y transformaciones mantienen su estado local y las operaciones por muestra trabajan con memoria ya preparada. [Interpolación polinómica y aliasing](https://mac.kaist.ac.kr/pubs/ValimakiPeknenNam-jasa2012.pdf) · [Modelo de filtro de variable de estado](https://cytomic.com/files/dsp/SvfLinearTrapAllOutputs.pdf)

## Kinetik Drums

`Drum` identifica los diez pads y `DrumParam` comparte los nombres, unidades y rangos entre el sintetizador y el inspector. Cada `DrumHit` lleva la velocidad y una copia de sus parámetros. El motor consume los golpes manuales al inicio del bloque y mezcla el bus estéreo de Kinetik bajo el control maestro. La ganancia de los pads funciona con el transporte detenido.

`DrumRack` prepara 24 ranuras de voz fijas y procesa solo las que tienen señal o una cola activa. Los bombos y el tom usan caída de pitch, la caja combina tonos con ruido filtrado, las palmadas combinan ráfagas y los hi-hats y la percusión metálica usan bancos de osciladores. Cada voz aplica envolvente, tono, saturación y paneo. Los hi-hats comparten un grupo de choke y Stop acorta las colas activas. Si se reutiliza una ranura, se desvanece su último nivel mientras comienza la voz nueva. La asignación, el choke y la síntesis trabajan sobre memoria ya preparada.

## Secuenciador de pasos

`soundedithor-sequencer` contiene el modelo de patrones y su reloj. Cada patrón tiene un identificador estable de sesión y una máscara de 64 pasos por canal, con velocidad por celda. El editor conserva los pasos ocultos cuando se acorta un patrón. Duplicar crea un identificador nuevo. Pegar reemplaza el contenido del patrón actual y conserva su identificador.

La UI publica una copia de longitud fija del patrón y los parámetros de Kinetik en una cola SPSC de cuatro entradas. El callback adopta la copia más reciente al comienzo del bloque. Si la cola está llena, la interfaz conserva y reintenta su última edición. Al reabrir el dispositivo, el editor publica de nuevo el patrón activo y el transporte queda detenido.

El reloj del patrón deriva los pasos del mismo acumulador que usa el transporte. El swing desplaza las semicorcheas alternas. En cada cruce se disparan las voces que corresponden a los pasos activos y a los flags de mute y solo. La lectura del paso actual acompaña al identificador del patrón en la telemetría. Pause conserva la posición, Stop la reinicia y los patrones se repiten según su longitud con el transporte en marcha.

## Grafo musical previsto

La UI edita un modelo de proyecto y envía cambios al motor mediante colas SPSC acotadas. La preparación de grafos, buffers de delay y representaciones de secuencias ocurre fuera del callback. Para cambiar el grafo, el callback recibe una instancia preparada en un límite de bloque y devuelve la anterior para su liberación fuera del hilo de audio. La capacidad de la cola de devolución se reserva antes de publicar cada recambio. El productor gestiona la saturación de colas y conserva una ruta para cancelar voces activas.

El callback trabaja sobre buffers, voces y memoria de efectos preasignados. Publica lecturas acotadas de posición, picos, RMS y duración de procesamiento. Las indicaciones de interrupción dependen de los datos que exponga el backend. Los bloques para forma de onda y FFT viajan por un canal de capacidad fija y pueden descartarse si el consumidor se retrasa.

El procesamiento por bloques se comparte entre CPAL y el exportador offline. Un archivo WAV se renderiza con una instancia independiente del grafo que recibe el proyecto, frecuencia de salida y cola de efectos.

## Datos musicales

El tiempo musical se representa con posiciones enteras de pulso y una resolución del proyecto. La conversión a muestras se realiza al preparar la secuencia. Los clips referencian patrones mediante identificadores estables. El orden de pistas pertenece al arreglo y puede cambiar sin alterar referencias. Los comandos editables alimentan el historial y generan las actualizaciones de reproducción necesarias.

El formato `.sedth` llevará versión de esquema y migraciones explícitas. Guardado y exportación usan archivos temporales en el directorio de destino y consolidan el archivo tras completar la escritura. Las preferencias de interfaz y dispositivo viven por separado. El autosave conserva una copia de recuperación independiente del guardado manual.

## Extensión

Los instrumentos y efectos se registrarán mediante identificadores estables, fábricas y metadatos de parámetros. El inspector genérico consume esos metadatos. Los editores especializados reutilizan los controles del sistema de diseño. Los procesadores nuevos se preparan con los mismos contratos de muestras, parámetros y buffers. Las ampliaciones de arreglo, routing e I/O podrán incorporar tipos de evento, nodos de grafo o adaptadores conforme a los batches correspondientes.
