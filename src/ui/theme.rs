//! Colors, sizes and shared styling.

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Theme, vec2,
};

pub const WINDOW_SIZE: [f32; 2] = [560.0, 865.0];
pub const WINDOW_MIN_SIZE: [f32; 2] = [340.0, 420.0];
pub const CONTENT_WIDTH: f32 = 500.0;

pub const BACKGROUND: Color32 = Color32::from_rgb(0x0e, 0x16, 0x21);
pub const SURFACE: Color32 = Color32::from_rgb(0x17, 0x22, 0x30);
pub const SURFACE_RAISED: Color32 = Color32::from_rgb(0x22, 0x31, 0x43);
pub const SURFACE_HOVERED: Color32 = Color32::from_rgb(0x2d, 0x3f, 0x54);
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xf0, 0xf7);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0xa3, 0xb5, 0xc7);
pub const ACCENT: Color32 = Color32::from_rgb(0x6c, 0xc9, 0xf5);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x08, 0x1b, 0x29);
pub const SUCCESS: Color32 = Color32::from_rgb(0x7d, 0xdb, 0xa3);
pub const DANGER: Color32 = Color32::from_rgb(0xff, 0x9a, 0x8f);

pub const SPACE_SMALL: f32 = 6.0;
pub const SPACE: f32 = 12.0;
pub const SPACE_LARGE: f32 = 20.0;
pub const RADIUS: CornerRadius = CornerRadius::same(8);
pub const BUTTON_HEIGHT: f32 = 34.0;
pub const PRIMARY_BUTTON_HEIGHT: f32 = 46.0;

pub fn apply(context: &egui::Context) {
    context.set_theme(Theme::Dark);
    context.style_mut_of(Theme::Dark, |style| {
        style.text_styles = [
            (TextStyle::Heading, 23.0),
            (TextStyle::Body, 15.0),
            (TextStyle::Button, 15.0),
            (TextStyle::Monospace, 14.0),
            (TextStyle::Small, 13.0),
        ]
        .map(|(name, size)| (name, FontId::new(size, FontFamily::Proportional)))
        .into();
        style.spacing.item_spacing = vec2(8.0, SPACE_SMALL);
        style.spacing.button_padding = vec2(14.0, 6.0);

        let visuals = &mut style.visuals;
        visuals.panel_fill = BACKGROUND;
        visuals.window_fill = SURFACE;
        visuals.override_text_color = Some(TEXT);
        visuals.extreme_bg_color = SURFACE_RAISED;
        visuals.selection.bg_fill = ACCENT;
        visuals.selection.stroke = Stroke::new(1.0, ON_ACCENT);
        for (widget, fill) in [
            (&mut visuals.widgets.inactive, SURFACE_RAISED),
            (&mut visuals.widgets.hovered, SURFACE_HOVERED),
            (&mut visuals.widgets.active, SURFACE_HOVERED),
        ] {
            widget.weak_bg_fill = fill;
            widget.bg_fill = fill;
            widget.bg_stroke = Stroke::NONE;
            widget.corner_radius = RADIUS;
        }
        // Only the element with the keyboard focus is outlined.
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    });
}
