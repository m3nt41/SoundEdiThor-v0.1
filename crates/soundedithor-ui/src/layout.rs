use eframe::egui::{Rect, pos2};
use serde::{Deserialize, Serialize};

use crate::theme;

const KEY: &str = "workspace_layout_v1";
const SIDE_MIN: f32 = 144.0;
const SIDE_MAX: f32 = 420.0;
const EDITOR_MIN: f32 = 116.0;
const EDITOR_MAX: f32 = 580.0;
const CENTER_MIN: f32 = 360.0;
const ARRANGEMENT_MIN: f32 = 190.0;
pub const SCALES: [u16; 5] = [85, 100, 115, 130, 150];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dock {
    Browser,
    Inspector,
    Editor,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutPreferences {
    pub browser_width: f32,
    pub inspector_width: f32,
    pub editor_height: f32,
    pub browser_visible: bool,
    pub inspector_visible: bool,
    pub editor_visible: bool,
    pub editor_focused: bool,
    pub swap_sides: bool,
    pub scale: u16,
}

impl Default for LayoutPreferences {
    fn default() -> Self {
        Self {
            browser_width: 216.0,
            inspector_width: 248.0,
            editor_height: 282.0,
            browser_visible: true,
            inspector_visible: true,
            editor_visible: true,
            editor_focused: false,
            swap_sides: false,
            scale: 100,
        }
    }
}

impl LayoutPreferences {
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        let mut layout: Self = storage
            .and_then(|storage| eframe::get_value(storage, KEY))
            .unwrap_or_default();
        let defaults = Self::default();
        layout.browser_width = sane_size(
            layout.browser_width,
            defaults.browser_width,
            SIDE_MIN,
            SIDE_MAX,
        );
        layout.inspector_width = sane_size(
            layout.inspector_width,
            defaults.inspector_width,
            SIDE_MIN,
            SIDE_MAX,
        );
        layout.editor_height = sane_size(
            layout.editor_height,
            defaults.editor_height,
            EDITOR_MIN,
            EDITOR_MAX,
        );
        if !SCALES.contains(&layout.scale) {
            layout.scale = defaults.scale;
        }
        if !layout.editor_visible {
            layout.editor_focused = false;
        }
        layout
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, KEY, self);
    }

    pub fn toggle(&mut self, dock: Dock) {
        let visible = self.shows(dock);
        self.editor_focused = false;
        match dock {
            Dock::Browser => self.browser_visible = !visible,
            Dock::Inspector => self.inspector_visible = !visible,
            Dock::Editor => self.editor_visible = !visible,
        }
    }

    pub fn shows(&self, dock: Dock) -> bool {
        match dock {
            Dock::Browser => self.browser_visible && !self.editor_focused,
            Dock::Inspector => self.inspector_visible && !self.editor_focused,
            Dock::Editor => self.editor_visible,
        }
    }

    pub fn focus_editor(&mut self) {
        self.editor_focused = !self.editor_focused;
        self.editor_visible = true;
    }

    pub fn zoom_factor(&self) -> f32 {
        f32::from(self.scale) / 100.0
    }
}

fn sane_size(value: f32, default: f32, min: f32, max: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        default
    }
}

#[derive(Debug)]
pub struct WorkspaceRects {
    pub browser: Option<DockRect>,
    pub inspector: Option<DockRect>,
    pub editor: Option<DockRect>,
    pub arrangement: Rect,
}

#[derive(Clone, Copy, Debug)]
pub struct DockRect {
    pub body: Rect,
    pub divider: Rect,
    pub extent: f32,
    pub min: f32,
    pub max: f32,
    pub axis_sign: f32,
}

