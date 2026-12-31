use crate::gfx::*;
use crate::poly;
use crate::ui::Ui;
use ume_engine::matchs::{Announce, AnnounceKind, BASE_H};

const POP_TICKS: f32 = 7.0;
const FADE_TICKS: f32 = 10.0;
const LEAN: f32 = 0.3;
const CALL_HEIGHT: f32 = 0.36;
const KO_HEIGHT: f32 = 0.38;
const WIN_HEIGHT: f32 = 0.79;
const MAX_TEXT_SHARE: f32 = 0.82;

struct Look {
    size: f32,
    accent: Color,
    ink: Color,
}

fn look(kind: AnnounceKind, letters: usize) -> Look {
    if kind == AnnounceKind::Ko {
        return Look {
            size: 19.0,
            accent: Color::new(1.0, 0.22, 0.28, 1.0),
            ink: Color::new(1.0, 0.93, 0.85, 1.0),
        };
    }
    let size = if letters > 7 { 10.0 } else { 14.0 };
    Look {
        size,
        accent: Color::new(1.0, 0.74, 0.25, 1.0),
        ink: Color::new(1.0, 0.97, 0.9, 1.0),
    }
}

pub(super) fn height(kind: AnnounceKind) -> f32 {
    match kind {
        AnnounceKind::Ko => KO_HEIGHT,
        AnnounceKind::Win => WIN_HEIGHT,
        _ => CALL_HEIGHT,
    }
}

fn band<P: Fn(f32, f32) -> Vec2>(p: &P, center: (f32, f32), half_w: f32, half_h: f32, core: Color) {
    let (cx, cy) = center;
    let shift = LEAN * half_h;
    let clear = poly::with_a(core, 0.0);
    let half = |from: f32, to: f32| {
        [
            p(from + shift, cy - half_h),
            p(to + shift, cy - half_h),
            p(to - shift, cy + half_h),
            p(from - shift, cy + half_h),
        ]
    };
    let solid = half_w * 0.45;
    poly::grad_h(&half(cx - half_w, cx - solid), clear, core);
    poly::solid(&half(cx - solid, cx + solid), core);
    poly::grad_h(&half(cx + solid, cx + half_w), core, clear);
}

pub(super) fn draw(ui: &Ui, p: impl Fn(f32, f32) -> Vec2, s: f32, w: f32, a: &Announce) {
    let pop = ((a.total - a.time) as f32 / POP_TICKS).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - pop).powi(3);
    let alpha = (a.time as f32 / FADE_TICKS).min(1.0) * ease;
    let label = super::announce_text::label(a);
    let look = look(a.kind, label.chars().count());
    let font = Some(&ui.display);
    let measure = |size: f32| measure_text(&label, font, (size * s).max(9.0) as u16, 1.0).width / s;
    let fit = (w * MAX_TEXT_SHARE / measure(look.size).max(1.0)).min(1.0);
    let size = look.size * fit * (1.5 - 0.5 * ease);
    let (cx, cy) = (w / 2.0, BASE_H * height(a.kind));
    let half_h = look.size * fit * 0.7;
    let half_w = (measure(look.size * fit) * 0.5 + 34.0) * (0.5 + 0.5 * ease);
    band(
        &p,
        (cx, cy),
        half_w,
        half_h,
        Color::new(0.03, 0.02, 0.09, 0.72 * alpha),
    );
    for edge in [-half_h, half_h] {
        band(
            &p,
            (cx - edge * LEAN, cy + edge),
            half_w * 0.92,
            0.4,
            poly::with_a(look.accent, 0.95 * alpha),
        );
    }
    let fs = (size * s).max(9.0) as u16;
    let d = measure_text(&label, font, fs, 1.0);
    let c = p(cx, cy);
    let (x, y) = (c.x - d.width * 0.5, c.y + size * 0.35 * s);
    let put = |dx: f32, dy: f32, color: Color| {
        draw_text_ex(
            &label,
            x + dx,
            y + dy,
            TextParams {
                font,
                font_size: fs,
                color,
                ..Default::default()
            },
        );
    };
    let o = size * 0.045 * s;
    put(o * 1.6, o * 2.2, Color::new(0.0, 0.0, 0.03, 0.6 * alpha));
    for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o)] {
        put(dx, dy, poly::with_a(poly::shade(look.accent, 0.62), alpha));
    }
    put(0.0, 0.0, poly::with_a(look.ink, alpha));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knockout_is_the_loudest_announcement() {
        let ko = look(AnnounceKind::Ko, 4);
        assert!(ko.size > look(AnnounceKind::Fight, 5).size);
        assert!(ko.size < 20.0, "announcements stay discreet");
    }
}
