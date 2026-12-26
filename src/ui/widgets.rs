//! Small building blocks shared by the screens.

use eframe::egui::{
    Align, Button, Color32, Frame, Label, Layout, Margin, Response, RichText, Role, Sense,
    TextStyle, Ui, WidgetInfo, vec2,
};

use super::theme;

pub fn card<R>(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    framed(ui, |ui| {
        ui.label(RichText::new(title).strong());
        content(ui)
    })
}

/// A card with a button next to its title; returns whether it was clicked.
pub fn card_with_action(
    ui: &mut Ui,
    title: &str,
    action: &str,
    content: impl FnOnce(&mut Ui),
) -> bool {
    framed(ui, |ui| {
        let header = ui.horizontal(|ui| {
            ui.label(RichText::new(title).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.button(action).clicked()
            })
            .inner
        });
        content(ui);
        header.inner
    })
}

fn framed<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    let response = Frame::new()
        .fill(theme::SURFACE)
        .corner_radius(theme::RADIUS)
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        });
    ui.add_space(theme::SPACE_SMALL);
    response.inner
}

pub fn text(ui: &mut Ui, content: &str, color: Color32) {
    ui.add(Label::new(RichText::new(content).color(color)).wrap());
}

/// A short label on a raised background that moves to the next line as a whole.
pub fn chip(ui: &mut Ui, label: &str) {
    let padding = vec2(8.0, 4.0);
    let font = TextStyle::Small.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, theme::TEXT);
    let (area, response) = ui.allocate_exact_size(galley.size() + padding * 2.0, Sense::hover());
    ui.painter()
        .rect_filled(area, theme::RADIUS, theme::SURFACE_RAISED);
    ui.painter().galley(area.min + padding, galley, theme::TEXT);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, label));
}

pub fn primary_button(ui: &mut Ui, label: &str, enabled: bool) -> Response {
    let color = if enabled {
        theme::ON_ACCENT
    } else {
        theme::TEXT_MUTED
    };
    let fill = if enabled {
        theme::ACCENT
    } else {
        theme::SURFACE_RAISED
    };
    let button = Button::new(RichText::new(label).size(17.0).strong().color(color))
        .fill(fill)
        .min_size(vec2(ui.available_width(), theme::PRIMARY_BUTTON_HEIGHT));
    ui.vertical_centered(|ui| ui.add_enabled(enabled, button))
        .inner
}

/// One of several options; the selected one is highlighted.
pub fn choice_button(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let color = if selected {
        theme::ON_ACCENT
    } else {
        theme::TEXT
    };
    let button = Button::selectable(selected, RichText::new(label).color(color))
        .frame_when_inactive(true)
        .wrap()
        .min_size(vec2(ui.available_width(), theme::BUTTON_HEIGHT));
    ui.vertical_centered(|ui| ui.add(button)).inner
}

/// A highlighted button that is only as wide as its label.
pub fn accent_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(Button::new(RichText::new(label).color(theme::ON_ACCENT)).fill(theme::ACCENT))
}

pub fn wide_button(ui: &mut Ui, label: &str) -> Response {
    full_width_button(ui, label, theme::BUTTON_HEIGHT)
}

/// As tall as the primary button, to stand next to it.
pub fn secondary_button(ui: &mut Ui, label: &str) -> Response {
    full_width_button(ui, label, theme::PRIMARY_BUTTON_HEIGHT)
}

fn full_width_button(ui: &mut Ui, label: &str, height: f32) -> Response {
    let button = Button::new(label).min_size(vec2(ui.available_width(), height));
    ui.vertical_centered(|ui| ui.add(button)).inner
}
