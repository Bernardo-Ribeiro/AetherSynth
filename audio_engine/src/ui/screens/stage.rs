use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2,
};

use crate::audio::instruments::{InstrumentId, Waveform};
use crate::ui::camera_feed::CameraTextureFeed;
use crate::ui::logo::paint_brand_mark;
use crate::ui::theme::{
    ease_out_quint, lerp_color, paint_glass_rect, section_header, segmented_toggle,
    tactile_button, with_alpha, AMBER, BG_ELEVATED, BG_GLASS, BG_OBSIDIAN, BG_OVERLAY_DARK,
    BG_SURFACE, BORDER_SUBTLE, CORAL_RED, EMERALD, ICE_BLUE, ICE_LIGHT, INDIGO, TEXT_DIM,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::widgets::{
    cutoff_radial_knob, paint_direction_arrow, paint_hand_sign_icon, paint_oscilloscope,
    pitch_bend_bar, sleek_param_slider, vu_meter_row,
};
use crate::ui::{AppAction, AppScreen, PanelState, UiSnapshot};

// Must match vision_ai/vision_worker.py normalized pad geometry
const PAD_X0: f32 = 0.04;
const PAD_X1: f32 = 0.96;
const PAD_Y0: f32 = 0.04;
const PAD_Y1: f32 = 0.24;

const HAND_CONNECTIONS: [(usize, usize); 23] = [
    (0, 1), (1, 2), (2, 3), (3, 4),
    (0, 5), (5, 6), (6, 7), (7, 8),
    (0, 9), (9, 10), (10, 11), (11, 12),
    (0, 13), (13, 14), (14, 15), (15, 16),
    (0, 17), (17, 18), (18, 19), (19, 20),
    (5, 9), (9, 13), (13, 17),
];

pub fn fit_aspect_rect(container: Rect, aspect: f32) -> Rect {
    let cw = container.width().max(1.0);
    let ch = container.height().max(1.0);
    let cur = cw / ch;
    let (w, h) = if cur > aspect {
        (ch * aspect, ch)
    } else {
        (cw, cw / aspect)
    };
    Rect::from_center_size(container.center(), Vec2::new(w, h))
}

pub fn paint_camera_surface(
    painter: &Painter,
    cam_rect: Rect,
    cam: &CameraTextureFeed,
    snap: &UiSnapshot,
    pulse_glow: f32,
) {
    let rounding = Rounding::same(14.0);
    painter.rect_filled(cam_rect, rounding, Color32::from_rgb(10, 12, 18));

    if let Some(ref tex) = cam.texture {
        let uv = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
        let mut mesh = egui::Mesh::with_texture(tex.id());
        mesh.add_rect_with_uv(cam_rect, uv, Color32::WHITE);
        painter.add(egui::Shape::mesh(mesh));

        // Subtle obsidian top & bottom gradient scrims so HUD overlays always pass contrast
        let top_scrim = Rect::from_min_size(
            cam_rect.min,
            Vec2::new(cam_rect.width(), cam_rect.height() * 0.28),
        );
        painter.rect_filled(top_scrim, Rounding::same(14.0), with_alpha(BG_OBSIDIAN, 92));
    } else {
        // Sleek Obsidian radar grid placeholder while camera boots or when offline
        let step = 42.0;
        let mut x = cam_rect.min.x + step;
        while x < cam_rect.max.x {
            painter.line_segment(
                [Pos2::new(x, cam_rect.min.y), Pos2::new(x, cam_rect.max.y)],
                Stroke::new(0.7_f32, with_alpha(ICE_BLUE, 14)),
            );
            x += step;
        }
        let mut y = cam_rect.min.y + step;
        while y < cam_rect.max.y {
            painter.line_segment(
                [Pos2::new(cam_rect.min.x, y), Pos2::new(cam_rect.max.x, y)],
                Stroke::new(0.7_f32, with_alpha(ICE_BLUE, 14)),
            );
            y += step;
        }

        let msg = if let Some(ref err) = snap.vision.camera_error {
            err.as_str()
        } else if !snap.vision_online {
            "Aguardando Vision AI Worker (python vision_worker.py)..."
        } else {
            "Inicializando camera 640x360 @ 60 FPS..."
        };
        painter.text(
            cam_rect.center(),
            Align2::CENTER_CENTER,
            msg,
            FontId::monospace(13.0),
            TEXT_MUTED,
        );
    }

    // Beat-reactive Liquid Glass frame rim
    let border_col = lerp_color(
        with_alpha(ICE_BLUE, 72),
        with_alpha(ICE_LIGHT, 210),
        pulse_glow.clamp(0.0, 1.0),
    );
    painter.rect_stroke(cam_rect, rounding, Stroke::new(1.4_f32, border_col));
}

pub fn paint_hand_skeleton(
    painter: &Painter,
    cam_rect: Rect,
    landmarks: &[[f32; 2]],
    color: Color32,
) {
    if landmarks.len() < 21 {
        return;
    }
    let to_screen = |lm: [f32; 2]| -> Pos2 {
        Pos2::new(
            cam_rect.min.x + lm[0].clamp(0.0, 1.0) * cam_rect.width(),
            cam_rect.min.y + lm[1].clamp(0.0, 1.0) * cam_rect.height(),
        )
    };

    let pts: Vec<Pos2> = landmarks.iter().map(|&lm| to_screen(lm)).collect();

    // Soft glow behind bones
    for &(a, b) in &HAND_CONNECTIONS {
        painter.line_segment([pts[a], pts[b]], Stroke::new(3.6_f32, with_alpha(color, 52)));
    }
    for &(a, b) in &HAND_CONNECTIONS {
        painter.line_segment([pts[a], pts[b]], Stroke::new(1.5_f32, color));
    }

    for (i, &pt) in pts.iter().enumerate() {
        if matches!(i, 4 | 8 | 12 | 16 | 20) {
            painter.circle_filled(pt, 4.0, TEXT_PRIMARY);
            painter.circle_stroke(pt, 6.2, Stroke::new(1.4_f32, color));
        } else {
            painter.circle_filled(pt, 2.3, color);
        }
    }
}

pub fn draw_stage(
    ui: &mut Ui,
    snap: &UiSnapshot,
    cam: &CameraTextureFeed,
    panels: &mut PanelState,
    actions: &mut Vec<AppAction>,
) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, Rounding::ZERO, BG_OBSIDIAN);

    let pad = 12.0;
    let top_h = 48.0;
    let bottom_h = 104.0;

    // 1. TOP HUD BAR
    let top_rect = Rect::from_min_size(
        Pos2::new(full.min.x + pad, full.min.y + 8.0),
        Vec2::new(full.width() - pad * 2.0, top_h),
    );
    draw_top_bar(ui, top_rect, snap, panels, actions);

    // 2. BOTTOM STAGE DOCK (Loop Timeline + Controls)
    let bottom_rect = Rect::from_min_size(
        Pos2::new(full.min.x + pad, full.max.y - bottom_h - 10.0),
        Vec2::new(full.width() - pad * 2.0, bottom_h),
    );
    draw_bottom_dock(ui, bottom_rect, snap, actions);

    // 3. MIDDLE STAGE ROW: [Collapsible Left Panel] | [Large Central Camera] | [Collapsible Right Panel]
    let mid_top = top_rect.max.y + 10.0;
    let mid_bot = bottom_rect.min.y - 10.0;
    let mid_h = (mid_bot - mid_top).max(200.0);

    // Smooth ease-out panel width animations (220ms, interruptible)
    let raw_l = ui
        .ctx()
        .animate_bool_with_time(ui.make_persistent_id("stage_panel_left"), panels.left_open, 0.22);
    let raw_r = ui
        .ctx()
        .animate_bool_with_time(ui.make_persistent_id("stage_panel_right"), panels.right_open, 0.22);
    let t_left = ease_out_quint(raw_l);
    let t_right = ease_out_quint(raw_r);

    let max_left_w = 262.0_f32.min(full.width() * 0.24);
    let max_right_w = 272.0_f32.min(full.width() * 0.25);
    let cur_left_w = max_left_w * t_left;
    let cur_right_w = max_right_w * t_right;

    let left_gap = if cur_left_w > 2.0 { 10.0 * t_left } else { 0.0 };
    let right_gap = if cur_right_w > 2.0 { 10.0 * t_right } else { 0.0 };

    // Left Collapsible Panel
    if cur_left_w > 12.0 {
        let left_rect = Rect::from_min_size(
            Pos2::new(full.min.x + pad, mid_top),
            Vec2::new(cur_left_w, mid_h),
        );
        draw_left_panel(ui, left_rect, snap, t_left, actions);
    }

    // Right Collapsible Panel
    if cur_right_w > 12.0 {
        let right_rect = Rect::from_min_size(
            Pos2::new(full.max.x - pad - cur_right_w, mid_top),
            Vec2::new(cur_right_w, mid_h),
        );
        draw_right_panel(ui, right_rect, snap, t_right, actions);
    }

    // Large Central Camera Stage Container
    let center_x0 = full.min.x + pad + cur_left_w + left_gap;
    let center_x1 = full.max.x - pad - cur_right_w - right_gap;
    let center_container = Rect::from_min_max(
        Pos2::new(center_x0, mid_top),
        Pos2::new(center_x1.max(center_x0 + 200.0), mid_bot),
    );
    draw_central_camera_stage(ui, center_container, cam, snap, panels, actions);
}

