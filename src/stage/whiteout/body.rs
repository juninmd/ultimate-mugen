use super::fires::flame;
use super::{CORE, FIRE, FROST, ICE};
use crate::boss_arena::glow::{additive, faded, scatter, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::poly;
use crate::toolkit::glow::glow;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Match, HEAT_FULL, KINDLED};

const BAR: (f32, f32) = (44.0, 4.0);
const HEAD: f32 = 128.0;
const BLOCK: [(f32, f32); 7] = [
    (-34.0, 4.0),
    (-40.0, -58.0),
    (-24.0, -116.0),
    (8.0, -126.0),
    (33.0, -98.0),
    (40.0, -40.0),
    (31.0, 4.0),
];
const CRYSTALS: u32 = 7;

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref().filter(|_| m.round_state == 2) else {
        return;
    };
    for (slot, f) in m.fighters.iter().enumerate() {
        let spared = f.is_helper || f.id == ordeal.id || !f.alive || f.ikemen.standby;
        let Some(heat) = ordeal.hearth.heat(slot).filter(|_| !spared) else {
            continue;
        };
        if ordeal.hearth.frozen(slot) {
            block(view, m, f);
        } else if heat > KINDLED {
            burning(view, m, f, heat);
        } else {
            shivering(view, m, f, heat);
        }
        gauge(view, m, f, heat);
    }
}

fn burning(view: &View, m: &Match, f: &Fighter, heat: i32) {
    let s = view.scale;
    let left = (heat - KINDLED) as f32 / (HEAT_FULL - KINDLED) as f32;
    let alpha = 0.30 + 0.34 * left;
    let x = view.x(f.pos.x);
    additive(|| {
        glow(
            x,
            view.y(f.pos.y - 50.0),
            62.0 * s,
            faded(FIRE, 0.30 * alpha),
        )
    });
    for (k, dx) in [-19.0, 19.0].into_iter().enumerate() {
        let hand = vec2(x + dx * s, view.y(f.pos.y - 52.0));
        flame(
            view,
            m,
            hand,
            vec2(6.0, 24.0 + 12.0 * left),
            k as u32 * 17 + 3,
            alpha,
        );
    }
}

fn shivering(view: &View, m: &Match, f: &Fighter, heat: i32) {
    let s = view.scale;
    let cold = 1.0 - heat as f32 / KINDLED as f32;
    let (x, foot) = (view.x(f.pos.x), view.y(f.pos.y + 2.0));
    additive(|| {
        glow(
            x,
            foot - 40.0 * s,
            60.0 * s,
            faded(ICE, 0.28 * cold * (0.7 + 0.3 * wave(m, 0.3, 0.0))),
        )
    });
    for k in 0..CRYSTALS {
        let side = (k as f32 + 0.5) / CRYSTALS as f32 * 2.0 - 1.0;
        let tall = (10.0 + 30.0 * scatter(k, 21)) * cold * s;
        let at = x + side * 30.0 * s;
        poly::grad_v(
            &[
                vec2(at - 4.0 * s, foot),
                vec2(at + side * 7.0 * s, foot - tall),
                vec2(at + 4.0 * s, foot),
            ],
            faded(FROST, 0.9),
            faded(ICE, 0.45),
        );
    }
}

fn block(view: &View, m: &Match, f: &Fighter) {
    let (x, y, s) = (view.x(f.pos.x), f.pos.y, view.scale);
    let hull = BLOCK.map(|(dx, dy)| vec2(x + dx * s, view.y(y + dy)));
    poly::grad_v(&hull, faded(FROST, 0.52), faded(ICE, 0.66));
    poly::outline(&hull, 1.5 * s, faded(FROST, 0.95));
    let core = vec2(x - 6.0 * s, view.y(y - 70.0));
    for (k, tip) in hull.iter().enumerate() {
        let ink = faded(FROST, if k % 2 == 0 { 0.55 } else { 0.25 });
        draw_line(core.x, core.y, tip.x, tip.y, 1.0 * s, ink);
    }
    additive(|| {
        let beat = wave(m, 0.18, 0.0);
        glow(core.x, core.y, 70.0 * s, faded(ICE, 0.20 + 0.18 * beat));
    });
}

fn gauge(view: &View, m: &Match, f: &Fighter, heat: i32) {
    let s = view.scale;
    let (wide, tall) = (BAR.0 * s, BAR.1 * s);
    let (x, y) = (view.x(f.pos.x) - wide / 2.0, view.y(f.pos.y - HEAD));
    let pad = 1.3 * s;
    draw_rectangle(
        x - pad,
        y - pad,
        wide + 2.0 * pad,
        tall + 2.0 * pad,
        Color::new(0.02, 0.05, 0.10, 0.85),
    );
    let blazes = heat > KINDLED;
    let share = heat as f32 / HEAT_FULL as f32;
    let (lit, deep) = if blazes { (CORE, FIRE) } else { (FROST, ICE) };
    let alarm = if blazes {
        1.0
    } else {
        0.55 + 0.45 * wave(m, 0.35, 0.0)
    };
    draw_rectangle(x, y, wide * share, tall, faded(deep, alarm));
    draw_rectangle(x, y, wide * share, tall * 0.42, faded(lit, alarm));
    let mark = x + wide * KINDLED as f32 / HEAT_FULL as f32;
    draw_rectangle(mark - 0.5 * s, y - pad, s, tall + 2.0 * pad, WHITE);
}
