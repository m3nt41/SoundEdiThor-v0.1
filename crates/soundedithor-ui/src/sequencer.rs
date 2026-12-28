use std::collections::BTreeMap;

use eframe::egui::{self, Button, RichText, Stroke, Ui, vec2};
use soundedithor_audio::Snapshot;
use soundedithor_instruments::{Drum, DrumParams};
use soundedithor_sequencer::{
    Arrangement, ClipSource, Lane, MAX_SWING, Pattern, PatternId, PatternLength, PatternPlayback,
};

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
    names: BTreeMap<u64, String>,
    clipboard: Option<Pattern>,
    last_clear: Option<(Pattern, Pattern)>,
}

enum NewPattern {
    Blank,
    Starter,
    Duplicate,
}

impl Default for SequencerPanel {
    fn default() -> Self {
        Self {
            patterns: vec![Pattern::starter(PatternId(1))],
            selected: 0,
            next_id: 2,
            names: BTreeMap::new(),
            clipboard: None,
            last_clear: None,
        }
    }
}

impl SequencerPanel {
    pub fn patterns(&self) -> &[Pattern] {
        &self.patterns
    }

    pub fn pattern(&self, id: PatternId) -> Option<&Pattern> {
        self.patterns.iter().find(|pattern| pattern.id == id)
    }

    pub fn name(&self, id: PatternId) -> String {
        self.names
            .get(&id.0)
            .cloned()
            .unwrap_or_else(|| pattern_name(id))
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

    pub fn add_pattern(&mut self, mut pattern: Pattern, name: String) -> PatternId {
        let id = PatternId(self.next_id);
        self.next_id += 1;
        pattern.id = id;
        self.patterns.push(pattern);
        if !name.trim().is_empty() {
            self.names.insert(id.0, format!("{name} {}", id.0));
        }
        id
    }

    pub fn active_pattern(&self) -> &Pattern {
        &self.patterns[self.selected]
    }

    pub fn select_pattern(&mut self, id: PatternId) -> bool {
        if let Some(index) = self.patterns.iter().position(|pattern| pattern.id == id) {
            self.selected = index;
            true
        } else {
            false
        }
    }

    pub fn playback(&self, kit: [DrumParams; Drum::ALL.len()]) -> PatternPlayback {
        PatternPlayback {
            pattern: self.patterns[self.selected].clone(),
            kit,
        }
    }

    fn add(&mut self, source: NewPattern) {
        let pattern = match source {
            NewPattern::Blank => Pattern::empty(PatternId(0)),
            NewPattern::Starter => Pattern::starter(PatternId(0)),
            NewPattern::Duplicate => self.patterns[self.selected].clone(),
        };
        self.add_pattern(pattern, String::new());
        self.selected = self.patterns.len() - 1;
    }

    fn clear_steps(&mut self) {
        let pattern = &mut self.patterns[self.selected];
        if pattern.has_steps() {
            let before = pattern.clone();
            pattern.clear_steps();
            self.last_clear = Some((before, pattern.clone()));
        }
    }

    fn can_undo_clear(&self) -> bool {
        self.last_clear
            .as_ref()
            .is_some_and(|(_, cleared)| cleared == &self.patterns[self.selected])
    }

    fn undo_clear(&mut self) {
        if self.can_undo_clear()
            && let Some((before, _)) = self.last_clear.take()
        {
            self.patterns[self.selected] = before;
        }
    }

    fn paste(&mut self) {
        if let Some(mut copy) = self.clipboard.clone() {
            let active = &mut self.patterns[self.selected];
            copy.id = active.id;
            *active = copy;
        }
    }

    fn delete(&mut self) {
        let removed = self.patterns.remove(self.selected);
        self.names.remove(&removed.id.0);
        if self.patterns.is_empty() {
            self.add(NewPattern::Blank);
        } else {
            self.selected = self.selected.min(self.patterns.len() - 1);
        }
    }

    pub fn toolbar(&mut self, ui: &mut Ui, arrangement: &Arrangement) {
        egui::ComboBox::from_id_salt("pattern-selector")
            .selected_text(self.name(self.patterns[self.selected].id))
            .show_ui(ui, |ui| {
                for (index, pattern) in self.patterns.iter().enumerate() {
                    let name = self
                        .names
                        .get(&pattern.id.0)
                        .cloned()
                        .unwrap_or_else(|| pattern_name(pattern.id));
                    ui.selectable_value(&mut self.selected, index, name);
                }
            })
            .response
            .on_hover_text(text::PATTERN_HINT);
        ui.menu_button(text::PATTERN_ACTIONS, |ui| {
            if ui.button(text::NEW_PATTERN).clicked() {
                self.add(NewPattern::Blank);
                ui.close();
            }
            if ui.button(text::NEW_FROM_STARTER).clicked() {
                self.add(NewPattern::Starter);
                ui.close();
            }
            if ui.button(text::DUPLICATE_PATTERN).clicked() {
                self.add(NewPattern::Duplicate);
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
            if ui
                .add_enabled(
                    self.patterns[self.selected].has_steps(),
                    Button::new(text::CLEAR_STEPS),
                )
                .clicked()
            {
                self.clear_steps();
                ui.close();
            }
            if self.can_undo_clear() && ui.button(text::UNDO_CLEAR_STEPS).clicked() {
                self.undo_clear();
                ui.close();
            }
            let referenced = arrangement.uses(ClipSource::Drums(self.active_pattern().id));
            if ui
                .add_enabled(!referenced, Button::new(text::DELETE_PATTERN))
                .on_disabled_hover_text(text::PATTERN_IN_ARRANGEMENT)
                .clicked()
            {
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
        ui.horizontal(|ui| {
            ui.label(text::SWING);
            ui.add(
                egui::DragValue::new(&mut pattern.swing)
                    .range(0..=MAX_SWING)
                    .suffix("%"),
            )
            .on_hover_text(text::SWING_HINT);
        });
    }

    pub fn grid(
        &mut self,
        ui: &mut Ui,
        drums: &mut DrumPanel,
        snapshot: Snapshot,
        test_tone: bool,
    ) {
        if test_tone {
            ui.colored_label(theme::METER_WARNING, text::TEST_TONE_ACTIVE)
                .on_hover_text(text::TEST_TONE_ACTIVE_HINT);
        }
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
                                let marker = drum == CHANNELS[0] && current_step == Some(step);
                                let response = step_cell(ui, drum, lane, step, marker);
                                if response.clicked() || response.secondary_clicked() {
                                    drums.select(drum);
                                }
                            }
                        });
                    });
                }
            });
    }
}

