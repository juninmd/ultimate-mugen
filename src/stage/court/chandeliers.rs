use super::art::{get, Piece};
use super::{BLOOD, FLAME};
use crate::boss_arena::glow::{additive, faded, scatter, wave};
use crate::boss_arena::view::{stamp, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Chandelier, Match, CHANDELIER_FALL, CHANDELIER_REST};

const LUSTRE: Vec2 = Vec2::new(136.0, 110.0);
const WRECK: Vec2 = Vec2::new(150.0, 66.0);
const WINCH: Vec2 = Vec2::new(40.0, 70.0);
const HANGS: f32 = 146.0;
const FEET: f32 = 7.0;
const ROPE_AT: f32 = 6.0;
const CEILING: f32 = 520.0;
const REACH: f32 = 105.0;
const HOIST: i32 = 90;
const EMBERS: i32 = 60;
const ROPE: Color = Color::new(0.44, 0.31, 0.18, 1.0);
const CHAIN: Color = Color::new(0.16, 0.16, 0.20, 1.0);

fn lift(chandelier: &Chandelier) -> Option<f32> {
    if chandelier.falling > 0 {
        let run = 1.0 - chandelier.falling as f32 / CHANDELIER_FALL as f32;
        return Some(HANGS * (1.0 - run * run));
    }
    match chandelier.rest {
        0 => Some(HANGS),
        rest if rest < HOIST => Some(HANGS + (rest as f32 / HOIST as f32).powi(2) * 200.0),
        _ => None,
    }
}

fn swing(m: &Match, chandelier: &Chandelier) -> f32 {
    2.2 * (wave(m, 0.022, chandelier.x) - 0.5)
}

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for chandelier in ordeal.court.chandeliers() {
        let half = WRECK.x * view.scale;
        let x = view.x(chandelier.x);
        if !view.shows(x - half, x + half) {
            continue;
        }
        winch(view, m, chandelier);
        if chandelier.falling == 0 {
            hung(view, m, chandelier);
            wreck(view, chandelier);
        } else {
            mark(view, x, BLOOD, 0.75);
        }
    }
}

pub(super) fn falling(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    let loose = |chandelier: &&Chandelier| chandelier.falling > 0;
    for chandelier in ordeal.court.chandeliers().iter().filter(loose) {
        hung(view, m, chandelier);
    }
}

fn mark(view: &View, x: f32, ink: Color, alpha: f32) {
    let s = view.scale;
    draw_ellipse_segments(
        x,
        view.y(3.0),
        REACH * s,
        9.0 * s,
        0.0,
        30,
        faded(ink, alpha * 0.28),
    );
}

fn planted(view: &View, texture: &Texture2D, x: f32, size: Vec2, tone: Color) {
    let s = view.scale;
    stamp(
        texture,
        view.x(x) - size.x / 2.0 * s,
        view.y(FEET - size.y),
        size.x * s,
        size.y * s,
        None,
        false,
        tone,
    );
}

fn winch(view: &View, m: &Match, chandelier: &Chandelier) {
    let s = view.scale;
    let ready = chandelier.rest == 0 && chandelier.falling == 0;
    let x = view.x(chandelier.x);
    let rope = x + ROPE_AT * s;
    if ready {
        let guards = m.ordeal.as_ref().map(|ordeal| &ordeal.court);
        let below = guards.map_or(0, |court| {
            let under = |f: &&ume_engine::fighter::Fighter| {
                (f.pos.x - chandelier.x).abs() < REACH && court.fields(f.id)
            };
            m.roots().filter(under).count()
        });
        let beat = wave(m, 0.16, 0.0);
        if below > 0 {
            mark(view, x, FLAME, 0.6 + 0.4 * beat);
        }
        let top = view.y(-HANGS - LUSTRE.y);
        let foot = view.y(FEET - WINCH.y + 6.0);
        draw_line(rope, top, rope, foot, 1.8 * s, ROPE);
        additive(|| {
            let heat = 0.14 + 0.12 * beat + 0.12 * below.min(2) as f32;
            glow(x, view.y(-34.0), 36.0 * s, faded(FLAME, heat));
        });
    }
    if let Some(texture) = get(Piece::Winch) {
        let tone = if ready {
            WHITE
        } else {
            Color::new(0.56, 0.54, 0.62, 1.0)
        };
        planted(view, &texture, chandelier.x, WINCH, tone);
    }
}

fn hung(view: &View, m: &Match, chandelier: &Chandelier) {
    let (Some(high), Some(texture)) = (lift(chandelier), get(Piece::Chandelier)) else {
        return;
    };
    let s = view.scale;
    let x = view.x(chandelier.x) + swing(m, chandelier) * s;
    let top = view.y(-high - LUSTRE.y);
    if chandelier.falling == 0 {
        for (thick, ink) in [(3.0, CHAIN), (1.0, ROPE)] {
            let ceiling = view.y(-CEILING);
            draw_line(x, ceiling, x, top + 3.0 * s, thick * s, ink);
        }
    }
    let (w, h) = (LUSTRE.x * s, LUSTRE.y * s);
    stamp(&texture, x - w / 2.0, top, w, h, None, false, WHITE);
    additive(|| {
        let flicker = 0.7 * wave(m, 0.21, chandelier.x) + 0.3 * wave(m, 0.47, 1.0);
        let ink = faded(FLAME, 0.20 + 0.08 * flicker);
        glow(x, top + h * 0.45, w * (0.62 + 0.03 * flicker), ink);
    });
}

fn wreck(view: &View, chandelier: &Chandelier) {
    if chandelier.rest <= HOIST {
        return;
    }
    let Some(texture) = get(Piece::Wreck) else {
        return;
    };
    let s = view.scale;
    let gone = ((chandelier.rest - HOIST) as f32 / 40.0).min(1.0);
    planted(view, &texture, chandelier.x, WRECK, faded(WHITE, gone));
    let since = CHANDELIER_REST - chandelier.rest;
    if since < EMBERS {
        let fade = 1.0 - since as f32 / EMBERS as f32;
        let x = view.x(chandelier.x);
        additive(|| {
            glow(x, view.y(-16.0), 130.0 * s, faded(FLAME, 0.7 * fade));
            for k in 0..14 {
                let side = (scatter(k, 5) - 0.5) * 2.0 * REACH * (1.0 - fade * 0.6);
                let high = 60.0 * scatter(k, 6) * (1.0 - fade) * (fade + 0.4);
                let at = vec2(view.x(chandelier.x + side), view.y(-high));
                draw_circle(at.x, at.y, 2.2 * fade * s, faded(FLAME, fade));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_falls_to_the_floor_lies_there_and_is_hoisted_back() {
        let at = |falling, rest| {
            lift(&Chandelier {
                x: 0.0,
                falling,
                rest,
            })
        };
        assert_eq!(at(0, 0), Some(HANGS));
        assert!(at(CHANDELIER_FALL, 0) > at(CHANDELIER_FALL / 2, 0));
        assert!(at(1, 0).unwrap() < 16.0);
        assert_eq!(at(0, CHANDELIER_REST), None);
        assert!(at(0, HOIST / 2).unwrap() > HANGS);
    }
}
