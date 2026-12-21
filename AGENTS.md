# Desarrollo de SoundEdiThor

- Usa `MASTER_SPEC.md` como fuente de requisitos, `ROADMAP.md` para el alcance de cada batch y `PROGRESS.md` para el estado verificado.
- Trabaja exclusivamente en el batch autorizado. Al terminar, valida, actualiza la documentación, crea un commit independiente y espera autorización para iniciar el siguiente.
- Mantén el workspace compilable. Prioriza Rust estable en Windows 11 y añade dependencias a medida que se necesiten.
- Cargo usa como máximo dos trabajos mediante `.cargo/config.toml`. Si hay presión de memoria, usa `--jobs 1`. Prioriza `cargo check`, conserva la caché incremental y ejecuta compilaciones y pruebas pesadas de forma secuencial.
- Trabaja sin agentes paralelos. Evita builds release innecesarios y benchmarks prolongados sin autorización. Cierra los procesos de prueba que inicies y conserva la configuración global de Windows.
- Mantén el procesamiento de audio separado de la UI. El callback usa estructuras preasignadas y comunicación acotada. Deja las asignaciones, los locks bloqueantes, el I/O y el análisis espectral fuera del callback.
- Usa identificadores persistentes para las entidades musicales. Centraliza el estilo y el texto visible. Muestra exclusivamente controles que tengan una función disponible.
- Registra las comprobaciones, el procedimiento manual y las limitaciones verificadas. Conserva los requisitos aplazados en la especificación y el roadmap.
