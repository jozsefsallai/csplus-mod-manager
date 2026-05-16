use std::time::{Duration, Instant};

use eframe::egui;

use crate::mods::{ModEntry, ModManager};
use crate::shell;
use crate::ui::{
    destructive_button, mod_card_frame, paint_status_dot, primary_button, secondary_button,
    ACCENT_DIM, BG_PANEL, TEXT_DIM, TEXT_MAIN,
};

pub fn run() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 560.0])
            .with_min_inner_size([820.0, 520.0])
            .with_title("Cave Story+ Mod Manager"),
        ..Default::default()
    };

    eframe::run_native(
        "Cave Story+ Mod Manager",
        native_options,
        Box::new(|cc| Ok(Box::new(AppState::new(cc)))),
    )
}

struct Toast {
    message: String,
    expires_at: Instant,
    is_error: bool,
}

pub struct AppState {
    manager: Option<ModManager>,
    load_error: Option<String>,
    pending_remove: Option<usize>,
    toast: Option<Toast>,
}

impl AppState {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::ui::apply_ui_theme(&cc.egui_ctx);

        match ModManager::resolve_paths() {
            None => Self {
                manager: None,
                load_error: Some("Could not resolve your Documents folder.".to_string()),
                pending_remove: None,
                toast: None,
            },
            Some((mods_dir, mods_txt)) => match ModManager::load(mods_dir, mods_txt) {
                Ok(m) => Self {
                    manager: Some(m),
                    load_error: None,
                    pending_remove: None,
                    toast: None,
                },
                Err(e) => Self {
                    manager: None,
                    load_error: Some(format!("{e:#}")),
                    pending_remove: None,
                    toast: None,
                },
            },
        }
    }
}

const PANEL_H_INSET: i8 = 22;

const TOAST_DURATION: Duration = Duration::from_secs(4);
const TOAST_DURATION_ERROR: Duration = Duration::from_secs(6);

impl eframe::App for AppState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let panel_margin = egui::Margin::symmetric(PANEL_H_INSET, 20);

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ctx.style().as_ref()).inner_margin(panel_margin))
            .show(ctx, |ui| {
                if let Some(err) = &self.load_error {
                    ui.vertical_centered(|ui| {
                        ui.add_space(24.0);
                        ui.label(
                            egui::RichText::new(err)
                                .color(egui::Color32::from_rgb(255, 120, 120))
                                .strong(),
                        );
                    });
                    return;
                }

                let Some(manager) = self.manager.as_mut() else {
                    return;
                };

                egui::Frame::NONE
                    .fill(BG_PANEL)
                    .stroke(egui::Stroke::new(1.0, ACCENT_DIM))
                    .corner_radius(egui::CornerRadius::same(2))
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("CAVE STORY+ MOD MANAGER")
                                    .heading()
                                    .color(TEXT_MAIN)
                                    .strong(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(egui::RichText::new("v0.1.0").small().color(TEXT_DIM));
                                },
                            );
                        });
                    });
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;

                    if primary_button(ui, "Install from ZIP").clicked() {
                        manager.clear_status();
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("ZIP", &["zip"])
                            .pick_file()
                        {
                            match manager.install_zip(&path) {
                                Ok(()) => manager
                                    .set_ok(format!("Installed from ZIP: {}", path.display())),
                                Err(e) => manager.set_error(format!("{e:#}")),
                            }
                        }
                    }

                    if primary_button(ui, "Install from folder").clicked() {
                        manager.clear_status();
                        if let Some(path) = rfd::FileDialog::new().pick_folder() {
                            match manager.install_folder(&path) {
                                Ok(()) => manager
                                    .set_ok(format!("Installed from folder: {}", path.display())),
                                Err(e) => manager.set_error(format!("{e:#}")),
                            }
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if secondary_button(ui, "Refresh").clicked() {
                            manager.clear_status();
                            if let Err(e) = manager.refresh() {
                                manager.set_error(format!("{e:#}"));
                            }
                        }

                        if secondary_button(ui, "Open mods folder").clicked() {
                            manager.clear_status();
                            if let Err(e) = shell::reveal_in_file_manager(&manager.mods_dir) {
                                manager.set_error(format!("Could not open folder: {e}"));
                            }
                        }
                    });
                });

                ui.add_space(14.0);

                let list_height = ui.available_height().max(80.0);
                egui::ScrollArea::vertical()
                    .max_height(list_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let entries: Vec<(usize, ModEntry)> =
                            manager.entries.iter().cloned().enumerate().collect();

                        if entries.is_empty() {
                            ui.vertical_centered(|ui| {
                                ui.add_space(ui.available_height() * 0.2);
                                ui.label(
                                    egui::RichText::new("NO MODS INSTALLED")
                                        .size(18.0)
                                        .color(ui.visuals().weak_text_color()),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    egui::RichText::new("Install a ZIP or folder to add one.")
                                        .size(13.0)
                                        .color(TEXT_DIM),
                                );
                            });
                            return;
                        }

                        ui.spacing_mut().item_spacing.y = 10.0;

                        for (idx, entry) in entries {
                            mod_card_frame(ui).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 12.0;

                                    paint_status_dot(ui, entry.enabled);

                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(&entry.name).size(15.0),
                                            )
                                            .truncate(),
                                        );
                                        let categories_text = if entry.categories.is_empty() {
                                            "Unknown".to_string()
                                        } else {
                                            entry.categories.join(", ")
                                        };
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(categories_text)
                                                    .small()
                                                    .color(ui.visuals().weak_text_color()),
                                            )
                                            .truncate(),
                                        );
                                    });

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.spacing_mut().button_padding = egui::vec2(12.0, 7.0);

                                            if destructive_button(ui, "Remove").clicked() {
                                                self.pending_remove = Some(idx);
                                            }

                                            if entry.enabled {
                                                if secondary_button(ui, "Disable").clicked() {
                                                    manager.clear_status();
                                                    if let Err(e) = manager.disable(idx) {
                                                        manager.set_error(format!("{e:#}"));
                                                    }
                                                }
                                            } else if primary_button(ui, "Enable").clicked() {
                                                manager.clear_status();
                                                if let Err(e) = manager.enable(idx) {
                                                    manager.set_error(format!("{e:#}"));
                                                }
                                            }
                                        },
                                    );
                                });
                            });
                        }
                    });
            });

        self.show_remove_dialog(ctx);

        self.expire_toast_if_needed();
        self.pull_manager_status_into_toast();
        self.show_toast(ctx);
    }
}

