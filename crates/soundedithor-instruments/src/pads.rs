#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Drum {
    Classic808,
    PunchKick,
    DeepKick,
    Snare,
    Clap,
    ClosedHat,
    OpenHat,
    Rimshot,
    Tom,
    Metallic,
}

impl Drum {
    pub const ALL: [Self; 10] = [
        Self::Classic808,
        Self::PunchKick,
        Self::DeepKick,
        Self::Snare,
        Self::Clap,
        Self::ClosedHat,
        Self::OpenHat,
        Self::Rimshot,
        Self::Tom,
        Self::Metallic,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Classic808 => "Classic 808 Kick",
            Self::PunchKick => "Punch Kick",
            Self::DeepKick => "Deep Kick",
            Self::Snare => "Snare",
            Self::Clap => "Clap",
            Self::ClosedHat => "Closed Hi-Hat",
            Self::OpenHat => "Open Hi-Hat",
            Self::Rimshot => "Rimshot",
            Self::Tom => "Tom",
            Self::Metallic => "Metallic Percussion",
        }
    }

    pub fn defaults(self) -> DrumParams {
        // Values are in the units of the pad controls.
        let (decay, tone, attack, drive, noise, volume) = match self {
            Self::Classic808 => (530.0, 46.0, 0.4, 25.0, 3.0, 80.0),
            Self::PunchKick => (186.0, 65.0, 0.3, 54.0, 8.0, 78.0),
            Self::DeepKick => (820.0, 32.0, 0.8, 18.0, 1.0, 83.0),
            Self::Snare => (212.0, 59.0, 0.4, 15.0, 76.0, 73.0),
            Self::Clap => (255.0, 51.0, 0.5, 12.0, 91.0, 68.0),
            Self::ClosedHat => (63.0, 75.0, 0.4, 12.0, 36.0, 62.0),
            Self::OpenHat => (454.0, 68.0, 1.2, 9.0, 43.0, 63.0),
            Self::Rimshot => (72.0, 62.0, 0.3, 22.0, 18.0, 70.0),
            Self::Tom => (315.0, 49.0, 0.7, 17.0, 9.0, 74.0),
            Self::Metallic => (392.0, 76.0, 1.4, 26.0, 16.0, 62.0),
        };
        DrumParams {
            pitch: 0.0,
            decay,
            tone,
            attack,
            drive,
            noise,
            volume,
            pan: 0.0,
        }
    }

    pub(crate) fn is_hat(self) -> bool {
        matches!(self, Self::ClosedHat | Self::OpenHat)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DrumHit {
    pub drum: Drum,
    pub params: DrumParams,
    /// MIDI-style velocity. Zero is silent and values above 127 are clamped.
    pub velocity: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DrumParams {
    pub pitch: f32,
    pub decay: f32,
    pub tone: f32,
    pub attack: f32,
    pub drive: f32,
    pub noise: f32,
    pub volume: f32,
    pub pan: f32,
}

impl DrumParams {
    pub(crate) fn clamped(mut self, drum: Drum) -> Self {
        let mut defaults = drum.defaults();
        for parameter in DrumParam::ALL {
            let (min, max, _) = parameter.limits();
            let value = parameter.value(&mut self);
            *value = if value.is_finite() {
                value.clamp(min, max)
            } else {
                *parameter.value(&mut defaults)
            };
        }
        self
    }
}

#[derive(Clone, Copy)]
pub enum DrumParam {
    Pitch,
    Decay,
    Tone,
    Attack,
    Drive,
    Noise,
    Volume,
    Pan,
}

impl DrumParam {
    pub const ALL: [Self; 8] = [
        Self::Pitch,
        Self::Decay,
        Self::Tone,
        Self::Attack,
        Self::Drive,
        Self::Noise,
        Self::Volume,
        Self::Pan,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Pitch => "Pitch",
            Self::Decay => "Decay",
            Self::Tone => "Tone",
            Self::Attack => "Attack",
            Self::Drive => "Drive",
            Self::Noise => "Noise",
            Self::Volume => "Volume",
            Self::Pan => "Pan",
        }
    }

    /// Inclusive bounds and unit suffix for this control.
    pub const fn limits(self) -> (f32, f32, &'static str) {
        match self {
            Self::Pitch => (-12.0, 12.0, " st"),
            Self::Decay => (25.0, 2000.0, " ms"),
            Self::Attack => (0.0, 25.0, " ms"),
            Self::Pan => (-100.0, 100.0, "%"),
            _ => (0.0, 100.0, "%"),
        }
    }

    pub fn value(self, params: &mut DrumParams) -> &mut f32 {
        match self {
            Self::Pitch => &mut params.pitch,
            Self::Decay => &mut params.decay,
            Self::Tone => &mut params.tone,
            Self::Attack => &mut params.attack,
            Self::Drive => &mut params.drive,
            Self::Noise => &mut params.noise,
            Self::Volume => &mut params.volume,
            Self::Pan => &mut params.pan,
        }
    }
}
