use std::f32::consts::{PI, TAU};

use eframe::egui::{
    self, Color32, Context, FontId, Mesh, Pos2, Rect, Response, Rounding, Sense, Shape, Stroke, Ui,
    Vec2,
};

/// Compile-time premultiplied RGBA helper — guarantees valid OpenGL blending (zero additive glare).
pub const fn rgba_pm(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let rf = (r as u32 * a as u32 + 127) / 255;
    let gf = (g as u32 * a as u32 + 127) / 255;
    let bf = (b as u32 * a as u32 + 127) / 255;
    Color32::from_rgba_premultiplied(rf as u8, gf as u8, bf as u8, a)
}

// ============================================================================
// J.A.R.V.I.S. / Stark Tactical Holographic Palette
// ============================================================================
pub const BG_VOID: Color32 = Color32::from_rgb(4, 7, 11); // #04070B
pub const BG_HUD_PANEL: Color32 = Color32::from_rgb(7, 14, 21); // #070E15
pub const BG_HUD_SURFACE: Color32 = Color32::from_rgb(10, 20, 30); // #0A141E
pub const BG_HUD_ELEVATED: Color32 = Color32::from_rgb(14, 28, 41); // #0E1C29
pub const BG_HUD_RECESSED: Color32 = Color32::from_rgb(5, 10, 15); // #050A0F
pub const BG_HUD_OVERLAY: Color32 = rgba_pm(5, 12, 18, 216);

pub const CYAN: Color32 = Color32::from_rgb(0, 229, 255); // #00E5FF (Jarvis primary)
pub const CYAN_ICE: Color32 = Color32::from_rgb(56, 189, 248); // #38BDF8 (AetherSynth wave)
pub const CYAN_BRIGHT: Color32 = Color32::from_rgb(165, 243, 252); // #A5F3FC
pub const INDIGO: Color32 = Color32::from_rgb(110, 146, 255); // #6E92FF
pub const EMERALD: Color32 = Color32::from_rgb(0, 245, 160); // #00F5A0
pub const AMBER: Color32 = Color32::from_rgb(255, 176, 46); // #FFB02E (Arc Reactor gold)
pub const CORAL_RED: Color32 = Color32::from_rgb(255, 76, 88); // #FF4C58

pub const LINE_SUBTLE: Color32 = rgba_pm(0, 229, 255, 58);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 248, 255);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(164, 206, 224);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(94, 138, 158);
pub const TEXT_DIM: Color32 = Color32::from_rgb(58, 92, 110);

#[inline]
pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

#[inline]
pub fn blend_opaque(base: Color32, tint: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (base.r() as f32 + (tint.r() as f32 - base.r() as f32) * t).round() as u8,
        (base.g() as f32 + (tint.g() as f32 - base.g() as f32) * t).round() as u8,
        (base.b() as f32 + (tint.b() as f32 - base.b() as f32) * t).round() as u8,
    )
}

#[inline]
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t).round() as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t).round() as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t).round() as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t).round() as u8,
    )
}

#[inline]
pub fn ease_out_quint(t: f32) -> f32 {
    let x = 1.0 - t.clamp(0.0, 1.0);
    1.0 - x * x * x * x
}

pub fn load_crisp_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();

    #[cfg(target_os = "linux")]
    let sans_candidates: &[&str] = &[
        "/usr/share/fonts/TTF/Roboto-Medium.ttf",
        "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ];
    #[cfg(target_os = "macos")]
    let sans_candidates: &[&str] = &[
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/HelveticaNeue.ttc",
        "/Library/Fonts/Arial.ttf",
    ];
    #[cfg(target_os = "windows")]
    let sans_candidates: &[&str] = &[
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
    ];
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    let sans_candidates: &[&str] = &[];

    for path in sans_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("jarvis_sans".to_owned(), egui::FontData::from_owned(bytes));
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                fam.insert(0, "jarvis_sans".to_owned());
            }
            break;
        }
    }

    #[cfg(target_os = "linux")]
    let mono_candidates: &[&str] = &[
        "/usr/share/fonts/Adwaita/AdwaitaMono-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    ];
    #[cfg(target_os = "macos")]
    let mono_candidates: &[&str] = &[
        "/System/Library/Fonts/SFNSMono.ttf",
        "/System/Library/Fonts/Menlo.ttc",
    ];
    #[cfg(target_os = "windows")]
    let mono_candidates: &[&str] = &[
        r"C:\Windows\Fonts\cascadiamono.ttf",
        r"C:\Windows\Fonts\consola.ttf",
    ];
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    let mono_candidates: &[&str] = &[];

    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("jarvis_mono".to_owned(), egui::FontData::from_owned(bytes));
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                fam.insert(0, "jarvis_mono".to_owned());
            }
            break;
        }
    }

    ctx.set_fonts(fonts);
}

