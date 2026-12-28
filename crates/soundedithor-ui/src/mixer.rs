use eframe::egui::{
    self, Align, Align2, Button, Color32, DragValue, FontId, Frame, Layout, Rect, RichText,
    ScrollArea, Sense, Slider, Stroke, Ui, pos2, vec2,
};
use soundedithor_audio::{Meter, PlaybackMode, Snapshot, TrackMix, TrackMixes};
use soundedithor_sequencer::{
    Arrangement, Instrument, MAX_FADER_DB, MIN_FADER_DB, MixSettings, Track, TrackId,
};

use crate::{text, theme};

const CHANNEL_WIDTH: f32 = 108.0;
const CHANNEL_PAD: i8 = 7;
const STRIP_WIDTH: f32 = CHANNEL_WIDTH + CHANNEL_PAD as f32 * 2.0;
const CLIP_HOLD_SECONDS: f64 = 1.25;
const UNITY_POSITION: f32 = 0.78;

pub(crate) fn track_mix(arrangement: &Arrangement) -> TrackMixes {
    let mut result = [None; soundedithor_sequencer::SUPPORTED_TRACKS];
    for (entry, track) in result.iter_mut().zip(arrangement.tracks()) {
        *entry = Some(TrackMix {
            id: track.id,
            settings: track.mix,
        });
    }
    // The control table has the same order after a purely visual track reorder.
    let count = arrangement.tracks().len();
    result[..count].sort_unstable_by_key(|entry| entry.map_or(0, |channel| channel.id.0));
    result
}

#[derive(Default)]
pub struct MixerPanel {
    clip_hold: Vec<(TrackId, f64)>,
    master_hold: f64,
}

impl MixerPanel {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        arrangement: &mut Arrangement,
        snapshot: Snapshot,
        master: &mut MixSettings,
    ) {
        if snapshot.mode == PlaybackMode::Pattern && !arrangement.tracks().is_empty() {
            ui.label(
                RichText::new(text::MIXER_PATTERN_HINT)
                    .color(theme::SECONDARY)
                    .size(theme::SMALL_TEXT),
            );
        }
        let now = ui.input(|input| input.time);
        self.hold_clips(now, arrangement, &snapshot);
        let fader_height = (ui.available_height() - 144.0).clamp(52.0, 250.0);
        let mut changes = Vec::new();
        ScrollArea::vertical()
            .id_salt("mixer-height")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let track_width =
                        (ui.available_width() - STRIP_WIDTH - 2.0 * theme::GAP).max(0.0);
                    ui.allocate_ui_with_layout(
                        vec2(track_width, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(track_width);
                            if arrangement.tracks().is_empty() {
                                ui.label(RichText::new(text::MIXER_EMPTY).color(theme::SECONDARY));
                            } else {
                                ScrollArea::horizontal()
                                    .id_salt("mixer-tracks")
                                    .show(ui, |ui| {
                                        ui.horizontal_top(|ui| {
                                            for track in arrangement.tracks() {
                                                let mut mix = track.mix;
                                                let strip = self.track_strip(track, &snapshot);
                                                ui.push_id(("track-mix", track.id.0), |ui| {
                                                    strip.show(ui, &mut mix, fader_height)
                                                });
                                                if mix != track.mix {
                                                    changes.push((track.id, mix));
                                                }
                                            }
                                        });
                                    });
                            }
                        },
                    );
                    ui.push_id("master-channel", |ui| {
                        Strip {
                            name: text::MASTER,
                            color: theme::ACCENT,
                            meter: snapshot.master_meter(),
                            clip: self.master_hold > now,
                            is_master: true,
                        }
                        .show(ui, master, fader_height);
                    });
                });
            });
        for (id, mix) in changes {
            arrangement.set_mix(id, mix);
        }
    }

    fn track_strip<'a>(&self, track: &'a Track, snapshot: &Snapshot) -> Strip<'a> {
        let name = if track.title.trim().is_empty() {
            match track.instrument {
                Instrument::Drums => text::KINETIK_DRUMS,
                Instrument::Synth(kind) => kind.name(),
            }
        } else {
            &track.title
        };
        let meter = snapshot
            .track_meters
            .iter()
            .flatten()
            .find(|reading| reading.id == track.id)
            .map_or_else(Meter::default, |reading| reading.meter);
        Strip {
            name,
            meter,
            color: theme::track_color(track.color),
            clip: self.clip_hold.iter().any(|(id, _)| *id == track.id),
            is_master: false,
        }
    }

    fn hold_clips(&mut self, now: f64, arrangement: &Arrangement, snapshot: &Snapshot) {
        self.clip_hold
            .retain(|(id, until)| *until > now && arrangement.track(*id).is_some());
        if snapshot.clipping {
            self.master_hold = now + CLIP_HOLD_SECONDS;
        }
        for track in snapshot
            .track_meters
            .iter()
            .flatten()
            .filter(|track| track.meter.clipping)
        {
            if arrangement.track(track.id).is_some() {
                if let Some((_, until)) = self.clip_hold.iter_mut().find(|(id, _)| *id == track.id)
                {
                    *until = now + CLIP_HOLD_SECONDS;
                } else {
                    self.clip_hold.push((track.id, now + CLIP_HOLD_SECONDS));
                }
            }
        }
    }
}

