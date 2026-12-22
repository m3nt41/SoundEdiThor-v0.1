use eframe::egui::{self, Button, RichText, Stroke, Ui, vec2};
use soundedithor_audio::Snapshot;
use soundedithor_instruments::{Drum, DrumParams};
use soundedithor_sequencer::{Lane, MAX_SWING, Pattern, PatternId, PatternLength, PatternPlayback};

use crate::{drums::DrumPanel, text, theme};

const CHANNEL_WIDTH: f32 = 113.0;
const ROW_HEIGHT: f32 = 21.0;
const CELL_WIDTH: f32 = 21.0;
const CHANNELS: [Drum; Drum::ALL.len()] = [
    Drum::Classic808,
    Drum::Snare,
    Drum::ClosedHat,
    Drum::OpenHat,
    Drum::Clap,
    Drum::PunchKick,
    Drum::DeepKick,
    Drum::Rimshot,
    Drum::Tom,
    Drum::Metallic,
];

pub struct SequencerPanel {
    patterns: Vec<Pattern>,
    selected: usize,
    next_id: u64,
    clipboard: Option<Pattern>,
}

impl Default for SequencerPanel {
    fn default() -> Self {
        Self {
            patterns: vec![Pattern::starter(PatternId(1))],
            selected: 0,
            next_id: 2,
            clipboard: None,
        }
    }
}

impl SequencerPanel {
    pub fn playback(&self, kit: [DrumParams; Drum::ALL.len()]) -> PatternPlayback {
        PatternPlayback {
            pattern: self.patterns[self.selected].clone(),
            kit,
        }
    }

    fn add(&mut self, duplicate: bool) {
        let id = PatternId(self.next_id);
        self.next_id += 1;
        let pattern = if duplicate {
            let mut copy = self.patterns[self.selected].clone();
            copy.id = id;
            copy
        } else {
            Pattern::empty(id)
        };
        self.patterns.push(pattern);
        self.selected = self.patterns.len() - 1;
    }

    fn paste(&mut self) {
        if let Some(mut copy) = self.clipboard.clone() {
            let active = &mut self.patterns[self.selected];
            copy.id = active.id;
            *active = copy;
        }
    }

    fn delete(&mut self) {
        self.patterns.remove(self.selected);
        if self.patterns.is_empty() {
            self.add(false);
        } else {
            self.selected = self.selected.min(self.patterns.len() - 1);
        }
    }

    pub fn toolbar(&mut self, ui: &mut Ui) {
        egui::ComboBox::from_id_salt("pattern-selector")
            .selected_text(pattern_name(self.patterns[self.selected].id))
            .show_ui(ui, |ui| {
                for (index, pattern) in self.patterns.iter().enumerate() {
                    ui.selectable_value(&mut self.selected, index, pattern_name(pattern.id));
                }
            });
        ui.menu_button(text::PATTERN_ACTIONS, |ui| {
            if ui.button(text::NEW_PATTERN).clicked() {
                self.add(false);
                ui.close();
            }
            if ui.button(text::DUPLICATE_PATTERN).clicked() {
                self.add(true);
                ui.close();
            }
            if ui.button(text::COPY_PATTERN).clicked() {
                self.clipboard = Some(self.patterns[self.selected].clone());
                ui.close();
            }
            if ui
                .add_enabled(self.clipboard.is_some(), Button::new(text::PASTE_PATTERN))
                .clicked()
            {
                self.paste();
                ui.close();
            }
            ui.separator();
            if ui.button(text::DELETE_PATTERN).clicked() {
                self.delete();
                ui.close();
            }
        });
        let pattern = &mut self.patterns[self.selected];
        egui::ComboBox::from_id_salt("pattern-length")
            .width(72.0)
            .selected_text(format!("{} {}", pattern.length.steps(), text::STEPS_UNIT))
            .show_ui(ui, |ui| {
                for length in PatternLength::ALL {
                    ui.selectable_value(
                        &mut pattern.length,
                        length,
                        format!("{} {}", length.steps(), text::STEPS_UNIT),
                    );
                }
            });
        ui.label(text::SWING);
        ui.add(
            egui::DragValue::new(&mut pattern.swing)
                .range(0..=MAX_SWING)
                .suffix("%"),
        )
        .on_hover_text(text::SWING_HINT);
    }

