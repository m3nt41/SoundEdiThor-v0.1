use soundedithor_dsp::{
    Adsr, AdsrParams, FilterMode, Lfo, LinearRamp, Oscillator, PitchEnvelope, StateVariableFilter,
    VoiceAllocator, VoiceId, Waveform, WhiteNoise, seconds_to_frames, soft_clip,
};

use crate::{SynthKind, SynthParam as P, SynthPatch};

const VOICES: usize = 12;

#[derive(Clone, Copy, Debug)]
pub enum SynthEvent {
    On {
        kind: SynthKind,
        patch: SynthPatch,
        note: u8,
    },
    OnVelocity {
        kind: SynthKind,
        patch: SynthPatch,
        note: u8,
        velocity: u8,
    },
    Off {
        kind: SynthKind,
        note: u8,
    },
    ReleaseAll,
}

/// Shared, preallocated render path for the three native instruments.
pub struct SynthRack {
    voices: VoiceAllocator<VOICES>,
    slots: [Slot; VOICES],
    active: u16,
    kind: Option<SynthKind>,
    held_bass: [(u8, u8); 128],
    held_count: usize,
    bass_patch: SynthPatch,
    last_note: Option<u8>,
    fade_frames: u32,
    seed: u32,
}

impl SynthRack {
    pub fn new(rate: u32) -> Self {
        Self {
            voices: VoiceAllocator::default(),
            slots: std::array::from_fn(|_| Slot::new(rate)),
            active: 0,
            kind: None,
            held_bass: [(0, 0); 128],
            held_count: 0,
            bass_patch: SynthPatch::default(),
            last_note: None,
            fade_frames: seconds_to_frames(0.004, rate).max(1),
            seed: 51,
        }
    }

    pub fn event(&mut self, event: SynthEvent) {
        match event {
            SynthEvent::On { kind, patch, note } => self.note_on(kind, patch, note.min(127), 127),
            SynthEvent::OnVelocity {
                kind,
                patch,
                note,
                velocity,
            } => {
                self.note_on(kind, patch, note.min(127), velocity.clamp(1, 127));
            }
            SynthEvent::Off { kind, note } if self.kind == Some(kind) => self.note_off(kind, note),
            SynthEvent::Off { .. } => {}
            SynthEvent::ReleaseAll => self.release_all(),
        }
    }

    fn note_on(&mut self, kind: SynthKind, patch: SynthPatch, note: u8, velocity: u8) {
        if self.kind != Some(kind) {
            self.release_all();
            self.kind = Some(kind);
        }
        if kind == SynthKind::Bass {
            if self.held_bass[..self.held_count]
                .iter()
                .any(|held| held.0 == note)
            {
                return;
            }
            let legato = self.held_count > 0 && self.slots[0].voice.active_gate();
            self.held_bass[self.held_count] = (note, velocity);
            self.held_count += 1;
            self.bass_patch = patch;
            if legato {
                self.slots[0].voice.retarget(note, patch, velocity);
            } else {
                self.spawn(kind, patch, note, velocity, 1);
            }
        } else {
            let limit = patch.get(P::Polyphony) as usize;
            for index in 0..VOICES {
                let voice = &self.slots[index].voice;
                if index >= limit || (voice.kind == kind && voice.note == note) {
                    self.release(index);
                }
            }
            self.spawn(kind, patch, note, velocity, limit);
        }
        self.last_note = Some(note);
    }

    fn spawn(&mut self, kind: SynthKind, patch: SynthPatch, note: u8, velocity: u8, limit: usize) {
        let Some(id) = self.voices.allocate_up_to(limit) else {
            return;
        };
        let slot = &mut self.slots[id.slot()];
        if slot.id.is_some() {
            let prior_level = slot.fade.value();
            for (held, sample) in slot.tail.iter_mut().zip(slot.voice.last) {
                *held = (*held * prior_level + sample).clamp(-0.8, 0.8);
            }
            slot.fade.reset(1.0);
            slot.fade.set_target(0.0, self.fade_frames);
        }
        self.seed = self.seed.wrapping_add(0x9E37_79B9);
        slot.voice
            .start(kind, patch, note, self.last_note, self.seed);
        slot.voice.velocity.reset(f32::from(velocity) / 127.0);
        slot.id = Some(id);
        self.active |= 1 << id.slot();
    }

