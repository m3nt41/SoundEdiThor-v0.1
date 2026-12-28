use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use eframe::egui::{
    self, Align2, ComboBox, DragValue, FontId, Key, Modifiers, PointerButton, Pos2, Rect,
    ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use soundedithor_instruments::{SynthKind, SynthPatch};
use soundedithor_sequencer::{
    MAX_NOTES, NoteId, PIANO_TICKS, PPQ, PatternId, PianoNote, PianoPattern, PianoPlayback,
};

use crate::{synth::SynthPanel, text, theme, transport::TransportPanel};

const MIDI_ROWS: f32 = 128.0;
const KEY_WIDTH: f32 = 44.0;
const RULER: f32 = 21.0;
const ROW_HEIGHT: f32 = 18.0;
const BEAT_WIDTH: f32 = 56.0;
const SIXTEENTH: u32 = PPQ / 4;
const SNAP: [u32; 6] = [0, PPQ, PPQ / 2, SIXTEENTH, PPQ / 8, PPQ / 16];
const CLIPBOARD_HEADER: &str = "SoundEdiThor Notes 1";

pub struct PianoRoll {
    pattern: PianoPattern,
    selected_pattern: PatternId,
    stored_patterns: BTreeMap<u64, PianoPattern>,
    names: BTreeMap<u64, String>,
    next_pattern: u64,
    owner: SynthKind,
    cached: Option<(PianoPattern, PianoPlayback)>,
    selected: BTreeSet<NoteId>,
    clipboard: Vec<PianoNote>,
    cursor: u32,
    snap: usize,
    time_zoom: u32,
    pitch_zoom: u32,
    scroll_y: Option<(f32, u32)>,
    velocity: u8,
    gesture: Option<Gesture>,
    notice: Option<&'static str>,
}

impl Default for PianoRoll {
    fn default() -> Self {
        Self {
            pattern: PianoPattern::default(),
            selected_pattern: PatternId(1),
            stored_patterns: BTreeMap::new(),
            names: BTreeMap::new(),
            next_pattern: 2,
            owner: SynthKind::Astra,
            cached: None,
            selected: BTreeSet::new(),
            clipboard: Vec::new(),
            cursor: 0,
            snap: 3,
            time_zoom: 100,
            pitch_zoom: 100,
            scroll_y: None,
            velocity: 100,
            gesture: None,
            notice: None,
        }
    }
}

impl PianoRoll {
    pub fn instrument(&self) -> SynthKind {
        self.owner
    }

    pub fn active_pattern(&self) -> PatternId {
        self.selected_pattern
    }

    pub fn patterns(&self) -> impl Iterator<Item = (PatternId, &PianoPattern)> {
        std::iter::once((self.selected_pattern, &self.pattern)).chain(
            self.stored_patterns
                .iter()
                .map(|(&id, pattern)| (PatternId(id), pattern)),
        )
    }

    pub fn pattern(&self, id: PatternId) -> Option<&PianoPattern> {
        if self.selected_pattern == id {
            Some(&self.pattern)
        } else {
            self.stored_patterns.get(&id.0)
        }
    }

    pub fn name(&self, id: PatternId) -> String {
        self.names
            .get(&id.0)
            .cloned()
            .unwrap_or_else(|| melody_name(id))
    }

    pub fn rename(&mut self, id: PatternId, name: String) {
        if self.pattern(id).is_some() {
            if name.trim().is_empty() {
                self.names.remove(&id.0);
            } else {
                self.names.insert(id.0, name);
            }
        }
    }

    pub fn add_pattern(&mut self, pattern: PianoPattern, name: String) -> PatternId {
        let id = PatternId(self.next_pattern);
        self.next_pattern += 1;
        self.stored_patterns.insert(id.0, pattern);
        if !name.trim().is_empty() {
            self.names.insert(id.0, format!("{name} {}", id.0));
        }
        id
    }

    pub fn select_pattern(&mut self, id: PatternId) -> bool {
        if id == self.selected_pattern {
            return true;
        }
        let Some(pattern) = self.stored_patterns.remove(&id.0) else {
            return false;
        };
        self.stored_patterns.insert(
            self.selected_pattern.0,
            std::mem::replace(&mut self.pattern, pattern),
        );
        self.selected_pattern = id;
        self.selected.clear();
        self.cancel_drag();
        self.cursor = 0;
        self.notice = None;
        true
    }

    pub fn pattern_picker(&mut self, ui: &mut Ui) {
        let mut choices: Vec<_> = self.patterns().map(|(id, _)| id).collect();
        choices.sort_unstable_by_key(|id| id.0);
        ComboBox::from_id_salt("melody-pattern")
            .selected_text(self.name(self.selected_pattern))
            .show_ui(ui, |ui| {
                for id in choices {
                    if ui
                        .selectable_label(id == self.selected_pattern, self.name(id))
                        .clicked()
                    {
                        self.select_pattern(id);
                    }
                }
                ui.separator();
                if ui.button(text::NEW_MELODY).clicked() {
                    let id = self.add_pattern(PianoPattern::default(), String::new());
                    self.select_pattern(id);
                    ui.close();
                }
            });
    }

    pub fn select_synth(&mut self, kind: SynthKind) {
        self.owner = kind;
    }

    pub fn playback(&mut self, patch: SynthPatch) -> &PianoPlayback {
        if self.cached.as_ref().is_none_or(|(pattern, playback)| {
            *pattern != self.pattern || playback.kind != self.owner || playback.patch != patch
        }) {
            self.cached = Some((
                self.pattern.clone(),
                self.pattern.compile(self.owner, patch),
            ));
        }
        &self.cached.as_ref().unwrap().1
    }

    pub fn cancel_drag(&mut self) {
        self.gesture = None;
    }

    pub fn toolbar(&mut self, ui: &mut Ui, synth: &mut SynthPanel, kind: SynthKind) {
        ui.horizontal(|ui| {
            ui.label(text::PIANO_SNAP);
            ComboBox::from_id_salt("piano-snap")
                .width(46.0)
                .selected_text(snap_name(self.snap))
                .show_ui(ui, |ui| {
                    for index in 0..SNAP.len() {
                        ui.selectable_value(&mut self.snap, index, snap_name(index));
                    }
                });
        });
        self.actions(ui);
        ui.horizontal(|ui| self.velocity(ui));
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(text::PIANO_TIME_ZOOM);
            ui.add(
                DragValue::new(&mut self.time_zoom)
                    .range(50..=400)
                    .suffix("%"),
            );
        });
        ui.horizontal(|ui| {
            ui.label(text::PIANO_PITCH_ZOOM);
            ui.add(
                DragValue::new(&mut self.pitch_zoom)
                    .range(65..=220)
                    .suffix("%"),
            );
        });
        ui.horizontal(|ui| synth.octave(ui, kind));
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        synth: &SynthPanel,
        kind: SynthKind,
        patch: SynthPatch,
        mut transport: Option<&mut TransportPanel>,
    ) {
        self.shortcuts(ui);
        let tick = transport.as_deref().and_then(|transport| {
            let snapshot = transport.snapshot();
            (!transport.test_tone_enabled()
                && snapshot.mode == soundedithor_audio::PlaybackMode::Pattern)
                .then_some(snapshot.piano_tick)
        });
        let preview = self.grid(ui, synth, tick);
        if let Some((pitch, velocity)) = preview
            && let Some(transport) = transport.as_mut()
        {
            transport.audition(kind, patch, pitch, velocity);
        }
    }

    fn actions(&mut self, ui: &mut Ui) {
        ui.menu_button(text::PIANO_ACTIONS, |ui| {
            for action in Action::ALL {
                if ui
                    .add_enabled(self.can(action), egui::Button::new(action.label()))
                    .clicked()
                {
                    self.apply(action);
                    if matches!(action, Action::Copy) {
                        ui.ctx().copy_text(encode(&self.clipboard));
                    }
                    ui.close();
                }
            }
        });
    }

    fn velocity(&mut self, ui: &mut Ui) {
        let mut velocity = self
            .pattern
            .notes()
            .iter()
            .find(|note| self.selected.contains(&note.id))
            .map_or(self.velocity, |note| note.velocity);
        ui.label(text::VELOCITY);
        if ui
            .add(DragValue::new(&mut velocity).range(1..=127))
            .changed()
        {
            if self.selected.is_empty() {
                self.velocity = velocity;
            } else {
                for mut note in self.selected_notes() {
                    note.velocity = velocity;
                    self.pattern.replace(note);
                }
            }
        }
    }

    fn shortcuts(&mut self, ui: &Ui) {
        if self.gesture.is_some()
            || ui.ctx().egui_wants_keyboard_input()
            || egui::Popup::is_any_open(ui.ctx())
        {
            return;
        }
        let clipboard_event = ui.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Copy => Some((Action::Copy, None)),
                egui::Event::Paste(text) => Some((Action::Paste, decode(text))),
                _ => None,
            })
        });
        if let Some((action, notes)) = clipboard_event {
            if let Some(notes) = notes {
                self.clipboard = notes;
                self.apply(Action::Paste);
            } else if matches!(action, Action::Copy) && self.can(action) {
                self.apply(action);
                ui.ctx().copy_text(encode(&self.clipboard));
            }
            return;
        }
        for action in Action::ALL {
            let (modifiers, key) = action.shortcut();
            if self.can(action) && ui.input_mut(|input| input.consume_key(modifiers, key)) {
                self.apply(action);
            }
        }
    }

    fn can(&self, action: Action) -> bool {
        match action {
            Action::Paste => !self.clipboard.is_empty(),
            Action::Quantize => !self.selected.is_empty() && self.snap != 0,
            _ => !self.selected.is_empty(),
        }
    }

    fn apply(&mut self, action: Action) {
        self.notice = None;
        match action {
            Action::Copy => self.clipboard = self.selected_notes(),
            Action::Paste => self.paste(&self.clipboard.clone(), self.cursor),
            Action::Duplicate => {
                let notes = self.selected_notes();
                if let Some(end) = notes.iter().map(|note| note.end()).max() {
                    let step = SNAP[self.snap].max(1);
                    self.paste(&notes, end.div_ceil(step) * step);
                }
            }
            Action::Quantize => {
                let step = SNAP[self.snap].max(1);
                for mut note in self.selected_notes() {
                    let latest = (PIANO_TICKS - note.duration) / step * step;
                    note.start = nearest(note.start as i32, step).min(latest as i32) as u32;
                    self.pattern.replace(note);
                }
            }
            Action::Delete => {
                for id in std::mem::take(&mut self.selected) {
                    self.pattern.remove(id);
                }
            }
        }
    }

    fn paste(&mut self, notes: &[PianoNote], at: u32) {
        let Some(first) = notes.iter().map(|note| note.start).min() else {
            return;
        };
        let span = notes
            .iter()
            .map(|note| note.end() - first)
            .max()
            .unwrap_or(0);
        if self.pattern.notes().len() + notes.len() > MAX_NOTES {
            self.notice = Some(text::PIANO_LIMIT);
        } else if at + span > PIANO_TICKS {
            self.notice = Some(text::PIANO_PASTE_END);
        } else {
            self.selected = notes
                .iter()
                .filter_map(|note| {
                    self.pattern.insert(
                        note.pitch,
                        at + note.start - first,
                        note.duration,
                        note.velocity,
                    )
                })
                .collect();
        }
    }

    fn selected_notes(&self) -> Vec<PianoNote> {
        self.pattern
            .notes()
            .iter()
            .copied()
            .filter(|note| self.selected.contains(&note.id))
            .collect()
    }

    fn grid(&mut self, ui: &mut Ui, synth: &SynthPanel, tick: Option<u32>) -> Option<(u8, u8)> {
        let row = ROW_HEIGHT * self.pitch_zoom as f32 / 100.0;
        let height = ui.available_height().max(0.0);
        if height < RULER + row * 0.5 {
            self.cancel_drag();
            return None;
        }
        let mut area = ScrollArea::both()
            .id_salt("piano-grid")
            .auto_shrink([false, false])
            .scroll_source(
                egui::scroll_area::ScrollSource::SCROLL_BAR
                    | egui::scroll_area::ScrollSource::MOUSE_WHEEL,
            );
        let center = (height + RULER - row) * 0.5;
        if let Some((offset, old_pitch_zoom)) = self.scroll_y {
            if old_pitch_zoom != self.pitch_zoom {
                area = area.vertical_scroll_offset(
                    (offset + center - RULER) * self.pitch_zoom as f32 / old_pitch_zoom as f32
                        + RULER
                        - center,
                );
            }
        } else {
            area = area.vertical_scroll_offset(RULER + (127.0 - 60.0) * row - center);
        }
        let beat = BEAT_WIDTH.max((ui.available_width() - KEY_WIDTH - theme::GAP) / 16.0)
            * self.time_zoom as f32
            / 100.0;
        let output = area.show_viewport(ui, |ui, viewport| {
            let width = beat * (PIANO_TICKS / PPQ) as f32;
            let (rect, response) = ui.allocate_exact_size(
                vec2(KEY_WIDTH + width, RULER + row * MIDI_ROWS),
                Sense::click_and_drag(),
            );
            let grid = Grid {
                rect,
                viewport,
                row,
                beat,
            };
            let preview = self.pointer(ui, &response, grid);
            self.paint(ui, synth, tick, grid);
            response.on_hover_text(text::PIANO_GRID_HINT);
            preview
        });
        self.scroll_y = Some((output.state.clamped_offset().y, self.pitch_zoom));
        output.inner
    }

    fn pointer(&mut self, ui: &Ui, response: &egui::Response, grid: Grid) -> Option<(u8, u8)> {
        if !ui.input(|input| input.focused) {
            self.cancel_drag();
            return None;
        }
        let shift = ui.input(|input| input.modifiers.shift);
        let primary = PointerButton::Primary;
        if response.drag_started_by(primary)
            && let Some(start) = ui.input(|input| input.pointer.press_origin())
            && grid.in_notes(start)
        {
            response.surrender_focus();
            self.begin_drag(start, grid, shift);
        }
        if let Some(drag) = &mut self.gesture
            && let Some(position) = response.interact_pointer_pos()
        {
            drag.position = position;
        }
        if response.drag_stopped_by(primary)
            && let Some(drag) = self.gesture.take()
        {
            self.finish_drag(drag, grid);
        }
        if !ui.input(|input| input.pointer.button_down(primary)) {
            self.cancel_drag();
        }
        let pos = response.interact_pointer_pos()?;
        if response.clicked_by(PointerButton::Secondary) && grid.in_notes(pos) {
            if let Some(note) = self.hit(grid, pos) {
                self.pattern.remove(note.id);
                self.selected.remove(&note.id);
                self.notice = None;
            }
            response.surrender_focus();
        }
        if !response.clicked_by(primary) {
            return None;
        }
        response.surrender_focus();
        if grid.in_keyboard(pos) {
            return Some((grid.pitch(pos), self.velocity));
        }
        let step = SNAP[self.snap].max(1);
        if pos.x >= grid.keyboard_right() && pos.x < grid.rect.right() {
            self.cursor = grid.tick(pos) / step * step;
        }
        if !grid.in_notes(pos) {
            return None;
        }
        self.notice = None;
        if let Some(note) = self.hit(grid, pos) {
            if !shift {
                self.selected.clear();
            }
            if !self.selected.insert(note.id) {
                self.selected.remove(&note.id);
            }
            Some((note.pitch, note.velocity))
        } else if !shift {
            let pitch = grid.pitch(pos);
            let duration = SNAP[self.snap].max(1);
            let duration = if self.snap == 0 { SIXTEENTH } else { duration };
            if let Some(id) = self
                .pattern
                .insert(pitch, self.cursor, duration, self.velocity)
            {
                self.selected = BTreeSet::from([id]);
                Some((pitch, self.velocity))
            } else {
                self.notice = Some(text::PIANO_LIMIT);
                None
            }
        } else {
            None
        }
    }

    fn hit(&self, grid: Grid, pos: Pos2) -> Option<PianoNote> {
        self.pattern
            .notes()
            .iter()
            .rev()
            .copied()
            .find(|note| grid.note(*note).contains(pos))
    }

    fn begin_drag(&mut self, origin: Pos2, grid: Grid, shift: bool) {
        let mode = if let Some(note) = self.hit(grid, origin) {
            if !self.selected.contains(&note.id) {
                if !shift {
                    self.selected.clear();
                }
                self.selected.insert(note.id);
            }
            let rect = grid.note(note);
            let notes = self.selected_notes();
            if origin.x >= rect.right() - (rect.width() / 3.0).min(7.0) {
                DragMode::Resize(note, notes)
            } else {
                DragMode::Move(note, notes)
            }
        } else {
            DragMode::Select(shift)
        };
        self.gesture = Some(Gesture {
            origin,
            position: origin,
            mode,
        });
    }

    fn finish_drag(&mut self, drag: Gesture, grid: Grid) {
        self.notice = None;
        if let DragMode::Select(add) = drag.mode {
            if !add {
                self.selected.clear();
            }
            let selection = Rect::from_two_pos(drag.origin, drag.position);
            self.selected.extend(
                self.pattern
                    .notes()
                    .iter()
                    .filter(|note| grid.note(**note).intersects(selection))
                    .map(|note| note.id),
            );
        } else {
            for note in drag.transformed(grid, SNAP[self.snap].max(1)) {
                self.pattern.replace(note);
            }
        }
    }

    fn paint(&self, ui: &Ui, synth: &SynthPanel, tick: Option<u32>, grid: Grid) {
        let painter = ui.painter();
        let clip = painter.clip_rect();
        let note_area =
            Rect::from_min_max(pos2(grid.keyboard_right(), grid.keys_top()), grid.rect.max);
        let field = painter.with_clip_rect(note_area.intersect(clip));
        let keyboard = painter.with_clip_rect(clip.intersect(Rect::from_min_max(
            pos2(grid.keyboard_left(), grid.keys_top()),
            pos2(grid.keyboard_right(), grid.rect.bottom()),
        )));
        let first = grid.pitch(pos2(0.0, clip.top()));
        let last = grid.pitch(pos2(0.0, clip.bottom()));
        for pitch in last..=first {
            let top = grid.y(pitch);
            let bottom = top + grid.row;
            let black = matches!(pitch % 12, 1 | 3 | 6 | 8 | 10);
            let range = egui::Rangef::new(top, bottom);
            field.rect_filled(
                Rect::from_x_y_ranges(grid.rect.x_range(), range),
                0,
                if black {
                    theme::BACKGROUND
                } else {
                    theme::SURFACE
                },
            );
            field.hline(grid.rect.x_range(), bottom, Stroke::new(1.0, theme::GRID));
            if top >= grid.keys_top() - grid.row {
                keyboard.rect_filled(
                    Rect::from_x_y_ranges(
                        egui::Rangef::new(grid.keyboard_left(), grid.keyboard_right()),
                        range,
                    ),
                    0,
                    if synth.held(pitch) {
                        theme::ACCENT_MUTED
                    } else if black {
                        theme::BACKGROUND
                    } else {
                        theme::ELEVATED
                    },
                );
                keyboard.hline(
                    egui::Rangef::new(grid.keyboard_left(), grid.keyboard_right()),
                    bottom,
                    Stroke::new(1.0, theme::BORDER),
                );
                if !black || grid.row >= ROW_HEIGHT {
                    keyboard.text(
                        pos2(grid.keyboard_left() + theme::GAP, top + grid.row * 0.5),
                        Align2::LEFT_CENTER,
                        format!(
                            "{}{}",
                            text::PIANO_NOTE_NAMES[usize::from(pitch % 12)],
                            i16::from(pitch / 12) - 1
                        ),
                        FontId::monospace(grid.row.min(theme::SMALL_TEXT)),
                        theme::SECONDARY,
                    );
                }
            }
        }
        let ruler = painter.with_clip_rect(clip.intersect(Rect::from_min_max(
            pos2(grid.keyboard_right(), grid.ruler_top()),
            pos2(grid.rect.right(), grid.keys_top()),
        )));
        ruler.rect_filled(grid.rect, 0, theme::ELEVATED);
        let interval = SNAP[self.snap].max(1);
        let interval = if self.snap == 0 { PPQ } else { interval };
        for time in (0..=PIANO_TICKS).step_by(interval as usize) {
            let x = grid.x(time);
            let line = if time.is_multiple_of(4 * PPQ) {
                theme::SECONDARY
            } else if time.is_multiple_of(PPQ) {
                theme::BORDER
            } else {
                theme::GRID
            };
            field.vline(x, grid.rect.y_range(), Stroke::new(1.0, line));
            if time < PIANO_TICKS && time.is_multiple_of(PPQ) {
                ruler.text(
                    pos2(x + theme::TIGHT, grid.ruler_top() + RULER * 0.5),
                    Align2::LEFT_CENTER,
                    format!("{}.{}", time / (4 * PPQ) + 1, time / PPQ % 4 + 1),
                    FontId::monospace(theme::SMALL_TEXT),
                    theme::SECONDARY,
                );
            }
        }
        let transformed = self
            .gesture
            .as_ref()
            .map(|drag| drag.transformed(grid, SNAP[self.snap].max(1)));
        for &note in self.pattern.notes() {
            let note = transformed
                .as_ref()
                .and_then(|notes| {
                    notes
                        .iter()
                        .find(|candidate| candidate.id == note.id)
                        .copied()
                })
                .unwrap_or(note);
            let rect = grid.note(note);
            if field.clip_rect().intersects(rect) {
                let selected = self.selected.contains(&note.id);
                let tint = theme::ACCENT_MUTED
                    .lerp_to_gamma(theme::ACCENT, f32::from(note.velocity) / 127.0);
                field.rect_filled(rect, 2, tint);
                if selected {
                    field.rect_stroke(rect, 2, Stroke::new(1.0, theme::TEXT), StrokeKind::Inside);
                }
                if rect.width() >= 14.0 {
                    field.vline(
                        rect.right() - 4.0,
                        rect.shrink(3.0).y_range(),
                        Stroke::new(1.0, theme::ACCENT_MUTED),
                    );
                }
            }
        }
        if let Some(Gesture {
            origin,
            position,
            mode: DragMode::Select(_),
        }) = self.gesture
        {
            let selection = Rect::from_two_pos(origin, position);
            field.rect_filled(selection, 0, theme::ACCENT.gamma_multiply(0.15));
            field.rect_stroke(
                selection,
                0,
                Stroke::new(1.0, theme::ACCENT),
                StrokeKind::Inside,
            );
        }
        ruler.vline(
            grid.x(self.cursor),
            egui::Rangef::new(grid.ruler_top(), grid.keys_top()),
            Stroke::new(2.0, theme::ACCENT),
        );
        if let Some(tick) = tick {
            let stroke = Stroke::new(1.0, theme::TEXT.gamma_multiply(0.7));
            let x = grid.x(tick);
            field.vline(x, grid.rect.y_range(), stroke);
            ruler.vline(
                x,
                egui::Rangef::new(grid.ruler_top(), grid.keys_top()),
                stroke,
            );
        }
        painter.rect_filled(
            Rect::from_min_size(
                pos2(grid.keyboard_left(), grid.ruler_top()),
                vec2(KEY_WIDTH, RULER),
            ),
            0,
            theme::ELEVATED,
        );
        if let Some(notice) = self.notice {
            let galley = painter.layout_no_wrap(
                notice.to_owned(),
                FontId::proportional(theme::SMALL_TEXT),
                theme::TEXT,
            );
            let origin = pos2(
                (clip.right() - galley.size().x - theme::PAD).max(clip.left() + theme::TIGHT),
                grid.ruler_top() + (RULER - galley.size().y) * 0.5,
            );
            painter.rect_filled(
                Rect::from_min_size(origin, galley.size()).expand(theme::TIGHT),
                theme::CORNER,
                theme::ELEVATED,
            );
            painter.galley(origin, galley, theme::TEXT);
        }
    }
}

