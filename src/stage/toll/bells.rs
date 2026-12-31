use super::art::{get, Piece};
use super::GOLD;
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::view::{stamp, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Bell, Match, BELL_REST};

const SIZE: Vec2 = Vec2::new(98.0, 126.0);
const FEET: f32 = 8.0;
const MOUTH: f32 = 46.0;
const WAVES: usize = 4;
const RINGING: f32 = 110.0;

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    let calm = ordeal.toll.duel.is_none() && ordeal.crack == 0;
    for bell in ordeal.toll.bells() {
        let x = view.x(bell.x);
        let half = 130.0 * view.scale;
        if view.shows(x - half, x + half) {
            hangs(view, m, x, bell, calm);
        }
    }
}

fn hangs(view: &View, m: &Match, x: f32, bell: &Bell, calm: bool) {
    let s = view.scale;
    let ready = bell.rest == 0;
    let since = (BELL_REST - bell.rest) as f32;
    let ringing = !ready && since < RINGING;
    let sway = if ringing {
        (since * 0.9).sin() * 2.6 * (1.0 - since / RINGING)
    } else {
        0.0
    };
    if let Some(texture) = get(Piece::Bell) {
        let tint = if ready || ringing {
            WHITE
        } else {
            Color::new(0.58, 0.56, 0.66, 1.0)
        };
        stamp(
            &texture,
            x + (sway - SIZE.x / 2.0) * s,
            view.y(FEET - SIZE.y),
            SIZE.x * s,
            SIZE.y * s,
            None,
            false,
            tint,
        );
    }
    let at = view.y(FEET - MOUTH);
    additive(|| {
        if ringing {
            let fade = 1.0 - since / RINGING;
            glow(x, at, 90.0 * s, faded(GOLD, 0.6 * fade));
            for k in 0..WAVES {
                let run = since - k as f32 * 13.0;
                if run <= 0.0 {
                    continue;
                }
                let reach = (24.0 + run * 3.4) * s;
                let ink = faded(GOLD, 0.7 * fade * (1.0 - run / RINGING));
                draw_circle_lines(x, at, reach, 2.4 * s, ink);
            }
        } else if ready && calm {
            let beat = wave(m, 0.10, 0.0);
            glow(
                x,
                at,
                (56.0 + 8.0 * beat) * s,
                faded(GOLD, 0.20 + 0.16 * beat),
            );
        } else if !ready {
            let back = since / BELL_REST as f32;
            glow(x, at, 34.0 * s, faded(GOLD, 0.24 * back * back));
        }
    });
}