fn draw_top_bar(
    ui: &mut Ui,
    rect: Rect,
    snap: &UiSnapshot,
    panels: &mut PanelState,
    actions: &mut Vec<AppAction>,
) {
    paint_glass_rect(ui.painter(), rect, BG_SURFACE, BORDER_SUBTLE, 12.0);

    ui.allocate_new_ui(
        egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(10.0, 6.0))),
        |ui| {
            ui.horizontal_centered(|ui| {
                // Compact brand mark
                let (mark_r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                paint_brand_mark(ui.painter(), mark_r, snap.time_sec, snap.master_energy, false);

                if tactile_button(ui, "top_menu", "< MENU", Vec2::new(76.0, 30.0), ICE_BLUE, false)
                    .clicked()
                {
                    actions.push(AppAction::SetScreen(AppScreen::MainMenu));
                }

                // Toggle Left Panel button
                if tactile_button(
                    ui,
                    "top_toggle_left",
                    if panels.left_open { "◀ EXPRESSAO" } else { "EXPRESSAO ▶" },
                    Vec2::new(104.0, 30.0),
                    INDIGO,
                    panels.left_open,
                )
                .clicked()
                {
                    panels.left_open = !panels.left_open;
                }

                ui.add_space(6.0);

                // Key / Scale Badge
                if snap.vision.free_play {
                    if tactile_button(
                        ui,
                        "top_freeplay",
                        "FREE PLAY • CROMATICA",
                        Vec2::new(178.0, 30.0),
                        AMBER,
                        true,
                    )
                    .clicked()
                    {
                        actions.push(AppAction::SetFreePlay(false));
                    }
                } else if let Some(ref dk) = snap.vision.detected_key {
                    if dk.locked {
                        let txt = format!("TOM: {} ({}%)", dk.key_name, (dk.confidence * 100.0).round() as i32);
                        let (kr, _) = ui.allocate_exact_size(Vec2::new(196.0, 30.0), Sense::hover());
                        paint_glass_rect(
                            ui.painter(),
                            kr,
                            with_alpha(EMERALD, 34),
                            EMERALD,
                            8.0,
                        );
                        ui.painter().text(
                            kr.center(),
                            Align2::CENTER_CENTER,
                            txt,
                            FontId::monospace(11.0),
                            EMERALD,
                        );
                    } else {
                        draw_scale_button(ui, snap, actions);
                    }
                } else {
                    draw_scale_button(ui, snap, actions);
                }

                ui.add_space(6.0);

                // Pulsing BPM readout
                let (bpm_r, _) = ui.allocate_exact_size(Vec2::new(98.0, 30.0), Sense::hover());
                let pulse = snap.vision.pulse_glow;
                paint_glass_rect(
                    ui.painter(),
                    bpm_r,
                    BG_ELEVATED,
                    lerp_color(BORDER_SUBTLE, AMBER, pulse),
                    8.0,
                );
                let dot_r = 4.0 + pulse * 2.5;
                ui.painter().circle_filled(
                    Pos2::new(bpm_r.min.x + 14.0, bpm_r.center().y),
                    dot_r,
                    if pulse > 0.15 { AMBER } else { ICE_BLUE },
                );
                ui.painter().text(
                    Pos2::new(bpm_r.min.x + 26.0, bpm_r.center().y),
                    Align2::LEFT_CENTER,
                    format!("{} BPM", snap.bpm.round() as i32),
                    FontId::monospace(11.5),
                    TEXT_PRIMARY,
                );

                // Right side: Toggle Right Panel + Telemetry
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Telemetry pill (UI FPS / CAM FPS / DSP)
                    let tel_txt = format!(
                        "UI {:>2} | CAM {:>2} | {}V",
                        snap.ui_fps.round() as i32,
                        snap.vision.cam_fps.round() as i32,
                        snap.active_voices
                    );
                    let (tr, _) = ui.allocate_exact_size(Vec2::new(158.0, 28.0), Sense::hover());
                    paint_glass_rect(ui.painter(), tr, BG_ELEVATED, BORDER_SUBTLE, 8.0);
                    ui.painter().circle_filled(
                        Pos2::new(tr.min.x + 11.0, tr.center().y),
                        3.5,
                        if snap.vision_online { EMERALD } else { AMBER },
                    );
                    ui.painter().text(
                        Pos2::new(tr.min.x + 20.0, tr.center().y),
                        Align2::LEFT_CENTER,
                        tel_txt,
                        FontId::monospace(10.0),
                        TEXT_SECONDARY,
                    );

                    ui.add_space(6.0);

                    if tactile_button(
                        ui,
                        "top_toggle_right",
                        if panels.right_open { "RACK ▶" } else { "◀ RACK" },
                        Vec2::new(86.0, 30.0),
                        ICE_BLUE,
                        panels.right_open,
                    )
                    .clicked()
                    {
                        panels.right_open = !panels.right_open;
                    }
                });
            });
        },
    );
}