pub(crate) fn melody_name(id: PatternId) -> String {
    format!("{} {}", text::MELODY, id.0)
}

#[derive(Clone, Copy)]
enum Action {
    Copy,
    Paste,
    Duplicate,
    Quantize,
    Delete,
}

impl Action {
    const ALL: [Self; 5] = [
        Self::Copy,
        Self::Paste,
        Self::Duplicate,
        Self::Quantize,
        Self::Delete,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Copy => text::PIANO_COPY,
            Self::Paste => text::PIANO_PASTE,
            Self::Duplicate => text::PIANO_DUPLICATE,
            Self::Quantize => text::PIANO_QUANTIZE,
            Self::Delete => text::PIANO_DELETE,
        }
    }

    fn shortcut(self) -> (Modifiers, Key) {
        match self {
            Self::Copy => (Modifiers::CTRL, Key::C),
            Self::Paste => (Modifiers::CTRL, Key::V),
            Self::Duplicate => (Modifiers::CTRL, Key::D),
            Self::Quantize => (Modifiers::NONE, Key::Q),
            Self::Delete => (Modifiers::NONE, Key::Delete),
        }
    }
}

#[derive(Clone, Copy)]
struct Grid {
    rect: Rect,
    viewport: Rect,
    row: f32,
    beat: f32,
}

