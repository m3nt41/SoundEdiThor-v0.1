use eframe::egui::{
    self, Align, Align2, Color32, FontId, Id, Key, Painter, Pos2, Rect, RichText, Sense, Shape,
    Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2,
};

use crate::{layout::DockRect, text, theme};

#[derive(Clone, Copy)]
pub enum PanelIcon {
    Browser,
    Arrangement,
    Editor,
    Inspector,
}

impl PanelIcon {
    fn paint(self, painter: &Painter, center: Pos2, color: Color32) {
        let area = Rect::from_center_size(center, vec2(16.0, 14.0));
        let stroke = Stroke::new(1.25, color);
        painter.rect_stroke(area, 2, stroke, StrokeKind::Inside);
        match self {
            Self::Browser => {
                painter.vline(area.left() + 5.0, area.y_range(), stroke);
            }
            Self::Inspector => {
                painter.vline(area.right() - 5.0, area.y_range(), stroke);
            }
            Self::Editor => {
                painter.hline(area.x_range(), area.bottom() - 5.0, stroke);
            }
            Self::Arrangement => {
                painter.hline(area.x_range(), area.top() + 4.0, stroke);
                painter.line_segment(
                    [
                        pos2(area.left() + 5.0, area.top() + 4.0),
                        pos2(area.left() + 5.0, area.bottom()),
                    ],
                    stroke,
                );
            }
        }
    }
}

pub fn wordmark(ui: &mut Ui, rect: Rect, version: &str) {
    let painter = ui.painter();
    let baseline = rect.center().y;
    let prefix = painter.layout_no_wrap("SoundEdi".into(), FontId::proportional(21.0), theme::TEXT);
    let suffix = painter.layout_no_wrap("hor".into(), FontId::proportional(21.0), theme::TEXT);
    let mut x = rect.left() + theme::PAD;
    let y = baseline - prefix.size().y / 2.0;
    let prefix_width = prefix.size().x;
    let suffix_width = suffix.size().x;
    painter.galley(pos2(x, y), prefix, theme::TEXT);
    x += prefix_width + 0.5;
    let y = baseline - 7.0;
    painter.add(Shape::convex_polygon(
        vec![
            pos2(x, y),
            pos2(x + 12.0, y),
            pos2(x + 11.0, y + 2.6),
            pos2(x, y + 2.6),
        ],
        theme::ACCENT,
        Stroke::NONE,
    ));
    painter.add(Shape::convex_polygon(
        vec![
            pos2(x + 4.5, y + 1.5),
            pos2(x + 8.0, y + 1.5),
            pos2(x + 3.6, y + 15.0),
        ],
        theme::ACCENT,
        Stroke::NONE,
    ));
    x += 12.0;
    painter.galley(
        pos2(x, baseline - suffix.size().y / 2.0),
        suffix,
        theme::TEXT,
    );
    painter.text(
        pos2(x + suffix_width + theme::PAD, baseline + 1.0),
        Align2::LEFT_CENTER,
        version,
        FontId::monospace(theme::SMALL_TEXT),
        theme::SECONDARY,
    );
}

pub fn panel(
    ui: &mut Ui,
    rect: Rect,
    title: &'static str,
    icon: PanelIcon,
    accent: bool,
    action: impl FnOnce(&mut Ui),
) -> Rect {
    let painter = ui.painter();
    painter.rect_filled(rect, theme::CORNER, theme::SURFACE);
    let mut header = rect;
    header.max.y = header.min.y + theme::HEADER_HEIGHT;
    painter.rect_filled(
        header.shrink(theme::LINE),
        egui::CornerRadius {
            nw: theme::CORNER - 1,
            ne: theme::CORNER - 1,
            ..Default::default()
        },
        theme::ELEVATED,
    );
    painter.hline(
        rect.x_range(),
        header.bottom(),
        Stroke::new(theme::LINE, theme::BORDER),
    );
    painter.rect_stroke(
        rect,
        theme::CORNER,
        Stroke::new(theme::LINE, theme::BORDER),
        StrokeKind::Inside,
    );
    if accent {
        painter.hline(
            (rect.left() + theme::PAD)..=(rect.left() + 140.0),
            header.bottom(),
            Stroke::new(theme::LINE, theme::ACCENT),
        );
    }

    let mut header_ui = ui.new_child(
        UiBuilder::new()
            .id_salt(title)
            .max_rect(header.shrink2(vec2(theme::PAD, theme::TIGHT)))
            .layout(egui::Layout::left_to_right(Align::Center)),
    );
    header_ui.set_clip_rect(header_ui.clip_rect().intersect(header));
    let (icon_rect, _) = header_ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
    icon.paint(
        header_ui.painter(),
        icon_rect.center(),
        if accent {
            theme::ACCENT
        } else {
            theme::SECONDARY
        },
    );
    header_ui.label(RichText::new(title).strong());
    header_ui.with_layout(egui::Layout::right_to_left(Align::Center), action);
    Rect::from_min_max(
        pos2(rect.left() + theme::LINE, header.bottom() + theme::LINE),
        rect.max - vec2(theme::LINE, theme::LINE),
    )
}

