use serde::{Deserialize, Serialize};

use crate::{Drum, DrumParams, SynthKind, SynthParam as P, SynthPatch};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PresetValue {
    Kit(Box<[DrumParams; Drum::ALL.len()]>),
    Synth { kind: SynthKind, patch: SynthPatch },
}

pub struct FactoryPreset {
    pub name: &'static str,
    pub value: PresetValue,
}

pub fn factory_presets(kind: Option<SynthKind>) -> Vec<FactoryPreset> {
    use P::*;
    type Definition = (&'static str, &'static [(P, f32)]);
    let definitions: &[Definition] = match kind {
        None => return drum_kits(),
        Some(SynthKind::Bass) => &[
            (
                "Deep 808",
                &[
                    (Sub, 28.),
                    (PitchDrop, 12.),
                    (Drive, 42.),
                    (Release, 220.),
                    (Glide, 65.),
                ],
            ),
            (
                "Gliding Sub",
                &[
                    (Sub, 31.),
                    (Glide, 175.),
                    (Attack, 19.),
                    (Release, 490.),
                    (PitchDrop, 3.),
                ],
            ),
            (
                "Distorted Core",
                &[
                    (Sub, 9.),
                    (Drive, 91.),
                    (PitchDrop, 21.),
                    (Decay, 190.),
                    (Sustain, 44.),
                    (Gain, 55.),
                ],
            ),
            (
                "Soft Sub",
                &[
                    (Sub, 43.),
                    (Attack, 48.),
                    (Drive, 0.),
                    (Sustain, 83.),
                    (Release, 585.),
                ],
            ),
            (
                "Hollow Bass",
                &[
                    (Sub, 53.),
                    (Drive, 59.),
                    (PitchDrop, 7.),
                    (Decay, 420.),
                    (Sustain, 42.),
                    (Hold, 1000.),
                ],
            ),
            (
                "Analog Pulse",
                &[
                    (Sub, 5.),
                    (PitchDrop, 16.),
                    (Drive, 67.),
                    (Hold, 460.),
                    (Release, 99.),
                    (Legato, 0.),
                ],
            ),
        ],
        Some(SynthKind::Astra) => &[
            (
                "Glass Keys",
                &[
                    (TuneB, 12.),
                    (Mix, 29.),
                    (Sustain, 28.),
                    (Decay, 435.),
                    (Cutoff, 5600.),
                ],
            ),
            (
                "Dream Pluck",
                &[
                    (WaveA, 3.),
                    (WaveB, 1.),
                    (Mix, 52.),
                    (Cutoff, 1450.),
                    (Sustain, 6.),
                    (Decay, 245.),
                    (Release, 690.),
                ],
            ),
            (
                "Analog Lead",
                &[
                    (WaveA, 3.),
                    (WaveB, 2.),
                    (Cutoff, 2400.),
                    (Resonance, 1.4),
                    (Drive, 27.),
                    (Glide, 72.),
                    (Stereo, 14.),
                ],
            ),
            (
                "Distant Organ",
                &[
                    (TuneB, 12.),
                    (WaveB, 0.),
                    (Mix, 46.),
                    (Sub, 35.),
                    (Sustain, 100.),
                    (Attack, 35.),
                    (Motion, 7.),
                ],
            ),
            (
                "Velvet Keys",
                &[
                    (WaveA, 1.),
                    (WaveB, 0.),
                    (Cutoff, 1100.),
                    (Sustain, 34.),
                    (Decay, 860.),
                    (Detune, 13.),
                ],
            ),
            (
                "Digital Bell",
                &[
                    (TuneB, 19.),
                    (WaveB, 1.),
                    (Mix, 48.),
                    (HighPass, 1.),
                    (Cutoff, 370.),
                    (Sustain, 8.),
                    (Decay, 1450.),
                ],
            ),
            (
                "Neon Arp",
                &[
                    (WaveA, 2.),
                    (WaveB, 3.),
                    (TuneB, 12.),
                    (Motion, 34.),
                    (LfoRate, 5.4),
                    (Sustain, 12.),
                    (Release, 112.),
                ],
            ),
            (
                "Soft Triangle",
                &[
                    (WaveA, 1.),
                    (Mix, 11.),
                    (Noise, 0.),
                    (Attack, 24.),
                    (Cutoff, 820.),
                    (Release, 315.),
                ],
            ),
        ],
        Some(SynthKind::Graphite) => &[
            (
                "Ethereal Pad",
                &[
                    (WaveA, 1.),
                    (WaveB, 3.),
                    (Mix, 38.),
                    (TuneB, 12.),
                    (Cutoff, 1900.),
                    (Stereo, 95.),
                ],
            ),
            (
                "Frozen Atmosphere",
                &[
                    (WaveA, 3.),
                    (WaveB, 1.),
                    (HighPass, 1.),
                    (Cutoff, 820.),
                    (Noise, 11.),
                    (Attack, 1240.),
                    (Release, 3600.),
                ],
            ),
            (
                "Dark Drone",
                &[
                    (WaveA, 2.),
                    (WaveB, 1.),
                    (TuneB, -12.),
                    (Sub, 39.),
                    (Cutoff, 460.),
                    (Motion, 24.),
                    (Sustain, 95.),
                ],
            ),
            (
                "Ghost Texture",
                &[
                    (WaveA, 0.),
                    (TuneB, 19.),
                    (Noise, 14.),
                    (LfoRate, 0.29),
                    (Motion, 64.),
                    (Stereo, 86.),
                ],
            ),
            (
                "Submerged",
                &[
                    (WaveA, 3.),
                    (Cutoff, 410.),
                    (Resonance, 2.2),
                    (Sub, 31.),
                    (Detune, 17.),
                    (Motion, 17.),
                ],
            ),
            (
                "Distant Strings",
                &[
                    (WaveA, 3.),
                    (WaveB, 3.),
                    (Mix, 50.),
                    (Detune, 19.),
                    (Cutoff, 1700.),
                    (Attack, 440.),
                    (Sustain, 87.),
                ],
            ),
            (
                "Endless Horizon",
                &[
                    (WaveA, 1.),
                    (TuneB, 7.),
                    (Attack, 1380.),
                    (Release, 4200.),
                    (LfoRate, 0.065),
                    (Motion, 53.),
                ],
            ),
            (
                "Celestial Drift",
                &[
                    (WaveA, 0.),
                    (WaveB, 1.),
                    (TuneB, 12.),
                    (Mix, 62.),
                    (Detune, 32.),
                    (LfoRate, 0.26),
                    (Cutoff, 3300.),
                ],
            ),
            (
                "Black Nebula",
                &[
                    (WaveA, 2.),
                    (WaveB, 3.),
                    (TuneB, -5.),
                    (Drive, 29.),
                    (Cutoff, 680.),
                    (Motion, 49.),
                    (Release, 3900.),
                ],
            ),
            (
                "Silent Orbit",
                &[
                    (WaveA, 1.),
                    (WaveB, 0.),
                    (Mix, 13.),
                    (Attack, 1550.),
                    (LfoRate, 0.052),
                    (Stereo, 100.),
                    (Noise, 0.),
                ],
            ),
        ],
    };
    let kind = kind.expect("the kit case returns above");
    definitions
        .iter()
        .map(|&(name, values)| {
            let mut patch = if kind == SynthKind::Graphite {
                SynthPatch::with(&[
                    (Attack, 840.),
                    (Decay, 1450.),
                    (Sustain, 74.),
                    (Release, 2850.),
                    (Stereo, 83.),
                    (Detune, 21.),
                    (LfoRate, 0.13),
                    (Motion, 43.),
                    (Noise, 4.),
                    (Gain, 57.),
                ])
            } else {
                SynthPatch::default()
            };
            for &(param, value) in values {
                patch.set(param, value);
            }
            FactoryPreset {
                name,
                value: PresetValue::Synth { kind, patch },
            }
        })
        .collect()
}

