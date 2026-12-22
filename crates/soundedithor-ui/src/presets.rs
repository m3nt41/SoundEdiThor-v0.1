use eframe::egui::{self, Button, Ui};
use serde::{Deserialize, Serialize};
use soundedithor_instruments::{FactoryPreset, PresetValue, SynthKind, factory_presets};

use crate::text;

const STORAGE_KEY: &str = "instrument_presets_v1";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct UserPreset {
    id: u64,
    name: String,
    value: PresetValue,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    Factory(usize),
    User(u64),
}

pub struct Presets {
    factory: [Vec<FactoryPreset>; 4],
    user: Vec<UserPreset>,
    next_id: u64,
    selected: [Choice; 4],
    rename: Option<(u64, String)>,
    dirty: bool,
}

impl Default for Presets {
    fn default() -> Self {
        Self::load(None)
    }
}

impl Presets {
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        let user: Vec<UserPreset> = storage
            .and_then(|storage| eframe::get_value(storage, STORAGE_KEY))
            .unwrap_or_default();
        let next_id = user
            .iter()
            .map(|preset| preset.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        Self {
            factory: [
                None,
                Some(SynthKind::Bass),
                Some(SynthKind::Astra),
                Some(SynthKind::Graphite),
            ]
            .map(factory_presets),
            user,
            next_id,
            selected: [Choice::Factory(0); 4],
            rename: None,
            dirty: false,
        }
    }

    pub fn initial(&self, kind: SynthKind) -> soundedithor_instruments::SynthPatch {
        match &self.factory[category(Some(kind))][0].value {
            PresetValue::Synth { patch, .. } => *patch,
            PresetValue::Kit(_) => unreachable!("synth category"),
        }
    }

    pub fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, STORAGE_KEY, &self.user);
        self.dirty = false;
    }

    pub fn dirty(&self) -> bool {
        self.dirty
    }

    fn selected_value(&self, slot: usize) -> &PresetValue {
        match self.selected[slot] {
            Choice::Factory(index) => &self.factory[slot][index].value,
            Choice::User(id) => {
                &self
                    .user
                    .iter()
                    .find(|preset| preset.id == id)
                    .expect("selected user preset")
                    .value
            }
        }
    }

    fn selected_name(&self, slot: usize) -> &str {
        match self.selected[slot] {
            Choice::Factory(index) => self.factory[slot][index].name,
            Choice::User(id) => {
                &self
                    .user
                    .iter()
                    .find(|preset| preset.id == id)
                    .expect("selected user preset")
                    .name
            }
        }
    }

    fn save_copy(&mut self, slot: usize, value: PresetValue) {
        let Some(next) = self.next_id.checked_add(1) else {
            return;
        };
        let id = self.next_id;
        self.next_id = next;
        let name = format!("{} {id}", self.selected_name(slot));
        self.user.push(UserPreset { id, name, value });
        self.selected[slot] = Choice::User(id);
        self.dirty = true;
    }

    fn overwrite(&mut self, slot: usize, value: PresetValue) {
        if let Choice::User(id) = self.selected[slot]
            && let Some(preset) = self.user.iter_mut().find(|preset| preset.id == id)
        {
            preset.value = value;
            self.dirty = true;
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        kind: Option<SynthKind>,
        current: impl Fn() -> PresetValue,
    ) -> Option<PresetValue> {
        let slot = category(kind);
        let mut chosen = self.selected[slot];
        let mut apply = None;
        egui::ComboBox::from_id_salt("instrument-preset")
            .selected_text(self.selected_name(slot))
            .width(120.0)
            .show_ui(ui, |ui| {
                for (index, preset) in self.factory[slot].iter().enumerate() {
                    ui.selectable_value(&mut chosen, Choice::Factory(index), preset.name);
                }
                for preset in self
                    .user
                    .iter()
                    .filter(|preset| category_for_value(&preset.value) == slot)
                {
                    ui.selectable_value(&mut chosen, Choice::User(preset.id), &preset.name);
                }
            });
        if chosen != self.selected[slot] {
            self.selected[slot] = chosen;
            apply = Some(self.selected_value(slot).clone());
        }
        ui.menu_button(text::PRESET_ACTIONS, |ui| {
            if ui.button(text::SAVE_PRESET_COPY).clicked() {
                self.save_copy(slot, current());
                ui.close();
            }
            if ui.button(text::DUPLICATE_PRESET).clicked() {
                let copy = self.selected_value(slot).clone();
                self.save_copy(slot, copy.clone());
                apply = Some(copy);
                ui.close();
            }
            if ui.button(text::RESTORE_PRESET).clicked() {
                apply = Some(self.selected_value(slot).clone());
                ui.close();
            }
            if let Choice::User(id) = self.selected[slot] {
                if ui.button(text::SAVE_PRESET).clicked() {
                    self.overwrite(slot, current());
                    ui.close();
                }
                if ui.button(text::RENAME_PRESET).clicked() {
                    self.rename = Some((id, self.selected_name(slot).to_owned()));
                }
                if let Some((target, name)) = &mut self.rename
                    && *target == id
                {
                    ui.text_edit_singleline(name);
                    let rename = name.trim().chars().take(64).collect::<String>();
                    if ui
                        .add_enabled(!rename.is_empty(), Button::new(text::APPLY_NAME))
                        .clicked()
                    {
                        if let Some(preset) = self.user.iter_mut().find(|preset| preset.id == id) {
                            preset.name = rename;
                            self.dirty = true;
                        }
                        self.rename = None;
                        ui.close();
                    }
                }
            }
        });
        apply
    }
}

fn category(kind: Option<SynthKind>) -> usize {
    kind.map_or(0, |kind| kind as usize + 1)
}

fn category_for_value(value: &PresetValue) -> usize {
    category(match value {
        PresetValue::Kit(_) => None,
        PresetValue::Synth { kind, .. } => Some(*kind),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Storage(std::collections::HashMap<String, String>);

    impl eframe::Storage for Storage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_owned(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn saved_presets_reload_with_identity_name_and_parameters() {
        let mut presets = Presets::default();
        let mut patch = presets.initial(SynthKind::Bass);
        patch.set(soundedithor_instruments::SynthParam::Glide, 234.0);
        let value = PresetValue::Synth {
            kind: SynthKind::Bass,
            patch,
        };
        presets.save_copy(1, value.clone());
        presets.user[0].name = "My glide".to_owned();
        let id = presets.user[0].id;
        presets.save_copy(1, presets.selected_value(1).clone());
        assert_ne!(presets.user[1].id, id);
        let mut storage = Storage::default();
        presets.save(&mut storage);
        let reopened = Presets::load(Some(&storage));
        assert_eq!(reopened.user[0].name, "My glide");
        assert_eq!(reopened.user[0].id, id);
        assert_eq!(reopened.user[0].value, value);
        assert_ne!(reopened.selected_value(1), &value);
    }
}
