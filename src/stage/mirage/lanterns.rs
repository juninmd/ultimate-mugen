use super::art::{get, Piece};
use super::{AQUA, LAMP};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::view::{stamp, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, CLARITY_TICKS, LAMP_REST};

const SIZE: Vec2 = Vec2::new(58.0, 118.0);
const FEET: f32 = 8.0;
const FLAME: f32 = 72.0;

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    let s = view.scale;
    let clarity = ordeal.mirage.clarity as f32 / CLARITY_TICKS as f32;
    for (k, lamp) in ordeal.mirage.lamps().iter().enumerate() {
        let x = view.x(lamp.x);
        if !view.shows(x - 130.0 * s, x + 130.0 * s) {
            continue;
        }
        let burning = lamp.rest == 0;
        let piece = if burning {
            Piece::Lantern
        } else {
            Piece::LanternOut
        };
        if let Some(texture) = get(piece) {
            stamp(
                &texture,
                x - SIZE.x / 2.0 * s,
                view.y(FEET - SIZE.y),
                SIZE.x * s,
                SIZE.y * s,
                None,
                false,
                WHITE,
            );
        }
        let at = view.y(FEET - FLAME);
        let breath = wave(m, 0.08, k as f32 * 2.1);
        additive(|| {
            if burning {
                glow(x, at, (66.0 + 8.0 * breath) * s, faded(LAMP, 0.52));
                glow(x, view.y(6.0), 60.0 * s, faded(LAMP, 0.20));
            } else {
                let back = 1.0 - lamp.rest as f32 / LAMP_REST as f32;
                glow(x, at, 26.0 * s, faded(LAMP, 0.35 * back * back));
            }
        });
    }
    if clarity > 0.0 {
        additive(|| {
            let wash = 0.10 * clarity.min(0.5) * 2.0;
            draw_rectangle(
                view.left,
                view.top,
                view.width,
                view.height,
                faded(AQUA, wash),
            );
        });
    }
}
