use std::f32::consts::PI;

use eframe::egui::{self, Color32, FontId, Painter, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

use crate::audio::telemetry::SCOPE_LEN;
use crate::ui::theme::{
    lerp_color, paint_glass_rect, with_alpha, AMBER, BG_ELEVATED, BG_SURFACE, BORDER_SUBTLE,
    EMERALD, ICE_BLUE, ICE_LIGHT, INDIGO, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY,
};

/// Vector radial Cutoff knob — displays real Hz + %, interactive via mouse drag too
pub fn cutoff_radial_knob(ui: &mut Ui, cutoff: &mut f32, size: f32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size, size), Sense::drag());
    let mut changed = false;
    if resp.dragged() {
        let delta = -resp.drag_delta().y * 0.0045 + resp.drag_delta().x * 0.0025;
        *cutoff = (*cutoff + delta).clamp(0.05, 1.0);
        changed = true;
    }

    let painter = ui.painter();
    let center = rect.center();
    let radius = size * 0.39;

    // Background arc (135° .. 405°)
    let start_deg = 135.0_f32;
    let total_deg = 270.0_f32;
    let segs = 36;
    let mut bg_pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let ang = (start_deg + total_deg * (i as f32 / segs as f32)).to_radians();
        bg_pts.push(Pos2::new(
            center.x + ang.cos() * radius,
            center.y + ang.sin() * radius,
        ));
    }
    painter.add(egui::Shape::line(
        bg_pts,
        Stroke::new(5.0_f32, Color32::from_rgb(34, 42, 58)),
    ));

    // Active Electric Ice -> Indigo gradient arc
    let active_segs = ((segs as f32) * cutoff.clamp(0.02, 1.0)).round() as usize;
    if active_segs >= 1 {
        for i in 0..active_segs {
            let u0 = i as f32 / segs as f32;
            let u1 = (i + 1) as f32 / segs as f32;
            let a0 = (start_deg + total_deg * u0).to_radians();
            let a1 = (start_deg + total_deg * u1).to_radians();
            let p0 = Pos2::new(center.x + a0.cos() * radius, center.y + a0.sin() * radius);
            let p1 = Pos2::new(center.x + a1.cos() * radius, center.y + a1.sin() * radius);
            let col = lerp_color(INDIGO, ICE_BLUE, u0);
            painter.line_segment([p0, p1], Stroke::new(5.5_f32, col));
        }
        let tip_a = (start_deg + total_deg * cutoff.clamp(0.02, 1.0)).to_radians();
        let tip_p = Pos2::new(center.x + tip_a.cos() * radius, center.y + tip_a.sin() * radius);
        painter.circle_filled(tip_p, 4.5, TEXT_PRIMARY);
        painter.circle_stroke(tip_p, 6.5, Stroke::new(1.5_f32, with_alpha(ICE_BLUE, 160)));
    }

    // Center readout: % and actual filter cutoff frequency in Hz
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
        FontId::monospace(18.0),
        TEXT_PRIMARY,
    );
    painter.text(
        Pos2::new(center.x, center.y + 13.0),
        egui::Align2::CENTER_CENTER,
        hz_label,
        FontId::monospace(10.5),
        ICE_LIGHT,
    );
    painter.text(
        Pos2::new(center.x, rect.max.y - 6.0),
        egui::Align2::CENTER_CENTER,
        "CUTOFF",
        FontId::monospace(9.5),
        TEXT_MUTED,
    );

    let _ = resp.on_hover_cursor(egui::CursorIcon::ResizeVertical);
    changed
}

/// Clean bipolar Pitch Bend indicator (-2.0 .. +2.0 st) with center dead-zone marker
pub fn pitch_bend_bar(ui: &mut Ui, pitch_bend: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
    let painter = ui.painter();

    let bar_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.min.y + 8.0),
        Pos2::new(rect.max.x - 44.0, rect.min.y + 18.0),
    );
    painter.rect_filled(bar_rect, Rounding::same(5.0), BG_ELEVATED);
    painter.rect_stroke(bar_rect, Rounding::same(5.0), Stroke::new(1.0_f32, BORDER_SUBTLE));

    let mid_x = bar_rect.center().x;
    // Neutral center tick
    painter.line_segment(
        [
            Pos2::new(mid_x, bar_rect.min.y - 2.0),
            Pos2::new(mid_x, bar_rect.max.y + 2.0),
        ],
        Stroke::new(1.2_f32, with_alpha(TEXT_MUTED, 140)),
    );

    let norm = (pitch_bend / 2.0).clamp(-1.0, 1.0);
    let knob_x = mid_x + norm * (bar_rect.width() * 0.46);
    if norm.abs() > 0.04 {
        let fill_r = Rect::from_min_max(
            Pos2::new(mid_x.min(knob_x), bar_rect.min.y + 1.5),
            Pos2::new(mid_x.max(knob_x), bar_rect.max.y - 1.5),
        );
        painter.rect_filled(fill_r, Rounding::same(3.5), with_alpha(INDIGO, 190));
    }
    painter.circle_filled(
        Pos2::new(knob_x, bar_rect.center().y),
        5.5,
        if norm.abs() > 0.04 { ICE_BLUE } else { TEXT_PRIMARY },
    );

    let val_txt = if pitch_bend.abs() < 0.05 {
        "0.0".to_string()
    } else {
        format!("{:+.1}", pitch_bend)
    };
    painter.text(
        Pos2::new(rect.max.x - 2.0, bar_rect.center().y),
        egui::Align2::RIGHT_CENTER,
        val_txt,
        FontId::monospace(11.0),
        if norm.abs() > 0.04 { ICE_LIGHT } else { TEXT_MUTED },
    );
}

