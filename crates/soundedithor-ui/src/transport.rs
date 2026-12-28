use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{
    self, Align, Button, Key, Modifiers, Rect, RichText, Stroke, Ui, UiBuilder, pos2, vec2,
};
use soundedithor_audio::{
    AudioOutput, Controls, MAX_BPM, MIN_BPM, OutputSettings, OutputStatus, PlaybackMode, Snapshot,
    TrackMixes, Transport, fader_db, fader_gain,
};
use soundedithor_instruments::{DrumHit, SynthEvent, SynthKind, SynthPatch};
use soundedithor_sequencer::{MixSettings, PatternPlayback, PianoPlayback, SongPlayback};

use crate::{
    mixer::{meter_fraction, meter_tooltip},
    text, theme,
};

pub struct TransportPanel {
    output: AudioOutput,
    settings: OutputSettings,
    controls: Controls,
    notice: Option<&'static str>,
    test_tone: bool,
}

impl TransportPanel {
    pub fn new() -> Self {
        let settings = OutputSettings::default();
        Self {
            output: AudioOutput::new(settings),
            settings,
            controls: Controls::default(),
            notice: None,
            test_tone: false,
        }
    }

    pub fn preview_drum(&mut self, hit: DrumHit) -> bool {
        self.output.preview_drum(hit)
    }

    pub fn synth_event(&mut self, event: SynthEvent) -> bool {
        self.output.synth_event(event)
    }

    pub fn audition(&mut self, kind: SynthKind, patch: SynthPatch, note: u8, velocity: u8) {
        if self.output.audition(kind, patch, note, velocity) {
            self.notice = None;
        } else {
            self.notice = Some(text::DRUM_BUSY);
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.output.snapshot()
    }

    pub fn test_tone_enabled(&self) -> bool {
        self.test_tone
    }

    pub fn master_mix(&self) -> MixSettings {
        MixSettings {
            gain_db: fader_db(self.controls.gain),
            pan: self.controls.master_pan,
            mute: self.controls.master_mute,
            solo: false,
        }
    }

    pub fn set_master_mix(&mut self, mix: MixSettings) {
        let mix = mix.bounded();
        self.controls.gain = fader_gain(mix.gain_db);
        self.controls.master_pan = mix.pan;
        self.controls.master_mute = mix.mute;
        self.publish_controls();
    }

    pub fn seek_song(&mut self, tick: u32) {
        if !self.test_tone && self.controls.mode == PlaybackMode::Song {
            self.notice = (!self.output.seek(tick)).then_some(text::TRANSPORT_BUSY);
        }
    }

    pub fn show(
        &mut self,
        parent: &mut Ui,
        rect: Rect,
        pattern: Option<PatternPlayback>,
        piano: Option<&PianoPlayback>,
        song: &Arc<SongPlayback>,
        mix: TrackMixes,
    ) {
        self.output.update();
        self.output
            .set_pattern(if self.test_tone { None } else { pattern });
        self.output
            .set_piano(if self.test_tone { None } else { piano });
        self.output.set_song(song);
        self.output.set_mix(mix);
        let snapshot = self.output.snapshot();
        let ready = matches!(self.output.status(), OutputStatus::Ready(_));
        let playing = snapshot.state == Transport::Playing;
        let timing = ready && (playing || snapshot.peak.iter().any(|peak| *peak > 0.0));
        parent.ctx().request_repaint_after(if timing {
            Duration::from_millis(33)
        } else {
            Duration::from_millis(180)
        });

        if ready
            && !parent.ctx().egui_wants_keyboard_input()
            && !egui::Popup::is_any_open(parent.ctx())
            && take_space(parent)
        {
            self.command(if playing {
                Transport::Paused
            } else {
                Transport::Playing
            });
            parent
                .ctx()
                .request_repaint_after(Duration::from_millis(33));
        }
        let painter = parent.painter();
        painter.rect_filled(rect, 0, theme::SURFACE);
        painter.hline(
            rect.x_range(),
            rect.bottom(),
            Stroke::new(theme::LINE, theme::BORDER),
        );
        let compact = rect.width() < 800.0;
        let details = rect.width() >= 990.0;
        let inset = rect.shrink2(vec2(theme::PAD, theme::TIGHT));
        let mut left = parent.new_child(
            UiBuilder::new()
                .id_salt("transport")
                .max_rect(inset)
                .layout(egui::Layout::left_to_right(Align::Center)),
        );
        left.spacing_mut().item_spacing.x = theme::TIGHT;
        left.add_enabled_ui(ready, |ui| {
            let (label, hint, action) = if playing {
                (text::PAUSE, text::PAUSE_HINT, Transport::Paused)
            } else {
                (
                    text::PLAY,
                    if self.test_tone {
                        text::PLAY_HINT
                    } else if self.controls.mode == PlaybackMode::Song {
                        text::PLAY_SONG_HINT
                    } else {
                        text::PLAY_PATTERN_HINT
                    },
                    Transport::Playing,
                )
            };
            if ui
                .add(
                    Button::new(label)
                        .min_size(vec2(51.0, 0.0))
                        .selected(playing),
                )
                .on_hover_text(hint)
                .clicked()
            {
                self.command(action);
                ui.ctx().request_repaint_after(Duration::from_millis(33));
            }
            if ui
                .button(text::STOP)
                .on_hover_text(text::STOP_HINT)
                .clicked()
            {
                self.command(Transport::Stopped);
                ui.ctx().request_repaint_after(Duration::from_millis(33));
            }
        });
        left.separator();
        left.add_enabled_ui(!self.test_tone, |ui| {
            egui::ComboBox::from_id_salt("playback-mode")
                .width(48.0)
                .selected_text(match self.controls.mode {
                    PlaybackMode::Pattern => text::PATTERN,
                    PlaybackMode::Song => text::SONG,
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.controls.mode,
                        PlaybackMode::Pattern,
                        text::PATTERN,
                    );
                    ui.selectable_value(&mut self.controls.mode, PlaybackMode::Song, text::SONG);
                });
        });
        if left
            .add(Button::new(text::LOOP).selected(self.controls.looping))
            .on_hover_text(
                if !self.test_tone && self.controls.mode == PlaybackMode::Song {
                    text::SONG_LOOP_HINT
                } else {
                    text::LOOP_HINT
                },
            )
            .clicked()
        {
            self.controls.looping = !self.controls.looping;
        }
        if left
            .add(Button::new(text::CLICK).selected(self.controls.metronome))
            .on_hover_text(text::CLICK_HINT)
            .clicked()
        {
            self.controls.metronome = !self.controls.metronome;
        }
        left.add(
            egui::DragValue::new(&mut self.controls.bpm)
                .range(MIN_BPM..=MAX_BPM)
                .suffix(text::BPM),
        );
        if details {
            left.label(RichText::new("4/4").monospace().color(theme::SECONDARY));
        }
        if rect.width() >= 580.0 {
            left.separator();
            clock(&mut left, snapshot, compact);
        }

        let mut right = parent.new_child(
            UiBuilder::new()
                .id_salt("master-output")
                .max_rect(inset)
                .layout(egui::Layout::right_to_left(Align::Center)),
        );
        right.spacing_mut().item_spacing.x = theme::TIGHT;
        let audio_label =
            if matches!(self.output.status(), OutputStatus::Unavailable(_)) && !compact {
                text::AUDIO_OFFLINE
            } else {
                text::AUDIO
            };
        let audio_menu =
            right.menu_button(audio_label, |ui| self.output_menu(ui, compact, snapshot));
        if let Some(notice) = self.notice {
            audio_menu.response.on_hover_text(notice);
        }
        if !compact {
            master_controls(&mut right, &mut self.controls);
        }
        meter(&mut right, snapshot, if compact { 35.0 } else { 68.0 });
        if details {
            right
                .label(
                    RichText::new(format!("{} {:.1}%", text::LOAD, snapshot.load * 100.0))
                        .monospace(),
                )
                .on_hover_text(text::LOAD_HINT);
        }
        self.publish_controls();
    }

