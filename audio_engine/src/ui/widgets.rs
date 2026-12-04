use std::f32::consts::{PI, TAU};

use eframe::egui::{self, Color32, FontId, Painter, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};

use crate::audio::telemetry::SCOPE_LEN;
use crate::ui::theme::{
    lerp_color, paint_hud_grid, paint_hud_panel, with_alpha, AMBER, BG_HUD_PANEL, BG_HUD_RECESSED,
    BG_HUD_SURFACE, CYAN, CYAN_BRIGHT, INDIGO, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY,
};

/// J.A.R.V.I.S. Concentric Gyro Radial Cutoff Gauge (outer degree ticks + inner dashed ring + luminous arc)
pub fn cutoff_radial_knob(ui: &mut Ui, cutoff: &mut f32, size: f32, time_sec: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size, size), Sense::drag());
    let mut changed = false;
    if resp.dragged() {
        let delta = -resp.drag_delta().y * 0.0045 + resp.drag_delta().x * 0.0025;
        *cutoff = (*cutoff + delta).clamp(0.05, 1.0);
        changed = true;
    }

    let painter = ui.painter();
    let center = rect.center();
    let outer_r = size * 0.45;
    let arc_r = size * 0.36;
    let inner_r = size * 0.26;

    // Outer tactical calibration ticks
    let tick_count = 36;
    for i in 0..tick_count {
        let a = (135.0 + 270.0 * (i as f32 / (tick_count - 1) as f32)).to_radians();
        let major = i % 6 == 0;
        let r0 = outer_r - if major { 6.5 } else { 3.5 };
        let lit = (i as f32 / (tick_count - 1) as f32) <= *cutoff;
        let col = if lit {
            with_alpha(CYAN, if major { 210 } else { 115 })
        } else {
            with_alpha(CYAN, if major { 48 } else { 22 })
        };
        painter.line_segment(
            [
                Pos2::new(center.x + a.cos() * r0, center.y + a.sin() * r0),
                Pos2::new(center.x + a.cos() * outer_r, center.y + a.sin() * outer_r),
            ],
            Stroke::new(if major { 1.3_f32 } else { 0.8_f32 }, col),
        );
    }

    // Slowly rotating inner holographic dashed ring
    let rot = time_sec * 0.45;
    for seg in 0..4 {
        let a0 = rot + seg as f32 * (PI * 0.5);
        let a1 = a0 + 0.65;
        let mut pts = Vec::with_capacity(12);
        for k in 0..=11 {
            let a = a0 + (a1 - a0) * (k as f32 / 11.0);
            pts.push(Pos2::new(center.x + a.cos() * inner_r, center.y + a.sin() * inner_r));
        }
        painter.add(Shape::line(pts, Stroke::new(1.1_f32, with_alpha(CYAN, 62))));
    }

    // Background track arc
    let start_deg = 135.0_f32;
    let total_deg = 270.0_f32;
    let segs = 36;
    let mut bg_pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let ang = (start_deg + total_deg * (i as f32 / segs as f32)).to_radians();
        bg_pts.push(Pos2::new(
            center.x + ang.cos() * arc_r,
            center.y + ang.sin() * arc_r,
        ));
    }
    painter.add(Shape::line(bg_pts, Stroke::new(4.5_f32, BG_HUD_SURFACE)));

    // Luminous active arc + soft glow
    let active_segs = ((segs as f32) * cutoff.clamp(0.02, 1.0)).round() as usize;
    if active_segs >= 1 {
        let mut active_pts = Vec::with_capacity(active_segs + 1);
        for i in 0..=active_segs {
            let u = i as f32 / segs as f32;
            let a = (start_deg + total_deg * u).to_radians();
            active_pts.push(Pos2::new(center.x + a.cos() * arc_r, center.y + a.sin() * arc_r));
        }
        painter.add(Shape::line(
            active_pts.clone(),
            Stroke::new(8.5_f32, with_alpha(CYAN, 36)),
        ));
        for i in 0..active_segs {
            let u = i as f32 / segs as f32;
            let col = lerp_color(INDIGO, CYAN, u);
            painter.line_segment([active_pts[i], active_pts[i + 1]], Stroke::new(4.2_f32, col));
        }
        if let Some(&tip) = active_pts.last() {
            painter.circle_filled(tip, 3.6, TEXT_PRIMARY);
            painter.circle_stroke(tip, 6.0, Stroke::new(1.3_f32, CYAN));
        }
    }

    // Center telemetry readout
    let hz = 80.0 * (14000.0 / 80.0_f32).powf(cutoff.clamp(0.0, 1.0));
    let hz_label = if hz >= 1000.0 {
        format!("{:.1} kHz", hz / 1000.0)
    } else {
        format!("{:.0} Hz", hz)
    };
    painter.text(
        Pos2::new(center.x, center.y - 6.0),
        egui::Align2::CENTER_CENTER,
        format!("{}%", (*cutoff * 100.0).round() as i32),
        FontId::monospace(17.5),
        TEXT_PRIMARY,
    );
    painter.text(
        Pos2::new(center.x, center.y + 11.0),
        egui::Align2::CENTER_CENTER,
        hz_label,
        FontId::monospace(9.8),
        CYAN_BRIGHT,
    );
    painter.text(
        Pos2::new(center.x, rect.max.y - 4.0),
        egui::Align2::CENTER_CENTER,
        "LPF // CUTOFF",
        FontId::monospace(8.8),
        TEXT_MUTED,
    );

    let _ = resp.on_hover_cursor(egui::CursorIcon::ResizeVertical);
    changed
}