pub fn apply_obsidian_theme(ctx: &Context) {
    load_crisp_fonts(ctx);

    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.window_fill = BG_HUD_PANEL;
    style.visuals.panel_fill = BG_VOID;
    style.visuals.faint_bg_color = BG_HUD_PANEL;
    style.visuals.extreme_bg_color = BG_VOID;
    style.visuals.override_text_color = Some(TEXT_PRIMARY);
    style.visuals.selection.bg_fill = with_alpha(CYAN, 56);
    style.visuals.selection.stroke = Stroke::new(1.0_f32, CYAN);

    style.visuals.widgets.noninteractive.bg_fill = BG_HUD_PANEL;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE_SUBTLE);
    style.visuals.widgets.noninteractive.rounding = Rounding::same(2.0);

    style.visuals.widgets.inactive.bg_fill = BG_HUD_SURFACE;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, LINE_SUBTLE);
    style.visuals.widgets.inactive.rounding = Rounding::same(2.0);

    style.visuals.widgets.hovered.bg_fill = BG_HUD_ELEVATED;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, CYAN);
    style.visuals.widgets.hovered.rounding = Rounding::same(2.0);

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.animation_time = 0.14;

    ctx.set_style(style);
}

// ============================================================================
// Signature J.A.R.V.I.S. GPU Geometric Primitives
// ============================================================================

/// Smooth GPU radial glow (zero flat circles)
pub fn paint_radial_glow(painter: &egui::Painter, center: Pos2, radius: f32, center_color: Color32) {
    let segs: u32 = 48;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, center_color);
    for i in 0..=segs {
        let ang = (i as f32 / segs as f32) * TAU;
        let pt = Pos2::new(center.x + ang.cos() * radius, center.y + ang.sin() * radius);
        mesh.colored_vertex(pt, Color32::TRANSPARENT);
    }
    for i in 1..=segs {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(Shape::mesh(mesh));
}

/// 45° chamfered octagon/hexagon HUD plate points (cut top-left & bottom-right corners!)
pub fn chamfer_poly(rect: Rect, cut: f32) -> Vec<Pos2> {
    let c = cut.min(rect.width() * 0.35).min(rect.height() * 0.45).max(0.0);
    vec![
        Pos2::new(rect.min.x + c, rect.min.y),
        Pos2::new(rect.max.x, rect.min.y),
        Pos2::new(rect.max.x, rect.max.y - c),
        Pos2::new(rect.max.x - c, rect.max.y),
        Pos2::new(rect.min.x, rect.max.y),
        Pos2::new(rect.min.x, rect.min.y + c),
    ]
}

/// Asymmetric angled FUI plate (top-right & bottom-left square/tabbed, top-left & bottom-right sharp bevel)
/// Inspired by tactical FUI hero action plates.
pub fn asym_tab_poly(rect: Rect, cut: f32) -> Vec<Pos2> {
    let c = cut.min(rect.width() * 0.25).min(rect.height() * 0.45);
    vec![
        Pos2::new(rect.min.x + c, rect.min.y),
        Pos2::new(rect.max.x, rect.min.y),
        Pos2::new(rect.max.x, rect.max.y - c),
        Pos2::new(rect.max.x - c, rect.max.y),
        Pos2::new(rect.min.x, rect.max.y),
        Pos2::new(rect.min.x, rect.min.y + c),
    ]
}

