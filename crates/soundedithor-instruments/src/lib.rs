mod drums;
mod pads;
mod patch;
mod presets;
mod synth;

pub use drums::DrumRack;
pub use pads::{Drum, DrumHit, DrumParam, DrumParams};
pub use patch::{ParamControl, ParamCurve, ParamInfo, SynthKind, SynthParam, SynthPatch};
pub use presets::{FactoryPreset, PresetValue, factory_presets};
pub use synth::{SynthEvent, SynthRack};