    fn publish_controls(&self) {
        let controls = if self.test_tone {
            Controls {
                mode: PlaybackMode::Pattern,
                ..self.controls
            }
        } else {
            self.controls
        };
        self.output.set_controls(controls);
    }

    fn command(&mut self, state: Transport) {
        self.notice = (!self.output.transport(state)).then_some(text::TRANSPORT_BUSY);
    }

    fn output_menu(&mut self, ui: &mut Ui, compact: bool, snapshot: Snapshot) {
        match self.output.status() {
            OutputStatus::Starting => {
                ui.label(text::OPENING_AUDIO);
            }
            OutputStatus::Unavailable(error) => {
                ui.colored_label(theme::METER_CLIPPING, error);
            }
            OutputStatus::Ready(info) => {
                ui.label(RichText::new(&info.device).strong());
                ui.label(format!(
                    "{} Hz  ·  {} ch  ·  {}",
                    info.sample_rate, info.channels, info.sample_format
                ));
                if let Some(frames) = info.fixed_buffer {
                    ui.label(format!("{}: {frames}", text::FIXED_BUFFER));
                }
                if let Some(frames) = info.device_buffer {
                    ui.label(format!("{}: {frames}", text::DEVICE_BUFFER));
                }
                if self
                    .settings
                    .sample_rate
                    .is_some_and(|rate| rate != info.sample_rate)
                {
                    ui.label(text::RATE_FALLBACK);
                }
                if self.settings.buffer_frames.is_some()
                    && self.settings.buffer_frames != info.fixed_buffer
                {
                    ui.label(text::BUFFER_FALLBACK);
                }
                ui.label(format!("{}: {}", text::REPORTED_XRUNS, snapshot.xruns));
                ui.label(format!("{}: {:.1}%", text::LOAD, snapshot.load * 100.0))
                    .on_hover_text(text::LOAD_HINT);
            }
        }
        if let Some(notice) = self.notice {
            ui.label(notice);
        }
        if compact {
            ui.horizontal(|ui| master_controls(ui, &mut self.controls));
        }
        ui.checkbox(&mut self.test_tone, text::TEST_TONE);
        ui.separator();
        let mut requested = self.settings;
        let can_reconfigure = !matches!(self.output.status(), OutputStatus::Starting);
        let reconnect = ui
            .add_enabled_ui(can_reconfigure, |ui| {
                output_choice(
                    ui,
                    text::SAMPLE_RATE,
                    &mut requested.sample_rate,
                    &[44_100, 48_000],
                    " Hz",
                );
                output_choice(
                    ui,
                    text::BUFFER,
                    &mut requested.buffer_frames,
                    &[128, 256, 512, 1024],
                    "",
                );
                ui.button(text::RECONNECT).clicked()
            })
            .inner;
        if reconnect || requested != self.settings {
            if self.output.reconfigure(requested) {
                self.settings = requested;
                self.notice = None;
            } else {
                self.notice = Some(text::SETTINGS_BUSY);
            }
        }
    }
}

