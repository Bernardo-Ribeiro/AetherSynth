use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

use crate::audio::instruments::InstrumentId;
use crate::ui::logo::paint_brand_mark;
use crate::ui::theme::{
    lerp_color, paint_glass_rect, with_alpha, AMBER, BG_ELEVATED, BG_OBSIDIAN, BG_SURFACE,
    BORDER_SUBTLE, CORAL_RED, EMERALD, ICE_BLUE, ICE_LIGHT, INDIGO, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};
use crate::ui::{AppAction, AppScreen, UiSnapshot};

pub fn draw_main_menu(ui: &mut Ui, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    let rect = ui.max_rect();
    let painter = ui.painter();

    // Deep obsidian background with subtle ambient radial glow
    painter.rect_filled(rect, Rounding::ZERO, BG_OBSIDIAN);
    let glow_center = Pos2::new(rect.center().x, rect.min.y + rect.height() * 0.24);
    painter.circle_filled(
        glow_center,
        rect.width().min(rect.height()) * 0.42,
        with_alpha(ICE_BLUE, 14),
    );
    painter.circle_filled(
        Pos2::new(rect.center().x + 140.0, rect.min.y + rect.height() * 0.30),
        rect.width().min(rect.height()) * 0.30,
        with_alpha(INDIGO, 12),
    );

    // Subtle acoustic background wave lines
    let t = snap.time_sec;
    for wave_idx in 0..3 {
        let base_y = rect.min.y + rect.height() * (0.28 + wave_idx as f32 * 0.22);
        let mut pts = Vec::with_capacity(64);
        for i in 0..64 {
            let u = i as f32 / 63.0;
            let x = rect.min.x + u * rect.width();
            let y = base_y
                + (u * 7.0 + t * (0.7 + wave_idx as f32 * 0.25) + wave_idx as f32).sin()
                    * (12.0 + wave_idx as f32 * 6.0);
            pts.push(Pos2::new(x, y));
        }
        let col = if wave_idx % 2 == 0 {
            with_alpha(ICE_BLUE, 14)
        } else {
            with_alpha(INDIGO, 12)
        };
        painter.add(egui::Shape::line(pts, Stroke::new(1.2_f32, col)));
    }

    // Centered Hero + Cards container
    let content_w = (rect.width() - 64.0).clamp(540.0, 920.0);
    let content_rect = Rect::from_center_size(
        rect.center(),
        Vec2::new(content_w, (rect.height() - 48.0).min(680.0)),
    );

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(content_rect), |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(12.0);

            // Hero Brand Mark + Wordmark
            let (hero_rect, _) = ui.allocate_exact_size(Vec2::new(content_w, 120.0), Sense::hover());
            let mark_rect = Rect::from_center_size(
                Pos2::new(hero_rect.center().x - 190.0, hero_rect.center().y),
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
                Pos2::new(tx + 132.0, ty),
                Align2::LEFT_CENTER,
                "Synth",
                FontId::proportional(44.0),
                ICE_BLUE,
            );
            ui.painter().text(
                Pos2::new(tx + 2.0, ty + 32.0),
                Align2::LEFT_CENTER,
                "GESTURAL DIGITAL PERFORMANCE INSTRUMENT  •  GPU COCKPIT",
                FontId::monospace(10.8),
                TEXT_MUTED,
            );

            ui.add_space(10.0);

            // Status Badges Row
            ui.horizontal(|ui| {
                let row_w = 560.0_f32.min(content_w);
                ui.add_space(((content_w - row_w) * 0.5).max(0.0));
                draw_status_pill(
                    ui,
                    &format!("RUST DSP  •  {}", snap.buffer_mode),
                    EMERALD,
                    true,
                );
                draw_status_pill(
                    ui,
                    if snap.vision_online {
                        "VISION AI  •  ONLINE"
                    } else {
                        "VISION AI  •  AGUARDANDO"
                    },
                    if snap.vision_online { ICE_BLUE } else { AMBER },
                    snap.vision_online,
                );
                let mlp_pct = (snap.vision.calibration.val_accuracy * 100.0).round() as i32;
                let mlp_txt = if mlp_pct > 0 {
                    format!("MLP 3D  •  {}%", mlp_pct)
                } else {
                    "MLP 3D  •  PRONTO".to_string()
                };
                draw_status_pill(ui, &mlp_txt, INDIGO, true);
            });

            ui.add_space(26.0);

            // Primary Action Grid (2x2 Futuristic Glass Cards)
            let gap = 14.0;
            let card_w = (content_w - gap) * 0.5;
            let card_h = 118.0;

            ui.horizontal(|ui| {
                if menu_card(
                    ui,
                    "card_loop",
                    "LOOP SESSION",
                    "Grave bases harmonicas com sinais de palco, trave o tom pela IA e improvise melodias com 5 instrumentos estereo.",
                    "PALCO PRINCIPAL",
                    ICE_BLUE,
                    Vec2::new(card_w, card_h),
                ) {
                    actions.push(AppAction::SetScreen(AppScreen::Stage));
                    actions.push(AppAction::TrainingStop);
                }
                ui.add_space(gap);
                if menu_card(
                    ui,
                    "card_challenge",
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

            ui.add_space(gap);

            ui.horizontal(|ui| {
                if menu_card(
                    ui,
                    "card_calibrate",
                    "CALIBRAR IA",
                    "Capture 30 amostras da sua propria mao por classe e retreine a Rede Neural MLP em segundos.",
                    "FEW-SHOT LIVE",
                    EMERALD,
                    Vec2::new(card_w, card_h),
                ) {
                    actions.push(AppAction::SetScreen(AppScreen::Calibration));
                }
                ui.add_space(gap);
                if menu_card(
                    ui,
                    "card_howto",
                    "COMO JOGAR & TIMBRES",
                    "Guia visual dos 7 sinais musicais + orientacoes de qualidade e teste interativo dos instrumentos estereo.",
                    "MANUAL + AUDIO",
                    INDIGO,
                    Vec2::new(card_w, card_h),
                ) {
                    actions.push(AppAction::SetScreen(AppScreen::HowToPlay));
                }
            });

            ui.add_space(22.0);

            // Compact Instrument Strip Preview + Quit
            let (strip_rect, _) = ui.allocate_exact_size(Vec2::new(content_w, 52.0), Sense::hover());
            paint_glass_rect(ui.painter(), strip_rect, BG_SURFACE, BORDER_SUBTLE, 12.0);

            ui.allocate_new_ui(
                egui::UiBuilder::new().max_rect(strip_rect.shrink2(Vec2::new(14.0, 8.0))),
                |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.label(
                            egui::RichText::new("TIMBRE LIVE:")
                                .font(FontId::monospace(10.5))
                                .color(TEXT_MUTED),
                        );
                        for inst in InstrumentId::ALL {
                            let active = snap.live_instrument == inst;
                            if crate::ui::theme::tactile_button(
                                ui,
                                &format!("menu_inst_{}", inst.slug()),
                                inst.short_tag(),
                                Vec2::new(78.0, 30.0),
                                ICE_BLUE,
                                active,
                            )
                            .clicked()
                            {
                                actions.push(AppAction::SetLiveInstrument(inst));
                                actions.push(AppAction::AuditionNote(60));
                            }
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::ui::theme::tactile_button(
                                ui,
                                "menu_quit",
                                "SAIR",
                                Vec2::new(82.0, 30.0),
                                CORAL_RED,
                                false,
                            )
                            .clicked()
                            {
                                actions.push(AppAction::Quit);
                            }
                        });
                    });
                },
            );

            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(format!(
                    "Camera desligada no menu (economia de CPU)  •  Resolucao GPU nativa  •  Audio: {}",
                    snap.audio_device_name
                ))
                .font(FontId::monospace(10.0))
                .color(TEXT_MUTED),
            );
        });
    });
}