/// Draw a J.A.R.V.I.S. / Stark FUI panel.
/// `with_brackets = true` renders a major container (diagonal tech hatches, heavy top/bottom edge bars & brackets).
/// `with_brackets = false` renders a quiet recessed surface with subtle hairline stroke.
pub fn paint_hud_panel(
    painter: &egui::Painter,
    rect: Rect,
    fill: Color32,
    accent: Color32,
    cut: f32,
    with_brackets: bool,
) {
    let poly = chamfer_poly(rect, cut);
    let border_a = if with_brackets { 120 } else { 42 };
    painter.add(Shape::convex_polygon(
        poly,
        fill,
        Stroke::new(if with_brackets { 1.1_f32 } else { 0.85_f32 }, with_alpha(accent, border_a)),
    ));

    if with_brackets && rect.width() > cut + 64.0 {
        // Thick anchor bars + diagonal micro-hatches on top-right edge (FUI signature)
        painter.line_segment(
            [
                Pos2::new(rect.min.x + cut + 6.0, rect.min.y + 1.5),
                Pos2::new(rect.min.x + cut + (rect.width() * 0.28).min(90.0), rect.min.y + 1.5),
            ],
            Stroke::new(2.2_f32, with_alpha(accent, 185)),
        );
        let hx_end = rect.max.x - 16.0;
        for i in 0..5 {
            let hx = hx_end - i as f32 * 5.5;
            if hx > rect.min.x + cut + 20.0 {
                painter.line_segment(
                    [Pos2::new(hx - 3.0, rect.min.y + 5.5), Pos2::new(hx, rect.min.y + 1.5)],
                    Stroke::new(1.1_f32, with_alpha(accent, 110)),
                );
            }
        }
        painter.line_segment(
            [
                Pos2::new(rect.max.x - cut - (rect.width() * 0.22).min(72.0), rect.max.y - 1.5),
                Pos2::new(rect.max.x - cut - 6.0, rect.max.y - 1.5),
            ],
            Stroke::new(1.8_f32, with_alpha(accent, 145)),
        );
        paint_hud_brackets(painter, rect, cut, accent, 10.0);
    }
}

/// Borderless FUI callout line + 45° elbow + glowing node dot (for clean status telemetry without noisy boxes)
pub fn paint_fui_callout(
    painter: &egui::Painter,
    anchor: Pos2,
    width: f32,
    label: &str,
    accent: Color32,
    text_col: Color32,
) {
    let w = width.max(60.0);
    let y_line = anchor.y + 10.0;
    painter.text(
        Pos2::new(anchor.x + 2.0, anchor.y - 1.0),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::monospace(9.8),
        text_col,
    );
    // Segmented thick + hairline horizontal track + 45° elbow node
    let thick_end = anchor.x + (w * 0.36).min(38.0);
    painter.line_segment(
        [Pos2::new(anchor.x, y_line), Pos2::new(thick_end, y_line)],
        Stroke::new(2.4_f32, with_alpha(accent, 210)),
    );
    let elbow_x = anchor.x + w - 12.0;
    let dot_pos = Pos2::new(anchor.x + w - 4.0, y_line + 6.0);
    painter.add(Shape::line(
        vec![Pos2::new(thick_end, y_line), Pos2::new(elbow_x, y_line), dot_pos],
        Stroke::new(1.0_f32, with_alpha(accent, 110)),
    ));
    painter.circle_filled(dot_pos, 2.4, accent);
    painter.circle_stroke(dot_pos, 4.4, Stroke::new(0.8_f32, with_alpha(accent, 90)));
}

/// FUI Heavy Top/Bottom Data Card (distinct silhouette from buttons and main panels)
pub fn paint_fui_data_card(
    painter: &egui::Painter,
    rect: Rect,
    fill: Color32,
    accent: Color32,
    highlighted: bool,
) {
    let border_col = with_alpha(accent, if highlighted { 175 } else { 42 });
    painter.rect_filled(rect, Rounding::same(2.0), fill);
    painter.rect_stroke(rect, Rounding::same(2.0), Stroke::new(0.8_f32, border_col));

    // Signature heavy top/bottom edge bars & tick dots when highlighted or hovered
    if highlighted {
        painter.line_segment(
            [Pos2::new(rect.min.x + 1.0, rect.min.y + 1.5), Pos2::new(rect.min.x + rect.width() * 0.45, rect.min.y + 1.5)],
            Stroke::new(2.4_f32, accent),
        );
        painter.line_segment(
            [Pos2::new(rect.max.x - rect.width() * 0.35, rect.max.y - 1.5), Pos2::new(rect.max.x - 1.0, rect.max.y - 1.5)],
            Stroke::new(2.0_f32, with_alpha(accent, 200)),
        );
        for i in 0..4 {
            painter.rect_filled(
                Rect::from_min_size(Pos2::new(rect.max.x - 24.0 + i as f32 * 5.0, rect.min.y + 3.0), Vec2::splat(2.0)),
                Rounding::ZERO,
                accent,
            );
        }
    }
}

