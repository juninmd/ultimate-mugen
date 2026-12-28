use super::art::{get, Piece};
use super::{CORE, FIRE, ICE};
use crate::boss_arena::glow::{additive, faded, scatter, still, wave};
use crate::boss_arena::view::{stamp, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, SNUFFED_TICKS};

const SIZE: Vec2 = Vec2::new(68.0, 78.0);
const ICED: Vec2 = Vec2::new(72.0, 92.0);
const FEET: f32 = 8.0;
const COALS: f32 = 66.0;
const TONGUES: u32 = 9;
const SPARKS: u32 = 9;

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for (k, fire) in ordeal.hearth.fires().iter().enumerate() {
        let half = 110.0 * view.scale;
        let x = view.x(fire.x);
        if !view.shows(x - half, x + half) {
            continue;
        }
        if fire.burns() {
            hearth(view, m, x, k as u32 * 31);
        } else {
            planted(view, Piece::BrazierIced, x, ICED);
            let back = 1.0 - fire.out as f32 / SNUFFED_TICKS as f32;
            let at = view.y(FEET - COALS);
            additive(|| {
                glow(
                    x,
                    at,
                    30.0 * view.scale,
                    faded(FIRE, 0.45 * back * wave(m, 0.2, 0.0)),
                );
                glow(x, at, 44.0 * view.scale, faded(ICE, 0.20));
            });
        }
    }
}

fn planted(view: &View, piece: Piece, x: f32, size: Vec2) {
    let Some(texture) = get(piece) else {
        return;
    };
    let s = view.scale;
    stamp(
        &texture,
        x - size.x / 2.0 * s,
        view.y(FEET - size.y),
        size.x * s,
        size.y * s,
        None,
        false,
        WHITE,
    );
}

fn hearth(view: &View, m: &Match, x: f32, salt: u32) {
    let s = view.scale;
    let coals = view.y(FEET - COALS);
    let breath = wave(m, 0.07, salt as f32);
    additive(|| {
        glow(
            x,
            coals - 12.0 * s,
            (112.0 + 10.0 * breath) * s,
            faded(FIRE, 0.34),
        );
        glow(x, view.y(2.0), 92.0 * s, faded(FIRE, 0.22));
    });
    planted(view, Piece::Brazier, x, SIZE);
    flame(view, m, vec2(x, coals), vec2(24.0, 58.0), salt, 1.0);
    let time = if still() {
        0.0
    } else {
        m.game_time as f32 * 0.012
    };
    additive(|| {
        for k in 0..SPARKS {
            let life = (scatter(k, salt + 5) + time * (0.7 + 0.6 * scatter(k, salt + 6))).fract();
            let sway = (life * 9.0 + k as f32).sin() * 9.0;
            draw_circle(
                x + ((scatter(k, salt + 7) - 0.5) * 34.0 + sway) * s,
                coals - (20.0 + 96.0 * life) * s,
                (1.7 - 1.1 * life) * s,
                faded(CORE, 0.9 * (1.0 - life)),
            );
        }
    });
}

pub(super) fn flame(view: &View, m: &Match, base: Vec2, size: Vec2, salt: u32, alpha: f32) {
    let s = view.scale;
    additive(|| {
        for (share, ink) in [
            (1.0, faded(FIRE, 0.42 * alpha)),
            (0.66, faded(FIRE, 0.62 * alpha)),
            (0.38, faded(CORE, 0.85 * alpha)),
        ] {
            for k in 0..TONGUES {
                let across = (k as f32 + 0.5) / TONGUES as f32 * 2.0 - 1.0;
                let lick = wave(m, 0.21 + 0.09 * scatter(k, salt), k as f32 * 2.1);
                let tall = size.y * share * (1.0 - 0.62 * across * across) * (0.62 + 0.42 * lick);
                let half = size.x * share * 0.30;
                let x = base.x + across * size.x * share * s;
                let bend = (lick - 0.5) * size.x * 0.55 - across * size.x * 0.34;
                let belly = base.y - tall * 0.34 * s;
                let tip = vec2(x + bend * s, base.y - tall * s);
                draw_triangle(
                    vec2(x - half * s, belly),
                    vec2(x + half * s, belly),
                    tip,
                    ink,
                );
                draw_triangle(
                    vec2(x - half * s, belly),
                    vec2(x + half * s, belly),
                    vec2(x, base.y + 2.0 * s),
                    ink,
                );
            }
        }
        glow(
            base.x,
            base.y - size.y * 0.24 * s,
            size.x * 1.1 * s,
            faded(CORE, 0.42 * alpha),
        );
    });
}
