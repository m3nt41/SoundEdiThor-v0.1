use std::time::Duration;

use eframe::egui::{self, Button, Key, Modifiers, Rect, RichText, Ui, UiBuilder, vec2};
use soundedithor_instruments::{Drum, DrumHit, DrumParam, DrumParams};

use crate::{text, theme, transport::TransportPanel};

const PAD_KEYS: [Key; Drum::ALL.len()] = [
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
    Key::Num0,
];

pub type DrumKit = [DrumParams; Drum::ALL.len()];

pub struct DrumPanel {
    selected: Drum,
    params: [DrumParams; Drum::ALL.len()],
    velocity: u8,
    preview_unavailable: bool,
}

impl Default for DrumPanel {
    fn default() -> Self {
        Self {
            selected: Drum::Classic808,
            params: Drum::ALL.map(Drum::defaults),
            velocity: 100,
            preview_unavailable: false,
        }
    }
}

impl DrumPanel {
    pub fn selected(&self) -> Drum {
        self.selected
    }

    pub fn select(&mut self, drum: Drum) {
        self.selected = drum;
    }

    pub fn kit(&self) -> [DrumParams; Drum::ALL.len()] {
        self.params
    }

    pub fn set_kit(&mut self, kit: [DrumParams; Drum::ALL.len()]) {
        self.params = kit;
    }

    pub fn pads(
        &mut self,
        ui: &mut Ui,
        bounds: Rect,
        kit: &DrumKit,
        mut transport: Option<&mut TransportPanel>,
    ) {
        let mut content = panel_content(ui, bounds, "kinetik-pads");
        egui::ScrollArea::vertical().show(&mut content, |ui| {
            ui.horizontal(|ui| {
                ui.label(text::VELOCITY);
                ui.add(egui::Slider::new(&mut self.velocity, 1..=127));
            });
            if self.preview_unavailable {
                ui.colored_label(theme::METER_WARNING, text::DRUM_BUSY);
            }
            let columns = ((ui.available_width() + theme::GAP) / 110.0).floor() as usize;
            let columns = columns.clamp(1, 5);
            for row in Drum::ALL.chunks(columns) {
                ui.columns(columns, |cells| {
                    for (cell, &drum) in cells.iter_mut().zip(row) {
                        let key = PAD_KEYS[drum.index()].name();
                        let label = format!("{}\n{key}", drum.name());
                        let button = Button::new(label)
                            .wrap()
                            .min_size(vec2(cell.available_width(), 48.0))
                            .selected(drum == self.selected);
                        let response = cell.add(button);
                        if response.clicked() {
                            if response.interact_pointer_pos().is_some() {
                                response.surrender_focus();
                            }
                            self.preview(cell, drum, kit, transport.as_deref_mut());
                        }
                    }
                });
            }
        });
    }

    pub fn inspector(&self, ui: &mut Ui, bounds: Rect, kit: &mut DrumKit) {
        let mut content = ui.new_child(
            UiBuilder::new()
                .id_salt("kinetik-parameters")
                .max_rect(bounds),
        );
        content.set_clip_rect(content.clip_rect().intersect(bounds));
        egui::ScrollArea::vertical().show(&mut content, |ui| {
            ui.label(RichText::new(self.selected.name()).strong());
            ui.separator();
            let params = &mut kit[self.selected.index()];
            let compact = ui.available_width() < 126.0;
            egui::Grid::new("drum-params")
                .num_columns(if compact { 1 } else { 2 })
                .spacing(vec2(theme::GAP, theme::TIGHT))
                .show(ui, |ui| {
                    for parameter in DrumParam::ALL {
                        let (min, max, units) = parameter.limits();
                        ui.label(parameter.name());
                        if compact {
                            ui.end_row();
                        }
                        ui.add(
                            egui::DragValue::new(parameter.value(params))
                                .range(min..=max)
                                .speed(0.5)
                                .max_decimals(1)
                                .suffix(units),
                        );
                        ui.end_row();
                    }
                });
            if ui.button(text::RESET_PAD).clicked() {
                *params = self.selected.defaults();
            }
        });
    }

    pub fn keyboard(&mut self, ui: &Ui, kit: &DrumKit, mut transport: Option<&mut TransportPanel>) {
        if ui.ctx().egui_wants_keyboard_input() || egui::Popup::is_any_open(ui.ctx()) {
            return;
        }
        let drums = ui.input_mut(|input| {
            let mut drums = Vec::new();
            input.events.retain(|event| {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                    ..
                } = event
                    && let Some(index) = PAD_KEYS.iter().position(|pad| pad == key)
                {
                    drums.push(Drum::ALL[index]);
                    return false;
                }
                true
            });
            drums
        });
        for drum in drums {
            self.preview(ui, drum, kit, transport.as_deref_mut());
        }
    }

    fn preview(
        &mut self,
        ui: &Ui,
        drum: Drum,
        kit: &DrumKit,
        transport: Option<&mut TransportPanel>,
    ) {
        self.selected = drum;
        let hit = DrumHit {
            drum,
            params: kit[drum.index()],
            velocity: self.velocity,
        };
        self.preview_unavailable = !transport.is_some_and(|transport| transport.preview_drum(hit));
        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
}

pub(crate) fn panel_content(ui: &mut Ui, bounds: Rect, id: &str) -> Ui {
    let mut content = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(bounds.shrink(theme::PAD)),
    );
    content.set_clip_rect(content.clip_rect().intersect(bounds));
    content
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_preserves_hit_order_and_leaves_modified_keys_alone() {
        let ctx = egui::Context::default();
        let mut drums = DrumPanel::default();
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let input = egui::RawInput {
            events: vec![
                key(Key::Num1, Modifiers::NONE),
                key(Key::Num7, Modifiers::NONE),
                key(Key::Num6, Modifiers::NONE),
                key(Key::Num3, Modifiers::CTRL),
                key(Key::Num1, Modifiers::NONE),
            ],
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            drums.keyboard(ui, &drums.kit(), None);
            assert!(ui.input_mut(|input| input.consume_key(Modifiers::CTRL, Key::Num3)));
        })
        .textures_delta
        .clear();
        assert_eq!(drums.selected, Drum::ClosedHat);
    }
}
