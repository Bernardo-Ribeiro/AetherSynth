use eframe::egui::{self, Align2, FontId, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};

use crate::audio::instruments::{InstrumentId, Waveform};
use crate::ui::theme::{
    blend_opaque, chamfer_poly, hud_button, lerp_color, paint_hud_grid, paint_hud_panel,
    section_header, with_alpha, AMBER, BG_HUD_ELEVATED, BG_HUD_PANEL, BG_HUD_SURFACE, BG_VOID,
    BtnIcon, ButtonVariant, CYAN, CYAN_BRIGHT, EMERALD, INDIGO, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};
use crate::ui::widgets::{paint_direction_arrow, paint_hand_sign_icon};
use crate::ui::{AppAction, AppScreen, UiSnapshot};

const GUIDE_SIGNS: [(&str, &str, usize); 8] = [
    ("Do (C)", "1 dedo (Indicador)", 1),
    ("Re (D)", "2 dedos (Ind + Med)", 2),
    ("Mi (E)", "3 dedos abertos", 3),
    ("Fa (F)", "4 dedos (sem polegar)", 4),
    ("Sol (G)", "5 dedos abertos", 5),
    ("La (A)", "Hang-loose (Pol + Min)", 6),
    ("Si (B)", "Apenas polegar", 7),
    ("Punho", "Silenciar acordes", 0),
];