fn draw_scale_button(ui: &mut Ui, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    let short = snap
        .vision
        .scale_name
        .split('(')
        .next()
        .unwrap_or("Do Maior")
        .trim();
    let lbl = format!("ESCALA: {}", if short.is_empty() { "Do Maior" } else { short });
    if tactile_button(ui, "top_scale", &lbl, Vec2::new(178.0, 30.0), ICE_BLUE, false).clicked() {
        actions.push(AppAction::CycleScale);
    }
}

fn draw_left_panel(
    ui: &mut Ui,
    rect: Rect,
    snap: &UiSnapshot,
    anim_t: f32,
    actions: &mut Vec<AppAction>,
) {
    paint_glass_rect(ui.painter(), rect, BG_SURFACE, BORDER_SUBTLE, 14.0);
    if anim_t < 0.65 {
        return;
    }

    let inner = rect.shrink(12.0);
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("left_panel_scroll")
            .show(ui, |ui| {
                // If Training Mode is active, dock the Training Card cleanly right here!
                if snap.vision.training.active {
                    draw_training_sidebar_card(ui, snap, actions);
                    ui.add_space(12.0);
                }

                section_header(ui, "EXPRESSAO • MAO ESQUERDA", INDIGO);
                ui.add_space(6.0);

                // Radial Cutoff Knob
                ui.vertical_centered(|ui| {
                    let mut c = snap.cutoff;
                    if cutoff_radial_knob(ui, &mut c, 124.0) {
                        actions.push(AppAction::SetCutoff(c));
                    }
                });

                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("PITCH BEND (MELODIA)")
                        .font(FontId::monospace(10.0))
                        .color(TEXT_MUTED),
                );
                pitch_bend_bar(ui, snap.pitch_bend);

                ui.add_space(10.0);
                section_header(ui, "EFEITOS & MORPHING", ICE_BLUE);
                ui.add_space(6.0);

                let mut morph = snap.morph;
                if sleek_param_slider(ui, "MORPH -> PAD", &mut morph, 0.0, 1.0, INDIGO) {
                    actions.push(AppAction::SetMorph(morph));
                }
                ui.add_space(4.0);

                let mut res = snap.resonance;
                if sleek_param_slider(ui, "RESSONANCIA", &mut res, 0.0, 0.88, ICE_BLUE) {
                    actions.push(AppAction::SetResonance(res));
                }
                ui.add_space(4.0);

                let mut rev = snap.reverb_mix;
                if sleek_param_slider(ui, "REVERB ESPACIAL", &mut rev, 0.0, 0.72, EMERALD) {
                    actions.push(AppAction::SetReverbMix(rev));
                }
                ui.add_space(4.0);

                let mut del = snap.delay_mix;
                if sleek_param_slider(ui, "DELAY SYNC (BPM)", &mut del, 0.0, 0.70, AMBER) {
                    actions.push(AppAction::SetDelayMix(del));
                }
                ui.add_space(4.0);

                let mut vol = snap.volume;
                if sleek_param_slider(ui, "VOLUME MASTER", &mut vol, 0.0, 1.15, TEXT_PRIMARY) {
                    actions.push(AppAction::SetVolume(vol));
                }
            });
    });
}

