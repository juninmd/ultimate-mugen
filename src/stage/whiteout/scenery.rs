use super::{FROST, ICE};
use crate::boss_arena::glow::{additive, faded, scatter, still, wave};
use crate::boss_arena::view::{Backdrop, View};
use crate::gfx::*;
use crate::poly;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, PerilKind};

pub(super) const RAMPART: Backdrop = Backdrop {
    height: 200.0,
    zoom_share: 0.70,
    drift: 0.58,
    lift: 1.0,
    sink: 14.0,
};
const AURORA: Color = Color::new(0.30, 1.0, 0.74, 1.0);
const VEILS: u32 = 5;
const BANKS: u32 = 4;
const CALM: f32 = 1.0;
const GALE: f32 = 2.6;

#[derive(Clone, Copy)]
pub(super) struct Snow {
    count: u32,
    size: f32,
    wind: f32,
    fall: f32,
    drift: f32,
    alpha: f32,
    salt: u32,
}

pub(super) const FAR: Snow = Snow {
    count: 90,
    size: 0.9,
    wind: 0.0016,
    fall: 0.0026,
    drift: 0.35,
    alpha: 0.55,
    salt: 11,
};
pub(super) const NEAR: Snow = Snow {
    count: 44,
    size: 1.7,
    wind: 0.0060,
    fall: 0.0072,
    drift: 1.25,
    alpha: 0.72,
    salt: 71,
};

fn clock(m: &Match) -> f32 {
    if still() {
        0.0
    } else {
        m.game_time as f32
    }
}

fn gale(m: &Match) -> f32 {
    let blade = m.ordeal.as_ref().and_then(|ordeal| {
        ordeal
            .live_perils()
            .find(|peril| peril.kind == PerilKind::Blade)
            .map(|peril| peril.dir)
    });
    blade.map_or(CALM, |dir| dir * GALE)
}

pub(super) fn aurora(view: &View, m: &Match) {
    additive(|| {
        for k in 0..VEILS {
            let beat = wave(m, 0.011 + 0.004 * k as f32, k as f32 * 1.9);
            let x = view.left + view.width * (0.10 + 0.20 * k as f32 + 0.05 * beat);
            glow(
                x,
                view.top + view.height * (0.26 + 0.05 * beat),
                view.height * 0.30,
                faded(AURORA, 0.02 + 0.045 * beat),
            );
        }
    });
}

pub(super) fn mist(view: &View, m: &Match) {
    let roll = clock(m) * 0.0009;
    let foot = view.ground + 4.0 * view.scale;
    for k in 0..BANKS {
        let at = (scatter(k, 7) + roll * (0.6 + 0.3 * k as f32)).fract();
        let x = view.left + (at * 1.6 - 0.3) * view.width;
        let wide = view.width * 0.26;
        let tall = (26.0 + 12.0 * scatter(k, 8)) * view.scale;
        poly::grad_v(
            &[
                vec2(x - wide * 0.4, foot - tall),
                vec2(x + wide * 0.4, foot - tall),
                vec2(x + wide, foot),
                vec2(x - wide, foot),
            ],
            faded(ICE, 0.0),
            faded(ICE, 0.09),
        );
    }
}

pub(super) fn snow(view: &View, m: &Match, snow: Snow) {
    let force = gale(m);
    let time = clock(m);
    let lean = vec2(snow.wind * view.width, snow.fall * view.height);
    let slant = lean * vec2(force * 1.5, 1.0) * if still() { 0.0 } else { 1.0 };
    let parallax = view.camera_x * snow.drift * view.scale;
    for k in 0..snow.count {
        let own = 0.6 + 0.8 * scatter(k, snow.salt);
        let fall = (scatter(k, snow.salt + 1) + time * snow.fall * own).fract();
        let sway = (time * 0.02 + own * 40.0).sin() * 6.0 * view.scale;
        let blown = scatter(k, snow.salt + 2) * view.width + time * lean.x * own + sway - parallax;
        let x = view.left + blown.rem_euclid(view.width);
        let y = view.top + fall * view.height;
        let r = snow.size * own * view.scale;
        let ink = faded(
            if k % 5 == 0 { ICE } else { FROST },
            snow.alpha * own.min(1.0),
        );
        draw_line(
            x - slant.x * own,
            y - slant.y * own,
            x,
            y,
            r * 0.9,
            faded(ink, 0.35),
        );
        draw_circle(x, y, r * 0.75, ink);
    }
}
