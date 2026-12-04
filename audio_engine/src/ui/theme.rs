use eframe::egui::{
    self, Color32, Context, FontId, Pos2, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2,
};

// Obsidian & Electric Ice Brand Tokens (derived from assets/logo-primary.svg & logo-icon.svg)
pub const BG_OBSIDIAN: Color32 = Color32::from_rgb(8, 9, 12); // #08090C
pub const BG_SURFACE: Color32 = Color32::from_rgb(16, 18, 25); // #101219
pub const BG_ELEVATED: Color32 = Color32::from_rgb(22, 26, 36); // #161A24
pub const BG_GLASS: Color32 = Color32::from_rgba_premultiplied(14, 17, 26, 218);
pub const BG_OVERLAY_DARK: Color32 = Color32::from_rgba_premultiplied(8, 10, 16, 198);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgba_premultiplied(148, 163, 184, 36);
pub const BORDER_RIM_TOP: Color32 = Color32::from_rgba_premultiplied(255, 255, 255, 58);

pub const ICE_BLUE: Color32 = Color32::from_rgb(56, 189, 248); // #38BDF8
pub const ICE_LIGHT: Color32 = Color32::from_rgb(125, 211, 252); // #7DD3FC
pub const INDIGO: Color32 = Color32::from_rgb(129, 140, 248); // #818CF8
pub const EMERALD: Color32 = Color32::from_rgb(52, 211, 153); // #34D399
pub const AMBER: Color32 = Color32::from_rgb(251, 191, 36); // #FBBF24
pub const CORAL_RED: Color32 = Color32::from_rgb(245, 80, 80); // #F55050

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 250, 252); // #F8FAFC
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(203, 213, 225); // #CBD5E1
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184); // #94A3B8
pub const TEXT_DIM: Color32 = Color32::from_rgb(100, 116, 139); // #64748B

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

/// Strong ease-out curve (inspired by cubic-bezier(0.23, 1, 0.32, 1))
#[inline]
pub fn ease_out_quint(t: f32) -> f32 {
    let x = 1.0 - t.clamp(0.0, 1.0);
    1.0 - x * x * x * x
}

pub fn apply_obsidian_theme(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.window_fill = BG_SURFACE;
    style.visuals.panel_fill = BG_OBSIDIAN;
    style.visuals.faint_bg_color = BG_SURFACE;
    style.visuals.extreme_bg_color = BG_OBSIDIAN;
    style.visuals.override_text_color = Some(TEXT_PRIMARY);
    style.visuals.selection.bg_fill = with_alpha(ICE_BLUE, 72);
    style.visuals.selection.stroke = Stroke::new(1.0_f32, ICE_BLUE);

    style.visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    style.visuals.widgets.noninteractive.rounding = Rounding::same(10.0);

    style.visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    style.visuals.widgets.inactive.rounding = Rounding::same(8.0);

    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(30, 38, 54);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, with_alpha(ICE_BLUE, 150));
    style.visuals.widgets.hovered.rounding = Rounding::same(8.0);

    style.visuals.widgets.active.bg_fill = with_alpha(ICE_BLUE, 50);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.2_f32, ICE_BLUE);
    style.visuals.widgets.active.rounding = Rounding::same(8.0);

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.slider_width = 160.0;
    style.animation_time = 0.14;

    ctx.set_style(style);
}

/// Paint a Liquid Glass container with directional 1px specular top rim
pub fn paint_glass_rect(
    painter: &egui::Painter,
    rect: Rect,
    fill: Color32,
    border: Color32,
    rounding: f32,
) {
    painter.rect(rect, Rounding::same(rounding), fill, Stroke::new(1.0_f32, border));
    // Subtle 1px specular glass rim across the top edge
    if rect.width() > rounding * 2.0 + 4.0 {
        painter.line_segment(
            [
                Pos2::new(rect.min.x + rounding, rect.min.y + 0.8),
                Pos2::new(rect.max.x - rounding, rect.min.y + 0.8),
            ],
            Stroke::new(1.0_f32, BORDER_RIM_TOP),
        );
    }
}

/// Tactile GPU button with subtle scale-on-press (0.97) and Liquid Glass bevel
pub fn tactile_button(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    size: Vec2,
    accent: Color32,
    active: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let is_hovered = resp.hovered();
    let is_down = resp.is_pointer_button_down_on();

    // Smooth press compression (110ms) + hover bloom (140ms)
    let press_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id_salt, "press")),
        is_down,
        0.10,
    );
    let hover_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id_salt, "hover")),
        is_hovered,
        0.14,
    );

    let shrink = press_t * (rect.height() * 0.04).min(1.8);
    let draw_rect = rect.shrink(shrink);

    let base_fill = if active {
        lerp_color(BG_ELEVATED, with_alpha(accent, 75), 0.72)
    } else {
        lerp_color(BG_ELEVATED, Color32::from_rgb(30, 38, 52), hover_t)
    };
    let border_col = if active {
        accent
    } else {
        lerp_color(BORDER_SUBTLE, with_alpha(accent, 190), hover_t)
    };
    let text_col = if active || is_hovered {
        TEXT_PRIMARY
    } else {
        TEXT_SECONDARY
    };

    let painter = ui.painter();
    if active {
        // Subtle outer glow
        painter.rect_stroke(
            draw_rect.expand(1.5),
            Rounding::same(9.5),
            Stroke::new(2.0_f32, with_alpha(accent, 42)),
        );
    }
    paint_glass_rect(painter, draw_rect, base_fill, border_col, 8.0);

    // Subtle accent indicator dot on active state
    let font = FontId::proportional(if size.y >= 36.0 { 13.0 } else { 11.8 });
    painter.text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        text_col,
    );

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Smoothly animated segmented 2-option toggle (e.g. ACORDES | MELODIA)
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
            if clicked_right != is_right {
                changed = Some(clicked_right);
            } else {
                changed = Some(!is_right);
            }
        } else {
            changed = Some(!is_right);
        }
    }

    let raw_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id((id_salt, "seg")),
        is_right,
        0.18,
    );
    let t = ease_out_quint(raw_t);

    let painter = ui.painter();
    paint_glass_rect(painter, rect, BG_SURFACE, BORDER_SUBTLE, 9.0);

    let half_w = (rect.width() - 6.0) * 0.5;
    let pill_x = rect.min.x + 3.0 + t * half_w;
    let pill_rect = Rect::from_min_size(
        Pos2::new(pill_x, rect.min.y + 3.0),
        Vec2::new(half_w, rect.height() - 6.0),
    );
    paint_glass_rect(
        painter,
        pill_rect,
        with_alpha(accent, 64),
        with_alpha(accent, 210),
        6.5,
    );

    let left_center = Pos2::new(rect.min.x + rect.width() * 0.25, rect.center().y);
    let right_center = Pos2::new(rect.min.x + rect.width() * 0.75, rect.center().y);
    let font = FontId::proportional(12.2);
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

/// Compact section header in uppercase monospace tracking
pub fn section_header(ui: &mut Ui, title: &str, accent: Color32) {
    ui.horizontal(|ui| {
        let (dot_rect, _) = ui.allocate_exact_size(Vec2::new(6.0, 12.0), Sense::hover());
        ui.painter()
            .circle_filled(dot_rect.center(), 2.8, accent);
        ui.label(
            egui::RichText::new(title)
                .font(FontId::monospace(10.5))
                .color(TEXT_MUTED)
                .strong(),
        );
    });
}