fn draw_training_sidebar_card(ui: &mut Ui, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    let tr = &snap.vision.training;
    let celebrating = tr.phase == "CELEBRATING";
    let border = if celebrating {
        EMERALD
    } else if tr.feedback_type == "warning" {
        AMBER
    } else {
        ICE_BLUE
    };

    let w = ui.available_width();
    let (card_r, _) = ui.allocate_exact_size(Vec2::new(w, 224.0), Sense::hover());
    paint_glass_rect(
        ui.painter(),
        card_r,
        if celebrating {
            Color32::from_rgb(16, 36, 28)
        } else {
            BG_ELEVATED
        },
        border,
        12.0,
    );

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(card_r.shrink(10.0)), |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("MODO TREINO")
                    .font(FontId::monospace(10.5))
                    .color(if celebrating { EMERALD } else { AMBER })
                    .strong(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if tactile_button(ui, "tr_next", "PROX >", Vec2::new(62.0, 22.0), AMBER, false)
                    .clicked()
                {
                    actions.push(AppAction::TrainingNext);
                }
            });
        });

        ui.label(
            egui::RichText::new(format!(
                "{}  •  {} PTS  •  {}%",
                tr.song_title, tr.score, tr.accuracy
            ))
            .font(FontId::monospace(9.5))
            .color(EMERALD),
        );

        ui.add_space(4.0);

        // Progression chord pills
        if !tr.steps.is_empty() {
            let gap = 4.0;
            let pw = ((ui.available_width() - gap * (tr.steps.len() as f32 - 1.0))
                / tr.steps.len() as f32)
                .max(24.0);
            ui.horizontal(|ui| {
                for (idx, cifra) in tr.steps.iter().enumerate() {
                    let (pr, _) = ui.allocate_exact_size(Vec2::new(pw, 22.0), Sense::hover());
                    let is_cur = idx == tr.current_step;
                    let is_done = idx < tr.current_step;
                    let (bg, bd, tc) = if is_cur && celebrating {
                        (with_alpha(EMERALD, 65), EMERALD, EMERALD)
                    } else if is_cur {
                        (with_alpha(ICE_BLUE, 55), ICE_BLUE, TEXT_PRIMARY)
                    } else if is_done {
                        (with_alpha(EMERALD, 25), with_alpha(EMERALD, 110), TEXT_SECONDARY)
                    } else {
                        (BG_SURFACE, BORDER_SUBTLE, TEXT_MUTED)
                    };
                    paint_glass_rect(ui.painter(), pr, bg, bd, 5.0);
                    ui.painter().text(
                        pr.center(),
                        Align2::CENTER_CENTER,
                        cifra,
                        FontId::monospace(10.5),
                        tc,
                    );
                }
            });
        }

        ui.add_space(6.0);

        // Icon + Target Instruction
        if let Some(ref st) = tr.display_step {
            let (row_r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 90.0), Sense::hover());
            let icon_box = Rect::from_min_size(row_r.min, Vec2::new(82.0, 88.0));
            paint_glass_rect(
                ui.painter(),
                icon_box,
                BG_SURFACE,
                if celebrating { EMERALD } else { BORDER_SUBTLE },
                10.0,
            );
            paint_hand_sign_icon(
                ui.painter(),
                icon_box.center(),
                32.0,
                st.shape_idx,
                &st.arrow_dir,
                ICE_BLUE,
                celebrating,
            );

            let tx = icon_box.max.x + 10.0;
            if celebrating {
                ui.painter().text(
                    Pos2::new(tx, row_r.min.y + 20.0),
                    Align2::LEFT_CENTER,
                    "ACERTOU!",
                    FontId::proportional(17.0),
                    EMERALD,
                );
                ui.painter().text(
                    Pos2::new(tx, row_r.min.y + 44.0),
                    Align2::LEFT_CENTER,
                    format!("Sinal {} ok!", st.cifra),
                    FontId::proportional(12.5),
                    TEXT_PRIMARY,
                );
                let pb = Rect::from_min_max(
                    Pos2::new(tx, row_r.max.y - 16.0),
                    Pos2::new(row_r.max.x - 2.0, row_r.max.y - 8.0),
                );
                ui.painter().rect_filled(pb, Rounding::same(4.0), BG_SURFACE);
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        pb.min,
                        Vec2::new(pb.width() * tr.celebration_progress.clamp(0.0, 1.0), pb.height()),
                    ),
                    Rounding::same(4.0),
                    EMERALD,
                );
            } else {
                ui.painter().text(
                    Pos2::new(tx, row_r.min.y + 18.0),
                    Align2::LEFT_CENTER,
                    format!("FACA: {}", st.cifra),
                    FontId::proportional(18.0),
                    TEXT_PRIMARY,
                );
                ui.painter().text(
                    Pos2::new(tx, row_r.min.y + 42.0),
                    Align2::LEFT_CENTER,
                    &st.shape_hint,
                    FontId::proportional(11.0),
                    ICE_LIGHT,
                );
                paint_direction_arrow(
                    ui.painter(),
                    Pos2::new(tx + 8.0, row_r.min.y + 66.0),
                    &st.arrow_dir,
                    AMBER,
                    7.0,
                );
                let dir_lbl = match st.arrow_dir.as_str() {
                    "up" => "Cima (Maior)",
                    "down" => "Baixo (Menor)",
                    "right" => "Direita (#)",
                    "left" => "Esquerda (b)",
                    _ => "",
                };
                ui.painter().text(
                    Pos2::new(tx + 22.0, row_r.min.y + 66.0),
                    Align2::LEFT_CENTER,
                    dir_lbl,
                    FontId::monospace(10.0),
                    AMBER,
                );
            }
        }

        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(&tr.feedback_message)
                .font(FontId::proportional(10.5))
                .color(if celebrating { EMERALD } else { TEXT_SECONDARY }),
        );
    });
}