/// Signature Stark/J.A.R.V.I.S. corner L-brackets around a HUD region
pub fn paint_hud_brackets(
    painter: &egui::Painter,
    rect: Rect,
    cut: f32,
    accent: Color32,
    arm: f32,
) {
    let stroke = Stroke::new(1.6_f32, with_alpha(accent, 210));
    let c = cut.min(rect.width() * 0.25).min(rect.height() * 0.25);

    // Top-left chamfered bracket
    painter.add(Shape::line(
        vec![
            Pos2::new(rect.min.x, rect.min.y + c + arm),
            Pos2::new(rect.min.x, rect.min.y + c),
            Pos2::new(rect.min.x + c, rect.min.y),
            Pos2::new(rect.min.x + c + arm, rect.min.y),
        ],
        stroke,
    ));

    // Top-right crisp L bracket
    painter.add(Shape::line(
        vec![
            Pos2::new(rect.max.x - arm, rect.min.y),
            Pos2::new(rect.max.x, rect.min.y),
            Pos2::new(rect.max.x, rect.min.y + arm),
        ],
        stroke,
    ));

    // Bottom-right chamfered bracket
    painter.add(Shape::line(
        vec![
            Pos2::new(rect.max.x, rect.max.y - c - arm),
            Pos2::new(rect.max.x, rect.max.y - c),
            Pos2::new(rect.max.x - c, rect.max.y),
            Pos2::new(rect.max.x - c - arm, rect.max.y),
        ],
        stroke,
    ));

    // Bottom-left crisp L bracket
    painter.add(Shape::line(
        vec![
            Pos2::new(rect.min.x, rect.max.y - arm),
            Pos2::new(rect.min.x, rect.max.y),
            Pos2::new(rect.min.x + arm, rect.max.y),
        ],
        stroke,
    ));
}

/// Animated J.A.R.V.I.S. concentric holographic gyro/arc-reactor rings
pub fn paint_jarvis_rings(
    painter: &egui::Painter,
    center: Pos2,
    outer_radius: f32,
    time_sec: f32,
    energy: f32,
    accent: Color32,
) {
    let draw_arc = |r: f32, a0: f32, a1: f32, width: f32, col: Color32| {
        let steps = (((a1 - a0).abs() * r / 6.0).ceil() as usize).clamp(8, 64);
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let a = a0 + (a1 - a0) * (i as f32 / steps as f32);
            pts.push(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r));
        }
        painter.add(Shape::line(pts, Stroke::new(width, col)));
    };

    // Outer degree calibration ticks
    let ticks = 48;
    for i in 0..ticks {
        let a = (i as f32 / ticks as f32) * TAU + time_sec * 0.06;
        let major = i % 6 == 0;
        let r0 = outer_radius - if major { 8.0 } else { 4.0 };
        let r1 = outer_radius;
        painter.line_segment(
            [
                Pos2::new(center.x + a.cos() * r0, center.y + a.sin() * r0),
                Pos2::new(center.x + a.cos() * r1, center.y + a.sin() * r1),
            ],
            Stroke::new(
                if major { 1.3_f32 } else { 0.8_f32 },
                with_alpha(accent, if major { 125 } else { 46 }),
            ),
        );
    }

    // Ring 1: Slow clockwise segmented cyan arcs
    let r1 = outer_radius * 0.88;
    let rot1 = time_sec * 0.22;
    for seg in 0..3 {
        let base = rot1 + seg as f32 * (TAU / 3.0);
        draw_arc(r1, base, base + 1.35, 2.2, with_alpha(accent, 115));
        draw_arc(r1, base + 1.48, base + 1.65, 1.2, with_alpha(CYAN_BRIGHT, 165));
    }

    // Ring 2: Counter-rotating inner precision ring
    let r2 = outer_radius * 0.74;
    let rot2 = -time_sec * 0.35;
    painter.circle_stroke(center, r2, Stroke::new(0.8_f32, with_alpha(accent, 40)));
    for seg in 0..4 {
        let base = rot2 + seg as f32 * (PI * 0.5);
        draw_arc(r2, base, base + 0.72, 2.8, with_alpha(CYAN_ICE, 130));
    }

    // Ring 3: Subtle Arc-Reactor Amber energy arcs pulsing with live audio
    let r3 = outer_radius * 0.60;
    let rot3 = time_sec * 0.5;
    let amber_a = (65.0 + energy * 150.0).clamp(60.0, 220.0) as u8;
    draw_arc(r3, rot3, rot3 + 0.85, 2.0, with_alpha(AMBER, amber_a));
    draw_arc(r3, rot3 + PI, rot3 + PI + 0.85, 2.0, with_alpha(AMBER, amber_a));
    painter.circle_stroke(center, r3 - 5.0, Stroke::new(0.9_f32, with_alpha(accent, 55)));
}

