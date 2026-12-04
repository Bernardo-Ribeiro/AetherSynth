use std::f32::consts::{PI, TAU};

use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};

use crate::ui::mozzi3d::{paint_mozzi_3d, paint_mozzi_speech_bubble, MozziMood};
use crate::ui::shapes::paint_harmonic_contours;
use crate::ui::theme::{
    blend_opaque, hud_button, lerp_color, paint_fui_data_card, paint_hud_brackets,
    paint_hud_grid, paint_hud_panel, section_header, with_alpha, AMBER, BG_HUD_PANEL,
    BG_HUD_RECESSED, BG_HUD_SURFACE, BG_VOID, BtnIcon, ButtonVariant, CYAN, CYAN_BRIGHT, EMERALD,
    INDIGO, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::{AppAction, AppScreen, UiSnapshot};

pub struct LessonMeta {
    pub id: &'static str,
    pub chapter: u8,
    pub chapter_title: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub note: &'static str,
    pub mozzi_tip: &'static str,
    pub is_song: bool,
}

pub const LESSONS_CATALOG: &[LessonMeta] = &[
    LessonMeta {
        id: "ch1_l1",
        chapter: 1,
        chapter_title: "CAP. 1 // PRIMEIROS GESTOS",
        title: "Do, Re e Mi",
        subtitle: "1, 2 e 3 dedos para cima",
        note: "Mao direita para cima: 1 dedo toca Do (C), 2 tocam Re (D) e 3 tocam Mi (E).",
        mozzi_tip: "Comecando do zero: levante 1 dedo para cima para tocar Do Maior.",
        is_song: false,
    },
    LessonMeta {
        id: "ch1_l2",
        chapter: 1,
        chapter_title: "CAP. 1 // PRIMEIROS GESTOS",
        title: "Completando as 7 Notas",
        subtitle: "Fa (F), Sol (G), La (A) e Si (B)",
        note: "4 dedos fazem Fa, mao aberta faz Sol, hang-loose faz La e so o polegar faz Si.",
        mozzi_tip: "Repare no polegar: dobrado no Fa e aberto no Sol.",
        is_song: false,
    },
    LessonMeta {
        id: "ch1_l3",
        chapter: 1,
        chapter_title: "CAP. 1 // PRIMEIROS GESTOS",
        title: "Pausas com Punho",
        subtitle: "Alternando acordes e silencio",
        note: "Fechar a mao direita em punho corta o som na hora para dar ritmo entre os acordes.",
        mozzi_tip: "Toque o acorde e feche o punho para cortar o som no tempo certo.",
        is_song: false,
    },
    LessonMeta {
        id: "ch2_l1",
        chapter: 2,
        chapter_title: "CAP. 2 // MAIOR, MENOR E ACIDENTES",
        title: "Maior vs. Menor",
        subtitle: "Cima = Maior, Baixo = Menor",
        note: "Mudar uma nota do acorde altera o clima: mao para cima toca Maior e para baixo toca Menor.",
        mozzi_tip: "Faca La para cima e vire para baixo para ouvir a diferenca.",
        is_song: false,
    },
    LessonMeta {
        id: "ch2_l2",
        chapter: 2,
        chapter_title: "CAP. 2 // MAIOR, MENOR E ACIDENTES",
        title: "Sustenido (#) e Bemol (b)",
        subtitle: "Semitons na horizontal",
        note: "Girar a mao para a direita sobe meio tom (#) e para a esquerda desce meio tom (b).",
        mozzi_tip: "Teclas pretas: direita sobe (#), esquerda desce (b).",
        is_song: false,
    },
    LessonMeta {
        id: "ch3_l1",
        chapter: 3,
        chapter_title: "CAP. 3 // MAO ESQUERDA",
        title: "Filtro de Brilho (Cutoff)",
        subtitle: "Abrir e fechar a mao esquerda",
        note: "Fechar a mao esquerda abafa o som; abrir libera os agudos do sintetizador.",
        mozzi_tip: "Feche a mao esquerda para suavizar e abra devagar para dar brilho.",
        is_song: false,
    },
    LessonMeta {
        id: "ch3_l2",
        chapter: 3,
        chapter_title: "CAP. 3 // MAO ESQUERDA",
        title: "Controlando o BPM",
        subtitle: "Pulsos no ar com a mao esquerda",
        note: "Pulsos para baixo com a mao esquerda ajustam o andamento (BPM) em tempo real.",
        mozzi_tip: "Marque 4 pulsos firmes para baixo com a mao esquerda no seu ritmo.",
        is_song: false,
    },
    LessonMeta {
        id: "song_pop",
        chapter: 4,
        chapter_title: "CAP. 4 // MUSICAS",
        title: "Classico Pop (I-V-vi-IV)",
        subtitle: "C -> G -> Am -> F (2 voltas)",
        note: "Base classica de pop e rock. Toque duas voltas seguidas mantendo o tempo.",
        mozzi_tip: "Sequencia C, G, Am, F em duas voltas. Foque em trocas limpas.",
        is_song: true,
    },
    LessonMeta {
        id: "song_groove",
        chapter: 4,
        chapter_title: "CAP. 4 // MUSICAS",
        title: "Groove Menor (vi-IV-I-V)",
        subtitle: "Am -> F -> C -> G (2 voltas)",
        note: "Mesmos acordes de Do Maior, mas comecando no Am para dar um clima mais dramatico.",
        mozzi_tip: "Comece no La Menor (hang-loose para baixo) sem pressa.",
        is_song: true,
    },
    LessonMeta {
        id: "song_jazz",
        chapter: 4,
        chapter_title: "CAP. 4 // MUSICAS",
        title: "Cafe Jazz (ii-V-I-vi)",
        subtitle: "Dm -> G -> C -> Am",
        note: "Cadencia classica do Jazz e da Bossa Nova: o Dm prepara o G, que resolve no C.",
        mozzi_tip: "Sinta o movimento de Dm para G e depois para C.",
        is_song: true,
    },
    LessonMeta {
        id: "song_epic",
        chapter: 4,
        chapter_title: "CAP. 4 // MUSICAS",
        title: "Progressao em Fa",
        subtitle: "F -> Bb -> Gm -> C",
        note: "Em Fa Maior o Si vira Si Bemol (Bb). Mistura acordes Maiores, Menor e Bemol.",
        mozzi_tip: "Atencao no Bb (polegar para a esquerda) e no Gm (5 dedos para baixo).",
        is_song: true,
    },
];

pub fn paint_vector_star(painter: &Painter, center: Pos2, radius: f32, filled: bool, color: Color32) {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let a = -PI * 0.5 + (i as f32 / 10.0) * TAU;
        let r = if i % 2 == 0 { radius } else { radius * 0.44 };
        pts.push(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r));
    }
    if filled {
        for i in 0..10 {
            let p1 = pts[i];
            let p2 = pts[(i + 1) % 10];
            painter.add(Shape::convex_polygon(
                vec![center, p1, p2],
                color,
                Stroke::NONE,
            ));
        }
    } else {
        pts.push(pts[0]);
        painter.add(Shape::line(pts, Stroke::new(1.1_f32, with_alpha(color, 72))));
    }
}

