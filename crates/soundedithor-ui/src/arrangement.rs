use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::{
    self, Align2, Button, ComboBox, DragValue, FontId, PointerButton, Pos2, Rect, ScrollArea,
    Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use soundedithor_audio::{PlaybackMode, Snapshot};
use soundedithor_instruments::{Drum, DrumParams, SynthKind, SynthPatch};
use soundedithor_sequencer::{
    Arrangement, Clip, ClipId, ClipSource, Instrument, LoopRegion, MAX_TIMELINE_TICKS, PPQ,
    Pattern, PatternId, PatternPlayback, PianoPattern, SUPPORTED_TRACKS, SongPattern, SongPlayback,
    TICKS_PER_BAR, TrackId, TrackSound,
};

use crate::{piano, text, theme};

const HEADER: f32 = 112.0;
const RULER: f32 = 21.0;
const ROW: f32 = 36.0;
const BEAT: f32 = 28.0;
const SNAP: [u32; 4] = [TICKS_PER_BAR, PPQ, PPQ / 4, 1];
const INSTRUMENTS: [Instrument; 4] = [
    Instrument::Drums,
    Instrument::Synth(SynthKind::Bass),
    Instrument::Synth(SynthKind::Astra),
    Instrument::Synth(SynthKind::Graphite),
];

pub enum Action {
    Open(ClipId),
    Inspect(TrackId),
    NewClip(TrackId, u32),
    MakeUnique(ClipId),
    RenamePattern(ClipSource, String),
    SplitPads(ClipId),
    Seek(u32),
}

pub struct PatternChoice {
    pub source: ClipSource,
    pub name: String,
    pub duration: u32,
}

pub struct ArrangementPanel {
    pub model: Arrangement,
    selected_track: Option<TrackId>,
    selected_clip: Option<ClipId>,
    placement: BTreeMap<TrackId, ClipSource>,
    snap: usize,
    zoom: u32,
    cursor: u32,
    drag: Option<Drag>,
    notice: Option<&'static str>,
    cache: Option<SongCache>,
}

struct SongCache {
    model: Arrangement,
    drums: Vec<Pattern>,
    melodies: Vec<(PatternId, PianoPattern)>,
    kit: [DrumParams; Drum::ALL.len()],
    patches: [SynthPatch; SynthKind::ALL.len()],
    score: Arc<SongPlayback>,
}

impl Default for ArrangementPanel {
    fn default() -> Self {
        Self {
            model: Arrangement::default(),
            selected_track: None,
            selected_clip: None,
            placement: BTreeMap::new(),
            snap: 0,
            zoom: 100,
            cursor: 0,
            drag: None,
            notice: None,
            cache: None,
        }
    }
}

impl ArrangementPanel {
    pub fn playback(
        &mut self,
        drums: &[Pattern],
        piano: &piano::PianoRoll,
        kit: [DrumParams; Drum::ALL.len()],
        patches: [SynthPatch; SynthKind::ALL.len()],
    ) -> &Arc<SongPlayback> {
        let same = self.cache.as_ref().is_some_and(|old| {
            old.model.same_score(&self.model)
                && old.drums == drums
                && old.kit == kit
                && old.patches == patches
                && piano.patterns().count() == old.melodies.len()
                && piano.patterns().all(|(id, pattern)| {
                    old.melodies
                        .iter()
                        .any(|(prior, melody)| *prior == id && melody == pattern)
                })
        });
        if !same {
            let score = SongPlayback::compile(&self.model, |track, source| {
                match (track.instrument, source) {
                    (Instrument::Drums, ClipSource::Drums(id)) => {
                        let pattern = drums.iter().find(|pattern| pattern.id == id)?.clone();
                        let kit = match &track.sound {
                            Some(TrackSound::Kit(kit)) => **kit,
                            _ => kit,
                        };
                        Some(SongPattern::Drums(Box::new(PatternPlayback {
                            pattern,
                            kit,
                        })))
                    }
                    (Instrument::Synth(kind), ClipSource::Piano(id)) => {
                        let pattern = piano.pattern(id)?;
                        let patch = match track.sound {
                            Some(TrackSound::Synth(patch)) => patch,
                            _ => patches[kind as usize],
                        };
                        Some(SongPattern::Piano(Box::new(pattern.compile(kind, patch))))
                    }
                    _ => None,
                }
            });
            let score = self
                .cache
                .as_ref()
                .filter(|old| *old.score == score)
                .map_or_else(|| Arc::new(score), |old| Arc::clone(&old.score));
            self.cache = Some(SongCache {
                model: self.model.clone(),
                drums: drums.to_vec(),
                melodies: piano
                    .patterns()
                    .map(|(id, pattern)| (id, pattern.clone()))
                    .collect(),
                kit,
                patches,
                score,
            });
        }
        &self.cache.as_ref().unwrap().score
    }

    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    pub fn select_clip(&mut self, id: ClipId) {
        if let Some((track, clip)) = self.model.clip(id) {
            self.selected_track = Some(track);
            self.selected_clip = Some(id);
            self.cursor = clip.start;
            self.notice = None;
        }
    }

    pub fn notice(&mut self, text: &'static str) {
        self.notice = Some(text);
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        snapshot: Snapshot,
        catalog: &[PatternChoice],
    ) -> Option<Action> {
        let mut action = None;
        let clip = self.selected_clip.and_then(|id| self.model.clip(id));
        let compact = ui.available_width() < 430.0;
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(self.model.tracks().len() < SUPPORTED_TRACKS, |ui| {
                ui.menu_button(text::ADD_TRACK, |ui| {
                    for instrument in INSTRUMENTS {
                        let label = instrument_name(instrument);
                        if ui.button(label).clicked() {
                            self.selected_track = self.model.add_track(
                                instrument,
                                label.to_owned(),
                                default_color(instrument),
                            );
                            self.selected_clip = None;
                            self.notice = None;
                            action = self.selected_track.map(Action::Inspect);
                            ui.close();
                        }
                    }
                });
            });
            if let Some(track) = self.selected_track
                && ui.button(text::NEW_CLIP).clicked()
            {
                action = Some(Action::NewClip(track, self.cursor));
            }
            if compact && !self.model.tracks().is_empty() {
                ui.menu_button(text::EDITOR_MORE, |ui| {
                    self.tools(ui, clip, catalog, &mut action)
                });
            } else {
                self.tools(ui, clip, catalog, &mut action);
            }
        });
        if let Some(notice) = self.notice {
            ui.label(
                egui::RichText::new(notice)
                    .color(theme::SECONDARY)
                    .size(theme::SMALL_TEXT),
            );
        }
        if self.model.tracks().is_empty() {
            ui.centered_and_justified(|ui| ui.label(text::ARRANGEMENT_EMPTY));
            return None;
        }
        self.timeline(ui, snapshot, catalog).or(action)
    }

    fn tools(
        &mut self,
        ui: &mut Ui,
        clip: Option<(TrackId, Clip)>,
        catalog: &[PatternChoice],
        action: &mut Option<Action>,
    ) {
        if let Some(track) = self.selected_track {
            self.placement_menu(ui, track, catalog);
            ui.menu_button(text::TRACK_ACTIONS, |ui| {
                *action = self.track_menu(ui, track).or(action.take());
            });
        }
        if let Some((track, clip)) = clip {
            ui.menu_button(text::CLIP_ACTIONS, |ui| {
                *action = self.clip_menu(ui, track, clip, catalog).or(action.take());
            });
        }
        if !self.model.tracks().is_empty() {
            ui.menu_button(text::TIMELINE_VIEW, |ui| self.view_menu(ui));
        }
    }

    fn placement_menu(&mut self, ui: &mut Ui, id: TrackId, catalog: &[PatternChoice]) {
        let Some(track) = self.model.track(id) else {
            return;
        };
        let current = self.placement_choice(id, catalog);
        let label = current.map_or_else(
            || text::PLACEMENT.to_owned(),
            |choice| format!("{} {}", text::PLACE, choice.name),
        );
        let instrument = track.instrument;
        ui.menu_button(label, |ui| {
            if ui
                .selectable_label(current.is_none(), text::SELECT_ONLY)
                .clicked()
            {
                self.placement.remove(&id);
                ui.close();
            }
            for choice in catalog
                .iter()
                .filter(|choice| instrument.accepts(choice.source))
            {
                let active = current.is_some_and(|active| active.source == choice.source);
                if ui.selectable_label(active, &choice.name).clicked() {
                    self.placement.insert(id, choice.source);
                    ui.close();
                }
            }
        });
    }

    fn placement_choice<'a>(
        &self,
        id: TrackId,
        catalog: &'a [PatternChoice],
    ) -> Option<&'a PatternChoice> {
        let source = self.placement.get(&id)?;
        catalog.iter().find(|choice| choice.source == *source)
    }

    fn view_menu(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(text::PIANO_SNAP);
            ComboBox::from_id_salt("arrangement-snap")
                .selected_text(text::TIMELINE_DIVISIONS[self.snap])
                .show_ui(ui, |ui| {
                    for (index, label) in text::TIMELINE_DIVISIONS.iter().enumerate() {
                        ui.selectable_value(&mut self.snap, index, *label);
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label(text::PIANO_TIME_ZOOM);
            ui.add(DragValue::new(&mut self.zoom).range(40..=300).suffix("%"));
        });
        ui.label(text::TIMELINE_RULER_HINT);
    }

    fn track_menu(&mut self, ui: &mut Ui, id: TrackId) -> Option<Action> {
        let track = self.model.track(id)?;
        let mut action = None;
        let mut title = track.title.clone();
        let current = track.instrument;
        let allowed = INSTRUMENTS.map(|instrument| {
            track
                .clips()
                .iter()
                .all(|clip| instrument.accepts(clip.source))
        });
        let position = self
            .model
            .tracks()
            .iter()
            .position(|track| track.id == id)
            .unwrap_or(0);
        let name_label = ui.label(text::TRACK_NAME).id;
        if ui
            .text_edit_singleline(&mut title)
            .labelled_by(name_label)
            .changed()
        {
            self.model.rename(id, title);
        }
        ComboBox::from_id_salt("track-instrument")
            .selected_text(instrument_name(current))
            .show_ui(ui, |ui| {
                for (instrument, available) in INSTRUMENTS.into_iter().zip(allowed) {
                    if ui
                        .add_enabled(
                            available,
                            Button::selectable(instrument == current, instrument_name(instrument)),
                        )
                        .on_disabled_hover_text(text::INCOMPATIBLE_TRACK)
                        .clicked()
                        && instrument != current
                        && self.model.set_instrument(id, instrument)
                    {
                        self.placement.remove(&id);
                        action = Some(Action::Inspect(id));
                    }
                }
            });
        ui.menu_button(text::TRACK_COLOR, |ui| {
            for (index, color) in theme::TRACK_COLORS.into_iter().enumerate() {
                if ui
                    .button(egui::RichText::new(text::TRACK_COLORS[index]).color(color))
                    .clicked()
                {
                    self.model.color(id, index);
                    ui.close();
                }
            }
        });
        for (label, delta, enabled) in [
            (text::TRACK_UP, -1, position > 0),
            (
                text::TRACK_DOWN,
                1,
                position + 1 < self.model.tracks().len(),
            ),
        ] {
            if ui.add_enabled(enabled, Button::new(label)).clicked() {
                self.model.move_track(id, delta);
                ui.close();
            }
        }
        if ui.button(text::DELETE_TRACK).clicked() {
            self.model.remove_track(id);
            self.placement.remove(&id);
            self.selected_track = None;
            self.selected_clip = None;
            ui.close();
        }
        action
    }

    fn clip_menu(
        &mut self,
        ui: &mut Ui,
        track: TrackId,
        clip: Clip,
        catalog: &[PatternChoice],
    ) -> Option<Action> {
        if ui.button(text::OPEN_CLIP).clicked() {
            ui.close();
            return Some(Action::Open(clip.id));
        }
        if ui.button(text::MAKE_UNIQUE).clicked() {
            ui.close();
            return Some(Action::MakeUnique(clip.id));
        }
        if matches!(clip.source, ClipSource::Drums(_))
            && ui
                .button(text::SPLIT_PADS)
                .on_hover_text(text::SPLIT_PADS_HINT)
                .clicked()
        {
            ui.close();
            return Some(Action::SplitPads(clip.id));
        }
        let mut name = source_name(catalog, clip.source).to_owned();
        let label = ui.label(text::PATTERN_NAME).id;
        if ui
            .text_edit_singleline(&mut name)
            .labelled_by(label)
            .changed()
        {
            return Some(Action::RenamePattern(clip.source, name));
        }
        if ui.button(text::DUPLICATE_CLIP).clicked() {
            let step = SNAP[self.snap];
            let mut at = clip.end().div_ceil(step) * step;
            for other in self.model.track(track).unwrap().clips() {
                if other.start < at.saturating_add(clip.duration) && other.end() > at {
                    at = other.end().div_ceil(step) * step;
                }
            }
            if let Some(id) = self.model.duplicate(clip.id, at) {
                self.selected_clip = Some(id);
                self.notice = None;
            } else {
                self.notice = Some(text::CLIP_NO_SPACE);
            }
            ui.close();
        }
        if ui.button(text::LOOP_CLIP).clicked() {
            self.model.region = LoopRegion::between(clip.start, clip.end());
            ui.close();
        }
        if ui.button(text::DELETE_CLIP).clicked() {
            self.model.remove_clip(clip.id);
            self.selected_clip = None;
            ui.close();
        }
        None
    }

    fn timeline(
        &mut self,
        ui: &mut Ui,
        snapshot: Snapshot,
        catalog: &[PatternChoice],
    ) -> Option<Action> {
        if ui.available_height() < RULER + ROW * 0.45 {
            self.cancel_drag();
            return None;
        }
        let beat = BEAT * self.zoom as f32 / 100.0;
        let header = (ui.available_width() * 0.38).clamp(72.0, HEADER);
        let end = self.model.end().max(self.model.region.end).max(self.cursor);
        let bars = (end.div_ceil(TICKS_PER_BAR) + 4).clamp(24, MAX_TIMELINE_TICKS / TICKS_PER_BAR);
        let width = header + (bars * 4) as f32 * beat;
        let height = RULER + self.model.tracks().len() as f32 * ROW;
        ScrollArea::both()
            .id_salt("arrangement-timeline")
            .auto_shrink([false, false])
            .scroll_source(
                egui::scroll_area::ScrollSource::SCROLL_BAR
                    | egui::scroll_area::ScrollSource::MOUSE_WHEEL,
            )
            .show_viewport(ui, |ui, viewport| {
                let (rect, response) =
                    ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
                let grid = Grid {
                    rect,
                    viewport,
                    beat,
                    header,
                };
                let action = self.pointer(ui, &response, grid, catalog);
                let track_header = self.paint(ui, grid, snapshot, catalog);
                if let Some(pointer) = response.hover_pos()
                    && pointer.x >= grid.timeline_left()
                {
                    if grid.in_ruler(pointer) {
                        response.on_hover_text(text::TIMELINE_RULER_HINT);
                    } else if let Some(track) = self.model.tracks().get(grid.row(pointer)) {
                        if self.hit(grid, pointer).is_some() {
                            response.on_hover_text(text::CLIP_EDIT_HINT);
                        } else if let Some(choice) = self.placement_choice(track.id, catalog) {
                            response.on_hover_text(format!(
                                "{} {}",
                                text::INSERT_PATTERN,
                                choice.name
                            ));
                        } else {
                            response.on_hover_text(text::NEW_CLIP_HINT);
                        }
                    }
                }
                action.or_else(|| track_header.map(Action::Inspect))
            })
            .inner
    }

    fn pointer(
        &mut self,
        ui: &Ui,
        response: &egui::Response,
        grid: Grid,
        catalog: &[PatternChoice],
    ) -> Option<Action> {
        if !ui.input(|input| input.focused) {
            self.cancel_drag();
            return None;
        }
        let primary = PointerButton::Primary;
        if response.drag_started_by(primary)
            && let Some(origin) = ui.input(|input| input.pointer.press_origin())
        {
            response.surrender_focus();
            if grid.in_ruler(origin) && ui.input(|input| input.modifiers.shift) {
                let anchor = self.snap_at(grid, origin);
                self.drag = Some(Drag::Region {
                    anchor,
                    end: anchor,
                });
            } else if let Some((track, clip)) = self.hit(grid, origin) {
                self.selected_track = Some(track);
                self.selected_clip = Some(clip.id);
                let rect = grid.clip(clip, grid.row(origin));
                self.drag = Some(Drag::Clip {
                    clip,
                    target: track,
                    origin: grid.tick(origin),
                    resize: origin.x >= rect.right() - 7.0_f32.min(rect.width() / 3.0),
                    start: clip.start,
                    duration: clip.duration,
                });
            }
        }
        if let Some(pointer) = response.interact_pointer_pos() {
            self.update_drag(grid, pointer);
        }
        if response.drag_stopped_by(primary)
            && let Some(drag) = self.drag.take()
        {
            match drag {
                Drag::Region { anchor, end } if anchor != end => {
                    self.model.region = LoopRegion::between(anchor, end)
                }
                Drag::Clip {
                    clip,
                    target,
                    start,
                    duration,
                    ..
                } => {
                    self.notice = (!self.model.place(clip.id, target, start, duration))
                        .then_some(text::CLIP_NO_SPACE);
                    if self.notice.is_none() {
                        self.selected_track = Some(target);
                        return Some(Action::Inspect(target));
                    }
                }
                Drag::Region { .. } => {}
            }
        }
        if !ui.input(|input| input.pointer.button_down(primary)) {
            self.cancel_drag();
        }
        let pos = response.interact_pointer_pos()?;
        let target = self.hit(grid, pos);
        if response.clicked_by(PointerButton::Secondary)
            && let Some((track, clip)) = target
        {
            self.selected_clip = Some(clip.id);
            self.selected_track = Some(track);
            response.surrender_focus();
            return Some(Action::Inspect(track));
        }
        if !response.clicked_by(primary) {
            return None;
        }
        response.surrender_focus();
        self.notice = None;
        if grid.in_ruler(pos) {
            self.cursor = self.snap_at(grid, pos);
            return Some(Action::Seek(self.cursor));
        }
        if pos.x < grid.timeline_left() || pos.y < grid.rows_top() {
            return None;
        }
        let track = self.model.tracks().get(grid.row(pos))?;
        let id = track.id;
        self.selected_track = Some(id);
        if let Some((_, clip)) = target {
            self.selected_clip = Some(clip.id);
            self.cursor = clip.start;
            if response.double_clicked() {
                return Some(Action::Open(clip.id));
            }
        } else {
            let start = self.snap_at(grid, pos);
            self.cursor = start;
            if let Some(choice) = self.placement_choice(id, catalog) {
                self.selected_clip = self.model.insert(id, choice.source, start, choice.duration);
                self.notice = self.selected_clip.is_none().then_some(text::CLIP_NO_SPACE);
            } else {
                self.selected_clip = None;
                if response.double_clicked() {
                    return Some(Action::NewClip(id, start));
                }
            }
        }
        Some(Action::Inspect(id))
    }

    fn update_drag(&mut self, grid: Grid, pointer: Pos2) {
        let step = SNAP[self.snap];
        match &mut self.drag {
            Some(Drag::Region { anchor, end }) => {
                let tick = grid.tick(pointer);
                *end = if tick < *anchor {
                    tick / step
                } else {
                    tick.div_ceil(step)
                } * step;
                *end = (*end).min(MAX_TIMELINE_TICKS);
            }
            Some(Drag::Clip {
                clip,
                target,
                origin,
                resize,
                start,
                duration,
            }) => {
                let delta = i64::from(grid.tick(pointer)) - i64::from(*origin);
                if delta == 0 && *resize {
                    *duration = clip.duration;
                } else if *resize {
                    let end = nearest(i64::from(clip.end()) + delta, step);
                    *duration = end.clamp(clip.start + step.min(clip.duration), MAX_TIMELINE_TICKS)
                        - clip.start;
                } else {
                    *start = if delta == 0 {
                        clip.start
                    } else {
                        nearest(i64::from(clip.start) + delta, step)
                            .min(MAX_TIMELINE_TICKS - clip.duration)
                    };
                    if pointer.y >= grid.rows_top()
                        && let Some(track) = self.model.tracks().get(grid.row(pointer))
                    {
                        *target = track.id;
                    }
                }
            }
            None => {}
        }
    }

    fn snap_at(&self, grid: Grid, pos: Pos2) -> u32 {
        let step = SNAP[self.snap];
        grid.tick(pos) / step * step
    }

    fn hit(&self, grid: Grid, pos: Pos2) -> Option<(TrackId, Clip)> {
        if pos.x < grid.timeline_left() || pos.y < grid.rows_top() {
            return None;
        }
        let index = grid.row(pos);
        let track = self.model.tracks().get(index)?;
        track
            .clips()
            .iter()
            .find(|clip| grid.clip(**clip, index).contains(pos))
            .map(|clip| (track.id, *clip))
    }

    fn paint(
        &mut self,
        ui: &mut Ui,
        grid: Grid,
        snapshot: Snapshot,
        catalog: &[PatternChoice],
    ) -> Option<TrackId> {
        let painter = ui.painter().clone();
        let visible = painter.clip_rect().intersect(Rect::from_min_max(
            pos2(grid.timeline_left(), grid.ruler_top()),
            grid.rect.max,
        ));
        let ruler_rect = visible.intersect(Rect::from_min_max(
            pos2(visible.left(), grid.ruler_top()),
            pos2(visible.right(), grid.rows_top()),
        ));
        let body_rect = visible.intersect(Rect::from_min_max(
            pos2(visible.left(), grid.rows_top()),
            grid.rect.max,
        ));
        let ruler = painter.with_clip_rect(ruler_rect);
        let body = painter.with_clip_rect(body_rect);
        ruler.rect_filled(ruler_rect, 0, theme::ELEVATED);
        body.rect_filled(body_rect, 0, theme::BACKGROUND);

        let region = if let Some(Drag::Region { anchor, end }) = self.drag {
            LoopRegion::between(anchor, end)
        } else {
            self.model.region
        };
        let range = egui::Rangef::new(grid.x(region.start), grid.x(region.end));
        let on_song = snapshot.mode == PlaybackMode::Song;
        body.rect_filled(
            Rect::from_x_y_ranges(range, body_rect.y_range()),
            0,
            theme::ACCENT.gamma_multiply(if on_song { 0.10 } else { 0.05 }),
        );
        ruler.rect_filled(
            Rect::from_x_y_ranges(range, ruler_rect.y_range()),
            0,
            if on_song {
                theme::ACCENT_MUTED
            } else {
                theme::ELEVATED.lerp_to_gamma(theme::ACCENT_MUTED, 0.4)
            },
        );
        let first = grid.tick(pos2(visible.left(), 0.0)) / PPQ * PPQ;
        let last = grid.tick(pos2(visible.right(), 0.0)).saturating_add(PPQ);
        for tick in (first..=last).step_by(PPQ as usize) {
            let x = grid.x(tick);
            let bar = tick.is_multiple_of(TICKS_PER_BAR);
            body.vline(
                x,
                body_rect.y_range(),
                Stroke::new(1.0, if bar { theme::BORDER } else { theme::GRID }),
            );
            if bar {
                ruler.text(
                    pos2(x + theme::TIGHT, grid.ruler_top() + RULER * 0.5),
                    Align2::LEFT_CENTER,
                    (tick / TICKS_PER_BAR + 1).to_string(),
                    FontId::monospace(theme::SMALL_TEXT),
                    theme::TEXT,
                );
            }
        }
        for (index, track) in self.model.tracks().iter().enumerate() {
            let y = grid.y(index);
            if y + ROW <= grid.rows_top() || y >= visible.bottom() {
                continue;
            }
            body.hline(
                body_rect.x_range(),
                y + ROW,
                Stroke::new(1.0, theme::BORDER),
            );
            for &clip in track.clips() {
                let rect = grid.clip(clip, index);
                if rect.intersects(body_rect) {
                    paint_clip(
                        &body,
                        rect,
                        source_name(catalog, clip.source),
                        track.color,
                        self.selected_clip == Some(clip.id),
                    );
                }
            }
        }
        if let Some(Drag::Clip {
            clip,
            target,
            start,
            duration,
            ..
        }) = self.drag
            && let Some(index) = self
                .model
                .tracks()
                .iter()
                .position(|track| track.id == target)
        {
            let rect = grid.clip(
                Clip {
                    start,
                    duration,
                    ..clip
                },
                index,
            );
            let valid = self
                .model
                .can_place(target, clip.source, start, duration, Some(clip.id));
            body.rect_filled(rect, theme::CORNER, theme::ACCENT.gamma_multiply(0.24));
            body.rect_stroke(
                rect,
                theme::CORNER,
                Stroke::new(
                    1.5,
                    if valid {
                        theme::ACCENT
                    } else {
                        theme::METER_WARNING
                    },
                ),
                StrokeKind::Inside,
            );
        }
        let cursor = if on_song {
            snapshot.song_tick
        } else {
            self.cursor
        };
        body.vline(
            grid.x(cursor),
            body_rect.y_range(),
            Stroke::new(1.0, theme::ACTIVE),
        );
        ruler.vline(
            grid.x(cursor),
            ruler_rect.y_range(),
            Stroke::new(1.0, theme::ACTIVE),
        );
        self.track_headers(ui, grid)
    }

    fn track_headers(&mut self, ui: &mut Ui, grid: Grid) -> Option<TrackId> {
        let column = Rect::from_min_max(
            pos2(grid.header_left(), grid.ruler_top()),
            pos2(grid.timeline_left(), grid.rect.bottom()),
        );
        let mut headers = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("track-headers")
                .max_rect(column),
        );
        headers.set_clip_rect(headers.clip_rect().intersect(column));
        let ruler = Rect::from_min_size(column.min, vec2(grid.header, RULER));
        headers.painter().rect_filled(ruler, 0, theme::ELEVATED);
        headers.set_clip_rect(headers.clip_rect().intersect(Rect::from_min_max(
            pos2(column.left(), grid.rows_top()),
            column.max,
        )));
        let mut selection = None;
        for (index, track) in self.model.tracks().iter().enumerate() {
            let y = grid.y(index);
            let rect = Rect::from_min_size(pos2(column.left(), y), vec2(grid.header, ROW));
            if !headers.clip_rect().intersects(rect) {
                continue;
            }
            headers.painter().rect_filled(rect, 0, theme::ELEVATED);
            let title = if track.title.trim().is_empty() {
                instrument_name(track.instrument)
            } else {
                &track.title
            };
            let button = headers
                .put(
                    rect.shrink2(vec2(theme::TIGHT, theme::LINE)),
                    Button::selectable(self.selected_track == Some(track.id), title).truncate(),
                )
                .on_hover_text(instrument_name(track.instrument));
            headers.painter().rect_filled(
                Rect::from_min_size(rect.min, vec2(3.0, ROW)),
                0,
                theme::track_color(track.color),
            );
            if button.clicked() {
                if button.interact_pointer_pos().is_some() {
                    button.surrender_focus();
                }
                selection = Some(track.id);
            }
        }
        if let Some(id) = selection {
            self.selected_track = Some(id);
            self.selected_clip = None;
            self.notice = None;
        }
        selection
    }
}

