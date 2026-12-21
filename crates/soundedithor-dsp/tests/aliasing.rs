use std::f64::consts::TAU;

use soundedithor_dsp::{Oscillator, Waveform};

const FRAMES: usize = 1024;

// Coherent sampling places every intended harmonic in a single bin. Project out those bins
// and DC, then measure the fraction of AC power left over. Folded energy landing in a legal
// bin is indistinguishable from its intended harmonic and is excluded from this measure.
fn residual_fraction(samples: &[f64; FRAMES], fundamental: usize, odd_only: bool) -> f64 {
    let count = FRAMES as f64;
    let dc = samples.iter().sum::<f64>() / count;
    let ac_power = samples
        .iter()
        .map(|sample| (sample - dc).powi(2))
        .sum::<f64>()
        / count;
    let last_harmonic = (FRAMES / 2 - 1) / fundamental;
    let mut intended_power = 0.0;
    for harmonic in 1..=last_harmonic {
        if odd_only && harmonic.is_multiple_of(2) {
            continue;
        }
        let angular_step = TAU * (harmonic * fundamental) as f64 / count;
        let (mut sine, mut cosine) = (0.0, 0.0);
        for (index, sample) in samples.iter().enumerate() {
            let (sin, cos) = (angular_step * index as f64).sin_cos();
            sine += sample * sin;
            cosine += sample * cos;
        }
        intended_power += 2.0 * (sine * sine + cosine * cosine) / (count * count);
    }
    (ac_power - intended_power).max(f64::EPSILON) / ac_power
}

#[test]
fn polyblep_reduces_residual_energy_for_saw_and_square() {
    for sample_rate in [44_100, 48_000] {
        for fundamental in [127, 213, 301] {
            let frequency = sample_rate as f32 * fundamental as f32 / FRAMES as f32;
            for waveform in [Waveform::Saw, Waveform::Square] {
                let is_square = waveform == Waveform::Square;
                let raw = std::array::from_fn(|index| {
                    let phase = (index * fundamental % FRAMES) as f64 / FRAMES as f64;
                    if is_square {
                        if phase < 0.5 { 1.0 } else { -1.0 }
                    } else {
                        2.0 * phase - 1.0
                    }
                });
                let mut oscillator = Oscillator::new(sample_rate, waveform, frequency);
                let corrected = std::array::from_fn(|_| f64::from(oscillator.tick()));
                let baseline = residual_fraction(&raw, fundamental, is_square);
                let improved = residual_fraction(&corrected, fundamental, is_square);
                let reduction_db = 10.0 * (baseline / improved).log10();
                println!(
                    "{sample_rate} Hz · {waveform:?} · {frequency:.2} Hz: {reduction_db:.2} dB residual reduction"
                );
                assert!(reduction_db >= 6.0);
            }
        }
    }
}