    fn note_off(&mut self, kind: SynthKind, note: u8) {
        if kind == SynthKind::Bass {
            let Some(index) = self.held_bass[..self.held_count]
                .iter()
                .position(|held| held.0 == note)
            else {
                return;
            };
            self.held_bass
                .copy_within(index + 1..self.held_count, index);
            self.held_count -= 1;
            if index != self.held_count {
                return;
            }
            if self.held_count == 0 {
                self.release(0);
                self.last_note = None;
            } else {
                let (previous, velocity) = self.held_bass[self.held_count - 1];
                if self.slots[0].id.is_some() {
                    self.slots[0]
                        .voice
                        .retarget(previous, self.bass_patch, velocity);
                } else {
                    self.spawn(kind, self.bass_patch, previous, velocity, 1);
                }
                self.last_note = Some(previous);
            }
        } else {
            for index in 0..VOICES {
                let voice = &self.slots[index].voice;
                if voice.kind == kind && voice.note == note {
                    self.release(index);
                }
            }
        }
    }

    fn release(&mut self, index: usize) {
        if let Some(id) = self.slots[index].id {
            self.slots[index].voice.release();
            self.voices.release(id);
        }
    }

    fn release_all(&mut self) {
        self.held_count = 0;
        self.last_note = None;
        for index in 0..VOICES {
            self.release(index);
        }
    }

    pub fn is_active(&self) -> bool {
        self.active != 0
    }

    pub fn clear(&mut self) {
        self.voices = VoiceAllocator::default();
        self.kind = None;
        self.active = 0;
        self.held_count = 0;
        self.last_note = None;
        for slot in &mut self.slots {
            slot.id = None;
            slot.fade.reset(0.0);
        }
    }

    pub fn tick(&mut self) -> [f32; 2] {
        let mut output = [0.0; 2];
        let mut active = self.active;
        while active != 0 {
            let index = active.trailing_zeros() as usize;
            active &= active - 1;
            let slot = &mut self.slots[index];
            if let Some(id) = slot.id {
                slot.voice.tick();
                for (sum, sample) in output.iter_mut().zip(slot.voice.last) {
                    *sum += sample;
                }
                if slot.voice.amp.is_idle() {
                    self.voices.finish(id);
                    slot.id = None;
                }
            }
            if !slot.fade.is_finished() {
                let gain = slot.fade.tick();
                for (sum, sample) in output.iter_mut().zip(slot.tail) {
                    *sum += sample * gain;
                }
            }
            if slot.id.is_none() && slot.fade.is_finished() {
                self.active &= !(1 << index);
            }
        }
        output
    }
}

struct Slot {
    voice: Voice,
    id: Option<VoiceId>,
    fade: LinearRamp,
    tail: [f32; 2],
}

impl Slot {
    fn new(rate: u32) -> Self {
        Self {
            voice: Voice::new(rate),
            id: None,
            fade: LinearRamp::new(0.0),
            tail: [0.0; 2],
        }
    }
}

struct Voice {
    rate: u32,
    kind: SynthKind,
    note: u8,
    amp: Adsr,
    pitch: LinearRamp,
    pitch_drop: PitchEnvelope,
    osc: [Oscillator; 3],
    filters: [StateVariableFilter; 2],
    lfo: Lfo,
    noise: WhiteNoise,
    filter_mode: FilterMode,
    cutoff: f32,
    resonance: f32,
    motion: f32,
    stereo: f32,
    mix: f32,
    sub: f32,
    noise_mix: f32,
    tune_b: f32,
    drive: f32,
    gain: f32,
    velocity: LinearRamp,
    hold: u32,
    elapsed: u32,
    released: bool,
    last: [f32; 2],
}

fn amp_envelope(rate: u32, patch: SynthPatch) -> Adsr {
    Adsr::new(
        rate,
        AdsrParams {
            attack_seconds: patch.get(P::Attack) * 0.001,
            decay_seconds: patch.get(P::Decay) * 0.001,
            sustain: patch.get(P::Sustain) * 0.01,
            release_seconds: patch.get(P::Release) * 0.001,
        },
    )
}

impl Voice {
    fn new(rate: u32) -> Self {
        Self {
            rate,
            kind: SynthKind::Astra,
            note: 60,
            amp: amp_envelope(rate, SynthPatch::default()),
            pitch: LinearRamp::new(60.0),
            pitch_drop: PitchEnvelope::new(rate),
            osc: std::array::from_fn(|_| Oscillator::new(rate, Waveform::Sine, 0.0)),
            filters: std::array::from_fn(|_| StateVariableFilter::new(rate, 2300.0, 0.72)),
            lfo: Lfo::new(rate, Waveform::Sine, 0.2, 1.0),
            noise: WhiteNoise::new(1),
            filter_mode: FilterMode::LowPass,
            cutoff: 2000.0,
            resonance: 0.72,
            motion: 0.0,
            stereo: 0.0,
            mix: 0.0,
            sub: 0.0,
            noise_mix: 0.0,
            tune_b: 1.0,
            drive: 1.0,
            gain: 0.0,
            velocity: LinearRamp::new(1.0),
            hold: u32::MAX,
            elapsed: 0,
            released: true,
            last: [0.0; 2],
        }
    }

