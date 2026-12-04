use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2,
};

use crate::audio::instruments::{InstrumentId, Waveform};
use crate::ui::camera_feed::CameraTextureFeed;
use crate::ui::logo::paint_brand_mark;
use crate::ui::mozzi3d::{paint_mozzi_3d, paint_mozzi_speech_bubble, MozziMood};
use crate::ui::screens::academy::paint_vector_star;
use crate::ui::shapes::paint_parametric_diamond_field;
use crate::ui::theme::{
    blend_opaque, chamfer_poly, ease_out_quint, hud_button, lerp_color, paint_btn_icon,
    paint_fui_callout, paint_fui_data_card, paint_hud_brackets, paint_hud_grid, paint_hud_panel,
    paint_radial_glow, rgba_pm, section_header, segmented_toggle, with_alpha, AMBER,
    BG_HUD_ELEVATED, BG_HUD_OVERLAY, BG_HUD_PANEL, BG_HUD_RECESSED, BG_HUD_SURFACE, BG_VOID,
    BtnIcon, ButtonVariant, CORAL_RED, CYAN, CYAN_BRIGHT, EMERALD, INDIGO, TEXT_DIM, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::widgets::{
    cutoff_radial_knob, hud_ruler_slider, paint_direction_arrow, paint_hand_sign_icon,
    paint_oscilloscope, paint_scanner_reticle, pitch_bend_bar, vu_meter_row,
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
    painter.rect_filled(cam_rect, Rounding::same(2.0), BG_HUD_RECESSED);

    if let Some(ref tex) = cam.texture {
        let uv = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
        let mut mesh = egui::Mesh::with_texture(tex.id());
        mesh.add_rect_with_uv(cam_rect, uv, Color32::WHITE);
        painter.add(Shape::mesh(mesh));

        // Subtle dark top scrim so holographic pads always stay razor sharp over bright rooms
        let top_scrim = Rect::from_min_size(
            cam_rect.min,
            Vec2::new(cam_rect.width(), cam_rect.height() * 0.27),
        );
        painter.rect_filled(top_scrim, Rounding::ZERO, rgba_pm(4, 9, 14, 105));
    } else {
        // J.A.R.V.I.S. Holographic Optical Scanner Standby Viewport
        paint_hud_grid(painter, cam_rect, 38.0, 16);
        paint_radial_glow(painter, cam_rect.center(), cam_rect.height() * 0.42, rgba_pm(0, 229, 255, 20));
        paint_scanner_reticle(
            painter,
            cam_rect.center(),
            (cam_rect.height() * 0.26).clamp(64.0, 130.0),
            snap.time_sec,
        );

        let msg = if let Some(ref err) = snap.vision.camera_error {
            err.as_str()
        } else if !snap.vision_online {
            "OPTICAL LINK STANDBY // AGUARDANDO VISION AI WORKER"
        } else {
            "OPTICAL LINK // INICIALIZANDO CAMERA 640x360 @ 60 FPS"
        };
        painter.text(
            Pos2::new(cam_rect.center().x, cam_rect.center().y + cam_rect.height() * 0.34),
            Align2::CENTER_CENTER,
            msg,
            FontId::monospace(11.2),
            with_alpha(CYAN_BRIGHT, 195),
        );
    }

    // Perimeter hairline + optical calibration ticks along left/right edges
    let rim_col = lerp_color(with_alpha(CYAN, 72), with_alpha(CYAN_BRIGHT, 225), pulse_glow.clamp(0.0, 1.0));
    painter.rect_stroke(cam_rect, Rounding::ZERO, Stroke::new(1.0_f32, rim_col));

    let tick_step = 36.0;
    let mut ty = cam_rect.min.y + 32.0;
    while ty < cam_rect.max.y - 32.0 {
        painter.line_segment(
            [Pos2::new(cam_rect.min.x, ty), Pos2::new(cam_rect.min.x + 5.0, ty)],
            Stroke::new(0.8_f32, with_alpha(CYAN, 70)),
        );
        painter.line_segment(
            [Pos2::new(cam_rect.max.x - 5.0, ty), Pos2::new(cam_rect.max.x, ty)],
            Stroke::new(0.8_f32, with_alpha(CYAN, 70)),
        );
        ty += tick_step;
    }

    // Signature J.A.R.V.I.S. optical viewfinder L-brackets on all 4 corners
    paint_hud_brackets(
        painter,
        cam_rect,
        0.0,
        lerp_color(CYAN, CYAN_BRIGHT, pulse_glow),
        18.0,
    );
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

    for &(a, b) in &HAND_CONNECTIONS {
        painter.line_segment([pts[a], pts[b]], Stroke::new(3.6_f32, with_alpha(color, 46)));
    }
    for &(a, b) in &HAND_CONNECTIONS {
        painter.line_segment([pts[a], pts[b]], Stroke::new(1.4_f32, color));
    }

    for (i, &pt) in pts.iter().enumerate() {
        if matches!(i, 4 | 8 | 12 | 16 | 20) {
            painter.circle_filled(pt, 3.6, TEXT_PRIMARY);
            painter.circle_stroke(pt, 6.2, Stroke::new(1.3_f32, color));
        } else {
            painter.circle_filled(pt, 2.2, color);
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
    ui.painter().rect_filled(full, Rounding::ZERO, BG_VOID);
    paint_hud_grid(ui.painter(), full, 48.0, 8);
    paint_parametric_diamond_field(ui.painter(), full, snap.time_sec, snap.master_energy, CYAN);

    let pad = 12.0;
    let top_h = 48.0;
    let bottom_h = 104.0;

    // 1. TOP TACTICAL BAR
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

    // 3. MIDDLE ROW: [Collapsible Left Panel] | [Large Central Camera] | [Collapsible Right Panel]
    let mid_top = top_rect.max.y + 10.0;
    let mid_bot = bottom_rect.min.y - 10.0;
    let mid_h = (mid_bot - mid_top).max(200.0);

    let raw_l = ui
        .ctx()
        .animate_bool_with_time(ui.make_persistent_id("stage_panel_left"), panels.left_open, 0.20);
    let raw_r = ui
        .ctx()
        .animate_bool_with_time(ui.make_persistent_id("stage_panel_right"), panels.right_open, 0.20);
    let t_left = ease_out_quint(raw_l);
    let t_right = ease_out_quint(raw_r);

    let max_left_w = 264.0_f32.min(full.width() * 0.24);
    let max_right_w = 276.0_f32.min(full.width() * 0.25);
    let cur_left_w = max_left_w * t_left;
    let cur_right_w = max_right_w * t_right;

    let left_gap = if cur_left_w > 2.0 { 10.0 * t_left } else { 0.0 };
    let right_gap = if cur_right_w > 2.0 { 10.0 * t_right } else { 0.0 };

    if cur_left_w > 12.0 {
        let left_rect = Rect::from_min_size(
            Pos2::new(full.min.x + pad, mid_top),
            Vec2::new(cur_left_w, mid_h),
        );
        draw_left_panel(ui, left_rect, snap, t_left, actions);
    }

    if cur_right_w > 12.0 {
        let right_rect = Rect::from_min_size(
            Pos2::new(full.max.x - pad - cur_right_w, mid_top),
            Vec2::new(cur_right_w, mid_h),
        );
        draw_right_panel(ui, right_rect, snap, t_right, actions);
    }

    let center_x0 = full.min.x + pad + cur_left_w + left_gap;
    let center_x1 = full.max.x - pad - cur_right_w - right_gap;
    let center_container = Rect::from_min_max(
        Pos2::new(center_x0, mid_top),
        Pos2::new(center_x1.max(center_x0 + 200.0), mid_bot),
    );
    draw_central_camera_stage(ui, center_container, cam, snap, panels, actions);

    // 4. Celebratory Mission Complete / Rank S-A-B-C Overlay with 3D Mozzi!
    if snap.active_reward.is_some() {
        draw_mission_complete_overlay(ui, center_container, snap, actions);
    }
}

fn draw_top_bar(
    ui: &mut Ui,
    rect: Rect,
    snap: &UiSnapshot,
    panels: &mut PanelState,
    actions: &mut Vec<AppAction>,
) {
    paint_hud_panel(ui.painter(), rect, BG_HUD_PANEL, CYAN, 10.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(12.0, 6.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            let (mark_r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
            paint_brand_mark(ui.painter(), mark_r, snap.time_sec, snap.master_energy, false);

            if hud_button(
                ui,
                "top_menu",
                "MENU",
                Vec2::new(76.0, 30.0),
                CYAN,
                false,
                ButtonVariant::Ghost,
                BtnIcon::ChevronLeft,
            )
            .clicked()
            {
                actions.push(AppAction::SetScreen(AppScreen::MainMenu));
            }

            if hud_button(
                ui,
                "top_toggle_left",
                "EXPRESSAO",
                Vec2::new(108.0, 30.0),
                INDIGO,
                panels.left_open,
                ButtonVariant::Tactical,
                BtnIcon::Sliders,
            )
            .clicked()
            {
                panels.left_open = !panels.left_open;
            }

            ui.add_space(4.0);

            // Key / Scale Module
            if snap.vision.free_play {
                if hud_button(
                    ui,
                    "top_freeplay",
                    "FREE PLAY // CROMATICA",
                    Vec2::new(186.0, 30.0),
                    AMBER,
                    true,
                    ButtonVariant::Primary,
                    BtnIcon::None,
                )
                .clicked()
                {
                    actions.push(AppAction::SetFreePlay(false));
                }
            } else if let Some(ref dk) = snap.vision.detected_key {
                if dk.locked {
                    let txt = format!(
                        "KEY // {} ({}%)",
                        dk.key_name.to_uppercase(),
                        (dk.confidence * 100.0).round() as i32
                    );
                    let (kr, _) = ui.allocate_exact_size(Vec2::new(204.0, 30.0), Sense::hover());
                    ui.painter().add(Shape::convex_polygon(
                        chamfer_poly(kr, 7.0),
                        blend_opaque(BG_HUD_SURFACE, EMERALD, 0.16),
                        Stroke::new(1.1_f32, EMERALD),
                    ));
                    ui.painter().text(
                        kr.center(),
                        Align2::CENTER_CENTER,
                        txt,
                        FontId::monospace(10.4),
                        EMERALD,
                    );
                } else {
                    draw_scale_button(ui, snap, actions);
                }
            } else {
                draw_scale_button(ui, snap, actions);
            }

            ui.add_space(4.0);

            // Pulsing BPM FUI Callout (no noisy box around passive telemetry)
            let (bpm_r, _) = ui.allocate_exact_size(Vec2::new(104.0, 28.0), Sense::hover());
            let pulse = snap.vision.pulse_glow;
            paint_fui_callout(
                ui.painter(),
                Pos2::new(bpm_r.min.x + 8.0, bpm_r.center().y - 2.0),
                bpm_r.width() - 12.0,
                &format!("{} BPM", snap.bpm.round() as i32),
                lerp_color(CYAN, AMBER, pulse),
                TEXT_PRIMARY,
            );

            // Right side: Callout Telemetry + Rack Toggle
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let tel_txt = format!(
                    "UI {} | CAM {} | {}V",
                    snap.ui_fps.round() as i32,
                    snap.vision.cam_fps.round() as i32,
                    snap.active_voices
                );
                let (tr, _) = ui.allocate_exact_size(Vec2::new(146.0, 28.0), Sense::hover());
                paint_fui_callout(
                    ui.painter(),
                    Pos2::new(tr.min.x + 4.0, tr.center().y - 2.0),
                    tr.width() - 8.0,
                    &tel_txt,
                    if snap.vision_online { EMERALD } else { AMBER },
                    TEXT_SECONDARY,
                );

                ui.add_space(6.0);

                if hud_button(
                    ui,
                    "top_toggle_right",
                    "RACK",
                    Vec2::new(82.0, 30.0),
                    CYAN,
                    panels.right_open,
                    ButtonVariant::Tactical,
                    BtnIcon::Layers,
                )
                .clicked()
                {
                    panels.right_open = !panels.right_open;
                }

                if hud_button(
                    ui,
                    "top_academy",
                    "ACADEMIA",
                    Vec2::new(98.0, 30.0),
                    AMBER,
                    snap.vision.training.active,
                    ButtonVariant::Ghost,
                    BtnIcon::None,
                )
                .clicked()
                {
                    actions.push(AppAction::SetScreen(AppScreen::Academy));
                }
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
    let lbl = format!(
        "ESCALA // {}",
        if short.is_empty() { "DO MAIOR".to_string() } else { short.to_uppercase() }
    );
    if hud_button(
        ui,
        "top_scale",
        &lbl,
        Vec2::new(186.0, 30.0),
        CYAN,
        false,
        ButtonVariant::Tactical,
        BtnIcon::None,
    )
    .clicked()
    {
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
    paint_hud_panel(ui.painter(), rect, BG_HUD_PANEL, INDIGO, 11.0, true);
    if anim_t < 0.65 {
        return;
    }

    let inner = rect.shrink(12.0);
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            egui::ScrollArea::vertical()
                .id_salt("left_panel_scroll")
                .show(ui, |ui| {
                    if snap.vision.training.active {
                        draw_training_sidebar_card(ui, snap, actions);
                        ui.add_space(12.0);
                    } else {
                        draw_live_mozzi_companion(ui, snap);
                        ui.add_space(10.0);
                    }

                    section_header(ui, "EXPRESSAO // MAO ESQ", CYAN);
                    ui.add_space(4.0);

                    ui.vertical_centered(|ui| {
                        let mut c = snap.cutoff;
                        if cutoff_radial_knob(ui, &mut c, 130.0, snap.time_sec) {
                            actions.push(AppAction::SetCutoff(c));
                        }
                    });

                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("PITCH BEND // MELODIA")
                            .font(FontId::monospace(9.5))
                            .color(TEXT_MUTED),
                    );
                    pitch_bend_bar(ui, snap.pitch_bend);

                    ui.add_space(10.0);
                    section_header(ui, "FX & GESTURE MORPH", INDIGO);
                    ui.add_space(6.0);

                    let mut morph = snap.morph;
                    if hud_ruler_slider(ui, "MORPH -> PAD", &mut morph, 0.0, 1.0, INDIGO) {
                        actions.push(AppAction::SetMorph(morph));
                    }
                    ui.add_space(4.0);

                    let mut res = snap.resonance;
                    if hud_ruler_slider(ui, "RESSONANCIA", &mut res, 0.0, 0.88, CYAN) {
                        actions.push(AppAction::SetResonance(res));
                    }
                    ui.add_space(4.0);

                    let mut rev = snap.reverb_mix;
                    if hud_ruler_slider(ui, "REVERB ESPACIAL", &mut rev, 0.0, 0.72, EMERALD) {
                        actions.push(AppAction::SetReverbMix(rev));
                    }
                    ui.add_space(4.0);

                    let mut del = snap.delay_mix;
                    if hud_ruler_slider(ui, "DELAY SYNC (BPM)", &mut del, 0.0, 0.70, AMBER) {
                        actions.push(AppAction::SetDelayMix(del));
                    }
                    ui.add_space(4.0);

                    let mut vol = snap.volume;
                    if hud_ruler_slider(ui, "MASTER GAIN", &mut vol, 0.0, 1.15, CYAN_BRIGHT) {
                        actions.push(AppAction::SetVolume(vol));
                    }
                });
        },
    );
}

fn draw_live_mozzi_companion(ui: &mut Ui, snap: &UiSnapshot) {
    let (mood, status_tag, accent) = match snap.loop_state {
        1 | 3 => (MozziMood::Conducting, "GRAVANDO LOOP", CORAL_RED),
        2 => {
            if snap.master_energy > 0.34 {
                (MozziMood::Excited, "GROOVE NO AR!", EMERALD)
            } else {
                (MozziMood::Conducting, "REGENDO LOOP", EMERALD)
            }
        }
        _ if snap.master_energy > 0.06 => {
            if matches!(
                snap.live_instrument,
                InstrumentId::AmbientPad | InstrumentId::ElectricPiano
            ) || snap.vision.free_play
            {
                (MozziMood::Vibing, "CURTINDO O SOM", CYAN)
            } else {
                (MozziMood::Conducting, "REGENDO AO VIVO", CYAN)
            }
        }
        _ => (MozziMood::Idle, "PRONTO P/ TOCAR", CYAN),
    };

    let w = ui.available_width();
    let (card_r, _) = ui.allocate_exact_size(Vec2::new(w, 102.0), Sense::hover());
    paint_hud_panel(ui.painter(), card_r, BG_HUD_SURFACE, accent, 8.0, false);

    let mozzi_box = Rect::from_min_size(
        Pos2::new(card_r.min.x + 8.0, card_r.min.y + 7.0),
        Vec2::new(88.0, 88.0),
    );
    paint_hud_panel(ui.painter(), mozzi_box, BG_HUD_RECESSED, accent, 6.0, false);
    paint_mozzi_3d(
        ui.painter(),
        mozzi_box,
        snap.time_sec,
        snap.bpm,
        snap.master_energy,
        mood,
    );

    let tx = mozzi_box.max.x + 10.0;
    ui.painter().text(
        Pos2::new(tx, card_r.min.y + 22.0),
        Align2::LEFT_CENTER,
        "MOZZI // PALCO",
        FontId::monospace(9.5),
        accent,
    );
    ui.painter().text(
        Pos2::new(tx, card_r.min.y + 42.0),
        Align2::LEFT_CENTER,
        status_tag,
        FontId::proportional(13.0),
        TEXT_PRIMARY,
    );
    ui.painter().text(
        Pos2::new(tx, card_r.min.y + 62.0),
        Align2::LEFT_CENTER,
        format!("{} BPM", snap.bpm.round() as i32),
        FontId::monospace(10.2),
        CYAN_BRIGHT,
    );
    ui.painter().text(
        Pos2::new(tx, card_r.min.y + 80.0),
        Align2::LEFT_CENTER,
        snap.live_instrument.short_tag(),
        FontId::monospace(9.4),
        TEXT_MUTED,
    );
}

fn draw_training_sidebar_card(ui: &mut Ui, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    let tr = &snap.vision.training;
    let celebrating = tr.phase == "CELEBRATING";
    let accent = if celebrating {
        EMERALD
    } else if tr.feedback_type == "warning" {
        AMBER
    } else {
        CYAN
    };

    let w = ui.available_width();
    let (card_r, _) = ui.allocate_exact_size(Vec2::new(w, 332.0), Sense::hover());
    paint_hud_panel(
        ui.painter(),
        card_r,
        if celebrating {
            blend_opaque(BG_HUD_PANEL, EMERALD, 0.14)
        } else {
            BG_HUD_SURFACE
        },
        accent,
        9.0,
        true,
    );

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(card_r.shrink(10.0))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("MOZZI // COACH")
                        .font(FontId::monospace(10.0))
                        .color(if celebrating { EMERALD } else { AMBER }),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if hud_button(
                        ui,
                        "tr_next",
                        "PROX",
                        Vec2::new(56.0, 22.0),
                        AMBER,
                        false,
                        ButtonVariant::Ghost,
                        BtnIcon::ChevronRight,
                    )
                    .clicked()
                    {
                        actions.push(AppAction::TrainingNext);
                    }
                });
            });

            // Live 3D Mozzi + Telemetry Stats Row
            let cw = ui.available_width();
            let (top_row, _) = ui.allocate_exact_size(Vec2::new(cw, 88.0), Sense::hover());
            let mozzi_box = Rect::from_min_size(top_row.min, Vec2::new(88.0, 88.0));
            paint_hud_panel(ui.painter(), mozzi_box, BG_HUD_RECESSED, accent, 6.0, false);
            let mood = if tr.mozzi_mood.is_empty() {
                if celebrating {
                    MozziMood::Happy
                } else {
                    MozziMood::Coaching
                }
            } else {
                MozziMood::from_str(&tr.mozzi_mood)
            };
            paint_mozzi_3d(
                ui.painter(),
                mozzi_box,
                snap.time_sec,
                snap.bpm,
                snap.master_energy,
                mood,
            );

            let sx = mozzi_box.max.x + 8.0;
            ui.painter().text(
                Pos2::new(sx, top_row.min.y + 14.0),
                Align2::LEFT_CENTER,
                if tr.lesson_title.is_empty() {
                    "Modo Treino"
                } else {
                    &tr.lesson_title
                },
                FontId::proportional(12.2),
                TEXT_PRIMARY,
            );
            ui.painter().text(
                Pos2::new(sx, top_row.min.y + 36.0),
                Align2::LEFT_CENTER,
                format!("SCORE: {}", tr.score),
                FontId::monospace(11.0),
                CYAN_BRIGHT,
            );
            ui.painter().text(
                Pos2::new(sx, top_row.min.y + 54.0),
                Align2::LEFT_CENTER,
                format!("PREC: {}%  |  x{}", tr.accuracy, tr.streak),
                FontId::monospace(10.0),
                EMERALD,
            );
            ui.painter().text(
                Pos2::new(sx, top_row.min.y + 72.0),
                Align2::LEFT_CENTER,
                format!("PASSO {}/{}", (tr.current_step + 1).min(tr.total_steps.max(1)), tr.total_steps.max(1)),
                FontId::monospace(9.5),
                TEXT_MUTED,
            );

            ui.add_space(4.0);

            // Step progress pills (show sliding window of up to 4 steps so labels stay crisp)
            if !tr.steps.is_empty() {
                let win_start = (tr.current_step / 4) * 4;
                let win_end = (win_start + 4).min(tr.steps.len());
                let slice = &tr.steps[win_start..win_end];
                let sp = ui.spacing().item_spacing.x;
                let pw = ((cw - sp * (slice.len() as f32 - 1.0)) / slice.len() as f32).max(24.0);
                ui.horizontal(|ui| {
                    for (offset, cifra) in slice.iter().enumerate() {
                        let idx = win_start + offset;
                        let (pr, _) = ui.allocate_exact_size(Vec2::new(pw, 20.0), Sense::hover());
                        let is_cur = idx == tr.current_step;
                        let is_done = idx < tr.current_step;
                        let (bg, bd, tc) = if is_cur && celebrating {
                            (blend_opaque(BG_HUD_PANEL, EMERALD, 0.30), EMERALD, EMERALD)
                        } else if is_cur {
                            (blend_opaque(BG_HUD_PANEL, CYAN, 0.25), CYAN, TEXT_PRIMARY)
                        } else if is_done {
                            (blend_opaque(BG_HUD_PANEL, EMERALD, 0.12), with_alpha(EMERALD, 110), TEXT_SECONDARY)
                        } else {
                            (BG_HUD_RECESSED, with_alpha(CYAN, 45), TEXT_MUTED)
                        };
                        ui.painter().add(Shape::convex_polygon(
                            chamfer_poly(pr, 4.0),
                            bg,
                            Stroke::new(1.0_f32, bd),
                        ));
                        ui.painter().text(
                            pr.center(),
                            Align2::CENTER_CENTER,
                            cifra,
                            FontId::monospace(9.5),
                            tc,
                        );
                    }
                });
            }

            ui.add_space(5.0);

            // Target Icon + Action Cue
            if let Some(ref st) = tr.display_step {
                let (row_r, _) = ui.allocate_exact_size(Vec2::new(cw, 78.0), Sense::hover());
                let icon_box = Rect::from_min_size(row_r.min, Vec2::new(72.0, 76.0));
                paint_hud_panel(
                    ui.painter(),
                    icon_box,
                    BG_HUD_RECESSED,
                    if celebrating { EMERALD } else { CYAN },
                    6.0,
                    false,
                );
                paint_hand_sign_icon(
                    ui.painter(),
                    icon_box.center(),
                    28.0,
                    st.shape_idx,
                    &st.arrow_dir,
                    CYAN,
                    celebrating,
                );

                let tx = icon_box.max.x + 10.0;
                if celebrating {
                    ui.painter().text(
                        Pos2::new(tx, row_r.min.y + 18.0),
                        Align2::LEFT_CENTER,
                        "ACERTOU!",
                        FontId::monospace(15.0),
                        EMERALD,
                    );
                    ui.painter().text(
                        Pos2::new(tx, row_r.min.y + 40.0),
                        Align2::LEFT_CENTER,
                        format!("{} confirmado!", st.cifra),
                        FontId::proportional(11.8),
                        TEXT_PRIMARY,
                    );
                    let pb = Rect::from_min_max(
                        Pos2::new(tx, row_r.max.y - 14.0),
                        Pos2::new(row_r.max.x - 2.0, row_r.max.y - 7.0),
                    );
                    ui.painter().rect_filled(pb, Rounding::ZERO, BG_HUD_RECESSED);
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            pb.min,
                            Vec2::new(pb.width() * tr.celebration_progress.clamp(0.0, 1.0), pb.height()),
                        ),
                        Rounding::ZERO,
                        EMERALD,
                    );
                } else {
                    ui.painter().text(
                        Pos2::new(tx, row_r.min.y + 16.0),
                        Align2::LEFT_CENTER,
                        format!("ALVO: {}", st.cifra),
                        FontId::monospace(15.0),
                        TEXT_PRIMARY,
                    );
                    let galley = ui.painter().layout(
                        st.shape_hint.clone(),
                        FontId::proportional(10.8),
                        CYAN_BRIGHT,
                        (row_r.max.x - tx - 4.0).max(50.0),
                    );
                    ui.painter()
                        .galley(Pos2::new(tx, row_r.min.y + 30.0), galley, Color32::TRANSPARENT);
                    if st.arrow_dir != "none" {
                        paint_direction_arrow(
                            ui.painter(),
                            Pos2::new(tx + 8.0, row_r.max.y - 12.0),
                            &st.arrow_dir,
                            AMBER,
                            6.5,
                        );
                        let dir_lbl = match st.arrow_dir.as_str() {
                            "up" => "Cima (Maior)",
                            "down" => "Baixo (Menor)",
                            "right" => "Direita (#)",
                            "left" => "Esquerda (b)",
                            _ => "",
                        };
                        ui.painter().text(
                            Pos2::new(tx + 20.0, row_r.max.y - 12.0),
                            Align2::LEFT_CENTER,
                            dir_lbl,
                            FontId::monospace(9.4),
                            AMBER,
                        );
                    }
                }
            }

            ui.add_space(6.0);

            // Mozzi Live Coaching Speech Bubble
            let (bub_r, _) = ui.allocate_exact_size(Vec2::new(cw, 74.0), Sense::hover());
            paint_mozzi_speech_bubble(
                ui.painter(),
                bub_r,
                "MOZZI COACH",
                &tr.feedback_message,
                accent,
            );
        },
    );
}

