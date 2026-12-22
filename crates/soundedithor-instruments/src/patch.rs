use serde::{Deserialize, Serialize};
use soundedithor_dsp::Waveform;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SynthKind {
    Bass,
    Astra,
    Graphite,
}

impl SynthKind {
    pub const ALL: [Self; 3] = [Self::Bass, Self::Astra, Self::Graphite];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Bass => "Sub Core 808",
            Self::Astra => "Astra Synth",
            Self::Graphite => "Graphite Atmos",
        }
    }

    pub fn parameters(self) -> &'static [SynthParam] {
        use SynthParam::*;
        match self {
            Self::Bass => &[
                Sub, PitchDrop, Drive, Glide, Legato, Hold, Attack, Decay, Sustain, Release, Gain,
            ],
            Self::Astra | Self::Graphite => &[
                WaveA, WaveB, Mix, TuneB, Detune, Sub, Noise, Attack, Decay, Sustain, Release,
                Cutoff, Resonance, HighPass, LfoRate, Motion, Stereo, Glide, Polyphony, Drive,
                Gain,
            ],
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SynthParam {
    WaveA,
    WaveB,
    Mix,
    TuneB,
    Detune,
    Sub,
    Noise,
    Attack,
    Decay,
    Sustain,
    Release,
    Cutoff,
    Resonance,
    HighPass,
    LfoRate,
    Motion,
    Stereo,
    Glide,
    Legato,
    Hold,
    Polyphony,
    PitchDrop,
    Drive,
    Gain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamControl {
    Scalar,
    Count,
    Wave,
    Toggle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamCurve {
    Linear,
    Logarithmic,
}

#[derive(Clone, Copy, Debug)]
pub struct ParamInfo {
    pub label: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: &'static str,
    pub group: &'static str,
    pub curve: ParamCurve,
    pub control: ParamControl,
    pub automatable: bool,
    pub smoothing_ms: u16,
}

const PARAM_COUNT: usize = SynthParam::Gain as usize + 1;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SynthPatch {
    values: [f32; PARAM_COUNT],
}

impl Default for SynthPatch {
    fn default() -> Self {
        use SynthParam::*;
        Self {
            values: [
                WaveA.metadata().3,
                WaveB.metadata().3,
                Mix.metadata().3,
                TuneB.metadata().3,
                Detune.metadata().3,
                Sub.metadata().3,
                Noise.metadata().3,
                Attack.metadata().3,
                Decay.metadata().3,
                Sustain.metadata().3,
                Release.metadata().3,
                Cutoff.metadata().3,
                Resonance.metadata().3,
                HighPass.metadata().3,
                LfoRate.metadata().3,
                Motion.metadata().3,
                Stereo.metadata().3,
                Glide.metadata().3,
                Legato.metadata().3,
                Hold.metadata().3,
                Polyphony.metadata().3,
                PitchDrop.metadata().3,
                Drive.metadata().3,
                Gain.metadata().3,
            ],
        }
    }
}

impl SynthPatch {
    pub fn get(&self, param: SynthParam) -> f32 {
        let (_, min, max, fallback, _) = param.metadata();
        let value = self.values[param as usize];
        if value.is_finite() {
            value.clamp(min, max)
        } else {
            fallback
        }
    }

    pub fn set(&mut self, param: SynthParam, value: f32) {
        self.values[param as usize] = value;
        self.values[param as usize] = self.get(param);
    }

    pub(crate) fn with(values: &[(SynthParam, f32)]) -> Self {
        let mut patch = Self::default();
        for &(param, value) in values {
            patch.set(param, value);
        }
        patch
    }

    pub(crate) fn wave(&self, param: SynthParam) -> Waveform {
        [
            Waveform::Sine,
            Waveform::Triangle,
            Waveform::Square,
            Waveform::Saw,
        ][self.get(param) as usize]
    }
}

impl SynthParam {
    pub const fn info(self) -> ParamInfo {
        use SynthParam::*;
        let (label, min, max, default, unit) = self.metadata();
        let control = match self {
            WaveA | WaveB => ParamControl::Wave,
            HighPass | Legato => ParamControl::Toggle,
            Polyphony => ParamControl::Count,
            _ => ParamControl::Scalar,
        };
        ParamInfo {
            label,
            min,
            max,
            default,
            unit,
            control,
            group: match self {
                WaveA | WaveB | Mix | TuneB | Detune | Sub | Noise | PitchDrop => "Oscillators",
                Attack | Decay | Sustain | Release => "Envelope",
                Cutoff | Resonance | HighPass => "Filter",
                LfoRate | Motion | Stereo => "Modulation",
                Glide | Hold | Legato | Polyphony => "Voice",
                Drive | Gain => "Output",
            },
            curve: if matches!(self, Cutoff | LfoRate | Attack | Decay | Release | Hold) {
                ParamCurve::Logarithmic
            } else {
                ParamCurve::Linear
            },
            automatable: matches!(control, ParamControl::Scalar),
            smoothing_ms: if matches!(
                self,
                Mix | TuneB
                    | Detune
                    | Sub
                    | Noise
                    | Cutoff
                    | Resonance
                    | Motion
                    | Stereo
                    | Drive
                    | Gain
            ) {
                8
            } else {
                0
            },
        }
    }

    /// Label, bounds, default and units. Variants serve as stable parameter identifiers.
    pub const fn metadata(self) -> (&'static str, f32, f32, f32, &'static str) {
        use SynthParam::*;
        match self {
            WaveA => ("Oscillator A", 0.0, 3.0, 0.0, ""),
            WaveB => ("Oscillator B", 0.0, 3.0, 1.0, ""),
            Mix => ("Oscillator mix", 0.0, 100.0, 34.0, "%"),
            TuneB => ("Oscillator B pitch", -12.0, 24.0, 0.0, " st"),
            Detune => ("Detune", 0.0, 55.0, 9.0, " ct"),
            Sub => ("Sub", 0.0, 100.0, 10.0, "%"),
            Noise => ("Noise", 0.0, 50.0, 1.0, "%"),
            Attack => ("Attack", 2.0, 2400.0, 12.0, " ms"),
            Decay => ("Decay", 5.0, 4000.0, 370.0, " ms"),
            Sustain => ("Sustain", 0.0, 100.0, 66.0, "%"),
            Release => ("Release", 8.0, 6000.0, 420.0, " ms"),
            Cutoff => ("Cutoff", 80.0, 14000.0, 3400.0, " Hz"),
            Resonance => ("Resonance", 0.5, 5.0, 0.72, " Q"),
            HighPass => ("High-pass", 0.0, 1.0, 0.0, ""),
            LfoRate => ("LFO rate", 0.02, 14.0, 0.35, " Hz"),
            Motion => ("Motion", 0.0, 100.0, 12.0, "%"),
            Stereo => ("Stereo", 0.0, 100.0, 36.0, "%"),
            Glide => ("Glide", 0.0, 700.0, 0.0, " ms"),
            Legato => ("Legato", 0.0, 1.0, 1.0, ""),
            Hold => ("Maximum hold", 150.0, 8000.0, 3000.0, " ms"),
            Polyphony => ("Polyphony", 1.0, 12.0, 8.0, ""),
            PitchDrop => ("Pitch drop", 0.0, 36.0, 0.0, " st"),
            Drive => ("Drive", 0.0, 100.0, 8.0, "%"),
            Gain => ("Gain", 0.0, 100.0, 68.0, "%"),
        }
    }
}
