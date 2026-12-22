use std::time::Duration;

use eframe::egui::{self, Button, Key, Modifiers, RichText, Sense, Ui};
use soundedithor_instruments::{ParamControl, ParamCurve, SynthEvent, SynthKind, SynthPatch};

use crate::{presets::Presets, text, theme, transport::TransportPanel};

const KEYS: [Key; 13] = [
    Key::A,
    Key::W,
    Key::S,
    Key::E,
    Key::D,
    Key::F,
    Key::T,
    Key::G,
    Key::Y,
    Key::H,
    Key::U,
    Key::J,
    Key::K,
];
const WAVES: [&str; 4] = ["Sine", "Triangle", "Square", "Saw"];

pub struct SynthPanel {
    patches: [SynthPatch; 3],
    octaves: [u8; 3],
    keys: [Option<u8>; KEYS.len()],
    pointer: Option<u8>,
    current: Option<SynthKind>,
}

impl SynthPanel {
    pub fn new(presets: &Presets) -> Self {
        Self {
            patches: SynthKind::ALL.map(|kind| presets.initial(kind)),
            octaves: [2, 4, 4],
            keys: [None; KEYS.len()],
            pointer: None,
            current: None,
        }
    }

    pub fn patch(&self, kind: SynthKind) -> SynthPatch {
        self.patches[kind as usize]
    }

    pub fn set_patch(&mut self, kind: SynthKind, patch: SynthPatch) {
        self.patches[kind as usize] = patch;
    }

    pub fn select(&mut self, kind: Option<SynthKind>, transport: Option<&mut TransportPanel>) {
        if self.current != kind {
            self.release_all(transport);
            self.current = kind;
        }
    }

    fn release_all(&mut self, transport: Option<&mut TransportPanel>) {
        if (self.pointer.is_some() || self.keys.iter().any(Option::is_some))
            && let Some(transport) = transport
        {
            transport.synth_event(SynthEvent::ReleaseAll);
        }
        self.pointer = None;
        self.keys.fill(None);
    }