impl WorkspaceRects {
    pub fn fit(bounds: Rect, layout: &LayoutPreferences, full_width_lower: bool) -> Self {
        let mut arrangement = bounds;
        let mut editor = layout.editor_visible.then(|| {
            let reserved = ARRANGEMENT_MIN.min(bounds.height() * 0.5);
            let max = (bounds.height() - reserved - theme::GAP).clamp(0.0, EDITOR_MAX);
            let min = EDITOR_MIN.min(max);
            let extent = layout.editor_height.clamp(min, max);
            let body = Rect::from_min_max(pos2(bounds.min.x, bounds.max.y - extent), bounds.max);
            let divider = Rect::from_min_max(
                pos2(bounds.min.x, body.min.y - theme::GAP),
                pos2(bounds.max.x, body.min.y),
            );
            DockRect {
                body,
                divider,
                extent,
                min,
                max,
                axis_sign: -1.0,
            }
        });
        if full_width_lower && let Some(lower) = editor {
            arrangement.max.y = lower.divider.top();
        }
        let side_count = u8::from(layout.browser_visible) + u8::from(layout.inspector_visible);
        // Reserve the central work area before allocating equal caps for the side docks.
        let side_budget = bounds.width() - CENTER_MIN.min(bounds.width() * 0.5);
        let max_width =
            (side_budget / f32::from(side_count.max(1)) - theme::GAP).clamp(0.0, SIDE_MAX);
        let min_width = SIDE_MIN.min(max_width);
        let mut side = |visible: bool, wanted: f32, right: bool| {
            visible.then(|| {
                let extent = wanted.clamp(min_width, max_width);
                let mut body = arrangement;
                let mut divider = arrangement;
                let axis_sign = if right {
                    body.min.x = body.max.x - extent;
                    divider.max.x = body.min.x;
                    divider.min.x = divider.max.x - theme::GAP;
                    arrangement.max.x = divider.min.x;
                    -1.0
                } else {
                    body.max.x = body.min.x + extent;
                    divider.min.x = body.max.x;
                    divider.max.x = divider.min.x + theme::GAP;
                    arrangement.min.x = divider.max.x;
                    1.0
                };
                DockRect {
                    body,
                    divider,
                    extent,
                    min: min_width,
                    max: max_width,
                    axis_sign,
                }
            })
        };
        let browser = side(
            layout.browser_visible,
            layout.browser_width,
            layout.swap_sides,
        );
        let inspector = side(
            layout.inspector_visible,
            layout.inspector_width,
            !layout.swap_sides,
        );

        if !full_width_lower && let Some(lower) = &mut editor {
            lower.body.min.x = arrangement.left();
            lower.body.max.x = arrangement.right();
            lower.divider.min.x = arrangement.left();
            lower.divider.max.x = arrangement.right();
            arrangement.max.y = lower.divider.top();
        }
        Self {
            browser,
            inspector,
            editor,
            arrangement,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::{Storage, egui::vec2};

    #[derive(Default)]
    struct LayoutStorage(Option<String>);

    impl Storage for LayoutStorage {
        fn get_string(&self, _: &str) -> Option<String> {
            self.0.clone()
        }

        fn set_string(&mut self, _: &str, value: String) {
            self.0 = Some(value);
        }

        fn remove_string(&mut self, _: &str) {
            self.0 = None;
        }

        fn flush(&mut self) {}
    }

    #[test]
    fn persists_resized_swapped_and_hidden_docks() {
        let layout = LayoutPreferences {
            browser_width: 308.0,
            inspector_width: 190.0,
            editor_height: 300.0,
            browser_visible: false,
            editor_focused: true,
            swap_sides: true,
            scale: 130,
            ..Default::default()
        };
        let mut storage = LayoutStorage::default();
        layout.save(&mut storage);
        assert_eq!(LayoutPreferences::load(Some(&storage)), layout);
    }

    #[test]
    fn handles_missing_invalid_and_out_of_range_preferences() {
        assert_eq!(LayoutPreferences::load(None), LayoutPreferences::default());
        let mut storage = LayoutStorage(Some("invalid".into()));
        assert_eq!(
            LayoutPreferences::load(Some(&storage)),
            LayoutPreferences::default()
        );

        storage.0 = Some("(editor_height:4000.0,inspector_width:-12.0,editor_focused:true,editor_visible:false,scale:400)".into());
        let layout = LayoutPreferences::load(Some(&storage));
        assert_eq!(layout.editor_height, EDITOR_MAX);
        assert_eq!(layout.inspector_width, SIDE_MIN);
        assert_eq!(
            layout.browser_width,
            LayoutPreferences::default().browser_width
        );
        assert!(!layout.editor_focused);
        assert_eq!(layout.scale, 100);
    }

    #[test]
    fn reserved_content_survives_narrow_and_scaled_viewports() {
        let mut preferences = LayoutPreferences {
            browser_width: SIDE_MAX,
            inspector_width: SIDE_MAX,
            editor_height: EDITOR_MAX,
            swap_sides: true,
            ..Default::default()
        };
        // Logical sizes for both target resolutions and a minimum-sized, 150%-scaled window.
        for size in [
            vec2(1366.0, 704.0),
            vec2(1920.0, 1016.0),
            vec2(490.0, 220.0),
        ] {
            let bounds = Rect::from_min_size(pos2(0.0, 0.0), size);
            let rects = WorkspaceRects::fit(bounds, &preferences, false);
            let browser = rects.browser.unwrap();
            let inspector = rects.inspector.unwrap();
            let editor = rects.editor.unwrap();
            assert_eq!(browser.body.right(), bounds.right());
            assert_eq!(inspector.body.left(), bounds.left());
            assert_eq!(editor.body.bottom(), bounds.bottom());
            assert_eq!(editor.body.x_range(), rects.arrangement.x_range());
            assert!(rects.arrangement.width() >= CENTER_MIN.min(size.x * 0.5));
            assert!(rects.arrangement.height() >= ARRANGEMENT_MIN.min(size.y * 0.5));
        }

        preferences.browser_visible = false;
        preferences.editor_visible = false;
        let rects = WorkspaceRects::fit(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(1366.0, 704.0)),
            &preferences,
            false,
        );
        assert!(rects.browser.is_none());
        assert!(rects.editor.is_none());
        assert_eq!(rects.arrangement.right(), 1366.0);
        assert_eq!(rects.arrangement.bottom(), 704.0);
    }

    #[test]
    fn editor_focus_restores_the_preferred_side_visibility() {
        let mut layout = LayoutPreferences {
            inspector_visible: false,
            ..Default::default()
        };
        layout.focus_editor();
        assert!(!layout.shows(Dock::Browser));
        assert!(!layout.shows(Dock::Inspector));
        assert!(layout.shows(Dock::Editor));
        layout.focus_editor();
        assert!(layout.shows(Dock::Browser));
        assert!(!layout.shows(Dock::Inspector));
        assert!(layout.shows(Dock::Editor));
    }
}
