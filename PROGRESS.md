# Estado del desarrollo

## Revisión del flujo de composición tras el Batch 09

- Un clip nuevo abre su patrón en **Sequencer** o **Piano Roll**. Cada pestaña recuerda el clip que se abrió en ella. **Place pattern** y **Duplicate linked clip** reutilizan un patrón y **Make unique** permite editar una variación.
- Cada pista conserva su propio timbre. **Pattern** reproduce el patrón de la pestaña activa y **Song** reproduce los clips del arreglo con su mezcla por pista.
- **Split pads into tracks** separa los pads programados de un clip en canales con la misma posición, duración, timbre y ajustes iniciales de mezcla. Conserva los demás clips vinculados. El choke de hi-hats se aplica dentro de cada pista.

| Comprobación | Resultado |
| --- | --- |
| Formato, `cargo check`, Clippy con `-D warnings` y compilación de Windows | Correctos. El binario muestra `SoundEdiThor 0.1.0`. |
| `cargo test --workspace --locked --offline --jobs 1` | 63 pruebas sin hardware. Incluyen la independencia de timbres y patrones, el retorno a cada editor y las referencias de clips al separar pads. |
| `cargo test --workspace --locked --offline --jobs 1 device_smoke -- --ignored --nocapture` | Realtek/WASAPI reprodujo dos pistas a 44,1 y 48 kHz. Los medidores de pista y el solo respondieron en ambas configuraciones, con cero interrupciones reportadas. |
| Ventana nativa | A 1366 × 768 se creó un clip de batería, se duplicó, se creó una copia independiente y se separaron sus pads en canales del mixer. A 970 × 720 y escala al 150 % se creó un clip melódico, se recuperó al volver del Sequencer y se amplió el Piano Roll. Las instancias de prueba se cerraron. |

