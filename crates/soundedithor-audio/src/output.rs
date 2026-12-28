use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, SampleFormat, StreamConfig, SupportedBufferSize, SupportedStreamConfig};
use rtrb::{Consumer, Producer, RingBuffer};
use soundedithor_instruments::{DrumHit, SynthEvent, SynthKind, SynthPatch};
use soundedithor_sequencer::{PatternPlayback, PianoPlayback, SUPPORTED_TRACKS, SongPlayback};

use crate::{
    engine::{Controls, Engine, MAX_BPM, MIN_BPM, PlaybackMode, Snapshot, Transport},
    mix::{MAX_FADER_GAIN, TrackMixes, merge_track_peaks},
};

const COMMAND_CAPACITY: usize = 16;
const SNAPSHOT_CAPACITY: usize = 32;
const PATTERN_CAPACITY: usize = 4;
const DEVICE_POLL: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutputSettings {
    pub sample_rate: Option<u32>,
    pub buffer_frames: Option<u32>,
}

#[derive(Debug)]
pub struct OutputInfo {
    pub device: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub sample_format: SampleFormat,
    pub fixed_buffer: Option<u32>,
    pub device_buffer: Option<u32>,
}

pub enum OutputStatus<'a> {
    Starting,
    Ready(&'a OutputInfo),
    Unavailable(&'a str),
}

struct Session {
    commands: Producer<Command>,
    patterns: Producer<Option<PatternPlayback>>,
    scores: Producer<Option<PianoPlayback>>,
    songs: Producer<Arc<SongPlayback>>,
    retired_songs: Consumer<Arc<SongPlayback>>,
    mixes: Producer<TrackMixes>,
    snapshots: Consumer<Snapshot>,
    info: OutputInfo,
    health: Arc<Health>,
}

enum Command {
    Transport(Transport),
    Seek(u32),
    Preview(DrumHit),
    Synth(SynthEvent),
    Audition(SynthKind, SynthPatch, u8, u8),
}

enum Connection {
    Starting,
    Ready(Session),
    Unavailable(String),
}

struct SharedControls {
    song_mode: AtomicBool,
    bpm: AtomicU16,
    looping: AtomicBool,
    metronome: AtomicBool,
    gain: AtomicU32,
    master_pan: AtomicU32,
    master_mute: AtomicBool,
}

impl SharedControls {
    fn new() -> Self {
        let initial = Controls::default();
        Self {
            song_mode: AtomicBool::new(initial.mode == PlaybackMode::Song),
            bpm: AtomicU16::new(initial.bpm),
            looping: AtomicBool::new(initial.looping),
            metronome: AtomicBool::new(initial.metronome),
            gain: AtomicU32::new(initial.gain.to_bits()),
            master_pan: AtomicU32::new(initial.master_pan.to_bits()),
            master_mute: AtomicBool::new(initial.master_mute),
        }
    }

    fn load(&self) -> Controls {
        Controls {
            mode: if self.song_mode.load(Relaxed) {
                PlaybackMode::Song
            } else {
                PlaybackMode::Pattern
            },
            bpm: self.bpm.load(Relaxed),
            looping: self.looping.load(Relaxed),
            metronome: self.metronome.load(Relaxed),
            gain: f32::from_bits(self.gain.load(Relaxed)),
            master_pan: f32::from_bits(self.master_pan.load(Relaxed)),
            master_mute: self.master_mute.load(Relaxed),
        }
    }
}

pub struct AudioOutput {
    request: SyncSender<OutputSettings>,
    updates: Arc<Mutex<Option<Connection>>>,
    controls: Arc<SharedControls>,
    connection: Connection,
    snapshot: Snapshot,
    pattern: Option<PatternPlayback>,
    pattern_dirty: bool,
    piano: Option<PianoPlayback>,
    piano_dirty: bool,
    song: Option<Arc<SongPlayback>>,
    song_dirty: bool,
    mix: TrackMixes,
    mix_dirty: bool,
}

impl AudioOutput {
    pub fn new(settings: OutputSettings) -> Self {
        let (request, receiver) = mpsc::sync_channel(1);
        let updates = Arc::new(Mutex::new(None));
        let controls = Arc::new(SharedControls::new());
        let worker_updates = Arc::clone(&updates);
        let worker_controls = Arc::clone(&controls);
        let worker = thread::Builder::new()
            .name("soundedithor-output".into())
            .spawn(move || run_worker(settings, receiver, &worker_updates, &worker_controls));
        let connection = match worker {
            Ok(_) => Connection::Starting,
            Err(error) => Connection::Unavailable(error.to_string()),
        };
        Self {
            request,
            updates,
            controls,
            connection,
            snapshot: Snapshot::default(),
            pattern: None,
            pattern_dirty: false,
            piano: None,
            piano_dirty: false,
            song: None,
            song_dirty: false,
            mix: [None; SUPPORTED_TRACKS],
            mix_dirty: false,
        }
    }

    pub fn update(&mut self) {
        if let Ok(mut update) = self.updates.try_lock()
            && let Some(connection) = update.take()
        {
            self.connection = connection;
            self.snapshot = Snapshot::default();
            self.pattern_dirty |= self.pattern.is_some();
            self.piano_dirty |= self.piano.is_some();
            self.song_dirty |= self.song.is_some();
            self.mix_dirty |= self.mix.iter().any(Option::is_some);
        }
        self.flush_pattern();
        self.flush_piano();
        self.flush_song();
        self.flush_mix();
        if let Connection::Ready(session) = &mut self.connection {
            let mut peak = [0.0_f32; 2];
            let mut clipping = false;
            let mut track_peaks = [None; SUPPORTED_TRACKS];
            for _ in 0..SNAPSHOT_CAPACITY {
                let Ok(mut snapshot) = session.snapshots.pop() else {
                    break;
                };
                for (held, level) in peak.iter_mut().zip(snapshot.peak) {
                    *held = held.max(level);
                }
                clipping |= snapshot.clipping;
                snapshot.peak = peak;
                snapshot.clipping = clipping;
                merge_track_peaks(&mut snapshot.track_meters, &track_peaks);
                track_peaks = snapshot.track_meters;
                self.snapshot = snapshot;
            }
        }
    }

    pub fn status(&self) -> OutputStatus<'_> {
        match &self.connection {
            Connection::Starting => OutputStatus::Starting,
            Connection::Ready(session) => OutputStatus::Ready(&session.info),
            Connection::Unavailable(error) => OutputStatus::Unavailable(error),
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.snapshot
    }

    pub fn transport(&mut self, state: Transport) -> bool {
        if state == Transport::Playing
            && !(self.flush_pattern() & self.flush_piano() & self.flush_song() & self.flush_mix())
        {
            return false;
        }
        self.send(Command::Transport(state))
    }

    pub fn seek(&mut self, tick: u32) -> bool {
        self.send(Command::Seek(tick))
    }

    pub fn set_song(&mut self, song: &Arc<SongPlayback>) {
        if self
            .song
            .as_ref()
            .is_none_or(|previous| !Arc::ptr_eq(previous, song))
        {
            self.song = Some(Arc::clone(song));
            self.song_dirty = true;
        }
        self.flush_song();
    }

    fn flush_song(&mut self) -> bool {
        if let Connection::Ready(session) = &mut self.connection {
            for _ in 0..PATTERN_CAPACITY {
                if session.retired_songs.pop().is_err() {
                    break;
                }
            }
            if self.song_dirty
                && let Some(song) = &self.song
            {
                self.song_dirty = session.songs.push(Arc::clone(song)).is_err();
            }
        }
        !self.song_dirty
    }

    pub fn set_mix(&mut self, mix: TrackMixes) {
        if self.mix != mix {
            self.mix = mix;
            self.mix_dirty = true;
        }
        self.flush_mix();
    }

    fn flush_mix(&mut self) -> bool {
        if self.mix_dirty
            && let Connection::Ready(session) = &mut self.connection
        {
            self.mix_dirty = session.mixes.push(self.mix).is_err();
        }
        !self.mix_dirty
    }

    pub fn set_pattern(&mut self, pattern: Option<PatternPlayback>) {
        if self.pattern != pattern {
            self.pattern = pattern;
            self.pattern_dirty = true;
        }
        self.flush_pattern();
    }

    fn flush_pattern(&mut self) -> bool {
        if self.pattern_dirty
            && let Connection::Ready(session) = &mut self.connection
        {
            self.pattern_dirty = session.patterns.push(self.pattern.clone()).is_err();
        }
        !self.pattern_dirty
    }

    pub fn set_piano(&mut self, piano: Option<&PianoPlayback>) {
        if self.piano.as_ref() != piano {
            self.piano = piano.cloned();
            self.piano_dirty = true;
        }
        self.flush_piano();
    }

    fn flush_piano(&mut self) -> bool {
        if self.piano_dirty
            && let Connection::Ready(session) = &mut self.connection
        {
            self.piano_dirty = session.scores.push(self.piano.clone()).is_err();
        }
        !self.piano_dirty
    }

    pub fn audition(&mut self, kind: SynthKind, patch: SynthPatch, note: u8, velocity: u8) -> bool {
        self.send(Command::Audition(kind, patch, note, velocity))
    }

    pub fn preview_drum(&mut self, hit: DrumHit) -> bool {
        self.send(Command::Preview(hit))
    }

    pub fn synth_event(&mut self, event: SynthEvent) -> bool {
        let sent = self.send(Command::Synth(event));
        if !sent
            && matches!(event, SynthEvent::Off { .. } | SynthEvent::ReleaseAll)
            && let Connection::Ready(session) = &self.connection
        {
            session.health.release_synth.store(true, Relaxed);
        }
        sent
    }

    fn send(&mut self, command: Command) -> bool {
        if let Connection::Ready(session) = &mut self.connection {
            !session.commands.is_abandoned() && session.commands.push(command).is_ok()
        } else {
            false
        }
    }

    pub fn set_controls(&self, controls: Controls) {
        self.controls
            .song_mode
            .store(controls.mode == PlaybackMode::Song, Relaxed);
        self.controls
            .bpm
            .store(controls.bpm.clamp(MIN_BPM, MAX_BPM), Relaxed);
        self.controls.looping.store(controls.looping, Relaxed);
        self.controls.metronome.store(controls.metronome, Relaxed);
        let gain = if controls.gain.is_finite() {
            controls.gain.clamp(0.0, MAX_FADER_GAIN)
        } else {
            0.0
        };
        self.controls.gain.store(gain.to_bits(), Relaxed);
        self.controls
            .master_pan
            .store(controls.master_pan.to_bits(), Relaxed);
        self.controls
            .master_mute
            .store(controls.master_mute, Relaxed);
    }

    pub fn reconfigure(&mut self, settings: OutputSettings) -> bool {
        if self.request.try_send(settings).is_ok() {
            self.connection = Connection::Starting;
            self.snapshot = Snapshot::default();
            true
        } else {
            false
        }
    }
}

#[derive(Default)]
struct Health {
    invalid: AtomicBool,
    xruns: AtomicU32,
    release_synth: AtomicBool,
}

struct ActiveStream {
    _stream: cpal::Stream,
    health: Arc<Health>,
}

fn run_worker(
    mut settings: OutputSettings,
    request: Receiver<OutputSettings>,
    updates: &Mutex<Option<Connection>>,
    controls: &Arc<SharedControls>,
) {
    let host = cpal::default_host();
    let mut stream: Option<ActiveStream> = None;
    let mut last_device = None;
    let mut refresh = true;
    loop {
        let device = host.default_output_device();
        let id = device.as_ref().and_then(|device| device.id().ok());
        let invalid = stream
            .as_ref()
            .is_some_and(|stream| stream.health.invalid.load(Relaxed));
        if refresh || invalid || id != last_device {
            publish(updates, Connection::Starting);
            drop(stream.take());
            last_device = id;
            let result = device
                .ok_or_else(|| "No default output device is available.".to_owned())
                .and_then(|device| open(&device, settings, controls));
            match result {
                Ok((active, session)) => {
                    stream = Some(active);
                    publish(updates, Connection::Ready(session));
                }
                Err(error) => publish(updates, Connection::Unavailable(error)),
            }
        }
        match request.recv_timeout(DEVICE_POLL) {
            Ok(next) => {
                settings = next;
                refresh = true;
            }
            Err(RecvTimeoutError::Timeout) => refresh = false,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn publish(updates: &Mutex<Option<Connection>>, connection: Connection) {
    if let Ok(mut update) = updates.lock() {
        *update = Some(connection);
    }
}

fn open(
    device: &cpal::Device,
    settings: OutputSettings,
    controls: &Arc<SharedControls>,
) -> Result<(ActiveStream, Session), String> {
    let default = device
        .default_output_config()
        .map_err(|err| err.to_string())?;
    let selected = preferred_config(device, settings, &default);
    let description = device.description().map_or_else(
        |_| "Default output".to_owned(),
        |info| info.name().to_owned(),
    );
    let first = open_config(
        device,
        &selected,
        settings.buffer_frames,
        controls,
        &description,
    );
    if first.is_ok()
        || selected.config() == default.config()
            && selected.sample_format() == default.sample_format()
    {
        return first;
    }
    open_config(
        device,
        &default,
        settings.buffer_frames,
        controls,
        &description,
    )
}

fn preferred_config(
    device: &cpal::Device,
    settings: OutputSettings,
    default: &SupportedStreamConfig,
) -> SupportedStreamConfig {
    if let Some(rate) = settings.sample_rate
        && rate != default.sample_rate()
        && let Ok(configs) = device.supported_output_configs()
        && let Some(selected) = configs
            .filter(|range| !range.sample_format().is_dsd())
            .filter_map(|range| range.try_with_sample_rate(rate))
            .min_by_key(|config| {
                (
                    config.channels() != default.channels(),
                    config.sample_format() != default.sample_format(),
                )
            })
    {
        return selected;
    }
    *default
}

fn open_config(
    device: &cpal::Device,
    supported: &SupportedStreamConfig,
    requested_buffer: Option<u32>,
    controls: &Arc<SharedControls>,
    name: &str,
) -> Result<(ActiveStream, Session), String> {
    let mut config = supported.config();
    let format = supported.sample_format();
    if let Some(frames) = requested_buffer
        && frames > 0
        && match supported.buffer_size() {
            SupportedBufferSize::Range { min, max } => (*min..=*max).contains(&frames),
            SupportedBufferSize::Unknown => true,
        }
    {
        config.buffer_size = BufferSize::Fixed(frames);
        if let Ok(opened) = build(device, config, format, controls, name) {
            return Ok(opened);
        }
        config.buffer_size = BufferSize::Default;
    }
    build(device, config, format, controls, name)
}

fn build(
    device: &cpal::Device,
    config: StreamConfig,
    format: SampleFormat,
    controls: &Arc<SharedControls>,
    name: &str,
) -> Result<(ActiveStream, Session), String> {
    let (commands, mut incoming) = RingBuffer::new(COMMAND_CAPACITY);
    let (patterns, mut incoming_patterns) = RingBuffer::new(PATTERN_CAPACITY);
    let (scores, mut incoming_scores) = RingBuffer::new(PATTERN_CAPACITY);
    let (songs, mut incoming_songs) = RingBuffer::new(PATTERN_CAPACITY);
    let (mut retirement, retired_songs) = RingBuffer::new(PATTERN_CAPACITY);
    let (mixes, mut incoming_mixes) = RingBuffer::new(PATTERN_CAPACITY);
    let (mut telemetry, snapshots) = RingBuffer::new(SNAPSHOT_CAPACITY);
    let health = Arc::new(Health::default());
    let callback_health = Arc::clone(&health);
    let error_health = Arc::clone(&health);
    let controls = Arc::clone(controls);
    let mut engine = Engine::new(config.sample_rate);
    let channels = usize::from(config.channels);
    let on_error = move |error: cpal::Error| match error.kind() {
        cpal::ErrorKind::Xrun => {
            error_health.xruns.fetch_add(1, Relaxed);
        }
        cpal::ErrorKind::RealtimeDenied => {}
        _ => error_health.invalid.store(true, Relaxed),
    };

    macro_rules! stream_for {
        ($sample:ty) => {
            device.build_output_stream::<$sample, _, _>(
                config,
                move |data, _| {
                    let start = Instant::now();
                    let controls = controls.load();
                    engine.set_mode(controls.mode, controls.bpm);
                    for _ in 0..PATTERN_CAPACITY {
                        // This producer is the only writer, so the consumer can only add space.
                        if retirement.slots() == 0 {
                            break;
                        }
                        let Ok(song) = incoming_songs.pop() else {
                            break;
                        };
                        if let Some(previous) = engine.set_song(song) {
                            let returned = retirement.push(previous);
                            debug_assert!(returned.is_ok());
                        }
                    }
                    for _ in 0..COMMAND_CAPACITY {
                        let Ok(command) = incoming.pop() else { break };
                        match command {
                            Command::Transport(state) => engine.command(state),
                            Command::Seek(tick) => engine.seek(tick, controls.bpm),
                            Command::Preview(hit) => engine.preview(hit),
                            Command::Synth(event) => engine.synth_event(event),
                            Command::Audition(kind, patch, note, velocity) => {
                                engine.audition(kind, patch, note, velocity)
                            }
                        }
                    }
                    if callback_health.release_synth.swap(false, Relaxed) {
                        engine.synth_event(SynthEvent::ReleaseAll);
                    }
                    let mut latest = None;
                    for _ in 0..PATTERN_CAPACITY {
                        let Ok(pattern) = incoming_patterns.pop() else {
                            break;
                        };
                        latest = Some(pattern);
                    }
                    if let Some(pattern) = latest {
                        engine.set_pattern(pattern);
                    }
                    let mut latest_score = None;
                    for _ in 0..PATTERN_CAPACITY {
                        let Ok(piano) = incoming_scores.pop() else {
                            break;
                        };
                        latest_score = Some(piano);
                    }
                    if let Some(piano) = latest_score {
                        engine.set_piano(piano);
                    }
                    let mut latest_mix = None;
                    for _ in 0..PATTERN_CAPACITY {
                        let Ok(mix) = incoming_mixes.pop() else {
                            break;
                        };
                        latest_mix = Some(mix);
                    }
                    if let Some(mix) = latest_mix {
                        engine.set_mix(mix);
                    }
                    let mut snapshot = engine.render(data, channels, controls, start);
                    snapshot.xruns = callback_health.xruns.load(Relaxed);
                    let _ = telemetry.push(snapshot);
                },
                on_error,
                Some(Duration::from_secs(2)),
            )
        };
    }
    let stream = match format {
        SampleFormat::I8 => stream_for!(i8),
        SampleFormat::I16 => stream_for!(i16),
        SampleFormat::I24 => stream_for!(cpal::I24),
        SampleFormat::I32 => stream_for!(i32),
        SampleFormat::I64 => stream_for!(i64),
        SampleFormat::U8 => stream_for!(u8),
        SampleFormat::U16 => stream_for!(u16),
        SampleFormat::U24 => stream_for!(cpal::U24),
        SampleFormat::U32 => stream_for!(u32),
        SampleFormat::U64 => stream_for!(u64),
        SampleFormat::F32 => stream_for!(f32),
        SampleFormat::F64 => stream_for!(f64),
        _ => return Err(format!("Output format {format} is not supported.")),
    }
    .map_err(|err| err.to_string())?;

    stream.play().map_err(|err| err.to_string())?;
    let info = OutputInfo {
        device: name.to_owned(),
        sample_rate: config.sample_rate,
        sample_format: format,
        channels: config.channels,
        fixed_buffer: match config.buffer_size {
            BufferSize::Fixed(frames) => Some(frames),
            BufferSize::Default => None,
        },
        device_buffer: stream.buffer_size().ok(),
    };
    Ok((
        ActiveStream {
            _stream: stream,
            health: Arc::clone(&health),
        },
        Session {
            commands,
            patterns,
            scores,
            songs,
            retired_songs,
            mixes,
            snapshots,
            info,
            health,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait_for(output: &mut AudioOutput, ready: impl Fn(&AudioOutput) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            output.update();
            if ready(output) {
                return;
            }
            if let OutputStatus::Unavailable(error) = output.status() {
                panic!("Audio output unavailable: {error}");
            }
            assert!(Instant::now() < deadline, "audio output did not respond");
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    #[ignore = "requires a default audio output and plays a quiet test tone"]
    fn device_smoke() {
        let mut output = AudioOutput::new(OutputSettings::default());
        output.set_controls(Controls {
            gain: 0.08,
            ..Default::default()
        });
        wait_for(&mut output, |output| output.snapshot().sample_rate > 0);
        if let OutputStatus::Ready(info) = output.status() {
            println!("Default output: {info:?}");
        }
        let drum = soundedithor_instruments::Drum::Classic808;
        assert!(output.preview_drum(DrumHit {
            drum,
            params: soundedithor_instruments::DrumParams {
                pan: -100.0,
                ..drum.defaults()
            },
            velocity: 65,
        }));
        wait_for(&mut output, |output| output.snapshot().peak[0] > 0.0);
        let preview = output.snapshot();
        assert_eq!(preview.state, Transport::Stopped);
        assert_eq!(preview.frames, 0);
        assert_eq!(preview.peak[1], 0.0);
        println!("Kinetik preview with transport stopped: {preview:?}");
        assert!(output.transport(Transport::Stopped));
        wait_for(&mut output, |output| output.snapshot().peak == [0.0; 2]);
        assert!(output.transport(Transport::Playing));
        wait_for(&mut output, |output| {
            output.snapshot().frames > 0 && output.snapshot().peak[0] > 0.0
        });
        println!("Playing: {:?}", output.snapshot());
        assert!(output.transport(Transport::Paused));
        wait_for(&mut output, |output| {
            output.snapshot().state == Transport::Paused
        });
        let paused_position = output.snapshot().frames;
        thread::sleep(Duration::from_millis(50));
        output.update();
        assert_eq!(output.snapshot().frames, paused_position);
        assert!(output.transport(Transport::Stopped));
        wait_for(&mut output, |output| {
            output.snapshot().state == Transport::Stopped && output.snapshot().frames == 0
        });

        use soundedithor_instruments::Drum;
        use soundedithor_sequencer::{Pattern, PatternId};
        let id = PatternId(1);
        let mut pattern = Pattern::empty(id);
        pattern.lane_mut(drum).toggle(0);
        let mut kit = Drum::ALL.map(Drum::defaults);
        kit[drum.index()].pan = -100.0;
        let drum_playback = PatternPlayback { pattern, kit };
        output.set_pattern(Some(drum_playback.clone()));
        wait_for(&mut output, |output| {
            output.snapshot().pattern_id == Some(id) && output.snapshot().peak == [0.0; 2]
        });
        assert!(output.transport(Transport::Playing));
        wait_for(&mut output, |output| {
            let snapshot = output.snapshot();
            snapshot.pattern_step == Some(0) && snapshot.peak[0] > 0.0 && snapshot.peak[1] == 0.0
        });
        println!(
            "Kinetik sequence at the first step: {:?}",
            output.snapshot()
        );

        for rate in [44_100, 48_000] {
            assert!(output.reconfigure(OutputSettings {
                sample_rate: Some(rate),
                buffer_frames: Some(256)
            }));
            wait_for(&mut output, |output| {
                output.snapshot().pattern_id == Some(id)
            });
            assert_eq!(output.snapshot().state, Transport::Stopped);
            let OutputStatus::Ready(info) = output.status() else {
                panic!("missing output info")
            };
            println!("Requested {rate} Hz / 256 frames: {info:?}");
            use soundedithor_instruments::{PresetValue, SynthKind, SynthParam, factory_presets};
            for kind in SynthKind::ALL {
                let PresetValue::Synth { mut patch, .. } = factory_presets(Some(kind))[0].value
                else {
                    panic!("expected a synth preset");
                };
                patch.set(SynthParam::Attack, 16.0);
                patch.set(SynthParam::Release, 45.0);
                let note = if kind == SynthKind::Bass { 36 } else { 60 };
                assert!(output.synth_event(SynthEvent::On { kind, patch, note }));
                wait_for(&mut output, |output| {
                    output.snapshot().peak.iter().all(|peak| *peak > 0.0001)
                });
                assert_eq!(output.snapshot().state, Transport::Stopped);
                println!(
                    "{} on {rate} Hz request: {:?}",
                    kind.name(),
                    output.snapshot().peak
                );
                assert!(output.synth_event(SynthEvent::Off { kind, note }));
                wait_for(&mut output, |output| output.snapshot().peak == [0.0; 2]);
            }
            use soundedithor_sequencer::{
                Arrangement, ClipSource, Instrument, LoopRegion, MixSettings, PPQ, PianoPattern,
                SongPattern,
            };
            let kind = SynthKind::Astra;
            let PresetValue::Synth { mut patch, .. } = factory_presets(Some(kind))[0].value else {
                panic!("expected a synth preset");
            };
            patch.set(SynthParam::Release, 45.0);
            assert!(output.audition(kind, patch, 64, 70));
            wait_for(&mut output, |output| output.snapshot().peak[1] > 0.0001);
            assert_eq!(output.snapshot().state, Transport::Stopped);
            wait_for(&mut output, |output| output.snapshot().peak == [0.0; 2]);
            let mut melody = PianoPattern::default();
            melody.insert(60, PPQ / 4, PPQ, 70).unwrap();
            let score = melody.compile(kind, patch);
            output.set_piano(Some(&score));
            assert!(output.transport(Transport::Playing));
            wait_for(&mut output, |output| {
                let snapshot = output.snapshot();
                snapshot.piano_tick >= PPQ / 4 && snapshot.peak[1] > 0.0001
            });
            println!("Piano roll on {rate} Hz request: {:?}", output.snapshot());
            assert!(output.transport(Transport::Stopped));
            output.set_piano(None);
            wait_for(&mut output, |output| {
                let snapshot = output.snapshot();
                snapshot.state == Transport::Stopped && snapshot.peak == [0.0; 2]
            });
            let mut composition = Arrangement::default();
            let drum_track = composition
                .add_track(Instrument::Drums, "Drums".into(), 0)
                .unwrap();
            let synth_track = composition
                .add_track(Instrument::Synth(kind), "Keys".into(), 3)
                .unwrap();
            composition
                .insert(drum_track, ClipSource::Drums(id), PPQ, PPQ)
                .unwrap();
            composition
                .insert(synth_track, ClipSource::Piano(id), PPQ, PPQ)
                .unwrap();
            composition.region = LoopRegion::between(PPQ, 2 * PPQ);
            let song = Arc::new(SongPlayback::compile(&composition, |track, _| {
                Some(match track.instrument {
                    Instrument::Drums => SongPattern::Drums(Box::new(drum_playback.clone())),
                    Instrument::Synth(_) => SongPattern::Piano(Box::new(score.clone())),
                })
            }));
            output.set_song(&song);
            output.set_mix([None; SUPPORTED_TRACKS]);
            let song_controls = Controls {
                mode: PlaybackMode::Song,
                looping: true,
                gain: 0.08,
                ..Default::default()
            };
            output.set_controls(song_controls);
            assert!(output.seek(PPQ));
            assert!(output.transport(Transport::Playing));
            wait_for(&mut output, |output| {
                let snapshot = output.snapshot();
                snapshot.mode == PlaybackMode::Song
                    && snapshot.state == Transport::Playing
                    && snapshot.song_tick >= PPQ + PPQ / 4
                    && snapshot.peak[1] > 0.0001
                    && snapshot
                        .track_meters
                        .iter()
                        .flatten()
                        .filter(|track| track.meter.peak.iter().any(|peak| *peak > 0.0001))
                        .count()
                        == 2
            });
            println!(
                "Arrangement clip playback ({rate} Hz request): {:?}",
                output.snapshot()
            );
            let mut mix = [None; SUPPORTED_TRACKS];
            mix[0] = Some(crate::TrackMix {
                id: synth_track,
                settings: MixSettings {
                    gain_db: -3.0,
                    pan: 1.0,
                    solo: true,
                    mute: false,
                },
            });
            output.set_mix(mix);
            wait_for(&mut output, |output| {
                let snapshot = output.snapshot();
                snapshot.peak[0] == 0.0
                    && snapshot.peak[1] > 0.0001
                    && snapshot
                        .track_meters
                        .iter()
                        .flatten()
                        .any(|track| track.id == drum_track && track.meter.peak == [0.0; 2])
            });
            output.set_controls(Controls {
                master_mute: true,
                ..song_controls
            });
            wait_for(&mut output, |output| {
                let snapshot = output.snapshot();
                snapshot.peak == [0.0; 2]
                    && snapshot
                        .track_meters
                        .iter()
                        .flatten()
                        .any(|track| track.id == synth_track && track.meter.peak[1] > 0.0001)
            });
            println!(
                "Mixer solo, balance and master mute verified at {rate} Hz: {:?}",
                output.snapshot().xruns
            );
            assert!(output.transport(Transport::Stopped));
            output.set_controls(Controls {
                gain: 0.08,
                ..Default::default()
            });
            wait_for(&mut output, |output| {
                let snapshot = output.snapshot();
                snapshot.mode == PlaybackMode::Pattern
                    && snapshot.state == Transport::Stopped
                    && snapshot.peak == [0.0; 2]
            });
        }
    }
}
