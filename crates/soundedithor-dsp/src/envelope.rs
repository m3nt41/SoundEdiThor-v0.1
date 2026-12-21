use crate::signal::{clean, lerp, seconds_to_frames};

/// A sample-counted parameter ramp. Reapplying the same target keeps its progress.
pub struct LinearRamp {
    value: f32,
    start: f32,
    target: f32,
    total: u32,
    remaining: u32,
}

impl LinearRamp {
    pub fn new(value: f32) -> Self {
        let value = clean(value);
        Self {
            value,
            start: value,
            target: value,
            total: 0,
            remaining: 0,
        }
    }

    pub fn reset(&mut self, value: f32) {
        *self = Self::new(value);
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn is_finished(&self) -> bool {
        self.remaining == 0
    }

    pub fn set_target(&mut self, target: f32, frames: u32) {
        let target = clean(target);
        if frames == 0 || target == self.value {
            self.reset(target);
        } else if target != self.target {
            self.start = self.value;
            self.target = target;
            self.total = frames;
            self.remaining = frames;
        }
    }

    /// Advance one sample and return its value, reaching the target on the final sample.
    pub fn tick(&mut self) -> f32 {
        if self.remaining > 0 {
            self.remaining -= 1;
            let elapsed = self.total - self.remaining;
            self.value = lerp(self.start, self.target, elapsed as f32 / self.total as f32);
        }
        self.value
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AdsrParams {
    pub attack_seconds: f32,
    pub decay_seconds: f32,
    pub sustain: f32,
    pub release_seconds: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

pub struct Adsr {
    attack: u32,
    decay: u32,
    sustain: f32,
    release: u32,
    stage: Stage,
    ramp: LinearRamp,
}

impl Adsr {
    pub fn new(sample_rate: u32, params: AdsrParams) -> Self {
        Self {
            attack: seconds_to_frames(params.attack_seconds, sample_rate),
            decay: seconds_to_frames(params.decay_seconds, sample_rate),
            sustain: clean(params.sustain).clamp(0.0, 1.0),
            release: seconds_to_frames(params.release_seconds, sample_rate),
            stage: Stage::Idle,
            ramp: LinearRamp::new(0.0),
        }
    }

    /// Start a new attack from the current level, including during release.
    pub fn note_on(&mut self) {
        self.stage = Stage::Attack;
        self.ramp.reset(self.ramp.value());
        self.ramp.set_target(1.0, self.attack);
        self.advance_stage();
    }

    pub fn note_off(&mut self) {
        if !matches!(self.stage, Stage::Idle | Stage::Release) {
            self.stage = Stage::Release;
            self.ramp.set_target(0.0, self.release);
            self.advance_stage();
        }
    }

    pub fn is_idle(&self) -> bool {
        self.stage == Stage::Idle
    }

    pub fn tick(&mut self) -> f32 {
        let value = self.ramp.tick();
        self.advance_stage();
        value
    }

    fn advance_stage(&mut self) {
        if self.stage == Stage::Attack && self.ramp.is_finished() {
            self.stage = Stage::Decay;
            self.ramp.set_target(self.sustain, self.decay);
        }
        if self.ramp.is_finished() {
            self.stage = match self.stage {
                Stage::Decay => Stage::Sustain,
                Stage::Release => Stage::Idle,
                stage => stage,
            };
        }
    }
}

/// One-shot pitch envelope that starts at a signed offset and returns to unity.
pub struct PitchEnvelope {
    sample_rate: u32,
    offset: LinearRamp,
}

impl PitchEnvelope {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            offset: LinearRamp::new(0.0),
        }
    }

    pub fn trigger(&mut self, semitones: f32, decay_seconds: f32) {
        self.offset.reset(clean(semitones).clamp(-96.0, 96.0));
        self.offset
            .set_target(0.0, seconds_to_frames(decay_seconds, self.sample_rate));
    }

    /// Read the current pitch ratio and then advance one frame.
    pub fn tick_ratio(&mut self) -> f32 {
        let ratio = (self.offset.value() / 12.0).exp2();
        self.offset.tick();
        ratio
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramp_hits_the_endpoint_and_retargets_without_a_jump() {
        let mut ramp = LinearRamp::new(0.0);
        ramp.set_target(1.0, 4);
        assert_eq!(ramp.tick(), 0.25);
        ramp.set_target(1.0, 4);
        assert_eq!(ramp.tick(), 0.5);
        ramp.set_target(0.0, 2);
        assert_eq!(ramp.value(), 0.5);
        assert_eq!(ramp.tick(), 0.25);
        assert_eq!(ramp.tick(), 0.0);
        assert!(ramp.is_finished());
    }

    #[test]
    fn adsr_retriggers_from_the_current_level_and_finishes_on_time() {
        let mut adsr = Adsr::new(
            1000,
            AdsrParams {
                attack_seconds: 0.002,
                decay_seconds: 0.002,
                sustain: 0.5,
                release_seconds: 0.002,
            },
        );
        adsr.note_on();
        assert_eq!(
            std::array::from_fn::<_, 5, _>(|_| adsr.tick()),
            [0.5, 1.0, 0.75, 0.5, 0.5]
        );
        adsr.note_off();
        assert_eq!(adsr.tick(), 0.25);
        adsr.note_on();
        assert_eq!(adsr.tick(), 0.625);
        adsr.note_off();
        assert_eq!(adsr.tick(), 0.3125);
        assert_eq!(adsr.tick(), 0.0);
        assert!(adsr.is_idle());
    }

    #[test]
    fn instantaneous_segments_and_pitch_decay_are_defined() {
        let mut adsr = Adsr::new(
            48_000,
            AdsrParams {
                attack_seconds: 0.0,
                decay_seconds: f32::NAN,
                sustain: 0.3,
                release_seconds: 0.0,
            },
        );
        adsr.note_on();
        assert_eq!(adsr.tick(), 0.3);
        adsr.note_off();
        assert!(adsr.is_idle());
        assert_eq!(adsr.tick(), 0.0);

        let mut pitch = PitchEnvelope::new(1000);
        pitch.trigger(12.0, 0.002);
        assert_eq!(pitch.tick_ratio(), 2.0);
        assert!((pitch.tick_ratio() - std::f32::consts::SQRT_2).abs() < 1.0e-6);
        assert_eq!(pitch.tick_ratio(), 1.0);
        pitch.trigger(-12.0, 0.001);
        assert_eq!(pitch.tick_ratio(), 0.5);
        assert_eq!(pitch.tick_ratio(), 1.0);
    }
}
