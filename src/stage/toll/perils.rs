use super::{EMBER, GOLD, STEEL};
use crate::boss_arena::glow::{additive, faded, scatter, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::poly;
use crate::storm_eye::perils::{blade, lane_ahead};
use crate::storm_eye::strokes::crescent;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Peril, PerilKind};

const LEAN: f32 = 44.0;
const SHEAVES: u32 = 9;

pub(crate) fn tone(kind: PerilKind) -> Color {
    match kind {
        PerilKind::Ray => EMBER,
        PerilKind::Blade => GOLD,
        PerilKind::Bolt => STEEL,
    }
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        match peril.kind {
            PerilKind::Bolt => marked(view, m, peril),
            kind => lane_ahead(view, m, peril, tone(kind)),
        }
    }
}

pub(super) fn loose(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| peril.loose()) {
        match peril.kind {
            PerilKind::Ray => reaping(view, peril),
            PerilKind::Blade => blade(view, peril, GOLD),
            PerilKind::Bolt => falling_cut(view, peril),
        }
    }
}

fn marked(view: &View, m: &Match, peril: &Peril) {
    let (near, s) = (peril.warning(), view.scale);
    let (x, foot) = (view.x(peril.x), view.y(4.0));
    let half = peril.nature.half * s;
    let top = vec2(x + peril.dir * LEAN * 2.0 * s, view.top);
    let shaft = [
        top - vec2(half * 0.5, 0.0),
        top + vec2(half * 0.5, 0.0),
        vec2(x + half, foot),
        vec2(x - half, foot),
    ];
    poly::grad_v(&shaft, faded(STEEL, 0.02), faded(STEEL, 0.10 + 0.22 * near));
    additive(|| {
        let blink = 0.5 + 0.5 * wave(m, 0.5, 0.0);
        let ink = faded(WHITE, 0.25 + 0.6 * near * blink);
        draw_line(top.x, top.y, x, foot, (0.8 + 1.6 * near) * s, ink);
        glow(x, foot, half * 1.3, faded(STEEL, 0.2 + 0.4 * near));
    });
    draw_ellipse_segments(
        x,
        foot,
        half,
        7.0 * s,
        0.0,
        26,
        faded(STEEL, 0.16 + 0.24 * near),
    );
    for way in [-1.0, 1.0] {
        let at = x + way * half;
        let ink = faded(WHITE, 0.4 + 0.6 * near);
        draw_line(at, foot - 9.0 * s, at, foot + 4.0 * s, 2.0 * s, ink);
    }
}

fn falling_cut(view: &View, peril: &Peril) {
    let s = view.scale;
    let life = peril.age as f32 / peril.nature.ticks as f32;
    let fade = (1.0 - life).max(0.0);
    let (x, foot) = (view.x(peril.x), view.y(5.0));
    let top = vec2(x + peril.dir * LEAN * 2.0 * s, view.top);
    let middle = vec2((top.x + x) / 2.0, (top.y + foot) / 2.0);
    additive(|| {
        for (wide, ink, alpha) in [(30.0, STEEL, 0.30), (13.0, STEEL, 0.65), (4.4, WHITE, 1.0)] {
            let thick = wide * fade * s;
            let sliver = [
                top,
                middle + vec2(thick, 0.0),
                vec2(x, foot),
                middle - vec2(thick, 0.0),
            ];
            poly::solid(&sliver, faded(ink, alpha * fade));
        }
        glow(x, foot, 86.0 * s, faded(STEEL, 0.85 * fade));
        let long = peril.nature.half * 1.5 * s;
        draw_line(
            x - long,
            foot + 2.0 * s,
            x + long,
            foot - 2.0 * s,
            3.0 * s * fade,
            WHITE,
        );
    });
}

fn reaping(view: &View, peril: &Peril) {
    let s = view.scale;
    let foot = view.y(4.0);
    let x = view.x(peril.x);
    additive(|| {
        glow(x, foot - 14.0 * s, 62.0 * s, faded(EMBER, 0.75));
        for echo in (0..3).rev() {
            let back = x - peril.dir * (4.0 + 15.0 * echo as f32) * s;
            crescent(
                vec2(back, foot - 15.0 * s),
                (21.0 - 3.0 * echo as f32) * s,
                20.0 * s,
                peril.dir,
                faded(EMBER, 0.95 - 0.28 * echo as f32),
            );
        }
    });
    for k in 0..SHEAVES {
        let own = scatter(k, peril.age as u32 / 2 + 7);
        let back = peril.dir * (10.0 + k as f32 * 11.0);
        let high = (8.0 + 30.0 * own) * (1.0 - k as f32 / SHEAVES as f32 * 0.5);
        let at = vec2(x - back * s, foot - high * s);
        let end = at - vec2(peril.dir * 9.0 * s, (own - 0.5) * 12.0 * s);
        let ink = faded(GOLD, 0.95 - 0.08 * k as f32);
        draw_line(at.x, at.y, end.x, end.y, 1.7 * s, ink);
    }
}
