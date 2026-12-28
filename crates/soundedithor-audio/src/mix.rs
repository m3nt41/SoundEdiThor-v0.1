use soundedithor_dsp::{LinearRamp, db_to_gain, gain_to_db};
use soundedithor_sequencer::{MAX_FADER_DB, MIN_FADER_DB, MixSettings, SUPPORTED_TRACKS, TrackId};

pub const MAX_FADER_GAIN: f32 = 1.995_262_3;

pub fn fader_gain(db: f32) -> f32 {
    if db.is_finite() && db > MIN_FADER_DB {
        db_to_gain(db.min(MAX_FADER_DB))
    } else {
        0.0
    }
}

pub fn fader_db(gain: f32) -> f32 {
    gain_to_db(gain.max(0.0)).clamp(MIN_FADER_DB, MAX_FADER_DB)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackMix {
    pub id: TrackId,
    pub settings: MixSettings,
}

pub type TrackMixes = [Option<TrackMix>; SUPPORTED_TRACKS];
pub type TrackMeters = [Option<TrackMeter>; SUPPORTED_TRACKS];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Meter {
    pub peak: [f32; 2],
    pub rms: [f32; 2],
    pub clipping: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackMeter {
    pub id: TrackId,
    pub meter: Meter,
}

#[derive(Default)]
pub(super) struct MeterAccumulator {
    peak: [f32; 2],
    energy: [f32; 2],
    clipping: bool,
}

impl MeterAccumulator {
    pub fn observe(&mut self, stereo: [f32; 2]) {
        for (channel, sample) in stereo.into_iter().enumerate() {
            let magnitude = sample.abs();
            self.peak[channel] = self.peak[channel].max(magnitude);
            self.energy[channel] += sample * sample;
            self.clipping |= magnitude >= 1.0;
        }
    }

    pub fn read(&self, frames: usize) -> Meter {
        Meter {
            peak: self.peak,
            rms: self
                .energy
                .map(|value| (value / frames.max(1) as f32).sqrt()),
            clipping: self.clipping,
        }
    }
}

pub(super) struct StereoGain {
    ramps: [LinearRamp; 2],
    target: [f32; 2],
}

impl StereoGain {
    pub fn new(gain: f32) -> Self {
        Self {
            ramps: [LinearRamp::new(gain), LinearRamp::new(gain)],
            target: [gain; 2],
        }
    }

    /// Stereo balance attenuates the opposite side while keeping unity in the center.
    pub fn set(&mut self, gain: f32, pan: f32, frames: u32) {
        let pan = if pan.is_finite() {
            pan.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        self.target = [
            gain * (1.0 - pan.max(0.0)).sqrt(),
            gain * (1.0 + pan.min(0.0)).sqrt(),
        ];
        for (ramp, target) in self.ramps.iter_mut().zip(self.target) {
            ramp.set_target(target, frames);
        }
    }

    pub fn settle(&mut self) {
        for (ramp, value) in self.ramps.iter_mut().zip(self.target) {
            ramp.reset(value);
        }
    }

    pub fn process(&mut self, stereo: [f32; 2]) -> [f32; 2] {
        [
            stereo[0] * self.ramps[0].tick(),
            stereo[1] * self.ramps[1].tick(),
        ]
    }
}

/// Keep transients from every block drained in one UI update, keyed by track identity.
pub(super) fn merge_track_peaks(current: &mut TrackMeters, earlier: &TrackMeters) {
    for track in current.iter_mut().flatten() {
        if let Some(previous) = earlier.iter().flatten().find(|prior| prior.id == track.id) {
            for (peak, prior) in track.meter.peak.iter_mut().zip(previous.meter.peak) {
                *peak = peak.max(prior);
            }
            track.meter.clipping |= previous.meter.clipping;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fader_floors_and_stereo_balance_ramp_to_the_requested_level() {
        assert_eq!(fader_gain(MIN_FADER_DB), 0.0);
        assert_eq!(fader_gain(0.0), 1.0);
        assert_eq!(fader_db(0.0), MIN_FADER_DB);
        assert!((fader_gain(-6.0206) - 0.5).abs() < 0.00001);
        assert!((fader_gain(MAX_FADER_DB) - MAX_FADER_GAIN).abs() < 0.00001);

        let mut balance = StereoGain::new(1.0);
        balance.set(1.0, 1.0, 4);
        for left in [0.75, 0.5, 0.25, 0.0] {
            assert_eq!(balance.process([1.0, 1.0]), [left, 1.0]);
        }
        balance.set(0.5, -1.0, 4);
        balance.settle();
        assert_eq!(balance.process([1.0, 1.0]), [0.5, 0.0]);
    }

    #[test]
    fn meter_keeps_peak_and_clipping_without_confusing_reordered_tracks() {
        let mut accumulator = MeterAccumulator::default();
        accumulator.observe([1.25, -0.25]);
        accumulator.observe([-0.75, 0.25]);
        let reading = accumulator.read(2);
        assert_eq!(reading.peak, [1.25, 0.25]);
        assert_eq!(reading.rms, [1.0625_f32.sqrt(), 0.25]);
        assert!(reading.clipping);
        let mut old = [None; SUPPORTED_TRACKS];
        old[0] = Some(TrackMeter {
            id: TrackId(2),
            meter: reading,
        });
        let mut current = [None; SUPPORTED_TRACKS];
        current[0] = Some(TrackMeter {
            id: TrackId(3),
            meter: Meter::default(),
        });
        current[1] = Some(TrackMeter {
            id: TrackId(2),
            meter: Meter::default(),
        });
        merge_track_peaks(&mut current, &old);
        assert_eq!(current[0].unwrap().meter, Meter::default());
        let held = current[1].unwrap().meter;
        assert_eq!(held.rms, [0.0; 2]);
        assert_eq!(held.peak, reading.peak);
        assert!(held.clipping);
    }
}