fn draw_right_panel(
    ui: &mut Ui,
    rect: Rect,
    snap: &UiSnapshot,
    anim_t: f32,
    actions: &mut Vec<AppAction>,
) {
    paint_glass_rect(ui.painter(), rect, BG_SURFACE, BORDER_SUBTLE, 14.0);
    if anim_t < 0.65 {
        return;
    }

    let inner = rect.shrink(12.0);
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("right_panel_scroll")
            .show(ui, |ui| {
                section_header(ui, "INSTRUMENTO LIVE / MELODIA", ICE_BLUE);
                ui.add_space(6.0);

                let full_w = ui.available_width();
                for inst in InstrumentId::ALL {
                    let active = snap.live_instrument == inst;
                    let (r, resp) =
                        ui.allocate_exact_size(Vec2::new(full_w, 34.0), Sense::click());
                    let hov = resp.hovered();
                    paint_glass_rect(
                        ui.painter(),
                        r,
                        if active {
                            with_alpha(ICE_BLUE, 44)
                        } else if hov {
                            Color32::from_rgb(28, 34, 48)
                        } else {
                            BG_ELEVATED
                        },
                        if active { ICE_BLUE } else { BORDER_SUBTLE },
                        8.0,
                    );
                    ui.painter().text(
                        Pos2::new(r.min.x + 10.0, r.center().y - 5.0),
                        Align2::LEFT_CENTER,
                        inst.display_name(),
                        FontId::proportional(12.5),
                        if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
                    );
                    ui.painter().text(
                        Pos2::new(r.min.x + 10.0, r.center().y + 8.0),
                        Align2::LEFT_CENTER,
                        inst.subtitle(),
                        FontId::monospace(8.8),
                        if active { ICE_LIGHT } else { TEXT_DIM },
                    );
                    if active {
                        ui.painter().circle_filled(
                            Pos2::new(r.max.x - 12.0, r.center().y),
                            3.5,
                            ICE_BLUE,
                        );
                    }
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        actions.push(AppAction::SetLiveInstrument(inst));
                    }
                    ui.add_space(2.0);
                }

                // Classic Synth Waveform chips when Classic is selected on either slot
                if snap.live_instrument == InstrumentId::ClassicSynth
                    || snap.chord_instrument == InstrumentId::ClassicSynth
                {
                    ui.add_space(4.0);
                    let chip_w = (full_w - 12.0) * 0.25;
                    ui.horizontal(|ui| {
                        for wf in Waveform::ALL {
                            if tactile_button(
                                ui,
                                &format!("rp_wf_{}", wf.label()),
                                wf.label(),
                                Vec2::new(chip_w, 24.0),
                                ICE_BLUE,
                                snap.classic_waveform == wf,
                            )
                            .clicked()
                            {
                                actions.push(AppAction::SetWaveform(wf));
                            }
                        }
                    });
                }

                ui.add_space(10.0);
                section_header(ui, "INSTRUMENTO BASE / ACORDES", INDIGO);
                ui.add_space(6.0);

                // Compact 5-pill selector for Chord/Base layer
                let pill_w = (full_w - 16.0) / 5.0;
                ui.horizontal(|ui| {
                    for inst in InstrumentId::ALL {
                        let active = snap.chord_instrument == inst;
                        if tactile_button(
                            ui,
                            &format!("rp_ch_{}", inst.slug()),
                            inst.short_tag(),
                            Vec2::new(pill_w, 26.0),
                            INDIGO,
                            active,
                        )
                        .clicked()
                        {
                            actions.push(AppAction::SetChordInstrument(inst));
                        }
                    }
                });

                ui.add_space(6.0);
                let half = (full_w - 8.0) * 0.5;
                ui.horizontal(|ui| {
                    if tactile_button(
                        ui,
                        "rp_aud_note",
                        "♪ TESTAR LIVE",
                        Vec2::new(half, 26.0),
                        ICE_BLUE,
                        false,
                    )
                    .clicked()
                    {
                        actions.push(AppAction::AuditionNote(64));
                    }
                    if tactile_button(
                        ui,
                        "rp_aud_chord",
                        "♪ TESTAR BASE",
                        Vec2::new(half, 26.0),
                        INDIGO,
                        false,
                    )
                    .clicked()
                    {
                        actions.push(AppAction::AuditionChord);
                    }
                });

                ui.add_space(12.0);
                section_header(ui, "CAMADAS & METERS (STEREO)", EMERALD);
                ui.add_space(4.0);
                vu_meter_row(ui, "CHORD", snap.level_chord, INDIGO);
                vu_meter_row(ui, "MELODY", snap.level_melody, AMBER);
                vu_meter_row(ui, "LIVE", snap.level_live, ICE_BLUE);
                vu_meter_row(ui, "OUT L", snap.peak_l, EMERALD);
                vu_meter_row(ui, "OUT R", snap.peak_r, EMERALD);

                ui.add_space(10.0);
                paint_oscilloscope(ui, &snap.scope, 78.0, snap.vision.pulse_glow);
            });
    });
}

