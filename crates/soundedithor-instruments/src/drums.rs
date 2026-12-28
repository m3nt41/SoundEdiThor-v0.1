use std::f32::consts::FRAC_PI_4;

use soundedithor_dsp::{
    FilterMode, LinearRamp, Oscillator, PitchEnvelope, StateVariableFilter, VoiceAllocator,
    VoiceId, Waveform, WhiteNoise, seconds_to_frames, soft_clip,
};

use crate::{Drum, DrumHit};

const POLYPHONY: usize = 24;
const METAL_RATIOS: [f32; 6] = [1.0, 1.342, 1.681, 1.931, 2.441, 2.748];

/// Fixed-voice percussion instrument. Prepare it before entering the audio callback.
pub struct DrumRack {
    slots: [Slot; POLYPHONY],
    voices: VoiceAllocator<POLYPHONY>,
    active: u32,
    seed: u32,
    fade_frames: u32,
}

impl DrumRack {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            slots: std::array::from_fn(|_| Slot::new(sample_rate)),
            voices: VoiceAllocator::default(),
            active: 0,
            seed: 0,
            fade_frames: seconds_to_frames(0.003, sample_rate).max(1),
        }
    }

    pub fn trigger(&mut self, hit: DrumHit) {
        if hit.velocity == 0 {
            return;
        }
        if hit.drum.is_hat() {
            self.release(true);
        }

        let id = self
            .voices
            .allocate()
            .expect("the drum rack has fixed, nonzero polyphony");
        let slot = &mut self.slots[id.slot()];
        if slot.id.is_some() {
            let prior_fade = slot.tail_level.value();
            for channel in 0..2 {
                slot.tail[channel] =
                    (slot.voice.last[channel] + slot.tail[channel] * prior_fade).clamp(-1.0, 1.0);
            }
            slot.tail_level.reset(1.0);
            slot.tail_level.set_target(0.0, self.fade_frames);
        }
        self.seed = self.seed.wrapping_add(0x9E37_79B9);
        slot.voice.start(hit, self.seed);
        slot.id = Some(id);
        self.active |= 1 << id.slot();
    }

    /// Fade the currently sounding pads when the transport receives Stop.
    pub fn stop(&mut self) {
        self.release(false);
    }

    pub fn is_active(&self) -> bool {
        self.active != 0
    }

    pub fn clear(&mut self) {
        self.voices = VoiceAllocator::default();
        self.active = 0;
        for slot in &mut self.slots {
            slot.id = None;
            slot.tail_level.reset(0.0);
        }
    }

    fn release(&mut self, hats_only: bool) {
        for slot in &mut self.slots {
            if let Some(id) = slot.id
                && (!hats_only || slot.voice.drum.is_hat())
            {
                slot.voice.fade.set_target(
                    0.0,
                    if slot.voice.age == 0 {
                        0
                    } else {
                        self.fade_frames
                    },
                );
                self.voices.release(id);
            }
        }
    }

    /// Render one sample of the stereo percussion bus.
    pub fn tick(&mut self) -> [f32; 2] {
        let mut stereo = [0.0; 2];
        let mut active = self.active;
        while active != 0 {
            let index = active.trailing_zeros() as usize;
            active &= active - 1;
            let slot = &mut self.slots[index];
            if let Some(id) = slot.id {
                slot.voice.tick();
                for (sum, sample) in stereo.iter_mut().zip(slot.voice.last) {
                    *sum += sample;
                }
                if slot.voice.finished() {
                    self.voices.finish(id);
                    slot.id = None;
                }
            }
            if !slot.tail_level.is_finished() {
                let level = slot.tail_level.tick();
                for (sum, sample) in stereo.iter_mut().zip(slot.tail) {
                    *sum += sample * level;
                }
            }
            if slot.id.is_none() && slot.tail_level.is_finished() {
                self.active &= !(1 << index);
            }
        }
        stereo
    }
}

struct Slot {
    id: Option<VoiceId>,
    voice: Voice,
    tail: [f32; 2],
    tail_level: LinearRamp,
}

impl Slot {
    fn new(rate: u32) -> Self {
        Self {
            id: None,
            voice: Voice::new(rate),
            tail: [0.0; 2],
            tail_level: LinearRamp::new(0.0),
        }
    }
}

struct Voice {
    rate: u32,
    drum: Drum,
    age: u32,
    length: u32,
    attack: u32,
    base: f32,
    drive: f32,
    noise_mix: f32,
    gain: [f32; 2],
    last: [f32; 2],
    fade: LinearRamp,
    pitch: PitchEnvelope,
    body: Oscillator,
    overtone: Oscillator,
    metal: [Oscillator; METAL_RATIOS.len()],
    noise: WhiteNoise,
    high: StateVariableFilter,
    tone: StateVariableFilter,
}

impl Voice {
    fn new(rate: u32) -> Self {
        Self {
            rate: rate.max(1),
            drum: Drum::Classic808,
            age: 0,
            length: 1,
            attack: 1,
            base: 0.0,
            drive: 1.0,
            noise_mix: 0.0,
            gain: [0.0; 2],
            last: [0.0; 2],
            fade: LinearRamp::new(1.0),
            pitch: PitchEnvelope::new(rate),
            body: Oscillator::new(rate, Waveform::Sine, 0.0),
            overtone: Oscillator::new(rate, Waveform::Sine, 0.0),
            metal: std::array::from_fn(|_| Oscillator::new(rate, Waveform::Square, 0.0)),
            noise: WhiteNoise::new(1),
            high: StateVariableFilter::new(rate, 1000.0, 0.7),
            tone: StateVariableFilter::new(rate, 4000.0, 0.7),
        }
    }

