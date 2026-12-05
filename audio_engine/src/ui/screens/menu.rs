use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};

use crate::audio::instruments::InstrumentId;
use crate::ui::logo::paint_brand_mark;
use crate::ui::mozzi3d::{paint_mozzi_3d, MozziMood};
use crate::ui::screens::academy::LESSONS_CATALOG;
use crate::ui::shapes::{
    paint_harmonic_contours, paint_parametric_diamond_field, paint_radial_harmonic_mandala,
};
use crate::ui::theme::{
    blend_opaque, chamfer_poly, hud_button, lerp_color, paint_btn_icon, paint_hud_brackets,
    paint_hud_grid, paint_hud_panel, paint_jarvis_rings, paint_radial_glow, rgba_pm, with_alpha,
    AMBER, BG_HUD_ELEVATED, BG_HUD_PANEL, BG_HUD_RECESSED, BG_VOID, BtnIcon, ButtonVariant,
    CORAL_RED, CYAN, CYAN_BRIGHT, EMERALD, INDIGO, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};
use crate::ui::{AppAction, AppScreen, UiSnapshot};

pub fn draw_main_menu(ui: &mut Ui, snap: &UiSnapshot, actions: &mut Vec<AppAction>) {
    let rect = ui.max_rect();
    let frame = rect.shrink(14.0);
    let min_dim = rect.width().min(rect.height());

    // Structural Layout Grid (Top Header -> Center Hero/Menu Split -> Aligned Bottom Dock)
    let left_x = frame.min.x + 36.0;
    let right_w = (frame.width() * 0.42).clamp(380.0, 520.0);
    let right_x = frame.max.x - right_w - 36.0;
    let left_w = (right_x - left_x - 32.0).clamp(320.0, 540.0);

    let dock_h = 44.0;
    let dock_y = frame.max.y - dock_h - 24.0;
    let stage_top = frame.min.y + 62.0;
    let stage_bot = dock_y - 16.0;
    let stage_h = (stage_bot - stage_top).max(260.0);

    // Ring & Mozzi centered cleanly in the left hero stage BELOW the wordmark (zero overlap!)
    let wordmark_h = 74.0;
    let hero_area_top = stage_top + wordmark_h + 4.0;
    let hero_area_h = (stage_bot - hero_area_top).max(180.0);
    let hero_center = Pos2::new(left_x + left_w * 0.5, hero_area_top + hero_area_h * 0.5);
    let ring_radius = (hero_area_h * 0.48).min(left_w * 0.44).clamp(110.0, 210.0);

    // 1. BACKGROUND VOID, GENERATIVE SHAPES & HOLOGRAPHIC RINGS
    {
        let painter = ui.painter();
        painter.rect_filled(rect, Rounding::ZERO, BG_VOID);
        paint_hud_grid(painter, rect, 48.0, 8);
        paint_parametric_diamond_field(painter, rect, snap.time_sec, snap.master_energy, CYAN);
        paint_harmonic_contours(
            painter,
            rect,
            snap.time_sec,
            snap.bpm,
            snap.master_energy,
            CYAN,
        );

        paint_radial_glow(painter, hero_center, ring_radius * 1.45, rgba_pm(0, 229, 255, 22));
        paint_radial_glow(
            painter,
            Pos2::new(hero_center.x + 60.0, hero_center.y - 30.0),
            ring_radius * 0.95,
            rgba_pm(110, 146, 255, 14),
        );
        paint_radial_harmonic_mandala(
            painter,
            hero_center,
            ring_radius * 0.94,
            snap.time_sec,
            snap.bpm,
            snap.master_energy,
        );
        paint_jarvis_rings(
            painter,
            hero_center,
            ring_radius,
            snap.time_sec * 0.65,
            snap.master_energy,
            with_alpha(CYAN, 95),
        );

        paint_hud_brackets(painter, frame, 14.0, with_alpha(CYAN, 130), 22.0);
        paint_side_telemetry_rails(painter, frame, snap.time_sec);
    }

    // 2. TOP HEADER BAND (System Telemetry Left + Player Profile Card Right)
    let sys_pill = Rect::from_min_size(
        Pos2::new(left_x, frame.min.y + 12.0),
        Vec2::new(292.0, 32.0),
    );
    {
        let p = ui.painter();
        p.add(Shape::convex_polygon(
            chamfer_poly(sys_pill, 6.0),
            BG_HUD_PANEL,
            Stroke::new(1.0_f32, with_alpha(CYAN, 65)),
        ));
        p.rect_filled(
            Rect::from_center_size(Pos2::new(sys_pill.min.x + 14.0, sys_pill.center().y), Vec2::splat(5.0)),
            Rounding::ZERO,
            if snap.vision_online { EMERALD } else { CYAN },
        );
        p.text(
            Pos2::new(sys_pill.min.x + 25.0, sys_pill.center().y),
            Align2::LEFT_CENTER,
            format!(
                "SYS.DSP // {}   |   OPTIC.AI // {}",
                snap.buffer_mode,
                if snap.vision_online { "ONLINE" } else { "STANDBY" }
            ),
            FontId::monospace(9.4),
            TEXT_SECONDARY,
        );
    }

    // Top-right clickable Maestro Profile Card
    let lvl = snap.profile.level();
    let rank_name = snap.profile.rank_title().to_uppercase();
    let (_, _, xp_prog) = snap.profile.level_progress();
    let prof_w = 276.0;
    let prof_rect = Rect::from_min_size(
        Pos2::new(right_x + right_w - prof_w, frame.min.y + 10.0),
        Vec2::new(prof_w, 42.0),
    );
    let prof_resp = ui.interact(prof_rect, ui.make_persistent_id("menu_prof_pill"), Sense::click());
    let prof_hov = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id("menu_prof_hov"),
        prof_resp.hovered(),
        0.12,
    );
    paint_hud_panel(
        ui.painter(),
        prof_rect,
        lerp_color(BG_HUD_PANEL, blend_opaque(BG_HUD_ELEVATED, AMBER, 0.14), prof_hov),
        AMBER,
        8.0,
        false,
    );
    ui.painter().text(
        Pos2::new(prof_rect.min.x + 14.0, prof_rect.min.y + 14.0),
        Align2::LEFT_CENTER,
        format!("{} // LV.{} · {}", snap.profile.player_name.to_uppercase(), lvl, rank_name),
        FontId::monospace(10.0),
        TEXT_PRIMARY,
    );
    ui.painter().text(
        Pos2::new(prof_rect.max.x - 12.0, prof_rect.min.y + 14.0),
        Align2::RIGHT_CENTER,
        format!("{} XP", snap.profile.xp),
        FontId::monospace(9.8),
        AMBER,
    );
    let xp_bar = Rect::from_min_max(
        Pos2::new(prof_rect.min.x + 14.0, prof_rect.max.y - 11.0),
        Pos2::new(prof_rect.max.x - 12.0, prof_rect.max.y - 6.0),
    );
    ui.painter().rect_filled(xp_bar, Rounding::ZERO, BG_HUD_RECESSED);
    ui.painter().rect_filled(
        Rect::from_min_size(xp_bar.min, Vec2::new((xp_bar.width() * xp_prog).max(3.0), xp_bar.height())),
        Rounding::ZERO,
        AMBER,
    );
    if prof_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        actions.push(AppAction::SetScreen(AppScreen::Profile));
    }

    // 3. LEFT HERO WORDMARK + MOZZI 2.5D INSIDE HOLOGRAPHIC RINGS
    {
        let painter = ui.painter();
        let mark_r = Rect::from_min_size(Pos2::new(left_x, stage_top), Vec2::splat(64.0));
        paint_brand_mark(painter, mark_r, snap.time_sec, snap.master_energy, true);

        let tx = mark_r.max.x + 16.0;
        let ty = mark_r.center().y - 10.0;
        painter.text(
            Pos2::new(tx, ty),
            Align2::LEFT_CENTER,
            "Aether",
            FontId::proportional(38.0),
            TEXT_PRIMARY,
        );
        painter.text(
            Pos2::new(tx + 118.0, ty),
            Align2::LEFT_CENTER,
            "Synth",
            FontId::proportional(38.0),
            CYAN,
        );
        painter.text(
            Pos2::new(tx + 2.0, ty + 25.0),
            Align2::LEFT_CENTER,
            "SINTETIZADOR GESTUAL  //  MOZZI",
            FontId::monospace(9.5),
            TEXT_MUTED,
        );

        // Mozzi 2.5D scaled cleanly inside the J.A.R.V.I.S. rings
        let mozzi_sz = (ring_radius * 1.48).clamp(210.0, 320.0);
        let mozzi_r = Rect::from_center_size(
            Pos2::new(hero_center.x, hero_center.y + 6.0),
            Vec2::splat(mozzi_sz),
        );
        let menu_mood = if snap.master_energy > 0.06 {
            MozziMood::Conducting
        } else {
            MozziMood::Idle
        };
        paint_mozzi_3d(
            painter,
            mozzi_r,
            snap.time_sec,
            snap.bpm,
            snap.master_energy,
            menu_mood,
        );
    }

    // 4. RIGHT GAME MENU STACK (001..006 centered vertically in center band)
    let right_rect = Rect::from_min_size(Pos2::new(right_x, stage_top + 10.0), Vec2::new(right_w, stage_h - 10.0));
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
        |ui| {
            // Tactical Header ("SRC // AS-01")
            let (top_hdr, _) = ui.allocate_exact_size(Vec2::new(right_w, 34.0), Sense::hover());
            ui.painter().text(
                Pos2::new(top_hdr.max.x - 36.0, top_hdr.center().y),
                Align2::RIGHT_CENTER,
                "AS-01",
                FontId::monospace(20.0),
                TEXT_PRIMARY,
            );
            let src_r = Rect::from_min_size(
                Pos2::new(top_hdr.max.x - 134.0, top_hdr.min.y + 4.0),
                Vec2::new(34.0, 14.0),
            );
            ui.painter().rect_filled(src_r, Rounding::ZERO, with_alpha(CYAN, 40));
            ui.painter().text(src_r.center(), Align2::CENTER_CENTER, "SRC", FontId::monospace(8.5), CYAN_BRIGHT);
            ui.painter().line_segment(
                [Pos2::new(top_hdr.min.x, top_hdr.max.y), Pos2::new(top_hdr.max.x, top_hdr.max.y)],
                Stroke::new(1.0_f32, with_alpha(CYAN, 70)),
            );

            ui.add_space(16.0);

            let items: [(&str, &str, &str, Color32, bool); 7] = [
                ("001", "JOGAR // PALCO LIVRE", "TOCAR E GRAVAR", CYAN, true),
                ("002", "ACADEMIA", "LICOES E MUSICAS", AMBER, false),
                ("003", "CALIBRAR IA", "AJUSTE DE MAO", EMERALD, false),
                ("004", "PERFIL", "XP E PLACAR", INDIGO, false),
                ("005", "COMO JOGAR", "GUIA RAPIDO", CYAN_BRIGHT, false),
                ("006", "CONFIGURACOES", "CAMERA E SISTEMA", CYAN, false),
                ("007", "SAIR", "FECHAR APP", CORAL_RED, false),
            ];

            let btn_h = ((right_rect.height() - 102.0) / 7.0).clamp(38.0, 52.0);
            for (idx_str, label, sub, accent, is_primary) in items {
                if game_menu_row(ui, idx_str, label, sub, accent, is_primary, Vec2::new(right_w, btn_h)) {
                    match idx_str {
                        "001" => {
                            actions.push(AppAction::SetScreen(AppScreen::Stage));
                            actions.push(AppAction::TrainingStop);
                        }
                        "002" => actions.push(AppAction::SetScreen(AppScreen::Academy)),
                        "003" => actions.push(AppAction::SetScreen(AppScreen::Calibration)),
                        "004" => actions.push(AppAction::SetScreen(AppScreen::Profile)),
                        "005" => actions.push(AppAction::SetScreen(AppScreen::HowToPlay)),
                        "006" => actions.push(AppAction::SetScreen(AppScreen::Settings)),
                        "007" => actions.push(AppAction::Quit),
                        _ => {}
                    }
                }
                ui.add_space(6.0);
            }
        },
    );

    // 5. BOTTOM DOCK BAND (Exact shared baseline Y across Left & Right columns!)
    // Left Dock: Structured Academy / Mastery Progress Module ("03/11" style from reference!)
    let done_cnt = LESSONS_CATALOG
        .iter()
        .filter(|l| snap.profile.has_completed(l.id))
        .count();
    let total_lessons = LESSONS_CATALOG.len().max(1);
    let ac_prog = done_cnt as f32 / total_lessons as f32;

    let left_dock = Rect::from_min_size(Pos2::new(left_x, dock_y), Vec2::new(left_w.min(340.0), dock_h));
    let ac_resp = ui.interact(left_dock, ui.make_persistent_id("menu_dock_academy"), Sense::click());
    let ac_hov = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id("menu_dock_academy_hov"),
        ac_resp.hovered(),
        0.12,
    );
    paint_hud_panel(
        ui.painter(),
        left_dock,
        lerp_color(BG_HUD_PANEL, blend_opaque(BG_HUD_ELEVATED, AMBER, 0.12), ac_hov),
        lerp_color(with_alpha(CYAN, 110), AMBER, ac_hov),
        8.0,
        false,
    );
    ui.painter().text(
        Pos2::new(left_dock.min.x + 14.0, left_dock.min.y + 15.0),
        Align2::LEFT_CENTER,
        format!("ACADEMIA // {:02}/{:02} LICOES", done_cnt, total_lessons),
        FontId::monospace(10.0),
        TEXT_PRIMARY,
    );
    ui.painter().text(
        Pos2::new(left_dock.max.x - 14.0, left_dock.min.y + 15.0),
        Align2::RIGHT_CENTER,
        format!("{} · LV.{}", rank_name, lvl),
        FontId::monospace(9.8),
        AMBER,
    );
    let ac_bar = Rect::from_min_max(
        Pos2::new(left_dock.min.x + 14.0, left_dock.max.y - 12.0),
        Pos2::new(left_dock.max.x - 14.0, left_dock.max.y - 6.0),
    );
    ui.painter().rect_filled(ac_bar, Rounding::ZERO, BG_HUD_RECESSED);
    ui.painter().rect_filled(
        Rect::from_min_size(
            ac_bar.min,
            Vec2::new((ac_bar.width() * ac_prog).max(4.0), ac_bar.height()),
        ),
        Rounding::ZERO,
        if done_cnt > 0 { EMERALD } else { CYAN },
    );
    if ac_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        actions.push(AppAction::SetScreen(AppScreen::Academy));
    }

    // Right Dock: Quick Live Timbre Audition Strip (evenly filling right_w)
    let right_dock = Rect::from_min_size(Pos2::new(right_x, dock_y), Vec2::new(right_w, dock_h));
    paint_hud_panel(ui.painter(), right_dock, BG_HUD_PANEL, CYAN, 8.0, false);
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(right_dock.shrink2(Vec2::new(12.0, 7.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.label(
                egui::RichText::new("TIMBRE")
                    .font(FontId::monospace(9.4))
                    .color(TEXT_MUTED),
            );
            let sp = ui.spacing().item_spacing.x;
            let rem_w = (ui.available_width() - sp * 4.0).max(200.0);
            let inst_w = (rem_w / 5.0).floor();
            for inst in InstrumentId::ALL {
                let active = snap.live_instrument == inst;
                if hud_button(
                    ui,
                    &format!("menu_inst_{}", inst.slug()),
                    inst.short_tag(),
                    Vec2::new(inst_w, 28.0),
                    CYAN,
                    active,
                    if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    },
                    BtnIcon::None,
                )
                .clicked()
                {
                    actions.push(AppAction::SetLiveInstrument(inst));
                    actions.push(AppAction::AuditionNote(60));
                }
            }
        },
    );

    // 6. BOTTOM FOOTER MICRO-TELEMETRY
    ui.painter().text(
        Pos2::new(left_x, frame.max.y - 10.0),
        Align2::LEFT_CENTER,
        format!(
            "CAMERA STANDBY NO MENU  //  GPU NATIVA ({:.0}PX)  //  AUDIO: {}",
            min_dim,
            snap.audio_device_name.to_uppercase()
        ),
        FontId::monospace(9.0),
        TEXT_DIM,
    );
}

