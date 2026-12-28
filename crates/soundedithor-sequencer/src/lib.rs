use soundedithor_instruments::{Drum, DrumHit, DrumParams};

mod arrangement;
mod piano;
pub use arrangement::{
    Arrangement, Clip, ClipId, ClipSource, Instrument, LoopRegion, MAX_FADER_DB,
    MAX_TIMELINE_TICKS, MIN_FADER_DB, MixSettings, SUPPORTED_TRACKS, SongClip, SongPattern,
    SongPlayback, SongTrack, TICKS_PER_BAR, Track, TrackId, TrackSound,
};
pub use piano::{
    MAX_NOTES, NoteGate, NoteId, PIANO_TICKS, PPQ, PianoClock, PianoNote, PianoPattern,
    PianoPlayback,
};

const MAX_STEPS: usize = 64;
pub const MAX_SWING: u8 = 75;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternId(pub u64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PatternLength {
    #[default]
    Steps16,
    Steps32,
    Steps64,
}

impl PatternLength {
    pub const ALL: [Self; 3] = [Self::Steps16, Self::Steps32, Self::Steps64];

    pub const fn steps(self) -> usize {
        match self {
            Self::Steps16 => 16,
            Self::Steps32 => 32,
            Self::Steps64 => 64,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane {
    enabled: u64,
    velocity: [u8; MAX_STEPS],
    pub muted: bool,
    pub solo: bool,
}

impl Default for Lane {
    fn default() -> Self {
        Self {
            enabled: 0,
            velocity: [100; MAX_STEPS],
            muted: false,
            solo: false,
        }
    }
}

impl Lane {
    pub fn enabled(&self, step: usize) -> bool {
        step < MAX_STEPS && self.enabled & (1 << step) != 0
    }

    pub fn toggle(&mut self, step: usize) {
        if step < MAX_STEPS {
            self.enabled ^= 1 << step;
        }
    }

    pub fn erase(&mut self, step: usize) {
        if step < MAX_STEPS {
            self.enabled &= !(1 << step);
        }
    }

    pub fn velocity(&self, step: usize) -> u8 {
        self.velocity.get(step).copied().unwrap_or(0)
    }

    /// Editing velocity does not enable a step.
    pub fn set_velocity(&mut self, step: usize, velocity: u8) {
        if let Some(value) = self.velocity.get_mut(step) {
            *value = velocity.clamp(1, 127);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    pub id: PatternId,
    pub length: PatternLength,
    pub swing: u8,
    lanes: [Lane; Drum::ALL.len()],
}

impl Pattern {
    pub fn empty(id: PatternId) -> Self {
        Self {
            id,
            length: PatternLength::default(),
            swing: 0,
            lanes: [Lane::default(); Drum::ALL.len()],
        }
    }

    pub fn starter(id: PatternId) -> Self {
        let mut pattern = Self::empty(id);
        for (drum, steps) in [
            (Drum::Classic808, &[0, 6, 8, 11][..]),
            (Drum::Snare, &[4, 12][..]),
            (Drum::ClosedHat, &[0, 2, 4, 6, 8, 10, 12][..]),
            (Drum::OpenHat, &[14][..]),
        ] {
            let lane = pattern.lane_mut(drum);
            for &step in steps {
                lane.toggle(step);
                lane.set_velocity(step, if drum == Drum::ClosedHat { 62 } else { 106 });
            }
        }
        pattern
    }

    pub fn lane(&self, drum: Drum) -> &Lane {
        &self.lanes[drum.index()]
    }

    pub fn lane_mut(&mut self, drum: Drum) -> &mut Lane {
        &mut self.lanes[drum.index()]
    }

    pub fn has_steps(&self) -> bool {
        self.lanes.iter().any(|lane| lane.enabled != 0)
    }

    /// Clear all programmed hits, including hidden steps, while keeping channel settings.
    pub fn clear_steps(&mut self) {
        for lane in &mut self.lanes {
            lane.enabled = 0;
            lane.velocity = [100; MAX_STEPS];
        }
    }

    /// Isolate each programmed pad while keeping its steps, swing and prior mute/solo result.
    pub fn split_pads(&self) -> impl Iterator<Item = (Drum, Self)> + '_ {
        let any_solo = self.lanes.iter().any(|lane| lane.solo);
        Drum::ALL.into_iter().filter_map(move |drum| {
            let mut lane = *self.lane(drum);
            if lane.enabled == 0 {
                return None;
            }
            lane.muted |= any_solo && !lane.solo;
            lane.solo = false;
            let mut pattern = Self::empty(self.id);
            pattern.length = self.length;
            pattern.swing = self.swing;
            *pattern.lane_mut(drum) = lane;
            Some((drum, pattern))
        })
    }
}

/// Complete, bounded copy published from the editor. Construct it off the audio thread.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternPlayback {
    pub pattern: Pattern,
    pub kit: [DrumParams; Drum::ALL.len()],
}

impl PatternPlayback {
    pub fn hits(&self, step: usize) -> impl Iterator<Item = DrumHit> + '_ {
        let solo = self.pattern.lanes.iter().any(|lane| lane.solo);
        Drum::ALL.into_iter().filter_map(move |drum| {
            let lane = self.pattern.lane(drum);
            (step < self.pattern.length.steps()
                && (!solo || lane.solo)
                && !lane.muted
                && lane.enabled(step))
            .then(|| DrumHit {
                drum,
                params: self.kit[drum.index()],
                velocity: lane.velocity(step),
            })
        })
    }
}

/// Follows the transport's sample-derived beat clock. Each global step fires at most once.
#[derive(Default)]
pub struct StepClock {
    last: Option<u64>,
    next: u64,
    swing: u8,
}

impl StepClock {
    fn pair_timing(ticks_per_beat: u64, swing: u8) -> (u64, u64) {
        let pair = (ticks_per_beat / 2).max(2);
        let sixteenth = pair / 2;
        let odd_start =
            sixteenth + (u128::from(sixteenth) * u128::from(swing.min(MAX_SWING)) / 100) as u64;
        (pair, odd_start)
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Adopt an existing position after a seek without replaying a step already in progress.
    pub fn seek(&mut self, ticks: u64, ticks_per_beat: u64, swing: u8) {
        self.reset();
        let (pair, odd_start) = Self::pair_timing(ticks_per_beat, swing);
        self.last = ticks
            .checked_sub(1)
            .map(|previous| previous / pair * 2 + u64::from(previous % pair >= odd_start));
    }

    pub fn advance(&mut self, ticks: u64, ticks_per_beat: u64, pattern: &Pattern) -> Option<usize> {
        if ticks < self.next && self.swing == pattern.swing {
            return None;
        }
        let (pair, odd_start) = Self::pair_timing(ticks_per_beat, pattern.swing);
        let index = ticks / pair * 2 + u64::from(ticks % pair >= odd_start);
        let due = self.last.is_none_or(|last| index > last);
        let last = self.last.map_or(index, |last| last.max(index));
        self.last = Some(last);
        self.swing = pattern.swing;
        let next = last.saturating_add(1);
        self.next = (next / 2)
            .saturating_mul(pair)
            .saturating_add(if next % 2 == 1 { odd_start } else { 0 });
        due.then_some((index % pattern.length.steps() as u64) as usize)
    }

    pub fn current(&self, length: PatternLength) -> Option<usize> {
        self.last
            .map(|index| (index % length.steps() as u64) as usize)
    }
}
