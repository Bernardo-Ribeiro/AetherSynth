use std::f32::consts::PI;

use eframe::egui::{Color32, Painter, Pos2, Rect, Rounding, Stroke};

use crate::ui::theme::{lerp_color, with_alpha, BG_ELEVATED, BORDER_RIM_TOP, ICE_BLUE, INDIGO, TEXT_PRIMARY};

/// Renders the signature AetherSynth geometric "A" + animated Electric Ice sine wave
/// directly on GPU vectors (faithful to assets/logo-icon.svg & logo-primary.svg).
pub fn paint_brand_mark(painter: &Painter, rect: Rect, time_sec: f32, energy: f32, with_card: bool) {
    let s = rect.width().min(rect.height());
    let c = rect.center();

    if with_card {
        let card = Rect::from_center_size(c, eframe::egui::Vec2::splat(s));
        let r = s * 0.23;
        painter.rect(
            card,
            Rounding::same(r),
            BG_ELEVATED,
            Stroke::new((s * 0.015).max(1.0), BORDER_RIM_TOP),
        );
        // Subtle radial core glow
        painter.circle_filled(
            c,
            s * 0.42,
            with_alpha(ICE_BLUE, (14.0 + energy * 24.0).clamp(10.0, 48.0) as u8),
        );
    }

    let scale = s / 100.0;
    let p = |x: f32, y: f32| Pos2::new(c.x + (x - 50.0) * scale, c.y + (y - 50.0) * scale);

    // Geometric "A" legs (Liquid Frost)
    let a_pts = vec![p(28.0, 74.0), p(50.0, 24.0), p(72.0, 74.0)];
    let leg_w = (scale * 5.2).max(2.0);
    painter.add(eframe::egui::Shape::line(
        a_pts.clone(),
        Stroke::new(leg_w, Color32::from_rgb(226, 232, 240)),
    ));
    // Specular highlight along top of the A
    painter.add(eframe::egui::Shape::line(
        vec![p(28.5, 73.0), p(50.0, 25.0), p(71.5, 73.0)],
        Stroke::new((leg_w * 0.22).max(0.8), with_alpha(TEXT_PRIMARY, 165)),
    ));

    // Signature Sine Wave crossbar (#38BDF8 -> #818CF8) with live subtle oscillation
    let steps = 28;
    let wave_w = (scale * 4.4).max(1.8);
    let amp = 9.0 + energy * 4.5 + (time_sec * 1.6).sin() * 1.2;
    let phase_shift = time_sec * 2.2;

    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let x = 25.0 + u * 50.0;
        let envelope = (u * PI).sin();
        let y = 55.0 - (u * 2.0 * PI + phase_shift).sin() * amp * (0.55 + 0.45 * envelope);
        pts.push(p(x, y));
    }

    // Soft ambient cyan glow behind wave
    painter.add(eframe::egui::Shape::line(
        pts.clone(),
        Stroke::new(wave_w * 2.1, with_alpha(ICE_BLUE, (46.0 + energy * 55.0) as u8)),
    ));

    // Gradient core segments
    for i in 0..steps {
        let u = i as f32 / steps as f32;
        let col = lerp_color(ICE_BLUE, INDIGO, u);
        painter.line_segment([pts[i], pts[i + 1]], Stroke::new(wave_w, col));
    }

    // Crisp white specular crest
    let crest: Vec<Pos2> = pts
        .iter()
        .map(|pt| Pos2::new(pt.x, pt.y - (scale * 0.55).max(0.5)))
        .collect();
    painter.add(eframe::egui::Shape::line(
        crest,
        Stroke::new((wave_w * 0.24).max(0.8), with_alpha(TEXT_PRIMARY, 200)),
    ));
}
