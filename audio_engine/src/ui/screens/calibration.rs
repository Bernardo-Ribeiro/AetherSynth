use eframe::egui::{self, Align2, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

use crate::ui::camera_feed::CameraTextureFeed;
use crate::ui::screens::stage::{fit_aspect_rect, paint_camera_surface, paint_hand_skeleton};
use crate::ui::theme::{
    paint_glass_rect, section_header, tactile_button, with_alpha, AMBER, BG_ELEVATED, BG_OBSIDIAN,
    BG_SURFACE, BORDER_SUBTLE, CORAL_RED, EMERALD, ICE_BLUE, INDIGO, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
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
    ui.painter().rect_filled(full, Rounding::ZERO, BG_OBSIDIAN);

    let cal = &snap.vision.calibration;

    // Top bar
    let top_rect = Rect::from_min_size(
        Pos2::new(full.min.x + 14.0, full.min.y + 10.0),
        Vec2::new(full.width() - 28.0, 46.0),
    );
    paint_glass_rect(ui.painter(), top_rect, BG_SURFACE, BORDER_SUBTLE, 12.0);

    ui.allocate_new_ui(
        egui::UiBuilder::new().max_rect(top_rect.shrink2(Vec2::new(10.0, 6.0))),
        |ui| {
            ui.horizontal_centered(|ui| {
                if tactile_button(ui, "cal_back", "< MENU", Vec2::new(88.0, 32.0), ICE_BLUE, false)
                    .clicked()
                {
                    actions.push(AppAction::SetScreen(AppScreen::MainMenu));
                }
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("CALIBRACAO AO VIVO  •  REDE NEURAL MLP 3D")
                        .font(FontId::proportional(15.0))
                        .color(TEXT_PRIMARY)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let acc = (cal.val_accuracy * 100.0).round() as i32;
                    ui.label(
                        egui::RichText::new(format!("ACURACIA ATUAL: {}%", acc))
                            .font(FontId::monospace(11.5))
                            .color(EMERALD)
                            .strong(),
                    );
                });
            });
        },
    );

    // Main split: Central Camera (left/center) + Calibration Control Panel (right 310px)
    let body_top = top_rect.max.y + 12.0;
    let body_h = (full.max.y - body_top - 14.0).max(200.0);
    let side_w = 320.0_f32.min(full.width() * 0.34);

    let cam_container = Rect::from_min_size(
        Pos2::new(full.min.x + 14.0, body_top),
        Vec2::new((full.width() - side_w - 40.0).max(240.0), body_h),
    );
    let cam_rect = fit_aspect_rect(cam_container, 16.0 / 9.0);
    paint_camera_surface(ui.painter(), cam_rect, cam, snap, 0.0);

    // Draw vector hand skeletons over camera
    for hand in &snap.vision.hands {
        let col = if cal.recording { EMERALD } else { ICE_BLUE };
        paint_hand_skeleton(ui.painter(), cam_rect, &hand.landmarks, col);
    }

    // Recording banner over bottom of camera
    let status_bar = Rect::from_min_size(
        Pos2::new(cam_rect.min.x + 16.0, cam_rect.max.y - 46.0),
        Vec2::new(cam_rect.width() - 32.0, 34.0),
    );
    paint_glass_rect(
        ui.painter(),
        status_bar,
        with_alpha(BG_SURFACE, 225),
        if cal.recording { EMERALD } else { BORDER_SUBTLE },
        10.0,
    );
    ui.painter().text(
        Pos2::new(status_bar.min.x + 14.0, status_bar.center().y),
        Align2::LEFT_CENTER,
        if cal.status.is_empty() {
            "Escolha uma classe no painel ao lado e clique em GRAVAR AMOSTRAS."
        } else {
            &cal.status
        },
        FontId::proportional(12.5),
        if cal.recording { EMERALD } else { TEXT_PRIMARY },
    );

    // Right Control Panel
    let panel_rect = Rect::from_min_size(
        Pos2::new(full.max.x - side_w - 14.0, body_top),
        Vec2::new(side_w, body_h),
    );
    paint_glass_rect(ui.painter(), panel_rect, BG_SURFACE, BORDER_SUBTLE, 14.0);

    ui.allocate_new_ui(
        egui::UiBuilder::new().max_rect(panel_rect.shrink(14.0)),
        |ui| {
            section_header(ui, "SELECIONAR POSTURA DA MAO", ICE_BLUE);
            ui.add_space(6.0);

            // Preview card of currently selected class
            let sel = cal.selected_cls.min(7);
            let (prev_r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 92.0), Sense::hover());
            paint_glass_rect(ui.painter(), prev_r, BG_ELEVATED, with_alpha(ICE_BLUE, 120), 12.0);
            paint_hand_sign_icon(
                ui.painter(),
                Pos2::new(prev_r.min.x + 48.0, prev_r.center().y),
                36.0,
                sel,
                "up",
                ICE_BLUE,
                cal.recording,
            );
            ui.painter().text(
                Pos2::new(prev_r.min.x + 96.0, prev_r.center().y - 12.0),
                Align2::LEFT_CENTER,
                format!("Classe {}: {}", sel, SHAPE_NAMES[sel]),
                FontId::proportional(16.0),
                TEXT_PRIMARY,
            );
            let count = cal.sample_counts.get(sel).copied().unwrap_or(0);
            ui.painter().text(
                Pos2::new(prev_r.min.x + 96.0, prev_r.center().y + 12.0),
                Align2::LEFT_CENTER,
                format!("Amostras salvas: {}", count),
                FontId::monospace(11.0),
                TEXT_MUTED,
            );

            ui.add_space(10.0);

            // 8 Class Buttons in 2x4 Grid
            let btn_w = (ui.available_width() - 8.0) * 0.5;
            for row in 0..4 {
                ui.horizontal(|ui| {
                    for col_i in 0..2 {
                        let idx = row * 2 + col_i;
                        let cnt = cal.sample_counts.get(idx).copied().unwrap_or(0);
                        let lbl = if cnt > 0 {
                            format!("{} ({})", SHAPE_NAMES[idx], cnt)
                        } else {
                            SHAPE_NAMES[idx].to_string()
                        };
                        if tactile_button(
                            ui,
                            &format!("cal_cls_{}", idx),
                            &lbl,
                            Vec2::new(btn_w, 34.0),
                            ICE_BLUE,
                            sel == idx,
                        )
                        .clicked()
                        {
                            actions.push(AppAction::CalSelect(idx));
                        }
                    }
                });
            }

            ui.add_space(14.0);

            // Recording Progress Bar
            let target = cal.rec_target.max(1);
            let prog = (cal.rec_count as f32 / target as f32).clamp(0.0, 1.0);
            let (pbar, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 12.0), Sense::hover());
            ui.painter().rect_filled(pbar, Rounding::same(6.0), BG_ELEVATED);
            if prog > 0.0 {
                ui.painter().rect_filled(
                    Rect::from_min_size(pbar.min, Vec2::new(pbar.width() * prog, pbar.height())),
                    Rounding::same(6.0),
                    EMERALD,
                );
            }
            ui.painter().rect_stroke(pbar, Rounding::same(6.0), Stroke::new(1.0_f32, BORDER_SUBTLE));

            ui.add_space(12.0);

            let full_w = ui.available_width();
            if tactile_button(
                ui,
                "cal_rec_btn",
                if cal.recording {
                    "GRAVANDO AMOSTRAS..."
                } else {
                    "● GRAVAR 30 AMOSTRAS"
                },
                Vec2::new(full_w, 40.0),
                if cal.recording { EMERALD } else { CORAL_RED },
                cal.recording,
            )
            .clicked()
            {
                actions.push(AppAction::CalRecord);
            }

            ui.add_space(6.0);
            if tactile_button(
                ui,
                "cal_train_btn",
                "TREINAR REDE MLP",
                Vec2::new(full_w, 38.0),
                EMERALD,
                false,
            )
            .clicked()
            {
                actions.push(AppAction::CalTrain);
            }

            ui.add_space(6.0);
            if tactile_button(
                ui,
                "cal_reset_btn",
                "RESTAURAR MODELO PADRAO",
                Vec2::new(full_w, 34.0),
                AMBER,
                false,
            )
            .clicked()
            {
                actions.push(AppAction::CalReset);
            }

            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(
                    "Dica: gire ligeiramente o pulso durante a gravacao para melhorar a invariancia 3D.",
                )
                .font(FontId::proportional(11.0))
                .color(TEXT_SECONDARY),
            );
            ui.add_space(4.0);
            if tactile_button(
                ui,
                "cal_go_stage",
                "IR PARA O PALCO →",
                Vec2::new(full_w, 36.0),
                INDIGO,
                false,
            )
            .clicked()
            {
                actions.push(AppAction::SetScreen(AppScreen::Stage));
            }
        },
    );
}
