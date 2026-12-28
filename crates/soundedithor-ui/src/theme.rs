use eframe::egui::{
    Color32, Context, CornerRadius, FontId, Stroke, Style, TextStyle, Visuals, vec2,
};

pub const BACKGROUND: Color32 = Color32::from_rgb(0x18, 0x18, 0x1a);
pub const SURFACE: Color32 = Color32::from_rgb(0x20, 0x20, 0x23);
pub const ELEVATED: Color32 = Color32::from_rgb(0x26, 0x26, 0x2b);
pub const CONTROL: Color32 = Color32::from_rgb(0x29, 0x29, 0x2d);
pub const BORDER: Color32 = Color32::from_rgb(0x34, 0x34, 0x38);
pub const GRID: Color32 = Color32::from_rgb(0x28, 0x28, 0x2d);
pub const TEXT: Color32 = Color32::from_rgb(0xe4, 0xe4, 0xe7);
pub const SECONDARY: Color32 = Color32::from_rgb(0xa0, 0xa0, 0xab);
pub const ACTIVE: Color32 = Color32::from_rgb(0xda, 0xda, 0xdd);
pub const ACCENT: Color32 = Color32::from_rgb(0xa7, 0x8b, 0xce);
pub const ACCENT_MUTED: Color32 = Color32::from_rgb(0x51, 0x44, 0x5f);
pub const METER_NORMAL: Color32 = Color32::from_rgb(0x69, 0xc5, 0x8a);
pub const METER_WARNING: Color32 = Color32::from_rgb(0xd5, 0xb6, 0x5d);
pub const METER_CLIPPING: Color32 = Color32::from_rgb(0xe4, 0x5c, 0x5c);
pub const TRACK_COLORS: [Color32; 5] = [
    Color32::from_rgb(0x85, 0x69, 0xa4),
    Color32::from_rgb(0x58, 0x79, 0x94),
    Color32::from_rgb(0x45, 0x87, 0x8a),
    Color32::from_rgb(0x8c, 0x83, 0xa7),
    Color32::from_rgb(0x68, 0x77, 0x82),
];

pub fn track_color(index: usize) -> Color32 {
    TRACK_COLORS.get(index).copied().unwrap_or(ACCENT)
}

pub const TIGHT: f32 = 4.0;
pub const GAP: f32 = 8.0;
pub const PAD: f32 = 12.0;
pub const BAR_HEIGHT: f32 = 48.0;
pub const TRANSPORT_HEIGHT: f32 = 42.0;
pub const HEADER_HEIGHT: f32 = 34.0;
pub const CORNER: u8 = 4;
pub const SMALL_TEXT: f32 = 12.0;
pub const CONTROL_TEXT: f32 = 13.0;
pub const HEADING: f32 = 15.0;
pub const LINE: f32 = 1.0;

pub fn apply(ctx: &Context) {
    let mut visuals = Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = SURFACE;
    visuals.extreme_bg_color = BACKGROUND;
    visuals.faint_bg_color = GRID;
    visuals.window_stroke = Stroke::new(LINE, BORDER);
    visuals.window_corner_radius = CornerRadius::same(CORNER);
    visuals.menu_corner_radius = CornerRadius::same(CORNER);
    visuals.window_shadow = Default::default();
    visuals.popup_shadow = Default::default();
    visuals.selection.bg_fill = ACCENT_MUTED;
    visuals.selection.stroke = Stroke::new(LINE, ACCENT);

    let normal_stroke = Stroke::new(LINE, BORDER);
    let text_stroke = Stroke::new(LINE, TEXT);
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_stroke = normal_stroke;
    widgets.noninteractive.fg_stroke.color = SECONDARY;
    widgets.inactive.bg_fill = CONTROL;
    widgets.inactive.weak_bg_fill = CONTROL;
    widgets.inactive.bg_stroke = normal_stroke;
    widgets.inactive.fg_stroke = text_stroke;
    widgets.hovered.bg_fill = ELEVATED;
    widgets.hovered.weak_bg_fill = ELEVATED;
    widgets.hovered.bg_stroke = Stroke::new(LINE, SECONDARY);
    widgets.hovered.fg_stroke = text_stroke;
    widgets.active.bg_fill = ACCENT_MUTED;
    widgets.active.weak_bg_fill = ACCENT_MUTED;
    widgets.active.bg_stroke = Stroke::new(LINE, ACCENT);
    widgets.active.fg_stroke = Stroke::new(LINE, ACTIVE);
    widgets.open = widgets.active;
    for widget in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(CORNER);
        widget.expansion = 0.0;
    }

    let mut style = Style {
        visuals,
        animation_time: 0.12,
        ..Default::default()
    };
    style.spacing.item_spacing = vec2(GAP, GAP);
    style.spacing.button_padding = vec2(GAP, TIGHT);
    style.spacing.interact_size.y = 26.0;
    style.text_styles.extend([
        (TextStyle::Small, FontId::proportional(SMALL_TEXT)),
        (TextStyle::Body, FontId::proportional(CONTROL_TEXT)),
        (TextStyle::Button, FontId::proportional(CONTROL_TEXT)),
        (TextStyle::Heading, FontId::proportional(HEADING)),
        (TextStyle::Monospace, FontId::monospace(SMALL_TEXT)),
    ]);
    ctx.set_theme(eframe::egui::Theme::Dark);
    ctx.options_mut(|options| options.zoom_with_keyboard = false);
    ctx.set_global_style(style);
}
