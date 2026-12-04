use std::f32::consts::{PI, TAU};

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};

use crate::ui::theme::{with_alpha, CYAN, INDIGO};

/// Book-of-Shapes inspired generative parametric background contours ("Flowing Lines").
/// Renders subtle audio- & BPM-reactive harmonic ribbons clipped cleanly to `rect`.
pub fn paint_harmonic_contours(
    painter: &Painter,
    rect: Rect,
    time_sec: f32,
    bpm: f32,
    energy: f32,
    accent: Color32,
) {
    let p = painter.with_clip_rect(rect);
    let e = energy.clamp(0.0, 1.0);
    let bps = bpm.clamp(50.0, 180.0) / 60.0;
    let phase = time_sec * bps * 0.45;

    let ribbons = 8usize;
    let segs = 44usize;
    let base_y = rect.min.y + rect.height() * 0.62;
    let span_y = rect.height() * 0.28;

    for r in 0..ribbons {
        let u = r as f32 / (ribbons - 1) as f32;
        let alpha = (14.0 + (1.0 - (u - 0.5).abs() * 1.6).max(0.0) * (16.0 + e * 22.0)) as u8;
        let col = if r % 2 == 0 {
            with_alpha(accent, alpha)
        } else {
            with_alpha(INDIGO, alpha)
        };

        let mut pts = Vec::with_capacity(segs + 1);
        let y_off = (u - 0.5) * span_y;
        let amp = (8.0 + e * 18.0) * (0.65 + u * 0.55);

        for s in 0..=segs {
            let x_norm = s as f32 / segs as f32;
            let x = rect.min.x + x_norm * rect.width();
            let w1 = (x_norm * TAU * (1.3 + u * 0.6) + phase + u * 2.1).sin();
            let w2 = (x_norm * PI * 3.1 - phase * 0.7 + u * 1.4).cos() * 0.45;
            let y = base_y + y_off + (w1 + w2) * amp;
            pts.push(Pos2::new(x, y));
        }

        p.add(Shape::line(pts, Stroke::new(1.0_f32, col)));
    }
}

/// Book-of-Shapes inspired generative radial field ("Radial Forms").
/// Draws a 12-sector chromatic tick rosette and subtle morphing harmonic polygon around `center`.
pub fn paint_radial_harmonic_mandala(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    time_sec: f32,
    bpm: f32,
    energy: f32,
) {
    let e = energy.clamp(0.0, 1.0);
    let bps = bpm.clamp(50.0, 180.0) / 60.0;
    let rot = time_sec * 0.14;
    let pulse = (time_sec * bps * PI).sin().abs();

    // 1. 48 parametric radial tick spokes (12 major chromatic axes emphasized)
    let spokes = 48usize;
    for i in 0..spokes {
        let a = rot + (i as f32 / spokes as f32) * TAU;
        let major = i % 4 == 0;
        let inner_r = radius * if major { 0.86 } else { 0.94 };
        let outer_r = radius * (1.02 + if major { 0.07 + e * 0.05 } else { 0.02 });
        let alpha = if major {
            (46.0 + e * 55.0) as u8
        } else {
            (18.0 + e * 20.0) as u8
        };
        let (sa, ca) = a.sin_cos();
        painter.line_segment(
            [
                Pos2::new(center.x + ca * inner_r, center.y + sa * inner_r),
                Pos2::new(center.x + ca * outer_r, center.y + sa * outer_r),
            ],
            Stroke::new(if major { 1.1_f32 } else { 0.8_f32 }, with_alpha(CYAN, alpha)),
        );
    }

    // 2. Subtle generative 12-vertex harmonic wave polygon breathing on BPM
    let verts = 36usize;
    let mut poly = Vec::with_capacity(verts + 1);
    let base_r = radius * (0.76 + e * 0.04 + pulse * 0.015);
    for i in 0..=verts {
        let idx = i % verts;
        let a = -rot * 0.65 + (idx as f32 / verts as f32) * TAU;
        let mod_r = (a * 6.0 + time_sec * bps).sin() * (3.0 + e * 7.0);
        let rr = base_r + mod_r;
        poly.push(Pos2::new(center.x + a.cos() * rr, center.y + a.sin() * rr));
    }
    painter.add(Shape::line(
        poly,
        Stroke::new(0.95_f32, with_alpha(INDIGO, (30.0 + e * 38.0) as u8)),
    ));
}

/// Book-of-Shapes inspired generative parametric diamond lattice ("Parametric Grid").
/// Creates a breathable spatial vector field without cluttering foreground controls.
pub fn paint_parametric_diamond_field(
    painter: &Painter,
    rect: Rect,
    time_sec: f32,
    energy: f32,
    accent: Color32,
) {
    let p = painter.with_clip_rect(rect);
    let step = 88.0_f32;
    let e = energy.clamp(0.0, 1.0);
    let c = rect.center();
    let max_d = (rect.width() * 0.6).max(200.0);

    let mut x = rect.min.x + step * 0.5;
    while x < rect.max.x {
        let mut y = rect.min.y + step * 0.5;
        while y < rect.max.y {
            let dx = x - c.x;
            let dy = y - c.y;
            let dist = (dx * dx + dy * dy).sqrt();
            let falloff = (1.0 - (dist / max_d).min(1.0)).powf(1.2);
            let wave = (dist * 0.016 - time_sec * 1.4).sin() * 0.5 + 0.5;
            let r = 3.2 + wave * (2.6 + e * 3.8);
            let alpha = (10.0 + falloff * (18.0 + e * 18.0)) as u8;
            let col = with_alpha(accent, alpha);

            let pts = vec![
                Pos2::new(x, y - r),
                Pos2::new(x + r, y),
                Pos2::new(x, y + r),
                Pos2::new(x - r, y),
                Pos2::new(x, y - r),
            ];
            p.add(Shape::line(pts, Stroke::new(0.9_f32, col)));
            y += step;
        }
        x += step;
    }
}
