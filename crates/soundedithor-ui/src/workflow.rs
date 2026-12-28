use soundedithor_instruments::{PresetValue, SynthKind, SynthPatch};
use soundedithor_sequencer::{
    ClipId, ClipSource, Instrument, MAX_TIMELINE_TICKS, PIANO_TICKS, PPQ, Pattern, PatternId,
    PianoPattern, SUPPORTED_TRACKS, TICKS_PER_BAR, TrackId, TrackSound,
};

use crate::{
    EditorTab, LowerPanel, Workspace,
    arrangement::{Action, PatternChoice},
    drums::DrumKit,
    text,
};

impl Workspace {
    pub(super) fn catalog(&self) -> Vec<PatternChoice> {
        self.sequencer
            .patterns()
            .iter()
            .map(|pattern| PatternChoice {
                source: ClipSource::Drums(pattern.id),
                name: self.sequencer.name(pattern.id),
                duration: pattern.length.steps() as u32 * (PPQ / 4),
            })
            .chain(self.piano.patterns().map(|(id, _)| PatternChoice {
                source: ClipSource::Piano(id),
                name: self.piano.name(id),
                duration: PIANO_TICKS,
            }))
            .collect()
    }

    pub(super) fn editor_track(&self) -> Option<TrackId> {
        self.editor_track_for(self.editor_tab)
    }

    pub(super) fn editor_track_for(&self, tab: EditorTab) -> Option<TrackId> {
        let (track, clip) = self
            .arrangement
            .model
            .clip(self.editor_clips[tab as usize]?)?;
        let active = match tab {
            EditorTab::Sequencer => ClipSource::Drums(self.sequencer.active_pattern().id),
            EditorTab::PianoRoll => ClipSource::Piano(self.piano.active_pattern()),
        };
        (clip.source == active).then_some(track)
    }

    pub(super) fn kit_for(&self, track: Option<TrackId>) -> DrumKit {
        track
            .and_then(|id| self.arrangement.model.track(id))
            .and_then(|track| match &track.sound {
                Some(TrackSound::Kit(kit)) => Some(**kit),
                _ => None,
            })
            .unwrap_or_else(|| self.drums.kit())
    }

    pub(super) fn patch_for(&self, track: Option<TrackId>, kind: SynthKind) -> SynthPatch {
        track
            .and_then(|id| self.arrangement.model.track(id))
            .and_then(|track| match track.sound {
                Some(TrackSound::Synth(patch)) if track.instrument == Instrument::Synth(kind) => {
                    Some(patch)
                }
                _ => None,
            })
            .unwrap_or_else(|| self.synth.patch(kind))
    }

    pub(super) fn set_kit_for(&mut self, track: Option<TrackId>, kit: DrumKit) {
        if let Some(id) = track {
            self.arrangement
                .model
                .set_sound(id, TrackSound::Kit(Box::new(kit)));
        } else {
            self.drums.set_kit(kit);
        }
    }

    pub(super) fn set_patch_for(
        &mut self,
        track: Option<TrackId>,
        kind: SynthKind,
        patch: SynthPatch,
    ) {
        if let Some(id) = track {
            self.arrangement
                .model
                .set_sound(id, TrackSound::Synth(patch));
        } else {
            self.synth.set_patch(kind, patch);
        }
    }

    pub(super) fn synth_presets(
        &mut self,
        ui: &mut eframe::egui::Ui,
        kind: SynthKind,
        track: Option<TrackId>,
    ) {
        let patch = self.patch_for(track, kind);
        if let Some(PresetValue::Synth { patch, .. }) =
            self.presets
                .show(ui, track, PresetValue::Synth { kind, patch })
        {
            self.set_patch_for(track, kind, patch);
        }
    }

    pub(super) fn select_sound(&mut self, kind: Option<SynthKind>) {
        self.inspector_track = None;
        self.instrument = kind;
        if let Some(kind) = kind
            && self.editor_track_for(EditorTab::PianoRoll).is_none()
        {
            self.piano.select_synth(kind);
        }
    }

    pub(super) fn inspect_track(&mut self, id: TrackId) {
        let Some(track) = self.arrangement.model.track(id) else {
            return;
        };
        self.inspector_track = Some(id);
        if track.sound.is_none() {
            self.presets.clear_track_choices(id);
            let sound = match track.instrument {
                Instrument::Drums => TrackSound::Kit(Box::new(self.drums.kit())),
                Instrument::Synth(kind) => TrackSound::Synth(self.synth.patch(kind)),
            };
            self.arrangement.model.set_sound(id, sound);
        }
        if self.editor_track() == Some(id)
            && let Some(Instrument::Synth(kind)) = self
                .arrangement
                .model
                .track(id)
                .map(|track| track.instrument)
        {
            self.piano.select_synth(kind);
        }
    }

    pub(super) fn open_clip(&mut self, id: ClipId) {
        let Some((track, clip)) = self.arrangement.model.clip(id) else {
            return;
        };
        let Some(instrument) = self
            .arrangement
            .model
            .track(track)
            .map(|track| track.instrument)
        else {
            return;
        };
        match (instrument, clip.source) {
            (Instrument::Drums, ClipSource::Drums(id)) if self.sequencer.select_pattern(id) => {
                self.set_editor(EditorTab::Sequencer);
                let mut pads = self.sequencer.active_pattern().split_pads();
                if let Some((drum, _)) = pads.next()
                    && pads.next().is_none()
                {
                    self.drums.select(drum);
                }
            }
            (Instrument::Synth(kind), ClipSource::Piano(id)) if self.piano.select_pattern(id) => {
                self.set_editor(EditorTab::PianoRoll);
                self.piano.select_synth(kind);
            }
            _ => return,
        }
        self.editor_clips[self.editor_tab as usize] = Some(id);
        self.arrangement.select_clip(id);
        self.inspect_track(track);
        self.layout.editor_visible = true;
        self.lower_panel = LowerPanel::Editor;
    }

