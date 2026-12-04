use eframe::egui::{self, Align2, FontId, Pos2, Rect, Rounding, Sense, Ui, Vec2};

use crate::audio::instruments::{InstrumentId, Waveform};
use crate::ui::shapes::paint_harmonic_contours;
use crate::ui::theme::{
    blend_opaque, hud_button, lerp_color, paint_fui_data_card, paint_hud_brackets,
    paint_hud_grid, paint_hud_panel, section_header, with_alpha, AMBER, BG_HUD_PANEL,
    BG_HUD_RECESSED, BG_HUD_SURFACE, BG_VOID, BtnIcon, ButtonVariant, CYAN, CYAN_BRIGHT, EMERALD,
    INDIGO, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::widgets::{paint_direction_arrow, paint_hand_sign_icon};
use crate::ui::{AppAction, AppScreen, UiSnapshot};

const GUIDE_SIGNS: [(&str, &str, usize); 8] = [
    ("Do (C)", "1 dedo", 1),
    ("Re (D)", "2 dedos", 2),
    ("Mi (E)", "3 dedos", 3),
    ("Fa (F)", "4 dedos (sem polegar)", 4),
    ("Sol (G)", "5 dedos abertos", 5),
    ("La (A)", "Hang-loose", 6),
    ("Si (B)", "So o polegar", 7),
    ("Punho", "Corta o som", 0),
];

pub fn draw_how_to_play(ui: &mut Ui, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, Rounding::ZERO, BG_VOID);
    paint_hud_grid(ui.painter(), full, 48.0, 8);
    paint_harmonic_contours(ui.painter(), full, snap.time_sec, snap.bpm, snap.master_energy, CYAN);
    paint_hud_brackets(ui.painter(), full.shrink(14.0), 14.0, with_alpha(CYAN, 110), 20.0);

    // Centered tactical container (prevents stretching across ultra-wide monitors)
    let max_w = (full.width() - 36.0).min(1180.0);
    let max_h = (full.height() - 28.0).min(760.0);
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
                "htp_back",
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
                egui::RichText::new("COMO JOGAR // SINAIS E TIMBRES")
                    .font(FontId::monospace(12.2))
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if hud_button(
                    ui,
                    "htp_stage",
                    "ABRIR PALCO",
                    Vec2::new(130.0, 30.0),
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

    let body_top = top_rect.max.y + 12.0;
    let body_h = (work.max.y - body_top).max(400.0);
    let total_w = work.width();

    // Vertical proportions distributed cleanly across body_h (zero empty void at bottom)
    let signs_h = (body_h * 0.36).clamp(198.0, 236.0);
    let mid_h = (body_h * 0.28).clamp(152.0, 184.0);
    let inst_h = (body_h - signs_h - mid_h - 24.0).max(168.0);

    // 1. SECTION 1: RIGHT HAND SIGNS (4x2 inside one cohesive panel)
    let signs_panel = Rect::from_min_size(Pos2::new(work.min.x, body_top), Vec2::new(total_w, signs_h));
    paint_hud_panel(ui.painter(), signs_panel, BG_HUD_PANEL, CYAN, 11.0, true);
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(signs_panel.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "MAO DIREITA // 7 NOTAS E PUNHO", CYAN);
            ui.add_space(8.0);

            let sp = ui.spacing().item_spacing.x;
            let cols = 4usize;
            let card_w = (ui.available_width() - sp * (cols as f32 - 1.0)) / cols as f32;
            let card_h = ((ui.available_height() - 10.0) * 0.5).clamp(68.0, 88.0);

            for row in 0..2 {
                ui.horizontal(|ui| {
                    for c in 0..cols {
                        let (title, hint, shape_idx) = GUIDE_SIGNS[row * cols + c];
                        let (r, _) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::hover());
                        let acc = if shape_idx == 0 { AMBER } else { CYAN };
                        paint_fui_data_card(ui.painter(), r, BG_HUD_SURFACE, acc, shape_idx == 0);
                        paint_hand_sign_icon(
                            ui.painter(),
                            Pos2::new(r.min.x + 38.0, r.center().y),
                            28.0,
                            shape_idx,
                            "up",
                            acc,
                            false,
                        );
                        ui.painter().text(
                            Pos2::new(r.min.x + 76.0, r.center().y - 10.0),
                            Align2::LEFT_CENTER,
                            title,
                            FontId::proportional(14.2),
                            TEXT_PRIMARY,
                        );
                        ui.painter().text(
                            Pos2::new(r.min.x + 76.0, r.center().y + 10.0),
                            Align2::LEFT_CENTER,
                            hint,
                            FontId::monospace(10.0),
                            TEXT_MUTED,
                        );
                    }
                });
                ui.add_space(4.0);
            }
        },
    );

    // 2. SECTION 2: 3 FOCUSED COLUMNS (Orientation | Left Hand | Quick Start)
    let mid_top = signs_panel.max.y + 12.0;
    let gap = 12.0;
    let col_w = (total_w - gap * 2.0) / 3.0;

    // Col 1: Hand Orientation -> Chord Quality
    let c1_rect = Rect::from_min_size(Pos2::new(work.min.x, mid_top), Vec2::new(col_w, mid_h));
    paint_hud_panel(ui.painter(), c1_rect, BG_HUD_PANEL, AMBER, 10.0, true);
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(c1_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "GIRO DA MAO DIREITA", AMBER);
            ui.add_space(8.0);
            let dirs = [
                ("up", "Para cima", "Maior (C, G, F)", CYAN),
                ("down", "Para baixo", "Menor (Am, Dm)", INDIGO),
                ("right", "Direita", "Sustenido #", AMBER),
                ("left", "Esquerda", "Bemol b", EMERALD),
            ];
            for (d, lbl, desc, col) in dirs {
                let (row_r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
                paint_direction_arrow(
                    ui.painter(),
                    Pos2::new(row_r.min.x + 10.0, row_r.center().y),
                    d,
                    col,
                    7.0,
                );
                ui.painter().text(
                    Pos2::new(row_r.min.x + 28.0, row_r.center().y),
                    Align2::LEFT_CENTER,
                    lbl,
                    FontId::monospace(10.6),
                    TEXT_PRIMARY,
                );
                ui.painter().text(
                    Pos2::new(row_r.max.x - 4.0, row_r.center().y),
                    Align2::RIGHT_CENTER,
                    desc,
                    FontId::proportional(11.4),
                    TEXT_SECONDARY,
                );
            }
        },
    );

    // Col 2: Left Hand Expression
    let c2_rect = Rect::from_min_size(Pos2::new(c1_rect.max.x + gap, mid_top), Vec2::new(col_w, mid_h));
    paint_hud_panel(ui.painter(), c2_rect, BG_HUD_PANEL, INDIGO, 10.0, true);
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(c2_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "MAO ESQUERDA", INDIGO);
            ui.add_space(8.0);
            let items = [
                ("Abrir / Fechar", "Brilho do filtro (Cutoff)"),
                ("Subir / Descer", "Pitch Bend na melodia"),
                ("Pulso p/ baixo", "Marca o tempo (BPM)"),
                ("Tecla Tab", "Abre paineis laterais"),
            ];
            for (k, v) in items {
                let (row_r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
                ui.painter().rect_filled(
                    Rect::from_center_size(Pos2::new(row_r.min.x + 6.0, row_r.center().y), Vec2::splat(4.0)),
                    Rounding::ZERO,
                    CYAN,
                );
                ui.painter().text(
                    Pos2::new(row_r.min.x + 16.0, row_r.center().y),
                    Align2::LEFT_CENTER,
                    k,
                    FontId::monospace(10.4),
                    CYAN_BRIGHT,
                );
                ui.painter().text(
                    Pos2::new(row_r.max.x - 4.0, row_r.center().y),
                    Align2::RIGHT_CENTER,
                    v,
                    FontId::proportional(11.2),
                    TEXT_SECONDARY,
                );
            }
        },
    );

    // Col 3: Quick Workflow on Stage
    let c3_rect = Rect::from_min_size(Pos2::new(c2_rect.max.x + gap, mid_top), Vec2::new(col_w, mid_h));
    paint_hud_panel(ui.painter(), c3_rect, BG_HUD_PANEL, EMERALD, 10.0, true);
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(c3_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "COMO COMECAR", EMERALD);
            ui.add_space(8.0);
            let steps = [
                ("01", "Comece na Academia para aprender sem pressa."),
                ("02", "No palco, use Espaco para gravar e fechar loops."),
                ("03", "Feche o punho direito sempre que quiser silencio."),
            ];
            for (num, txt) in steps {
                let (row_r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
                let badge = Rect::from_min_size(
                    Pos2::new(row_r.min.x, row_r.center().y - 9.0),
                    Vec2::new(26.0, 18.0),
                );
                ui.painter().rect_filled(badge, Rounding::ZERO, BG_HUD_RECESSED);
                ui.painter().text(badge.center(), Align2::CENTER_CENTER, num, FontId::monospace(9.5), EMERALD);
                let g = ui.painter().layout(
                    txt.to_string(),
                    FontId::proportional(11.2),
                    TEXT_SECONDARY,
                    (row_r.width() - 36.0).max(60.0),
                );
                ui.painter().galley(
                    Pos2::new(row_r.min.x + 34.0, row_r.min.y + 3.0),
                    g,
                    egui::Color32::TRANSPARENT,
                );
            }
        },
    );

    // 3. SECTION 3: INTERACTIVE INSTRUMENT TESTER
    let inst_top = mid_top + mid_h + 12.0;
    let inst_rect = Rect::from_min_size(Pos2::new(work.min.x, inst_top), Vec2::new(total_w, inst_h));
    paint_hud_panel(ui.painter(), inst_rect, BG_HUD_PANEL, EMERALD, 11.0, true);
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(inst_rect.shrink(14.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            section_header(ui, "TESTAR TIMBRES // CLIQUE PARA OUVIR", EMERALD);
            ui.add_space(10.0);

            let sp = ui.spacing().item_spacing.x;
            let iw = (ui.available_width() - sp * 4.0) / 5.0;
            let card_h = (ui.available_height() - 48.0).clamp(68.0, 96.0);
            ui.horizontal(|ui| {
                for (idx, inst) in InstrumentId::ALL.iter().enumerate() {
                    let active = snap.live_instrument == *inst;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(iw, card_h), Sense::click());
                    let hov_t = ui.ctx().animate_bool_with_time(
                        ui.make_persistent_id(("htp_inst", inst.slug())),
                        resp.hovered(),
                        0.12,
                    );
                    let fill = if active {
                        blend_opaque(BG_HUD_SURFACE, CYAN, 0.25)
                    } else {
                        lerp_color(BG_HUD_RECESSED, BG_HUD_SURFACE, hov_t)
                    };
                    paint_fui_data_card(ui.painter(), r, fill, CYAN, active || hov_t > 0.25);
                    ui.painter().text(
                        Pos2::new(r.min.x + 12.0, r.min.y + 14.0),
                        Align2::LEFT_CENTER,
                        format!("0{}", idx + 1),
                        FontId::monospace(9.0),
                        if active { CYAN } else { TEXT_MUTED },
                    );
                    ui.painter().text(
                        Pos2::new(r.center().x, r.center().y - 4.0),
                        Align2::CENTER_CENTER,
                        inst.display_name(),
                        FontId::proportional(13.5),
                        TEXT_PRIMARY,
                    );
                    ui.painter().text(
                        Pos2::new(r.center().x, r.center().y + 16.0),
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
                    egui::RichText::new("ONDA (CLASSIC):")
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
                        actions.push(AppAction::SetLiveInstrument(InstrumentId::ClassicSynth));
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
}
