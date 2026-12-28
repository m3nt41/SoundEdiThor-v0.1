use soundedithor_instruments::{Drum, DrumParams, SynthKind, SynthPatch};

use crate::{PPQ, PatternId, PatternPlayback, PianoPlayback};

pub const SUPPORTED_TRACKS: usize = 16;
pub const TICKS_PER_BAR: u32 = 4 * PPQ;
pub const MAX_TIMELINE_TICKS: u32 = 256 * TICKS_PER_BAR;
pub const MIN_FADER_DB: f32 = -60.0;
pub const MAX_FADER_DB: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TrackId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instrument {
    Drums,
    Synth(SynthKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipSource {
    Drums(PatternId),
    Piano(PatternId),
}

#[derive(Clone, Debug, PartialEq)]
pub enum TrackSound {
    Kit(Box<[DrumParams; Drum::ALL.len()]>),
    Synth(SynthPatch),
}

impl Instrument {
    pub fn accepts(self, source: ClipSource) -> bool {
        matches!(
            (self, source),
            (Self::Drums, ClipSource::Drums(_)) | (Self::Synth(_), ClipSource::Piano(_))
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopRegion {
    pub start: u32,
    pub end: u32,
}

impl Default for LoopRegion {
    fn default() -> Self {
        Self {
            start: 0,
            end: 4 * TICKS_PER_BAR,
        }
    }
}

impl LoopRegion {
    pub fn between(a: u32, b: u32) -> Self {
        let start = a.min(b).min(MAX_TIMELINE_TICKS - 1);
        let end = a.max(b).clamp(start + 1, MAX_TIMELINE_TICKS);
        Self { start, end }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clip {
    pub id: ClipId,
    pub source: ClipSource,
    pub start: u32,
    pub duration: u32,
}

impl Clip {
    pub fn end(self) -> u32 {
        self.start + self.duration
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MixSettings {
    pub gain_db: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
}

impl MixSettings {
    pub fn bounded(mut self) -> Self {
        self.gain_db = if self.gain_db.is_finite() {
            self.gain_db.clamp(MIN_FADER_DB, MAX_FADER_DB)
        } else {
            MIN_FADER_DB
        };
        self.pan = if self.pan.is_finite() {
            self.pan.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub id: TrackId,
    pub title: String,
    pub instrument: Instrument,
    pub color: usize,
    pub mix: MixSettings,
    pub sound: Option<TrackSound>,
    clips: Vec<Clip>,
}

impl Track {
    pub fn clips(&self) -> &[Clip] {
        &self.clips
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arrangement {
    tracks: Vec<Track>,
    next_track: u64,
    next_clip: u64,
    pub region: LoopRegion,
}

impl Arrangement {
    /// Layout and mixer edits do not change the compiled score.
    pub fn same_score(&self, other: &Self) -> bool {
        self.region == other.region
            && self.tracks.len() == other.tracks.len()
            && self.tracks.iter().all(|track| {
                other.track(track.id).is_some_and(|previous| {
                    track.instrument == previous.instrument
                        && track.sound == previous.sound
                        && track.clips == previous.clips
                })
            })
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    pub fn track(&self, id: TrackId) -> Option<&Track> {
        self.tracks.iter().find(|track| track.id == id)
    }

    fn track_mut(&mut self, id: TrackId) -> Option<&mut Track> {
        self.tracks.iter_mut().find(|track| track.id == id)
    }

    pub fn add_track(
        &mut self,
        instrument: Instrument,
        title: String,
        color: usize,
    ) -> Option<TrackId> {
        if self.tracks.len() >= SUPPORTED_TRACKS {
            return None;
        }
        let id = TrackId(self.next_track);
        self.next_track += 1;
        self.tracks.push(Track {
            id,
            title,
            instrument,
            color,
            mix: MixSettings::default(),
            sound: None,
            clips: Vec::new(),
        });
        Some(id)
    }

    pub fn rename(&mut self, id: TrackId, title: String) {
        if let Some(track) = self.track_mut(id) {
            track.title = title;
        }
    }

    pub fn color(&mut self, id: TrackId, color: usize) {
        if let Some(track) = self.track_mut(id) {
            track.color = color;
        }
    }

    pub fn set_mix(&mut self, id: TrackId, mix: MixSettings) {
        if let Some(track) = self.track_mut(id) {
            track.mix = mix.bounded();
        }
    }

    pub fn set_sound(&mut self, id: TrackId, sound: TrackSound) {
        if let Some(track) = self.track_mut(id)
            && matches!(
                (&sound, track.instrument),
                (TrackSound::Kit(_), Instrument::Drums)
                    | (TrackSound::Synth(_), Instrument::Synth(_))
            )
        {
            track.sound = Some(sound);
        }
    }

    pub fn set_instrument(&mut self, id: TrackId, instrument: Instrument) -> bool {
        let Some(track) = self.track_mut(id) else {
            return false;
        };
        if !track
            .clips
            .iter()
            .all(|clip| instrument.accepts(clip.source))
        {
            return false;
        }
        if track.instrument != instrument {
            track.instrument = instrument;
            track.sound = None;
        }
        true
    }

    pub fn move_track(&mut self, id: TrackId, delta: isize) {
        if let Some(index) = self.tracks.iter().position(|track| track.id == id)
            && let Some(target) = index.checked_add_signed(delta)
            && target < self.tracks.len()
        {
            let track = self.tracks.remove(index);
            self.tracks.insert(target, track);
        }
    }

    pub fn remove_track(&mut self, id: TrackId) {
        self.tracks.retain(|track| track.id != id);
    }

    pub fn clip(&self, id: ClipId) -> Option<(TrackId, Clip)> {
        self.tracks.iter().find_map(|track| {
            track
                .clips
                .iter()
                .find(|clip| clip.id == id)
                .map(|clip| (track.id, *clip))
        })
    }

    pub fn uses(&self, source: ClipSource) -> bool {
        self.tracks
            .iter()
            .any(|track| track.clips.iter().any(|clip| clip.source == source))
    }

    pub fn can_place(
        &self,
        track: TrackId,
        source: ClipSource,
        start: u32,
        duration: u32,
        moving: Option<ClipId>,
    ) -> bool {
        let Some(end) = start.checked_add(duration) else {
            return false;
        };
        duration > 0
            && end <= MAX_TIMELINE_TICKS
            && self.track(track).is_some_and(|track| {
                track.instrument.accepts(source)
                    && track.clips.iter().all(|clip| {
                        Some(clip.id) == moving || clip.end() <= start || clip.start >= end
                    })
            })
    }

    pub fn insert(
        &mut self,
        track: TrackId,
        source: ClipSource,
        start: u32,
        duration: u32,
    ) -> Option<ClipId> {
        if !self.can_place(track, source, start, duration, None) {
            return None;
        }
        let id = ClipId(self.next_clip);
        self.next_clip += 1;
        self.insert_sorted(
            track,
            Clip {
                id,
                source,
                start,
                duration,
            },
        );
        Some(id)
    }

    pub fn duplicate(&mut self, id: ClipId, at: u32) -> Option<ClipId> {
        let (track, clip) = self.clip(id)?;
        self.insert(track, clip.source, at, clip.duration)
    }

    pub fn replace_source(&mut self, id: ClipId, source: ClipSource) -> bool {
        let Some((track_id, _)) = self.clip(id) else {
            return false;
        };
        let track = self.track_mut(track_id).unwrap();
        if !track.instrument.accepts(source) {
            return false;
        }
        track
            .clips
            .iter_mut()
            .find(|clip| clip.id == id)
            .unwrap()
            .source = source;
        true
    }

    pub fn place(&mut self, id: ClipId, track: TrackId, start: u32, duration: u32) -> bool {
        let Some((previous, clip)) = self.clip(id) else {
            return false;
        };
        if !self.can_place(track, clip.source, start, duration, Some(id)) {
            return false;
        }
        self.track_mut(previous)
            .unwrap()
            .clips
            .retain(|entry| entry.id != id);
        self.insert_sorted(
            track,
            Clip {
                start,
                duration,
                ..clip
            },
        );
        true
    }

    pub fn remove_clip(&mut self, id: ClipId) {
        if let Some((track, _)) = self.clip(id) {
            self.track_mut(track)
                .unwrap()
                .clips
                .retain(|entry| entry.id != id);
        }
    }

    pub fn end(&self) -> u32 {
        self.tracks
            .iter()
            .filter_map(|track| track.clips.last().map(|clip| clip.end()))
            .max()
            .unwrap_or(0)
    }

    fn insert_sorted(&mut self, id: TrackId, clip: Clip) {
        let clips = &mut self.track_mut(id).unwrap().clips;
        let index = clips.partition_point(|entry| entry.start < clip.start);
        clips.insert(index, clip);
    }
}

/// The UI prepares this immutable score. Clips share the compiled source for each instrument.
#[derive(PartialEq)]
pub struct SongPlayback {
    pub tracks: Vec<SongTrack>,
    pub patterns: Vec<SongPattern>,
    pub region: LoopRegion,
    pub end: u32,
}

#[derive(PartialEq)]
pub struct SongTrack {
    pub id: TrackId,
    pub instrument: Instrument,
    pub clips: Vec<SongClip>,
}

#[derive(PartialEq)]
pub struct SongClip {
    pub start: u32,
    pub end: u32,
    pub pattern: usize,
}

#[derive(PartialEq)]
pub enum SongPattern {
    Drums(Box<PatternPlayback>),
    Piano(Box<PianoPlayback>),
}

impl SongPlayback {
    pub fn compile(
        arrangement: &Arrangement,
        mut source: impl FnMut(&Track, ClipSource) -> Option<SongPattern>,
    ) -> Self {
        let mut keys = Vec::new();
        let mut patterns = Vec::new();
        let mut ordered_tracks: Vec<_> = arrangement.tracks.iter().collect();
        ordered_tracks.sort_unstable_by_key(|track| track.id.0);
        let tracks = ordered_tracks
            .into_iter()
            .map(|track| {
                let clips = track
                    .clips
                    .iter()
                    .filter_map(|clip| {
                        let key = (track.instrument, &track.sound, clip.source);
                        let pattern =
                            if let Some(index) = keys.iter().position(|known| *known == key) {
                                index
                            } else {
                                patterns.push(source(track, clip.source)?);
                                keys.push(key);
                                patterns.len() - 1
                            };
                        Some(SongClip {
                            start: clip.start,
                            end: clip.end(),
                            pattern,
                        })
                    })
                    .collect();
                SongTrack {
                    id: track.id,
                    instrument: track.instrument,
                    clips,
                }
            })
            .collect();
        Self {
            tracks,
            patterns,
            region: arrangement.region,
            end: arrangement.end(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Pattern, PianoPattern};
    use soundedithor_instruments::{Drum, SynthPatch};

    #[test]
    fn editing_and_reordering_keep_clip_and_track_identity() {
        let mut song = Arrangement::default();
        let rhythm = song
            .add_track(Instrument::Drums, "Drums".into(), 0)
            .unwrap();
        let keys = song
            .add_track(Instrument::Synth(SynthKind::Astra), "Keys".into(), 3)
            .unwrap();
        let bass = song
            .add_track(Instrument::Synth(SynthKind::Bass), "Bass".into(), 1)
            .unwrap();
        let beat = ClipSource::Drums(PatternId(1));
        let melody = ClipSource::Piano(PatternId(1));
        let kick = song.insert(rhythm, beat, 0, TICKS_PER_BAR).unwrap();
        let phrase = song.insert(keys, melody, PPQ, TICKS_PER_BAR).unwrap();
        assert!(!song.place(phrase, rhythm, TICKS_PER_BAR, PPQ));
        assert!(song.place(phrase, bass, 2 * TICKS_PER_BAR, 2 * PPQ));
        let repeat = song.duplicate(phrase, 3 * TICKS_PER_BAR).unwrap();
        assert_ne!(repeat, phrase);
        assert!(!song.place(repeat, bass, 2 * TICKS_PER_BAR + PPQ, TICKS_PER_BAR));
        assert!(!song.set_instrument(rhythm, Instrument::Synth(SynthKind::Astra)));
        assert!(song.set_instrument(bass, Instrument::Synth(SynthKind::Graphite)));
        song.move_track(bass, -2);
        song.rename(bass, "Pad".into());
        song.color(bass, 2);
        assert_eq!(song.tracks()[0].id, bass);
        assert_eq!(song.tracks()[0].title, "Pad");
        assert_eq!(song.tracks()[0].color, 2);
        assert_eq!(song.clip(phrase).unwrap().1.duration, 2 * PPQ);
        assert_eq!(song.end(), 3 * TICKS_PER_BAR + 2 * PPQ);
        song.remove_clip(kick);
        assert!(!song.uses(beat));
        song.remove_track(bass);
        assert!(song.clip(repeat).is_none());
        assert_eq!(song.end(), 0);
        assert_eq!(
            LoopRegion::between(3 * PPQ, PPQ),
            LoopRegion {
                start: PPQ,
                end: 3 * PPQ
            }
        );
    }

    #[test]
    fn repeated_clips_share_compiled_sources_and_melody_uses_the_track_instrument() {
        let mut song = Arrangement::default();
        for instrument in [
            Instrument::Drums,
            Instrument::Synth(SynthKind::Astra),
            Instrument::Synth(SynthKind::Graphite),
        ] {
            let track = song.add_track(instrument, String::new(), 0).unwrap();
            let source = if instrument == Instrument::Drums {
                ClipSource::Drums(PatternId(1))
            } else {
                ClipSource::Piano(PatternId(1))
            };
            song.insert(track, source, TICKS_PER_BAR, PPQ).unwrap();
            song.insert(track, source, 2 * TICKS_PER_BAR, PPQ).unwrap();
        }
        let score = SongPlayback::compile(&song, |track, _| {
            Some(match track.instrument {
                Instrument::Drums => SongPattern::Drums(Box::new(PatternPlayback {
                    pattern: Pattern::empty(PatternId(1)),
                    kit: Drum::ALL.map(Drum::defaults),
                })),
                Instrument::Synth(kind) => SongPattern::Piano(Box::new(
                    PianoPattern::default().compile(kind, SynthPatch::default()),
                )),
            })
        });
        assert_eq!(score.patterns.len(), 3);
        for track in &score.tracks {
            assert_eq!(track.clips[0].pattern, track.clips[1].pattern);
        }
        let SongPattern::Piano(pad) = &score.patterns[score.tracks[2].clips[0].pattern] else {
            panic!("the pad track should use a piano pattern");
        };
        assert_eq!(pad.kind, SynthKind::Graphite);
    }
}
#[test]
fn track_mix_and_visual_order_are_independent_of_the_compiled_score() {
    let mut song = Arrangement::default();
    let first = song
        .add_track(Instrument::Drums, "Drums".into(), 0)
        .unwrap();
    let second = song
        .add_track(Instrument::Synth(SynthKind::Bass), "Bass".into(), 1)
        .unwrap();
    let before = song.clone();
    song.move_track(second, -1);
    song.rename(first, "Percussion".into());
    song.color(first, 4);
    song.set_mix(
        second,
        MixSettings {
            gain_db: 42.0,
            pan: -3.0,
            solo: true,
            mute: false,
        },
    );
    assert!(song.same_score(&before));
    assert_eq!(song.track(second).unwrap().mix.gain_db, MAX_FADER_DB);
    assert_eq!(song.track(second).unwrap().mix.pan, -1.0);
    let prepared = SongPlayback::compile(&song, |_, _| None);
    assert_eq!(prepared.tracks[0].id, first);
    assert_eq!(prepared.tracks[1].id, second);
}