/// J.A.R.V.I.S. Ticked Bipolar Pitch Bend Gauge (-2.0 .. +2.0 st)
pub fn pitch_bend_bar(ui: &mut Ui, pitch_bend: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
    let painter = ui.painter();

    let bar_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.min.y + 9.0),
        Pos2::new(rect.max.x - 42.0, rect.min.y + 18.0),
    );

    // Millimeter tick marks along top of pitch bar
    for i in 0..=16 {
        let u = i as f32 / 16.0;
        let x = bar_rect.min.x + u * bar_rect.width();
        let h = if i == 8 { 5.0 } else if i % 4 == 0 { 3.5 } else { 2.0 };
        painter.line_segment(
            [Pos2::new(x, bar_rect.min.y - h - 1.0), Pos2::new(x, bar_rect.min.y - 1.0)],
            Stroke::new(0.9_f32, with_alpha(CYAN, if i == 8 { 165 } else { 52 })),
        );
    }

    painter.rect_filled(bar_rect, Rounding::same(1.5), BG_HUD_RECESSED);
    painter.rect_stroke(bar_rect, Rounding::same(1.5), Stroke::new(0.9_f32, with_alpha(CYAN, 68)));

    let mid_x = bar_rect.center().x;
    let norm = (pitch_bend / 2.0).clamp(-1.0, 1.0);
    let knob_x = mid_x + norm * (bar_rect.width() * 0.46);
    if norm.abs() > 0.04 {
        let fill_r = Rect::from_min_max(
            Pos2::new(mid_x.min(knob_x), bar_rect.min.y + 1.5),
            Pos2::new(mid_x.max(knob_x), bar_rect.max.y - 1.5),
        );
        painter.rect_filled(fill_r, Rounding::ZERO, with_alpha(INDIGO, 200));
    }

    // Crisp rectangular J.A.R.V.I.S. slider cursor block
    let thumb = Rect::from_center_size(Pos2::new(knob_x, bar_rect.center().y), Vec2::new(7.0, 13.0));
    painter.rect_filled(
        thumb,
        Rounding::same(1.0),
        if norm.abs() > 0.04 { CYAN } else { TEXT_PRIMARY },
    );

    let val_txt = if pitch_bend.abs() < 0.05 {
        "0.0".to_string()
    } else {
        format!("{:+.1}", pitch_bend)
    };
    painter.text(
        Pos2::new(rect.max.x - 1.0, bar_rect.center().y),
        egui::Align2::RIGHT_CENTER,
        val_txt,
        FontId::monospace(10.5),
        if norm.abs() > 0.04 { CYAN_BRIGHT } else { TEXT_MUTED },
    );
}

