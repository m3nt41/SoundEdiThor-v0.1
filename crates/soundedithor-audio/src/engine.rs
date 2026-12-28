use cpal::{FromSample, SizedSample};
use soundedithor_dsp::{LinearRamp, Oscillator, Waveform, clip_sample, seconds_to_frames};
use soundedithor_instruments::{DrumHit, DrumRack, SynthEvent, SynthKind, SynthPatch, SynthRack};
use soundedithor_sequencer::{
    MAX_TIMELINE_TICKS, PPQ, PatternId, PatternPlayback, PianoClock, PianoPlayback, SongPlayback,
    StepClock,
};
use std::sync::Arc;
use std::time::Instant;

use crate::{
    mix::{MAX_FADER_GAIN, Meter, MeterAccumulator, StereoGain, TrackMeters, TrackMixes},
    song::{SongEngine, native_ticks, play_piano},
};

pub const MIN_BPM: u16 = 40;
pub const MAX_BPM: u16 = 240;
const BEATS_PER_BAR: u64 = 4;
const LOOP_BEATS: u64 = 4 * BEATS_PER_BAR;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Transport {
    #[default]
    Stopped,
    Playing,
    Paused,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlaybackMode {
    #[default]
    Pattern,
    Song,
}

#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub mode: PlaybackMode,
    pub bpm: u16,
    pub looping: bool,
    pub metronome: bool,
    pub gain: f32,
    pub master_pan: f32,
    pub master_mute: bool,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            mode: PlaybackMode::Pattern,
            bpm: 120,
            looping: false,
            metronome: false,
            gain: 0.5,
            master_pan: 0.0,
            master_mute: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Snapshot {
    pub state: Transport,
    pub mode: PlaybackMode,
    pub frames: u64,
    pub sample_rate: u32,
    pub beats: u64,
    pub beat_hundredths: u64,
    pub peak: [f32; 2],
    pub rms: [f32; 2],
    pub clipping: bool,
    pub track_meters: TrackMeters,
    pub load: f32,
    pub xruns: u32,
    pub pattern_id: Option<PatternId>,
    pub pattern_step: Option<usize>,
    pub piano_tick: u32,
    pub song_tick: u32,
}

impl Snapshot {
    pub fn master_meter(&self) -> Meter {
        Meter {
            peak: self.peak,
            rms: self.rms,
            clipping: self.clipping,
        }
    }

    pub fn musical_position(self) -> (u64, u64, u64) {
        (
            self.beats / BEATS_PER_BAR + 1,
            self.beats % BEATS_PER_BAR + 1,
            self.beat_hundredths,
        )
    }

    pub fn elapsed_millis(self) -> u64 {
        self.frames.saturating_mul(1000) / u64::from(self.sample_rate.max(1))
    }
}

pub(crate) struct Engine {
    rate: u32,
    ticks_per_beat: u64,
    ticks: u64,
    frames: u64,
    state: Transport,
    mode: PlaybackMode,
    tone: Oscillator,
    click: Oscillator,
    click_level: LinearRamp,
    click_frames: u32,
    beat_start: bool,
    master: StereoGain,
    transport_level: LinearRamp,
    tone_level: LinearRamp,
    gain_frames: u32,
    drums: DrumRack,
    synth: SynthRack,
    piano_synth: SynthRack,
    audition: SynthRack,
    audition_frames: u32,
    piano: Option<PianoPlayback>,
    piano_clock: PianoClock,
    pattern: Option<PatternPlayback>,
    step_clock: StepClock,
    pattern_step: Option<usize>,
    song: SongEngine,
    load: f32,
}

impl Engine {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            ticks_per_beat: u64::from(rate.max(1)) * 60,
            ticks: 0,
            frames: 0,
            state: Transport::Stopped,
            mode: PlaybackMode::Pattern,
            tone: Oscillator::new(rate, Waveform::Sine, 220.0),
            click: Oscillator::new(rate, Waveform::Sine, 1000.0),
            click_level: LinearRamp::new(0.0),
            click_frames: (rate / 40).max(1),
            beat_start: true,
            master: StereoGain::new(0.0),
            transport_level: LinearRamp::new(0.0),
            tone_level: LinearRamp::new(0.0),
            gain_frames: seconds_to_frames(0.008, rate).max(1),
            drums: DrumRack::new(rate),
            synth: SynthRack::new(rate),
            piano_synth: SynthRack::new(rate),
            audition: SynthRack::new(rate),
            audition_frames: 0,
            piano: None,
            piano_clock: PianoClock::default(),
            pattern: None,
            step_clock: StepClock::default(),
            pattern_step: None,
            song: SongEngine::new(rate),
            load: 0.0,
        }
    }

    pub fn command(&mut self, state: Transport) {
        if state == Transport::Playing
            && self.state == Transport::Stopped
            && self.mode == PlaybackMode::Song
            && self.ticks == native_ticks(self.song.end(), self.ticks_per_beat)
        {
            self.move_to(0, 1);
        }
        self.state = state;
        if state != Transport::Playing {
            self.reset_piano();
            self.song.reset();
        }
        if state == Transport::Stopped {
            self.frames = 0;
            self.ticks = 0;
            self.beat_start = true;
            self.drums.stop();
            self.synth.event(SynthEvent::ReleaseAll);
            self.audition.event(SynthEvent::ReleaseAll);
            self.audition_frames = 0;
            self.step_clock.reset();
            self.pattern_step = None;
        }
    }

    pub fn set_mode(&mut self, mode: PlaybackMode, bpm: u16) {
        if self.mode != mode {
            self.mode = mode;
            self.drums.stop();
            self.move_to(0, u64::from(bpm.max(1)));
        }
    }

    pub fn seek(&mut self, tick: u32, bpm: u16) {
        let position = native_ticks(tick.min(MAX_TIMELINE_TICKS), self.ticks_per_beat);
        self.move_to(position, u64::from(bpm.max(1)));
    }

    pub fn set_song(&mut self, song: Arc<SongPlayback>) -> Option<Arc<SongPlayback>> {
        self.song.replace(song)
    }

    pub fn set_mix(&mut self, mix: TrackMixes) {
        self.song.set_mix(mix);
    }

    pub fn preview(&mut self, hit: DrumHit) {
        self.drums.trigger(hit);
    }

    pub fn synth_event(&mut self, event: SynthEvent) {
        self.synth.event(event);
    }

    pub fn audition(&mut self, kind: SynthKind, patch: SynthPatch, note: u8, velocity: u8) {
        self.audition.event(SynthEvent::ReleaseAll);
        self.audition.event(SynthEvent::OnVelocity {
            kind,
            patch,
            note,
            velocity,
        });
        self.audition_frames = (self.rate / 3).max(1);
    }

    pub fn set_piano(&mut self, piano: Option<PianoPlayback>) {
        self.piano = piano;
        self.reset_piano();
    }

    fn reset_piano(&mut self) {
        self.piano_clock.reset();
        self.piano_synth.event(SynthEvent::ReleaseAll);
    }

    fn move_to(&mut self, tick: u64, step: u64) {
        self.ticks = tick;
        self.frames = tick / step;
        self.beat_start = tick.is_multiple_of(self.ticks_per_beat);
        self.reset_piano();
        self.song.reset();
        if let Some(playback) = &self.pattern {
            self.step_clock
                .seek(tick, self.ticks_per_beat, playback.pattern.swing);
            self.pattern_step = self.step_clock.current(playback.pattern.length);
        }
    }

    pub fn set_pattern(&mut self, pattern: Option<PatternPlayback>) {
        if let Some(playback) = &pattern {
            if self.pattern.is_none() {
                self.step_clock
                    .seek(self.ticks, self.ticks_per_beat, playback.pattern.swing);
            }
            if self.state != Transport::Stopped {
                self.pattern_step = self.step_clock.current(playback.pattern.length);
            }
        } else {
            self.pattern_step = None;
        }
        self.pattern = pattern;
    }

    pub fn render<T: SizedSample + FromSample<f32>>(
        &mut self,
        data: &mut [T],
        channels: usize,
        controls: Controls,
        start: Instant,
    ) -> Snapshot {
        self.set_mode(controls.mode, controls.bpm);
        let in_song = self.mode == PlaybackMode::Song;
        let step = u64::from(controls.bpm.max(1));
        let pattern_loop_ticks = LOOP_BEATS * self.ticks_per_beat;
        let song_end = native_ticks(self.song.end(), self.ticks_per_beat);
        let (loop_start, loop_end) = if in_song {
            let region = self.song.region();
            (
                native_ticks(region.start, self.ticks_per_beat),
                native_ticks(region.end, self.ticks_per_beat),
            )
        } else {
            (0, pattern_loop_ticks)
        };
        if self.state == Transport::Playing {
            if controls.looping && (self.ticks < loop_start || self.ticks >= loop_end) {
                let offset = if in_song {
                    loop_start
                } else {
                    self.ticks % loop_end
                };
                self.move_to(offset, step);
            } else if in_song && !controls.looping && self.ticks >= song_end {
                self.state = Transport::Stopped;
                self.song.reset();
            }
        }
        let playing = self.state == Transport::Playing;
        let master_gain = if controls.master_mute || !controls.gain.is_finite() {
            0.0
        } else {
            controls.gain.clamp(0.0, MAX_FADER_GAIN)
        };
        self.master
            .set(master_gain, controls.master_pan, self.gain_frames);
        self.transport_level
            .set_target(if playing { 1.0 } else { 0.0 }, self.gain_frames);
        self.tone_level.set_target(
            if playing && !in_song && self.pattern.is_none() && self.piano.is_none() {
                1.0
            } else {
                0.0
            },
            self.gain_frames,
        );
        let rate = self.rate as f32;
        let mut master_meter = MeterAccumulator::default();
        self.song.begin_meter_block();

        let mut buffer = data.chunks_exact_mut(channels);
        let count = buffer.len();
        for frame in &mut buffer {
            let playing = self.state == Transport::Playing;
            if playing
                && !in_song
                && let Some(playback) = &self.pattern
                && let Some(index) =
                    self.step_clock
                        .advance(self.ticks, self.ticks_per_beat, &playback.pattern)
            {
                self.pattern_step = Some(index);
                for hit in playback.hits(index) {
                    self.drums.trigger(hit);
                }
            }
            if playing && self.beat_start && controls.metronome {
                let downbeat = (self.ticks / self.ticks_per_beat).is_multiple_of(BEATS_PER_BAR);
                self.click
                    .set_frequency(if downbeat { 1500.0 } else { 1000.0 });
                self.click.reset_phase(0.0);
                self.click_level.reset(1.0);
                self.click_level.set_target(0.0, self.click_frames);
            }
            if playing {
                if in_song {
                    self.song.advance(self.ticks, self.ticks_per_beat, step);
                } else if let Some(piano) = &self.piano {
                    play_piano(
                        &mut self.piano_synth,
                        &mut self.piano_clock,
                        piano,
                        self.ticks,
                        self.ticks_per_beat,
                    );
                }
            }
            if self.audition_frames > 0 {
                self.audition_frames -= 1;
                if self.audition_frames == 0 {
                    self.audition.event(SynthEvent::ReleaseAll);
                }
            }
            let transport_level = self.transport_level.tick();
            let click_level = self.click_level.value();
            self.click_level.tick();
            let tone_level = self.tone_level.tick();
            let mut sample = if tone_level > 0.0 {
                self.tone.tick() * 0.12 * tone_level
            } else {
                0.0
            };
            if transport_level > 0.0 && click_level > 0.0 {
                sample += self.click.tick() * click_level * click_level * 0.18 * transport_level;
            }
            let drums = self.drums.tick();
            let synth = self.synth.tick();
            let piano = self.piano_synth.tick();
            let audition = self.audition.tick();
            let song = self.song.tick();
            let stereo = std::array::from_fn::<_, 2, _>(|channel| {
                sample
                    + drums[channel]
                    + synth[channel]
                    + piano[channel]
                    + audition[channel]
                    + song[channel]
            });
            let stereo = self.master.process(stereo);
            master_meter.observe(stereo);
            if channels == 1 {
                frame[0] = T::from_sample(clip_sample((stereo[0] + stereo[1]) * 0.5).0);
            } else {
                frame[0] = T::from_sample(clip_sample(stereo[0]).0);
                frame[1] = T::from_sample(clip_sample(stereo[1]).0);
            }
            frame
                .iter_mut()
                .skip(2)
                .for_each(|sample| *sample = T::EQUILIBRIUM);

            if playing {
                let beat = self.ticks / self.ticks_per_beat;
                self.frames += 1;
                self.ticks += step;
                self.beat_start = self.ticks / self.ticks_per_beat != beat;
                if controls.looping && self.ticks >= loop_end {
                    let next = loop_start + (self.ticks - loop_end) % (loop_end - loop_start);
                    self.move_to(next, step);
                    // The first sample at a nonzero overshoot still crosses the loop start.
                    self.beat_start = loop_start.is_multiple_of(self.ticks_per_beat);
                    self.step_clock.reset();
                } else if in_song && !controls.looping && self.ticks >= song_end {
                    self.ticks = song_end;
                    self.state = Transport::Stopped;
                    self.song.reset();
                    self.transport_level.set_target(0.0, self.gain_frames);
                }
            }
        }
        buffer.into_remainder().fill(T::EQUILIBRIUM);

        if count > 0 {
            let ratio = start.elapsed().as_secs_f32() * rate / count as f32;
            self.load += (ratio - self.load) * 0.1;
        }
        let master_meter = master_meter.read(count);
        Snapshot {
            state: self.state,
            mode: self.mode,
            frames: self.frames,
            sample_rate: self.rate,
            beats: self.ticks / self.ticks_per_beat,
            beat_hundredths: (self.ticks % self.ticks_per_beat) * 100 / self.ticks_per_beat,
            peak: master_meter.peak,
            rms: master_meter.rms,
            clipping: master_meter.clipping,
            track_meters: self.song.meters(count),
            load: self.load,
            xruns: 0,
            pattern_id: self
                .pattern
                .as_ref()
                .filter(|_| !in_song)
                .map(|playback| playback.pattern.id),
            pattern_step: self.pattern_step.filter(|_| !in_song),
            piano_tick: ((self.ticks % pattern_loop_ticks) * u64::from(PPQ) / self.ticks_per_beat)
                as u32,
            song_tick: u32::try_from(
                self.ticks.saturating_mul(u64::from(PPQ)) / self.ticks_per_beat,
            )
            .unwrap_or(u32::MAX),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_faders_pan_mute_and_solo_keep_song_voices_independent() {
        use crate::mix::{TrackMeter, TrackMix};
        use soundedithor_instruments::SynthParam;
        use soundedithor_sequencer::{
            Arrangement, ClipSource, Instrument, MixSettings, PianoPattern, SUPPORTED_TRACKS,
            SongPattern, TICKS_PER_BAR, TrackId,
        };

        let left = ClipSource::Piano(PatternId(1));
        let right = ClipSource::Piano(PatternId(2));
        let instrument = Instrument::Synth(SynthKind::Astra);
        let mut arrangement = Arrangement::default();
        let left_id = arrangement.add_track(instrument, "Left".into(), 0).unwrap();
        let right_id = arrangement
            .add_track(instrument, "Right".into(), 1)
            .unwrap();
        arrangement
            .insert(left_id, left, 0, 2 * TICKS_PER_BAR)
            .unwrap();
        arrangement
            .insert(right_id, right, 0, 2 * TICKS_PER_BAR)
            .unwrap();
        let mut patch = SynthPatch::default();
        patch.set(SynthParam::Attack, 2.0);
        patch.set(SynthParam::Sustain, 100.0);
        let score = Arc::new(SongPlayback::compile(&arrangement, |_, source| {
            let mut phrase = PianoPattern::default();
            phrase.insert(
                if source == left { 60 } else { 67 },
                0,
                2 * TICKS_PER_BAR,
                100,
            )?;
            Some(SongPattern::Piano(Box::new(
                phrase.compile(SynthKind::Astra, patch),
            )))
        }));
        let mut left_mix = MixSettings {
            pan: -1.0,
            ..Default::default()
        };
        let mut right_mix = MixSettings {
            pan: 1.0,
            ..Default::default()
        };
        let mix = |left, right| {
            let mut channels = [None; SUPPORTED_TRACKS];
            channels[0] = Some(TrackMix {
                id: right_id,
                settings: right,
            });
            channels[1] = Some(TrackMix {
                id: left_id,
                settings: left,
            });
            channels
        };
        let reading = |snapshot: Snapshot, id: TrackId| {
            let TrackMeter { meter, .. } = snapshot
                .track_meters
                .iter()
                .flatten()
                .find(|channel| channel.id == id)
                .copied()
                .unwrap();
            meter
        };
        let controls = Controls {
            mode: PlaybackMode::Song,
            ..Default::default()
        };
        let start = || {
            let mut engine = Engine::new(8_000);
            engine.set_song(Arc::clone(&score));
            engine.set_mix(mix(left_mix, right_mix));
            engine.command(Transport::Playing);
            engine
        };
        let mut engine = start();
        let mut reference = start();
        let mut stereo = [0.0_f32; 2048];
        let mut unchanged = [0.0_f32; 2048];
        let first = engine.render(&mut stereo, 2, controls, Instant::now());
        reference.render(&mut unchanged, 2, controls, Instant::now());
        assert_eq!(stereo, unchanged);
        assert_eq!(reading(first, left_id).peak[1], 0.0);
        assert_eq!(reading(first, right_id).peak[0], 0.0);
        assert!(first.peak.iter().all(|peak| *peak > 0.001));

        left_mix.gain_db = -6.0206;
        engine.set_mix(mix(left_mix, right_mix));
        let attenuated = engine.render(&mut stereo, 2, controls, Instant::now());
        reference.render(&mut unchanged, 2, controls, Instant::now());
        assert_eq!(attenuated.frames, first.frames + 1024);
        for (changed, original) in stereo.as_chunks::<2>().0[64..]
            .iter()
            .zip(&unchanged.as_chunks::<2>().0[64..])
        {
            assert!((changed[0] - original[0] * 0.5).abs() < 0.00001);
            assert_eq!(changed[1], original[1]);
        }

        right_mix.solo = true;
        engine.set_mix(mix(left_mix, right_mix));
        engine.render(&mut stereo, 2, controls, Instant::now());
        let isolated = engine.render(&mut stereo, 2, controls, Instant::now());
        assert_eq!(reading(isolated, left_id).peak, [0.0; 2]);
        assert!(reading(isolated, right_id).rms[1] > 0.001);

        right_mix.mute = true;
        engine.set_mix(mix(left_mix, right_mix));
        engine.render(&mut stereo, 2, controls, Instant::now());
        let left_only = engine.render(&mut stereo, 2, controls, Instant::now());
        assert!(reading(left_only, left_id).rms[0] > 0.001);
        assert_eq!(reading(left_only, right_id).peak, [0.0; 2]);

        right_mix.mute = false;
        left_mix.solo = true;
        engine.set_mix(mix(left_mix, right_mix));
        let silent = Controls {
            master_mute: true,
            ..controls
        };
        engine.render(&mut stereo, 2, silent, Instant::now());
        let master_muted = engine.render(&mut stereo, 2, silent, Instant::now());
        assert_eq!(master_muted.peak, [0.0; 2]);
        assert!(reading(master_muted, left_id).peak[0] > 0.001);
        assert!(reading(master_muted, right_id).peak[1] > 0.001);

        let panned_master = Controls {
            master_pan: -1.0,
            ..controls
        };
        engine.render(&mut stereo, 2, panned_master, Instant::now());
        let narrowed = engine.render(&mut stereo, 2, panned_master, Instant::now());
        assert_eq!(narrowed.peak[1], 0.0);
        assert!(narrowed.peak[0] > 0.001);
        assert!(reading(narrowed, right_id).peak[1] > 0.001);
    }

    #[test]
    fn master_reports_real_sum_clipping_and_bounded_pcm() {
        use soundedithor_instruments::SynthParam;
        use soundedithor_sequencer::{
            Arrangement, ClipSource, Instrument, PianoPattern, SUPPORTED_TRACKS, SongPattern,
            TICKS_PER_BAR,
        };

        let mut arrangement = Arrangement::default();
        let source = ClipSource::Piano(PatternId(1));
        for _ in 0..SUPPORTED_TRACKS {
            let track = arrangement
                .add_track(Instrument::Synth(SynthKind::Astra), String::new(), 0)
                .unwrap();
            arrangement.insert(track, source, 0, TICKS_PER_BAR).unwrap();
        }
        let mut phrase = PianoPattern::default();
        phrase.insert(60, 0, PPQ, 127).unwrap();
        let mut patch = SynthPatch::default();
        patch.set(SynthParam::Gain, 100.0);
        patch.set(SynthParam::Attack, 2.0);
        let score = SongPlayback::compile(&arrangement, |_, _| {
            Some(SongPattern::Piano(Box::new(
                phrase.compile(SynthKind::Astra, patch),
            )))
        });
        let mut engine = Engine::new(8_000);
        engine.set_song(Arc::new(score));
        engine.command(Transport::Playing);
        let mut stereo = [0.0_f32; 2048];
        let snapshot = engine.render(
            &mut stereo,
            2,
            Controls {
                mode: PlaybackMode::Song,
                gain: MAX_FADER_GAIN,
                ..Default::default()
            },
            Instant::now(),
        );
        assert!(snapshot.clipping);
        assert!(snapshot.peak.iter().any(|peak| *peak > 1.0));
        assert!(
            snapshot
                .track_meters
                .iter()
                .flatten()
                .all(|track| !track.meter.clipping)
        );
        assert!(
            stereo
                .iter()
                .all(|sample| sample.is_finite() && sample.abs() <= 1.0)
        );
        assert!(stereo.iter().any(|sample| sample.abs() == 1.0));
    }

    #[test]
    fn song_plays_only_arranged_clips_with_sample_timing_and_stops_at_the_end() {
        use soundedithor_instruments::{Drum, SynthParam};
        use soundedithor_sequencer::{
            Arrangement, ClipSource, Instrument, Pattern, PianoPattern, SongPattern,
        };

        let mut song = Arrangement::default();
        let rhythm = song
            .add_track(Instrument::Drums, "Drums".into(), 0)
            .unwrap();
        let melody = song
            .add_track(Instrument::Synth(SynthKind::Astra), "Keys".into(), 1)
            .unwrap();
        let id = PatternId(1);
        song.insert(rhythm, ClipSource::Drums(id), PPQ, 2 * PPQ)
            .unwrap();
        song.insert(melody, ClipSource::Piano(id), PPQ, 2 * PPQ)
            .unwrap();
        let mut drum = Pattern::empty(id);
        drum.lane_mut(Drum::Classic808).toggle(0);
        let mut kit = Drum::ALL.map(Drum::defaults);
        kit[Drum::Classic808.index()].pan = -100.0;
        let drums = PatternPlayback { kit, pattern: drum };
        let mut phrase = PianoPattern::default();
        phrase.insert(60, PPQ / 4, PPQ, 80).unwrap();
        let mut patch = SynthPatch::default();
        patch.set(SynthParam::Attack, 2.0);
        patch.set(SynthParam::Release, 8.0);
        let score = Arc::new(SongPlayback::compile(&song, |track, _| {
            Some(match track.instrument {
                Instrument::Drums => SongPattern::Drums(Box::new(drums.clone())),
                Instrument::Synth(kind) => {
                    SongPattern::Piano(Box::new(phrase.compile(kind, patch)))
                }
            })
        }));
        for (rate, bpm) in [(8_000, 120), (44_100, 137)] {
            let mut engine = Engine::new(rate);
            engine.set_song(Arc::clone(&score));
            // A pattern-mode source at zero would be audible before the song begins.
            engine.set_pattern(Some(drums.clone()));
            engine.command(Transport::Playing);
            let controls = Controls {
                mode: PlaybackMode::Song,
                bpm,
                ..Default::default()
            };
            let beat = u64::from(rate) * 60;
            let drum_frame = native_ticks(PPQ, beat).div_ceil(u64::from(bpm)) as usize;
            let note_frame = native_ticks(PPQ + PPQ / 4, beat).div_ceil(u64::from(bpm)) as usize;
            let mut pcm = vec![0.0_f32; (note_frame + 160) * 2];
            let song_position = engine.render(&mut pcm, 2, controls, Instant::now());
            assert!(pcm[..drum_frame * 2].iter().all(|sample| *sample == 0.0));
            assert!(
                pcm[drum_frame * 2..note_frame * 2]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .any(|frame| frame[0].abs() > 0.0001)
            );
            assert!(
                pcm[..note_frame * 2]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .all(|frame| frame[1] == 0.0)
            );
            assert!(
                pcm[note_frame * 2..]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .any(|frame| frame[1].abs() > 0.0001)
            );
            assert!(song_position.pattern_id.is_none());
            let mut tail = vec![0.0_f32; (2 * rate as usize) * 2];
            let end = engine.render(&mut tail, 2, controls, Instant::now());
            assert_eq!(end.state, Transport::Stopped);
            assert_eq!(end.song_tick, score.end);
            assert!(tail[tail.len() - 100..].iter().all(|sample| *sample == 0.0));
        }
    }

    #[test]
    fn song_loop_restarts_a_drum_hit_at_an_uneven_tempo() {
        use soundedithor_instruments::Drum;
        use soundedithor_sequencer::{
            Arrangement, ClipSource, Instrument, LoopRegion, Pattern, SongPattern,
        };

        let rate = 8_000;
        let beat = 60 * u64::from(rate);
        let controls = Controls {
            mode: PlaybackMode::Song,
            bpm: 137,
            looping: true,
            ..Default::default()
        };
        let mut song = Arrangement::default();
        let track = song
            .add_track(Instrument::Drums, "Drums".into(), 0)
            .unwrap();
        let id = PatternId(1);
        song.insert(track, ClipSource::Drums(id), 0, 4 * PPQ)
            .unwrap();
        song.region = LoopRegion::between(3 * PPQ, 4 * PPQ);
        let mut pattern = Pattern::empty(id);
        pattern.lane_mut(Drum::ClosedHat).toggle(12);
        let score = SongPlayback::compile(&song, |_, _| {
            Some(SongPattern::Drums(Box::new(PatternPlayback {
                pattern: pattern.clone(),
                kit: Drum::ALL.map(Drum::defaults),
            })))
        });
        let mut engine = Engine::new(rate);
        engine.set_song(Arc::new(score));
        engine.command(Transport::Playing);
        let period = beat.div_ceil(u64::from(controls.bpm)) as usize;
        let mut samples = vec![0.0_f32; period + 160];
        let end = engine.render(&mut samples, 1, controls, Instant::now());
        assert!(samples[..160].iter().any(|sample| sample.abs() > 0.0001));
        assert!(
            samples[period - 100..period]
                .iter()
                .all(|sample| sample.abs() < 0.0001)
        );
        assert!(samples[period..].iter().any(|sample| sample.abs() > 0.0001));
        assert_eq!(end.state, Transport::Playing);
        assert!((3 * PPQ..4 * PPQ).contains(&end.song_tick));
    }

    #[test]
    fn piano_uses_note_velocity_and_shares_the_transport_clock() {
        use soundedithor_instruments::SynthParam;
        use soundedithor_sequencer::PianoPattern;

        let run = |velocity, looping| {
            let rate = 8_000;
            let mut engine = Engine::new(rate);
            let mut score = PianoPattern::default();
            score.insert(60, PPQ / 4, PPQ, velocity);
            let mut patch = SynthPatch::default();
            patch.set(SynthParam::Attack, 2.0);
            patch.set(SynthParam::Release, 8.0);
            engine.set_piano(Some(score.compile(SynthKind::Astra, patch)));
            let controls = Controls {
                looping,
                ..Default::default()
            };
            let mut samples = [0.0_f32; 1200];
            engine.command(Transport::Playing);
            let play = engine.render(&mut samples, 1, controls, Instant::now());
            assert!(samples[..1000].iter().all(|sample| *sample == 0.0));
            assert!(samples[1000..].iter().any(|sample| sample.abs() > 0.0001));
            assert_eq!(play.piano_tick, 288);

            engine.command(Transport::Paused);
            let pause = engine.render(&mut samples, 1, controls, Instant::now());
            assert_eq!(pause.piano_tick, play.piano_tick);
            assert!(samples[600..].iter().all(|sample| *sample == 0.0));
            engine.command(Transport::Playing);
            let resume = engine.render(&mut samples, 1, controls, Instant::now());
            assert!(resume.peak[0] > 0.0);
            let frames_to_wrap = rate as usize * 8 - resume.frames as usize;
            let mut remainder = vec![0.0_f32; frames_to_wrap + 1200];
            engine.render(&mut remainder, 1, controls, Instant::now());
            assert!(
                remainder[frames_to_wrap..frames_to_wrap + 1000]
                    .iter()
                    .all(|sample| *sample == 0.0)
            );
            assert!(
                remainder[frames_to_wrap + 1000..]
                    .iter()
                    .any(|sample| sample.abs() > 0.0001)
            );
            engine.command(Transport::Stopped);
            let stop = engine.render(&mut samples, 1, controls, Instant::now());
            assert_eq!(stop.piano_tick, 0);
            assert!(samples[600..].iter().all(|sample| *sample == 0.0));
            play.peak[0]
        };
        assert!(run(127, false) > 3.0 * run(31, true));
    }

    #[test]
    fn sequence_hits_inside_a_buffer_and_does_not_retrigger_after_pause() {
        use soundedithor_instruments::Drum;
        use soundedithor_sequencer::Pattern;

        let mut pattern = Pattern::empty(PatternId(8));
        pattern.swing = 50;
        pattern.lane_mut(Drum::Classic808).toggle(1);
        let mut engine = Engine::new(48_000);
        engine.set_pattern(Some(PatternPlayback {
            pattern,
            kit: Drum::ALL.map(Drum::defaults),
        }));
        engine.command(Transport::Playing);
        let mut rendered = vec![0.0_f32; 9100];
        let snapshot = engine.render(&mut rendered, 1, Controls::default(), Instant::now());
        assert!(rendered[..=9000].iter().all(|&sample| sample == 0.0));
        assert_ne!(rendered[9001], 0.0);
        assert_eq!(snapshot.pattern_id, Some(PatternId(8)));
        assert_eq!(snapshot.pattern_step, Some(1));

        engine.command(Transport::Paused);
        let mut tail = vec![0.0_f32; 48_000];
        let paused = engine.render(&mut tail, 1, Controls::default(), Instant::now());
        assert_eq!(paused.frames, snapshot.frames);
        assert_eq!(paused.pattern_step, Some(1));
        engine.command(Transport::Playing);
        let resume = engine.render(&mut rendered[..100], 1, Controls::default(), Instant::now());
        assert_eq!(resume.peak, [0.0; 2]);
        engine.command(Transport::Stopped);
        let stopped = engine.render(&mut rendered[..100], 1, Controls::default(), Instant::now());
        assert_eq!(stopped.pattern_step, None);
    }

    #[test]
    fn play_pause_and_stop_follow_the_rendered_sample_clock() {
        for rate in [44_100, 48_000] {
            let controls = Controls::default();
            let mut engine = Engine::new(rate);
            let mut stereo = vec![0.0_f32; rate as usize];
            engine.command(Transport::Playing);
            let play = engine.render(&mut stereo, 2, controls, Instant::now());
            assert_eq!(play.frames, u64::from(rate) / 2);
            assert_eq!(play.elapsed_millis(), 500);
            assert_eq!(play.musical_position(), (1, 2, 0));
            assert!(play.peak[0] > play.rms[0] && play.rms[0] > 0.02);
            assert_eq!(play.peak[0], play.peak[1]);

            engine.command(Transport::Paused);
            let pause = engine.render(&mut stereo, 2, controls, Instant::now());
            assert_eq!(pause.frames, play.frames);
            assert!(
                stereo[stereo.len() - 128..]
                    .iter()
                    .all(|sample| *sample == 0.0)
            );
            engine.command(Transport::Playing);
            let resume = engine.render(&mut stereo, 2, controls, Instant::now());
            assert_eq!(resume.frames, u64::from(rate));

            engine.command(Transport::Stopped);
            let stop = engine.render(&mut stereo, 2, controls, Instant::now());
            assert_eq!(stop.frames, 0);
            assert_eq!(stop.musical_position(), (1, 1, 0));
        }
    }

    #[test]
    fn loop_preserves_fractional_beat_timing_at_an_uneven_tempo() {
        let rate = 44_100;
        let controls = Controls {
            bpm: 137,
            looping: true,
            ..Default::default()
        };
        let mut engine = Engine::new(rate);
        engine.command(Transport::Playing);
        let expected_wrap = (u64::from(rate) * 60 * LOOP_BEATS).div_ceil(u64::from(controls.bpm));
        let mut samples = vec![0_i16; expected_wrap as usize];
        let before = engine.render(
            &mut samples[..expected_wrap as usize - 1],
            1,
            controls,
            Instant::now(),
        );
        assert_eq!(before.musical_position(), (4, 4, 99));
        let after = engine.render(&mut samples[..1], 1, controls, Instant::now());
        assert_eq!(after.musical_position(), (1, 1, 0));
        assert_eq!(after.frames, 0);
        assert_eq!(
            engine.ticks,
            expected_wrap * u64::from(controls.bpm) % (u64::from(rate) * 60 * LOOP_BEATS)
        );
    }

    #[test]
    fn pcm_conversion_and_extra_channels_are_silent_at_stop() {
        let mut engine = Engine::new(48_000);
        let mut outputs = [0_u16; 1201];
        let controls = Controls {
            metronome: true,
            ..Default::default()
        };
        engine.render(&mut outputs, 6, controls, Instant::now());
        assert!(outputs.iter().all(|value| *value == 32768));

        engine.command(Transport::Playing);
        let snapshot = engine.render(&mut outputs, 6, controls, Instant::now());
        assert!(snapshot.peak[0] > 0.0);
        assert!(!snapshot.clipping);
        for frame in outputs.as_chunks::<6>().0 {
            assert_eq!(frame[0], frame[1]);
            assert_eq!(frame[2..], [32768; 4]);
        }
        assert_eq!(outputs[1200], 32768);
    }
}