fn draw_mission_complete_overlay(
    ui: &mut Ui,
    center_area: Rect,
    snap: &UiSnapshot,
    actions: &mut Vec<AppAction>,
) {
    let rew = match snap.active_reward.as_ref() {
        Some(r) => r,
        None => return,
    };

    // Dim backdrop over center stage
    ui.painter()
        .rect_filled(center_area, Rounding::ZERO, rgba_pm(3, 6, 10, 195));

    let modal_w = (center_area.width() - 48.0).clamp(440.0, 560.0);
    let modal_h = (center_area.height() - 40.0).clamp(360.0, 440.0);
    let modal_r = Rect::from_center_size(center_area.center(), Vec2::new(modal_w, modal_h));

    let rank_col = match rew.rank.as_str() {
        "S" => AMBER,
        "A" => EMERALD,
        "B" => CYAN,
        _ => INDIGO,
    };
    paint_hud_panel(ui.painter(), modal_r, BG_HUD_PANEL, rank_col, 14.0, true);

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(modal_r.shrink(18.0))
            .layout(egui::Layout::top_down(egui::Align::Center)),
        |ui| {
            let mw = ui.available_width();
            ui.label(
                egui::RichText::new("MISSAO CONCLUIDA // PERFORMANCE REPORT")
                    .font(FontId::monospace(10.5))
                    .color(rank_col),
            );
            ui.label(
                egui::RichText::new(&rew.lesson_title)
                    .font(FontId::proportional(20.0))
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0);

            // Row: Cheering 3D Mozzi | Big Rank Emblem + Stars | Metrics
            let (hero_r, _) = ui.allocate_exact_size(Vec2::new(mw, 142.0), Sense::hover());
            let moz_r = Rect::from_min_size(hero_r.min, Vec2::new(136.0, 140.0));
            paint_hud_panel(ui.painter(), moz_r, BG_HUD_RECESSED, rank_col, 8.0, false);
            let complete_mood = match rew.rank.as_str() {
                "S" | "A" => MozziMood::Proud,
                "B" => MozziMood::Happy,
                _ => MozziMood::Sad,
            };
            paint_mozzi_3d(
                ui.painter(),
                moz_r,
                snap.time_sec,
                snap.bpm,
                0.85,
                complete_mood,
            );

            // Big Rank Box
            let rk_r = Rect::from_min_size(
                Pos2::new(moz_r.max.x + 14.0, hero_r.min.y + 4.0),
                Vec2::new(124.0, 132.0),
            );
            paint_hud_panel(
                ui.painter(),
                rk_r,
                blend_opaque(BG_HUD_SURFACE, rank_col, 0.16),
                rank_col,
                10.0,
                true,
            );
            ui.painter().text(
                Pos2::new(rk_r.center().x, rk_r.min.y + 18.0),
                Align2::CENTER_CENTER,
                "RANK",
                FontId::monospace(9.5),
                TEXT_MUTED,
            );
            ui.painter().text(
                Pos2::new(rk_r.center().x, rk_r.center().y - 2.0),
                Align2::CENTER_CENTER,
                &rew.rank,
                FontId::monospace(48.0),
                rank_col,
            );
            for i in 0..3u8 {
                let sx = rk_r.center().x - 24.0 + i as f32 * 24.0;
                paint_vector_star(
                    ui.painter(),
                    Pos2::new(sx, rk_r.max.y - 18.0),
                    8.0,
                    i < rew.stars,
                    AMBER,
                );
            }

            // Right Metrics Column
            let mx = rk_r.max.x + 14.0;
            let metrics = [
                ("SCORE", format!("{} PTS", rew.score), CYAN_BRIGHT),
                ("PRECISAO", format!("{}%", rew.accuracy), EMERALD),
                ("MAX COMBO", format!("x{}", rew.max_streak), INDIGO),
                ("XP GANHO", format!("+{} XP", rew.xp_gained), AMBER),
            ];
            for (idx, (k, v, col)) in metrics.iter().enumerate() {
                let y = hero_r.min.y + 18.0 + idx as f32 * 30.0;
                ui.painter().text(
                    Pos2::new(mx, y),
                    Align2::LEFT_CENTER,
                    *k,
                    FontId::monospace(9.5),
                    TEXT_MUTED,
                );
                ui.painter().text(
                    Pos2::new(hero_r.max.x - 4.0, y),
                    Align2::RIGHT_CENTER,
                    v,
                    FontId::monospace(13.0),
                    *col,
                );
            }

            ui.add_space(8.0);

            if rew.leveled_up {
                ui.label(
                    egui::RichText::new(format!(
                        "LEVEL UP! VOCE SUBIU PARA O NIVEL {} ({})",
                        rew.new_level,
                        snap.profile.rank_title().to_uppercase()
                    ))
                    .font(FontId::monospace(11.0))
                    .color(AMBER),
                );
            }

            if !rew.new_achievements.is_empty() {
                let names: Vec<&str> = rew.new_achievements.iter().map(|a| a.title()).collect();
                ui.label(
                    egui::RichText::new(format!("NOVA CONQUISTA: {}", names.join("  |  ")))
                        .font(FontId::monospace(10.5))
                        .color(EMERALD),
                );
            }

            ui.add_space(6.0);
            let (bub_r, _) = ui.allocate_exact_size(Vec2::new(mw, 56.0), Sense::hover());
            paint_mozzi_speech_bubble(ui.painter(), bub_r, "MOZZI", &rew.mozzi_comment, rank_col);

            ui.add_space(12.0);
            let sp = ui.spacing().item_spacing.x;
            let bw = (mw - sp * 3.0) / 4.0;
            ui.horizontal(|ui| {
                if hud_button(
                    ui,
                    "rew_next",
                    "PROXIMA",
                    Vec2::new(bw, 36.0),
                    EMERALD,
                    true,
                    ButtonVariant::Primary,
                    BtnIcon::ArrowRight,
                )
                .clicked()
                {
                    actions.push(AppAction::DismissReward);
                    actions.push(AppAction::TrainingNext);
                }
                if hud_button(
                    ui,
                    "rew_retry",
                    "REPETIR",
                    Vec2::new(bw, 36.0),
                    CYAN,
                    false,
                    ButtonVariant::Tactical,
                    BtnIcon::None,
                )
                .clicked()
                {
                    let id = rew.lesson_id.clone();
                    actions.push(AppAction::DismissReward);
                    actions.push(AppAction::TrainingStart(id));
                }
                if hud_button(
                    ui,
                    "rew_ac",
                    "ACADEMIA",
                    Vec2::new(bw, 36.0),
                    AMBER,
                    false,
                    ButtonVariant::Tactical,
                    BtnIcon::None,
                )
                .clicked()
                {
                    actions.push(AppAction::DismissReward);
                    actions.push(AppAction::TrainingStop);
                    actions.push(AppAction::SetScreen(AppScreen::Academy));
                }
                if hud_button(
                    ui,
                    "rew_rank",
                    "RANKING",
                    Vec2::new(bw, 36.0),
                    INDIGO,
                    false,
                    ButtonVariant::Ghost,
                    BtnIcon::None,
                )
                .clicked()
                {
                    actions.push(AppAction::DismissReward);
                    actions.push(AppAction::TrainingStop);
                    actions.push(AppAction::SetScreen(AppScreen::Profile));
                }
            });
        },
    );
}

