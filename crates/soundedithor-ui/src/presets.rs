use std::collections::BTreeMap;

use eframe::egui::{self, Button, Ui};
use serde::{Deserialize, Serialize};
use soundedithor_instruments::{FactoryPreset, PresetValue, SynthKind, factory_presets};
use soundedithor_sequencer::TrackId;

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
    track_choices: BTreeMap<(TrackId, usize), Choice>,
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
            track_choices: BTreeMap::new(),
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

    fn value(&self, slot: usize, choice: Choice) -> &PresetValue {
        match choice {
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

    fn name(&self, slot: usize, choice: Choice) -> &str {
        match choice {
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

    fn save_copy(&mut self, name: &str, value: PresetValue) -> Option<Choice> {
        let next = self.next_id.checked_add(1)?;
        let id = self.next_id;
        self.next_id = next;
        let name = format!("{name} {id}");
        self.user.push(UserPreset { id, name, value });
        self.dirty = true;
        Some(Choice::User(id))
    }

    fn choose(&mut self, track: Option<TrackId>, slot: usize, choice: Choice) {
        if let Some(id) = track {
            self.track_choices.insert((id, slot), choice);
        } else {
            self.selected[slot] = choice;
        }
    }

    fn selection(
        &self,
        track: Option<TrackId>,
        slot: usize,
        current: &PresetValue,
    ) -> Option<Choice> {
        let Some(id) = track else {
            return Some(self.selected[slot]);
        };
        self.track_choices
            .get(&(id, slot))
            .copied()
            .or_else(|| {
                self.factory[slot]
                    .iter()
                    .position(|preset| &preset.value == current)
                    .map(Choice::Factory)
            })
            .or_else(|| {
                self.user
                    .iter()
                    .find(|preset| &preset.value == current)
                    .map(|preset| Choice::User(preset.id))
            })
    }

    pub fn clear_track_choices(&mut self, track: TrackId) {
        self.track_choices.retain(|(id, _), _| *id != track);
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        track: Option<TrackId>,
        current: PresetValue,
    ) -> Option<PresetValue> {
        let slot = category_for_value(&current);
        let before = self.selection(track, slot, &current);
        let mut chosen = before;
        let mut apply = None;
        let label = chosen
            .map_or(text::CUSTOM_SOUND, |choice| self.name(slot, choice))
            .to_owned();
        let caption = if chosen.is_some_and(|choice| self.value(slot, choice) != &current) {
            format!("{label} *")
        } else {
            label.clone()
        };
        egui::ComboBox::from_id_salt("instrument-preset")
            .selected_text(caption)
            .width(ui.available_width().min(120.0))
            .truncate()
            .show_ui(ui, |ui| {
                for (index, preset) in self.factory[slot].iter().enumerate() {
                    ui.selectable_value(&mut chosen, Some(Choice::Factory(index)), preset.name);
                }
                for preset in self
                    .user
                    .iter()
                    .filter(|preset| category_for_value(&preset.value) == slot)
                {
                    ui.selectable_value(&mut chosen, Some(Choice::User(preset.id)), &preset.name);
                }
            });
        if chosen != before
            && let Some(choice) = chosen
        {
            self.choose(track, slot, choice);
            apply = Some(self.value(slot, choice).clone());
        }
        ui.menu_button(text::PRESET_ACTIONS, |ui| {
            if ui.button(text::SAVE_PRESET_COPY).clicked() {
                if let Some(choice) = self.save_copy(&label, current.clone()) {
                    self.choose(track, slot, choice);
                }
                ui.close();
            }
            if let Some(choice) = chosen {
                if ui.button(text::DUPLICATE_PRESET).clicked() {
                    let copy = self.value(slot, choice).clone();
                    let name = self.name(slot, choice).to_owned();
                    if let Some(new_choice) = self.save_copy(&name, copy.clone()) {
                        self.choose(track, slot, new_choice);
                        apply = Some(copy);
                    }
                    ui.close();
                }
                if ui.button(text::RESTORE_PRESET).clicked() {
                    apply = Some(self.value(slot, choice).clone());
                    ui.close();
                }
            }
            if let Some(Choice::User(id)) = chosen {
                if ui.button(text::SAVE_PRESET).clicked()
                    && let Some(preset) = self.user.iter_mut().find(|preset| preset.id == id)
                {
                    preset.value = current.clone();
                    self.dirty = true;
                    ui.close();
                }
                if ui.button(text::RENAME_PRESET).clicked() {
                    self.rename = Some((id, self.name(slot, Choice::User(id)).to_owned()));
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
        let choice = presets.save_copy("Bass", value.clone()).unwrap();
        presets.choose(None, 1, choice);
        presets.user[0].name = "My glide".to_owned();
        let id = presets.user[0].id;
        presets.save_copy("Bass", presets.value(1, presets.selected[1]).clone());
        assert_ne!(presets.user[1].id, id);
        let mut storage = Storage::default();
        presets.save(&mut storage);
        let reopened = Presets::load(Some(&storage));
        assert_eq!(reopened.user[0].name, "My glide");
        assert_eq!(reopened.user[0].id, id);
        assert_eq!(reopened.user[0].value, value);
        assert_ne!(reopened.value(1, reopened.selected[1]), &value);
    }
}