    fn start(&mut self, kind: SynthKind, patch: SynthPatch, note: u8, from: Option<u8>, seed: u32) {
        self.kind = kind;
        self.note = note;
        self.amp = amp_envelope(self.rate, patch);
        self.amp.note_on();
        self.released = false;
        self.elapsed = 0;
        self.last = [0.0; 2];
        let bass = kind == SynthKind::Bass;
        self.hold = if bass {
            seconds_to_frames(patch.get(P::Hold) * 0.001, self.rate)
        } else {
            u32::MAX
        };
        self.pitch
            .reset(f32::from(if bass { note } else { from.unwrap_or(note) }));
        self.pitch.set_target(
            f32::from(note),
            seconds_to_frames(patch.get(P::Glide) * 0.001, self.rate),
        );
        self.pitch_drop
            .trigger(if bass { patch.get(P::PitchDrop) } else { 0.0 }, 0.055);
        self.osc[0].set_waveform(if bass {
            Waveform::Sine
        } else {
            patch.wave(P::WaveA)
        });
        self.osc[1].set_waveform(if bass {
            Waveform::Sine
        } else {
            patch.wave(P::WaveB)
        });
        for oscillator in &mut self.osc {
            oscillator.reset_phase(0.0);
        }
        if kind == SynthKind::Graphite {
            self.osc[1].reset_phase(0.22);
        }
        self.mix = if bass { 0.0 } else { patch.get(P::Mix) * 0.01 };
        self.sub = patch.get(P::Sub) * 0.01;
        self.noise_mix = if bass {
            0.0
        } else {
            patch.get(P::Noise) * 0.01
        };
        self.tune_b = ((patch.get(P::TuneB) + patch.get(P::Detune) * 0.01) / 12.0).exp2();
        self.filter_mode = if !bass && patch.get(P::HighPass) >= 0.5 {
            FilterMode::HighPass
        } else {
            FilterMode::LowPass
        };
        self.cutoff = if bass { 1700.0 } else { patch.get(P::Cutoff) };
        self.resonance = if bass { 0.72 } else { patch.get(P::Resonance) };
        self.motion = if bass {
            0.0
        } else {
            patch.get(P::Motion) * 0.01
        };
        self.stereo = if bass {
            0.0
        } else {
            patch.get(P::Stereo) * 0.01
        };
        self.drive = 1.0 + patch.get(P::Drive) * 0.034;
        self.gain = patch.get(P::Gain) * 0.01 * if bass { 0.35 } else { 0.20 } / self.drive.sqrt();
        self.lfo.set_frequency(patch.get(P::LfoRate));
        self.lfo.reset_phase((seed % 127) as f32 / 127.0);
        self.noise = WhiteNoise::new(seed);
        for filter in &mut self.filters {
            filter.reset();
        }
    }

    fn retarget(&mut self, note: u8, patch: SynthPatch, velocity: u8) {
        self.note = note;
        self.elapsed = 0;
        self.hold = seconds_to_frames(patch.get(P::Hold) * 0.001, self.rate);
        self.pitch.set_target(
            f32::from(note),
            seconds_to_frames(patch.get(P::Glide) * 0.001, self.rate),
        );
        self.velocity.set_target(
            f32::from(velocity) / 127.0,
            seconds_to_frames(0.004, self.rate),
        );
        if patch.get(P::Legato) < 0.5 || self.released {
            self.amp.note_on();
            self.pitch_drop.trigger(patch.get(P::PitchDrop), 0.055);
        }
        self.released = false;
    }

    fn active_gate(&self) -> bool {
        !self.released && !self.amp.is_idle()
    }

    fn release(&mut self) {
        if !self.released {
            self.released = true;
            self.amp.note_off();
        }
    }

