# SoundEdiThor

Estación de trabajo de audio de escritorio para Windows, escrita en Rust y centrada en la síntesis procedural. La versión de desarrollo es **0.1.0**. Puedes crear ritmos y melodías, y combinarlos en el **Arrangement**.

## Compilar y ejecutar en Windows

Usa Rust estable con el target `x86_64-pc-windows-msvc`, MSVC Build Tools, un SDK de Windows y un adaptador compatible con `wgpu`. Abre una consola **x64 Native Tools Command Prompt** con Cargo disponible y ejecuta desde la raíz del repositorio:

```text
cargo check --workspace --locked
cargo run --locked -p soundedithor-app
```

Cargo descarga dependencias durante la primera compilación. Con la caché preparada puedes añadir `--offline`. La aplicación se ejecuta localmente. Cargo limita la compilación a dos trabajos y usa compilación incremental en desarrollo. Usa `--jobs 1` si necesitas reducir el consumo de memoria.

Para consultar la versión desde la consola, ejecuta `cargo run --locked -p soundedithor-app -- --version`.

## Crear un patrón de batería

1. Abre **Sequencer** en el editor inferior. **Starter beat** es un ritmo de ejemplo editable. Para empezar con una pista de la canción, crea una pista **Kinetik Drums** y usa **New clip**. Selecciona **Pattern** y pulsa **Play** para escuchar el ritmo abierto con **Test tone** desactivado en **Audio**. El clic izquierdo alterna una celda, el clic derecho borra el paso y `Shift` + clic abre el control **Velocity**.
2. Elige **16**, **32** o **64 steps**. Cada grupo de cuatro pasos representa un pulso. **Swing** retrasa los pasos alternos. **M** silencia el canal y **S** activa solo. Los cambios de canal se aplican a los golpes siguientes.
3. En **Manage**, elige **New blank pattern** para empezar de cero o **New from starter beat** para abrir otra copia del ritmo de ejemplo. **Clear all steps** vacía el patrón actual, incluidos los pasos ocultos. **Undo clear steps** permite recuperar el contenido previo antes de editar el patrón. El mismo menú permite duplicar, copiar, pegar y eliminar patrones.

La marca violeta sobre la primera fila indica el paso actual. El relleno violeta de las celdas indica los golpes programados. El patrón repite según su longitud. **Loop** controla el regreso del transporte al primer compás después del cuarto. En una vista estrecha, abre **Pattern** para ver los controles. Amplía el editor o desplaza la rejilla para ver más canales y pasos. Los patrones se conservan durante la sesión.

## Tocar Kinetik Drums

1. Abre **Sequencer** y activa **Pads**. Elige **Kinetik Drums** en el **Browser** para ver sus parámetros. Haz clic en los pads o usa las teclas `1` a `0`. Puedes tocarlos con el transporte detenido. Si estás editando un valor, termina la edición o haz clic en un pad para volver al teclado de la batería.
2. Ajusta **Velocity** en el editor y los ocho parámetros del pad seleccionado en **Inspector**. Los cambios se aplican al siguiente golpe. **Reset pad** restaura los ajustes originales del pad.
3. Pulsa `7` para el hi-hat abierto e inmediatamente `6` para el cerrado. El cerrado corta la cola del abierto con un fundido breve. Prueba también `1`, `2` y `3` para comparar los tres bombos y `9` y `0` para oír el tom y la percusión metálica.

En una ventana pequeña puedes ampliar el editor con **Expand editor** o desplazar la rejilla de pads. Usa **Master** para ajustar el nivel de escucha.

## Tocar sintetizadores y guardar presets

1. Abre **Piano Roll** y elige **Sub Core 808**, **Astra Synth** o **Graphite Atmos** en el **Browser** o en **Controls**. Activa **Keys** para tocar con el ratón. Las teclas `A W S E D F T G Y H U J K` funcionan en ambas vistas. **Octave** cambia el registro del teclado del ordenador. Puedes tocar con el transporte detenido o sobre un patrón en marcha.
2. Para escuchar el glide monofónico, elige **Gliding Sub**, mantén `A`, pulsa `G` y suelta `G` antes de soltar `A`. El tono debe deslizarse a la segunda nota y luego volver a la primera mientras siga pulsada. En **Astra Synth** y **Graphite Atmos**, prueba `A`, `D` y `G` a la vez.
3. Cambia el preset desde el editor y ajusta sus parámetros en **Inspector**. Vuelve a tocar para oír los cambios. El bajo conserva el timbre de la voz que está sosteniendo durante un enlace legato. Para los kits de Kinetik, el selector de presets está en **Inspector**.
4. En **Preset actions**, **Save as user preset** guarda tus ajustes, **Duplicate preset** copia el preset seleccionado y **Restore preset** vuelve a sus parámetros guardados. Para un preset de usuario, **Save changes** actualiza los valores y **Rename preset** permite cambiar el nombre. Los presets de usuario vuelven a aparecer al abrir la aplicación.