impl Grid {
    fn keyboard_left(self) -> f32 {
        self.rect.left() + self.viewport.left()
    }
    fn keyboard_right(self) -> f32 {
        self.keyboard_left() + KEY_WIDTH
    }
    fn ruler_top(self) -> f32 {
        self.rect.top() + self.viewport.top()
    }
    fn keys_top(self) -> f32 {
        self.ruler_top() + RULER
    }
    fn x(self, tick: u32) -> f32 {
        self.rect.left() + KEY_WIDTH + self.beat * tick as f32 / PPQ as f32
    }
    fn y(self, pitch: u8) -> f32 {
        self.rect.top() + RULER + self.row * f32::from(127 - pitch)
    }
    fn tick(self, pos: Pos2) -> u32 {
        (((pos.x - self.x(0)) / self.beat * PPQ as f32).floor() as u32).min(PIANO_TICKS - 1)
    }
    fn pitch(self, pos: Pos2) -> u8 {
        127 - (((pos.y - self.y(127)) / self.row).floor() as u8).min(127)
    }
    fn in_notes(self, pos: Pos2) -> bool {
        pos.x >= self.keyboard_right() && pos.y >= self.keys_top() && self.rect.contains(pos)
    }
    fn in_keyboard(self, pos: Pos2) -> bool {
        pos.x < self.keyboard_right() && pos.y >= self.keys_top() && self.rect.contains(pos)
    }
    fn note(self, note: PianoNote) -> Rect {
        let left = self.x(note.start);
        let right = self.x(note.end());
        let top = self.y(note.pitch);
        Rect::from_min_max(
            pos2(left, top + 1.0),
            pos2(right.max(left + 2.0), top + self.row - 1.0),
        )
    }
}

