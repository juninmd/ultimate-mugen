use super::{BLOOD, NIGHT, VIOLET};
use crate::boss_arena::glow::{additive, faded, scatter, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::poly;
use crate::storm_eye::perils::{blade, lane_ahead};
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Peril, PerilKind};

const CLAWS: u32 = 5;
const CLAW: f32 = 104.0;
const THORNS: u32 = 11;
const THORN_STEP: f32 = 15.0;
const THORN_LIFE: f32 = 8.0;

pub(crate) fn tone(kind: PerilKind) -> Color {
    match kind {
        PerilKind::Ray => VIOLET,
        PerilKind::Blade => BLOOD,
        PerilKind::Bolt => VIOLET,
    }
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        match peril.kind {
            PerilKind::Bolt => pool(view, m, peril),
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
            PerilKind::Ray => creeping(view, peril),
            PerilKind::Blade => blade(view, peril, BLOOD),
            PerilKind::Bolt => claws(view, peril),
        }
    }
}

fn pool(view: &View, m: &Match, peril: &Peril) {
    let (near, s) = (peril.warning(), view.scale);
    let (x, y) = (view.x(peril.x), view.y(4.0));
    let half = peril.nature.half * s;
    let grown = 0.35 + 0.65 * near;
    draw_ellipse_segments(x, y, half * grown, 9.0 * s * grown, 0.0, 28, NIGHT);
    additive(|| {
        glow(x, y, half * 1.3, faded(VIOLET, 0.20 + 0.40 * near));
    });
    for k in 0..CLAWS {
        let side = (k as f32 + 0.5) / CLAWS as f32 * 2.0 - 1.0;
        let twitch = wave(m, 0.32, k as f32 * 1.7);
        let tall = (6.0 + 15.0 * near * twitch) * s;
        finger(
            vec2(x + side * half * 0.8 * grown, y),
            side,
            tall,
            4.0 * s,
            near,
        );
    }
    let edge = faded(BLOOD, 0.35 + 0.6 * near);
    for way in [-1.0, 1.0] {
        let at = x + way * half;
        draw_line(at, y - 9.0 * s, at, y + 5.0 * s, 2.0 * s, edge);
    }
}

fn finger(base: Vec2, side: f32, tall: f32, wide: f32, alpha: f32) {
    let knee = base + vec2(side * tall * 0.34, -tall * 0.62);
    let tip = base + vec2(side * tall * 0.10, -tall);
    let hull = [
        base - vec2(wide, 0.0),
        knee - vec2(wide * 0.8, 0.0),
        tip,
        knee + vec2(wide * 0.8, 0.0),
        base + vec2(wide, 0.0),
    ];
    for (a, b, c) in [(0, 1, 3), (0, 3, 4), (1, 2, 3)] {
        draw_triangle(hull[a], hull[b], hull[c], faded(NIGHT, alpha));
    }
    for pair in hull.windows(2) {
        let ink = faded(VIOLET, 0.9 * alpha);
        draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, wide * 0.22, ink);
    }
}

fn claws(view: &View, peril: &Peril) {
    let s = view.scale;
    let life = peril.age as f32 / peril.nature.ticks as f32;
    let (x, y) = (view.x(peril.x), view.y(5.0));
    let half = peril.nature.half * s;
    let grown = (peril.age as f32 / 5.0).min(1.0) * (1.0 - ((life - 0.6) / 0.4).max(0.0));
    draw_ellipse_segments(
        x,
        y,
        half,
        9.0 * s,
        0.0,
        28,
        faded(NIGHT, 1.0 - life * life),
    );
    additive(|| {
        glow(x, y - 40.0 * s, 92.0 * s, faded(VIOLET, 0.55 * grown));
        glow(x, y, 60.0 * s, faded(BLOOD, 0.45 * grown));
    });
    for k in 0..CLAWS {
        let side = (k as f32 + 0.5) / CLAWS as f32 * 2.0 - 1.0;
        let tall = CLAW * (1.0 - 0.34 * side * side) * grown * s;
        finger(vec2(x + side * half * 0.8, y), side, tall, 7.5 * s, 1.0);
    }
}

fn creeping(view: &View, peril: &Peril) {
    let s = view.scale;
    let foot = view.y(5.0);
    let head = (peril.x * peril.dir / THORN_STEP).floor();
    additive(|| {
        let x = view.x(peril.x);
        glow(x, foot - 12.0 * s, 60.0 * s, faded(VIOLET, 0.75));
        glow(x, foot - 6.0 * s, 30.0 * s, faded(BLOOD, 0.8));
    });
    for k in (0..THORNS).rev() {
        let slot = head - k as f32;
        let along = slot * THORN_STEP * peril.dir;
        let age = (peril.x - along) * peril.dir / peril.nature.sweep.max(1.0);
        let grown = (age / 3.0).clamp(0.0, 1.0) * (1.0 - (age / 3.0 - THORN_LIFE).clamp(0.0, 1.0));
        let own = scatter(slot.abs() as u32, 91);
        let tall = (22.0 + 24.0 * own) * grown * s;
        let half = (8.0 + 3.0 * own) * s;
        let x = view.x(along);
        let tip = vec2(x + peril.dir * (10.0 + 10.0 * own) * s, foot - tall);
        poly::grad_v(
            &[tip, vec2(x + half, foot), vec2(x - half, foot)],
            VIOLET,
            NIGHT,
        );
        draw_line(x - half, foot, tip.x, tip.y, 1.1 * s, faded(BLOOD, 0.85));
    }
}
