use crate::boss_arena::glow::{additive, faded, still};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, GLOBE_REACH, GLOBE_TICKS};

pub(crate) fn draw(view: &View, m: &Match, tone: Color) {
    let Some(globe) = m.ordeal.as_ref().and_then(|ordeal| ordeal.globe) else {
        return;
    };
    let life = (globe.age as f32 / GLOBE_TICKS as f32).clamp(0.0, 1.0);
    let grown = 1.0 - (1.0 - life).powi(3);
    let fade = (1.0 - life).powf(0.7);
    let (x, y, s) = (view.x(globe.x), view.y(globe.y - 50.0), view.scale);
    let radius = GLOBE_REACH * grown * s;
    additive(|| {
        glow(x, y, radius, faded(tone, 0.30 * fade));
        glow(x, y, radius * 0.35, faded(WHITE, 0.55 * fade));
    });
    for (share, width, alpha) in [(1.0, 5.0, 0.9), (0.86, 2.4, 0.6), (0.66, 1.6, 0.4)] {
        draw_circle_lines(
            x,
            y,
            radius * share,
            width * s * fade,
            faded(tone, alpha * fade),
        );
    }
    let turn = if still() { 0.0 } else { life * 5.0 };
    for k in 0..7 {
        let tilt = (k as f32 / 7.0 * 2.0 - 1.0) * 0.85;
        let wide = radius * (1.0 - tilt * tilt).sqrt();
        let start = turn + k as f32 * 1.3;
        let mut last = None;
        for step in 0..=12 {
            let angle = start + step as f32 * 0.22;
            let at = vec2(
                x + angle.cos() * wide,
                y + radius * tilt + angle.sin() * wide * 0.16,
            );
            if let Some(from) = last.replace(at) {
                let from: Vec2 = from;
                draw_line(
                    from.x,
                    from.y,
                    at.x,
                    at.y,
                    2.6 * s * fade,
                    faded(WHITE, 0.75 * fade),
                );
            }
        }
    }
}
