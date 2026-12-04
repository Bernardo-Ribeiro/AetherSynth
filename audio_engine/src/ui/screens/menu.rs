use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};

use crate::audio::instruments::InstrumentId;
use crate::ui::logo::paint_brand_mark;
use crate::ui::theme::{
    blend_opaque, chamfer_poly, hud_button, lerp_color, paint_btn_icon, paint_hud_brackets,
    paint_hud_grid, paint_hud_panel, paint_jarvis_rings, paint_radial_glow, rgba_pm, with_alpha,
    AMBER, BG_HUD_ELEVATED, BG_HUD_PANEL, BG_HUD_SURFACE, BG_VOID, BtnIcon, ButtonVariant,
    CORAL_RED, CYAN, CYAN_BRIGHT, EMERALD, INDIGO, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::{AppAction, AppScreen, UiSnapshot};

pub fn draw_main_menu(ui: &mut Ui, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    let rect = ui.max_rect();
    let painter = ui.painter();

    // 1. Deep Stark Void + Subtle Holographic Blueprint Grid
    painter.rect_filled(rect, Rounding::ZERO, BG_VOID);
    paint_hud_grid(painter, rect, 44.0, 10);

    // 2. Silky GPU Radial Aura + Rotating J.A.R.V.I.S. Concentric Rings behind Hero
    let min_dim = rect.width().min(rect.height());
    let hero_glow_center = Pos2::new(rect.center().x, rect.min.y + rect.height() * 0.25);
    paint_radial_glow(painter, hero_glow_center, min_dim * 0.48, rgba_pm(0, 229, 255, 24));
    paint_radial_glow(
        painter,
        Pos2::new(rect.center().x + 180.0, rect.min.y + rect.height() * 0.34),
        min_dim * 0.36,
        rgba_pm(110, 146, 255, 16),
    );
    paint_jarvis_rings(
        painter,
        hero_glow_center,
        min_dim * 0.36,
        snap.time_sec * 0.65,
        snap.master_energy,
        with_alpha(CYAN, 110),
    );

    // Subtle outer viewport corner brackets
    paint_hud_brackets(painter, rect.shrink(14.0), 14.0, with_alpha(CYAN, 120), 22.0);

    // Subtle animated acoustic horizon waveforms
    let t = snap.time_sec;
    for wave_idx in 0..2 {
        let base_y = rect.min.y + rect.height() * (0.32 + wave_idx as f32 * 0.34);
        let mut pts = Vec::with_capacity(72);
        for i in 0..72 {
            let u = i as f32 / 71.0;
            let x = rect.min.x + u * rect.width();
            let y = base_y
                + (u * 8.0 + t * (0.7 + wave_idx as f32 * 0.25) + wave_idx as f32).sin()
                    * (9.0 + wave_idx as f32 * 5.0);
            pts.push(Pos2::new(x, y));
        }
        painter.add(Shape::line(
            pts,
            Stroke::new(0.9_f32, rgba_pm(0, 229, 255, 18)),
        ));
    }

    // Centered Hero + Tactical Grid Container
    let content_w = (rect.width() - 72.0).clamp(600.0, 940.0);
    let content_rect = Rect::from_center_size(
        rect.center(),
        Vec2::new(content_w, (rect.height() - 44.0).min(680.0)),
    );

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(content_rect)
            .layout(egui::Layout::top_down(egui::Align::Center)),
        |ui| {
            ui.add_space(12.0);

            // Hero Brand Mark + Wordmark
            let (hero_rect, _) = ui.allocate_exact_size(Vec2::new(content_w, 120.0), Sense::hover());
            let mark_rect = Rect::from_center_size(
                Pos2::new(hero_rect.center().x - 196.0, hero_rect.center().y),
                Vec2::splat(94.0),
            );
            paint_brand_mark(ui.painter(), mark_rect, snap.time_sec, snap.master_energy, true);

            let tx = mark_rect.max.x + 24.0;
            let ty = hero_rect.center().y - 16.0;
            ui.painter().text(
                Pos2::new(tx, ty),
                Align2::LEFT_CENTER,
                "Aether",
                FontId::proportional(44.0),
                TEXT_PRIMARY,
            );
            ui.painter().text(
                Pos2::new(tx + 135.0, ty),
                Align2::LEFT_CENTER,
                "Synth",
                FontId::proportional(44.0),
                CYAN,
            );
            ui.painter().text(
                Pos2::new(tx + 2.0, ty + 32.0),
                Align2::LEFT_CENTER,
                "HOLOGRAPHIC GESTURAL SYNTHESIZER  //  STAGE AI COCKPIT",
                FontId::monospace(10.2),
                TEXT_MUTED,
            );

            ui.add_space(10.0);

            // Status Telemetry Strip
            ui.horizontal(|ui| {
                let pills = [
                    (format!("SYS.DSP // {}", snap.buffer_mode), EMERALD),
                    (
                        if snap.vision_online {
                            "OPTIC.AI // ONLINE".to_string()
                        } else {
                            "OPTIC.AI // STANDBY".to_string()
                        },
                        if snap.vision_online { CYAN } else { AMBER },
                    ),
                    (
                        {
                            let mlp_pct =
                                (snap.vision.calibration.val_accuracy * 100.0).round() as i32;
                            if mlp_pct > 0 {
                                format!("MLP.3D // {}%", mlp_pct)
                            } else {
                                "MLP.3D // READY".to_string()
                            }
                        },
                        INDIGO,
                    ),
                ];
                let approx_w: f32 = pills
                    .iter()
                    .map(|(t, _)| (t.len() as f32 * 6.8 + 30.0).max(134.0))
                    .sum::<f32>()
                    + 16.0;
                ui.add_space(((content_w - approx_w) * 0.5).max(0.0));
                for (text, col) in pills {
                    draw_hud_status_chip(ui, &text, col);
                }
            });

            ui.add_space(24.0);

            // 2x2 J.A.R.V.I.S. Command Modules
            let sp = ui.spacing().item_spacing.x;
            let gap = 14.0;
            let card_w = (content_w - gap - sp) * 0.5;
            let card_h = 122.0;

            ui.horizontal(|ui| {
                if jarvis_menu_card(
                    ui,
                    "card_loop",
                    "01",
                    "LOOP SESSION",
                    "Grave bases harmonicas com sinais de palco, trave o tom pela IA e improvise melodias com 5 instrumentos estereo.",
                    "PALCO PRINCIPAL",
                    CYAN,
                    Vec2::new(card_w, card_h),
                ) {
                    actions.push(AppAction::SetScreen(AppScreen::Stage));
                    actions.push(AppAction::TrainingStop);
                }
                ui.add_space(gap - sp);
                if jarvis_menu_card(
                    ui,
                    "card_challenge",
                    "02",
                    "MODO DESAFIO",
                    "Pratique progressoes musicais reais com icones vetoriais guiados, pontuacao e feedback imediato no painel lateral.",
                    "TREINO GUIADO",
                    AMBER,
                    Vec2::new(card_w, card_h),
                ) {
                    actions.push(AppAction::SetScreen(AppScreen::Stage));
                    actions.push(AppAction::TrainingStart(0));
                }
            });

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                if jarvis_menu_card(
                    ui,
                    "card_calibrate",
                    "03",
                    "CALIBRAR IA",
                    "Capture 30 amostras da sua propria mao por classe e retreine a Rede Neural MLP em segundos.",
                    "FEW-SHOT LIVE",
                    EMERALD,
                    Vec2::new(card_w, card_h),
                ) {
                    actions.push(AppAction::SetScreen(AppScreen::Calibration));
                }
                ui.add_space(gap - sp);
                if jarvis_menu_card(
                    ui,
                    "card_howto",
                    "04",
                    "COMO JOGAR & TIMBRES",
                    "Guia visual dos 7 sinais musicais + orientacoes de qualidade e teste interativo dos instrumentos estereo.",
                    "MANUAL + AUDIO",
                    INDIGO,
                    Vec2::new(card_w, card_h),
                ) {
                    actions.push(AppAction::SetScreen(AppScreen::HowToPlay));
                }
            });

            ui.add_space(20.0);

            // Bottom Quick Synth Audition Console + Exit
            let (strip_rect, _) = ui.allocate_exact_size(Vec2::new(content_w, 54.0), Sense::hover());
            paint_hud_panel(ui.painter(), strip_rect, BG_HUD_PANEL, CYAN, 10.0, true);

            ui.allocate_new_ui(
                egui::UiBuilder::new()
                    .max_rect(strip_rect.shrink2(Vec2::new(16.0, 8.0)))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    ui.label(
                        egui::RichText::new("LIVE // TIMBRE")
                            .font(FontId::monospace(9.8))
                            .color(TEXT_MUTED),
                    );
                    ui.add_space(6.0);
                    for inst in InstrumentId::ALL {
                        let active = snap.live_instrument == inst;
                        if hud_button(
                            ui,
                            &format!("menu_inst_{}", inst.slug()),
                            inst.short_tag(),
                            Vec2::new(82.0, 30.0),
                            CYAN,
                            active,
                            if active {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            },
                            BtnIcon::None,
                        )
                        .clicked()
                        {
                            actions.push(AppAction::SetLiveInstrument(inst));
                            actions.push(AppAction::AuditionNote(60));
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if hud_button(
                            ui,
                            "menu_quit",
                            "SAIR",
                            Vec2::new(78.0, 30.0),
                            CORAL_RED,
                            false,
                            ButtonVariant::Danger,
                            BtnIcon::None,
                        )
                        .clicked()
                        {
                            actions.push(AppAction::Quit);
                        }
                    });
                },
            );

            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(format!(
                    "CAMERA STANDBY NO MENU  //  GPU NATIVA  //  AUDIO: {}",
                    snap.audio_device_name.to_uppercase()
                ))
                .font(FontId::monospace(9.6))
                .color(TEXT_MUTED),
            );
        },
    );
}