fn draw_status_pill(ui: &mut Ui, text: &str, accent: Color32, online: bool) {
    let w = (text.len() as f32 * 6.8 + 28.0).max(120.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
    paint_glass_rect(
        ui.painter(),
        rect,
        BG_SURFACE,
        with_alpha(accent, if online { 120 } else { 70 }),
        13.0,
    );
    ui.painter().circle_filled(
        Pos2::new(rect.min.x + 12.0, rect.center().y),
        3.5,
        accent,
    );
    ui.painter().text(
        Pos2::new(rect.min.x + 22.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::monospace(10.0),
        TEXT_SECONDARY,
    );
}

fn menu_card(
    ui: &mut Ui,
    id: &str,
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
        0.15,
    );
    let press_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id, "press")),
        resp.is_pointer_button_down_on(),
        0.10,
    );

    let draw_rect = rect.shrink(press_t * 2.0);
    let fill = lerp_color(BG_SURFACE, BG_ELEVATED, hover_t);
    let border = lerp_color(BORDER_SUBTLE, with_alpha(accent, 210), hover_t);
    let painter = ui.painter();

    if hover_t > 0.02 {
        painter.rect_stroke(
            draw_rect.expand(1.5),
            Rounding::same(15.5),
            Stroke::new(2.0_f32, with_alpha(accent, (hover_t * 50.0) as u8)),
        );
    }
    paint_glass_rect(painter, draw_rect, fill, border, 14.0);

    // Accent bar on left edge
    let bar = Rect::from_min_size(
        Pos2::new(draw_rect.min.x + 10.0, draw_rect.min.y + 18.0),
        Vec2::new(3.5, draw_rect.height() - 36.0),
    );
    painter.rect_filled(bar, Rounding::same(2.0), accent);

    // Tag pill top-right
    let tag_w = tag.len() as f32 * 6.5 + 16.0;
    let tag_r = Rect::from_min_size(
        Pos2::new(draw_rect.max.x - tag_w - 14.0, draw_rect.min.y + 14.0),
        Vec2::new(tag_w, 20.0),
    );
    painter.rect_filled(tag_r, Rounding::same(6.0), with_alpha(accent, 28));
    painter.text(
        tag_r.center(),
        Align2::CENTER_CENTER,
        tag,
        FontId::monospace(9.5),
        accent,
    );

    // Title
    painter.text(
        Pos2::new(draw_rect.min.x + 26.0, draw_rect.min.y + 26.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(18.0),
        TEXT_PRIMARY,
    );

    // Wrapped description
    let galley = painter.layout(
        desc.to_string(),
        FontId::proportional(12.2),
        if resp.hovered() { TEXT_SECONDARY } else { TEXT_MUTED },
        draw_rect.width() - 44.0,
    );
    painter.galley(
        Pos2::new(draw_rect.min.x + 26.0, draw_rect.min.y + 48.0),
        galley,
        Color32::TRANSPARENT,
    );

    // Subtle arrow cue
    painter.text(
        Pos2::new(draw_rect.max.x - 18.0, draw_rect.max.y - 18.0),
        Align2::RIGHT_BOTTOM,
        "→",
        FontId::proportional(16.0),
        lerp_color(TEXT_MUTED, ICE_LIGHT, hover_t),
    );

    let _ = resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.clicked()
}