fn draw_right_panel(
    ui: &mut Ui,
    rect: Rect,
    snap: &UiSnapshot,
    anim_t: f32,
    actions: &mut Vec<AppAction>,
) {
    paint_hud_panel(ui.painter(), rect, BG_HUD_PANEL, CYAN, 11.0, true);
    if anim_t < 0.65 {
        return;
    }

    let inner = rect.shrink(12.0);
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            egui::ScrollArea::vertical()
                .id_salt("right_panel_scroll")
                .show(ui, |ui| {
                    section_header(ui, "SYNTH RACK // LIVE", CYAN);
                    ui.add_space(6.0);

                    let full_w = ui.available_width();
                    for (idx, inst) in InstrumentId::ALL.iter().enumerate() {
                        let active = snap.live_instrument == *inst;
                        let (r, resp) =
                            ui.allocate_exact_size(Vec2::new(full_w, 34.0), Sense::click());
                        let hov_t = ui.ctx().animate_bool_with_time(
                            ui.make_persistent_id(("rp_live_inst", inst.slug())),
                            resp.hovered(),
                            0.12,
                        );

                        let fill = if active {
                            blend_opaque(BG_HUD_SURFACE, CYAN, 0.24)
                        } else {
                            lerp_color(BG_HUD_RECESSED, BG_HUD_SURFACE, hov_t)
                        };
                        paint_fui_data_card(ui.painter(), r, fill, CYAN, active || hov_t > 0.25);

                        // Tactical left status bar
                        if active {
                            let bh = r.height() - 10.0;
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    Pos2::new(r.min.x + 3.5, r.center().y - bh * 0.5),
                                    Vec2::new(2.5, bh),
                                ),
                                Rounding::ZERO,
                                CYAN,
                            );
                        }

                        ui.painter().text(
                            Pos2::new(r.min.x + 12.0, r.center().y - 5.5),
                            Align2::LEFT_CENTER,
                            format!("0{} // {}", idx + 1, inst.display_name()),
                            FontId::proportional(12.2),
                            if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
                        );
                        ui.painter().text(
                            Pos2::new(r.min.x + 12.0, r.center().y + 8.0),
                            Align2::LEFT_CENTER,
                            inst.subtitle(),
                            FontId::monospace(8.6),
                            if active { CYAN_BRIGHT } else { TEXT_DIM },
                        );

                        if active {
                            ui.painter().rect_filled(
                                Rect::from_center_size(
                                    Pos2::new(r.max.x - 11.0, r.center().y),
                                    Vec2::splat(5.0),
                                ),
                                Rounding::ZERO,
                                CYAN,
                            );
                        }

                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            actions.push(AppAction::SetLiveInstrument(*inst));
                        }
                        ui.add_space(2.0);
                    }

                    // Classic Synth Waveforms
                    if snap.live_instrument == InstrumentId::ClassicSynth
                        || snap.chord_instrument == InstrumentId::ClassicSynth
                    {
                        ui.add_space(4.0);
                        let sp = ui.spacing().item_spacing.x;
                        let chip_w = (full_w - sp * 3.0) * 0.25;
                        ui.horizontal(|ui| {
                            for wf in Waveform::ALL {
                                let act = snap.classic_waveform == wf;
                                if hud_button(
                                    ui,
                                    &format!("rp_wf_{}", wf.label()),
                                    wf.label(),
                                    Vec2::new(chip_w, 24.0),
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
                                }
                            }
                        });
                    }

                    ui.add_space(10.0);
                    section_header(ui, "BASE // ACORDES", INDIGO);
                    ui.add_space(6.0);

                    // Clean 3 + 2 grid so every instrument tag has generous space
                    let sp = ui.spacing().item_spacing.x;
                    let w3 = (full_w - sp * 2.0) / 3.0;
                    ui.horizontal(|ui| {
                        for inst in &InstrumentId::ALL[0..3] {
                            let active = snap.chord_instrument == *inst;
                            if hud_button(
                                ui,
                                &format!("rp_ch_{}", inst.slug()),
                                inst.short_tag(),
                                Vec2::new(w3, 26.0),
                                INDIGO,
                                active,
                                if active {
                                    ButtonVariant::Tactical
                                } else {
                                    ButtonVariant::Ghost
                                },
                                BtnIcon::None,
                            )
                            .clicked()
                            {
                                actions.push(AppAction::SetChordInstrument(*inst));
                            }
                        }
                    });
                    let w2 = (full_w - sp) * 0.5;
                    ui.horizontal(|ui| {
                        for inst in &InstrumentId::ALL[3..5] {
                            let active = snap.chord_instrument == *inst;
                            if hud_button(
                                ui,
                                &format!("rp_ch_{}", inst.slug()),
                                inst.short_tag(),
                                Vec2::new(w2, 26.0),
                                INDIGO,
                                active,
                                if active {
                                    ButtonVariant::Tactical
                                } else {
                                    ButtonVariant::Ghost
                                },
                                BtnIcon::None,
                            )
                            .clicked()
                            {
                                actions.push(AppAction::SetChordInstrument(*inst));
                            }
                        }
                    });

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if hud_button(
                            ui,
                            "rp_aud_note",
                            "TESTAR LIVE",
                            Vec2::new(w2, 26.0),
                            CYAN,
                            false,
                            ButtonVariant::Tactical,
                            BtnIcon::MusicWave,
                        )
                        .clicked()
                        {
                            actions.push(AppAction::AuditionNote(64));
                        }
                        if hud_button(
                            ui,
                            "rp_aud_chord",
                            "TESTAR BASE",
                            Vec2::new(w2, 26.0),
                            INDIGO,
                            false,
                            ButtonVariant::Tactical,
                            BtnIcon::MusicWave,
                        )
                        .clicked()
                        {
                            actions.push(AppAction::AuditionChord);
                        }
                    });

                    ui.add_space(10.0);
                    section_header(ui, "TELEMETRY // STEREO VU", EMERALD);
                    ui.add_space(4.0);
                    vu_meter_row(ui, "CHORD", snap.level_chord, INDIGO);
                    vu_meter_row(ui, "MELODY", snap.level_melody, AMBER);
                    vu_meter_row(ui, "LIVE", snap.level_live, CYAN);
                    vu_meter_row(ui, "OUT L", snap.peak_l, EMERALD);
                    vu_meter_row(ui, "OUT R", snap.peak_r, EMERALD);

                    ui.add_space(10.0);
                    paint_oscilloscope(ui, &snap.scope, 80.0, snap.vision.pulse_glow);
                });
        },
    );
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

    // 1. Chamfered Holographic Melody Pads along top of optical viewport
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
                (with_alpha(CYAN, 128), TEXT_PRIMARY)
            } else if is_chord_tone {
                (
                    with_alpha(AMBER, if melody_mode { 54 } else { 26 }),
                    with_alpha(AMBER, if melody_mode { 220 } else { 125 }),
                )
            } else {
                (
                    rgba_pm(6, 15, 22, if melody_mode { 172 } else { 108 }),
                    with_alpha(CYAN, if melody_mode { 105 } else { 48 }),
                )
            };

            ui.painter().add(Shape::convex_polygon(
                chamfer_poly(pad_r, 8.0),
                fill,
                Stroke::new(if is_active { 1.6_f32 } else { 1.0_f32 }, border),
            ));

            if is_chord_tone {
                ui.painter().rect_filled(
                    Rect::from_center_size(
                        Pos2::new(pad_r.max.x - 10.0, pad_r.min.y + 10.0),
                        Vec2::splat(5.0),
                    ),
                    Rounding::ZERO,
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
                FontId::monospace(if n > 9 { 11.5 } else { 14.5 }),
                if is_active || melody_mode {
                    TEXT_PRIMARY
                } else {
                    TEXT_SECONDARY
                },
            );
        }
    }

    // 2. Native-Resolution Vector Hand Skeletons + Tactical Wrist Badges
    for hand in &snap.vision.hands {
        let col = if hand.is_right { CYAN } else { INDIGO };
        paint_hand_skeleton(ui.painter(), cam_rect, &hand.landmarks, col);

        if hand.landmarks.len() >= 21 {
            if hand.is_right && snap.vision.right_mode == "MELODY" {
                let tip = Pos2::new(
                    cam_rect.min.x + hand.landmarks[8][0] * cam_rect.width(),
                    cam_rect.min.y + hand.landmarks[8][1] * cam_rect.height(),
                );
                let pulse_r = 13.0 + snap.vision.pulse_glow * 4.0;
                ui.painter()
                    .circle_stroke(tip, pulse_r, Stroke::new(1.4_f32, CYAN));
                ui.painter().line_segment(
                    [Pos2::new(tip.x - pulse_r - 4.0, tip.y), Pos2::new(tip.x - pulse_r + 3.0, tip.y)],
                    Stroke::new(1.2_f32, CYAN),
                );
                ui.painter().line_segment(
                    [Pos2::new(tip.x + pulse_r - 3.0, tip.y), Pos2::new(tip.x + pulse_r + 4.0, tip.y)],
                    Stroke::new(1.2_f32, CYAN),
                );
                ui.painter().circle_filled(tip, 2.5, TEXT_PRIMARY);
            }

            let wx = cam_rect.min.x + hand.landmarks[0][0] * cam_rect.width();
            let wy = (cam_rect.min.y + hand.landmarks[0][1] * cam_rect.height() + 26.0)
                .clamp(cam_rect.min.y + 92.0, cam_rect.max.y - 34.0);

            if hand.is_right {
                if snap.vision.right_mode == "CHORD" {
                    if let Some(ref det) = snap.vision.chord_det {
                        let txt = format!(
                            "{} [{}%]",
                            det.chord_label.to_uppercase(),
                            (det.confidence * 100.0).round() as i32
                        );
                        let bw = (txt.len() as f32 * 7.0 + 44.0).max(156.0);
                        let br = Rect::from_center_size(Pos2::new(wx, wy), Vec2::new(bw, 26.0));
                        paint_hud_panel(ui.painter(), br, BG_HUD_OVERLAY, CYAN, 6.0, false);
                        ui.painter().text(
                            Pos2::new(br.min.x + 12.0, br.center().y),
                            Align2::LEFT_CENTER,
                            txt,
                            FontId::monospace(10.5),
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
                    let br = Rect::from_center_size(Pos2::new(wx, wy), Vec2::new(164.0, 25.0));
                    paint_hud_panel(ui.painter(), br, BG_HUD_OVERLAY, CYAN, 6.0, false);
                    ui.painter().text(
                        br.center(),
                        Align2::CENTER_CENTER,
                        if snap.vision.free_play {
                            "MELODIA // FREE"
                        } else {
                            "MELODIA // LOCKED"
                        },
                        FontId::monospace(10.0),
                        TEXT_PRIMARY,
                    );
                }
            } else {
                let txt = format!(
                    "LPF {}% // {} BPM",
                    (snap.cutoff * 100.0).round() as i32,
                    snap.bpm.round() as i32
                );
                let br = Rect::from_center_size(Pos2::new(wx, wy), Vec2::new(178.0, 25.0));
                paint_hud_panel(ui.painter(), br, BG_HUD_OVERLAY, INDIGO, 6.0, false);
                ui.painter().text(
                    br.center(),
                    Align2::CENTER_CENTER,
                    txt,
                    FontId::monospace(10.0),
                    TEXT_PRIMARY,
                );
            }
        }
    }

    // 3. Sleek Chamfered Edge Collapse Tabs on Left & Right borders of Optical Viewport
    let handle_h = 58.0;
    let handle_w = 20.0;

    let left_handle = Rect::from_min_size(
        Pos2::new(cam_rect.min.x + 5.0, cam_rect.center().y - handle_h * 0.5),
        Vec2::new(handle_w, handle_h),
    );
    if edge_collapse_handle(ui, "edge_left", left_handle, panels.left_open, true, INDIGO) {
        panels.left_open = !panels.left_open;
    }

    let right_handle = Rect::from_min_size(
        Pos2::new(
            cam_rect.max.x - handle_w - 5.0,
            cam_rect.center().y - handle_h * 0.5,
        ),
        Vec2::new(handle_w, handle_h),
    );
    if edge_collapse_handle(ui, "edge_right", right_handle, panels.right_open, false, CYAN) {
        panels.right_open = !panels.right_open;
    }

    if !panels.right_open {
        let chip = Rect::from_min_size(
            Pos2::new(cam_rect.min.x + 14.0, cam_rect.max.y - 34.0),
            Vec2::new(260.0, 24.0),
        );
        paint_hud_panel(ui.painter(), chip, BG_HUD_OVERLAY, CYAN, 6.0, false);
        ui.painter().text(
            chip.center(),
            Align2::CENTER_CENTER,
            format!(
                "BASE: {}  //  LIVE: {}",
                snap.chord_instrument.short_tag(),
                snap.live_instrument.short_tag()
            ),
            FontId::monospace(9.8),
            CYAN_BRIGHT,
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
    let hov_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id, "hov")),
        resp.hovered(),
        0.12,
    );
    let painter = ui.painter();

    let fill = lerp_color(
        rgba_pm(6, 14, 22, 185),
        blend_opaque(BG_HUD_ELEVATED, accent, 0.30),
        hov_t,
    );
    let border = lerp_color(with_alpha(accent, 85), accent, hov_t);
    painter.add(Shape::convex_polygon(
        chamfer_poly(rect, 5.0),
        fill,
        Stroke::new(1.0_f32, border),
    ));

    let icon = match (is_left_side, is_open) {
        (true, true) => BtnIcon::ChevronLeft,
        (true, false) => BtnIcon::ChevronRight,
        (false, true) => BtnIcon::ChevronRight,
        (false, false) => BtnIcon::ChevronLeft,
    };
    paint_btn_icon(
        painter,
        rect.center(),
        icon,
        lerp_color(with_alpha(accent, 210), TEXT_PRIMARY, hov_t),
    );

    let _ = resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.clicked()
}