## Crear una melodía en Piano Roll

1. Elige **Astra Synth** en **Browser** y abre **Piano Roll**. Haz clic en el teclado vertical para escuchar notas. Haz clic en una celda vacía para añadir una nota y clic derecho para borrarla. Arrastra desde el cuerpo para moverla o desde el borde derecho para cambiar su duración.
2. Usa `Shift` + clic o arrastra un marco desde un espacio vacío para seleccionar varias notas. Ajusta **Velocity** para cambiar la intensidad de la selección. El menú **Notes** permite copiar, pegar, duplicar, cuantizar los inicios y borrar. Para pegar en otra posición, haz clic en la regla superior y luego usa `Ctrl+V`.
3. Ajusta **Snap** entre negra y semifusa, o elige **Off** para editar libremente. **Time** y **Pitch** controlan los dos ejes del zoom. Usa la rueda para desplazarte verticalmente o `Shift` + rueda para hacerlo horizontalmente. En una ventana estrecha, abre **More** o amplía la vista con **Expand editor**.
4. Selecciona **Pattern** y pulsa **Play** con **Test tone** desactivado para escuchar la melodía de cuatro compases. Para escucharla junto a la batería, coloca ambos patrones en el Arrangement y cambia a **Song**. Mantén una tecla de nota y cambia el foco a otra ventana para comprobar que se suelta la nota de previsualización.

El selector **Melody** permite crear y elegir patrones de hasta 256 notas durante la sesión. Cada pista conserva su propio timbre. Selecciona su cabecera en el Arrangement para ajustar el instrumento en **Inspector**.

## Organizar patrones en el Arrangement

1. En **Arrangement → Add track**, crea una pista **Kinetik Drums** y otra **Astra Synth**. Selecciona un punto vacío de cada pista y pulsa **New clip** o haz doble clic en el hueco para crear y abrir un patrón vacío. Programa los golpes en **Sequencer** y dibuja las notas en **Piano Roll**.
2. Abre un clip con doble clic para volver a editarlo. Haz clic en la cabecera de una pista para ajustar su sonido en **Inspector**. Puedes crear dos pistas **Astra Synth** y dar un preset distinto a cada una. El **Browser** sirve para explorar sonidos y el menú **Track** permite renombrar, recolorear, reordenar y cambiar el instrumento de una pista.
3. Usa **Place pattern** para elegir un patrón existente y colocarlo en un hueco, o **Clip → Duplicate linked clip** para repetirlo. Las copias vinculadas comparten las ediciones del patrón. Para crear una variación, selecciona una copia y elige **Clip → Make unique** antes de editarla. Arrastra un clip para moverlo o su borde derecho para que el patrón se repita hasta el nuevo final.
4. Programa juntos el bombo, la caja y los platos. Si quieres moverlos o mezclarlos por separado, usa **Clip → Split pads into tracks** en el clip de batería. Los clips resultantes quedan en pistas propias y conservan la posición y la duración del original.
5. En **Timeline**, ajusta **Snap** y el zoom temporal. Usa la regla para situar el cursor en **Song** o arrastra con `Shift` para marcar una región. Selecciona **Song** y pulsa **Play** para escuchar el arreglo. Activa **Loop** para repetir la región marcada. Usa **Pattern** para escuchar solo el patrón del editor abierto. En una ventana estrecha, encuentra los controles del Arrangement en **More**.

El arreglo se conserva durante la sesión. Esta versión admite 16 pistas activas y clips de patrones de batería y notas. El guardado de proyectos y la grabación desde el teclado están previstos en los batches 11 y 12.

## Mezclar pistas

1. Coloca clips en dos pistas y elige **Song**. Abre **Mixer** en la barra superior o con `Ctrl+4`. En una vista estrecha está en **View**. **Expand mixer** da más espacio a las tiras y **Editor** vuelve a la pestaña de edición anterior.
2. Pulsa **Play**. Ajusta el fader de una pista en dB y mueve **Pan** a ambos extremos. Los dos medidores muestran el RMS con una barra y el pico con una marca. **Clip** se enciende si un lado llega a 0 dBFS. Usa **M** para silenciar una pista y **S** para escucharla en solo. Puedes activar solo en varias pistas. Una pista silenciada sigue en silencio aunque tenga solo.
3. El **Master** queda a la derecha. Ajusta su fader, paneo o mute y comprueba que los medidores de pista sigan mostrando la señal que entra al maestro. El control superior **Master** comparte su ganancia y mute. En **Pattern**, la reproducción y la previsualización pasan directamente por el maestro.

