use std::f32::consts::PI;

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};

use crate::ui::theme::{
    chamfer_poly, lerp_color, paint_jarvis_rings, paint_radial_glow, rgba_pm, with_alpha,
    BG_HUD_PANEL, CYAN, CYAN_ICE, INDIGO, TEXT_PRIMARY,
};

/// Renders the signature AetherSynth geometric "A" + animated Electric Cyan sine wave
/// fused with subtle J.A.R.V.I.S. holographic calibration rings.
pub fn paint_brand_mark(painter: &Painter, rect: Rect, time_sec: f32, energy: f32, with_card: bool) {
    let s = rect.width().min(rect.height());
    let c = rect.center();

    if with_card {
        let card = Rect::from_center_size(c, eframe::egui::Vec2::splat(s));
        let cut = s * 0.16;
        paint_radial_glow(
            painter,
            c,
            s * 0.72,
            rgba_pm(0, 229, 255, (28.0 + energy * 35.0).clamp(24.0, 68.0) as u8),
        );
        painter.add(Shape::convex_polygon(
            chamfer_poly(card, cut),
            BG_HUD_PANEL,
            Stroke::new(1.3_f32, with_alpha(CYAN, 150)),
        ));
        paint_jarvis_rings(painter, c, s * 0.46, time_sec, energy, CYAN);
    }

    let scale = s / 100.0;
    let p = |x: f32, y: f32| Pos2::new(c.x + (x - 50.0) * scale, c.y + (y - 50.0) * scale);

    // Geometric "A" legs (Liquid Frost)
    let a_pts = vec![p(30.0, 72.0), p(50.0, 26.0), p(70.0, 72.0)];
    let leg_w = (scale * 5.0).max(2.0);
    painter.add(Shape::line(
        a_pts,
        Stroke::new(leg_w, Color32::from_rgb(228, 240, 250)),
    ));
    painter.add(Shape::line(
        vec![p(30.5, 71.0), p(50.0, 27.0), p(69.5, 71.0)],
        Stroke::new((leg_w * 0.22).max(0.8), with_alpha(TEXT_PRIMARY, 185)),
    ));

    // Signature Sine Wave crossbar (#00E5FF -> #6E92FF)
    let steps = 28;
    let wave_w = (scale * 4.2).max(1.8);
    let amp = 8.5 + energy * 4.5 + (time_sec * 1.6).sin() * 1.1;
    let phase_shift = time_sec * 2.2;

    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let x = 26.0 + u * 48.0;
        let envelope = (u * PI).sin();
        let y = 55.0 - (u * 2.0 * PI + phase_shift).sin() * amp * (0.55 + 0.45 * envelope);
        pts.push(p(x, y));
    }

    painter.add(Shape::line(
        pts.clone(),
        Stroke::new(wave_w * 2.1, with_alpha(CYAN, (52.0 + energy * 55.0) as u8)),
    ));

    for i in 0..steps {
        let u = i as f32 / steps as f32;
        let col = lerp_color(CYAN, lerp_color(CYAN_ICE, INDIGO, u), u);
        painter.line_segment([pts[i], pts[i + 1]], Stroke::new(wave_w, col));
    }

    let crest: Vec<Pos2> = pts
        .iter()
        .map(|pt| Pos2::new(pt.x, pt.y - (scale * 0.5).max(0.5)))
        .collect();
    painter.add(Shape::line(
        crest,
        Stroke::new((wave_w * 0.24).max(0.8), with_alpha(TEXT_PRIMARY, 210)),
    ));
}