impl AppState {
    fn status_message_is_error(msg: &str) -> bool {
        msg.contains("Failed")
            || msg.contains("error")
            || msg.contains("permission")
            || msg.contains("Removed mods.txt")
            || msg.contains("Could not open folder")
    }

    fn expire_toast_if_needed(&mut self) {
        if self
            .toast
            .as_ref()
            .is_some_and(|t| Instant::now() >= t.expires_at)
        {
            self.toast = None;
        }
    }

    fn pull_manager_status_into_toast(&mut self) {
        let Some(manager) = self.manager.as_mut() else {
            return;
        };
        let Some(msg) = manager.take_status() else {
            return;
        };
        let is_error = Self::status_message_is_error(&msg);
        let duration = if is_error {
            TOAST_DURATION_ERROR
        } else {
            TOAST_DURATION
        };
        self.toast = Some(Toast {
            message: msg,
            expires_at: Instant::now() + duration,
            is_error,
        });
    }

    fn show_toast(&mut self, ctx: &egui::Context) {
        let Some(toast) = self.toast.as_ref() else {
            return;
        };

        let msg = toast.message.clone();
        let is_error = toast.is_error;
        let mut dismiss = false;

        let (stroke_c, fill_c, text_c) = if is_error {
            (
                egui::Color32::from_rgb(130, 64, 74),
                egui::Color32::from_rgb(42, 24, 30),
                egui::Color32::from_rgb(244, 175, 176),
            )
        } else {
            (
                ACCENT_DIM,
                egui::Color32::from_rgba_unmultiplied(232, 196, 112, 30),
                TEXT_MAIN,
            )
        };

        let max_w = (ctx.screen_rect().width() - 40.0).max(200.0);

        egui::Area::new(egui::Id::new("status_toast"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -20.0))
            .default_width(max_w)
            .interactable(true)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(fill_c)
                    .corner_radius(egui::CornerRadius::same(2))
                    .stroke(egui::Stroke::new(1.0, stroke_c))
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .shadow(egui::Shadow {
                        offset: [0, 4],
                        blur: 12,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(80),
                    })
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 10.0;

                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&msg).color(text_c).size(13.0),
                                )
                                .wrap()
                                .halign(egui::Align::LEFT),
                            );

                            ui.horizontal(|ui| {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.spacing_mut().button_padding = egui::vec2(14.0, 8.0);
                                        if ui
                                            .small_button(
                                                egui::RichText::new("Dismiss").color(text_c),
                                            )
                                            .clicked()
                                        {
                                            dismiss = true;
                                        }
                                    },
                                );
                            });
                        });
                    });
            });

        if dismiss {
            self.toast = None;
        }
    }

    fn show_remove_dialog(&mut self, ctx: &egui::Context) {
        let Some(idx) = self.pending_remove else {
            return;
        };

        let mut open = true;
        let mut confirmed = false;
        let mut cancelled = false;

        let name = self
            .manager
            .as_ref()
            .and_then(|m| m.entries.get(idx))
            .map(|e| e.name.clone());

        let removed_label = name.clone();

        if let Some(ref mod_name) = name {
            egui::Window::new("Remove this mod?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .open(&mut open)
                .frame(
                    egui::Frame::window(ctx.style().as_ref())
                        .corner_radius(egui::CornerRadius::same(12))
                        .stroke(egui::Stroke::new(
                            1.0,
                            ctx.style().visuals.widgets.noninteractive.bg_stroke.color,
                        )),
                )
                .show(ctx, |ui| {
                    ui.set_width(360.0);
                    ui.label(
                        egui::RichText::new(
                            "You're about to delete this mod's files and take it off your list. This action cannot be undone. Are you sure?",
                        )
                        .color(ui.visuals().weak_text_color()),
                    );
                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new(mod_name)
                            .strong()
                            .monospace()
                            .size(13.0),
                    );
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if secondary_button(ui, "Cancel").clicked() {
                            cancelled = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if destructive_button(ui, "Remove").clicked() {
                                confirmed = true;
                            }
                        });
                    });
                });
        } else {
            self.pending_remove = None;
            return;
        }

        if !open || cancelled {
            self.pending_remove = None;
        } else if confirmed {
            if let Some(manager) = self.manager.as_mut() {
                manager.clear_status();
                match manager.remove(idx) {
                    Ok(()) => {
                        manager.set_ok(format!("Removed \"{}\"", removed_label.unwrap_or_default()))
                    }
                    Err(e) => manager.set_error(format!("{e:#}")),
                }
            }
            self.pending_remove = None;
        }
    }
}