fn draw_central_camera_stage(
    ui: &mut Ui,
    container: Rect,
    cam: &CameraTextureFeed,
    snap: &UiSnapshot,
    panels: &mut PanelState,
    actions: &mut Vec<AppAction>,
) {
    let cam_rect = fit_aspect_rect(container, 16.0 / 9.0);
    paint_camera_surface(ui.painter(), cam_rect, cam, snap, snap.vision.pulse_glow);

    // 1. Holographic Melody Pads along top of camera viewport (exact normalized match with Python)
    let notes = &snap.vision.scale_notes;
    if !notes.is_empty() {
        let melody_mode = snap.vision.right_mode == "MELODY";
        let px0 = cam_rect.min.x + cam_rect.width() * PAD_X0;
        let px1 = cam_rect.min.x + cam_rect.width() * PAD_X1;
        let py0 = cam_rect.min.y + cam_rect.height() * PAD_Y0;
        let py1 = cam_rect.min.y + cam_rect.height() * PAD_Y1;
        let n = notes.len();
        let gap = 6.0;
        let pad_w = ((px1 - px0) - gap * (n as f32 - 1.0)) / n as f32;
        let pad_h = (py1 - py0).max(40.0);

        for (i, &midi) in notes.iter().enumerate() {
            let rx = px0 + i as f32 * (pad_w + gap);
            let pad_r = Rect::from_min_size(Pos2::new(rx, py0), Vec2::new(pad_w, pad_h));
            let resp = ui.interact(
                pad_r,
                ui.make_persistent_id(("holo_pad", i, midi)),
                Sense::click(),
            );
            if resp.clicked() {
                actions.push(AppAction::AuditionNote(midi));
            }

            let is_active = snap.vision.active_note == Some(midi);
            let is_chord_tone = snap.vision.active_chord_tones.contains(&(midi % 12));

            let (fill, border) = if is_active {
                (with_alpha(ICE_BLUE, 130), TEXT_PRIMARY)
            } else if is_chord_tone {
                (
                    with_alpha(AMBER, if melody_mode { 62 } else { 32 }),
                    with_alpha(AMBER, if melody_mode { 225 } else { 130 }),
                )
            } else {
                (
                    with_alpha(BG_GLASS, if melody_mode { 170 } else { 105 }),
                    with_alpha(ICE_BLUE, if melody_mode { 85 } else { 42 }),
                )
            };

            paint_glass_rect(ui.painter(), pad_r, fill, border, 10.0);

            if is_chord_tone {
                ui.painter().circle_filled(
                    Pos2::new(pad_r.max.x - 10.0, pad_r.min.y + 10.0),
                    3.5,
                    AMBER,
                );
            }

            let label = snap
                .vision
                .scale_labels
                .get(i)
                .map(|s| s.as_str())
                .unwrap_or("?");
            ui.painter().text(
                pad_r.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(if n > 9 { 12.5 } else { 16.5 }),
                if is_active || melody_mode {
                    TEXT_PRIMARY
                } else {
                    TEXT_SECONDARY
                },
            );
        }
    }

    // 2. Native-resolution Vector Hand Skeletons + Wrist HUD Badges
    for hand in &snap.vision.hands {
        let col = if hand.is_right { ICE_BLUE } else { INDIGO };
        paint_hand_skeleton(ui.painter(), cam_rect, &hand.landmarks, col);

        if hand.landmarks.len() >= 21 {
            // Fingertip targeting reticle in Melody mode
            if hand.is_right && snap.vision.right_mode == "MELODY" {
                let tip = Pos2::new(
                    cam_rect.min.x + hand.landmarks[8][0] * cam_rect.width(),
                    cam_rect.min.y + hand.landmarks[8][1] * cam_rect.height(),
                );
                let pulse_r = 12.0 + snap.vision.pulse_glow * 4.0;
                ui.painter().circle_stroke(tip, pulse_r, Stroke::new(1.5_f32, ICE_BLUE));
                ui.painter().circle_filled(tip, 2.5, TEXT_PRIMARY);
            }

            // Minimal frosted wrist badge
            let wx = cam_rect.min.x + hand.landmarks[0][0] * cam_rect.width();
            let wy = (cam_rect.min.y + hand.landmarks[0][1] * cam_rect.height() + 26.0)
                .clamp(cam_rect.min.y + 92.0, cam_rect.max.y - 34.0);

            if hand.is_right {
                if snap.vision.right_mode == "CHORD" {
                    if let Some(ref det) = snap.vision.chord_det {
                        let txt = format!(
                            "{}  ({}%)",
                            det.chord_label,
                            (det.confidence * 100.0).round() as i32
                        );
                        let bw = (txt.len() as f32 * 7.2 + 44.0).max(150.0);
                        let br = Rect::from_center_size(Pos2::new(wx, wy), Vec2::new(bw, 28.0));
                        paint_glass_rect(ui.painter(), br, BG_OVERLAY_DARK, ICE_BLUE, 8.0);
                        ui.painter().text(
                            Pos2::new(br.min.x + 12.0, br.center().y),
                            Align2::LEFT_CENTER,
                            txt,
                            FontId::monospace(11.0),
                            TEXT_PRIMARY,
                        );
                        if det.arrow_dir != "none" {
                            paint_direction_arrow(
                                ui.painter(),
                                Pos2::new(br.max.x - 16.0, br.center().y),
                                &det.arrow_dir,
                                AMBER,
                                6.5,
                            );
                        }
                    }
                } else {
                    let br = Rect::from_center_size(Pos2::new(wx, wy), Vec2::new(160.0, 26.0));
                    paint_glass_rect(ui.painter(), br, BG_OVERLAY_DARK, ICE_BLUE, 8.0);
                    ui.painter().text(
                        br.center(),
                        Align2::CENTER_CENTER,
                        if snap.vision.free_play {
                            "MELODIA • LIVRE"
                        } else {
                            "MELODIA • NO TOM"
                        },
                        FontId::monospace(10.5),
                        TEXT_PRIMARY,
                    );
                }
            } else {
                let txt = format!(
                    "CUTOFF {}% | {} BPM",
                    (snap.cutoff * 100.0).round() as i32,
                    snap.bpm.round() as i32
                );
                let br = Rect::from_center_size(Pos2::new(wx, wy), Vec2::new(186.0, 26.0));
                paint_glass_rect(ui.painter(), br, BG_OVERLAY_DARK, INDIGO, 8.0);
                ui.painter().text(
                    br.center(),
                    Align2::CENTER_CENTER,
                    txt,
                    FontId::monospace(10.5),
                    TEXT_PRIMARY,
                );
            }
        }
    }

    // 3. Sleek Edge Collapse / Expand Handles on Left & Right borders of the Stage
    let handle_h = 56.0;
    let handle_w = 22.0;

    let left_handle = Rect::from_min_size(
        Pos2::new(cam_rect.min.x + 6.0, cam_rect.center().y - handle_h * 0.5),
        Vec2::new(handle_w, handle_h),
    );
    if edge_collapse_handle(ui, "edge_left", left_handle, panels.left_open, true, INDIGO) {
        panels.left_open = !panels.left_open;
    }

    let right_handle = Rect::from_min_size(
        Pos2::new(
            cam_rect.max.x - handle_w - 6.0,
            cam_rect.center().y - handle_h * 0.5,
        ),
        Vec2::new(handle_w, handle_h),
    );
    if edge_collapse_handle(ui, "edge_right", right_handle, panels.right_open, false, ICE_BLUE) {
        panels.right_open = !panels.right_open;
    }

    // Subtle bottom-left active instrument readout when panels are collapsed
    if !panels.right_open {
        let chip = Rect::from_min_size(
            Pos2::new(cam_rect.min.x + 14.0, cam_rect.max.y - 34.0),
            Vec2::new(260.0, 24.0),
        );
        paint_glass_rect(ui.painter(), chip, BG_OVERLAY_DARK, BORDER_SUBTLE, 7.0);
        ui.painter().text(
            chip.center(),
            Align2::CENTER_CENTER,
            format!(
                "BASE: {}  •  LIVE: {}",
                snap.chord_instrument.short_tag(),
                snap.live_instrument.short_tag()
            ),
            FontId::monospace(10.0),
            ICE_LIGHT,
        );
    }
}

