use crate::gfx::*;
use crate::ui::Ui;
use ume_engine::matchs::{Announce, AnnounceKind, BASE_H};

pub(super) fn draw(ui: &Ui, p: impl Fn(f32, f32) -> Vec2, s: f32, w: f32, a: &Announce) {
    let age = (a.total - a.time) as f32;
    let pop = (age / 5.0).clamp(0.0, 1.0);
    let sc = 1.12 - 0.12 * pop;
    let alpha = (a.time as f32 / 10.0).min(1.0);
    let label = super::announce_text::label(a);
    let base = if label.chars().count() > 7 { 9.5 } else { 13.0 };
    let size = base * sc;
    let ko = a.kind == AnnounceKind::Ko;
    let accent = if ko {
        Color::new(0.95, 0.28, 0.3, alpha)
    } else {
        Color::new(0.95, 0.72, 0.28, alpha)
    };
    let cy = BASE_H * 0.36;
    let c = p(w / 2.0, cy);
    let font = &ui.display;
    let fs = (size * s).max(9.0) as u16;
    let d = measure_text(&label, Some(font), fs, 1.0);
    let pad_x = 8.0 * s;
    let pad_y = 3.0 * s;
    let pw = d.width + pad_x * 2.0;
    let ph = d.height + pad_y * 2.0;
    let plate = Color::new(0.02, 0.02, 0.05, 0.42 * alpha);
    draw_rectangle(c.x - pw * 0.5, c.y - ph * 0.5, pw, ph, plate);
    let rule = (0.75 * s).max(1.0);
    let line = Color::new(accent.r, accent.g, accent.b, 0.55 * alpha);
    draw_rectangle(
        c.x - pw * 0.5 + 5.0 * s,
        c.y - ph * 0.5,
        pw - 10.0 * s,
        rule,
        line,
    );
    draw_rectangle(
        c.x - pw * 0.5 + 5.0 * s,
        c.y + ph * 0.5 - rule,
        pw - 10.0 * s,
        rule,
        line,
    );
    let tx = c.x - d.width * 0.5;
    let ty = c.y + size * 0.35 * s;
    let shadow = 0.9 * s;
    draw_text_ex(
        &label,
        tx + shadow,
        ty + shadow,
        TextParams {
            font: Some(font),
            font_size: fs,
            color: Color::new(0.02, 0.02, 0.04, 0.7 * alpha),
            ..Default::default()
        },
    );
    draw_text_ex(
        &label,
        tx,
        ty,
        TextParams {
            font: Some(font),
            font_size: fs,
            color: Color::new(1.0, 0.96, 0.9, alpha),
            ..Default::default()
        },
    );
}
