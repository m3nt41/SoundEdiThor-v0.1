mod arrangement;
mod drums;
mod layout;
mod mixer;
mod piano;
mod presets;
mod sequencer;
mod synth;
mod text;
mod theme;
mod transport;
mod widgets;
mod workflow;

use eframe::egui::{
    self, Align, Button, Key, KeyboardShortcut, Modifiers, Rect, Ui, UiBuilder, vec2,
};
use layout::{Dock, LayoutPreferences, SCALES, WorkspaceRects};
use soundedithor_instruments::{PresetValue, SynthKind};
use soundedithor_sequencer::{ClipId, Instrument, MixSettings, TrackId};
use widgets::{PanelIcon, panel};

pub use text::PRODUCT;

const PANELS: [(Dock, &str, Key, &str); 3] = [
    (
        Dock::Browser,
        text::BROWSER,
        Key::Num1,
        text::BROWSER_SHORTCUT,
    ),
    (Dock::Editor, text::EDITOR, Key::Num2, text::EDITOR_SHORTCUT),
    (
        Dock::Inspector,
        text::INSPECTOR,
        Key::Num3,
        text::INSPECTOR_SHORTCUT,
    ),
];
const FOCUS_EDITOR: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::CTRL.plus(Modifiers::SHIFT), Key::E);
const TOGGLE_MIXER: KeyboardShortcut = KeyboardShortcut::new(Modifiers::CTRL, Key::Num4);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditorTab {
    Sequencer,
    PianoRoll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LowerPanel {
    Editor,
    Mixer,
}

pub struct Workspace {
    layout: LayoutPreferences,
    version: &'static str,
    transport: Option<transport::TransportPanel>,
    drums: drums::DrumPanel,
    sequencer: sequencer::SequencerPanel,
    arrangement: arrangement::ArrangementPanel,
    mixer: mixer::MixerPanel,
    lower_panel: LowerPanel,
    editor_tab: EditorTab,
    show_pads: bool,
    instrument: Option<SynthKind>,
    inspector_track: Option<TrackId>,
    editor_clips: [Option<ClipId>; 2],
    presets: presets::Presets,
    synth: synth::SynthPanel,
    piano: piano::PianoRoll,
    show_piano: bool,
}

impl Workspace {
    pub fn new(cc: &eframe::CreationContext<'_>, version: &'static str) -> Self {
        let layout = LayoutPreferences::load(cc.storage);
        theme::apply(&cc.egui_ctx);
        cc.egui_ctx.set_zoom_factor(layout.zoom_factor());
        let presets = presets::Presets::load(cc.storage);
        let synth = synth::SynthPanel::new(&presets);
        Self {
            layout,
            version,
            transport: Some(transport::TransportPanel::new()),
            drums: drums::DrumPanel::default(),
            sequencer: sequencer::SequencerPanel::default(),
            arrangement: arrangement::ArrangementPanel::default(),
            mixer: mixer::MixerPanel::default(),
            lower_panel: LowerPanel::Editor,
            editor_tab: EditorTab::Sequencer,
            show_pads: false,
            instrument: None,
            inspector_track: None,
            editor_clips: [None; 2],
            presets,
            synth,
            piano: piano::PianoRoll::default(),
            show_piano: true,
        }
    }

    fn shortcuts(&mut self, ui: &Ui) {
        ui.input_mut(|input| {
            for (dock, _, key, _) in PANELS {
                if input.consume_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, key)) {
                    self.toggle_dock(dock);
                }
            }
            if input.consume_shortcut(&TOGGLE_MIXER) {
                self.toggle_lower(LowerPanel::Mixer);
            }
            if input.consume_shortcut(&FOCUS_EDITOR) {
                self.layout.focus_editor();
            }
        });
    }

    fn toggle_dock(&mut self, dock: Dock) {
        if dock == Dock::Editor {
            self.toggle_lower(LowerPanel::Editor);
        } else {
            self.layout.toggle(dock);
        }
    }

    fn toggle_lower(&mut self, panel: LowerPanel) {
        if self.lower_panel == panel {
            self.layout.toggle(Dock::Editor);
        } else {
            self.lower_panel = panel;
            self.layout.editor_visible = true;
        }
    }

    fn dock_shown(&self, dock: Dock) -> bool {
        self.layout.shows(dock) && (dock != Dock::Editor || self.lower_panel == LowerPanel::Editor)
    }

    fn mixer_shown(&self) -> bool {
        self.layout.editor_visible && self.lower_panel == LowerPanel::Mixer
    }

    fn toolbar(&mut self, ui: &mut Ui, rect: Rect) {
        ui.painter().rect_filled(rect, 0, theme::SURFACE);
        ui.painter().hline(
            rect.x_range(),
            rect.bottom(),
            egui::Stroke::new(theme::LINE, theme::BORDER),
        );
        widgets::wordmark(ui, rect, self.version);
        let mut controls = ui.new_child(
            UiBuilder::new()
                .id_salt("toolbar-controls")
                .max_rect(rect.shrink2(vec2(theme::PAD, theme::GAP)))
                .layout(egui::Layout::right_to_left(Align::Center)),
        );
        let compact = rect.width() < 620.0;
        controls.menu_button(text::VIEW, |ui| self.view_menu(ui, compact));
        if !compact {
            controls.separator();
            if controls
                .add(Button::selectable(self.mixer_shown(), text::MIXER))
                .on_hover_text(text::MIXER_SHORTCUT)
                .clicked()
            {
                self.toggle_lower(LowerPanel::Mixer);
            }
            for (dock, label, _, shortcut) in PANELS.into_iter().rev() {
                if controls
                    .add(Button::new(label).selected(self.dock_shown(dock)))
                    .on_hover_text(shortcut)
                    .clicked()
                {
                    self.toggle_dock(dock);
                }
            }
        }
    }

    fn view_menu(&mut self, ui: &mut Ui, compact: bool) {
        if compact {
            for (dock, label, _, shortcut) in PANELS {
                if ui
                    .add(Button::selectable(self.dock_shown(dock), label).shortcut_text(shortcut))
                    .clicked()
                {
                    self.toggle_dock(dock);
                    ui.close();
                }
            }
            if ui
                .add(
                    Button::selectable(self.mixer_shown(), text::MIXER)
                        .shortcut_text(text::MIXER_SHORTCUT),
                )
                .clicked()
            {
                self.toggle_lower(LowerPanel::Mixer);
                ui.close();
            }
            ui.separator();
        }
        let focus_label = if self.layout.editor_focused {
            text::RESTORE_LAYOUT
        } else if self.mixer_shown() {
            text::EXPAND_MIXER
        } else {
            text::EXPAND_EDITOR
        };
        if ui
            .add(Button::new(focus_label).shortcut_text(text::EXPAND_SHORTCUT))
            .clicked()
        {
            self.layout.focus_editor();
            ui.close();
        }
        if ui.button(text::SWAP_SIDES).clicked() {
            self.layout.swap_sides = !self.layout.swap_sides;
            self.layout.editor_focused = false;
            ui.close();
        }
        ui.separator();
        ui.menu_button(text::UI_SCALE, |ui| {
            for scale in SCALES {
                if ui
                    .selectable_value(&mut self.layout.scale, scale, format!("{scale}%"))
                    .clicked()
                {
                    ui.close();
                }
            }
        });
        if ui.button(text::RESET_LAYOUT).clicked() {
            self.layout = LayoutPreferences::default();
            ui.close();
        }
    }

    fn editor(&mut self, ui: &mut Ui, rect: Rect) {
        let editing = self
            .editor_track()
            .and_then(|id| self.arrangement.model.track(id))
            .map(|track| track.title.clone());
        let body = panel(
            ui,
            rect,
            text::EDITOR,
            PanelIcon::Editor,
            self.layout.editor_focused,
            |ui| {
                let label = if self.layout.editor_focused {
                    text::RESTORE_LAYOUT
                } else {
                    text::EXPAND_EDITOR
                };
                if ui
                    .button(label)
                    .on_hover_text(text::EXPAND_SHORTCUT)
                    .clicked()
                {
                    self.layout.focus_editor();
                    ui.ctx().request_repaint();
                }
                if let Some(name) = editing {
                    ui.add(
                        egui::Label::new(egui::RichText::new(&name).color(theme::ACCENT))
                            .truncate(),
                    )
                    .on_hover_text(name);
                }
            },
        );
        let mut editor = drums::panel_content(ui, body, "instrument-editor");
        let compact = editor.available_width() < 560.0;
        let inline_steps = editor.available_width() >= 620.0;
        if compact {
            editor.set_max_height(editor.available_height() + theme::GAP);
        }
        editor.horizontal_wrapped(|ui| {
            for (target, label) in [
                (EditorTab::Sequencer, text::STEP_SEQUENCER),
                (EditorTab::PianoRoll, text::PIANO_ROLL),
            ] {
                let tab = ui.selectable_label(self.editor_tab == target, label);
                if tab.clicked() {
                    self.set_editor(target);
                    if tab.interact_pointer_pos().is_some() {
                        tab.surrender_focus();
                    }
                }
            }
            if compact {
                ui.menu_button(text::EDITOR_MORE, |ui| {
                    self.editor_tools(ui);
                    ui.separator();
                    self.editor_settings(ui, true);
                    if self.editor_tab == EditorTab::PianoRoll && self.show_piano {
                        ui.menu_button(text::NOTE_CONTROLS, |ui| {
                            self.piano
                                .toolbar(ui, &mut self.synth, self.piano.instrument());
                        });
                    }
                });
            } else {
                ui.separator();
                self.editor_tools(ui);
                if self.editor_tab == EditorTab::PianoRoll {
                    ui.menu_button(text::PIANO_CONTROLS, |ui| self.editor_settings(ui, false));
                    if self.show_piano {
                        self.piano.pattern_picker(ui);
                    }
                } else if inline_steps && !self.show_pads {
                    self.sequencer.toolbar(ui, &self.arrangement.model);
                }
            }
        });
        if self.editor_tab == EditorTab::PianoRoll {
            let kind = self.piano.instrument();
            let context = self.editor_track();
            let patch = self.patch_for(context, kind);
            if self.show_piano {
                if !compact {
                    editor.horizontal_wrapped(|ui| {
                        self.piano.toolbar(ui, &mut self.synth, kind);
                    });
                }
                self.piano.show(
                    &mut editor,
                    &self.synth,
                    kind,
                    patch,
                    self.transport.as_mut(),
                );
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("synth-keys")
                    .show(&mut editor, |ui| {
                        self.synth.keys(ui, kind, patch, self.transport.as_mut());
                    });
            }
        } else if self.show_pads {
            let remaining = editor
                .available_rect_before_wrap()
                .expand(theme::PAD)
                .intersect(body);
            let kit = self.kit_for(self.editor_track());
            self.drums
                .pads(ui, remaining, &kit, self.transport.as_mut());
        } else {
            if !compact && !inline_steps {
                editor.horizontal_wrapped(|ui| self.sequencer.toolbar(ui, &self.arrangement.model));
            }
            let snapshot = self
                .transport
                .as_ref()
                .map_or_else(Default::default, transport::TransportPanel::snapshot);
            let test_tone = self
                .transport
                .as_ref()
                .is_some_and(transport::TransportPanel::test_tone_enabled);
            self.sequencer
                .grid(&mut editor, &mut self.drums, snapshot, test_tone);
        }
    }

    fn set_editor(&mut self, tab: EditorTab) {
        if tab == EditorTab::PianoRoll && self.editor_tab != tab {
            let track = self
                .editor_track_for(tab)
                .and_then(|id| self.arrangement.model.track(id));
            if let Some(Instrument::Synth(kind)) = track.map(|track| track.instrument) {
                self.piano.select_synth(kind);
            } else if let Some(kind) = self.instrument {
                self.piano.select_synth(kind);
            }
        }
        self.editor_tab = tab;
        match tab {
            EditorTab::Sequencer => self.show_pads = false,
            EditorTab::PianoRoll => self.show_piano = true,
        }
    }

    fn editor_tools(&mut self, ui: &mut Ui) {
        let (toggle, label, active) = match self.editor_tab {
            EditorTab::Sequencer => (self.show_pads, text::DRUM_PADS, self.show_pads),
            EditorTab::PianoRoll => (self.show_piano, text::SYNTH_KEYS, !self.show_piano),
        };
        let button = ui.selectable_label(active, label);
        if button.clicked() {
            match self.editor_tab {
                EditorTab::Sequencer => self.show_pads = !toggle,
                EditorTab::PianoRoll => self.show_piano = !toggle,
            }
            if button.interact_pointer_pos().is_some() {
                button.surrender_focus();
            }
        }
    }

    fn editor_settings(&mut self, ui: &mut Ui, compact: bool) {
        let track = self.editor_track();
        if let Some(name) = track
            .and_then(|id| self.arrangement.model.track(id))
            .map(|track| track.title.as_str())
        {
            ui.label(egui::RichText::new(name).strong());
        }
        if self.editor_tab == EditorTab::Sequencer {
            if !self.show_pads {
                self.sequencer.toolbar(ui, &self.arrangement.model);
            }
            return;
        }
        let current = self.piano.instrument();
        let mut kind = current;
        egui::ComboBox::from_id_salt("piano-instrument")
            .selected_text(kind.name())
            .show_ui(ui, |ui| {
                for choice in SynthKind::ALL {
                    ui.selectable_value(&mut kind, choice, choice.name());
                }
            })
            .response
            .on_hover_text(text::SYNTH_INSTRUMENT);
        if current != kind {
            if let Some(id) = track {
                self.arrangement
                    .model
                    .set_instrument(id, Instrument::Synth(kind));
                self.inspect_track(id);
            } else {
                self.select_sound(Some(kind));
            }
        }
        self.synth_presets(ui, kind, track);
        if compact && self.show_piano {
            self.piano.pattern_picker(ui);
        }
    }

    fn docks(&mut self, ui: &mut Ui, bounds: Rect) {
        if self.layout.editor_focused {
            self.arrangement.cancel_drag();
            self.lower(ui, bounds);
            return;
        }

        let rects = WorkspaceRects::fit(bounds, &self.layout, self.mixer_shown());
        if let Some(browser) = rects.browser {
            let body = panel(
                ui,
                browser.body,
                text::BROWSER,
                PanelIcon::Browser,
                false,
                |_| {},
            );
            let mut relief = body;
            relief.min.y = relief.max.y - 200.0_f32.min(body.height() * 0.48);
            widgets::library_relief(ui.painter(), relief);
            let mut library = ui.new_child(
                UiBuilder::new()
                    .id_salt("instrument-library")
                    .max_rect(body.shrink(theme::PAD)),
            );
            library.set_clip_rect(library.clip_rect().intersect(body));
            egui::ScrollArea::vertical()
                .id_salt("browser-instruments")
                .show(&mut library, |library| {
                    let inspecting_library = self
                        .inspector_track
                        .and_then(|id| self.arrangement.model.track(id))
                        .is_none();
                    let drum_entry = library
                        .add(
                            Button::new(text::KINETIK_DRUMS)
                                .selected(inspecting_library && self.instrument.is_none())
                                .wrap()
                                .min_size(vec2(library.available_width(), 28.0)),
                        )
                        .on_hover_text(text::SELECT_DRUMS);
                    if drum_entry.clicked() {
                        if drum_entry.interact_pointer_pos().is_some() {
                            drum_entry.surrender_focus();
                        }
                        self.select_sound(None);
                    }
                    for kind in SynthKind::ALL {
                        let synth_entry = library.add(
                            Button::new(kind.name())
                                .selected(inspecting_library && self.instrument == Some(kind))
                                .wrap()
                                .min_size(vec2(library.available_width(), 28.0)),
                        );
                        if synth_entry.clicked() {
                            if synth_entry.interact_pointer_pos().is_some() {
                                synth_entry.surrender_focus();
                            }
                            self.select_sound(Some(kind));
                        }
                    }
                });
            widgets::divider(
                ui,
                browser,
                text::RESIZE_BROWSER,
                false,
                &mut self.layout.browser_width,
            );
        }
        if let Some(inspector) = rects.inspector {
            let body = panel(
                ui,
                inspector.body,
                text::INSPECTOR,
                PanelIcon::Inspector,
                false,
                |_| {},
            );
            self.sound_inspector(ui, body);
            widgets::divider(
                ui,
                inspector,
                text::RESIZE_INSPECTOR,
                false,
                &mut self.layout.inspector_width,
            );
        }
        let arrangement = panel(
            ui,
            rects.arrangement,
            text::ARRANGEMENT,
            PanelIcon::Arrangement,
            true,
            |_| {},
        );
        let mut timeline = drums::panel_content(ui, arrangement, "arrangement-content");
        let snapshot = self
            .transport
            .as_ref()
            .map_or_else(Default::default, transport::TransportPanel::snapshot);
        let catalog = self.catalog();
        if let Some(action) = self.arrangement.show(&mut timeline, snapshot, &catalog) {
            self.arrangement_action(action);
        }
        if let Some(editor) = rects.editor {
            self.lower(ui, editor.body);
            widgets::divider(
                ui,
                editor,
                if self.mixer_shown() {
                    text::RESIZE_MIXER
                } else {
                    text::RESIZE_EDITOR
                },
                true,
                &mut self.layout.editor_height,
            );
        }
    }

    fn sound_inspector(&mut self, ui: &mut Ui, body: Rect) {
        let mut controls = drums::panel_content(ui, body, "sound-inspector");
        let track = self
            .inspector_track
            .and_then(|id| self.arrangement.model.track(id));
        let id = track.map(|track| track.id);
        let instrument = track.map_or_else(
            || self.instrument.map_or(Instrument::Drums, Instrument::Synth),
            |track| track.instrument,
        );
        if let Some(track) = track {
            controls.label(egui::RichText::new(&track.title).strong());
            controls.separator();
        }
        match instrument {
            Instrument::Synth(kind) => {
                self.synth_presets(&mut controls, kind, id);
                let original = self.patch_for(id, kind);
                let mut patch = original;
                synth::SynthPanel::inspector(&mut controls, kind, &mut patch);
                if original != patch {
                    self.set_patch_for(id, kind, patch);
                }
            }
            Instrument::Drums => {
                let original = self.kit_for(id);
                let mut kit = original;
                controls.horizontal_wrapped(|ui| {
                    if let Some(PresetValue::Kit(chosen)) =
                        self.presets.show(ui, id, PresetValue::Kit(Box::new(kit)))
                    {
                        kit = *chosen;
                    }
                });
                controls.separator();
                let rest = controls.available_rect_before_wrap();
                self.drums.inspector(&mut controls, rest, &mut kit);
                if original != kit {
                    self.set_kit_for(id, kit);
                }
            }
        }
    }

    fn lower(&mut self, ui: &mut Ui, rect: Rect) {
        if !self.mixer_shown() {
            self.editor(ui, rect);
            return;
        }
        let body = panel(ui, rect, text::MIXER, PanelIcon::Mixer, true, |ui| {
            let label = if self.layout.editor_focused {
                text::RESTORE_LAYOUT
            } else {
                text::EXPAND_MIXER
            };
            if ui
                .button(label)
                .on_hover_text(text::EXPAND_SHORTCUT)
                .clicked()
            {
                self.layout.focus_editor();
                ui.ctx().request_repaint();
            }
        });
        let snapshot = self
            .transport
            .as_ref()
            .map_or_else(Default::default, transport::TransportPanel::snapshot);
        let original = self
            .transport
            .as_ref()
            .map_or_else(MixSettings::default, transport::TransportPanel::master_mix);
        let mut master = original;
        let mut mixer = drums::panel_content(ui, body, "mixer-content");
        self.mixer.show(
            &mut mixer,
            &mut self.arrangement.model,
            snapshot,
            &mut master,
        );
        if master != original
            && let Some(transport) = &mut self.transport
        {
            transport.set_master_mix(master);
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        self.shortcuts(ui);
        let viewport = ui.available_rect_before_wrap();
        ui.painter().rect_filled(viewport, 0, theme::BACKGROUND);
        let mut toolbar = viewport;
        toolbar.max.y = toolbar.top() + theme::BAR_HEIGHT;
        self.toolbar(ui, toolbar);
        let mut bounds = viewport.shrink(theme::GAP);
        let mut content_top = toolbar.bottom();
        let editor_track = self.editor_track();
        let pattern_kit = self.kit_for(editor_track);
        let patch = self.patch_for(editor_track, self.piano.instrument());
        if let Some(transport) = &mut self.transport {
            let mut row = toolbar.translate(vec2(0.0, theme::BAR_HEIGHT));
            row.max.y = row.top() + theme::TRANSPORT_HEIGHT;
            let kit = self.drums.kit();
            let mix = mixer::track_mix(&self.arrangement.model);
            let song = self.arrangement.playback(
                self.sequencer.patterns(),
                &self.piano,
                kit,
                SynthKind::ALL.map(|kind| self.synth.patch(kind)),
            );
            transport.show(
                ui,
                row,
                (self.editor_tab == EditorTab::Sequencer)
                    .then(|| self.sequencer.playback(pattern_kit)),
                (self.editor_tab == EditorTab::PianoRoll).then(|| self.piano.playback(patch)),
                song,
                mix,
            );
            content_top = row.bottom();
        }
        bounds.min.y = content_top + theme::GAP;
        self.docks(ui, bounds);
        let editor_track = self.editor_track();
        if editor_track.is_none() {
            self.editor_clips[self.editor_tab as usize] = None;
        }
        let editor_visible = self.dock_shown(Dock::Editor);
        let piano_active = editor_visible && self.editor_tab == EditorTab::PianoRoll;
        if !piano_active || !self.show_piano {
            self.piano.cancel_drag();
        }
        let piano_instrument = piano_active.then(|| self.piano.instrument());
        self.synth.select(
            piano_instrument.map(|kind| (kind, editor_track)),
            self.transport.as_mut(),
        );
        if let Some(kind) = piano_instrument {
            let patch = self.patch_for(editor_track, kind);
            self.synth.input(ui, kind, patch, self.transport.as_mut());
        } else if editor_visible {
            let kit = self.kit_for(editor_track);
            self.drums.keyboard(ui, &kit, self.transport.as_mut());
        }
        if ui.ctx().zoom_factor() != self.layout.zoom_factor() {
            ui.ctx().set_zoom_factor(self.layout.zoom_factor());
        }
    }
}

impl eframe::App for Workspace {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        self.show(ui);
        if self.presets.dirty()
            && let Some(storage) = frame.storage_mut()
        {
            self.presets.save(storage);
            storage.flush();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.layout.save(storage);
        self.presets.save(storage);
    }

    fn persist_egui_memory(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests;