struct Strip<'a> {
    name: &'a str,
    color: Color32,
    meter: Meter,
    clip: bool,
    is_master: bool,
}

impl Strip<'_> {
    fn show(&self, ui: &mut Ui, mix: &mut MixSettings, fader_height: f32) {
        Frame::new()
            .fill(theme::ELEVATED)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(theme::CORNER)
            .inner_margin(CHANNEL_PAD)
            .show(ui, |ui| {
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    self.controls(ui, mix, fader_height)
                });
            });
    }

    fn controls(&self, ui: &mut Ui, mix: &mut MixSettings, fader_height: f32) {
        ui.set_width(CHANNEL_WIDTH);
        ui.spacing_mut().item_spacing.y = theme::TIGHT;
        ui.spacing_mut().interact_size.y = 20.0;
        let name = ui
            .add(egui::Label::new(RichText::new(self.name).strong()).truncate())
            .on_hover_text(self.name);
        ui.painter().hline(
            name.rect.left()..=(name.rect.left() + CHANNEL_WIDTH),
            name.rect.bottom() + 1.0,
            Stroke::new(1.5, self.color),
        );
        ui.horizontal(|ui| {
            let pan_label = ui.label(text::CHANNEL_PAN).id;
            let mut percent = (mix.pan * 100.0).round() as i32;
            if ui
                .add(DragValue::new(&mut percent).range(-100..=100).suffix("%"))
                .labelled_by(pan_label)
                .changed()
            {
                mix.pan = percent as f32 * 0.01;
            }
        });
        ui.horizontal(|ui| {
            let mute_hint = if self.is_master {
                text::MASTER_MUTE
            } else {
                text::MUTE
            };
            if ui
                .add(Button::selectable(mix.mute, text::MUTE_SHORT))
                .on_hover_text(mute_hint)
                .clicked()
            {
                mix.mute = !mix.mute;
            }
            if !self.is_master
                && ui
                    .add(Button::selectable(mix.solo, text::SOLO_SHORT))
                    .on_hover_text(text::SOLO)
                    .clicked()
            {
                mix.solo = !mix.solo;
            }
            let color = if self.clip {
                theme::METER_CLIPPING
            } else {
                theme::SECONDARY
            };
            ui.label(
                RichText::new(text::CHANNEL_CLIP)
                    .color(color)
                    .size(theme::SMALL_TEXT),
            )
            .on_hover_text(text::CHANNEL_CLIP_HINT);
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = fader_height;
            let fader = Slider::from_get_set(0.0..=1.0, |value| {
                if let Some(position) = value {
                    mix.gain_db = (db_at(position as f32) * 10.0).round() * 0.1;
                }
                f64::from(fader_at(mix.gain_db))
            })
            .vertical()
            .show_value(false)
            .handle_shape(egui::style::HandleShape::Rect { aspect_ratio: 0.52 });
            ui.add(fader).on_hover_text(text::CHANNEL_FADER);
            meter_pair(ui, self.meter, self.clip, fader_height);
        });
        ui.add(
            DragValue::new(&mut mix.gain_db)
                .range(MIN_FADER_DB..=MAX_FADER_DB)
                .speed(0.1)
                .fixed_decimals(1)
                .suffix(" dB")
                .custom_formatter(|value, _| {
                    if value <= f64::from(MIN_FADER_DB) {
                        "−∞".to_owned()
                    } else if value.abs() < 0.05 {
                        "0.0".to_owned()
                    } else {
                        format!("{value:.1}")
                    }
                }),
        )
        .on_hover_text(text::CHANNEL_FADER);
    }
}

