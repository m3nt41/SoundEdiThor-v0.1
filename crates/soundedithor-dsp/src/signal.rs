pub(crate) fn clean(value: f32) -> f32 {
    if value.is_finite() && value.abs() >= 1.0e-20 {
        value
    } else {
        0.0
    }
}

/// Interpolate between finite samples. The fraction is clamped to the segment.
pub fn lerp(start: f32, end: f32, fraction: f32) -> f32 {
    let fraction = clean(fraction).clamp(0.0, 1.0);
    clean(clean(start) * (1.0 - fraction) + clean(end) * fraction)
}

/// Round a duration to the nearest number of samples, saturating at `u32::MAX`.
pub fn seconds_to_frames(seconds: f32, sample_rate: u32) -> u32 {
    (f64::from(clean(seconds)) * f64::from(sample_rate.max(1))).round() as u32
}

/// Convert a gain in decibels to amplitude, with at most 60 dB of boost.
pub fn db_to_gain(db: f32) -> f32 {
    if db.is_nan() {
        return 0.0;
    }
    clean(10.0_f32.powf(db.min(60.0) * 0.05))
}

/// Convert amplitude to decibels relative to unity. Zero maps to negative infinity.
pub fn gain_to_db(gain: f32) -> f32 {
    20.0 * clean(gain).abs().log10()
}

/// Symmetric saturation with unity slope at zero. Apply input gain to set drive.
pub fn soft_clip(sample: f32) -> f32 {
    clean(sample).tanh()
}

/// Bound a sample to full scale and flag a peak at or above full scale.
pub fn clip_sample(sample: f32) -> (f32, bool) {
    let sample = clean(sample);
    (sample.clamp(-1.0, 1.0), sample.abs() >= 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_conversions_and_clips_are_bounded() {
        assert_eq!(db_to_gain(0.0), 1.0);
        assert_eq!(db_to_gain(f32::NEG_INFINITY), 0.0);
        assert_eq!(db_to_gain(f32::NAN), 0.0);
        assert_eq!(gain_to_db(0.0), f32::NEG_INFINITY);
        assert!((gain_to_db(db_to_gain(-18.0)) + 18.0).abs() < 1.0e-5);
        assert_eq!(clip_sample(-20.0), (-1.0, true));
        assert_eq!(clip_sample(1.0), (1.0, true));
        assert_eq!(clip_sample(f32::NAN), (0.0, false));
        assert!(soft_clip(0.25) < soft_clip(2.0));
        assert_eq!(soft_clip(-2.0), -soft_clip(2.0));
        assert_eq!(soft_clip(f32::MAX), 1.0);
    }

    #[test]
    fn interpolation_and_durations_handle_edges() {
        assert_eq!(lerp(-1.0, 1.0, 0.25), -0.5);
        assert_eq!(lerp(f32::NAN, 1.0, -1.0), 0.0);
        assert_eq!(lerp(f32::MAX, f32::MIN, 0.5), 0.0);
        assert_eq!(seconds_to_frames(0.008, 48_000), 384);
        assert_eq!(seconds_to_frames(-0.1, 48_000), 0);
        assert_eq!(seconds_to_frames(f32::INFINITY, 48_000), 0);
    }
}