fn draw_bottom_dock(ui: &mut Ui, rect: Rect, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    paint_hud_panel(ui.painter(), rect, BG_HUD_PANEL, CYAN, 11.0, true);

    let inner = rect.shrink2(Vec2::new(14.0, 8.0));

    // Row 1: 60+ FPS Loop Session Timeline
    let tl_rect = Rect::from_min_size(inner.min, Vec2::new(inner.width(), 36.0));
    draw_loop_timeline(ui.painter(), tl_rect, snap);

    // Row 2: Tactical Transport Controls
    let dock_rect = Rect::from_min_max(
        Pos2::new(inner.min.x, tl_rect.max.y + 8.0),
        inner.max,
    );
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(dock_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            let (loop_lbl, loop_acc, loop_act, loop_icon) = match snap.loop_state {
                1 => ("FECHAR LOOP", EMERALD, true, BtnIcon::StopSquare),
                2 => ("OVERDUB", AMBER, false, BtnIcon::Plus),
                3 => ("PARAR OVERDUB", AMBER, true, BtnIcon::StopSquare),
                _ => ("GRAVAR BASE", CORAL_RED, false, BtnIcon::RecordDot),
            };

            if hud_button(
                ui,
                "dock_loop",
                loop_lbl,
                Vec2::new(152.0, 36.0),
                loop_acc,
                loop_act,
                ButtonVariant::Primary,
                loop_icon,
            )
            .clicked()
            {
                actions.push(AppAction::LoopToggle);
            }

            if hud_button(
                ui,
                "dock_clear",
                "LIMPAR",
                Vec2::new(82.0, 36.0),
                CYAN,
                false,
                ButtonVariant::Ghost,
                BtnIcon::None,
            )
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
                Vec2::new(190.0, 36.0),
                CYAN,
            ) {
                actions.push(AppAction::SetRightMode(if new_melody {
                    "MELODY".to_string()
                } else {
                    "CHORD".to_string()
                }));
            }

            ui.add_space(6.0);

            if hud_button(
                ui,
                "dock_free",
                "FREE PLAY",
                Vec2::new(96.0, 34.0),
                AMBER,
                snap.vision.free_play,
                if snap.vision.free_play {
                    ButtonVariant::Tactical
                } else {
                    ButtonVariant::Ghost
                },
                BtnIcon::None,
            )
            .clicked()
            {
                actions.push(AppAction::SetFreePlay(!snap.vision.free_play));
            }

            if hud_button(
                ui,
                "dock_train",
                "TREINO",
                Vec2::new(82.0, 34.0),
                AMBER,
                snap.vision.training.active,
                if snap.vision.training.active {
                    ButtonVariant::Tactical
                } else {
                    ButtonVariant::Ghost
                },
                BtnIcon::None,
            )
            .clicked()
            {
                actions.push(AppAction::TrainingToggle);
            }

            if hud_button(
                ui,
                "dock_cal",
                "CALIBRAR IA",
                Vec2::new(104.0, 34.0),
                EMERALD,
                false,
                ButtonVariant::Ghost,
                BtnIcon::None,
            )
            .clicked()
            {
                actions.push(AppAction::SetScreen(AppScreen::Calibration));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if hud_button(
                    ui,
                    "dock_panic",
                    "SILENCIAR",
                    Vec2::new(104.0, 36.0),
                    CORAL_RED,
                    false,
                    ButtonVariant::Danger,
                    BtnIcon::StopSquare,
                )
                .clicked()
                {
                    actions.push(AppAction::AllNotesOff);
                }
            });
        },
    );
}