    pub(super) fn arrangement_action(&mut self, action: Action) {
        match action {
            Action::Open(id) => self.open_clip(id),
            Action::Inspect(id) => self.inspect_track(id),
            Action::NewClip(track, at) => self.new_clip(track, at),
            Action::MakeUnique(id) => self.make_unique(id),
            Action::RenamePattern(ClipSource::Drums(id), name) => self.sequencer.rename(id, name),
            Action::RenamePattern(ClipSource::Piano(id), name) => self.piano.rename(id, name),
            Action::SplitPads(id) => self.split_pads(id),
            Action::Seek(tick) => {
                if let Some(transport) = &mut self.transport {
                    transport.seek_song(tick);
                }
            }
        }
    }

    fn new_clip(&mut self, track_id: TrackId, start: u32) {
        let Some(track) = self.arrangement.model.track(track_id) else {
            return;
        };
        let end = track
            .clips()
            .iter()
            .find(|clip| clip.end() > start)
            .map_or(MAX_TIMELINE_TICKS, |clip| clip.start);
        if start >= end {
            self.arrangement.notice(text::CLIP_NO_SPACE);
            return;
        }
        let name = track.title.trim().to_owned();
        let (source, length) = match track.instrument {
            Instrument::Drums => (
                ClipSource::Drums(
                    self.sequencer
                        .add_pattern(Pattern::empty(PatternId(0)), name),
                ),
                TICKS_PER_BAR,
            ),
            Instrument::Synth(_) => (
                ClipSource::Piano(self.piano.add_pattern(PianoPattern::default(), name)),
                PIANO_TICKS,
            ),
        };
        let id = self
            .arrangement
            .model
            .insert(track_id, source, start, length.min(end - start))
            .expect("the new clip is within the available interval on its own track");
        self.open_clip(id);
    }

    fn make_unique(&mut self, id: ClipId) {
        let Some((_, clip)) = self.arrangement.model.clip(id) else {
            return;
        };
        let source = match clip.source {
            ClipSource::Drums(previous) => {
                let Some(pattern) = self.sequencer.pattern(previous).cloned() else {
                    return;
                };
                let name = format!(
                    "{} {}",
                    self.sequencer.name(previous),
                    text::PATTERN_COPY_SUFFIX
                );
                ClipSource::Drums(self.sequencer.add_pattern(pattern, name))
            }
            ClipSource::Piano(previous) => {
                let Some(pattern) = self.piano.pattern(previous).cloned() else {
                    return;
                };
                let name = format!(
                    "{} {}",
                    self.piano.name(previous),
                    text::PATTERN_COPY_SUFFIX
                );
                ClipSource::Piano(self.piano.add_pattern(pattern, name))
            }
        };
        if self.arrangement.model.replace_source(id, source) {
            self.open_clip(id);
        }
    }

    fn split_pads(&mut self, id: ClipId) {
        let Some((group, clip)) = self.arrangement.model.clip(id) else {
            return;
        };
        let ClipSource::Drums(source) = clip.source else {
            return;
        };
        let Some(pattern) = self.sequencer.pattern(source) else {
            return;
        };
        let parts: Vec<_> = pattern.split_pads().collect();
        if parts.len() < 2 {
            self.arrangement.notice(text::SPLIT_NEEDS_PADS);
            return;
        }
        let model = &mut self.arrangement.model;
        let group_index = model
            .tracks()
            .iter()
            .position(|track| track.id == group)
            .unwrap();
        let track = &model.tracks()[group_index];
        let reuse = track.clips().len() == 1;
        let new_tracks = parts.len() - usize::from(reuse);
        if model.tracks().len() + new_tracks > SUPPORTED_TRACKS {
            self.arrangement.notice(text::SPLIT_TRACK_LIMIT);
            return;
        }
        let (mix, color, sound) = (track.mix, track.color, track.sound.clone());
        if !reuse {
            model.remove_clip(id);
        }
        let mut first = None;
        for (index, (drum, pattern)) in parts.into_iter().enumerate() {
            let name = drum.name().to_owned();
            let source = ClipSource::Drums(self.sequencer.add_pattern(pattern, name.clone()));
            let slice = if reuse && index == 0 {
                model.rename(group, name);
                model.replace_source(id, source);
                id
            } else {
                let track = model
                    .add_track(Instrument::Drums, name, color)
                    .expect("split capacity was checked");
                let target = group_index + index + usize::from(!reuse);
                model.move_track(track, target as isize - (model.tracks().len() - 1) as isize);
                model.set_mix(track, mix);
                if let Some(sound) = &sound {
                    model.set_sound(track, sound.clone());
                }
                model
                    .insert(track, source, clip.start, clip.duration)
                    .expect("new pad tracks have no overlapping clips")
            };
            first.get_or_insert(slice);
        }
        if let Some(first) = first {
            self.open_clip(first);
        }
    }
}
