use super::art::{get, Piece};
use super::{MOON, VIOLET};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::view::{stamp, View};
use crate::gfx::*;
use crate::poly;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Mirror, DULL_TICKS};

const SIZE: Vec2 = Vec2::new(84.0, 118.0);
const FEET: f32 = 8.0;
const FACE: f32 = 57.0;
const RAYS: u32 = 8;
const CHEST: f32 = 54.0;

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for mirror in ordeal.moon.mirrors() {
        let half = 120.0 * view.scale;
        let x = view.x(mirror.x);
        if view.shows(x - half, x + half) {
            stands(view, m, x, mirror, ordeal.moon.lights(mirror.x));
        }
    }
}

fn stands(view: &View, m: &Match, x: f32, mirror: &Mirror, lit: bool) {
    let s = view.scale;
    let bright = mirror.dull == 0;
    let piece = if bright {
        Piece::Mirror
    } else {
        Piece::MirrorDull
    };
    let face = view.y(FEET - FACE);
    let ready = bright && lit;
    if let Some(texture) = get(piece) {
        let (left, top) = (x - SIZE.x / 2.0 * s, view.y(FEET - SIZE.y));
        let tint = if ready || !bright {
            WHITE
        } else {
            Color::new(0.62, 0.60, 0.78, 1.0)
        };
        stamp(
            &texture,
            left,
            top,
            SIZE.x * s,
            SIZE.y * s,
            None,
            false,
            tint,
        );
    }
    additive(|| {
        if ready {
            let beat = wave(m, 0.16, 0.0);
            glow(x, face, (74.0 + 10.0 * beat) * s, faded(MOON, 0.62));
            for k in 0..RAYS {
                let angle = k as f32 / RAYS as f32 * std::f32::consts::TAU + beat * 0.12;
                let way = vec2(angle.cos(), angle.sin());
                let (from, to) = (
                    vec2(x, face) + way * 25.0 * s,
                    vec2(x, face) + way * (38.0 + 9.0 * beat) * s,
                );
                draw_line(from.x, from.y, to.x, to.y, 1.8 * s, faded(WHITE, 0.85));
            }
        } else if bright {
            glow(x, face, 44.0 * s, faded(VIOLET, 0.20));
        } else {
            let back = 1.0 - mirror.dull as f32 / DULL_TICKS as f32;
            glow(x, face, 34.0 * s, faded(VIOLET, 0.30 * back * back));
        }
    });
}

pub(super) fn glint(view: &View, m: &Match) {
    let Some(glint) = m.ordeal.as_ref().and_then(|ordeal| ordeal.moon.glint) else {
        return;
    };
    let s = view.scale;
    let from = vec2(view.x(glint.from), view.y(FEET - FACE));
    let to = vec2(view.x(glint.x), view.y(-CHEST));
    additive(|| {
        for (half, alpha) in [(17.0, 0.22), (9.0, 0.42), (3.4, 0.95)] {
            let wide = half * s;
            let quad = [
                vec2(from.x, from.y - wide * 0.5),
                vec2(to.x, to.y - wide),
                vec2(to.x, to.y + wide),
                vec2(from.x, from.y + wide * 0.5),
            ];
            poly::solid(&quad, faded(if half < 5.0 { WHITE } else { MOON }, alpha));
        }
        glow(from.x, from.y, 70.0 * s, faded(MOON, 0.8));
        glow(to.x, to.y, 58.0 * s, faded(WHITE, 0.85));
    });
}