    pub fn input(&mut self, ui: &Ui, kind: SynthKind, mut transport: Option<&mut TransportPanel>) {
        if !ui.input(|input| input.focused) {
            self.release_all(transport);
            return;
        }
        let accepts_notes =
            !ui.ctx().egui_wants_keyboard_input() && !egui::Popup::is_any_open(ui.ctx());
        let events = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| {
                    if let egui::Event::Key {
                        key,
                        pressed,
                        repeat: false,
                        modifiers,
                        ..
                    } = event
                        && let Some(index) = KEYS.iter().position(|candidate| candidate == key)
                    {
                        return Some((index, *pressed, *modifiers));
                    }
                    None
                })
                .collect::<Vec<_>>()
        });
        for (index, pressed, modifiers) in events {
            if pressed
                && accepts_notes
                && modifiers == Modifiers::NONE
                && self.keys[index].is_none()
            {
                let note = self.note(kind, index);
                if self.pointer == Some(note)
                    || self.send(
                        ui,
                        SynthEvent::On {
                            kind,
                            patch: self.patch(kind),
                            note,
                        },
                        transport.as_deref_mut(),
                    )
                {
                    self.keys[index] = Some(note);
                }
            } else if !pressed
                && let Some(note) = self.keys[index].take()
                && self.pointer != Some(note)
            {
                self.send(ui, SynthEvent::Off { kind, note }, transport.as_deref_mut());
            }
        }
    }

    pub fn keys(
        &mut self,
        ui: &mut Ui,
        kind: SynthKind,
        mut transport: Option<&mut TransportPanel>,
    ) {
        ui.horizontal(|ui| {
            self.octave(ui, kind);
        });
        let mut pressed = None;
        egui::ScrollArea::horizontal()
            .id_salt("preview-keys")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = theme::TIGHT;
                    for (index, key) in KEYS.iter().enumerate() {
                        let note = self.note(kind, index);
                        let name = text::PIANO_NOTE_NAMES[usize::from(note % 12)];
                        let black = matches!(index, 1 | 3 | 6 | 8 | 10);
                        let active = self.keys.contains(&Some(note)) || self.pointer == Some(note);
                        let color = if active {
                            theme::ACCENT_MUTED
                        } else if black {
                            theme::BACKGROUND
                        } else {
                            theme::ELEVATED
                        };
                        let button = Button::new(format!("{name}\n{}", key.name()))
                            .fill(color)
                            .sense(Sense::click_and_drag());
                        let response = ui.add_sized([36.0, 49.0], button);
                        if response.is_pointer_button_down_on() {
                            response.surrender_focus();
                            pressed = Some(note);
                        }
                    }
                });
            });
        if pressed != self.pointer {
            if let Some(note) = self.pointer.take()
                && !self.keys.contains(&Some(note))
            {
                self.send(ui, SynthEvent::Off { kind, note }, transport.as_deref_mut());
            }
            if let Some(note) = pressed
                && (self.keys.contains(&Some(note))
                    || self.send(
                        ui,
                        SynthEvent::On {
                            kind,
                            patch: self.patch(kind),
                            note,
                        },
                        transport,
                    ))
            {
                self.pointer = Some(note);
            }
        }
    }

    pub fn octave(&mut self, ui: &mut Ui, kind: SynthKind) {
        ui.label(text::OCTAVE);
        ui.add(egui::DragValue::new(&mut self.octaves[kind as usize]).range(1..=7));
    }

    pub fn held(&self, pitch: u8) -> bool {
        self.keys.contains(&Some(pitch))
    }

    pub fn inspector(&mut self, ui: &mut Ui, kind: SynthKind) {
        ui.label(RichText::new(kind.name()).strong());
        ui.separator();
        let patch = &mut self.patches[kind as usize];
        egui::ScrollArea::vertical()
            .id_salt("synth-parameters")
            .show(ui, |ui| {
                let compact = ui.available_width() < 185.0;
                egui::Grid::new("synth-params")
                    .num_columns(if compact { 1 } else { 2 })
                    .show(ui, |ui| {
                        for &param in kind.parameters() {
                            let info = param.info();
                            ui.label(info.label);
                            if compact {
                                ui.end_row();
                            }
                            let mut value = patch.get(param);
                            match info.control {
                                ParamControl::Wave => {
                                    egui::ComboBox::from_id_salt(param as u8)
                                        .width(70.0)
                                        .selected_text(WAVES[value as usize])
                                        .show_ui(ui, |ui| {
                                            for (index, name) in WAVES.into_iter().enumerate() {
                                                ui.selectable_value(&mut value, index as f32, name);
                                            }
                                        });
                                }
                                ParamControl::Toggle => {
                                    let mut enabled = value >= 0.5;
                                    if ui.checkbox(&mut enabled, "").changed() {
                                        value = f32::from(u8::from(enabled));
                                    }
                                }
                                ParamControl::Scalar | ParamControl::Count => {
                                    let count = info.control == ParamControl::Count;
                                    let speed = if count {
                                        1.0
                                    } else if info.curve == ParamCurve::Logarithmic {
                                        (value * 0.012).max(0.001)
                                    } else {
                                        (info.max - info.min) / 160.0
                                    };
                                    ui.add(
                                        egui::DragValue::new(&mut value)
                                            .range(info.min..=info.max)
                                            .speed(speed)
                                            .max_decimals(if count { 0 } else { 2 })
                                            .suffix(info.unit),
                                    );
                                    if count {
                                        value = value.round();
                                    }
                                }
                            }
                            patch.set(param, value);
                            ui.end_row();
                        }
                    });
            });
    }

    fn note(&self, kind: SynthKind, index: usize) -> u8 {
        (self.octaves[kind as usize] + 1) * 12 + index as u8
    }

    fn send(&self, ui: &Ui, event: SynthEvent, transport: Option<&mut TransportPanel>) -> bool {
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        transport.is_some_and(|transport| transport.synth_event(event))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn losing_focus_clears_preview_notes_and_octave_changes_keep_the_original_pitch() {
        let ctx = egui::Context::default();
        let kind = SynthKind::Astra;
        let mut synth = SynthPanel::new(&Presets::default());
        synth.select(Some(kind), None);
        synth.keys[0] = Some(synth.note(kind, 0));
        synth.octaves[kind as usize] += 1;
        assert!(synth.held(60));
        assert!(!synth.held(72));
        synth.pointer = Some(72);
        let input = egui::RawInput {
            focused: false,
            ..Default::default()
        };
        ctx.run_ui(input, |ui| synth.input(ui, kind, None))
            .textures_delta
            .clear();
        assert!(!synth.held(60));
        assert!(synth.pointer.is_none());
    }
}
