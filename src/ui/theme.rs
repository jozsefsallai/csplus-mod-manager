use eframe::egui;

pub const BG_MAIN: egui::Color32 = egui::Color32::from_rgb(0x0, 0x0, 0x20);
pub const BG_PANEL: egui::Color32 = egui::Color32::from_rgb(0x21, 0x26, 0x39);
pub const BG_CARD: egui::Color32 = egui::Color32::from_rgb(0x21, 0x26, 0x39);
pub const TEXT_MAIN: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const TEXT_DIM: egui::Color32 = egui::Color32::from_rgb(0x9E, 0xA4, 0xB0);

pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xB5, 0x00);
pub const ACCENT_DIM: egui::Color32 = egui::Color32::from_rgb(0x60, 0x50, 0x20);

pub const DESTRUCTIVE: egui::Color32 = egui::Color32::from_rgb(0xEA, 0x19, 0x3E);
pub const SUCCESS: egui::Color32 = egui::Color32::from_rgb(0x75, 0xEB, 0x6C);

pub fn apply_ui_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.interaction.selectable_labels = false;
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.menu_margin = egui::Margin::same(8);
    style.spacing.indent = 18.0;
    style.spacing.window_margin = egui::Margin::symmetric(12, 10);

    style.text_styles = [
        (
            egui::TextStyle::Heading,
            egui::FontId::new(18.0, egui::FontFamily::Monospace),
        ),
        (
            egui::TextStyle::Body,
            egui::FontId::new(14.0, egui::FontFamily::Monospace),
        ),
        (
            egui::TextStyle::Button,
            egui::FontId::new(13.0, egui::FontFamily::Monospace),
        ),
        (
            egui::TextStyle::Monospace,
            egui::FontId::new(13.0, egui::FontFamily::Monospace),
        ),
        (
            egui::TextStyle::Small,
            egui::FontId::new(12.0, egui::FontFamily::Monospace),
        ),
    ]
    .into();

    let r = egui::CornerRadius::same(2);
    let widgets = &mut style.visuals.widgets;
    widgets.noninteractive.corner_radius = r;
    widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT_MAIN);
    widgets.noninteractive.bg_fill = BG_PANEL;
    widgets.noninteractive.weak_bg_fill = BG_PANEL;
    widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, ACCENT_DIM);

    widgets.inactive.corner_radius = r;
    widgets.inactive.fg_stroke = egui::Stroke::new(1.0, TEXT_MAIN);
    widgets.inactive.bg_fill = BG_CARD;
    widgets.inactive.weak_bg_fill = BG_CARD;
    widgets.inactive.bg_stroke = egui::Stroke::new(1.0, ACCENT_DIM);

    widgets.hovered.corner_radius = r;
    widgets.hovered.fg_stroke = egui::Stroke::new(1.0, TEXT_MAIN);
    widgets.hovered.bg_fill = BG_PANEL;
    widgets.hovered.weak_bg_fill = BG_PANEL;
    widgets.hovered.bg_stroke = egui::Stroke::new(1.0, ACCENT);

    widgets.active.corner_radius = r;
    widgets.active.fg_stroke = egui::Stroke::new(1.0, TEXT_MAIN);
    widgets.active.bg_fill = BG_CARD;
    widgets.active.weak_bg_fill = BG_CARD;
    widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT);

    widgets.open.corner_radius = r;
    widgets.open.fg_stroke = egui::Stroke::new(1.0, TEXT_MAIN);
    widgets.open.bg_fill = BG_PANEL;
    widgets.open.weak_bg_fill = BG_PANEL;
    widgets.open.bg_stroke = egui::Stroke::new(1.0, ACCENT);

    style.visuals.window_corner_radius = egui::CornerRadius::same(2);
    style.visuals.menu_corner_radius = egui::CornerRadius::same(2);
    style.visuals.panel_fill = BG_MAIN;
    style.visuals.window_fill = BG_PANEL;
    style.visuals.faint_bg_color = BG_CARD;
    style.visuals.extreme_bg_color = BG_MAIN;
    style.visuals.override_text_color = Some(TEXT_MAIN);
    style.visuals.hyperlink_color = ACCENT;
    style.visuals.selection.bg_fill = ACCENT_DIM;
    style.visuals.selection.stroke = egui::Stroke::new(1.0, ACCENT);
    style.visuals.warn_fg_color = egui::Color32::from_rgb(240, 188, 96);
    style.visuals.error_fg_color = egui::Color32::from_rgb(245, 138, 130);

    ctx.set_style(style);
}
