use eframe::egui;
use eframe::egui::Widget;

use super::theme::{ACCENT, ACCENT_DIM, BG_PANEL, DESTRUCTIVE, TEXT_MAIN};

pub fn primary_button(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) -> egui::Response {
    let text = text.into();
    egui::Button::new(text.color(egui::Color32::from_rgb(26, 24, 18)))
        .fill(ACCENT)
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(88, 72, 46)))
        .corner_radius(egui::CornerRadius::same(2))
        .ui(ui)
}

pub fn destructive_button(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) -> egui::Response {
    let text = text.into();
    egui::Button::new(text.color(egui::Color32::WHITE))
        .fill(DESTRUCTIVE)
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(88, 36, 48)))
        .corner_radius(egui::CornerRadius::same(2))
        .ui(ui)
}

pub fn secondary_button(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) -> egui::Response {
    let text = text.into();
    egui::Button::new(text.color(TEXT_MAIN))
        .fill(BG_PANEL)
        .stroke(egui::Stroke::new(1.0, ACCENT_DIM))
        .corner_radius(egui::CornerRadius::same(2))
        .ui(ui)
}

pub fn mod_card_frame(ui: &egui::Ui) -> egui::Frame {
    let fill = ui.visuals().faint_bg_color;
    egui::Frame::NONE
        .fill(fill)
        .corner_radius(egui::CornerRadius::same(2))
        .stroke(egui::Stroke::new(1.0, ACCENT_DIM))
        .inner_margin(egui::Margin::symmetric(14, 12))
}

pub fn paint_status_dot(ui: &mut egui::Ui, enabled: bool) {
    let size = egui::vec2(12.0, 12.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let c = rect.center();
    let base = if enabled {
        egui::Color32::from_rgb(130, 226, 156)
    } else {
        egui::Color32::from_rgb(108, 116, 130)
    };
    let painter = ui.painter_at(rect);
    let dot = egui::Rect::from_center_size(c, egui::vec2(8.0, 8.0));
    painter.rect_filled(dot, egui::CornerRadius::ZERO, base);
    painter.rect_stroke(
        dot,
        egui::CornerRadius::ZERO,
        egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 120)),
        egui::StrokeKind::Middle,
    );
}
