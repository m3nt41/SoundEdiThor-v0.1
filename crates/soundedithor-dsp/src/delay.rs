use std::collections::TryReserveError;

use crate::signal::{clean, lerp};

/// Fractional delay storage with capacity fixed at construction.
pub struct DelayLine {
    samples: Vec<f32>,
    write: usize,
}

impl DelayLine {
    /// Allocate and clear storage off the audio thread. The minimum capacity is one sample.
    pub fn try_new(max_delay_samples: usize) -> Result<Self, TryReserveError> {
        let length = max_delay_samples.max(1);
        let mut samples = Vec::new();
        samples.try_reserve_exact(length)?;
        samples.resize(length, 0.0);
        Ok(Self { samples, write: 0 })
    }

    /// Clear the entire buffer. Do this off the audio thread for large buffers.
    pub fn reset(&mut self) {
        self.samples.fill(0.0);
        self.write = 0;
    }

    /// Read relative to the next write. A one-sample delay reads the last input.
    pub fn tap(&self, delay_samples: f32) -> f32 {
        let length = self.samples.len();
        let delay = clean(delay_samples).clamp(1.0, length as f32);
        let whole = (delay as usize).min(length);
        let recent = if self.write >= whole {
            self.write - whole
        } else {
            length - (whole - self.write)
        };
        let older = if recent == 0 { length - 1 } else { recent - 1 };
        lerp(
            self.samples[recent],
            self.samples[older],
            delay - whole as f32,
        )
    }

    pub fn push(&mut self, sample: f32) {
        self.samples[self.write] = clean(sample);
        self.write += 1;
        if self.write == self.samples.len() {
            self.write = 0;
        }
    }

    /// Read the tap before pushing the new sample, for an ordinary feed-forward delay.
    pub fn process(&mut self, input: f32, delay_samples: f32) -> f32 {
        let output = self.tap(delay_samples);
        self.push(input);
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_taps_interpolate_across_the_ring_seam() {
        let mut delay = DelayLine::try_new(4).unwrap();
        for sample in [1.0, 2.0, 3.0, 4.0, 5.0] {
            delay.push(sample);
        }
        assert_eq!(delay.tap(1.0), 5.0);
        assert_eq!(delay.tap(1.5), 4.5);
        assert_eq!(delay.tap(3.5), 2.5);
        assert_eq!(delay.tap(4.0), 2.0);
        assert_eq!(delay.tap(4000.0), 2.0);
        assert_eq!(delay.tap(f32::NAN), 5.0);
        delay.reset();
        assert_eq!(delay.tap(1.5), 0.0);
    }

    #[test]
    fn integer_delay_preserves_impulse_timing_and_rejects_invalid_input() {
        let mut delay = DelayLine::try_new(3).unwrap();
        let output = [1.0, 0.0, f32::NAN, 0.0, 0.0, 0.0, 0.0].map(|x| delay.process(x, 3.0));
        assert_eq!(output, [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
        assert!(DelayLine::try_new(usize::MAX).is_err());
    }
}