fn drum_kits() -> Vec<FactoryPreset> {
    // Pitch offset, decay ratio, tone offset, drive offset, and noise offset.
    [
        ("Classic 808", [0., 1., 0., 0., 0.]),
        ("Dark Trap", [-3., 1.34, -12., 15., 6.]),
        ("Industrial Pulse", [3., 0.82, 17., 34., 19.]),
        ("Soft Electronic", [-1., 1.12, -8., -10., -13.]),
        ("Deep Techno", [-5., 1.31, -7., 12., -8.]),
        ("Minimal Circuit", [5., 0.59, 8., -3., -23.]),
    ]
    .into_iter()
    .map(|(name, [pitch, length, tone, drive, noise])| {
        let kit = Drum::ALL.map(|drum| {
            let mut pad = drum.defaults();
            let low = matches!(
                drum,
                Drum::Classic808 | Drum::PunchKick | Drum::DeepKick | Drum::Tom
            );
            pad.pitch = if low { pitch } else { pitch * -0.65 };
            pad.decay *= if low { length } else { (1. + length) * 0.5 };
            pad.tone += tone;
            pad.drive += drive;
            pad.noise += if low { noise * 0.25 } else { noise };
            if drive > 0. {
                pad.volume *= 1.0 - drive * 0.006;
            }
            pad.clamped(drum)
        });
        FactoryPreset {
            name,
            value: PresetValue::Kit(Box::new(kit)),
        }
    })
    .collect()
}