fn edge_collapse_handle(
    ui: &mut Ui,
    id: &str,
    rect: Rect,
    is_open: bool,
    is_left_side: bool,
    accent: Color32,
) -> bool {
    let resp = ui.interact(rect, ui.make_persistent_id(id), Sense::click());
    let hov = resp.hovered();
    let painter = ui.painter();

    paint_glass_rect(
        painter,
        rect,
        if hov {
            with_alpha(accent, 70)
        } else {
            with_alpha(BG_OVERLAY_DARK, 175)
        },
        if hov { accent } else { BORDER_SUBTLE },
        8.0,
    );

    let glyph = match (is_left_side, is_open) {
        (true, true) => "◀",
        (true, false) => "▶",
        (false, true) => "▶",
        (false, false) => "◀",
    };
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(11.0),
        if hov { TEXT_PRIMARY } else { TEXT_MUTED },
    );

    let _ = resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.clicked()
}

fn draw_bottom_dock(ui: &mut Ui, rect: Rect, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    paint_glass_rect(ui.painter(), rect, BG_SURFACE, BORDER_SUBTLE, 14.0);

    let inner = rect.shrink2(Vec2::new(14.0, 8.0));

    // Row 1: Sample-accurate 60+ FPS Loop Session Timeline
    let tl_rect = Rect::from_min_size(inner.min, Vec2::new(inner.width(), 36.0));
    draw_loop_timeline(ui.painter(), tl_rect, snap);

    // Row 2: Performance Transport Controls
    let dock_rect = Rect::from_min_max(
        Pos2::new(inner.min.x, tl_rect.max.y + 8.0),
        inner.max,
    );
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(dock_rect), |ui| {
        ui.horizontal_centered(|ui| {
            let (loop_lbl, loop_acc, loop_act) = match snap.loop_state {
                1 => ("■ FECHAR LOOP", EMERALD, true),
                2 => ("+ OVERDUB", AMBER, false),
                3 => ("■ PARAR OVERDUB", AMBER, true),
                _ => ("● GRAVAR BASE", CORAL_RED, false),
            };

            if tactile_button(ui, "dock_loop", loop_lbl, Vec2::new(152.0, 36.0), loop_acc, loop_act)
                .clicked()
            {
                actions.push(AppAction::LoopToggle);
            }

            if tactile_button(ui, "dock_clear", "LIMPAR", Vec2::new(82.0, 36.0), TEXT_MUTED, false)
                .clicked()
            {
                actions.push(AppAction::LoopClear);
            }

            ui.add_space(6.0);

            let is_melody = snap.vision.right_mode == "MELODY";
            if let Some(new_melody) = segmented_toggle(
                ui,
                "dock_mode",
                "ACORDES",
                "MELODIA",
                is_melody,
                Vec2::new(186.0, 36.0),
                ICE_BLUE,
            ) {
                actions.push(AppAction::SetRightMode(if new_melody {
                    "MELODY".to_string()
                } else {
                    "CHORD".to_string()
                }));
            }

            ui.add_space(6.0);

            if tactile_button(
                ui,
                "dock_free",
                "FREE PLAY",
                Vec2::new(102.0, 36.0),
                AMBER,
                snap.vision.free_play,
            )
            .clicked()
            {
                actions.push(AppAction::SetFreePlay(!snap.vision.free_play));
            }

            if tactile_button(
                ui,
                "dock_train",
                "TREINO",
                Vec2::new(90.0, 36.0),
                AMBER,
                snap.vision.training.active,
            )
            .clicked()
            {
                actions.push(AppAction::TrainingToggle);
            }

            if tactile_button(
                ui,
                "dock_cal",
                "CALIBRAR IA",
                Vec2::new(108.0, 36.0),
                EMERALD,
                false,
            )
            .clicked()
            {
                actions.push(AppAction::SetScreen(AppScreen::Calibration));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if tactile_button(
                    ui,
                    "dock_panic",
                    "SILENCIAR",
                    Vec2::new(102.0, 36.0),
                    CORAL_RED,
                    false,
                )
                .clicked()
                {
                    actions.push(AppAction::AllNotesOff);
                }
            });
        });
    });
}