/// J.A.R.V.I.S. Ruler-Ticked Parameter Slider (inspired directly by reference image #2)
pub fn hud_ruler_slider(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    accent: Color32,
) -> bool {
    let w = ui.available_width();
    let mut changed = false;

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .font(FontId::monospace(9.8))
                .color(TEXT_MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let pct = ((*value - min) / (max - min).max(1e-5) * 100.0).round() as i32;
            ui.label(
                egui::RichText::new(format!("{:02}%", pct))
                    .font(FontId::monospace(10.0))
                    .color(with_alpha(accent, 235)),
            );
        });
    });

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 19.0), Sense::click_and_drag());
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
            *value = min + t * (max - min);
            changed = true;
        }
    }

    let t = ((*value - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
    let painter = ui.painter();

    let track = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.min.y + 8.0),
        Pos2::new(rect.max.x, rect.min.y + 15.0),
    );

    // Millimeter ruler ticks above track
    let ticks = 20;
    for i in 0..=ticks {
        let u = i as f32 / ticks as f32;
        let x = track.min.x + u * track.width();
        let h = if i % 5 == 0 { 4.2 } else { 2.2 };
        let col = if u <= t {
            with_alpha(accent, 145)
        } else {
            with_alpha(accent, 42)
        };
        painter.line_segment(
            [Pos2::new(x, track.min.y - h - 1.0), Pos2::new(x, track.min.y - 1.0)],
            Stroke::new(0.8_f32, col),
        );
    }

    painter.rect_filled(track, Rounding::same(1.5), BG_HUD_RECESSED);
    painter.rect_stroke(track, Rounding::same(1.5), Stroke::new(0.9_f32, with_alpha(accent, 65)));

    let fill_w = (track.width() * t).max(2.0);
    let fill_r = Rect::from_min_size(
        Pos2::new(track.min.x + 1.0, track.min.y + 1.0),
        Vec2::new((fill_w - 2.0).max(0.0), track.height() - 2.0),
    );
    if fill_r.width() > 0.5 {
        painter.rect_filled(fill_r, Rounding::ZERO, with_alpha(accent, 185));
    }

    // Crisp illuminated J.A.R.V.I.S. slider block
    let thumb_x = (track.min.x + track.width() * t).clamp(track.min.x + 4.0, track.max.x - 4.0);
    let th_w = if resp.hovered() || resp.dragged() { 11.0 } else { 9.0 };
    let thumb = Rect::from_center_size(Pos2::new(thumb_x, track.center().y), Vec2::new(th_w, 12.0));
    painter.rect_filled(thumb, Rounding::same(1.5), accent);
    painter.rect_stroke(thumb, Rounding::same(1.5), Stroke::new(1.0_f32, TEXT_PRIMARY));

    let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    changed
}

/// J.A.R.V.I.S. Segmented LED-Block VU Meter (18 discrete glowing bars)
pub fn vu_meter_row(ui: &mut Ui, label: &str, level: f32, accent: Color32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 15.0), Sense::hover());
    let painter = ui.painter();

    painter.text(
        Pos2::new(rect.min.x, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::monospace(9.5),
        TEXT_MUTED,
    );

    let bar_x0 = rect.min.x + 54.0;
    let bar_w = (rect.max.x - bar_x0).max(20.0);
    let segs = 18;
    let gap = 2.0;
    let sw = (bar_w - gap * (segs as f32 - 1.0)) / segs as f32;
    let lvl = level.clamp(0.0, 1.0);
    let lit_count = (lvl * segs as f32).round() as usize;

    for i in 0..segs {
        let sx = bar_x0 + i as f32 * (sw + gap);
        let sr = Rect::from_min_size(Pos2::new(sx, rect.center().y - 3.5), Vec2::new(sw, 7.0));
        let col = if i < lit_count {
            if i >= segs - 2 {
                AMBER
            } else {
                accent
            }
        } else {
            with_alpha(accent, 22)
        };
        painter.rect_filled(sr, Rounding::ZERO, col);
    }
}

