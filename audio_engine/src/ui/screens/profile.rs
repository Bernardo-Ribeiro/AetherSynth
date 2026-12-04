use eframe::egui::{self, Align2, FontId, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};

use crate::game::profile::AchievementId;
use crate::ui::mozzi3d::{paint_mozzi_3d, MozziMood};
use crate::ui::screens::academy::{paint_vector_star, LESSONS_CATALOG};
use crate::ui::shapes::paint_parametric_diamond_field;
use crate::ui::theme::{
    blend_opaque, chamfer_poly, hud_button, paint_hud_brackets, paint_hud_grid, paint_hud_panel,
    section_header, with_alpha, AMBER, BG_HUD_PANEL, BG_HUD_RECESSED, BG_HUD_SURFACE, BG_VOID,
    BtnIcon, ButtonVariant, CYAN, CYAN_BRIGHT, EMERALD, INDIGO, TEXT_DIM, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::{AppAction, AppScreen, UiSnapshot};

pub fn draw_profile_screen(
    ui: &mut Ui,
    snap: &UiSnapshot,
    name_draft: &mut String,
    actions: &mut Vec<AppAction>,
) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, Rounding::ZERO, BG_VOID);
    paint_hud_grid(ui.painter(), full, 48.0, 8);
    paint_parametric_diamond_field(ui.painter(), full, snap.time_sec, snap.master_energy, AMBER);
    paint_hud_brackets(ui.painter(), full.shrink(14.0), 14.0, with_alpha(AMBER, 110), 20.0);

    // Focused centered container so achievements and leaderboard fill cleanly without empty void
    let max_w = (full.width() - 36.0).min(1180.0);
    let max_h = (full.height() - 28.0).min(780.0);
    let work = Rect::from_center_size(full.center(), Vec2::new(max_w, max_h));

    // Top Header Bar
    let top_rect = Rect::from_min_size(work.min, Vec2::new(work.width(), 46.0));
    paint_hud_panel(ui.painter(), top_rect, BG_HUD_PANEL, CYAN, 10.0, true);
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(top_rect.shrink2(Vec2::new(12.0, 6.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            if hud_button(
                ui,
                "prof_back",
                "MENU",
                Vec2::new(80.0, 30.0),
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
                egui::RichText::new("PERFIL // PROGRESSO E PLACAR")
                    .font(FontId::monospace(12.2))
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if hud_button(
                    ui,
                    "prof_go_ac",
                    "ACADEMIA",
                    Vec2::new(108.0, 30.0),
                    EMERALD,
                    true,
                    ButtonVariant::Primary,
                    BtnIcon::ArrowRight,
                )
                .clicked()
                {
                    actions.push(AppAction::SetScreen(AppScreen::Academy));
                }
            });
        },
    );

    let body_top = top_rect.max.y + 12.0;
    let body_h = (work.max.y - body_top).max(320.0);
    let left_w = 336.0_f32.min(work.width() * 0.34);
    let right_w = (work.width() - left_w - 12.0).max(380.0);

    // Left Column: Player Identity + Mozzi + XP + Career Numbers
    let left_rect = Rect::from_min_size(Pos2::new(work.min.x, body_top), Vec2::new(left_w, body_h));
    paint_hud_panel(ui.painter(), left_rect, BG_HUD_PANEL, AMBER, 11.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(left_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "JOGADOR", AMBER);
            ui.add_space(6.0);

            let w = ui.available_width();
            let (moz_r, _) = ui.allocate_exact_size(Vec2::new(w, 168.0), Sense::hover());
            paint_hud_panel(ui.painter(), moz_r, BG_HUD_RECESSED, AMBER, 8.0, false);
            let profile_mood = if snap.profile.xp > 0 || !snap.profile.lessons_completed.is_empty() {
                MozziMood::Proud
            } else {
                MozziMood::Idle
            };
            paint_mozzi_3d(
                ui.painter(),
                moz_r,
                snap.time_sec,
                snap.bpm,
                snap.master_energy,
                profile_mood,
            );

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let te = egui::TextEdit::singleline(name_draft)
                    .desired_width(w - 84.0)
                    .font(FontId::monospace(12.2));
                ui.add(te);
                if hud_button(
                    ui,
                    "prof_save_name",
                    "SALVAR",
                    Vec2::new(74.0, 26.0),
                    CYAN,
                    false,
                    ButtonVariant::Tactical,
                    BtnIcon::None,
                )
                .clicked()
                {
                    let clean = name_draft.trim();
                    if !clean.is_empty() {
                        actions.push(AppAction::SetPlayerName(clean.to_string()));
                    }
                }
            });

            ui.add_space(10.0);
            let lvl = snap.profile.level();
            let (cur_xp, need_xp, prog) = snap.profile.level_progress();
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("LV.{} · {}", lvl, snap.profile.rank_title().to_uppercase()))
                        .font(FontId::monospace(11.4))
                        .color(AMBER),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{}/{} XP", cur_xp, need_xp))
                            .font(FontId::monospace(9.8))
                            .color(CYAN_BRIGHT),
                    );
                });
            });
            let (xp_bar, _) = ui.allocate_exact_size(Vec2::new(w, 9.0), Sense::hover());
            ui.painter().rect_filled(xp_bar, Rounding::ZERO, BG_HUD_RECESSED);
            ui.painter().rect_filled(
                Rect::from_min_size(xp_bar.min, Vec2::new((xp_bar.width() * prog).max(3.0), xp_bar.height())),
                Rounding::ZERO,
                AMBER,
            );
            ui.painter().rect_stroke(xp_bar, Rounding::ZERO, Stroke::new(0.8_f32, with_alpha(AMBER, 100)));

            ui.add_space(12.0);
            section_header(ui, "RESUMO", CYAN);
            ui.add_space(6.0);

            let stats = [
                ("XP TOTAL", format!("{}", snap.profile.xp), AMBER),
                ("ACORDES", format!("{}", snap.profile.total_chords_hit), CYAN),
                ("MELHOR COMBO", format!("x{}", snap.profile.best_streak), EMERALD),
                (
                    "LICOES",
                    format!("{}/{}", snap.profile.lessons_completed.len(), LESSONS_CATALOG.len()),
                    INDIGO,
                ),
                (
                    "CONQUISTAS",
                    format!("{}/{}", snap.profile.achievements.len(), AchievementId::ALL.len()),
                    AMBER,
                ),
            ];
            for (k, v, col) in stats {
                let (sr, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
                ui.painter().rect_filled(sr, Rounding::ZERO, BG_HUD_SURFACE);
                ui.painter().text(
                    Pos2::new(sr.min.x + 10.0, sr.center().y),
                    Align2::LEFT_CENTER,
                    k,
                    FontId::monospace(9.6),
                    TEXT_MUTED,
                );
                ui.painter().text(
                    Pos2::new(sr.max.x - 10.0, sr.center().y),
                    Align2::RIGHT_CENTER,
                    v,
                    FontId::monospace(11.4),
                    col,
                );
                ui.add_space(3.0);
            }
        },
    );

    // Right Column: Split cleanly into Conquistas (top) + Placar Local (bottom)
    let ach_h = 278.0_f32.min(body_h * 0.50);
    let ach_rect = Rect::from_min_size(
        Pos2::new(work.max.x - right_w, body_top),
        Vec2::new(right_w, ach_h),
    );
    paint_hud_panel(ui.painter(), ach_rect, BG_HUD_PANEL, CYAN, 11.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(ach_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(
                ui,
                &format!("CONQUISTAS ({}/{})", snap.profile.achievements.len(), AchievementId::ALL.len()),
                AMBER,
            );
            ui.add_space(6.0);

            let sp = ui.spacing().item_spacing.x;
            let aw = (ui.available_width() - sp) * 0.5;
            for row in 0..4 {
                ui.horizontal(|ui| {
                    for col_i in 0..2 {
                        let ach = AchievementId::ALL[row * 2 + col_i];
                        let unlocked = snap.profile.achievements.contains(&ach);
                        let (r, _) = ui.allocate_exact_size(Vec2::new(aw, 50.0), Sense::hover());
                        let accent = if unlocked { EMERALD } else { TEXT_DIM };
                        let fill = if unlocked {
                            blend_opaque(BG_HUD_SURFACE, EMERALD, 0.14)
                        } else {
                            BG_HUD_RECESSED
                        };
                        ui.painter().add(Shape::convex_polygon(
                            chamfer_poly(r, 6.0),
                            fill,
                            Stroke::new(0.9_f32, with_alpha(accent, if unlocked { 180 } else { 52 })),
                        ));
                        paint_vector_star(
                            ui.painter(),
                            Pos2::new(r.min.x + 18.0, r.center().y),
                            6.8,
                            unlocked,
                            if unlocked { AMBER } else { TEXT_DIM },
                        );
                        ui.painter().text(
                            Pos2::new(r.min.x + 34.0, r.center().y - 8.0),
                            Align2::LEFT_CENTER,
                            ach.title(),
                            FontId::proportional(12.2),
                            if unlocked { TEXT_PRIMARY } else { TEXT_MUTED },
                        );
                        ui.painter().text(
                            Pos2::new(r.min.x + 34.0, r.center().y + 9.0),
                            Align2::LEFT_CENTER,
                            ach.description(),
                            FontId::proportional(9.8),
                            if unlocked { TEXT_SECONDARY } else { TEXT_DIM },
                        );
                        ui.painter().text(
                            Pos2::new(r.max.x - 10.0, r.min.y + 13.0),
                            Align2::RIGHT_CENTER,
                            format!("+{} XP", ach.xp_reward()),
                            FontId::monospace(8.8),
                            if unlocked { EMERALD } else { TEXT_DIM },
                        );
                    }
                });
                ui.add_space(3.0);
            }
        },
    );

    // Bottom Right Panel: Placar Local
    let lb_top = ach_rect.max.y + 10.0;
    let lb_h = (work.max.y - lb_top).max(140.0);
    let lb_rect = Rect::from_min_size(Pos2::new(work.max.x - right_w, lb_top), Vec2::new(right_w, lb_h));
    paint_hud_panel(ui.painter(), lb_rect, BG_HUD_PANEL, CYAN, 11.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(lb_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "PLACAR // MELHORES PONTUACOES", CYAN);
            ui.add_space(6.0);

            let tw = ui.available_width();
            if snap.profile.leaderboard.is_empty() {
                let er = Rect::from_min_size(
                    ui.cursor().min,
                    Vec2::new(tw, (ui.available_height() - 4.0).max(80.0)),
                );
                paint_hud_panel(ui.painter(), er, BG_HUD_RECESSED, CYAN, 7.0, false);
                ui.painter().text(
                    Pos2::new(er.center().x, er.center().y - 10.0),
                    Align2::CENTER_CENTER,
                    "Nenhuma partida salva ainda.",
                    FontId::proportional(13.0),
                    TEXT_PRIMARY,
                );
                ui.painter().text(
                    Pos2::new(er.center().x, er.center().y + 12.0),
                    Align2::CENTER_CENTER,
                    "Complete qualquer licao ou musica na Academia para entrar no placar.",
                    FontId::monospace(10.0),
                    TEXT_MUTED,
                );
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("profile_lb_scroll")
                    .show(ui, |ui| {
                        for (idx, entry) in snap.profile.leaderboard.iter().take(15).enumerate() {
                            let (rr, _) = ui.allocate_exact_size(Vec2::new(tw, 30.0), Sense::hover());
                            let pos_col = match idx {
                                0 => AMBER,
                                1 => CYAN_BRIGHT,
                                2 => INDIGO,
                                _ => TEXT_MUTED,
                            };
                            ui.painter().add(Shape::convex_polygon(
                                chamfer_poly(rr, 5.0),
                                if idx == 0 {
                                    blend_opaque(BG_HUD_SURFACE, AMBER, 0.12)
                                } else {
                                    BG_HUD_SURFACE
                                },
                                Stroke::new(0.8_f32, with_alpha(pos_col, if idx < 3 { 120 } else { 40 })),
                            ));
                            ui.painter().text(
                                Pos2::new(rr.min.x + 12.0, rr.center().y),
                                Align2::LEFT_CENTER,
                                format!("#{:02}", idx + 1),
                                FontId::monospace(11.0),
                                pos_col,
                            );
                            ui.painter().text(
                                Pos2::new(rr.min.x + 48.0, rr.center().y),
                                Align2::LEFT_CENTER,
                                &entry.player_name,
                                FontId::proportional(12.0),
                                TEXT_PRIMARY,
                            );
                            ui.painter().text(
                                Pos2::new(rr.min.x + 170.0, rr.center().y),
                                Align2::LEFT_CENTER,
                                &entry.lesson_title,
                                FontId::monospace(10.0),
                                TEXT_SECONDARY,
                            );
                            ui.painter().text(
                                Pos2::new(rr.max.x - 135.0, rr.center().y),
                                Align2::RIGHT_CENTER,
                                format!("{} PTS", entry.score),
                                FontId::monospace(11.0),
                                CYAN_BRIGHT,
                            );
                            ui.painter().text(
                                Pos2::new(rr.max.x - 76.0, rr.center().y),
                                Align2::RIGHT_CENTER,
                                format!("{}%", entry.accuracy),
                                FontId::monospace(10.2),
                                EMERALD,
                            );
                            ui.painter().text(
                                Pos2::new(rr.max.x - 18.0, rr.center().y),
                                Align2::RIGHT_CENTER,
                                &entry.rank,
                                FontId::monospace(12.0),
                                if entry.rank == "S" { AMBER } else { TEXT_PRIMARY },
                            );
                            ui.add_space(2.0);
                        }
                    });
            }
        },
    );
}