fn draw_loop_timeline(painter: &Painter, rect: Rect, snap: &UiSnapshot) {
    let (border, state_lbl, state_col) = match snap.loop_state {
        1 => (CORAL_RED, "GRAVANDO BASE", CORAL_RED),
        2 => (EMERALD, "LOOP TOCANDO", EMERALD),
        3 => (AMBER, "OVERDUB MELODIA", AMBER),
        _ => (BORDER_SUBTLE, "LOOP VAZIO", TEXT_MUTED),
    };

    paint_glass_rect(painter, rect, BG_ELEVATED, border, 9.0);

    // State indicator
    painter.circle_filled(Pos2::new(rect.min.x + 14.0, rect.center().y), 4.5, state_col);
    painter.text(
        Pos2::new(rect.min.x + 26.0, rect.center().y),
        Align2::LEFT_CENTER,
        state_lbl,
        FontId::monospace(10.5),
        state_col,
    );

    let track = Rect::from_min_max(
        Pos2::new(rect.min.x + 158.0, rect.min.y + 5.0),
        Pos2::new(rect.max.x - 78.0, rect.max.y - 5.0),
    );
    painter.rect_filled(track, Rounding::same(6.0), BG_SURFACE);

    let loop_len = snap.loop_len_beats;
    let beat_pos = snap.beat_pos;

    if loop_len >= 4.0 {
        // Beat grid lines
        let total_beats = loop_len.round() as i32;
        for b in 1..total_beats {
            let x = track.min.x + (b as f32 / loop_len) * track.width();
            let bar_line = b % 4 == 0;
            painter.line_segment(
                [Pos2::new(x, track.min.y + 2.0), Pos2::new(x, track.max.y - 2.0)],
                Stroke::new(
                    if bar_line { 1.2 } else { 0.7_f32 },
                    with_alpha(TEXT_DIM, if bar_line { 110 } else { 45 }),
                ),
            );
        }

        // Chord blocks (prefer Python mirror labels, fallback to Rust snapshot)
        if !snap.vision.mirror_chords.is_empty() {
            for ev in &snap.vision.mirror_chords {
                let sx = track.min.x + (ev.start_beat / loop_len).clamp(0.0, 1.0) * track.width();
                let ex = track.min.x
                    + ((ev.start_beat + ev.duration_beats) / loop_len).clamp(0.0, 1.0)
                        * track.width();
                if ex > sx + 3.0 {
                    let br = Rect::from_min_max(
                        Pos2::new(sx + 1.5, track.min.y + 2.5),
                        Pos2::new(ex - 1.5, track.max.y - 2.5),
                    );
                    painter.rect(
                        br,
                        Rounding::same(4.0),
                        with_alpha(ICE_BLUE, 48),
                        Stroke::new(1.0_f32, with_alpha(ICE_BLUE, 190)),
                    );
                    painter.text(
                        Pos2::new(br.min.x + 6.0, br.center().y),
                        Align2::LEFT_CENTER,
                        &ev.short_label,
                        FontId::monospace(10.5),
                        TEXT_PRIMARY,
                    );
                }
            }
        } else {
            const CIFRAS: [&str; 12] = [
                "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
            ];
            for &(sb, dur, root, qual) in &snap.rust_loop_chords {
                let sx = track.min.x + (sb / loop_len).clamp(0.0, 1.0) * track.width();
                let ex = track.min.x + ((sb + dur) / loop_len).clamp(0.0, 1.0) * track.width();
                if ex > sx + 3.0 {
                    let br = Rect::from_min_max(
                        Pos2::new(sx + 1.5, track.min.y + 2.5),
                        Pos2::new(ex - 1.5, track.max.y - 2.5),
                    );
                    let lbl = format!(
                        "{}{}",
                        CIFRAS[(root % 12) as usize],
                        if qual == 1 { "m" } else { "" }
                    );
                    painter.rect(
                        br,
                        Rounding::same(4.0),
                        with_alpha(ICE_BLUE, 48),
                        Stroke::new(1.0_f32, with_alpha(ICE_BLUE, 190)),
                    );
                    painter.text(
                        Pos2::new(br.min.x + 6.0, br.center().y),
                        Align2::LEFT_CENTER,
                        lbl,
                        FontId::monospace(10.5),
                        TEXT_PRIMARY,
                    );
                }
            }
        }

        // Smooth 60+ FPS Playhead
        let play_x = track.min.x + ((beat_pos % loop_len) / loop_len) * track.width();
        painter.line_segment(
            [
                Pos2::new(play_x, track.min.y - 2.0),
                Pos2::new(play_x, track.max.y + 2.0),
            ],
            Stroke::new(2.2_f32, EMERALD),
        );
        painter.text(
            Pos2::new(rect.max.x - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{:.1}/{}", beat_pos + 1.0, loop_len.round() as i32),
            FontId::monospace(10.5),
            TEXT_SECONDARY,
        );
    } else if snap.loop_state == 1 {
        painter.text(
            Pos2::new(track.min.x + 12.0, track.center().y),
            Align2::LEFT_CENTER,
            "Gravando acordes ao vivo... Clique em [FECHAR LOOP] no final da progressao.",
            FontId::proportional(11.5),
            CORAL_RED,
        );
        painter.text(
            Pos2::new(rect.max.x - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{:.1}b", beat_pos),
            FontId::monospace(10.5),
            CORAL_RED,
        );
    } else {
        painter.text(
            Pos2::new(track.min.x + 12.0, track.center().y),
            Align2::LEFT_CENTER,
            "Clique em [● GRAVAR BASE] ou pressione [ESPACO] para criar um loop harmonico",
            FontId::proportional(11.5),
            TEXT_MUTED,
        );
        painter.text(
            Pos2::new(rect.max.x - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            "0/4",
            FontId::monospace(10.5),
            TEXT_DIM,
        );
    }
}
