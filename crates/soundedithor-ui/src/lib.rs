mod drums;
mod layout;
mod sequencer;
mod text;
mod theme;
mod transport;
mod widgets;

use eframe::egui::{
    self, Align, Button, Key, KeyboardShortcut, Modifiers, Rect, Ui, UiBuilder, vec2,
};
use layout::{Dock, LayoutPreferences, SCALES, WorkspaceRects};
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

pub struct Workspace {
    layout: LayoutPreferences,
    version: &'static str,
    transport: Option<transport::TransportPanel>,
    drums: drums::DrumPanel,
    sequencer: sequencer::SequencerPanel,
    show_pads: bool,
}

impl Workspace {
    pub fn new(cc: &eframe::CreationContext<'_>, version: &'static str) -> Self {
        let layout = LayoutPreferences::load(cc.storage);
        theme::apply(&cc.egui_ctx);
        cc.egui_ctx.set_zoom_factor(layout.zoom_factor());
        Self {
            layout,
            version,
            transport: Some(transport::TransportPanel::new()),
            drums: drums::DrumPanel::default(),
            sequencer: sequencer::SequencerPanel::default(),
            show_pads: false,
        }
    }

    fn shortcuts(&mut self, ui: &Ui) {
        ui.input_mut(|input| {
            for (dock, _, key, _) in PANELS {
                if input.consume_shortcut(&KeyboardShortcut::new(Modifiers::CTRL, key)) {
                    self.layout.toggle(dock);
                }
            }
            if input.consume_shortcut(&FOCUS_EDITOR) {
                self.layout.focus_editor();
            }
        });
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
            for (dock, label, _, shortcut) in PANELS.into_iter().rev() {
                if controls
                    .add(Button::new(label).selected(self.layout.shows(dock)))
                    .on_hover_text(shortcut)
                    .clicked()
                {
                    self.layout.toggle(dock);
                }
            }
        }
    }

    fn view_menu(&mut self, ui: &mut Ui, compact: bool) {
        if compact {
            for (dock, label, _, shortcut) in PANELS {
                if ui
                    .add(Button::selectable(self.layout.shows(dock), label).shortcut_text(shortcut))
                    .clicked()
                {
                    self.layout.toggle(dock);
                    ui.close();
                }
            }
            ui.separator();
        }
        let focus_label = if self.layout.editor_focused {
            text::RESTORE_LAYOUT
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
        let body = panel(
            ui,
            rect,
            text::KINETIK_DRUMS,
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
            },
        );
        let mut editor = drums::panel_content(ui, body, "kinetik-editor");
        let compact = editor.available_width() < 490.0;
        editor.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.show_pads, false, text::STEP_SEQUENCER);
            ui.selectable_value(&mut self.show_pads, true, text::DRUM_PADS);
            if !self.show_pads {
                ui.separator();
                if compact {
                    ui.menu_button(text::PATTERN, |ui| self.sequencer.toolbar(ui));
                } else {
                    self.sequencer.toolbar(ui);
                }
            }
        });
        if self.show_pads {
            let remaining = editor
                .available_rect_before_wrap()
                .expand(theme::PAD)
                .intersect(body);
            self.drums.pads(ui, remaining, self.transport.as_mut());
        } else {
            let snapshot = self
                .transport
                .as_ref()
                .map_or_else(Default::default, transport::TransportPanel::snapshot);
            self.sequencer.grid(&mut editor, &mut self.drums, snapshot);
        }
    }

    fn docks(&mut self, ui: &mut Ui, bounds: Rect) {
        if self.layout.editor_focused {
            self.editor(ui, bounds);
            return;
        }

        let rects = WorkspaceRects::fit(bounds, &self.layout);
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
            if library
                .add(
                    Button::new(text::KINETIK_DRUMS)
                        .wrap()
                        .min_size(vec2(library.available_width(), 28.0)),
                )
                .on_hover_text(text::OPEN_PADS)
                .clicked()
            {
                self.layout.editor_visible = true;
                self.show_pads = true;
            }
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
            self.drums.inspector(ui, body);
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
        widgets::arrangement_grid(ui.painter(), arrangement);
        widgets::empty(
            ui,
            arrangement,
            PanelIcon::Arrangement,
            text::ARRANGEMENT_EMPTY,
        );
        if let Some(editor) = rects.editor {
            self.editor(ui, editor.body);
            widgets::divider(
                ui,
                editor,
                text::RESIZE_EDITOR,
                true,
                &mut self.layout.editor_height,
            );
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
        if let Some(transport) = &mut self.transport {
            let mut row = toolbar.translate(vec2(0.0, theme::BAR_HEIGHT));
            row.max.y = row.top() + theme::TRANSPORT_HEIGHT;
            transport.show(ui, row, self.sequencer.playback(self.drums.kit()));
            content_top = row.bottom();
        }
        bounds.min.y = content_top + theme::GAP;
        self.docks(ui, bounds);
        if self.layout.editor_visible {
            self.drums.keyboard(ui, self.transport.as_mut());
        }
        if ui.ctx().zoom_factor() != self.layout.zoom_factor() {
            ui.ctx().set_zoom_factor(self.layout.zoom_factor());
        }
    }
}

impl eframe::App for Workspace {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.layout.save(storage);
    }

    fn persist_egui_memory(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests;