    fn start(&mut self, hit: DrumHit, seed: u32) {
        let p = hit.params.clamped(hit.drum);
        let (hz, drop, sweep_ms, overtone, highpass) = match hit.drum {
            Drum::Classic808 => (50.0, 26.0, 32.0, 0.0, 900.0),
            Drum::PunchKick => (65.0, 31.0, 19.0, 0.0, 1100.0),
            Drum::DeepKick => (39.0, 18.0, 54.0, 0.0, 750.0),
            Drum::Snare => (175.0, 4.0, 55.0, 312.0, 720.0),
            Drum::Clap => (290.0, 0.0, 0.0, 0.0, 1050.0),
            Drum::ClosedHat | Drum::OpenHat => (560.0, 0.0, 0.0, 0.0, 2350.0),
            Drum::Rimshot => (462.0, 10.0, 16.0, 1005.0, 1250.0),
            Drum::Tom => (112.0, 16.0, 80.0, 188.0, 830.0),
            Drum::Metallic => (862.0, 0.0, 0.0, 0.0, 1490.0),
        };
        self.drum = hit.drum;
        let tune = (p.pitch / 12.0).exp2();
        self.base = hz * tune;
        self.age = 0;
        self.length = seconds_to_frames(p.decay * 0.001, self.rate).max(2);
        self.attack =
            seconds_to_frames(p.attack.max(0.25) * 0.001, self.rate).clamp(1, self.length / 2);
        self.drive = 1.0 + p.drive * 0.035;
        self.noise_mix = p.noise * 0.01;
        let pan = (1.0 + p.pan * 0.01) * FRAC_PI_4;
        let velocity = f32::from(hit.velocity.min(127)) / 127.0;
        let output = 0.47 * p.volume * 0.01 * velocity;
        self.gain = [pan.cos().max(0.0) * output, pan.sin() * output];
        self.last = [0.0; 2];
        self.fade.reset(1.0);
        self.pitch.trigger(drop, sweep_ms * 0.001);
        self.body.reset_phase(0.0);
        self.overtone.set_frequency(tune * overtone);
        self.overtone.reset_phase(0.0);
        for (oscillator, ratio) in self.metal.iter_mut().zip(METAL_RATIOS) {
            oscillator.set_frequency(self.base * ratio);
            oscillator.reset_phase(ratio.fract());
        }
        self.noise = WhiteNoise::new(seed);
        self.high.configure(highpass * tune.sqrt(), 0.65);
        self.high.reset();
        self.tone.configure(540.0 * (p.tone * 0.046).exp2(), 0.72);
        self.tone.reset();
    }

    fn finished(&self) -> bool {
        self.age >= self.length || self.fade.value() == 0.0
    }

    fn tick(&mut self) {
        if self.finished() {
            self.last = [0.0; 2];
            return;
        }
        let attack = (self.age as f32 / self.attack as f32).min(1.0);
        let remaining = (self.length - self.age) as f32 / (self.length - self.attack) as f32;
        let decay = remaining.min(1.0).powi(2);
        let noise = self.noise.tick();
        let is_metal = self.drum.is_hat() || self.drum == Drum::Metallic;
        let raw = if is_metal {
            let mut oscillators = self.metal.iter_mut().map(Oscillator::tick);
            let first = oscillators.next().unwrap_or(0.0);
            let second = oscillators.next().unwrap_or(0.0);
            let bank = (first + second + oscillators.sum::<f32>()) / 6.0;
            let metal = if self.drum == Drum::Metallic {
                bank * 0.45 + first * second * 0.55
            } else {
                bank
            };
            self.high.process(
                metal * (1.0 - self.noise_mix) + noise * self.noise_mix,
                FilterMode::HighPass,
            )
        } else {
            self.body.set_frequency(self.base * self.pitch.tick_ratio());
            let fundamental = self.body.tick();
            let overtone = self.overtone.tick();
            let body = match self.drum {
                Drum::Snare => fundamental * 0.64 + overtone * 0.36,
                Drum::Rimshot => fundamental * 0.23 + overtone * 0.77,
                Drum::Tom => fundamental * 0.86 + overtone * 0.14,
                _ => fundamental,
            };
            let mut texture = self.high.process(noise, FilterMode::HighPass);
            if self.drum == Drum::Clap {
                let sec = self.age as f32 / self.rate as f32;
                // Separate noise bursts with short attacks, followed by the shared noise tail.
                let bursts: f32 = [0.0, 0.010, 0.019]
                    .into_iter()
                    .map(|offset| {
                        let phase = (sec - offset) / 0.008;
                        if (0.0..1.0).contains(&phase) {
                            (phase * 12.0).min(1.0) * (1.0 - phase)
                        } else {
                            0.0
                        }
                    })
                    .sum();
                texture *= 0.22 + bursts * 0.78;
            }
            body * (1.0 - self.noise_mix) + texture * self.noise_mix
        };
        let shaped = self.tone.process(raw, FilterMode::LowPass);
        let value = soft_clip(shaped * self.drive) * attack * decay * self.fade.tick();
        self.last = self.gain.map(|gain| gain * value);
        self.age += 1;
    }
}
