use eframe::egui::{self, Align2, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

use crate::ui::camera_feed::CameraTextureFeed;
use crate::ui::screens::stage::{fit_aspect_rect, paint_camera_surface, paint_hand_skeleton};
use crate::ui::theme::{
    hud_button, paint_hud_grid, paint_hud_panel, section_header, with_alpha, AMBER,
    BG_HUD_OVERLAY, BG_HUD_PANEL, BG_HUD_RECESSED, BG_HUD_SURFACE, BG_VOID, BtnIcon, ButtonVariant,
    CORAL_RED, CYAN, EMERALD, INDIGO, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::widgets::paint_hand_sign_icon;
use crate::ui::{AppAction, AppScreen, UiSnapshot};

const SHAPE_NAMES: [&str; 8] = ["Punho", "Do", "Re", "Mi", "Fa", "Sol", "La", "Si"];

pub fn draw_calibration(
    ui: &mut Ui,
    snap: &UiSnapshot,
    cam: &CameraTextureFeed,
    actions: &mut Vec<AppAction>,
) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, Rounding::ZERO, BG_VOID);
    paint_hud_grid(ui.painter(), full, 44.0, 9);

    let cal = &snap.vision.calibration;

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
                "cal_back",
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
                egui::RichText::new("CALIBRACAO NEURAL // MLP 3D FEW-SHOT")
                    .font(FontId::monospace(12.5))
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let acc = (cal.val_accuracy * 100.0).round() as i32;
                ui.label(
                    egui::RichText::new(format!("ACURACIA // {}%", acc))
                        .font(FontId::monospace(11.0))
                        .color(EMERALD),
                );
            });
        },
    );

    let body_top = top_rect.max.y + 12.0;
    let body_h = (full.max.y - body_top - 14.0).max(200.0);
    let side_w = 320.0_f32.min(full.width() * 0.34);

    let cam_container = Rect::from_min_size(
        Pos2::new(full.min.x + 14.0, body_top),
        Vec2::new((full.width() - side_w - 40.0).max(240.0), body_h),
    );
    let cam_rect = fit_aspect_rect(cam_container, 16.0 / 9.0);
    paint_camera_surface(ui.painter(), cam_rect, cam, snap, 0.0);

    for hand in &snap.vision.hands {
        let col = if cal.recording { EMERALD } else { CYAN };
        paint_hand_skeleton(ui.painter(), cam_rect, &hand.landmarks, col);
    }

    // Recording banner over bottom of camera
    let status_bar = Rect::from_min_size(
        Pos2::new(cam_rect.min.x + 16.0, cam_rect.max.y - 46.0),
        Vec2::new(cam_rect.width() - 32.0, 34.0),
    );
    paint_hud_panel(
        ui.painter(),
        status_bar,
        BG_HUD_OVERLAY,
        if cal.recording { EMERALD } else { CYAN },
        8.0,
        false,
    );
    ui.painter().text(
        Pos2::new(status_bar.min.x + 16.0, status_bar.center().y),
        Align2::LEFT_CENTER,
        if cal.status.is_empty() {
            "Escolha uma classe no painel ao lado e clique em GRAVAR AMOSTRAS."
        } else {
            &cal.status
        },
        FontId::monospace(11.0),
        if cal.recording { EMERALD } else { TEXT_PRIMARY },
    );

    // Right Control Panel
    let panel_rect = Rect::from_min_size(
        Pos2::new(full.max.x - side_w - 14.0, body_top),
        Vec2::new(side_w, body_h),
    );
    paint_hud_panel(ui.painter(), panel_rect, BG_HUD_PANEL, CYAN, 11.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(panel_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "POSTURA ALVO // CLASSE", CYAN);
            ui.add_space(6.0);

            let sel = cal.selected_cls.min(7);
            let (prev_r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 92.0), Sense::hover());
            paint_hud_panel(ui.painter(), prev_r, BG_HUD_SURFACE, CYAN, 8.0, false);
            paint_hand_sign_icon(
                ui.painter(),
                Pos2::new(prev_r.min.x + 48.0, prev_r.center().y),
                34.0,
                sel,
                "up",
                CYAN,
                cal.recording,
            );
            ui.painter().text(
                Pos2::new(prev_r.min.x + 96.0, prev_r.center().y - 12.0),
                Align2::LEFT_CENTER,
                format!("0{} // {}", sel, SHAPE_NAMES[sel].to_uppercase()),
                FontId::monospace(14.0),
                TEXT_PRIMARY,
            );
            let count = cal.sample_counts.get(sel).copied().unwrap_or(0);
            ui.painter().text(
                Pos2::new(prev_r.min.x + 96.0, prev_r.center().y + 12.0),
                Align2::LEFT_CENTER,
                format!("SAMPLES: {}", count),
                FontId::monospace(10.5),
                TEXT_MUTED,
            );

            ui.add_space(10.0);

            let sp = ui.spacing().item_spacing.x;
            let btn_w = (ui.available_width() - sp) * 0.5;
            for row in 0..4 {
                ui.horizontal(|ui| {
                    for col_i in 0..2 {
                        let idx = row * 2 + col_i;
                        let cnt = cal.sample_counts.get(idx).copied().unwrap_or(0);
                        let lbl = if cnt > 0 {
                            format!("{} [{}]", SHAPE_NAMES[idx].to_uppercase(), cnt)
                        } else {
                            SHAPE_NAMES[idx].to_uppercase()
                        };
                        if hud_button(
                            ui,
                            &format!("cal_cls_{}", idx),
                            &lbl,
                            Vec2::new(btn_w, 32.0),
                            CYAN,
                            sel == idx,
                            if sel == idx {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Tactical
                            },
                            BtnIcon::None,
                        )
                        .clicked()
                        {
                            actions.push(AppAction::CalSelect(idx));
                        }
                    }
                });
            }

            ui.add_space(14.0);

            // Segmented recording progress bar
            let target = cal.rec_target.max(1);
            let prog = (cal.rec_count as f32 / target as f32).clamp(0.0, 1.0);
            let (pbar, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 12.0), Sense::hover());
            ui.painter().rect_filled(pbar, Rounding::ZERO, BG_HUD_RECESSED);
            if prog > 0.0 {
                ui.painter().rect_filled(
                    Rect::from_min_size(pbar.min, Vec2::new(pbar.width() * prog, pbar.height())),
                    Rounding::ZERO,
                    EMERALD,
                );
            }
            ui.painter()
                .rect_stroke(pbar, Rounding::ZERO, Stroke::new(1.0_f32, with_alpha(CYAN, 75)));

            ui.add_space(12.0);

            let full_w = ui.available_width();
            if hud_button(
                ui,
                "cal_rec_btn",
                if cal.recording {
                    "GRAVANDO AMOSTRAS..."
                } else {
                    "GRAVAR 30 AMOSTRAS"
                },
                Vec2::new(full_w, 38.0),
                if cal.recording { EMERALD } else { CORAL_RED },
                cal.recording,
                ButtonVariant::Primary,
                BtnIcon::RecordDot,
            )
            .clicked()
            {
                actions.push(AppAction::CalRecord);
            }

            ui.add_space(6.0);
            if hud_button(
                ui,
                "cal_train_btn",
                "TREINAR REDE MLP",
                Vec2::new(full_w, 36.0),
                EMERALD,
                false,
                ButtonVariant::Tactical,
                BtnIcon::None,
            )
            .clicked()
            {
                actions.push(AppAction::CalTrain);
            }

            ui.add_space(6.0);
            if hud_button(
                ui,
                "cal_reset_btn",
                "RESTAURAR PADRAO",
                Vec2::new(full_w, 32.0),
                AMBER,
                false,
                ButtonVariant::Ghost,
                BtnIcon::None,
            )
            .clicked()
            {
                actions.push(AppAction::CalReset);
            }

            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(
                    "Dica: gire ligeiramente o pulso durante a captura para aumentar a invariancia 3D.",
                )
                .font(FontId::proportional(11.0))
                .color(TEXT_SECONDARY),
            );
            ui.add_space(6.0);
            if hud_button(
                ui,
                "cal_go_stage",
                "IR PARA O PALCO",
                Vec2::new(full_w, 34.0),
                INDIGO,
                false,
                ButtonVariant::Primary,
                BtnIcon::ArrowRight,
            )
            .clicked()
            {
                actions.push(AppAction::SetScreen(AppScreen::Stage));
            }
        },
    );
}