    fn tick(&mut self) {
        if self.amp.is_idle() {
            self.last = [0.0; 2];
            return;
        }
        if self.elapsed >= self.hold {
            self.release();
        }
        let bass = self.kind == SynthKind::Bass;
        let modulation = if bass {
            0.0
        } else {
            self.lfo.tick() * self.motion
        };
        let pitch = self.pitch.tick() + modulation * 0.24;
        let drop = if bass {
            self.pitch_drop.tick_ratio()
        } else {
            1.0
        };
        if bass || self.elapsed.is_multiple_of(16) {
            let hz = 440.0 * ((pitch - 69.0) / 12.0).exp2() * drop;
            self.osc[0].set_frequency(hz);
            self.osc[1].set_frequency(hz * self.tune_b);
            self.osc[2].set_frequency(hz * 0.5);
        }
        if self.elapsed.is_multiple_of(32) {
            let cutoff = self.cutoff * (modulation * 1.4).exp2();
            self.filters[0].configure(cutoff, self.resonance);
            self.filters[1].configure(
                cutoff * (1.0 + modulation * self.stereo * 0.23),
                self.resonance,
            );
        }
        let a = self.osc[0].tick() * (1.0 - self.mix);
        let b = if bass {
            0.0
        } else {
            self.osc[1].tick() * self.mix
        };
        let bottom = self.osc[2].tick() * self.sub * 0.75;
        let noise = if bass {
            0.0
        } else {
            self.noise.tick() * self.noise_mix * 0.45
        };
        let spread = (self.stereo * 0.75 + modulation * 0.22).clamp(0.0, 0.95);
        let level = self.amp.tick() * self.gain * self.velocity.tick();
        let sides = [
            a * (1.0 + spread) + b * (1.0 - spread),
            a * (1.0 - spread) + b * (1.0 + spread),
        ];
        for ((sample, filter), side) in self.last.iter_mut().zip(&mut self.filters).zip(sides) {
            let dry = (side + bottom + noise) * self.drive;
            *sample = filter.process(soft_clip(dry), self.filter_mode) * level;
        }
        self.elapsed = self.elapsed.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_bass_notes_glide_and_release_returns_to_the_held_note() {
        let mut rack = SynthRack::new(48_000);
        let kind = SynthKind::Bass;
        let patch = SynthPatch::with(&[(P::Glide, 100.0), (P::Legato, 1.0), (P::Release, 50.0)]);
        rack.event(SynthEvent::On {
            kind,
            patch,
            note: 36,
        });
        for _ in 0..4800 {
            rack.tick();
        }
        rack.event(SynthEvent::On {
            kind,
            patch,
            note: 48,
        });
        assert_eq!(rack.slots[0].voice.pitch.value(), 36.0);
        assert_eq!(rack.active.count_ones(), 1);
        for _ in 0..2400 {
            rack.tick();
        }
        assert!((rack.slots[0].voice.pitch.value() - 42.0).abs() < 1.0e-4);
        rack.event(SynthEvent::Off { kind, note: 48 });
        assert_eq!(rack.slots[0].voice.note, 36);
        for _ in 0..4800 {
            rack.tick();
        }
        assert_eq!(rack.slots[0].voice.pitch.value(), 36.0);
        rack.event(SynthEvent::Off { kind, note: 36 });
        for _ in 0..2500 {
            rack.tick();
        }
        assert_eq!(rack.active, 0);
    }

    #[test]
    fn polyphony_is_bounded_and_releasing_a_stolen_note_keeps_the_replacement() {
        let mut rack = SynthRack::new(44_100);
        let kind = SynthKind::Astra;
        let patch = SynthPatch::with(&[(P::Polyphony, 2.0), (P::Release, 35.0)]);
        for note in [60, 64, 67] {
            rack.event(SynthEvent::On { kind, patch, note });
            for _ in 0..400 {
                assert!(rack.tick().iter().all(|sample| sample.is_finite()));
            }
        }
        assert_eq!(rack.active.count_ones(), 2);
        rack.event(SynthEvent::Off { kind, note: 60 });
        assert!(
            rack.slots
                .iter()
                .any(|slot| slot.voice.note == 67 && slot.voice.active_gate())
        );
        rack.event(SynthEvent::ReleaseAll);
        for _ in 0..2000 {
            rack.tick();
        }
        assert_eq!(rack.active, 0);
    }

    #[test]
    fn bass_hold_limit_releases_even_when_a_key_remains_down() {
        let mut rack = SynthRack::new(48_000);
        let patch = SynthPatch::with(&[(P::Hold, 150.0), (P::Release, 20.0)]);
        rack.event(SynthEvent::On {
            kind: SynthKind::Bass,
            patch,
            note: 39,
        });
        for _ in 0..8400 {
            rack.tick();
        }
        assert_eq!(rack.active, 0);
        assert_eq!(rack.held_count, 1);
    }
}