fn paint_clip(painter: &egui::Painter, rect: Rect, name: &str, color: usize, selected: bool) {
    let paint = painter.with_clip_rect(rect);
    let color = theme::track_color(color);
    paint.rect_filled(
        rect,
        theme::CORNER,
        theme::SURFACE.lerp_to_gamma(color, 0.40),
    );
    paint.rect_stroke(
        rect,
        theme::CORNER,
        Stroke::new(1.0, if selected { theme::TEXT } else { color }),
        StrokeKind::Inside,
    );
    paint.text(
        rect.left_center() + vec2(theme::TIGHT, 0.0),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(theme::SMALL_TEXT),
        theme::TEXT,
    );
    if rect.width() > 16.0 {
        paint.vline(
            rect.right() - 5.0,
            rect.shrink(5.0).y_range(),
            Stroke::new(1.0, color),
        );
    }
}

#[derive(Clone, Copy)]
struct Grid {
    rect: Rect,
    viewport: Rect,
    beat: f32,
    header: f32,
}

impl Grid {
    fn header_left(self) -> f32 {
        self.rect.left() + self.viewport.left()
    }
    fn timeline_left(self) -> f32 {
        self.header_left() + self.header
    }
    fn ruler_top(self) -> f32 {
        self.rect.top() + self.viewport.top()
    }
    fn rows_top(self) -> f32 {
        self.ruler_top() + RULER
    }
    fn y(self, row: usize) -> f32 {
        self.rect.top() + RULER + row as f32 * ROW
    }
    fn x(self, tick: u32) -> f32 {
        self.rect.left() + self.header + self.beat * tick as f32 / PPQ as f32
    }
    fn row(self, pos: Pos2) -> usize {
        ((pos.y - self.y(0)) / ROW).floor() as usize
    }
    fn tick(self, pos: Pos2) -> u32 {
        (((pos.x - self.x(0)) / self.beat * PPQ as f32).floor() as u32).min(MAX_TIMELINE_TICKS - 1)
    }
    fn in_ruler(self, pos: Pos2) -> bool {
        pos.x >= self.timeline_left() && pos.y < self.rows_top()
    }
    fn clip(self, clip: Clip, row: usize) -> Rect {
        let x = self.x(clip.start);
        let y = self.y(row) + theme::LINE;
        Rect::from_min_max(
            pos2(x, y),
            pos2(self.x(clip.end()).max(x + 1.0), y + ROW - 2.0 * theme::LINE),
        )
    }
}