/// Subtle sci-fi background blueprint grid
pub fn paint_hud_grid(painter: &egui::Painter, rect: Rect, step: f32, alpha: u8) {
    let col = rgba_pm(0, 229, 255, alpha);
    let mut x = rect.min.x + step;
    while x < rect.max.x {
        painter.line_segment(
            [Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)],
            Stroke::new(0.6_f32, col),
        );
        x += step;
    }
    let mut y = rect.min.y + step;
    while y < rect.max.y {
        painter.line_segment(
            [Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)],
            Stroke::new(0.6_f32, col),
        );
        y += step;
    }
}

// ============================================================================
// Crisp GPU Vector Icons (zero Unicode missing glyphs!)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Chamfered tactical plate with hairline cyan frame
    Tactical,
    /// Luminous active/hero HUD action plate
    Primary,
    /// Low-profile transparent HUD command chip
    Ghost,
    /// Alert crimson command plate
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtnIcon {
    None,
    RecordDot,
    StopSquare,
    Plus,
    ChevronLeft,
    ChevronRight,
    ArrowRight,
    MusicWave,
    Sliders,
    Layers,
}

pub fn paint_btn_icon(painter: &egui::Painter, center: Pos2, icon: BtnIcon, color: Color32) {
    match icon {
        BtnIcon::None => {}
        BtnIcon::RecordDot => {
            painter.circle_stroke(center, 5.5, Stroke::new(1.1_f32, with_alpha(color, 150)));
            painter.circle_filled(center, 3.2, color);
        }
        BtnIcon::StopSquare => {
            let r = Rect::from_center_size(center, Vec2::splat(7.2));
            painter.rect_filled(r, Rounding::same(1.0), color);
        }
        BtnIcon::Plus => {
            painter.line_segment(
                [Pos2::new(center.x - 4.0, center.y), Pos2::new(center.x + 4.0, center.y)],
                Stroke::new(1.6_f32, color),
            );
            painter.line_segment(
                [Pos2::new(center.x, center.y - 4.0), Pos2::new(center.x, center.y + 4.0)],
                Stroke::new(1.6_f32, color),
            );
        }
        BtnIcon::ChevronLeft => {
            let pts = vec![
                Pos2::new(center.x + 2.2, center.y - 4.2),
                Pos2::new(center.x - 2.4, center.y),
                Pos2::new(center.x + 2.2, center.y + 4.2),
            ];
            painter.add(Shape::line(pts, Stroke::new(1.6_f32, color)));
        }
        BtnIcon::ChevronRight => {
            let pts = vec![
                Pos2::new(center.x - 2.2, center.y - 4.2),
                Pos2::new(center.x + 2.4, center.y),
                Pos2::new(center.x - 2.2, center.y + 4.2),
            ];
            painter.add(Shape::line(pts, Stroke::new(1.6_f32, color)));
        }
        BtnIcon::ArrowRight => {
            painter.line_segment(
                [Pos2::new(center.x - 5.5, center.y), Pos2::new(center.x + 4.0, center.y)],
                Stroke::new(1.5_f32, color),
            );
            let pts = vec![
                Pos2::new(center.x + 0.5, center.y - 3.6),
                Pos2::new(center.x + 4.4, center.y),
                Pos2::new(center.x + 0.5, center.y + 3.6),
            ];
            painter.add(Shape::line(pts, Stroke::new(1.5_f32, color)));
        }
        BtnIcon::MusicWave => {
            let heights = [4.0_f32, 8.5, 5.5, 7.0];
            for (i, h) in heights.iter().enumerate() {
                let x = center.x - 4.5 + i as f32 * 3.0;
                painter.line_segment(
                    [Pos2::new(x, center.y - h * 0.5), Pos2::new(x, center.y + h * 0.5)],
                    Stroke::new(1.6_f32, color),
                );
            }
        }
        BtnIcon::Sliders => {
            for row in [-3.0_f32, 3.0] {
                painter.line_segment(
                    [
                        Pos2::new(center.x - 5.0, center.y + row),
                        Pos2::new(center.x + 5.0, center.y + row),
                    ],
                    Stroke::new(1.2_f32, with_alpha(color, 140)),
                );
            }
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(center.x - 1.5, center.y - 3.0), Vec2::splat(3.6)),
                Rounding::ZERO,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(center.x + 2.0, center.y + 3.0), Vec2::splat(3.6)),
                Rounding::ZERO,
                color,
            );
        }
        BtnIcon::Layers => {
            for (i, dy) in [-3.2_f32, 0.0, 3.2].iter().enumerate() {
                let w = if i == 0 { 5.2 } else { 4.2 };
                painter.line_segment(
                    [
                        Pos2::new(center.x - w, center.y + dy),
                        Pos2::new(center.x + w, center.y + dy),
                    ],
                    Stroke::new(1.5_f32, if i == 0 { color } else { with_alpha(color, 165) }),
                );
            }
        }
    }
}