    pub fn grid(&mut self, ui: &mut Ui, drums: &mut DrumPanel, snapshot: Snapshot) {
        ui.separator();
        let pattern = &mut self.patterns[self.selected];
        let current_step = (snapshot.pattern_id == Some(pattern.id))
            .then_some(snapshot.pattern_step)
            .flatten();
        let length = pattern.length.steps();
        let channel_width = if ui.available_width() < 330.0 {
            81.0
        } else {
            CHANNEL_WIDTH
        };
        egui::ScrollArea::both()
            .id_salt("pattern-grid")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                ui.spacing_mut().button_padding = vec2(1.0, 1.0);
                ui.spacing_mut().interact_size.y = ROW_HEIGHT;
                ui.horizontal(|ui| {
                    ui.add_space(
                        channel_width + ROW_HEIGHT * 2.0 + ui.spacing().item_spacing.x * 2.0,
                    );
                    for beat in 0..length / 4 {
                        ui.add_sized(
                            [CELL_WIDTH * 4.0 + ui.spacing().item_spacing.x * 3.0, 14.0],
                            egui::Label::new(
                                RichText::new(format!("{}.{}", beat / 4 + 1, beat % 4 + 1))
                                    .monospace()
                                    .small()
                                    .color(theme::SECONDARY),
                            ),
                        );
                        ui.add_space(theme::TIGHT);
                    }
                });
                for drum in CHANNELS {
                    ui.push_id(drum.index(), |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .add_sized(
                                    [channel_width, ROW_HEIGHT],
                                    Button::new(drum.name())
                                        .truncate()
                                        .selected(drums.selected() == drum),
                                )
                                .on_hover_text(drum.name())
                                .clicked()
                            {
                                drums.select(drum);
                            }
                            let lane = pattern.lane_mut(drum);
                            if ui
                                .add_sized(
                                    [ROW_HEIGHT, ROW_HEIGHT],
                                    Button::new(text::MUTE_SHORT).selected(lane.muted),
                                )
                                .on_hover_text(text::MUTE)
                                .clicked()
                            {
                                lane.muted = !lane.muted;
                            }
                            if ui
                                .add_sized(
                                    [ROW_HEIGHT, ROW_HEIGHT],
                                    Button::new(text::SOLO_SHORT).selected(lane.solo),
                                )
                                .on_hover_text(text::SOLO)
                                .clicked()
                            {
                                lane.solo = !lane.solo;
                            }
                            for step in 0..length {
                                if step != 0 && step % 4 == 0 {
                                    ui.add_space(theme::TIGHT);
                                }
                                if step_cell(ui, drum, lane, step, current_step == Some(step)) {
                                    drums.select(drum);
                                }
                            }
                        });
                    });
                }
            });
    }
}

fn pattern_name(id: PatternId) -> String {
    if id == PatternId(1) {
        text::STARTER_PATTERN.to_owned()
    } else {
        format!("{} {}", text::PATTERN, id.0)
    }
}

fn step_cell(ui: &mut Ui, drum: Drum, lane: &mut Lane, step: usize, current: bool) -> bool {
    let mut velocity = lane.velocity(step);
    let enabled = lane.enabled(step);
    let label = if enabled {
        velocity.to_string()
    } else {
        String::new()
    };
    let mut button = Button::new(RichText::new(label).monospace().size(9.0)).selected(enabled);
    if current {
        button = button.stroke(Stroke::new(1.0, theme::ACCENT));
    }
    let response = ui.add_sized([CELL_WIDTH, ROW_HEIGHT], button);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::CheckBox,
            true,
            enabled,
            format!("{} · {} {}", drum.name(), text::STEP, step + 1),
        )
    });
    let response = response.on_hover_ui(|ui| {
        ui.label(format!(
            "{} {} · {} {velocity}",
            text::STEP,
            step + 1,
            text::VELOCITY
        ));
        ui.label(text::STEP_HINT);
    });
    response.context_menu(|ui| {
        ui.label(text::VELOCITY);
        if ui
            .add(egui::DragValue::new(&mut velocity).range(1..=127))
            .changed()
        {
            lane.set_velocity(step, velocity);
        }
    });
    if response.clicked() {
        lane.toggle(step);
    }
    response.clicked() || response.secondary_clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_management_preserves_content_and_identities() {
        let mut editor = SequencerPanel::default();
        editor.patterns[0].length = PatternLength::Steps64;
        editor.patterns[0].lane_mut(Drum::Tom).toggle(63);
        editor.add(true);
        assert_eq!(editor.selected, 1);
        assert_ne!(editor.patterns[0].id, editor.patterns[1].id);
        assert!(editor.patterns[1].lane(Drum::Tom).enabled(63));
        editor.clipboard = Some(editor.patterns[1].clone());
        editor.add(false);
        let target = editor.patterns[2].id;
        assert!(!editor.patterns[2].lane(Drum::Tom).enabled(63));
        editor.paste();
        assert_eq!(editor.patterns[2].id, target);
        assert!(editor.patterns[2].lane(Drum::Tom).enabled(63));
        editor.delete();
        editor.delete();
        editor.delete();
        assert_eq!(editor.patterns.len(), 1);
        assert_eq!(editor.selected, 0);
        assert_ne!(editor.patterns[0].id, target);
        assert!(!editor.patterns[0].lane(Drum::Tom).enabled(63));
    }
}