/// Sleek custom horizontal slider for DSP FX parameters (Resonance, Morph, Reverb, Delay, Volume)
pub fn sleek_param_slider(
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
                .font(FontId::monospace(10.5))
                .color(TEXT_MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let pct = ((*value - min) / (max - min).max(1e-5) * 100.0).round() as i32;
            ui.label(
                egui::RichText::new(format!("{}%", pct))
                    .font(FontId::monospace(10.5))
                    .color(TEXT_PRIMARY),
            );
        });
    });

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::click_and_drag());
    if (resp.dragged() || resp.clicked()) && resp.interact_pointer_pos().is_some() {
        let px = resp.interact_pointer_pos().unwrap().x;
        let t = ((px - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
        *value = min + t * (max - min);
        changed = true;
    }

    let t = ((*value - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
    let track = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.center().y - 3.0),
        Pos2::new(rect.max.x, rect.center().y + 3.0),
    );
    let painter = ui.painter();
    painter.rect_filled(track, Rounding::same(3.0), BG_ELEVATED);

    let fill_w = (track.width() * t).max(3.0);
    let fill_r = Rect::from_min_size(track.min, Vec2::new(fill_w, track.height()));
    painter.rect_filled(fill_r, Rounding::same(3.0), with_alpha(accent, 210));

    let thumb_x = track.min.x + track.width() * t;
    let r = if resp.hovered() || resp.dragged() { 5.8 } else { 4.8 };
    painter.circle_filled(Pos2::new(thumb_x, track.center().y), r, TEXT_PRIMARY);
    painter.circle_stroke(
        Pos2::new(thumb_x, track.center().y),
        r + 1.2,
        Stroke::new(1.2_f32, with_alpha(accent, 180)),
    );

    let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    changed
}

/// Compact VU meter bar for audio layers / master L-R
pub fn vu_meter_row(ui: &mut Ui, label: &str, level: f32, accent: Color32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
    let painter = ui.painter();

    painter.text(
        Pos2::new(rect.min.x, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::monospace(10.0),
        TEXT_MUTED,
    );

    let bar = Rect::from_min_max(
        Pos2::new(rect.min.x + 56.0, rect.center().y - 3.5),
        Pos2::new(rect.max.x, rect.center().y + 3.5),
    );
    painter.rect_filled(bar, Rounding::same(3.0), BG_ELEVATED);

    let lvl = level.clamp(0.0, 1.0);
    if lvl > 0.01 {
        let fill = Rect::from_min_size(bar.min, Vec2::new(bar.width() * lvl, bar.height()));
        let col = if lvl > 0.88 {
            AMBER
        } else {
            accent
        };
        painter.rect_filled(fill, Rounding::same(3.0), col);
    }
}

/// Live A-Wave GPU Oscilloscope reading straight from lock-free Rust DSP ring buffer
pub fn paint_oscilloscope(ui: &mut Ui, samples: &[f32; SCOPE_LEN], height: f32, pulse_glow: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
    let painter = ui.painter();

    paint_glass_rect(
        painter,
        rect,
        BG_SURFACE,
        lerp_color(BORDER_SUBTLE, with_alpha(ICE_BLUE, 140), pulse_glow),
        10.0,
    );

    let mid_y = rect.center().y;
    // Subtle center baseline
    painter.line_segment(
        [
            Pos2::new(rect.min.x + 8.0, mid_y),
            Pos2::new(rect.max.x - 8.0, mid_y),
        ],
        Stroke::new(0.8_f32, with_alpha(TEXT_DIM, 70)),
    );

    let inner_x0 = rect.min.x + 8.0;
    let inner_w = (rect.width() - 16.0).max(4.0);
    let amp = rect.height() * 0.42;

    // Trigger zero-crossing search for rock-steady musical waveform display
    let mut start = 0usize;
    for i in 1..(SCOPE_LEN / 2) {
        if samples[i - 1] <= 0.0 && samples[i] > 0.0 {
            start = i;
            break;
        }
    }
    let count = (SCOPE_LEN - start).min(128).max(2);

    let mut pts = Vec::with_capacity(count);
    for i in 0..count {
        let u = i as f32 / (count - 1) as f32;
        let x = inner_x0 + u * inner_w;
        let y = mid_y - samples[start + i].clamp(-1.0, 1.0) * amp;
        pts.push(Pos2::new(x, y));
    }

    // Ambient glow pass
    painter.add(egui::Shape::line(
        pts.clone(),
        Stroke::new(4.5_f32, with_alpha(ICE_BLUE, 42)),
    ));

    // Gradient core pass (#38BDF8 -> #818CF8)
    for i in 0..(pts.len() - 1) {
        let u = i as f32 / (pts.len() - 1) as f32;
        let col = lerp_color(ICE_BLUE, INDIGO, u);
        painter.line_segment([pts[i], pts[i + 1]], Stroke::new(1.8_f32, col));
    }

    // Tiny label
    painter.text(
        Pos2::new(rect.min.x + 10.0, rect.min.y + 8.0),
        egui::Align2::LEFT_TOP,
        "A-WAVE LIVE",
        FontId::monospace(9.0),
        with_alpha(TEXT_MUTED, 175),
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
    let active_col = if success { EMERALD } else { accent };
    let curled_col = Color32::from_rgb(72, 84, 104);

    let (fingers, thumb_mode): ([bool; 4], &str) = match shape_idx {
        0 => ([false, false, false, false], "tuck"), // Punho
        1 => ([true, false, false, false], "tuck"),  // Do
        2 => ([true, true, false, false], "tuck"),   // Re
        3 => ([true, true, true, false], "tuck"),    // Mi
        4 => ([true, true, true, true], "tuck"),     // Fa
        5 => ([true, true, true, true], "open"),     // Sol
        6 => ([false, false, false, true], "open"),  // La (hang-loose)
        _ => ([false, false, false, false], "up"),   // Si (thumb only)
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

    // Palm hexagon
    let palm_pts = vec![
        xf(-size * 0.28, size * 0.28),
        xf(size * 0.28, size * 0.28),
        xf(size * 0.34, -size * 0.06),
        xf(-size * 0.34, -size * 0.06),
    ];
    painter.add(egui::Shape::convex_polygon(
        palm_pts,
        Color32::from_rgb(26, 32, 46),
        Stroke::new(1.5_f32, active_col),
    ));

    // 4 fingers
    let xs = [-0.24_f32, -0.08, 0.08, 0.24];
    let lens = [0.60_f32, 0.68, 0.62, 0.48];
    for i in 0..4 {
        let bx = size * xs[i];
        let by = -size * 0.08;
        if fingers[i] {
            let p0 = xf(bx, by);
            let p1 = xf(bx, by - size * lens[i]);
            painter.line_segment([p0, p1], Stroke::new(4.2_f32, active_col));
            painter.circle_filled(p1, 2.5, TEXT_PRIMARY);
        } else {
            let p0 = xf(bx, by);
            let p1 = xf(bx, by - size * 0.14);
            painter.line_segment([p0, p1], Stroke::new(3.5_f32, curled_col));
        }
    }

    // Thumb
    let t_base = xf(-size * 0.30, size * 0.16);
    match thumb_mode {
        "open" => {
            let t_tip = xf(-size * 0.64, -size * 0.10);
            painter.line_segment([t_base, t_tip], Stroke::new(4.2_f32, active_col));
            painter.circle_filled(t_tip, 2.5, TEXT_PRIMARY);
        }
        "up" => {
            let t_tip = xf(-size * 0.36, -size * 0.56);
            painter.line_segment([t_base, t_tip], Stroke::new(4.5_f32, active_col));
            painter.circle_filled(t_tip, 2.8, TEXT_PRIMARY);
        }
        _ => {
            let t_tip = xf(-size * 0.08, size * 0.12);
            painter.line_segment([t_base, t_tip], Stroke::new(3.2_f32, curled_col));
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
    painter.line_segment([tail, head], Stroke::new(2.0_f32, color));

    // Arrowhead wings
    let ux = dx / size.max(1.0);
    let uy = dy / size.max(1.0);
    let wing = size * 0.45;
    let w1 = Pos2::new(head.x - ux * wing - uy * wing * 0.7, head.y - uy * wing + ux * wing * 0.7);
    let w2 = Pos2::new(head.x - ux * wing + uy * wing * 0.7, head.y - uy * wing - ux * wing * 0.7);
    painter.line_segment([head, w1], Stroke::new(2.0_f32, color));
    painter.line_segment([head, w2], Stroke::new(2.0_f32, color));
}