fn game_menu_row(
    ui: &mut Ui,
    index: &str,
    label: &str,
    sub: &str,
    accent: Color32,
    is_primary: bool,
    size: Vec2,
) -> bool {
    let (row_r, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id(("gmenu_hov", index)),
        resp.hovered(),
        0.11,
    );
    let press_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id(("gmenu_prs", index)),
        resp.is_pointer_button_down_on(),
        0.07,
    );

    let painter = ui.painter();
    let stripe_w = 24.0;
    let bar_r = Rect::from_min_max(
        Pos2::new(row_r.min.x + press_t * 2.0, row_r.min.y),
        Pos2::new(row_r.max.x - stripe_w - 10.0, row_r.max.y - 10.0),
    );

    let active_t = if is_primary { (0.85 + hover_t * 0.15).min(1.0) } else { hover_t };
    let fill = lerp_color(BG_HUD_PANEL, accent, active_t);
    let border = lerp_color(with_alpha(accent, 95), accent, active_t);
    let text_col = lerp_color(TEXT_PRIMARY, BG_VOID, active_t);
    let sub_col = lerp_color(TEXT_MUTED, rgba_pm(4, 7, 11, 210), active_t);

    painter.add(Shape::convex_polygon(
        chamfer_poly(bar_r, 6.0),
        fill,
        Stroke::new(if active_t > 0.3 { 1.4_f32 } else { 1.0_f32 }, border),
    ));

    painter.text(
        Pos2::new(bar_r.min.x + 16.0, bar_r.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::monospace(14.5),
        text_col,
    );
    painter.text(
        Pos2::new(bar_r.max.x - 36.0, bar_r.center().y),
        Align2::RIGHT_CENTER,
        sub,
        FontId::monospace(9.5),
        sub_col,
    );
    paint_btn_icon(
        painter,
        Pos2::new(bar_r.max.x - 18.0 + hover_t * 2.5, bar_r.center().y),
        BtnIcon::ChevronRight,
        text_col,
    );

    // Diagonal tech stripes block on the right of each row
    let stripe_r = Rect::from_min_max(
        Pos2::new(bar_r.max.x + 8.0, bar_r.min.y + 2.0),
        Pos2::new(row_r.max.x, bar_r.max.y - 2.0),
    );
    let stripe_col = lerp_color(with_alpha(accent, 55), accent, active_t);
    for i in 0..3 {
        let y0 = stripe_r.min.y + (i as f32) * (stripe_r.height() / 3.0);
        let y1 = y0 + 5.0;
        painter.line_segment(
            [Pos2::new(stripe_r.min.x, y1), Pos2::new(stripe_r.max.x, y0)],
            Stroke::new(2.6_f32, stripe_col),
        );
    }

    // Bottom micro-index ("001", "002"...)
    painter.text(
        Pos2::new(bar_r.max.x - 2.0, row_r.max.y - 4.0),
        Align2::RIGHT_CENTER,
        index,
        FontId::monospace(8.5),
        lerp_color(TEXT_DIM, accent, active_t),
    );

    let _ = resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.clicked()
}

fn paint_side_telemetry_rails(painter: &eframe::egui::Painter, frame: Rect, time_sec: f32) {
    let col = with_alpha(CYAN, 70);
    for x in [frame.min.x + 6.0, frame.max.x - 6.0] {
        painter.line_segment(
            [Pos2::new(x, frame.min.y + 42.0), Pos2::new(x, frame.max.y - 42.0)],
            Stroke::new(1.0_f32, col),
        );
        let scan_y = frame.min.y + 50.0 + ((time_sec * 0.25).fract()) * (frame.height() - 100.0);
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(x, scan_y), Vec2::new(3.0, 14.0)),
            Rounding::ZERO,
            CYAN,
        );
    }
}