struct Gesture {
    origin: Pos2,
    position: Pos2,
    mode: DragMode,
}

enum DragMode {
    Select(bool),
    Move(PianoNote, Vec<PianoNote>),
    Resize(PianoNote, Vec<PianoNote>),
}

impl Gesture {
    fn transformed(&self, grid: Grid, step: u32) -> Vec<PianoNote> {
        let delta = self.position - self.origin;
        let ticks = (delta.x / grid.beat * PPQ as f32).round() as i32;
        match &self.mode {
            DragMode::Select(_) => Vec::new(),
            DragMode::Move(anchor, notes) => {
                let min_time = notes.iter().map(|note| note.start).min().unwrap_or(0) as i32;
                let max_time = notes.iter().map(|note| note.end()).max().unwrap_or(0) as i32;
                let min_pitch = notes.iter().map(|note| note.pitch).min().unwrap_or(0) as i32;
                let max_pitch = notes.iter().map(|note| note.pitch).max().unwrap_or(127) as i32;
                let delta_time = snapped_delta(anchor.start, ticks, step)
                    .clamp(-min_time, PIANO_TICKS as i32 - max_time);
                let delta_pitch =
                    ((-delta.y / grid.row).round() as i32).clamp(-min_pitch, 127 - max_pitch);
                notes
                    .iter()
                    .map(|note| PianoNote {
                        start: (note.start as i32 + delta_time) as u32,
                        pitch: (i32::from(note.pitch) + delta_pitch) as u8,
                        ..*note
                    })
                    .collect()
            }
            DragMode::Resize(anchor, notes) => {
                let min_duration = notes.iter().map(|note| note.duration).min().unwrap_or(1) as i32;
                let max_end = notes.iter().map(|note| note.end()).max().unwrap_or(0) as i32;
                let min_size = min_duration.min(step as i32);
                let delta_time = snapped_delta(anchor.end(), ticks, step)
                    .clamp(min_size - min_duration, PIANO_TICKS as i32 - max_end);
                notes
                    .iter()
                    .map(|note| PianoNote {
                        duration: (note.duration as i32 + delta_time) as u32,
                        ..*note
                    })
                    .collect()
            }
        }
    }
}