pub fn draw_how_to_play(ui: &mut Ui, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, Rounding::ZERO, BG_VOID);
    paint_hud_grid(ui.painter(), full, 44.0, 9);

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
                "htp_back",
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
                egui::RichText::new("MANUAL TACTICAL // SINAIS DE PALCO & INSTRUMENTOS")
                    .font(FontId::monospace(12.5))
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if hud_button(
                    ui,
                    "htp_stage",
                    "ABRIR PALCO",
                    Vec2::new(138.0, 32.0),
                    EMERALD,
                    true,
                    ButtonVariant::Primary,
                    BtnIcon::ArrowRight,
                )
                .clicked()
                {
                    actions.push(AppAction::SetScreen(AppScreen::Stage));
                }
            });
        },
    );

    let body = Rect::from_min_max(
        Pos2::new(full.min.x + 14.0, top_rect.max.y + 12.0),
        Pos2::new(full.max.x - 14.0, full.max.y - 14.0),
    );

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(body)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let total_w = ui.available_width();
                let sp = ui.spacing().item_spacing.x;

                section_header(ui, "MAO DIREITA // 7 SINAIS MUSICAIS DE PALCO + PUNHO", CYAN);
                ui.add_space(6.0);

                let cols = 4;
                let card_w = (total_w - sp * (cols as f32 - 1.0)) / cols as f32;
                for row in 0..2 {
                    ui.horizontal(|ui| {
                        for c in 0..cols {
                            let idx = row * cols + c;
                            let (title, hint, shape_idx) = GUIDE_SIGNS[idx];
                            let (r, _) =
                                ui.allocate_exact_size(Vec2::new(card_w, 98.0), Sense::hover());
                            let acc = if shape_idx == 0 { AMBER } else { CYAN };
                            paint_hud_panel(ui.painter(), r, BG_HUD_PANEL, acc, 9.0, false);
                            paint_hand_sign_icon(
                                ui.painter(),
                                Pos2::new(r.min.x + 44.0, r.center().y),
                                33.0,
                                shape_idx,
                                "up",
                                acc,
                                false,
                            );
                            ui.painter().text(
                                Pos2::new(r.min.x + 88.0, r.center().y - 11.0),
                                Align2::LEFT_CENTER,
                                title,
                                FontId::proportional(14.5),
                                TEXT_PRIMARY,
                            );
                            ui.painter().text(
                                Pos2::new(r.min.x + 88.0, r.center().y + 11.0),
                                Align2::LEFT_CENTER,
                                hint,
                                FontId::monospace(10.2),
                                TEXT_MUTED,
                            );
                        }
                    });
                    ui.add_space(4.0);
                }

                ui.add_space(8.0);

                // Section 2: Orientation & Left-Hand Expression (explicit top-down layout!)
                let half_w = (total_w - sp) * 0.5;
                ui.horizontal(|ui| {
                    let (or_rect, _) =
                        ui.allocate_exact_size(Vec2::new(half_w, 162.0), Sense::hover());
                    paint_hud_panel(ui.painter(), or_rect, BG_HUD_PANEL, AMBER, 10.0, true);
                    ui.allocate_new_ui(
                        egui::UiBuilder::new()
                            .max_rect(or_rect.shrink(14.0))
                            .layout(egui::Layout::top_down(egui::Align::LEFT)),
                        |ui| {
                            section_header(ui, "ORIENTACAO DA MAO // QUALIDADE", AMBER);
                            ui.add_space(8.0);
                            let dirs = [
                                ("up", "Para Cima", "Acorde Maior (ex: C, G, F)", CYAN),
                                ("down", "Para Baixo", "Acorde Menor (ex: Am, Dm)", INDIGO),
                                ("right", "Para Direita", "Sustenido # (ex: F#, C#)", AMBER),
                                ("left", "Para Esquerda", "Bemol b (ex: Bb, Eb)", EMERALD),
                            ];
                            for (d, lbl, desc, col) in dirs {
                                let (row_r, _) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 22.0),
                                    Sense::hover(),
                                );
                                paint_direction_arrow(
                                    ui.painter(),
                                    Pos2::new(row_r.min.x + 12.0, row_r.center().y),
                                    d,
                                    col,
                                    7.5,
                                );
                                ui.painter().text(
                                    Pos2::new(row_r.min.x + 32.0, row_r.center().y),
                                    Align2::LEFT_CENTER,
                                    lbl,
                                    FontId::monospace(11.0),
                                    TEXT_PRIMARY,
                                );
                                ui.painter().text(
                                    Pos2::new(row_r.min.x + 148.0, row_r.center().y),
                                    Align2::LEFT_CENTER,
                                    desc,
                                    FontId::proportional(11.6),
                                    TEXT_MUTED,
                                );
                            }
                        },
                    );

                    let (lh_rect, _) =
                        ui.allocate_exact_size(Vec2::new(half_w, 162.0), Sense::hover());
                    paint_hud_panel(ui.painter(), lh_rect, BG_HUD_PANEL, INDIGO, 10.0, true);
                    ui.allocate_new_ui(
                        egui::UiBuilder::new()
                            .max_rect(lh_rect.shrink(14.0))
                            .layout(egui::Layout::top_down(egui::Align::LEFT)),
                        |ui| {
                            section_header(ui, "MAO ESQUERDA // EXPRESSAO & PULSO", INDIGO);
                            ui.add_space(8.0);
                            let items = [
                                ("Abrir / Fechar", "Controla filtro Cutoff (80 Hz -> 14 kHz)"),
                                ("Subir / Descer", "Pitch Bend suave (isolado na melodia)"),
                                ("Pulso Vertical", "Tap-Tempo ao vivo (ajusta BPM)"),
                                ("Paineis HUD", "Clique nas abas laterais ou Tab"),
                            ];
                            for (k, v) in items {
                                let (row_r, _) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 22.0),
                                    Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    Rect::from_center_size(
                                        Pos2::new(row_r.min.x + 6.0, row_r.center().y),
                                        Vec2::splat(4.0),
                                    ),
                                    Rounding::ZERO,
                                    CYAN,
                                );
                                ui.painter().text(
                                    Pos2::new(row_r.min.x + 18.0, row_r.center().y),
                                    Align2::LEFT_CENTER,
                                    k,
                                    FontId::monospace(10.8),
                                    CYAN_BRIGHT,
                                );
                                ui.painter().text(
                                    Pos2::new(row_r.min.x + 144.0, row_r.center().y),
                                    Align2::LEFT_CENTER,
                                    v,
                                    FontId::proportional(11.5),
                                    TEXT_SECONDARY,
                                );
                            }
                        },
                    );
                });

                ui.add_space(12.0);

                // Section 3: Interactive Instrument Preview Rack
                let (inst_rect, _) =
                    ui.allocate_exact_size(Vec2::new(total_w, 174.0), Sense::hover());
                paint_hud_panel(ui.painter(), inst_rect, BG_HUD_PANEL, EMERALD, 10.0, true);
                ui.allocate_new_ui(
                    egui::UiBuilder::new()
                        .max_rect(inst_rect.shrink(14.0))
                        .layout(egui::Layout::top_down(egui::Align::LEFT)),
                    |ui| {
                        section_header(
                            ui,
                            "INSTRUMENTOS ESTEREO // CLIQUE PARA SELECIONAR E OUVIR",
                            EMERALD,
                        );
                        ui.add_space(10.0);

                        let iw = (ui.available_width() - sp * 4.0) / 5.0;
                        ui.horizontal(|ui| {
                            for (idx, inst) in InstrumentId::ALL.iter().enumerate() {
                                let active = snap.live_instrument == *inst;
                                let (r, resp) =
                                    ui.allocate_exact_size(Vec2::new(iw, 74.0), Sense::click());
                                let hov_t = ui.ctx().animate_bool_with_time(
                                    ui.make_persistent_id(("htp_inst", inst.slug())),
                                    resp.hovered(),
                                    0.12,
                                );
                                let fill = if active {
                                    blend_opaque(BG_HUD_SURFACE, CYAN, 0.25)
                                } else {
                                    lerp_color(BG_HUD_SURFACE, BG_HUD_ELEVATED, hov_t)
                                };
                                let stroke_col = if active {
                                    CYAN
                                } else {
                                    lerp_color(with_alpha(CYAN, 65), with_alpha(CYAN, 175), hov_t)
                                };
                                ui.painter().add(Shape::convex_polygon(
                                    chamfer_poly(r, 9.0),
                                    fill,
                                    Stroke::new(if active { 1.4_f32 } else { 1.0_f32 }, stroke_col),
                                ));
                                ui.painter().text(
                                    Pos2::new(r.min.x + 12.0, r.min.y + 13.0),
                                    Align2::LEFT_CENTER,
                                    format!("0{}", idx + 1),
                                    FontId::monospace(9.0),
                                    if active { CYAN } else { TEXT_MUTED },
                                );
                                ui.painter().text(
                                    Pos2::new(r.center().x, r.min.y + 32.0),
                                    Align2::CENTER_CENTER,
                                    inst.display_name(),
                                    FontId::proportional(13.2),
                                    TEXT_PRIMARY,
                                );
                                ui.painter().text(
                                    Pos2::new(r.center().x, r.min.y + 52.0),
                                    Align2::CENTER_CENTER,
                                    inst.subtitle(),
                                    FontId::monospace(9.2),
                                    if active { CYAN_BRIGHT } else { TEXT_MUTED },
                                );
                                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    actions.push(AppAction::SetLiveInstrument(*inst));
                                    actions.push(AppAction::AuditionChord);
                                }
                            }
                        });

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("WAVEFORM (CLASSIC):")
                                    .font(FontId::monospace(9.8))
                                    .color(TEXT_MUTED),
                            );
                            for wf in Waveform::ALL {
                                let act = snap.classic_waveform == wf;
                                if hud_button(
                                    ui,
                                    &format!("htp_wf_{}", wf.label()),
                                    wf.label(),
                                    Vec2::new(72.0, 28.0),
                                    CYAN,
                                    act,
                                    if act {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                    BtnIcon::None,
                                )
                                .clicked()
                                {
                                    actions.push(AppAction::SetWaveform(wf));
                                    actions.push(AppAction::SetLiveInstrument(
                                        InstrumentId::ClassicSynth,
                                    ));
                                    actions.push(AppAction::AuditionNote(64));
                                }
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if hud_button(
                                    ui,
                                    "htp_audition",
                                    "OUVIR ACORDE",
                                    Vec2::new(136.0, 28.0),
                                    EMERALD,
                                    false,
                                    ButtonVariant::Primary,
                                    BtnIcon::MusicWave,
                                )
                                .clicked()
                                {
                                    actions.push(AppAction::AuditionChord);
                                }
                            });
                        });
                    },
                );
            });
        },
    );
}
