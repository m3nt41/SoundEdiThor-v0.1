use std::f32::consts::{PI, TAU};

use crate::signal::clean;

const INPUT_HEADROOM: f32 = 32.0;
const STATE_HEADROOM: f32 = 512.0;

#[derive(Clone, Copy, Debug)]
pub enum FilterMode {
    LowPass,
    BandPass,
    HighPass,
}

/// Trapezoidally integrated state-variable filter with cutoff prewarping.
pub struct StateVariableFilter {
    sample_rate: f32,
    integrator_1: f32,
    integrator_2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    damping: f32,
}

impl StateVariableFilter {
    pub fn new(sample_rate: u32, cutoff_hz: f32, q: f32) -> Self {
        let mut filter = Self {
            sample_rate: sample_rate.max(1) as f32,
            integrator_1: 0.0,
            integrator_2: 0.0,
            a1: 0.0,
            a2: 0.0,
            a3: 0.0,
            damping: 0.0,
        };
        filter.configure(cutoff_hz, q);
        filter
    }

    /// Set cutoff and Q without clearing history. Smooth the controls when automating them.
    pub fn configure(&mut self, cutoff_hz: f32, q: f32) {
        let ceiling = self.sample_rate * 0.45;
        let cutoff = clean(cutoff_hz).clamp(5.0_f32.min(ceiling), ceiling);
        self.damping = 1.0 / clean(q).clamp(0.25, 8.0);
        let g = (PI * cutoff / self.sample_rate).tan();
        self.a1 = 1.0 / (1.0 + g * (g + self.damping));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }

    pub fn reset(&mut self) {
        self.integrator_1 = 0.0;
        self.integrator_2 = 0.0;
    }

    pub fn process(&mut self, input: f32, mode: FilterMode) -> f32 {
        let input = clean(input).clamp(-INPUT_HEADROOM, INPUT_HEADROOM);
        let delta = input - self.integrator_2;
        let band = self.a1 * self.integrator_1 + self.a2 * delta;
        let low = self.integrator_2 + self.a2 * self.integrator_1 + self.a3 * delta;
        self.integrator_1 =
            clean(2.0 * band - self.integrator_1).clamp(-STATE_HEADROOM, STATE_HEADROOM);
        self.integrator_2 =
            clean(2.0 * low - self.integrator_2).clamp(-STATE_HEADROOM, STATE_HEADROOM);
        clean(match mode {
            FilterMode::LowPass => low,
            FilterMode::BandPass => band,
            FilterMode::HighPass => input - self.damping * band - low,
        })
    }
}

/// First-order DC blocker for a normalized audio bus, with a 5 Hz corner.
pub struct DcBlocker {
    pole: f32,
    scale: f32,
    previous_input: f32,
    previous_output: f32,
}

impl DcBlocker {
    pub fn new(sample_rate: u32) -> Self {
        let pole = (-TAU * 5.0 / sample_rate.max(1) as f32)
            .exp()
            .min(1.0 - f32::EPSILON);
        Self {
            pole,
            scale: (1.0 + pole) * 0.5,
            previous_input: 0.0,
            previous_output: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.previous_input = 0.0;
        self.previous_output = 0.0;
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let input = clean(input).clamp(-INPUT_HEADROOM, INPUT_HEADROOM);
        let output =
            clean(self.scale * (input - self.previous_input) + self.pole * self.previous_output);
        self.previous_input = input;
        self.previous_output = output;
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_passes_and_rejects_the_expected_bands() {
        let rms = |frequency: f32, mode| {
            let mut filter =
                StateVariableFilter::new(48_000, 1000.0, std::f32::consts::FRAC_1_SQRT_2);
            let mut energy = 0.0;
            for i in 0..4800 {
                let input = (TAU * frequency * i as f32 / 48_000.0).sin();
                let sample = filter.process(input, mode);
                if i >= 2400 {
                    energy += sample * sample;
                }
            }
            (energy / 2400.0_f32).sqrt()
        };
        assert!(rms(100.0, FilterMode::LowPass) > 0.65);
        assert!(rms(10_000.0, FilterMode::LowPass) < 0.02);
        assert!(rms(100.0, FilterMode::HighPass) < 0.02);
        assert!(rms(10_000.0, FilterMode::HighPass) > 0.65);
        assert!(rms(1000.0, FilterMode::BandPass) > rms(100.0, FilterMode::BandPass) * 5.0);
    }

    #[test]
    fn resonant_filter_stays_finite_and_dc_blocker_settles() {
        for cutoff in [0.0, 3000.0, f32::MAX, f32::NAN] {
            let mut filter = StateVariableFilter::new(44_100, cutoff, f32::MAX);
            let mut output = filter.process(1.0, FilterMode::LowPass);
            for _ in 0..88_200 {
                assert!(output.is_finite() && output.abs() < 4.0);
                output = filter.process(f32::NAN, FilterMode::LowPass);
            }
            assert!(output.abs() < 0.01);
            filter.reset();
            assert_eq!(filter.process(f32::INFINITY, FilterMode::HighPass), 0.0);
        }
        let mut blocker = DcBlocker::new(48_000);
        assert!(blocker.process(0.4) > 0.39);
        for _ in 0..96_000 {
            blocker.process(0.4);
        }
        assert!(blocker.process(0.4).abs() < 1.0e-8);
        blocker.reset();
        assert_eq!(blocker.process(f32::NAN), 0.0);
    }

    #[test]
    fn filter_keeps_headroom_during_rapid_modulation() {
        let mut filter = StateVariableFilter::new(48_000, 1000.0, 1.0);
        let mut noise = crate::WhiteNoise::new(17);
        for index in 0..48_000 {
            let (cutoff, q) = if index % 32 < 16 {
                (5.0, 0.25)
            } else {
                (21_599.0, 8.0)
            };
            filter.configure(cutoff, q);
            let output = filter.process(noise.tick() * INPUT_HEADROOM, FilterMode::HighPass);
            assert!(output.abs() < 4096.0);
            assert!(filter.integrator_1.abs() <= STATE_HEADROOM);
            assert!(filter.integrator_2.abs() <= STATE_HEADROOM);
        }
    }
}
