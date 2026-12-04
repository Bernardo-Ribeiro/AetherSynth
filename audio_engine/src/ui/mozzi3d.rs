use std::f32::consts::{PI, TAU};

use eframe::egui::{
    epaint::Vertex, Align2, Color32, ColorImage, Context, FontId, Id, Mesh, Painter, Pos2, Rect,
    Rounding, Shape, Stroke, TextureHandle, TextureOptions, Vec2,
};

use crate::ui::theme::{
    chamfer_poly, paint_radial_glow, rgba_pm, with_alpha, AMBER, BG_HUD_SURFACE, CYAN, EMERALD,
    TEXT_PRIMARY,
};

// High-resolution transparent 512x512 RGBA sprites embedded directly in the binary
// (100% cross-platform Linux / macOS / Windows with zero runtime asset path issues).
const SPRITE_IDLE: &[u8] = include_bytes!("../../../assets/mozzi/sprites/idle.png");
const SPRITE_CONDUCTING: &[u8] = include_bytes!("../../../assets/mozzi/sprites/conducting.png");
const SPRITE_HAPPY: &[u8] = include_bytes!("../../../assets/mozzi/sprites/happy.png");
const SPRITE_EXCITED: &[u8] = include_bytes!("../../../assets/mozzi/sprites/excited.png");
const SPRITE_THINKING: &[u8] = include_bytes!("../../../assets/mozzi/sprites/thinking.png");
const SPRITE_COACHING: &[u8] = include_bytes!("../../../assets/mozzi/sprites/coaching.png");
const SPRITE_SAD: &[u8] = include_bytes!("../../../assets/mozzi/sprites/sad.png");
const SPRITE_PROUD: &[u8] = include_bytes!("../../../assets/mozzi/sprites/proud.png");
const SPRITE_VIBING: &[u8] = include_bytes!("../../../assets/mozzi/sprites/vibing.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MozziMood {
    Idle,
    Conducting,
    Happy,
    Excited,
    Thinking,
    Coaching,
    Sad,
    Proud,
    Vibing,
}

impl MozziMood {
    pub fn from_str(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "conducting" | "playing" | "loop" => Self::Conducting,
            "happy" | "celebrating" | "success" => Self::Happy,
            "excited" | "combo" => Self::Excited,
            "thinking" | "curious" | "waiting" => Self::Thinking,
            "coaching" | "hint" | "warning" | "teaching" => Self::Coaching,
            "sad" | "miss" | "error" | "oops" => Self::Sad,
            "proud" | "complete" | "victory" => Self::Proud,
            "vibing" | "chill" | "ambient" => Self::Vibing,
            _ => Self::Idle,
        }
    }

    fn sprite_bytes(self) -> (&'static str, &'static [u8]) {
        match self {
            Self::Idle => ("mozzi_idle", SPRITE_IDLE),
            Self::Conducting => ("mozzi_conducting", SPRITE_CONDUCTING),
            Self::Happy => ("mozzi_happy", SPRITE_HAPPY),
            Self::Excited => ("mozzi_excited", SPRITE_EXCITED),
            Self::Thinking => ("mozzi_thinking", SPRITE_THINKING),
            Self::Coaching => ("mozzi_coaching", SPRITE_COACHING),
            Self::Sad => ("mozzi_sad", SPRITE_SAD),
            Self::Proud => ("mozzi_proud", SPRITE_PROUD),
            Self::Vibing => ("mozzi_vibing", SPRITE_VIBING),
        }
    }
}

#[derive(Clone)]
struct MozziSpriteAtlas {
    idle: TextureHandle,
    conducting: TextureHandle,
    happy: TextureHandle,
    excited: TextureHandle,
    thinking: TextureHandle,
    coaching: TextureHandle,
    sad: TextureHandle,
    proud: TextureHandle,
    vibing: TextureHandle,
}

