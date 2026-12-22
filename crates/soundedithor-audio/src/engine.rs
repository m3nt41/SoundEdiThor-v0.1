use cpal::{FromSample, SizedSample};
use soundedithor_dsp::{LinearRamp, Oscillator, Waveform, clip_sample, seconds_to_frames};
use soundedithor_instruments::{DrumHit, DrumRack, SynthEvent, SynthKind, SynthPatch, SynthRack};
use soundedithor_sequencer::{
    NoteGate, PPQ, PatternId, PatternPlayback, PianoClock, PianoPlayback, StepClock,
};
use std::time::Instant;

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

#[derive(Clone, Copy, Debug)]
pub struct Controls {
    pub bpm: u16,
    pub looping: bool,
    pub metronome: bool,
    pub gain: f32,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            bpm: 120,
            looping: false,
            metronome: false,
            gain: 0.5,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Snapshot {
    pub state: Transport,
    pub frames: u64,
    pub sample_rate: u32,
    pub beats: u64,
    pub beat_hundredths: u64,
    pub peak: [f32; 2],
    pub rms: [f32; 2],
    pub clipping: bool,
    pub load: f32,
    pub xruns: u32,
    pub pattern_id: Option<PatternId>,
    pub pattern_step: Option<usize>,
    pub piano_tick: u32,
}

impl Snapshot {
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
    tone: Oscillator,
    click: Oscillator,
    click_level: LinearRamp,
    click_frames: u32,
    beat_start: bool,
    gain: LinearRamp,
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
    load: f32,
}

impl Engine {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            ticks_per_beat: u64::from(rate) * 60,
            ticks: 0,
            frames: 0,
            state: Transport::Stopped,
            tone: Oscillator::new(rate, Waveform::Sine, 220.0),
            click: Oscillator::new(rate, Waveform::Sine, 1000.0),
            click_level: LinearRamp::new(0.0),
            click_frames: (rate / 40).max(1),
            beat_start: true,
            gain: LinearRamp::new(0.0),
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
            load: 0.0,
        }
    }

    pub fn command(&mut self, state: Transport) {
        self.state = state;
        if state != Transport::Playing {
            self.reset_piano();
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
        let playing = self.state == Transport::Playing;
        self.gain.set_target(controls.gain, self.gain_frames);
        self.transport_level
            .set_target(if playing { 1.0 } else { 0.0 }, self.gain_frames);
        self.tone_level.set_target(
            if playing && self.pattern.is_none() && self.piano.is_none() {
                1.0
            } else {
                0.0
            },
            self.gain_frames,
        );
        let step = u64::from(controls.bpm);
        let loop_ticks = LOOP_BEATS * self.ticks_per_beat;
        let rate = self.rate as f32;
        let mut peak = [0.0_f32; 2];
        let mut energy = [0.0; 2];
        let mut clipping = false;

        if playing && controls.looping && self.ticks >= loop_ticks {
            self.ticks %= loop_ticks;
            self.frames = self.ticks / step;
            self.reset_piano();
            if let Some(playback) = &self.pattern {
                self.step_clock
                    .seek(self.ticks, self.ticks_per_beat, playback.pattern.swing);
                self.pattern_step = self.step_clock.current(playback.pattern.length);
            }
        }
        let mut buffer = data.chunks_exact_mut(channels);
        let count = buffer.len();
        for frame in &mut buffer {
            if playing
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
            if playing && let Some(piano) = &self.piano {
                self.piano_clock
                    .advance(self.ticks, self.ticks_per_beat, piano, |gate| {
                        let kind = piano.kind;
                        self.piano_synth.event(match gate {
                            NoteGate::On { pitch, velocity } => SynthEvent::OnVelocity {
                                kind,
                                patch: piano.patch,
                                note: pitch,
                                velocity,
                            },
                            NoteGate::Off(note) => SynthEvent::Off { kind, note },
                            NoteGate::ReleaseAll => SynthEvent::ReleaseAll,
                        });
                    });
            }
            if self.audition_frames > 0 {
                self.audition_frames -= 1;
                if self.audition_frames == 0 {
                    self.audition.event(SynthEvent::ReleaseAll);
                }
            }
            let gain = self.gain.tick();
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
            let stereo = std::array::from_fn::<_, 2, _>(|channel| {
                (sample + drums[channel] + synth[channel] + piano[channel] + audition[channel])
                    * gain
            });
            let limited = stereo.map(clip_sample);
            for (channel, (value, clipped)) in limited.into_iter().enumerate() {
                clipping |= clipped;
                let peak = &mut peak[channel];
                *peak = peak.max(value.abs());
                energy[channel] += value * value;
            }
            if channels == 1 {
                frame[0] = T::from_sample(clip_sample((stereo[0] + stereo[1]) * 0.5).0);
            } else {
                frame[0] = T::from_sample(limited[0].0);
                frame[1] = T::from_sample(limited[1].0);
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
                if controls.looping && self.ticks >= loop_ticks {
                    self.ticks -= loop_ticks;
                    self.frames = 0;
                    self.step_clock.reset();
                    self.reset_piano();
                }
            }
        }
        buffer.into_remainder().fill(T::EQUILIBRIUM);

        if count > 0 {
            let ratio = start.elapsed().as_secs_f32() * rate / count as f32;
            self.load += (ratio - self.load) * 0.1;
        }
        Snapshot {
            state: self.state,
            frames: self.frames,
            sample_rate: self.rate,
            beats: self.ticks / self.ticks_per_beat,
            beat_hundredths: (self.ticks % self.ticks_per_beat) * 100 / self.ticks_per_beat,
            peak,
            rms: energy.map(|value| (value / count.max(1) as f32).sqrt()),
            clipping,
            load: self.load,
            xruns: 0,
            pattern_id: self.pattern.as_ref().map(|playback| playback.pattern.id),
            pattern_step: self.pattern_step,
            piano_tick: ((self.ticks % loop_ticks) * u64::from(PPQ) / self.ticks_per_beat) as u32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