pub fn draw_academy(
    ui: &mut Ui,
    snap: &UiSnapshot,
    selected_id: &mut String,
    actions: &mut Vec<AppAction>,
) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, Rounding::ZERO, BG_VOID);
    paint_hud_grid(ui.painter(), full, 48.0, 8);
    paint_harmonic_contours(ui.painter(), full, snap.time_sec, snap.bpm, snap.master_energy, INDIGO);
    paint_hud_brackets(ui.painter(), full.shrink(14.0), 14.0, with_alpha(CYAN, 110), 20.0);

    // Focused centered workspace so wide monitors stay cohesive and never sprawl
    let max_w = (full.width() - 36.0).min(1180.0);
    let max_h = (full.height() - 28.0).min(780.0);
    let work = Rect::from_center_size(full.center(), Vec2::new(max_w, max_h));

    if !LESSONS_CATALOG.iter().any(|l| l.id == selected_id.as_str()) {
        *selected_id = LESSONS_CATALOG[0].id.to_string();
    }
    let selected = LESSONS_CATALOG
        .iter()
        .find(|l| l.id == selected_id.as_str())
        .unwrap_or(&LESSONS_CATALOG[0]);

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
                "ac_back",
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
                egui::RichText::new("ACADEMIA // TRILHA DE ESTUDO")
                    .font(FontId::monospace(12.2))
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if hud_button(
                    ui,
                    "ac_profile",
                    &format!("PERFIL · LV.{}", snap.profile.level()),
                    Vec2::new(126.0, 30.0),
                    AMBER,
                    false,
                    ButtonVariant::Tactical,
                    BtnIcon::None,
                )
                .clicked()
                {
                    actions.push(AppAction::SetScreen(AppScreen::Profile));
                }
                if hud_button(
                    ui,
                    "ac_manual",
                    "GUIA SINAIS",
                    Vec2::new(108.0, 30.0),
                    INDIGO,
                    false,
                    ButtonVariant::Ghost,
                    BtnIcon::None,
                )
                .clicked()
                {
                    actions.push(AppAction::SetScreen(AppScreen::HowToPlay));
                }
            });
        },
    );

    let body_top = top_rect.max.y + 12.0;
    let body_h = (work.max.y - body_top).max(260.0);
    let right_w = 352.0_f32.min(work.width() * 0.35);
    let left_w = (work.width() - right_w - 12.0).max(380.0);

    // Left: 2-Column Compact Lesson Grid grouped by Chapter
    let list_rect = Rect::from_min_size(Pos2::new(work.min.x, body_top), Vec2::new(left_w, body_h));
    paint_hud_panel(ui.painter(), list_rect, BG_HUD_PANEL, CYAN, 11.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(list_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            let done_cnt = LESSONS_CATALOG
                .iter()
                .filter(|l| snap.profile.has_completed(l.id))
                .count();
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("{}/{} LICOES CONCLUIDAS", done_cnt, LESSONS_CATALOG.len()))
                        .font(FontId::monospace(10.4))
                        .color(EMERALD),
                );
            });
            ui.add_space(6.0);

            egui::ScrollArea::vertical()
                .id_salt("academy_curriculum_scroll")
                .show(ui, |ui| {
                    let sp = ui.spacing().item_spacing.x;
                    let card_w = ((ui.available_width() - sp - 4.0) * 0.5).max(160.0);

                    for ch in 1..=4u8 {
                        let ch_lessons: Vec<&LessonMeta> =
                            LESSONS_CATALOG.iter().filter(|l| l.chapter == ch).collect();
                        if ch_lessons.is_empty() {
                            continue;
                        }
                        if ch > 1 {
                            ui.add_space(8.0);
                        }
                        let ch_col = match ch {
                            1 => CYAN,
                            2 => INDIGO,
                            3 => EMERALD,
                            _ => AMBER,
                        };
                        section_header(ui, ch_lessons[0].chapter_title, ch_col);
                        ui.add_space(4.0);

                        for pair in ch_lessons.chunks(2) {
                            ui.horizontal(|ui| {
                                for meta in pair {
                                    let is_sel = selected_id.as_str() == meta.id;
                                    let is_done = snap.profile.has_completed(meta.id);
                                    let rec = snap.profile.records.get(meta.id);
                                    let acc = if meta.is_song { AMBER } else { CYAN };

                                    let (r, resp) =
                                        ui.allocate_exact_size(Vec2::new(card_w, 60.0), Sense::click());
                                    let hov_t = ui.ctx().animate_bool_with_time(
                                        ui.make_persistent_id(("ac_card", meta.id)),
                                        resp.hovered(),
                                        0.12,
                                    );
                                    let fill = if is_sel {
                                        blend_opaque(BG_HUD_SURFACE, acc, 0.22)
                                    } else {
                                        lerp_color(BG_HUD_RECESSED, BG_HUD_SURFACE, hov_t)
                                    };
                                    let card_acc = if is_done && !is_sel { EMERALD } else { acc };
                                    paint_fui_data_card(ui.painter(), r, fill, card_acc, is_sel || hov_t > 0.25);

                                    // Left accent bar
                                    ui.painter().rect_filled(
                                        Rect::from_min_size(
                                            Pos2::new(r.min.x + 8.0, r.min.y + 12.0),
                                            Vec2::new(3.0, r.height() - 24.0),
                                        ),
                                        Rounding::ZERO,
                                        if is_done { EMERALD } else if is_sel { acc } else { TEXT_DIM },
                                    );

                                    ui.painter().text(
                                        Pos2::new(r.min.x + 18.0, r.min.y + 20.0),
                                        Align2::LEFT_CENTER,
                                        meta.title,
                                        FontId::proportional(13.2),
                                        TEXT_PRIMARY,
                                    );
                                    ui.painter().text(
                                        Pos2::new(r.min.x + 18.0, r.min.y + 40.0),
                                        Align2::LEFT_CENTER,
                                        meta.subtitle,
                                        FontId::monospace(9.2),
                                        if is_sel { CYAN_BRIGHT } else { TEXT_MUTED },
                                    );

                                    // Stars & Rank on bottom-right / top-right neatly inside card
                                    let stars = rec.map(|x| x.best_stars).unwrap_or(0);
                                    for s_i in 0..3u8 {
                                        let sx = r.max.x - 44.0 + s_i as f32 * 13.0;
                                        paint_vector_star(
                                            ui.painter(),
                                            Pos2::new(sx, r.min.y + 17.0),
                                            4.8,
                                            s_i < stars,
                                            AMBER,
                                        );
                                    }
                                    if let Some(rec) = rec {
                                        let rk_col = match rec.best_rank.as_str() {
                                            "S" => AMBER,
                                            "A" => EMERALD,
                                            "B" => CYAN,
                                            _ => TEXT_SECONDARY,
                                        };
                                        ui.painter().text(
                                            Pos2::new(r.max.x - 14.0, r.min.y + 40.0),
                                            Align2::RIGHT_CENTER,
                                            &rec.best_rank,
                                            FontId::monospace(11.0),
                                            rk_col,
                                        );
                                    }

                                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                                    if resp.clicked() {
                                        *selected_id = meta.id.to_string();
                                    }
                                    if resp.double_clicked() {
                                        actions.push(AppAction::SetScreen(AppScreen::Stage));
                                        actions.push(AppAction::TrainingStart(meta.id.to_string()));
                                    }
                                }
                            });
                            ui.add_space(4.0);
                        }
                    }
                });
        },
    );

    // Right: Focused Mozzi Coach Card + Direct Briefing + Launch Button
    let mentor_rect = Rect::from_min_size(
        Pos2::new(work.max.x - right_w, body_top),
        Vec2::new(right_w, body_h),
    );
    paint_hud_panel(ui.painter(), mentor_rect, BG_HUD_PANEL, CYAN, 11.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(mentor_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "MOZZI // COACH", CYAN);
            ui.add_space(6.0);

            let mw = ui.available_width();
            let (mozzi_r, _) = ui.allocate_exact_size(Vec2::new(mw, 196.0), Sense::hover());
            paint_hud_panel(ui.painter(), mozzi_r, BG_HUD_RECESSED, CYAN, 8.0, false);
            let has_s_rank = snap
                .profile
                .records
                .get(selected.id)
                .map(|r| r.best_rank == "S")
                .unwrap_or(false);
            let mentor_mood = if has_s_rank {
                MozziMood::Proud
            } else if selected.is_song {
                MozziMood::Excited
            } else if selected.chapter == 3 {
                MozziMood::Conducting
            } else {
                MozziMood::Coaching
            };
            paint_mozzi_3d(
                ui.painter(),
                mozzi_r,
                snap.time_sec,
                snap.bpm,
                snap.master_energy,
                mentor_mood,
            );

            ui.add_space(8.0);
            let (bubble_r, _) = ui.allocate_exact_size(Vec2::new(mw, 68.0), Sense::hover());
            paint_mozzi_speech_bubble(
                ui.painter(),
                bubble_r,
                "MOZZI",
                selected.mozzi_tip,
                if selected.is_song { AMBER } else { CYAN },
            );

            ui.add_space(10.0);
            let (th_r, _) = ui.allocate_exact_size(Vec2::new(mw, 88.0), Sense::hover());
            paint_hud_panel(ui.painter(), th_r, BG_HUD_SURFACE, INDIGO, 8.0, false);
            ui.allocate_new_ui(
                egui::UiBuilder::new()
                    .max_rect(th_r.shrink(11.0))
                    .layout(egui::Layout::top_down(egui::Align::LEFT)),
                |ui| {
                    ui.label(
                        egui::RichText::new(selected.title)
                            .font(FontId::proportional(14.0))
                            .color(TEXT_PRIMARY),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(selected.note)
                            .font(FontId::proportional(11.6))
                            .color(TEXT_SECONDARY),
                    );
                },
            );

            if let Some(rec) = snap.profile.records.get(selected.id) {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(format!(
                        "RECORDE: {} PTS  |  {}%  |  RANK {}",
                        rec.best_score, rec.best_accuracy, rec.best_rank
                    ))
                    .font(FontId::monospace(10.0))
                    .color(AMBER),
                );
            }

            ui.add_space(12.0);
            if hud_button(
                ui,
                "ac_start_btn",
                if selected.is_song {
                    "TOCAR MUSICA"
                } else {
                    "INICIAR LICAO"
                },
                Vec2::new(mw, 42.0),
                if selected.is_song { AMBER } else { EMERALD },
                true,
                ButtonVariant::Primary,
                BtnIcon::ArrowRight,
            )
            .clicked()
            {
                actions.push(AppAction::SetScreen(AppScreen::Stage));
                actions.push(AppAction::TrainingStart(selected.id.to_string()));
            }
        },
    );
}