impl MozziSpriteAtlas {
    fn decode_texture(ctx: &Context, mood: MozziMood) -> TextureHandle {
        let (name, bytes) = mood.sprite_bytes();
        let color_img = match image::load_from_memory_with_format(bytes, image::ImageFormat::Png) {
            Ok(dyn_img) => {
                let rgba = dyn_img.to_rgba8();
                let (w, h) = rgba.dimensions();
                ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw())
            }
            Err(_) => ColorImage::new([2, 2], Color32::TRANSPARENT),
        };
        ctx.load_texture(name, color_img, TextureOptions::LINEAR)
    }

    fn load_all(ctx: &Context) -> Self {
        Self {
            idle: Self::decode_texture(ctx, MozziMood::Idle),
            conducting: Self::decode_texture(ctx, MozziMood::Conducting),
            happy: Self::decode_texture(ctx, MozziMood::Happy),
            excited: Self::decode_texture(ctx, MozziMood::Excited),
            thinking: Self::decode_texture(ctx, MozziMood::Thinking),
            coaching: Self::decode_texture(ctx, MozziMood::Coaching),
            sad: Self::decode_texture(ctx, MozziMood::Sad),
            proud: Self::decode_texture(ctx, MozziMood::Proud),
            vibing: Self::decode_texture(ctx, MozziMood::Vibing),
        }
    }

    fn get(&self, mood: MozziMood) -> &TextureHandle {
        match mood {
            MozziMood::Idle => &self.idle,
            MozziMood::Conducting => &self.conducting,
            MozziMood::Happy => &self.happy,
            MozziMood::Excited => &self.excited,
            MozziMood::Thinking => &self.thinking,
            MozziMood::Coaching => &self.coaching,
            MozziMood::Sad => &self.sad,
            MozziMood::Proud => &self.proud,
            MozziMood::Vibing => &self.vibing,
        }
    }
}

#[derive(Clone, Copy)]
struct MoodTransitionState {
    mood: MozziMood,
    changed_at: f32,
}

fn get_or_init_atlas(ctx: &Context) -> MozziSpriteAtlas {
    let id = Id::new("aethersynth_mozzi_sprite_atlas_v1");
    if let Some(existing) = ctx.data(|d| d.get_temp::<MozziSpriteAtlas>(id)) {
        return existing;
    }
    let atlas = MozziSpriteAtlas::load_all(ctx);
    ctx.data_mut(|d| d.insert_temp(id, atlas.clone()));
    atlas
}

/// Computes a subtle 160ms ease-out scale pop when Mozzi switches expression.
fn mood_switch_pop(ctx: &Context, rect: Rect, mood: MozziMood, time_sec: f32) -> f32 {
    let slot_id = Id::new((
        "mozzi_mood_slot",
        (rect.min.x as i32) / 32,
        (rect.min.y as i32) / 32,
    ));
    let state = ctx.data_mut(|d| {
        let entry = d.get_temp_mut_or_insert_with(slot_id, || MoodTransitionState {
            mood,
            changed_at: time_sec - 1.0,
        });
        if entry.mood != mood {
            entry.mood = mood;
            entry.changed_at = time_sec;
        }
        *entry
    });

    let dt = (time_sec - state.changed_at).clamp(0.0, 0.22);
    if dt >= 0.20 {
        return 1.0;
    }
    // Crisp ease-out micro-overshoot (0.93 -> 1.03 -> 1.00) in 200ms
    let u = dt / 0.20;
    let inv = 1.0 - u;
    1.0 - 0.07 * inv * inv + 0.04 * (u * PI).sin() * inv
}

#[derive(Clone, Copy)]
struct SpriteTransform {
    pivot: Pos2,
    base_size: f32,
    scale_x: f32,
    scale_y: f32,
    angle_rad: f32,
    tint: Color32,
}

