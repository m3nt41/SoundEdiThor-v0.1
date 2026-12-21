//! Device-independent DSP building blocks with `f32` audio samples.

mod delay;
mod envelope;
mod filter;
mod oscillator;
mod signal;
mod voices;

pub use delay::DelayLine;
pub use envelope::{Adsr, AdsrParams, LinearRamp, PitchEnvelope};
pub use filter::{DcBlocker, FilterMode, StateVariableFilter};
pub use oscillator::{Lfo, Oscillator, Waveform, WhiteNoise};
pub use signal::{clip_sample, db_to_gain, gain_to_db, lerp, seconds_to_frames, soft_clip};
pub use voices::{VoiceAllocator, VoiceId};