El mixer conserva los ajustes de cada pista durante la sesión. La cadena de efectos está prevista en el Batch 10.

## Reproducir el tono de prueba

- Activa **Test tone** en **Audio** y pulsa **Play** o `Space` para escuchar el tono de diagnóstico de 220 Hz. Desactívalo para volver a escuchar el patrón. **Pause** conserva la posición y **Stop** regresa al primer compás. El medidor muestra el pico y RMS de la salida. El control **Master** ajusta el nivel.
- **Click** activa el metrónomo. Puedes editar **BPM** y activar **Loop** para repetir cuatro compases en **Pattern** o la región marcada en **Song**.
- **Audio** muestra el dispositivo predeterminado de Windows, la frecuencia, el formato y los datos de búfer disponibles. Permite solicitar 44,1 o 48 kHz y un tamaño de búfer. Si el dispositivo rechaza la solicitud, se usa su configuración compatible y el menú muestra el ajuste aplicado. **Reconnect audio** abre de nuevo la salida y deja el transporte detenido.

## Distribución de paneles

- Usa **Browser**, **Editor** e **Inspector** en la barra superior o `Ctrl+1`, `Ctrl+2` y `Ctrl+3`. En una ventana estrecha los controles se agrupan en **View**.
- Arrastra los divisores para cambiar el ancho o la altura. También puedes enfocarlos con `Tab` y ajustar con las flechas. Mantén pulsado `Shift` para un ajuste fino.
- Pulsa **Expand editor** o `Ctrl+Shift+E` para ocupar el área de trabajo. Usa **Restore layout** o el mismo atajo para volver a la distribución anterior.
- **View** permite intercambiar los paneles laterales, ajustar la escala o restablecer la distribución. La aplicación conserva las preferencias al cerrar y reabrir.

## Validación

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Los comandos de formato y análisis requieren los componentes `rustfmt` y `clippy`. Para la prueba manual, abre la aplicación, redimensiona los divisores, oculta el inspector, expande y restaura el editor. Cierra y vuelve a abrir para confirmar las dimensiones y la visibilidad. Repite con una ventana de 1366 × 768 y con otra mayor. Cambia la escala desde **View** y verifica que el área central y los controles sigan accesibles. **Reset layout** devuelve los valores iniciales.

Para probar el audio en Windows, abre la aplicación, pulsa **Play**, verifica el tono y el medidor y cambia el nivel maestro. Prueba **Pause**, **Stop**, el metrónomo y un ciclo de cuatro compases. Solicita las dos frecuencias y el búfer en **Audio** y comprueba la configuración aplicada. La prueba automatizada del dispositivo emite un tono breve a bajo nivel y se ejecuta por separado con `cargo test --locked -p soundedithor-audio device_smoke -- --ignored --nocapture`.

Para validar las primitivas DSP sin abrir un dispositivo ni la ventana, ejecuta `cargo test --locked -p soundedithor-dsp`. Usa `cargo test --locked -p soundedithor-dsp --test aliasing -- --nocapture` para ver la medición de aliasing de sierra y cuadrada.

Ejecuta `cargo test --locked -p soundedithor-instruments` para validar los diez sonidos sin hardware. La prueba `device_smoke` también verifica un golpe de Kinetik con panorama a la izquierda y el transporte detenido.

`cargo test --locked -p soundedithor-sequencer` comprueba longitud, swing, velocity y mute/solo. La prueba del motor verifica el frame de inicio de un paso dentro de un bloque y la continuidad tras pausar. `device_smoke` comprueba también un golpe programado con el transporte en marcha.

Las pruebas de `soundedithor-instruments` verifican la salida de los 24 presets de sintetizador, diferencias entre los seis kits, glide con notas superpuestas, límite de duración y polifonía. `device_smoke` comprueba los tres sintetizadores con la salida real en Windows.

## Documentación

- [Especificación maestra](MASTER_SPEC.md)
- [Roadmap y criterios por batch](ROADMAP.md)
- [Estado y comprobaciones](PROGRESS.md)
- [Arquitectura](ARCHITECTURE.md)
- [Sistema de diseño](DESIGN_SYSTEM.md)
- [Reglas de trabajo](AGENTS.md)
- [Registro de cambios](CHANGELOG.md)
- [Limitaciones conocidas](KNOWN_ISSUES.md)

## Licencia

El código fuente de SoundEdiThor se publica bajo la [licencia MIT](LICENSE). El mockup de referencia en `assets/branding/interface-reference.png` queda fuera del alcance de esta licencia.