/// Renders a rotated, squashed/stretched textured quad anchored at bottom-center pivot (feet).
fn paint_transformed_sprite(painter: &Painter, tex: &TextureHandle, xf: SpriteTransform) {
    let half_w = xf.base_size * 0.5 * xf.scale_x;
    let h = xf.base_size * xf.scale_y;
    // Anchor at 94% down the 512x512 sprite canvas (where Mozzi's shoes sit)
    let top_y = -h * 0.94;
    let bot_y = h * 0.06;

    let (sin_a, cos_a) = xf.angle_rad.sin_cos();
    let xform = |lx: f32, ly: f32| -> Pos2 {
        Pos2::new(
            xf.pivot.x + lx * cos_a - ly * sin_a,
            xf.pivot.y + lx * sin_a + ly * cos_a,
        )
    };

    let p_tl = xform(-half_w, top_y);
    let p_tr = xform(half_w, top_y);
    let p_br = xform(half_w, bot_y);
    let p_bl = xform(-half_w, bot_y);

    let mut mesh = Mesh::with_texture(tex.id());
    mesh.vertices.push(Vertex {
        pos: p_tl,
        uv: Pos2::new(0.0, 0.0),
        color: xf.tint,
    });
    mesh.vertices.push(Vertex {
        pos: p_tr,
        uv: Pos2::new(1.0, 0.0),
        color: xf.tint,
    });
    mesh.vertices.push(Vertex {
        pos: p_br,
        uv: Pos2::new(1.0, 1.0),
        color: xf.tint,
    });
    mesh.vertices.push(Vertex {
        pos: p_bl,
        uv: Pos2::new(0.0, 1.0),
        color: xf.tint,
    });
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

/// Renders Mozzi — 2.5D Pixar-grade animated chibi Mozart mascot on a J.A.R.V.I.S. holo-pedestal!
/// Reacts smoothly in real time to BPM, musical audio energy, and Academy coaching mood at 60+ FPS.
pub fn paint_mozzi_3d(
    painter: &Painter,
    rect: Rect,
    time_sec: f32,
    bpm: f32,
    energy: f32,
    mood: MozziMood,
) {
    let ctx = painter.ctx();
    let atlas = get_or_init_atlas(ctx);
    let tex = atlas.get(mood);

    let s = rect.width().min(rect.height());
    let cx = rect.center().x;
    let ped_y = rect.max.y - s * 0.11;
    let ped_center = Pos2::new(cx, ped_y);

    // Live BPM clock (beats per second)
    let bps = bpm.clamp(50.0, 180.0) / 60.0;
    let beat_angle = time_sec * bps * PI; // 1 half-cycle per beat
    let beat_bounce = beat_angle.sin().abs(); // 0..1 bounce on every beat
    let energy_c = energy.clamp(0.0, 1.0);

    // Per-mood 2.5D squash/stretch, tilt, lift, and aura color choreography
    let (lift_norm, sway_rad, stretch, rim_col, show_notes, note_count) = match mood {
        MozziMood::Idle => {
            let breath = (time_sec * 2.4).sin();
            let sway = (time_sec * 1.05).sin() * 0.024;
            let lift = 0.008 * breath.max(0.0) + 0.012 * beat_bounce * energy_c;
            (lift, sway, 0.016 * breath + 0.015 * energy_c * beat_bounce, CYAN, energy_c > 0.22, 2usize)
        }
        MozziMood::Conducting => {
            let sway = (beat_angle).sin() * 0.062;
            let pulse = beat_bounce.powf(1.6);
            let lift = 0.020 * pulse + 0.014 * energy_c;
            let stretch = (pulse - 0.35) * 0.055;
            (lift, sway, stretch, CYAN, true, 3)
        }
        MozziMood::Happy => {
            let hop = (time_sec * 5.2).sin().abs();
            let sway = (time_sec * 3.4).sin() * 0.068;
            let lift = 0.048 * hop;
            let stretch = (hop - 0.35) * 0.070;
            (lift, sway, stretch, EMERALD, true, 3)
        }
        MozziMood::Excited => {
            let hop = beat_bounce.powf(1.3);
            let sway = (beat_angle).cos() * 0.075;
            let lift = 0.030 + 0.052 * hop;
            let stretch = (hop - 0.3) * 0.075;
            (lift, sway, stretch, CYAN, true, 4)
        }
        MozziMood::Thinking => {
            let breath = (time_sec * 1.9).sin();
            let sway = -0.042 + (time_sec * 1.2).sin() * 0.022;
            let lift = 0.006 * breath.max(0.0);
            (lift, sway, 0.012 * breath, AMBER, false, 0)
        }
        MozziMood::Coaching => {
            let pulse = (time_sec * 3.8).sin();
            let sway = 0.022 + (time_sec * 2.1).sin() * 0.028;
            let lift = 0.012 * pulse.max(0.0);
            (lift, sway, 0.022 * pulse, AMBER, false, 0)
        }
        MozziMood::Sad => {
            let sigh = (time_sec * 1.4).sin();
            let sway = (time_sec * 0.9).sin() * 0.018;
            let lift = -0.006 + 0.005 * sigh;
            (lift, sway, -0.014 + 0.010 * sigh, Color32::from_rgb(90, 145, 220), false, 0)
        }
        MozziMood::Proud => {
            let hover = (time_sec * 2.6).sin();
            let sway = (time_sec * 1.7).sin() * 0.032;
            let lift = 0.018 + 0.018 * hover.abs();
            (lift, sway, 0.020 * hover, AMBER, true, 3)
        }
        MozziMood::Vibing => {
            let groove = (beat_angle * 0.5).sin();
            let sway = groove * 0.078;
            let lift = 0.016 + 0.016 * (beat_angle).cos().abs();
            let stretch = 0.026 * (beat_bounce - 0.4);
            (lift, sway, stretch, CYAN, true, 3)
        }
    };

    let pop = mood_switch_pop(ctx, rect, mood, time_sec);

    // 1. Holographic J.A.R.V.I.S. Ambient Backlight & Projector Pedestal
    paint_radial_glow(
        painter,
        Pos2::new(cx, rect.center().y - s * 0.04),
        s * (0.54 + energy_c * 0.08),
        rgba_pm(
            rim_col.r(),
            rim_col.g(),
            rim_col.b(),
            (22.0 + energy_c * 28.0 + if mood == MozziMood::Proud { 12.0 } else { 0.0 }) as u8,
        ),
    );

    // Foreshortened holographic projector rings under Mozzi's feet
    let ring_expand = 1.0 + energy_c * 0.05 + lift_norm * 0.45;
    for (rx_m, ry_m, alpha) in [(0.35_f32, 0.072_f32, 115u8), (0.24, 0.049, 175), (0.13, 0.026, 215)] {
        let mut pts = Vec::with_capacity(33);
        for i in 0..=32 {
            let a = TAU * (i as f32 / 32.0);
            pts.push(Pos2::new(
                ped_center.x + a.cos() * s * rx_m * ring_expand,
                ped_center.y + a.sin() * s * ry_m * ring_expand,
            ));
        }
        painter.add(Shape::line(
            pts,
            Stroke::new(1.15_f32, with_alpha(rim_col, alpha)),
        ));
    }

    // Soft grounded contact shadow that shrinks when Mozzi jumps!
    let shadow_scale = (1.0 - lift_norm * 3.8).clamp(0.45, 1.05);
    let mut shadow_pts = Vec::with_capacity(24);
    for i in 0..24 {
        let a = TAU * (i as f32 / 24.0);
        shadow_pts.push(Pos2::new(
            ped_center.x + a.cos() * s * 0.21 * shadow_scale,
            ped_center.y + a.sin() * s * 0.040 * shadow_scale,
        ));
    }
    painter.add(Shape::convex_polygon(
        shadow_pts,
        rgba_pm(2, 6, 12, (125.0 * shadow_scale) as u8),
        Stroke::NONE,
    ));

    // 2. Render 2.5D Animated High-Res Mozzi Sprite (volume-preserving squash & stretch!)
    let scale_y = (1.0 + stretch) * pop;
    let scale_x = (1.0 - stretch * 0.65) * pop;
    let sprite_size = s * 0.94;
    let feet_pivot = Pos2::new(cx, ped_y - lift_norm * s);

    paint_transformed_sprite(
        painter,
        tex,
        SpriteTransform {
            pivot: feet_pivot,
            base_size: sprite_size,
            scale_x,
            scale_y,
            angle_rad: sway_rad,
            tint: Color32::WHITE,
        },
    );

    // 3. Floating Holographic Vector Musical Notes when conducting, vibing, or celebrating
    if show_notes && note_count > 0 {
        for i in 0..note_count {
            let phase = (time_sec * 0.85 + i as f32 / (note_count as f32)).fract();
            let side = if i % 2 == 0 { -1.0_f32 } else { 1.0_f32 };
            let nx = cx + side * s * (0.28 + 0.08 * (i as f32 * 0.7).sin()) + (phase * TAU).sin() * 5.0;
            let ny = rect.min.y + s * 0.44 - phase * s * 0.34;
            let alpha = ((1.0 - phase) * (phase * 4.0).min(1.0) * 215.0) as u8;
            let nc = if i % 2 == 1 {
                with_alpha(AMBER, alpha)
            } else {
                with_alpha(CYAN, alpha)
            };
            painter.circle_filled(Pos2::new(nx, ny), 2.8, nc);
            painter.line_segment(
                [Pos2::new(nx + 2.4, ny), Pos2::new(nx + 2.4, ny - 9.5)],
                Stroke::new(1.35_f32, nc),
            );
            painter.line_segment(
                [Pos2::new(nx + 2.4, ny - 9.5), Pos2::new(nx + 7.2, ny - 6.8)],
                Stroke::new(1.45_f32, nc),
            );
        }
    }
}

/// Compact J.A.R.V.I.S. Holographic Speech Bubble for Mozzi
pub fn paint_mozzi_speech_bubble(
    painter: &Painter,
    rect: Rect,
    speaker: &str,
    message: &str,
    accent: Color32,
) {
    painter.add(Shape::convex_polygon(
        chamfer_poly(rect, 7.0),
        BG_HUD_SURFACE,
        Stroke::new(1.0_f32, with_alpha(accent, 130)),
    ));
    painter.rect_filled(
        Rect::from_min_size(Pos2::new(rect.min.x + 8.0, rect.min.y + 7.0), Vec2::new(3.0, 11.0)),
        Rounding::ZERO,
        accent,
    );
    painter.text(
        Pos2::new(rect.min.x + 16.0, rect.min.y + 12.5),
        Align2::LEFT_CENTER,
        speaker,
        FontId::monospace(9.2),
        accent,
    );
    let galley = painter.layout(
        message.to_string(),
        FontId::proportional(11.4),
        TEXT_PRIMARY,
        (rect.width() - 20.0).max(40.0),
    );
    painter.galley(
        Pos2::new(rect.min.x + 10.0, rect.min.y + 23.0),
        galley,
        Color32::TRANSPARENT,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_nine_mozzi_moods() {
        assert_eq!(MozziMood::from_str("idle"), MozziMood::Idle);
        assert_eq!(MozziMood::from_str("conducting"), MozziMood::Conducting);
        assert_eq!(MozziMood::from_str("happy"), MozziMood::Happy);
        assert_eq!(MozziMood::from_str("excited"), MozziMood::Excited);
        assert_eq!(MozziMood::from_str("thinking"), MozziMood::Thinking);
        assert_eq!(MozziMood::from_str("coaching"), MozziMood::Coaching);
        assert_eq!(MozziMood::from_str("sad"), MozziMood::Sad);
        assert_eq!(MozziMood::from_str("proud"), MozziMood::Proud);
        assert_eq!(MozziMood::from_str("vibing"), MozziMood::Vibing);
        assert_eq!(MozziMood::from_str("unknown"), MozziMood::Idle);
    }

    #[test]
    fn embedded_sprites_decode_as_valid_rgba_pngs() {
        let moods = [
            MozziMood::Idle,
            MozziMood::Conducting,
            MozziMood::Happy,
            MozziMood::Excited,
            MozziMood::Thinking,
            MozziMood::Coaching,
            MozziMood::Sad,
            MozziMood::Proud,
            MozziMood::Vibing,
        ];
        for mood in moods {
            let (name, bytes) = mood.sprite_bytes();
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .unwrap_or_else(|e| panic!("Failed to decode {name}: {e}"));
            assert_eq!(img.width(), 512, "{name} width");
            assert_eq!(img.height(), 512, "{name} height");
        }
    }
}
