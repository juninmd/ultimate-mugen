use super::strokes::{arc, band, crescent};
use super::WIND;
use crate::boss_arena::glow::{additive, faded, still};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Peril, PerilKind, BLADE_ROOF, RAY_HEIGHT};

const RAY: Color = Color::new(1.0, 0.86, 0.36, 1.0);
const BOLT: Color = Color::new(0.74, 0.80, 1.0, 1.0);
const BLADE_FOOT: f32 = 66.0;
const LANE_LONG: f32 = 620.0;
const BOLT_LIFE: f32 = 14.0;
const ARROWS: usize = 5;

pub(crate) fn tone(kind: PerilKind) -> Color {
    match kind {
        PerilKind::Ray => RAY,
        PerilKind::Blade => WIND,
        PerilKind::Bolt => BOLT,
    }
}

fn lane(kind: PerilKind) -> (f32, f32) {
    match kind {
        PerilKind::Ray => (RAY_HEIGHT, 0.0),
        _ => (BLADE_ROOF, BLADE_FOOT),
    }
}

fn seed(m: &Match, peril: &Peril) -> u32 {
    let tick = if still() { 0 } else { m.game_time as u32 / 3 };
    tick.wrapping_mul(131) ^ (peril.x.abs() as u32)
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        match peril.kind {
            PerilKind::Bolt => landing_spot(view, peril),
            kind => lane_ahead(view, m, peril, tone(kind)),
        }
    }
}

pub(crate) fn lane_ahead(view: &View, m: &Match, peril: &Peril, color: Color) {
    let (top, foot) = lane(peril.kind);
    let grown = (peril.warning() * 1.6).min(1.0);
    let (from, to) = (
        view.x(peril.x),
        view.x(peril.x + peril.dir * LANE_LONG * grown),
    );
    let (top, foot) = (view.y(-top), view.y(-foot));
    band(
        from,
        top,
        to,
        foot,
        faded(color, 0.30 + 0.16 * peril.warning()),
        faded(color, 0.05),
    );
    let thick = 1.4 * view.scale;
    for y in [top, foot] {
        draw_line(from, y, to, y, thick, faded(color, 0.75));
    }
    let run = if still() {
        0.0
    } else {
        (m.game_time as f32 * 0.03).fract()
    };
    let (middle, tall) = (
        (top + foot) / 2.0,
        ((foot - top) * 0.32).min(16.0 * view.scale),
    );
    for k in 0..ARROWS {
        let t = (k as f32 + run) / ARROWS as f32;
        if t > grown {
            continue;
        }
        let x = view.x(peril.x + peril.dir * LANE_LONG * t);
        let point = vec2(x + peril.dir * tall, middle);
        let ink = faded(WHITE, 0.85 * (1.0 - t));
        for way in [-1.0, 1.0] {
            draw_line(x, middle + way * tall, point.x, point.y, thick * 1.6, ink);
        }
    }
}

fn landing_spot(view: &View, peril: &Peril) {
    let (x, near) = (view.x(peril.x), peril.warning());
    let wide = peril.nature.half * view.scale;
    let (left, right) = (x - wide, x + wide);
    let shaft = [
        vec2(left, view.top),
        vec2(right, view.top),
        vec2(right, view.ground),
        vec2(left, view.ground),
    ];
    crate::poly::grad_v(&shaft, faded(BOLT, 0.02), faded(BOLT, 0.10 + 0.26 * near));
    for (edge, way) in [(left, 1.0), (right, -1.0)] {
        let close = edge + way * wide * near * 0.92;
        draw_line(
            close,
            view.top,
            close,
            view.ground,
            1.3 * view.scale,
            faded(WHITE, 0.25 + 0.55 * near),
        );
    }
    draw_ellipse_segments(
        x,
        view.ground,
        wide,
        5.0 * view.scale,
        0.0,
        24,
        faded(BOLT, 0.30 + 0.45 * near),
    );
}

pub(super) fn loose(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| peril.loose()) {
        match peril.kind {
            PerilKind::Ray => ray(view, m, peril),
            PerilKind::Blade => blade(view, peril, WIND),
            PerilKind::Bolt => bolt(view, m, peril),
        }
    }
}

fn ray(view: &View, m: &Match, peril: &Peril) {
    let (x, s, seed) = (view.x(peril.x), view.scale, seed(m, peril));
    let ground = view.ground;
    additive(|| {
        glow(x, ground - 10.0 * s, 52.0 * s, faded(RAY, 0.75));
        glow(x, ground - 12.0 * s, 20.0 * s, faded(WHITE, 0.9));
        for k in 0..4u32 {
            let back = peril.dir * (18.0 + 26.0 * k as f32) * s;
            let high = (30.0 - 5.0 * k as f32) * s;
            arc(
                vec2(x - back, ground),
                vec2(x - back + peril.dir * 24.0 * s, ground - high),
                seed ^ (k * 977),
                0.5,
                1.5 * s,
                faded(RAY, 0.95 - 0.18 * k as f32),
            );
        }
        arc(
            vec2(x - peril.dir * 120.0 * s, ground - 3.0 * s),
            vec2(x + peril.dir * 22.0 * s, ground - 14.0 * s),
            seed,
            0.10,
            1.8 * s,
            faded(RAY, 0.9),
        );
    });
}

pub(crate) fn blade(view: &View, peril: &Peril, tint: Color) {
    let s = view.scale;
    let (half, middle) = (
        (BLADE_ROOF - BLADE_FOOT) / 2.0 * s,
        view.y(-(BLADE_ROOF + BLADE_FOOT) / 2.0),
    );
    let x = view.x(peril.x);
    additive(|| glow(x, middle, 70.0 * s, faded(tint, 0.45)));
    for echo in (0..4).rev() {
        let back = x - peril.dir * (14.0 + 20.0 * echo as f32) * s;
        let fade = 0.85 - 0.22 * echo as f32;
        crescent(
            vec2(back, middle),
            half * (1.0 - 0.07 * echo as f32),
            30.0 * s,
            peril.dir,
            faded(tint, fade),
        );
    }
    for k in 0..5 {
        let y = middle + (k as f32 - 2.0) * half * 0.42;
        let long = (90.0 + 34.0 * ((peril.age + k * 7) % 5) as f32) * s;
        draw_line(
            x - peril.dir * 30.0 * s,
            y,
            x - peril.dir * long,
            y,
            1.2 * s,
            faded(WHITE, 0.4),
        );
    }
}

fn bolt(view: &View, m: &Match, peril: &Peril) {
    let (x, s, seed) = (view.x(peril.x), view.scale, seed(m, peril));
    let fade = (1.0 - peril.age as f32 / BOLT_LIFE).clamp(0.0, 1.0);
    let (top, foot) = (vec2(x, view.top), vec2(x, view.ground));
    additive(|| {
        crate::poly::solid(
            &[
                vec2(x - 26.0 * s, top.y),
                vec2(x + 26.0 * s, top.y),
                vec2(x + 26.0 * s, foot.y),
                vec2(x - 26.0 * s, foot.y),
            ],
            faded(BOLT, 0.28 * fade),
        );
        for strand in 0..3u32 {
            arc(
                top + vec2((strand as f32 - 1.0) * 16.0 * s, 0.0),
                foot,
                seed ^ (strand * 541),
                0.16,
                (4.2 - strand as f32) * s,
                faded(BOLT, fade),
            );
        }
        glow(x, foot.y, 80.0 * s, faded(BOLT, 0.9 * fade));
    });
}