fn nearest(tick: i32, step: u32) -> i32 {
    let step = step as i32;
    (tick + step / 2).div_euclid(step) * step
}

fn snapped_delta(anchor: u32, delta: i32, step: u32) -> i32 {
    if delta == 0 {
        0
    } else {
        nearest(anchor as i32 + delta, step) - anchor as i32
    }
}

fn snap_name(index: usize) -> &'static str {
    if index == 0 {
        text::PIANO_SNAP_DISABLED
    } else {
        text::PIANO_SNAP_DIVISIONS[index - 1]
    }
}

fn encode(notes: &[PianoNote]) -> String {
    let mut data = format!("{CLIPBOARD_HEADER}\n");
    for note in notes {
        let _ = writeln!(
            data,
            "{} {} {} {}",
            note.pitch, note.start, note.duration, note.velocity
        );
    }
    data
}

fn decode(data: &str) -> Option<Vec<PianoNote>> {
    let mut lines = data.lines();
    if lines.next()? != CLIPBOARD_HEADER {
        return None;
    }
    let mut notes = Vec::new();
    for line in lines {
        let mut values = line.split_ascii_whitespace();
        let note = PianoNote {
            id: NoteId(0),
            pitch: values.next()?.parse().ok()?,
            start: values.next()?.parse().ok()?,
            duration: values.next()?.parse().ok()?,
            velocity: values.next()?.parse().ok()?,
        };
        if notes.len() == MAX_NOTES
            || note.pitch > 127
            || !(1..=127).contains(&note.velocity)
            || note.start >= PIANO_TICKS
            || !(1..=PIANO_TICKS - note.start).contains(&note.duration)
            || values.next().is_some()
        {
            return None;
        }
        notes.push(note);
    }
    (!notes.is_empty()).then_some(notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, RawInput};

    #[test]
    fn note_gestures_create_move_resize_select_and_erase() {
        let context = Context::default();
        let mut roll = PianoRoll::default();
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
                            ui.allocate_exact_size(vec2(600.0, 250.0), Sense::click_and_drag());
                        let grid = Grid {
                            rect,
                            viewport: Rect::ZERO,
                            row: 18.0,
                            beat: 80.0,
                        };
                        roll.pointer(ui, &response, grid);
                        result = Some(grid);
                    },
                )
                .textures_delta
                .clear();
            result.unwrap()
        };
        let grid = frame(Vec::new());
        let start = pos2(grid.x(120) + 1.0, grid.y(124) + 9.0);
        let button = |pos, button, pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let click = |frame: &mut dyn FnMut(Vec<Event>) -> Grid, pos, key| {
            frame(vec![Event::PointerMoved(pos), button(pos, key, true)]);
            frame(vec![button(pos, key, false)]);
        };
        let primary = PointerButton::Primary;
        click(&mut frame, start, primary);
        let moved = start + vec2(40.0, 18.0);
        frame(vec![
            Event::PointerMoved(start),
            button(start, primary, true),
        ]);
        frame(vec![Event::PointerMoved(moved)]);
        frame(vec![button(moved, primary, false)]);
        let right_edge = pos2(grid.x(720) - 2.0, moved.y);
        frame(vec![
            Event::PointerMoved(right_edge),
            button(right_edge, primary, true),
        ]);
        let resized = right_edge + vec2(20.0, 0.0);
        frame(vec![Event::PointerMoved(resized)]);
        frame(vec![button(resized, primary, false)]);
        let second = pos2(grid.x(900) - 4.0, grid.y(122) + 9.0);
        click(&mut frame, second, primary);
        let upper_left = pos2(grid.x(450), grid.y(125));
        let lower_right = pos2(grid.x(960), grid.y(122) + 16.0);
        frame(vec![
            Event::PointerMoved(upper_left),
            button(upper_left, primary, true),
        ]);
        frame(vec![Event::PointerMoved(lower_right)]);
        frame(vec![button(lower_right, primary, false)]);
        click(&mut frame, second, PointerButton::Secondary);
        assert_eq!(roll.pattern.notes().len(), 1);
        let note = roll.pattern.notes()[0];
        assert_eq!((note.start, note.duration, note.pitch), (480, 480, 123));
        assert_eq!(roll.selected, BTreeSet::from([note.id]));
    }

    #[test]
    fn edits_a_note_group_without_moving_relative_intervals_or_reusing_ids() {
        let mut roll = PianoRoll::default();
        let bass = roll.pattern.insert(48, 367, 130, 80).unwrap();
        let lead = roll.pattern.insert(55, 612, 300, 114).unwrap();
        roll.selected = BTreeSet::from([bass, lead]);
        roll.apply(Action::Quantize);
        let notes = roll.selected_notes();
        assert_eq!((notes[0].start, notes[1].start), (480, 720));
        roll.apply(Action::Copy);
        let encoded = encode(&roll.clipboard);
        let decoded = decode(&encoded.replace('\n', "\r\n")).unwrap();
        assert_eq!(decoded[1].velocity, 114);
        assert!(decode("SoundEdiThor Notes 1\n55 15359 2 114").is_none());
        roll.cursor = 2 * PPQ;
        roll.apply(Action::Paste);
        let pasted = roll.selected_notes();
        assert_eq!((pasted[0].start, pasted[1].start), (1920, 2160));
        assert_eq!((pasted[0].duration, pasted[1].velocity), (130, 114));
        assert!(!roll.selected.contains(&bass) && !roll.selected.contains(&lead));
        roll.apply(Action::Duplicate);
        let duplicate = roll.selected_notes();
        assert_eq!((duplicate[0].start, duplicate[1].start), (2640, 2880));
        roll.apply(Action::Delete);
        assert_eq!(roll.pattern.notes().len(), 4);
        assert!(roll.selected.is_empty());
    }
}
