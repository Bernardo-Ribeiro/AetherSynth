use eframe::egui::{self, Align2, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

use crate::ui::camera_feed::CameraTextureFeed;
use crate::ui::screens::stage::{fit_aspect_rect, paint_camera_surface};
use crate::ui::theme::{
    hud_button, paint_hud_grid, paint_hud_panel, section_header, with_alpha, AMBER,
    BG_HUD_PANEL, BG_HUD_RECESSED, BG_HUD_SURFACE, BG_VOID, BtnIcon, ButtonVariant, CORAL_RED,
    CYAN, EMERALD, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::{AppAction, AppScreen, UiSnapshot};

pub fn draw_settings(
    ui: &mut Ui,
    snap: &UiSnapshot,
    cam: &CameraTextureFeed,
    actions: &mut Vec<AppAction>,
) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, Rounding::ZERO, BG_VOID);
    paint_hud_grid(ui.painter(), full, 44.0, 9);

    let active_idx = snap.profile.camera_index;

    // Top bar
    let top_rect = Rect::from_min_size(
        Pos2::new(full.min.x + 14.0, full.min.y + 10.0),
        Vec2::new(full.width() - 28.0, 48.0),
    );
    paint_hud_panel(ui.painter(), top_rect, BG_HUD_PANEL, CYAN, 10.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(top_rect.shrink2(Vec2::new(12.0, 6.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            if hud_button(
                ui,
                "cfg_back",
                "MENU",
                Vec2::new(82.0, 32.0),
                CYAN,
                false,
                ButtonVariant::Ghost,
                BtnIcon::ChevronLeft,
            )
            .clicked()
            {
                actions.push(AppAction::SetScreen(AppScreen::MainMenu));
            }
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new("CONFIGURACOES // CAMERA E SISTEMA")
                    .font(FontId::monospace(12.5))
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (status_txt, status_col) = if !snap.vision_online {
                    ("VISION OFFLINE", CORAL_RED)
                } else if snap.vision.camera_ready {
                    ("CAMERA ONLINE", EMERALD)
                } else {
                    ("SEM SINAL", AMBER)
                };
                ui.label(
                    egui::RichText::new(format!(
                        "{} // /dev/video{} // {:.0} FPS",
                        status_txt, active_idx, snap.vision.cam_fps
                    ))
                    .font(FontId::monospace(10.5))
                    .color(status_col),
                );
            });
        },
    );

    let body_top = top_rect.max.y + 12.0;
    let body_h = (full.max.y - body_top - 14.0).max(200.0);
    let side_w = 370.0_f32.min(full.width() * 0.38);

    // Live camera preview on the left
    let cam_container = Rect::from_min_size(
        Pos2::new(full.min.x + 14.0, body_top),
        Vec2::new((full.width() - side_w - 40.0).max(240.0), body_h),
    );
    let cam_rect = fit_aspect_rect(cam_container, 16.0 / 9.0);
    paint_camera_surface(ui.painter(), cam_rect, cam, snap, 0.0);

    // Right configuration panel
    let side_rect = Rect::from_min_size(
        Pos2::new(cam_container.max.x + 12.0, body_top),
        Vec2::new(side_w, body_h),
    );
    paint_hud_panel(ui.painter(), side_rect, BG_HUD_PANEL, CYAN, 10.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(side_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "DISPOSITIVO DE CAMERA", CYAN);
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Selecione a webcam usada no Palco e na Calibracao:")
                    .font(FontId::proportional(11.5))
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(8.0);

            if hud_button(
                ui,
                "cfg_refresh_cams",
                "ATUALIZAR LISTA DE CAMERAS",
                Vec2::new(ui.available_width(), 32.0),
                CYAN,
                false,
                ButtonVariant::Tactical,
                BtnIcon::None,
            )
            .clicked()
            {
                actions.push(AppAction::RefreshCameras);
            }

            ui.add_space(10.0);

            if snap.vision.available_cameras.is_empty() {
                let empty_r = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover()).0;
                ui.painter().rect_filled(empty_r, Rounding::same(4.0), BG_HUD_RECESSED);
                ui.painter().rect_stroke(empty_r, Rounding::same(4.0), Stroke::new(1.0_f32, with_alpha(AMBER, 90)));
                ui.painter().text(
                    empty_r.center(),
                    Align2::CENTER_CENTER,
                    if snap.vision_online {
                        "Nenhuma camera detectada.\nUse o seletor manual abaixo."
                    } else {
                        "Aguardando Vision AI Worker..."
                    },
                    FontId::monospace(10.5),
                    AMBER,
                );
            } else {
                egui::ScrollArea::vertical()
                    .max_height((body_h - 270.0).max(120.0))
                    .show(ui, |ui| {
                        for dev in &snap.vision.available_cameras {
                            let is_active = dev.index == active_idx;
                            let accent = if is_active { EMERALD } else { CYAN };
                            let row_w = ui.available_width();
                            let (row_r, resp) = ui.allocate_exact_size(Vec2::new(row_w, 48.0), Sense::click());
                            let bg = if is_active {
                                with_alpha(EMERALD, 36)
                            } else if resp.hovered() {
                                with_alpha(CYAN, 26)
                            } else {
                                BG_HUD_SURFACE
                            };
                            ui.painter().rect_filled(row_r, Rounding::same(4.0), bg);
                            ui.painter().rect_stroke(
                                row_r,
                                Rounding::same(4.0),
                                Stroke::new(if is_active { 1.5_f32 } else { 1.0_f32 }, with_alpha(accent, if is_active { 220 } else { 85 })),
                            );
                            ui.painter().text(
                                Pos2::new(row_r.min.x + 10.0, row_r.min.y + 15.0),
                                Align2::LEFT_CENTER,
                                format!("/dev/video{}", dev.index),
                                FontId::monospace(11.0),
                                accent,
                            );
                            ui.painter().text(
                                Pos2::new(row_r.min.x + 10.0, row_r.min.y + 33.0),
                                Align2::LEFT_CENTER,
                                dev.name.as_str(),
                                FontId::proportional(11.5),
                                TEXT_PRIMARY,
                            );
                            if is_active {
                                ui.painter().text(
                                    Pos2::new(row_r.max.x - 10.0, row_r.center().y),
                                    Align2::RIGHT_CENTER,
                                    "ATIVA",
                                    FontId::monospace(10.0),
                                    EMERALD,
                                );
                            }
                            if resp.clicked() {
                                actions.push(AppAction::SetCamera(dev.index));
                            }
                            ui.add_space(6.0);
                        }
                    });
            }

            ui.add_space(10.0);
            section_header(ui, "INDICE MANUAL", TEXT_SECONDARY);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if hud_button(
                    ui,
                    "cfg_cam_prev",
                    "-",
                    Vec2::new(40.0, 32.0),
                    CYAN,
                    false,
                    ButtonVariant::Tactical,
                    BtnIcon::None,
                )
                .clicked()
                    && active_idx > 0
                {
                    actions.push(AppAction::SetCamera(active_idx - 1));
                }

                let idx_box = ui.allocate_exact_size(Vec2::new(ui.available_width() - 48.0, 32.0), Sense::hover()).0;
                ui.painter().rect_filled(idx_box, Rounding::same(4.0), BG_HUD_RECESSED);
                ui.painter().rect_stroke(idx_box, Rounding::same(4.0), Stroke::new(1.0_f32, with_alpha(CYAN, 70)));
                ui.painter().text(
                    idx_box.center(),
                    Align2::CENTER_CENTER,
                    format!("INDICE {} (/dev/video{})", active_idx, active_idx),
                    FontId::monospace(11.0),
                    TEXT_PRIMARY,
                );

                if hud_button(
                    ui,
                    "cfg_cam_next",
                    "+",
                    Vec2::new(40.0, 32.0),
                    CYAN,
                    false,
                    ButtonVariant::Tactical,
                    BtnIcon::None,
                )
                .clicked()
                    && active_idx < 15
                {
                    actions.push(AppAction::SetCamera(active_idx + 1));
                }
            });

            ui.add_space(12.0);
            section_header(ui, "DROIDCAM // USB", AMBER);
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "1. Abra o DroidCam no celular e conecte no PC (droidcam ou 'droidcam-cli adb 4747').\n\
                     2. Clique em ATUALIZAR LISTA e selecione 'Droidcam' (/dev/video2).",
                )
                .font(FontId::proportional(11.0))
                .color(TEXT_MUTED),
            );
        },
    );
}