pub(crate) fn pattern_name(id: PatternId) -> String {
    if id == PatternId(1) {
        text::STARTER_PATTERN.to_owned()
    } else {
        format!("{} {}", text::PATTERN, id.0)
    }
}

fn step_cell(
    ui: &mut Ui,
    drum: Drum,
    lane: &mut Lane,
    step: usize,
    marker: bool,
) -> egui::Response {
    let mut velocity = lane.velocity(step);
    let enabled = lane.enabled(step);
    let label = if enabled {
        velocity.to_string()
    } else {
        String::new()
    };
    let button = Button::new(RichText::new(label).monospace().size(9.0)).selected(enabled);
    let response = ui.add_sized([CELL_WIDTH, ROW_HEIGHT], button);
    if marker {
        ui.painter().hline(
            response.rect.shrink(2.0).x_range(),
            response.rect.top() - 2.0,
            Stroke::new(2.0, theme::ACCENT),
        );
    }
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
    let shifted = ui.input(|input| input.modifiers.shift);
    let edit_velocity = response.clicked() && shifted;
    let secondary = response.secondary_clicked();
    let popup_state =
        (response.clicked() || secondary).then_some(egui::SetOpenCommand::Bool(edit_velocity));
    egui::Popup::menu(&response)
        .open_memory(popup_state)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.label(text::VELOCITY);
            if ui
                .add(egui::DragValue::new(&mut velocity).range(1..=127))
                .changed()
            {
                lane.set_velocity(step, velocity);
            }
        });
    if secondary {
        lane.erase(step);
    } else if response.clicked() && !edit_velocity {
        lane.toggle(step);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_management_preserves_content_and_identities() {
        let mut editor = SequencerPanel::default();
        editor.patterns[0].length = PatternLength::Steps64;
        editor.patterns[0].lane_mut(Drum::Tom).toggle(63);
        editor.add(NewPattern::Duplicate);
        assert_eq!(editor.selected, 1);
        assert_ne!(editor.patterns[0].id, editor.patterns[1].id);
        assert!(editor.patterns[1].lane(Drum::Tom).enabled(63));
        editor.clipboard = Some(editor.patterns[1].clone());
        editor.add(NewPattern::Blank);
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

    #[test]
    fn clearing_and_undoing_preserves_settings_and_recovers_hidden_steps() {
        let mut editor = SequencerPanel::default();
        let pattern = &mut editor.patterns[0];
        pattern.swing = 35;
        let lane = pattern.lane_mut(Drum::Tom);
        lane.muted = true;
        lane.solo = true;
        lane.toggle(63);
        lane.set_velocity(63, 47);
        let original = pattern.clone();
        editor.clear_steps();
        let cleared = &editor.patterns[0];
        assert!(!cleared.has_steps());
        assert_eq!(cleared.length, original.length);
        assert_eq!(cleared.swing, original.swing);
        assert!(cleared.lane(Drum::Tom).muted && cleared.lane(Drum::Tom).solo);
        editor.undo_clear();
        assert_eq!(editor.patterns[0], original);

        editor.clear_steps();
        editor.patterns[0].lane_mut(Drum::Clap).toggle(3);
        editor.undo_clear();
        assert!(editor.patterns[0].lane(Drum::Clap).enabled(3));
        assert!(!editor.patterns[0].lane(Drum::Tom).enabled(63));

        editor.add(NewPattern::Starter);
        assert_ne!(editor.patterns[1].id, original.id);
        assert!(editor.patterns[1].lane(Drum::Classic808).enabled(0));
        assert!(editor.patterns[0].lane(Drum::Clap).enabled(3));
    }

    #[test]
    fn pointer_erases_steps_and_shift_click_keeps_velocity_editing_available() {
        let mut lane = Lane::default();
        lane.toggle(0);
        let ctx = egui::Context::default();
        let mut position = egui::Pos2::ZERO;
        let mut frame = |lane: &mut Lane, events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                position = step_cell(ui, Drum::Tom, lane, 0, false).rect.center();
            })
            .textures_delta
            .clear();
            position
        };
        let position = frame(&mut lane, vec![]);
        let click = |frame: &mut dyn FnMut(&mut Lane, Vec<egui::Event>) -> egui::Pos2,
                     lane: &mut Lane,
                     button,
                     modifiers| {
            for pressed in [true, false] {
                frame(
                    lane,
                    vec![
                        egui::Event::ModifiersChanged(modifiers),
                        egui::Event::PointerMoved(position),
                        egui::Event::PointerButton {
                            pos: position,
                            button,
                            pressed,
                            modifiers,
                        },
                    ],
                );
            }
        };
        click(
            &mut frame,
            &mut lane,
            egui::PointerButton::Secondary,
            egui::Modifiers::NONE,
        );
        assert!(!lane.enabled(0));
        assert!(!egui::Popup::is_any_open(&ctx));
        click(
            &mut frame,
            &mut lane,
            egui::PointerButton::Secondary,
            egui::Modifiers::NONE,
        );
        assert!(!lane.enabled(0));
        click(
            &mut frame,
            &mut lane,
            egui::PointerButton::Primary,
            egui::Modifiers::SHIFT,
        );
        assert!(!lane.enabled(0));
        assert!(egui::Popup::is_any_open(&ctx));
    }
}