fn db_at(position: f32) -> f32 {
    if position <= UNITY_POSITION {
        MIN_FADER_DB * (1.0 - (position / UNITY_POSITION).sqrt())
    } else {
        MAX_FADER_DB * (position - UNITY_POSITION) / (1.0 - UNITY_POSITION)
    }
}

fn fader_at(db: f32) -> f32 {
    if db <= 0.0 {
        (1.0 - db / MIN_FADER_DB).powi(2) * UNITY_POSITION
    } else {
        UNITY_POSITION + db / MAX_FADER_DB * (1.0 - UNITY_POSITION)
    }
}

fn meter_pair(ui: &mut Ui, meter: Meter, clip: bool, height: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(55.0, height), Sense::hover());
    let painter = ui.painter();
    let mut lanes = rect.shrink2(vec2(1.0, 2.0));
    lanes.max.y = rect.bottom() - 12.0;
    let lane_width = 7.0;
    let base = lanes.bottom();
    let y = |level| base - meter_fraction(level) * lanes.height();
    for (channel, label) in ["L", "R"].into_iter().enumerate() {
        let left = lanes.left() + channel as f32 * (lane_width + 3.0);
        let lane = Rect::from_min_size(pos2(left, lanes.top()), vec2(lane_width, lanes.height()));
        painter.rect_filled(lane, 2, theme::BACKGROUND);
        if meter.peak[channel] > 0.0 {
            let color = if clip {
                theme::METER_CLIPPING
            } else if meter.peak[channel] >= 0.5 {
                theme::METER_WARNING
            } else {
                theme::METER_NORMAL
            };
            let level = Rect::from_min_max(pos2(left, y(meter.rms[channel])), lane.right_bottom());
            painter.rect_filled(level, 1, color.gamma_multiply(0.67));
            painter.hline(
                lane.x_range(),
                y(meter.peak[channel]),
                Stroke::new(1.0, color),
            );
        }
        painter.text(
            pos2(lane.center().x, base + 1.0),
            Align2::CENTER_TOP,
            label,
            FontId::monospace(9.0),
            theme::SECONDARY,
        );
    }
    for (level, db) in [(1.0, "0"), (0.1, "−20"), (0.01, "−40")] {
        let y = y(level).max(lanes.top() + 4.0);
        painter.text(
            pos2(lanes.left() + 25.0, y),
            Align2::LEFT_CENTER,
            db,
            FontId::monospace(9.0),
            theme::SECONDARY,
        );
    }
    response.on_hover_text(meter_tooltip(text::CHANNEL_METER, meter));
}

pub(crate) fn meter_tooltip(label: &str, meter: Meter) -> String {
    let db = |value: f32| {
        if value > 0.0 {
            format!("{:.1}", 20.0 * value.log10())
        } else {
            "−∞".to_owned()
        }
    };
    format!(
        "{label} (dBFS)\nL  Peak {} · RMS {}\nR  Peak {} · RMS {}",
        db(meter.peak[0]),
        db(meter.rms[0]),
        db(meter.peak[1]),
        db(meter.rms[1])
    )
}

pub(crate) fn meter_fraction(amplitude: f32) -> f32 {
    ((20.0 * amplitude.log10() + 60.0) / 60.0).clamp(0.0, 1.0)
}
