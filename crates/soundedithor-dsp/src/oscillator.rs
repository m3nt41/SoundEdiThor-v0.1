use crate::signal::clean;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waveform {
    Sine,
    Triangle,
    Saw,
    Square,
}

/// Periodic oscillator with a normalized phase and PolyBLEP for step discontinuities.
pub struct Oscillator {
    waveform: Waveform,
    inverse_rate: f64,
    phase: f64,
    step: f64,
}

impl Oscillator {
    pub fn new(sample_rate: u32, waveform: Waveform, frequency_hz: f32) -> Self {
        let mut oscillator = Self {
            waveform,
            inverse_rate: 1.0 / f64::from(sample_rate.max(1)),
            phase: 0.0,
            step: 0.0,
        };
        oscillator.set_frequency(frequency_hz);
        oscillator
    }

    /// Update the rate without changing the current phase.
    pub fn set_frequency(&mut self, frequency_hz: f32) {
        self.step = (f64::from(clean(frequency_hz)) * self.inverse_rate).clamp(0.0, 0.49);
    }

    pub fn set_waveform(&mut self, waveform: Waveform) {
        self.waveform = waveform;
    }

    /// Set the normalized phase, wrapping finite values around one cycle.
    pub fn reset_phase(&mut self, phase: f32) {
        let phase = f64::from(clean(phase));
        self.phase = phase - phase.floor();
    }

    pub fn tick(&mut self) -> f32 {
        let phase = self.phase;
        let sample = match self.waveform {
            Waveform::Sine => (std::f32::consts::TAU * phase as f32).sin(),
            Waveform::Triangle => (1.0 - 4.0 * (phase - 0.5).abs()) as f32,
            Waveform::Saw => (2.0 * phase - 1.0 - poly_blep(phase, self.step)) as f32,
            Waveform::Square => {
                let (sample, falling) = if phase < 0.5 {
                    (1.0, phase + 0.5)
                } else {
                    (-1.0, phase - 0.5)
                };
                (sample + poly_blep(phase, self.step) - poly_blep(falling, self.step)) as f32
            }
        };
        self.phase += self.step;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        sample
    }
}

fn poly_blep(phase: f64, step: f64) -> f64 {
    // The normalized step is below one half-cycle. A zero step hits neither branch.
    if phase < step {
        let x = phase / step - 1.0;
        -(x * x)
    } else if phase > 1.0 - step {
        let x = (phase - 1.0) / step + 1.0;
        x * x
    } else {
        0.0
    }
}

/// Bipolar modulation with a depth in the range 0..=1.
pub struct Lfo {
    oscillator: Oscillator,
    depth: f32,
}

impl Lfo {
    pub fn new(sample_rate: u32, waveform: Waveform, frequency_hz: f32, depth: f32) -> Self {
        let mut lfo = Self {
            oscillator: Oscillator::new(sample_rate, waveform, frequency_hz),
            depth: 0.0,
        };
        lfo.set_depth(depth);
        lfo
    }

    pub fn set_frequency(&mut self, frequency_hz: f32) {
        self.oscillator.set_frequency(frequency_hz);
    }

    pub fn set_depth(&mut self, depth: f32) {
        self.depth = clean(depth).clamp(0.0, 1.0);
    }

    pub fn reset_phase(&mut self, phase: f32) {
        self.oscillator.reset_phase(phase);
    }

    pub fn tick(&mut self) -> f32 {
        self.oscillator.tick() * self.depth
    }
}

/// Seeded white noise. Each instance owns its generator state for repeatable rendering.
pub struct WhiteNoise(u32);

impl WhiteNoise {
    pub fn new(seed: u32) -> Self {
        Self(if seed == 0 { 0x6D2B_79F5 } else { seed })
    }

    pub fn tick(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 * (1.0 / 8_388_608.0) - 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oscillators_keep_phase_and_finite_output_at_invalid_controls() {
        let mut oscillator = Oscillator::new(48_000, Waveform::Sine, 12_000.0);
        assert_eq!(oscillator.tick(), 0.0);
        oscillator.set_frequency(6_000.0);
        assert_eq!(oscillator.tick(), 1.0);
        oscillator.reset_phase(-0.75);
        oscillator.set_frequency(f32::NAN);
        assert_eq!(oscillator.tick(), 1.0);
        assert_eq!(oscillator.tick(), 1.0);
        oscillator.set_frequency(f32::MAX);
        for waveform in [
            Waveform::Sine,
            Waveform::Triangle,
            Waveform::Saw,
            Waveform::Square,
        ] {
            oscillator.set_waveform(waveform);
            assert!((0..500).all(|_| (-1.0..=1.0).contains(&oscillator.tick())));
        }
    }

    #[test]
    fn modulation_and_noise_are_bounded_and_repeatable() {
        let mut lfo = Lfo::new(48_000, Waveform::Sine, 0.5, 0.4);
        lfo.reset_phase(0.25);
        assert_eq!(lfo.tick(), 0.4);
        lfo.set_depth(f32::NAN);
        assert_eq!(lfo.tick(), 0.0);

        let (mut a, mut b) = (WhiteNoise::new(0), WhiteNoise::new(0));
        let mut sum = 0.0;
        let mut squared = 0.0;
        for _ in 0..8192 {
            let sample = a.tick();
            assert_eq!(sample, b.tick());
            assert!((-1.0..1.0).contains(&sample));
            sum += sample;
            squared += sample * sample;
        }
        assert!((sum / 8192.0_f32).abs() < 0.025);
        assert!((squared / 8192.0 - 1.0 / 3.0).abs() < 0.025);
    }
}