La [guía del Arrangement](README.md#organizar-patrones-en-el-arrangement) recoge el recorrido desde un clip vacío hasta una variación o la mezcla de pads.

## Batch 09 · Mixer verificado

- Cada pista del Arrangement tiene fader en dB, paneo, mute, solo y su propia lectura estéreo. El maestro comparte la ganancia y el mute con la barra superior y permanece a la derecha del mixer.
- El motor aplica los ajustes de mezcla por ID de pista con rampas cortas. Los faders y los cambios de orden conservan la reproducción en curso. Los medidores muestran pico y RMS, con clipping por canal y en el maestro.

| Comprobación | Resultado |
| --- | --- |
| Formato, `cargo check`, Clippy con `-D warnings` y compilación de Windows | Correctos. El ejecutable muestra `SoundEdiThor 0.1.0`. |
| `cargo test --workspace --locked --offline --jobs 1` | 61 pruebas sin hardware. Cubren las rampas de fader y paneo, mute, solo, continuidad de las voces, clipping de la suma, IDs de medición y navegación entre mixer y editor. |
| `cargo test --workspace --locked --offline --jobs 1 device_smoke -- --ignored --nocapture` | Realtek/WASAPI reprodujo dos pistas a 44,1 y 48 kHz. Se verificaron sus niveles independientes, solo con paneo a la derecha y los medidores de pista con master en silencio. El controlador reportó cero interrupciones durante la prueba. |
| Ventana nativa | Mixer y Arrangement visibles a 1366 × 768. Se comprobaron los controles M y S, el regreso al editor y la expansión del mixer a 970 × 720 con la interfaz al 150 %. Las instancias de prueba se cerraron. |

La [guía de mezcla](README.md#mezclar-pistas) explica cómo reproducir dos pistas, ajustar sus niveles y comprobar el master.

## Batch 08 · Arrangement verificado

- El **Arrangement** admite hasta 16 pistas con instrumento, nombre y color, y clips de batería y notas. Los clips se pueden colocar, mover, duplicar, redimensionar, editar y borrar. La línea de tiempo admite snap, zoom, desplazamiento y regiones de loop.
- **Sequencer** y **Piano Roll** tienen accesos fijos. El Browser cambia el sonido seleccionado sin cambiar la vista de edición. Abrir un clip selecciona su patrón y el editor correspondiente.
- En **Pattern** suenan los patrones activos de los dos editores. En **Song** se reproducen los clips de la línea de tiempo con el instrumento de cada pista. El arreglo y los patrones se conservan durante la sesión.

| Comprobación | Resultado |
| --- | --- |
| Formato, `cargo check`, Clippy con `-D warnings` y compilación de Windows | Correctos. El ejecutable muestra `SoundEdiThor 0.1.0`. |
| `cargo test --workspace --locked --offline --jobs 1` | 55 pruebas sin hardware. Cubren IDs al reordenar, compatibilidad de pistas, referencias de clips, arrastre y redimensionado, navegación independiente, sincronía por muestras y repetición de una región a tempo fraccionario por muestra. |
| `cargo test --workspace --locked --offline --jobs 1 device_smoke -- --ignored --nocapture` | Realtek/WASAPI reprodujo clips de batería y sintetizador en Song a 44,1 y 48 kHz, con cero interrupciones reportadas y sin clipping en las lecturas de esa prueba. |
| Ventana nativa | A 1366 × 768 se colocaron dos clips, se cambió el sonido en el Browser con el Piano Roll abierto y se abrió el clip melódico desde el arreglo. A 970 × 720 y escala del 150 % se verificaron las pestañas fijas y la expansión del editor. Las ventanas de prueba se cerraron. |

La [guía del Arrangement](README.md#organizar-patrones-en-el-arrangement) describe cómo montar un ritmo y una melodía, probar el cambio de modo y repetir una región.

El usuario probó el arreglo e indicó que la navegación mejoró con los editores independientes.

## Batch 07 · Piano Roll verificado

- Patrón melódico de cuatro compases con hasta 256 notas, editadas con una resolución de 960 ticks por negra. El editor incluye teclado vertical, selección múltiple, operaciones de notas, velocity, snap y zoom por eje.
- La melodía se reproduce junto a Kinetik Drums. Cambiar de sintetizador conserva las notas y cambia el timbre. El patrón se conserva durante la sesión. El arreglo, el guardado y la captura de interpretación tienen sus propios batches.
- La [guía del Piano Roll](README.md#crear-una-melodía-en-piano-roll) describe una prueba manual de edición, previsualización, sincronía y liberación al perder el foco.

| Comprobación | Resultado |
| --- | --- |
| Formato, `cargo check`, Clippy con `-D warnings` y compilación de Windows | Correctos. El ejecutable muestra `SoundEdiThor 0.1.0`. |
| `cargo test --workspace --locked --offline --jobs 1` | 49 pruebas sin hardware. Incluyen arrastre, borrado, selección múltiple, portapapeles, IDs, velocity, liberación al perder el foco y sincronía al pausar y repetir. |
| `cargo test --workspace --locked --offline --jobs 1 device_smoke -- --ignored --nocapture` | Realtek/WASAPI produjo señal de la melodía con el patrón de batería y previsualizó notas con el transporte detenido a 44,1 y 48 kHz. Las lecturas de la melodía mostraron cero interrupciones reportadas y cero clipping. |
| Ventana nativa | Cuadrícula visible a 1366 × 768 y a 970 × 720 con escala de interfaz al 150 %. Se comprobaron el menú **Controls** y la expansión del editor. Las ventanas de prueba se cerraron. |

## Ajustes del secuenciador tras el Batch 06

Se incorporó el clic derecho para borrar un paso y `Shift` + clic para editar velocity. **Manage → Clear all steps** vacía el patrón actual con una opción de deshacer. **New blank pattern** y **New from starter beat** crean patrones independientes. Una marca sobre la rejilla indica el paso actual y, cuando el tono de diagnóstico está activo, el editor indica cómo volver a reproducir el patrón.

Pasaron formato, `cargo check`, Clippy con `-D warnings` y 42 pruebas sin hardware. Las nuevas pruebas simulan los clics y cubren el borrado, la recuperación de pasos ocultos y la creación de una copia del ritmo inicial. Windows impidió sustituir el binario habitual, por lo que se verificó `soundedithor-sequencer.exe` a partir del ejecutable recién enlazado.

El usuario probó los ajustes del secuenciador y el glide del 808 antes del Batch 07 e indicó que ambos funcionaron bien.

## Batch 06 · Sintetizadores y presets verificados

- **Sub Core 808** con prioridad de última nota y glide al superponer o devolver notas, **Astra Synth** con polifonía configurable y **Graphite Atmos** con capas y modulación estéreo.
- Treinta presets de fábrica. Los presets de usuario se guardan, duplican, renombran y restauran desde la aplicación. El inspector consume metadatos tipados y el teclado permite previsualizar con ratón o teclas.

| Comprobación | Resultado |
| --- | --- |
| `cargo fmt --all -- --check`, `cargo check --workspace --locked --offline --jobs 1` y Clippy con `-D warnings` | Correctos. |
| `cargo test --workspace --locked --offline --jobs 1` | 40 pruebas sin hardware. Incluyen los 24 sonidos de sintetizador, seis kits, glide en notas superpuestas, límite de duración, polifonía y recuperación de presets. |
| `cargo test --workspace --locked --offline --jobs 1 device_smoke -- --ignored --nocapture` | Realtek/WASAPI recibió señal de los tres sintetizadores a 44,1 y 48 kHz con transporte detenido. Las seis pruebas de nota volvieron al silencio al soltarla. |
| Ventana nativa | Catálogo accesible y secuenciador visible a 1366 × 768 y a 970 × 720 con escala al 150 %. |

La [guía de sintetizadores](README.md#tocar-sintetizadores-y-guardar-presets) explica cómo probar el glide, tocar acordes y guardar un preset propio.

## Batch 05 · Secuenciador de pasos verificado

- Patrones Kinetik de 16, 32 y 64 pasos, activación individual, velocity, swing, mute, solo y selección de canal. **Manage** permite crear, duplicar, copiar, pegar y eliminar. El patrón inicial **Starter pattern** se reproduce con **Play**.
- El motor dispara golpes dentro del bloque en el frame calculado y publica el paso para la rejilla. El secuenciador conserva su fase al pausar y sigue el tempo y el loop del transporte. Los patrones son de sesión.
- La pestaña **Pads** conserva la previsualización manual. El tono de 220 Hz se activa con **Audio → Test tone**.

| Comprobación | Resultado |
| --- | --- |
| `cargo fmt --all -- --check`, `cargo check --workspace --locked --offline --jobs 1` y Clippy con `-D warnings` | Correctos. |
| `cargo test --workspace --locked --offline --jobs 1` | 34 pruebas sin hardware. Incluyen timing de swing a 44,1 y 48 kHz, duración de los tres patrones, continuidad al pausar, mute/solo, velocity y gestión de patrones. |
| `cargo test --workspace --locked --offline --jobs 1 device_smoke -- --ignored --nocapture` | Realtek/WASAPI reprodujo un golpe secuenciado en el primer paso. El patrón activo se recuperó al reabrir a 44,1 y 48 kHz, con el transporte detenido. |
| Ventana nativa | Rejilla de 16 pasos y controles visibles a 1366 × 768. A 970 × 720 y escala al 150 %, el menú Pattern agrupa los controles y el editor expandible da más espacio a la rejilla. |

La [guía del secuenciador](README.md#crear-un-patrón-de-batería) describe la prueba manual.

### Prueba manual del usuario

- En las capturas de Realtek a 48 kHz estéreo y con 480 frames de búfer, **Load** marcó 15,2 % a 120 BPM y 17,6 % a 145 BPM. Ambas capturas mostraron cero interrupciones reportadas por el controlador.
- El usuario recordó un pico aproximado de 27–30 % al subir a 145 BPM y añadir golpes a más canales. Indicó que el patrón se reprodujo bien. El pico es una estimación de la prueba manual y las cifras describen la carga del callback.

## Batch 04 · Kinetik Drums verificado

- Diez pads procedurales con 24 voces, velocidad, panorama, ocho parámetros por pad, restauración y choke de hi-hats. La UI permite dispararlos desde el editor con el ratón y con las teclas `1` a `0`.
- Los golpes pasan por CPAL y el control maestro aunque el transporte esté detenido. Los parámetros se aplican al siguiente golpe y se conservan durante la sesión.
- La captura aportada por el usuario al cierre del Batch 03 mostró en **Audio** una salida Realtek de 48 kHz, dos canales `f32`, 480 frames y cero interrupciones reportadas en ese momento. Se usó como referencia para la regresión del dispositivo.

| Comprobación | Resultado |
| --- | --- |
| `cargo fmt --all -- --check`, `cargo check --workspace --locked --offline --jobs 1` y Clippy con `-D warnings` | Correctos. |
| `cargo test --workspace --locked --offline --jobs 1` | 29 pruebas sin hardware. Incluyen los diez pads a 44,1 y 48 kHz, diferencia entre formas de onda, límites de salida, parámetros, velocidad, panorama, choke, reutilización de voces y orden de teclas. |
| `cargo test --workspace --locked --offline --jobs 1 device_smoke -- --ignored --nocapture` | Realtek/WASAPI recibió un golpe de Kinetik con panorama a la izquierda y el transporte detenido. También pasaron reproducción, pausa, parada y reapertura a 44,1 y 48 kHz. |
| Ventana nativa | Diez pads e inspector visibles a 1366 × 768. Rejilla e inspector adaptados con desplazamiento vertical a 970 × 720 con escala al 150 %. |

La [guía de pads](README.md#tocar-kinetik-drums) permite repetir la prueba manual y comparar los tres bombos y el choke de hi-hats.

### Prueba manual del usuario

- En Realtek a 48 kHz con un búfer de 480 frames, el usuario observó alrededor de 12 % en **Load** al alternar bombo y caja y entre 20 y 35 % al disparar muchos pads casi a la vez. No oyó cortes durante la prueba. Son lecturas aproximadas de la carga del callback en ese momento. Se conservan como referencia para futuras mediciones de rendimiento.
- Los hi-hats cerrado y abierto se perciben como futuristas y alejados de un plato acústico. El usuario también señaló la caja como otro sonido que le interesa pulir. Queda anotada la idea de explorar un kit más acústico después, con especial atención al ataque, al ruido filtrado y a las colas. El secuenciador de pasos sigue siendo el próximo batch.

## Batch 03 · Primitivas DSP verificadas

- `soundedithor-dsp` reúne osciladores, LFO, ruido con semilla, ADSR y envolvente de pitch. Incluye filtros resonantes, bloqueador de DC, saturación, delay fraccionario, interpolación, rampas, gestión de ganancia y asignación de voces.
- El tono de prueba y el metrónomo usan los osciladores y rampas compartidos en el callback de reproducción. La ganancia maestra conserva continuidad al retomar una transición.

### Comprobaciones

| Comprobación | Resultado |
| --- | --- |
| `cargo fmt --all -- --check` | Correcto. |
| `cargo check --workspace --locked --offline --jobs 1` | Correcto. |
| `cargo clippy --workspace --all-targets --locked --offline --jobs 1 -- -D warnings` | Correcto. |
| `cargo test --workspace --locked --offline --jobs 1` | 24 pruebas sin hardware. Incluyen 15 de DSP para estabilidad, respuesta del filtro, tiempos de envolvente, retraso, ruido, voces y aliasing. |
| `cargo test --locked --offline -p soundedithor-dsp --test aliasing -- --nocapture` | En 12 casos en total a 44,1 y 48 kHz, la sierra redujo el residuo de 10,85 a 18,02 dB y la cuadrada de 14,10 a 29,40 dB frente a las ondas sin corrección. |
| `cargo test --workspace --locked --offline --jobs 1 device_smoke -- --ignored --nocapture` | El motor integrado produjo muestras estéreo con Realtek/WASAPI. Pasaron pausa, parada y reapertura a 44,1 y 48 kHz. |
| Ejecutable de Windows | Compiló y mostró `SoundEdiThor 0.1.0`. La ventana abrió con el transporte habilitado a 1366 × 768 y a 970 × 720 con la interfaz al 150 %. |

La prueba de aliasing usa 1024 muestras coherentes por caso y compara la fracción de potencia AC que queda fuera de los armónicos previstos. Mide las componentes plegadas que se distinguen de esos armónicos. La [guía de validación](README.md#validación) incluye los comandos para repetirla.

## Batch 02 · Audio básico verificado en Windows

- El transporte reproduce un tono de 220 Hz y un metrónomo opcional. La posición sigue las muestras procesadas. Play, Pause, Stop, tempo, región de loop de cuatro compases y ganancia maestra actúan sobre el motor.
- La salida CPAL adapta PCM estéreo `f32` al formato y canales del dispositivo. El hilo de gestión reconstruye la salida al cambiar el dispositivo predeterminado, invalidarse el stream o solicitar una reconexión desde la UI.
- Se publican pico y RMS por canal, clipping, posición, carga del callback e interrupciones que notifique el backend. La posición no compensa la latencia del dispositivo.

### Comprobaciones

| Comprobación | Resultado |
| --- | --- |
| `cargo fmt --all -- --check` | Correcto. |
| `cargo check --workspace --locked --offline --jobs 1` | Correcto. |
| `cargo clippy --workspace --all-targets --locked --offline --jobs 1 -- -D warnings` | Correcto. |
| `cargo test --workspace --locked --offline --jobs 1` | Nueve pruebas automáticas sin hardware. Cubren reloj a 44,1 y 48 kHz, pausa, parada, vueltas de loop, conversión PCM, silencio y regresiones de interfaz. |
| `cargo test --workspace --locked --offline --jobs 1 device_smoke -- --ignored --nocapture` | En WASAPI y auriculares Realtek, el callback entregó muestras estéreo `f32` y reportó niveles reales. Pasaron pausa, parada y reapertura a 44,1 y 48 kHz. |
| Ventana nativa | Transporte disponible a 1366 × 768 y con la interfaz al 150 % en una ventana de 970 × 720. |

WASAPI usó un búfer de 441 frames a 44,1 kHz y de 480 frames a 48 kHz al solicitar 256 frames. El valor es el informado por el dispositivo, sin inferir latencia de extremo a extremo. Se verificó la reapertura controlada cambiando la configuración del stream. La desconexión física queda pendiente de una prueba dedicada. Consulta [README.md](README.md#reproducir-el-tono-de-prueba) para reproducir el flujo.

## Batch 01 · Verificado en Windows

- Ventana nativa con egui y eframe 0.38.1, renderer `wgpu` y soporte de accesibilidad AccessKit. Tema oscuro, wordmark propio, cabeceras compactas, cuadrícula y estados vacíos basados en el mockup.
- Barra superior de vista, navegador, arreglo, editor e inspector. Los divisores admiten arrastre, foco con `Tab` y ajuste con flechas. El editor se puede expandir y restaurar, y los paneles laterales se pueden ocultar e intercambiar.
- Preferencias versionadas de dimensiones, visibilidad, expansión, orden y escala. Los valores fuera de rango se ajustan y los datos ilegibles vuelven a los valores iniciales.

### Comprobaciones

| Comprobación | Resultado |
| --- | --- |
| `cargo fmt --all -- --check` | Correcto. |
| `cargo check --workspace --locked --offline --jobs 1` | Correcto. |
| `cargo clippy --workspace --all-targets --locked --offline --jobs 1 -- -D warnings` | Correcto. |
| `cargo test --workspace --locked --offline --jobs 1` | Seis pruebas, incluidos arrastre y ajuste con teclado mediante eventos egui, atajos de paneles, adaptación del espacio y lectura de preferencias. |
| Arranque nativo `wgpu` | Captura del área cliente a 1366 × 768 con los paneles iniciales. |
| Reapertura nativa | A 1480 × 780 se cargó una configuración de prueba al 115 %, con el navegador a la derecha, inspector oculto y dimensiones modificadas. El cierre conservó los valores. |

Para la primera compilación de la interfaz se usó un trabajo y se omitieron los símbolos de depuración durante la verificación. El contraste calculado del texto secundario sobre el fondo elevado es 5,82:1. La prueba nativa cubrió arranque y restauración de un archivo de preferencias de prueba. La interacción de teclado y ratón se verificó mediante eventos de egui. La [guía de validación manual](README.md#validación) describe cómo repetir el flujo.

## Batch 00 · Verificado localmente

- Workspace Cargo de edición 2024 con `soundedithor-app`, `Cargo.lock` y ejecutable de arranque versionado en 0.1.0.
- Configuración local de dos jobs e incremental en el perfil de desarrollo.
- Especificación maestra conservada íntegra. Arquitectura, roadmap, reglas de trabajo, sistema de diseño y mockup documentados.

### Entorno comprobado

Windows x64, compilación 26300, 12 procesadores lógicos visibles y aproximadamente 7,9 GB disponibles para el cálculo de memoria de .NET. El valor es un dato del entorno y no una medición del producto. Se usaron Rust y Cargo 1.100.1 para `x86_64-pc-windows-msvc`, MSVC 14.44.35207 y Windows SDK 10.0.22621.0 de instalaciones existentes. Rust y el enlazador se incorporaron al entorno del proceso de verificación.

### Comprobaciones

| Comprobación | Resultado |
| --- | --- |
| `cargo generate-lockfile --offline` | Generó el lockfile sin dependencias externas. |
| `cargo check --workspace --locked --offline` | Correcto. |
| `cargo fmt --all -- --check` | Correcto. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Correcto. |
| `cargo test --workspace --locked --offline` | Correcto. El workspace todavía tiene cero pruebas automatizadas. |
| `cargo run --locked --offline -p soundedithor-app` | Terminó correctamente e imprimió `SoundEdiThor 0.1.0`. |

La validación manual se puede repetir desde una consola nativa x64 siguiendo [README.md](README.md).

## Siguiente batch

Batch 07, pendiente de autorización. Incorporará el piano roll. El [roadmap](ROADMAP.md) contiene sus criterios de aceptación.