/// Live A-Wave Holographic Oscilloscope with blueprint grid & dual glow pass
pub fn paint_oscilloscope(ui: &mut Ui, samples: &[f32; SCOPE_LEN], height: f32, pulse_glow: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
    let painter = ui.painter();

    paint_hud_panel(
        painter,
        rect,
        BG_HUD_RECESSED,
        lerp_color(CYAN, CYAN_BRIGHT, pulse_glow),
        8.0,
        true,
    );
    paint_hud_grid(painter, rect.shrink(3.0), 18.0, 16);

    let mid_y = rect.center().y;
    painter.line_segment(
        [
            Pos2::new(rect.min.x + 6.0, mid_y),
            Pos2::new(rect.max.x - 6.0, mid_y),
        ],
        Stroke::new(0.8_f32, with_alpha(CYAN, 52)),
    );

    let inner_x0 = rect.min.x + 8.0;
    let inner_w = (rect.width() - 16.0).max(4.0);
    let amp = rect.height() * 0.40;

    let mut start = 0usize;
    for i in 1..(SCOPE_LEN / 2) {
        if samples[i - 1] <= 0.0 && samples[i] > 0.0 {
            start = i;
            break;
        }
    }
    let count = (SCOPE_LEN - start).clamp(2, 128);

    let mut pts = Vec::with_capacity(count);
    for (i, &sample) in samples[start..start + count].iter().enumerate() {
        let u = i as f32 / (count - 1) as f32;
        let x = inner_x0 + u * inner_w;
        let y = mid_y - sample.clamp(-1.0, 1.0) * amp;
        pts.push(Pos2::new(x, y));
    }

    painter.add(Shape::line(pts.clone(), Stroke::new(5.0_f32, with_alpha(CYAN, 40))));
    let denom = (pts.len() - 1) as f32;
    for (i, seg) in pts.windows(2).enumerate() {
        let u = i as f32 / denom;
        let col = lerp_color(CYAN, INDIGO, u);
        painter.line_segment([seg[0], seg[1]], Stroke::new(1.7_f32, col));
    }

    painter.text(
        Pos2::new(rect.min.x + 12.0, rect.min.y + 7.0),
        egui::Align2::LEFT_TOP,
        "A-WAVE // LIVE DSP",
        FontId::monospace(8.8),
        with_alpha(CYAN_BRIGHT, 185),
    );
}

/// Crisp GPU vector hand-sign icon for Training Mode & How To Play
pub fn paint_hand_sign_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    shape_idx: usize,
    orientation: &str,
    accent: Color32,
    success: bool,
) {
    let active_col = if success { crate::ui::theme::EMERALD } else { accent };
    let curled_col = TEXT_DIM;

    let (fingers, thumb_mode): ([bool; 4], &str) = match shape_idx {
        0 => ([false, false, false, false], "tuck"),
        1 => ([true, false, false, false], "tuck"),
        2 => ([true, true, false, false], "tuck"),
        3 => ([true, true, true, false], "tuck"),
        4 => ([true, true, true, true], "tuck"),
        5 => ([true, true, true, true], "open"),
        6 => ([false, false, false, true], "open"),
        _ => ([false, false, false, false], "up"),
    };

    let rot: f32 = match orientation {
        "down" => PI,
        "right" => PI * 0.5,
        "left" => -PI * 0.5,
        _ => 0.0,
    };
    let (sin_r, cos_r) = rot.sin_cos();
    let xf = |dx: f32, dy: f32| -> Pos2 {
        Pos2::new(
            center.x + dx * cos_r - dy * sin_r,
            center.y + dx * sin_r + dy * cos_r,
        )
    };

    // Subtle holographic targeting ring behind hand icon
    painter.circle_stroke(center, size * 0.62, Stroke::new(0.8_f32, with_alpha(active_col, 42)));

    let palm_pts = vec![
        xf(-size * 0.28, size * 0.28),
        xf(size * 0.28, size * 0.28),
        xf(size * 0.34, -size * 0.06),
        xf(-size * 0.34, -size * 0.06),
    ];
    painter.add(Shape::convex_polygon(
        palm_pts,
        BG_HUD_PANEL,
        Stroke::new(1.4_f32, active_col),
    ));

    let xs = [-0.24_f32, -0.08, 0.08, 0.24];
    let lens = [0.60_f32, 0.68, 0.62, 0.48];
    for i in 0..4 {
        let bx = size * xs[i];
        let by = -size * 0.08;
        if fingers[i] {
            let p0 = xf(bx, by);
            let p1 = xf(bx, by - size * lens[i]);
            painter.line_segment([p0, p1], Stroke::new(3.8_f32, active_col));
            painter.circle_filled(p1, 2.3, TEXT_PRIMARY);
        } else {
            let p0 = xf(bx, by);
            let p1 = xf(bx, by - size * 0.14);
            painter.line_segment([p0, p1], Stroke::new(3.2_f32, curled_col));
        }
    }

    let t_base = xf(-size * 0.30, size * 0.16);
    match thumb_mode {
        "open" => {
            let t_tip = xf(-size * 0.64, -size * 0.10);
            painter.line_segment([t_base, t_tip], Stroke::new(3.8_f32, active_col));
            painter.circle_filled(t_tip, 2.3, TEXT_PRIMARY);
        }
        "up" => {
            let t_tip = xf(-size * 0.36, -size * 0.56);
            painter.line_segment([t_base, t_tip], Stroke::new(4.2_f32, active_col));
            painter.circle_filled(t_tip, 2.6, TEXT_PRIMARY);
        }
        _ => {
            let t_tip = xf(-size * 0.08, size * 0.12);
            painter.line_segment([t_base, t_tip], Stroke::new(3.0_f32, curled_col));
        }
    }
}