fn take_space(ui: &Ui) -> bool {
    ui.input_mut(|input| {
        let mut pressed = false;
        input.events.retain(|event| {
            if let egui::Event::Key {
                key: Key::Space,
                repeat,
                pressed: down,
                modifiers: Modifiers::NONE,
                ..
            } = event
            {
                pressed |= *down && !repeat;
                false
            } else {
                true
            }
        });
        pressed
    })
}

fn output_choice(
    ui: &mut Ui,
    label: &str,
    selection: &mut Option<u32>,
    values: &[u32],
    units: &str,
) {
    let option_label = |value| format!("{value}{units}");
    let current = selection.map_or_else(|| text::DEVICE_DEFAULT.to_owned(), option_label);
    egui::ComboBox::from_label(label)
        .selected_text(current)
        .show_ui(ui, |ui| {
            ui.selectable_value(selection, None, text::DEVICE_DEFAULT);
            for &value in values {
                ui.selectable_value(selection, Some(value), option_label(value));
            }
        });
}

fn master_controls(ui: &mut Ui, controls: &mut Controls) {
    let mut percent = (controls.gain * 100.0).round() as u16;
    if ui
        .add(
            egui::DragValue::new(&mut percent)
                .range(0..=200)
                .suffix("%"),
        )
        .on_hover_text(text::MASTER)
        .changed()
    {
        controls.gain = f32::from(percent) * 0.01;
    }
    if ui
        .add(Button::selectable(controls.master_mute, text::MASTER))
        .on_hover_text(text::MASTER_MUTE)
        .clicked()
    {
        controls.master_mute = !controls.master_mute;
    }
}

fn clock(ui: &mut Ui, snapshot: Snapshot, compact: bool) {
    let (bar, beat, fraction) = snapshot.musical_position();
    let ms = snapshot.elapsed_millis();
    let elapsed = format!("{}:{:02}.{:03}", ms / 60_000, ms / 1_000 % 60, ms % 1000);
    ui.label(
        RichText::new(format!("{bar:03}.{beat}.{fraction:02}"))
            .monospace()
            .strong(),
    )
    .on_hover_text(format!("{}\n{elapsed}", text::POSITION_HINT));
    if !compact {
        ui.label(RichText::new(elapsed).monospace().color(theme::SECONDARY));
    }
}

fn meter(ui: &mut Ui, snapshot: Snapshot, width: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 16.0), egui::Sense::hover());
    for channel in 0..2 {
        let mut lane = Rect::from_min_size(
            pos2(rect.left(), rect.top() + 2.0 + channel as f32 * 7.0),
            vec2(width, 4.0),
        );
        ui.painter().rect_filled(lane, 1, theme::BACKGROUND);
        if snapshot.peak[channel] > 0.0 {
            let peak_x = lane.left() + meter_fraction(snapshot.peak[channel]) * width;
            lane.max.x = lane.left() + meter_fraction(snapshot.rms[channel]) * width;
            let color = if snapshot.clipping {
                theme::METER_CLIPPING
            } else if snapshot.peak[channel] >= 0.5 {
                theme::METER_WARNING
            } else {
                theme::METER_NORMAL
            };
            ui.painter()
                .rect_filled(lane, 1, color.gamma_multiply(0.67));
            ui.painter()
                .vline(peak_x, lane.y_range(), Stroke::new(1.0, color));
        }
    }
    response.on_hover_text(meter_tooltip(text::METER, snapshot.master_meter()));
}
