use eframe::egui::{self, Align2, FontId, Pos2, Rect, Rounding, Sense, Ui, Vec2};

use crate::audio::instruments::{InstrumentId, Waveform};
use crate::ui::theme::{
    paint_glass_rect, section_header, tactile_button, with_alpha, AMBER, BG_ELEVATED, BG_OBSIDIAN,
    BG_SURFACE, BORDER_SUBTLE, EMERALD, ICE_BLUE, ICE_LIGHT, INDIGO, TEXT_MUTED, TEXT_PRIMARY,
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
    ui.painter().rect_filled(full, Rounding::ZERO, BG_OBSIDIAN);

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
                if tactile_button(ui, "htp_back", "< MENU", Vec2::new(88.0, 32.0), ICE_BLUE, false)
                    .clicked()
                {
                    actions.push(AppAction::SetScreen(AppScreen::MainMenu));
                }
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("COMO TOCAR  •  SINAIS DE PALCO & INSTRUMENTOS")
                        .font(FontId::proportional(15.0))
                        .color(TEXT_PRIMARY)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if tactile_button(
                        ui,
                        "htp_stage",
                        "ABRIR PALCO →",
                        Vec2::new(132.0, 32.0),
                        EMERALD,
                        true,
                    )
                    .clicked()
                    {
                        actions.push(AppAction::SetScreen(AppScreen::Stage));
                    }
                });
            });
        },
    );

    let body = Rect::from_min_max(
        Pos2::new(full.min.x + 14.0, top_rect.max.y + 12.0),
        Pos2::new(full.max.x - 14.0, full.max.y - 14.0),
    );

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(body), |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            let total_w = ui.available_width();

            // Section 1: 7 Stage Signs + Fist
            section_header(ui, "MAO DIREITA — 7 SINAIS MUSICAIS DE PALCO + PUNHO", ICE_BLUE);
            ui.add_space(8.0);

            let cols = 4;
            let gap = 10.0;
            let card_w = (total_w - gap * (cols as f32 - 1.0)) / cols as f32;
            for row in 0..2 {
                ui.horizontal(|ui| {
                    for c in 0..cols {
                        let idx = row * cols + c;
                        let (title, hint, shape_idx) = GUIDE_SIGNS[idx];
                        let (r, _) =
                            ui.allocate_exact_size(Vec2::new(card_w, 108.0), Sense::hover());
                        let acc = if shape_idx == 0 { AMBER } else { ICE_BLUE };
                        paint_glass_rect(ui.painter(), r, BG_SURFACE, BORDER_SUBTLE, 12.0);
                        paint_hand_sign_icon(
                            ui.painter(),
                            Pos2::new(r.min.x + 44.0, r.center().y),
                            36.0,
                            shape_idx,
                            "up",
                            acc,
                            false,
                        );
                        ui.painter().text(
                            Pos2::new(r.min.x + 88.0, r.center().y - 12.0),
                            Align2::LEFT_CENTER,
                            title,
                            FontId::proportional(15.5),
                            TEXT_PRIMARY,
                        );
                        ui.painter().text(
                            Pos2::new(r.min.x + 88.0, r.center().y + 12.0),
                            Align2::LEFT_CENTER,
                            hint,
                            FontId::proportional(11.5),
                            TEXT_MUTED,
                        );
                        if c < cols - 1 {
                            ui.add_space(gap);
                        }
                    }
                });
                ui.add_space(gap);
            }

            ui.add_space(8.0);

            // Section 2: Orientation & Left-Hand Expression
            let half_w = (total_w - 14.0) * 0.5;
            ui.horizontal(|ui| {
                // Orientations
                let (or_rect, _) = ui.allocate_exact_size(Vec2::new(half_w, 152.0), Sense::hover());
                paint_glass_rect(ui.painter(), or_rect, BG_SURFACE, BORDER_SUBTLE, 14.0);
                ui.allocate_new_ui(
                    egui::UiBuilder::new().max_rect(or_rect.shrink(14.0)),
                    |ui| {
                        section_header(ui, "ORIENTACAO DA MAO (QUALIDADE / ACIDENTE)", AMBER);
                        ui.add_space(10.0);
                        let dirs = [
                            ("up", "Para Cima", "Acorde Maior (ex: C, G, F)", ICE_BLUE),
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
                                8.0,
                            );
                            ui.painter().text(
                                Pos2::new(row_r.min.x + 32.0, row_r.center().y),
                                Align2::LEFT_CENTER,
                                lbl,
                                FontId::proportional(12.5),
                                TEXT_PRIMARY,
                            );
                            ui.painter().text(
                                Pos2::new(row_r.min.x + 140.0, row_r.center().y),
                                Align2::LEFT_CENTER,
                                desc,
                                FontId::proportional(11.8),
                                TEXT_MUTED,
                            );
                        }
                    },
                );

                ui.add_space(14.0);

                // Left hand expression
                let (lh_rect, _) = ui.allocate_exact_size(Vec2::new(half_w, 152.0), Sense::hover());
                paint_glass_rect(ui.painter(), lh_rect, BG_SURFACE, BORDER_SUBTLE, 14.0);
                ui.allocate_new_ui(
                    egui::UiBuilder::new().max_rect(lh_rect.shrink(14.0)),
                    |ui| {
                        section_header(ui, "MAO ESQUERDA — EXPRESSAO & PULSO RITMICO", INDIGO);
                        ui.add_space(10.0);
                        let items = [
                            ("Abrir / Fechar Mao", "Controla o filtro Cutoff (80 Hz -> 14 kHz)"),
                            ("Subir / Descer Mao", "Pitch Bend suave (isolado na melodia)"),
                            ("Pulso Vertical Rapido", "Tap-Tempo ao vivo (ajusta BPM sem desafinar)"),
                            ("Paineis Recuaveis", "Clique nas abas laterais para modo Palco Limpo"),
                        ];
                        for (k, v) in items {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("• {}", k))
                                        .font(FontId::proportional(12.2))
                                        .color(ICE_LIGHT)
                                        .strong(),
                                );
                                ui.label(
                                    egui::RichText::new(v)
                                        .font(FontId::proportional(11.8))
                                        .color(TEXT_SECONDARY),
                                );
                            });
                        }
                    },
                );
            });

            ui.add_space(14.0);

            // Section 3: Interactive Instrument Studio Preview
            let (inst_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, 170.0), Sense::hover());
            paint_glass_rect(ui.painter(), inst_rect, BG_SURFACE, BORDER_SUBTLE, 14.0);
            ui.allocate_new_ui(
                egui::UiBuilder::new().max_rect(inst_rect.shrink(14.0)),
                |ui| {
                    section_header(
                        ui,
                        "INSTRUMENTOS ESTEREO (CLIQUE PARA SELECIONAR E OUVIR)",
                        EMERALD,
                    );
                    ui.add_space(10.0);

                    let iw = (ui.available_width() - 32.0) / 5.0;
                    ui.horizontal(|ui| {
                        for inst in InstrumentId::ALL {
                            let active = snap.live_instrument == inst;
                            let (r, resp) =
                                ui.allocate_exact_size(Vec2::new(iw, 74.0), Sense::click());
                            paint_glass_rect(
                                ui.painter(),
                                r,
                                if active {
                                    with_alpha(ICE_BLUE, 46)
                                } else {
                                    BG_ELEVATED
                                },
                                if active { ICE_BLUE } else { BORDER_SUBTLE },
                                10.0,
                            );
                            ui.painter().text(
                                Pos2::new(r.center().x, r.min.y + 24.0),
                                Align2::CENTER_CENTER,
                                inst.display_name(),
                                FontId::proportional(13.5),
                                TEXT_PRIMARY,
                            );
                            ui.painter().text(
                                Pos2::new(r.center().x, r.min.y + 46.0),
                                Align2::CENTER_CENTER,
                                inst.subtitle(),
                                FontId::monospace(9.5),
                                if active { ICE_LIGHT } else { TEXT_MUTED },
                            );
                            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                actions.push(AppAction::SetLiveInstrument(inst));
                                actions.push(AppAction::AuditionChord);
                            }
                        }
                    });

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("FORMA DE ONDA (CLASSIC SYNTH):")
                                .font(FontId::monospace(10.5))
                                .color(TEXT_MUTED),
                        );
                        for wf in Waveform::ALL {
                            if tactile_button(
                                ui,
                                &format!("htp_wf_{}", wf.label()),
                                wf.label(),
                                Vec2::new(76.0, 28.0),
                                ICE_BLUE,
                                snap.classic_waveform == wf,
                            )
                            .clicked()
                            {
                                actions.push(AppAction::SetWaveform(wf));
                                actions.push(AppAction::SetLiveInstrument(InstrumentId::ClassicSynth));
                                actions.push(AppAction::AuditionNote(64));
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if tactile_button(
                                ui,
                                "htp_audition",
                                "♪ OUVIR ACORDE",
                                Vec2::new(136.0, 28.0),
                                EMERALD,
                                false,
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
    });
}