pub fn empty(ui: &mut Ui, rect: Rect, icon: PanelIcon, message: &str) {
    let mut body = ui.new_child(UiBuilder::new().max_rect(rect.shrink(theme::GAP)));
    body.set_clip_rect(body.clip_rect().intersect(rect));
    body.with_layout(egui::Layout::top_down(Align::Center), |ui| {
        let show_icon = rect.height() >= 76.0;
        let vertical_offset = if show_icon { 32.0 } else { 14.0 };
        ui.add_space((rect.height() * 0.5 - vertical_offset).max(0.0));
        if show_icon {
            let (icon_rect, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
            ui.painter()
                .rect_filled(icon_rect, theme::CORNER, theme::ELEVATED);
            ui.painter().rect_stroke(
                icon_rect,
                theme::CORNER,
                Stroke::new(theme::LINE, theme::BORDER),
                StrokeKind::Inside,
            );
            icon.paint(ui.painter(), icon_rect.center(), theme::SECONDARY);
        }
        ui.label(
            RichText::new(message)
                .size(theme::SMALL_TEXT)
                .color(theme::SECONDARY),
        );
    });
}

pub fn divider(
    ui: &mut Ui,
    dock: DockRect,
    label: &'static str,
    horizontal: bool,
    value: &mut f32,
) {
    let response = ui.interact(dock.divider, Id::unique(label), Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Splitter, true, label));
    if response.clicked() {
        response.request_focus();
    }
    let axis_delta = |delta: egui::Vec2| if horizontal { delta.y } else { delta.x };
    let (decrease, increase, cursor) = if horizontal {
        (
            Key::ArrowUp,
            Key::ArrowDown,
            egui::CursorIcon::ResizeVertical,
        )
    } else {
        (
            Key::ArrowLeft,
            Key::ArrowRight,
            egui::CursorIcon::ResizeHorizontal,
        )
    };
    let mut delta = axis_delta(response.drag_delta());
    if response.has_focus() {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    horizontal_arrows: !horizontal,
                    vertical_arrows: horizontal,
                    ..Default::default()
                },
            );
        });
        ui.input_mut(|input| {
            let step = if input.modifiers.shift {
                1.0
            } else {
                theme::GAP
            };
            let decreases = input.count_and_consume_key(input.modifiers, decrease);
            let increases = input.count_and_consume_key(input.modifiers, increase);
            delta += (increases as f32 - decreases as f32) * step;
        });
    }
    if delta != 0.0 {
        let next = (dock.extent + delta * dock.axis_sign).clamp(dock.min, dock.max);
        if next != dock.extent {
            *value = next;
            ui.ctx().request_repaint();
        }
    }

    let stroke = if response.dragged() || response.has_focus() {
        Stroke::new(2.0, theme::ACCENT)
    } else if response.hovered() {
        Stroke::new(2.0, theme::SECONDARY)
    } else {
        Stroke::new(2.0, theme::BORDER)
    };
    let center = dock.divider.center();
    if horizontal {
        ui.painter()
            .hline((center.x - 13.0)..=(center.x + 13.0), center.y, stroke);
    } else {
        ui.painter()
            .vline(center.x, (center.y - 13.0)..=(center.y + 13.0), stroke);
    }
    response
        .on_hover_cursor(cursor)
        .on_hover_text(text::RESIZE_HINT);
}

pub fn arrangement_grid(painter: &Painter, rect: Rect) {
    let painter = painter.with_clip_rect(rect);
    painter.rect_filled(rect, 0, theme::BACKGROUND);
    let grid = Stroke::new(theme::LINE, theme::GRID);
    for x in (36..rect.width() as i32).step_by(36) {
        painter.vline(rect.left() + x as f32, rect.y_range(), grid);
    }
    for y in (28..rect.height() as i32).step_by(28) {
        painter.hline(rect.x_range(), rect.top() + y as f32, grid);
    }
}

pub fn library_relief(painter: &Painter, rect: Rect) {
    // Normalized facets give the bottom of the library a subtle, resolution-independent relief.
    const FACETS: [([(f32, f32); 3], u8); 6] = [
        ([(0.0, 0.84), (0.78, 0.34), (0.36, 1.0)], 28),
        ([(0.78, 0.34), (0.97, 0.08), (0.36, 1.0)], 30),
        ([(0.0, 0.58), (0.26, 0.66), (0.0, 0.84)], 29),
        ([(0.26, 0.66), (0.78, 0.34), (0.0, 0.84)], 27),
        ([(0.36, 1.0), (0.76, 0.71), (1.0, 0.65)], 35),
        ([(0.36, 1.0), (1.0, 0.65), (1.0, 1.0)], 29),
    ];
    let painter = painter.with_clip_rect(rect);
    for (points, value) in FACETS {
        let points = points.map(|(x, y)| {
            pos2(
                rect.left() + rect.width() * x,
                rect.top() + rect.height() * y,
            )
        });
        painter.add(Shape::convex_polygon(
            points.to_vec(),
            Color32::from_rgb(value, value, value + 4),
            Stroke::NONE,
        ));
    }
}