/// Crisp directional arrow icon
pub fn paint_direction_arrow(painter: &Painter, center: Pos2, dir: &str, color: Color32, size: f32) {
    let (dx, dy) = match dir {
        "up" => (0.0, -size),
        "down" => (0.0, size),
        "right" => (size, 0.0),
        "left" => (-size, 0.0),
        _ => return,
    };
    let tail = Pos2::new(center.x - dx * 0.7, center.y - dy * 0.7);
    let head = Pos2::new(center.x + dx * 0.8, center.y + dy * 0.8);
    painter.line_segment([tail, head], Stroke::new(1.8_f32, color));

    let ux = dx / size.max(1.0);
    let uy = dy / size.max(1.0);
    let wing = size * 0.45;
    let w1 = Pos2::new(
        head.x - ux * wing - uy * wing * 0.7,
        head.y - uy * wing + ux * wing * 0.7,
    );
    let w2 = Pos2::new(
        head.x - ux * wing + uy * wing * 0.7,
        head.y - uy * wing - ux * wing * 0.7,
    );
    painter.line_segment([head, w1], Stroke::new(1.8_f32, color));
    painter.line_segment([head, w2], Stroke::new(1.8_f32, color));
}

/// Small decorative J.A.R.V.I.S. rotating micro-radar for camera offline / hero scanner
pub fn paint_scanner_reticle(painter: &Painter, center: Pos2, radius: f32, time_sec: f32) {
    for mult in [1.0_f32, 0.72, 0.45] {
        painter.circle_stroke(
            center,
            radius * mult,
            Stroke::new(0.9_f32, with_alpha(CYAN, (48.0 * mult) as u8)),
        );
    }
    // Crosshairs
    painter.line_segment(
        [
            Pos2::new(center.x - radius * 1.15, center.y),
            Pos2::new(center.x + radius * 1.15, center.y),
        ],
        Stroke::new(0.7_f32, with_alpha(CYAN, 38)),
    );
    painter.line_segment(
        [
            Pos2::new(center.x, center.y - radius * 1.15),
            Pos2::new(center.x, center.y + radius * 1.15),
        ],
        Stroke::new(0.7_f32, with_alpha(CYAN, 38)),
    );
    // Rotating sweep arc
    let a0 = (time_sec * 1.1) % TAU;
    let mut sweep = Vec::with_capacity(20);
    for i in 0..20 {
        let a = a0 + (i as f32 / 19.0) * 1.05;
        sweep.push(Pos2::new(
            center.x + a.cos() * radius * 0.86,
            center.y + a.sin() * radius * 0.86,
        ));
    }
    painter.add(Shape::line(sweep, Stroke::new(2.2_f32, with_alpha(CYAN, 175))));
}