#[derive(Clone, Copy)]
enum Drag {
    Region {
        anchor: u32,
        end: u32,
    },
    Clip {
        clip: Clip,
        target: TrackId,
        origin: u32,
        resize: bool,
        start: u32,
        duration: u32,
    },
}

fn nearest(tick: i64, step: u32) -> u32 {
    let step = i64::from(step);
    (((tick + step / 2).div_euclid(step) * step).clamp(0, i64::from(MAX_TIMELINE_TICKS))) as u32
}

fn instrument_name(instrument: Instrument) -> &'static str {
    match instrument {
        Instrument::Drums => text::KINETIK_DRUMS,
        Instrument::Synth(kind) => kind.name(),
    }
}

fn source_name(catalog: &[PatternChoice], source: ClipSource) -> &str {
    catalog
        .iter()
        .find(|choice| choice.source == source)
        .map_or(text::PATTERN, |choice| &choice.name)
}

fn default_color(instrument: Instrument) -> usize {
    match instrument {
        Instrument::Drums => 0,
        Instrument::Synth(SynthKind::Bass) => 1,
        Instrument::Synth(SynthKind::Graphite) => 2,
        Instrument::Synth(SynthKind::Astra) => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, Modifiers, RawInput};

    #[test]
    fn pointer_places_a_clip_and_moves_it_between_tracks_before_resizing() {
        let context = Context::default();
        let mut arrangement = ArrangementPanel::default();
        let first = arrangement
            .model
            .add_track(Instrument::Drums, "A".into(), 0)
            .unwrap();
        let second = arrangement
            .model
            .add_track(Instrument::Drums, "B".into(), 0)
            .unwrap();
        let sources = [PatternChoice {
            source: ClipSource::Drums(PatternId(1)),
            duration: TICKS_PER_BAR,
            name: "Rhythm".into(),
        }];
        arrangement.placement.insert(first, sources[0].source);
        let mut frame = |events: Vec<Event>| {
            let mut result = None;
            context
                .run_ui(
                    RawInput {
                        focused: true,
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        let (rect, response) =
                            ui.allocate_exact_size(vec2(1000.0, 200.0), Sense::click_and_drag());
                        let grid = Grid {
                            rect,
                            viewport: Rect::ZERO,
                            beat: BEAT,
                            header: HEADER,
                        };
                        arrangement.pointer(ui, &response, grid, &sources);
                        result = Some(grid);
                    },
                )
                .textures_delta
                .clear();
            result.unwrap()
        };
        let grid = frame(Vec::new());
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let start = pos2(grid.x(0) + 15.0, grid.y(0) + ROW / 2.0);
        frame(vec![Event::PointerMoved(start), button(start, true)]);
        frame(vec![button(start, false)]);
        let second_bar = grid.x(TICKS_PER_BAR) - grid.x(0);
        let moved = start + vec2(second_bar, ROW);
        frame(vec![Event::PointerMoved(start), button(start, true)]);
        frame(vec![Event::PointerMoved(moved)]);
        frame(vec![button(moved, false)]);
        let right = pos2(grid.x(2 * TICKS_PER_BAR) - 2.0, moved.y);
        let resized = right + vec2(second_bar, 0.0);
        frame(vec![Event::PointerMoved(right), button(right, true)]);
        frame(vec![Event::PointerMoved(resized)]);
        frame(vec![button(resized, false)]);
        assert!(arrangement.model.track(first).unwrap().clips().is_empty());
        let clips = arrangement.model.track(second).unwrap().clips();
        assert_eq!(clips.len(), 1);
        assert_eq!(
            (clips[0].start, clips[0].duration),
            (TICKS_PER_BAR, 2 * TICKS_PER_BAR)
        );
        assert_eq!(arrangement.selected_clip, Some(clips[0].id));
    }
}