fn draw_loop_timeline(painter: &Painter, rect: Rect, snap: &UiSnapshot) {
    let (accent, state_lbl, state_col) = match snap.loop_state {
        1 => (CORAL_RED, "REC // BASE", CORAL_RED),
        2 => (EMERALD, "PLAY // LOOP", EMERALD),
        3 => (AMBER, "REC // OVERDUB", AMBER),
        _ => (CYAN, "LOOP // STANDBY", TEXT_MUTED),
    };

    paint_hud_panel(painter, rect, BG_HUD_SURFACE, accent, 7.0, false);

    painter.rect_filled(
        Rect::from_center_size(Pos2::new(rect.min.x + 14.0, rect.center().y), Vec2::splat(6.0)),
        Rounding::ZERO,
        state_col,
    );
    painter.text(
        Pos2::new(rect.min.x + 25.0, rect.center().y),
        Align2::LEFT_CENTER,
        state_lbl,
        FontId::monospace(10.0),
        state_col,
    );

    let track = Rect::from_min_max(
        Pos2::new(rect.min.x + 154.0, rect.min.y + 5.0),
        Pos2::new(rect.max.x - 74.0, rect.max.y - 5.0),
    );
    painter.rect_filled(track, Rounding::ZERO, BG_HUD_RECESSED);
    painter.rect_stroke(track, Rounding::ZERO, Stroke::new(0.8_f32, with_alpha(CYAN, 48)));

    let loop_len = snap.loop_len_beats;
    let beat_pos = snap.beat_pos;

    if loop_len >= 4.0 {
        let total_beats = loop_len.round() as i32;
        for b in 1..total_beats {
            let x = track.min.x + (b as f32 / loop_len) * track.width();
            let bar_line = b % 4 == 0;
            painter.line_segment(
                [Pos2::new(x, track.min.y + 2.0), Pos2::new(x, track.max.y - 2.0)],
                Stroke::new(
                    if bar_line { 1.2_f32 } else { 0.7_f32 },
                    with_alpha(CYAN, if bar_line { 110 } else { 38 }),
                ),
            );
        }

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
                    painter.add(Shape::convex_polygon(
                        chamfer_poly(br, 4.0),
                        blend_opaque(BG_HUD_SURFACE, CYAN, 0.25),
                        Stroke::new(1.0_f32, with_alpha(CYAN, 195)),
                    ));
                    painter.text(
                        Pos2::new(br.min.x + 7.0, br.center().y),
                        Align2::LEFT_CENTER,
                        &ev.short_label,
                        FontId::monospace(10.2),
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
                    painter.add(Shape::convex_polygon(
                        chamfer_poly(br, 4.0),
                        blend_opaque(BG_HUD_SURFACE, CYAN, 0.25),
                        Stroke::new(1.0_f32, with_alpha(CYAN, 195)),
                    ));
                    painter.text(
                        Pos2::new(br.min.x + 7.0, br.center().y),
                        Align2::LEFT_CENTER,
                        lbl,
                        FontId::monospace(10.2),
                        TEXT_PRIMARY,
                    );
                }
            }
        }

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
            FontId::monospace(10.2),
            TEXT_SECONDARY,
        );
    } else if snap.loop_state == 1 {
        painter.text(
            Pos2::new(track.min.x + 12.0, track.center().y),
            Align2::LEFT_CENTER,
            "GRAVANDO ACORDES AO VIVO // CLIQUE [FECHAR LOOP] AO CONCLUIR",
            FontId::monospace(10.2),
            CORAL_RED,
        );
        painter.text(
            Pos2::new(rect.max.x - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{:.1}B", beat_pos),
            FontId::monospace(10.2),
            CORAL_RED,
        );
    } else {
        painter.text(
            Pos2::new(track.min.x + 12.0, track.center().y),
            Align2::LEFT_CENTER,
            "CLIQUE [GRAVAR BASE] OU PRESSIONE [ESPACO] PARA INICIAR LOOP HARMONICO",
            FontId::monospace(10.0),
            TEXT_MUTED,
        );
        painter.text(
            Pos2::new(rect.max.x - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            "0/4",
            FontId::monospace(10.0),
            TEXT_DIM,
        );
    }
}