/// J.A.R.V.I.S. Chamfered Holographic Button (45° cut corners, live corner ticks, scan highlight)
#[expect(
    clippy::too_many_arguments,
    reason = "immediate-mode egui button helper called across all UI screens"
)]
pub fn hud_button(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    size: Vec2,
    accent: Color32,
    active: bool,
    variant: ButtonVariant,
    icon: BtnIcon,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let is_hovered = resp.hovered();
    let is_down = resp.is_pointer_button_down_on();

    let press_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id_salt, "press")),
        is_down,
        0.08,
    );
    let hover_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id_salt, "hover")),
        is_hovered,
        0.12,
    );

    let shrink = press_t * 1.4;
    let r = rect.shrink(shrink);
    let cut = (r.height() * 0.24).clamp(5.0, 9.0);
    let painter = ui.painter();

    let (fill, stroke_col, text_col, icon_col, show_notch, glow_alpha) = match variant {
        ButtonVariant::Primary => {
            // Solid high-contrast hero CTA (dark text on bright accent fill)
            let bright = lerp_color(accent, Color32::WHITE, 0.14 * hover_t);
            let f = lerp_color(blend_opaque(accent, BG_HUD_SURFACE, 0.10), bright, if active { 1.0 } else { hover_t });
            let s = with_alpha(accent, 245);
            (f, s, BG_VOID, BG_VOID, false, if active { 55 } else { (26.0 + 30.0 * hover_t) as u8 })
        }
        ButtonVariant::Danger => {
            let f = lerp_color(blend_opaque(BG_HUD_PANEL, CORAL_RED, 0.08), CORAL_RED, hover_t);
            let s = with_alpha(CORAL_RED, (95.0 + 150.0 * hover_t) as u8);
            let t = lerp_color(Color32::from_rgb(255, 160, 168), BG_VOID, hover_t);
            let ic = lerp_color(CORAL_RED, BG_VOID, hover_t);
            (f, s, t, ic, false, (hover_t * 36.0) as u8)
        }
        ButtonVariant::Ghost => {
            // Borderless at rest so navigation & secondary actions never clutter the canvas
            if active {
                let f = blend_opaque(BG_HUD_SURFACE, accent, 0.24 + 0.06 * hover_t);
                (f, with_alpha(accent, 180), TEXT_PRIMARY, accent, true, 18)
            } else {
                let f = lerp_color(Color32::TRANSPARENT, blend_opaque(BG_HUD_SURFACE, accent, 0.14), hover_t);
                let s = lerp_color(Color32::TRANSPARENT, with_alpha(accent, 125), hover_t);
                let t = lerp_color(TEXT_MUTED, TEXT_PRIMARY, hover_t);
                let ic = lerp_color(TEXT_MUTED, accent, hover_t);
                (f, s, t, ic, false, 0)
            }
        }
        ButtonVariant::Tactical => {
            if active {
                let f = blend_opaque(BG_HUD_SURFACE, accent, 0.28 + 0.06 * hover_t);
                (f, with_alpha(accent, 225), TEXT_PRIMARY, accent, true, 32)
            } else {
                let f = lerp_color(BG_HUD_SURFACE, blend_opaque(BG_HUD_ELEVATED, accent, 0.14), hover_t);
                let s = lerp_color(with_alpha(accent, 42), with_alpha(accent, 170), hover_t);
                let t = lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, hover_t);
                let ic = lerp_color(with_alpha(accent, 175), accent, hover_t);
                (f, s, t, ic, active, 0)
            }
        }
    };

    // Distinct shape silhouette per hierarchy tier:
    // Primary uses bold asymmetric angled tab + diagonal micro-hatches; Tactical uses chamfered plate; Ghost uses subtle crisp pill.
    let poly = if variant == ButtonVariant::Primary {
        asym_tab_poly(r, cut + 2.0)
    } else {
        chamfer_poly(r, cut)
    };

    // Subtle outer holographic aura on hero / active buttons
    if glow_alpha > 0 {
        let glow_poly = if variant == ButtonVariant::Primary {
            asym_tab_poly(r.expand(1.8), cut + 2.5)
        } else {
            chamfer_poly(r.expand(1.5), cut + 0.5)
        };
        painter.add(Shape::convex_polygon(
            glow_poly,
            Color32::TRANSPARENT,
            Stroke::new(2.2_f32, with_alpha(accent, glow_alpha)),
        ));
    }

    // Main shape (avoid 0-alpha stroke noise for Ghost at rest)
    let border_stroke = if stroke_col == Color32::TRANSPARENT {
        Stroke::NONE
    } else {
        Stroke::new(if variant == ButtonVariant::Primary { 1.5_f32 } else { 1.0_f32 }, stroke_col)
    };
    if fill != Color32::TRANSPARENT || border_stroke != Stroke::NONE {
        painter.add(Shape::convex_polygon(poly, fill, border_stroke));
    }

    // Diagonal FUI hatch ticks on Primary hero buttons (right corner signature)
    if variant == ButtonVariant::Primary && r.width() >= 96.0 {
        for i in 0..3 {
            let hx = r.max.x - 8.0 - i as f32 * 4.5;
            painter.line_segment(
                [Pos2::new(hx - 2.5, r.min.y + 6.5), Pos2::new(hx, r.min.y + 2.5)],
                Stroke::new(1.2_f32, rgba_pm(4, 7, 11, 140)),
            );
        }
    }

    // Precision top-edge highlight on active/hover tactical buttons
    if variant != ButtonVariant::Primary && (active || hover_t > 0.12) {
        let a = if active { 215 } else { (hover_t * 150.0) as u8 };
        painter.line_segment(
            [
                Pos2::new(r.min.x + cut + 2.0, r.min.y + 1.0),
                Pos2::new(r.max.x - 4.0, r.min.y + 1.0),
            ],
            Stroke::new(1.3_f32, with_alpha(accent, a)),
        );
    }

    // Tactical left status bar inside button
    if show_notch && r.width() >= 68.0 {
        let bar_h = (r.height() - cut - 10.0).max(8.0);
        let bar = Rect::from_min_size(
            Pos2::new(r.min.x + 3.5, r.max.y - bar_h - 4.0),
            Vec2::new(2.4, bar_h),
        );
        painter.rect_filled(bar, Rounding::ZERO, with_alpha(accent, if active { 245 } else { 150 }));
    }

    // Corner micro-dot on top-right
    if active {
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(r.max.x - 5.0, r.min.y + 3.0), Vec2::splat(2.5)),
            Rounding::ZERO,
            accent,
        );
    }

    // Monospace tactical typography + vector icon
    let font_size = if size.y >= 34.0 {
        11.2
    } else if size.y >= 28.0 {
        10.4
    } else {
        9.4
    };
    let font = FontId::monospace(font_size);

    if icon == BtnIcon::None {
        painter.text(r.center(), egui::Align2::CENTER_CENTER, label, font, text_col);
    } else {
        let galley = painter.layout_no_wrap(label.to_string(), font, text_col);
        let icon_space = 15.0;
        let total_w = icon_space + galley.size().x;
        let start_x = r.center().x - total_w * 0.5;
        paint_btn_icon(
            painter,
            Pos2::new(start_x + 5.0, r.center().y),
            icon,
            icon_col,
        );
        painter.galley(
            Pos2::new(start_x + icon_space, r.center().y - galley.size().y * 0.5),
            galley,
            Color32::TRANSPARENT,
        );
    }

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// J.A.R.V.I.S. Chamfered Segmented Mode Switch (ACORDES // MELODIA)
pub fn segmented_toggle(
    ui: &mut Ui,
    id_salt: &str,
    left_label: &str,
    right_label: &str,
    is_right: bool,
    size: Vec2,
    accent: Color32,
) -> Option<bool> {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let mut changed = None;
    if resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let clicked_right = pos.x >= rect.center().x;
            changed = Some(if clicked_right != is_right {
                clicked_right
            } else {
                !is_right
            });
        } else {
            changed = Some(!is_right);
        }
    }

    let raw_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id_salt, "seg")),
        is_right,
        0.16,
    );
    let t = ease_out_quint(raw_t);

    let painter = ui.painter();
    let cut = (rect.height() * 0.24).clamp(6.0, 9.0);
    painter.add(Shape::convex_polygon(
        chamfer_poly(rect, cut),
        BG_HUD_RECESSED,
        Stroke::new(1.0_f32, with_alpha(accent, 75)),
    ));

    let pad = 3.0;
    let half_w = (rect.width() - pad * 2.0) * 0.5;
    let pill_x = rect.min.x + pad + t * half_w;
    let pill_rect = Rect::from_min_size(
        Pos2::new(pill_x, rect.min.y + pad),
        Vec2::new(half_w, rect.height() - pad * 2.0),
    );
    let pcut = (cut - 2.0).max(4.0);

    let thumb_fill = blend_opaque(BG_HUD_SURFACE, accent, 0.30);
    painter.add(Shape::convex_polygon(
        chamfer_poly(pill_rect, pcut),
        thumb_fill,
        Stroke::new(1.2_f32, with_alpha(accent, 225)),
    ));
    // Active top laser line on thumb
    painter.line_segment(
        [
            Pos2::new(pill_rect.min.x + pcut + 2.0, pill_rect.min.y + 1.0),
            Pos2::new(pill_rect.max.x - 3.0, pill_rect.min.y + 1.0),
        ],
        Stroke::new(1.6_f32, accent),
    );

    let left_center = Pos2::new(rect.min.x + rect.width() * 0.25, rect.center().y);
    let right_center = Pos2::new(rect.min.x + rect.width() * 0.75, rect.center().y);
    let font = FontId::monospace(10.8);
    painter.text(
        left_center,
        egui::Align2::CENTER_CENTER,
        left_label,
        font.clone(),
        if !is_right { TEXT_PRIMARY } else { TEXT_MUTED },
    );
    painter.text(
        right_center,
        egui::Align2::CENTER_CENTER,
        right_label,
        font,
        if is_right { TEXT_PRIMARY } else { TEXT_MUTED },
    );

    let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    changed
}

/// J.A.R.V.I.S. technical section header (`// SECTION_TITLE ──────────`)
pub fn section_header(ui: &mut Ui, title: &str, accent: Color32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
    let painter = ui.painter();

    // Small glowing diamond/square telemetry marker
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(rect.min.x + 3.5, rect.center().y), Vec2::splat(4.5)),
        Rounding::ZERO,
        accent,
    );
    let galley = painter.layout_no_wrap(
        title.to_string(),
        FontId::monospace(9.8),
        with_alpha(accent, 220),
    );
    let text_x = rect.min.x + 11.0;
    let line_x0 = text_x + galley.size().x + 8.0;
    painter.galley(
        Pos2::new(text_x, rect.center().y - galley.size().y * 0.5),
        galley,
        Color32::TRANSPARENT,
    );
    if line_x0 + 8.0 < rect.max.x {
        painter.line_segment(
            [
                Pos2::new(line_x0, rect.center().y),
                Pos2::new(rect.max.x, rect.center().y),
            ],
            Stroke::new(0.8_f32, with_alpha(accent, 55)),
        );
    }
}