fn draw_hud_status_chip(ui: &mut Ui, text: &str, accent: Color32) {
    let w = (text.len() as f32 * 6.8 + 30.0).max(134.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 25.0), Sense::hover());
    let poly = chamfer_poly(rect, 6.0);
    ui.painter().add(Shape::convex_polygon(
        poly,
        blend_opaque(BG_HUD_PANEL, accent, 0.08),
        Stroke::new(1.0_f32, with_alpha(accent, 95)),
    ));
    ui.painter().rect_filled(
        Rect::from_center_size(Pos2::new(rect.min.x + 12.0, rect.center().y), Vec2::splat(4.5)),
        Rounding::ZERO,
        accent,
    );
    ui.painter().text(
        Pos2::new(rect.min.x + 22.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::monospace(9.8),
        TEXT_SECONDARY,
    );
}

fn jarvis_menu_card(
    ui: &mut Ui,
    id: &str,
    index: &str,
    title: &str,
    desc: &str,
    tag: &str,
    accent: Color32,
    size: Vec2,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id, "hover")),
        resp.hovered(),
        0.13,
    );
    let press_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id, "press")),
        resp.is_pointer_button_down_on(),
        0.08,
    );

    let r = rect.shrink(press_t * 1.6);
    let cut = 12.0;
    let fill = lerp_color(
        BG_HUD_PANEL,
        blend_opaque(BG_HUD_ELEVATED, accent, 0.14),
        hover_t,
    );
    let painter = ui.painter();

    if hover_t > 0.02 {
        painter.add(Shape::convex_polygon(
            chamfer_poly(r.expand(1.5), cut + 0.5),
            Color32::TRANSPARENT,
            Stroke::new(2.4_f32, with_alpha(accent, (hover_t * 42.0) as u8)),
        ));
    }

    paint_hud_panel(painter, r, fill, accent, cut, true);

    // Top scan line illuminates on hover
    if hover_t > 0.05 {
        painter.line_segment(
            [
                Pos2::new(r.min.x + cut + 4.0, r.min.y + 1.0),
                Pos2::new(r.max.x - 4.0, r.min.y + 1.0),
            ],
            Stroke::new(1.8_f32, with_alpha(accent, (hover_t * 230.0) as u8)),
        );
    }

    // Left micro telemetry stripe
    let stripe = Rect::from_min_size(
        Pos2::new(r.min.x + 10.0, r.min.y + 20.0),
        Vec2::new(2.8, r.height() - 40.0),
    );
    painter.rect_filled(stripe, Rounding::ZERO, with_alpha(accent, (155.0 + 100.0 * hover_t) as u8));

    // Index + Title
    painter.text(
        Pos2::new(r.min.x + 24.0, r.min.y + 26.0),
        Align2::LEFT_CENTER,
        format!("{} //", index),
        FontId::monospace(11.5),
        accent,
    );
    painter.text(
        Pos2::new(r.min.x + 66.0, r.min.y + 26.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(16.5),
        TEXT_PRIMARY,
    );

    // Chamfered tag badge top-right
    let tag_w = tag.len() as f32 * 6.3 + 16.0;
    let tag_r = Rect::from_min_size(
        Pos2::new(r.max.x - tag_w - 14.0, r.min.y + 14.0),
        Vec2::new(tag_w, 20.0),
    );
    painter.add(Shape::convex_polygon(
        chamfer_poly(tag_r, 5.0),
        blend_opaque(BG_HUD_SURFACE, accent, 0.20),
        Stroke::new(1.0_f32, with_alpha(accent, 110)),
    ));
    painter.text(
        tag_r.center(),
        Align2::CENTER_CENTER,
        tag,
        FontId::monospace(9.0),
        accent,
    );

    // Description
    let galley = painter.layout(
        desc.to_string(),
        FontId::proportional(12.0),
        if resp.hovered() { TEXT_SECONDARY } else { TEXT_MUTED },
        r.width() - 50.0,
    );
    painter.galley(
        Pos2::new(r.min.x + 24.0, r.min.y + 49.0),
        galley,
        Color32::TRANSPARENT,
    );

    // Crisp vector arrow cue
    paint_btn_icon(
        painter,
        Pos2::new(r.max.x - 24.0 + hover_t * 3.0, r.max.y - 20.0),
        BtnIcon::ArrowRight,
        lerp_color(TEXT_MUTED, CYAN_BRIGHT, hover_t),
    );

    let _ = resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.clicked()
}
