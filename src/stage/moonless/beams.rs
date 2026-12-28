use super::{MOON, NIGHT, VIOLET};
use crate::boss_arena::glow::{additive, faded, scatter, still, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::poly;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Beam, Match, BEAM_HALF, MAX_BEAMS};

const DARK: f32 = 0.46;
const SOFT: f32 = 60.0;
const LEAN: f32 = 0.62;
const DUST: u32 = 12;
const BENDS: usize = MAX_BEAMS * 4 + MAX_BEAMS * (MAX_BEAMS - 1) / 2 + 2;

fn dark_at(beams: &[Beam], x: f32) -> f32 {
    let away = beams
        .iter()
        .map(|beam| (beam.x - x).abs() - BEAM_HALF)
        .fold(SOFT, f32::min);
    DARK * (away / SOFT).clamp(0.0, 1.0)
}

fn bends(beams: &[Beam], left: f32, right: f32) -> [f32; BENDS] {
    let mut at = [left; BENDS];
    let mut slot = 0;
    let mut mark = |x: f32| {
        at[slot] = x.clamp(left, right);
        slot += 1;
    };
    for (k, beam) in beams.iter().enumerate() {
        for reach in [BEAM_HALF, BEAM_HALF + SOFT] {
            mark(beam.x - reach);
            mark(beam.x + reach);
        }
        for other in &beams[k + 1..] {
            mark((beam.x + other.x) / 2.0);
        }
    }
    mark(right);
    at.sort_unstable_by(f32::total_cmp);
    at
}

pub(super) fn darkness(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    let beams = ordeal.moon.beams();
    let half = view.width / view.scale / 2.0;
    let middle = (view.left + view.width / 2.0 - view.x(0.0)) / view.scale;
    let (top, foot) = (view.top, view.top + view.height);
    for pair in bends(beams, middle - half, middle + half).windows(2) {
        let [from, to] = [pair[0], pair[1]];
        let (near, far) = (dark_at(beams, from), dark_at(beams, to));
        if to - from < 0.01 || near + far < 0.01 {
            continue;
        }
        let quad = [
            vec2(view.x(from), top),
            vec2(view.x(to), top),
            vec2(view.x(to), foot),
            vec2(view.x(from), foot),
        ];
        poly::grad_h(&quad, faded(NIGHT, near), faded(NIGHT, far));
    }
}

pub(super) fn shafts(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    let s = view.scale;
    for (k, beam) in ordeal.moon.beams().iter().enumerate() {
        let (x, half) = (view.x(beam.x), BEAM_HALF * s);
        if !view.shows(x - half * 2.0, x + half * 2.0) {
            continue;
        }
        let breath = 0.85 + 0.15 * wave(m, 0.05, k as f32 * 2.0);
        additive(|| {
            for (share, alpha) in [(1.0, 0.15), (0.72, 0.12), (0.40, 0.12)] {
                shaft(view, x, half * share, faded(MOON, alpha * breath));
            }
        });
        draw_ellipse_segments(x, view.y(3.0), half, 9.0 * s, 0.0, 30, faded(MOON, 0.30));
        draw_ellipse_segments(
            x,
            view.y(3.0),
            half * 0.8,
            6.5 * s,
            0.0,
            30,
            faded(WHITE, 0.24 * breath),
        );
        motes(view, m, x, half, k as u32);
    }
}

fn shaft(view: &View, x: f32, half: f32, ink: Color) {
    let foot = view.y(4.0);
    let quad = [
        vec2(x - half * LEAN, view.top),
        vec2(x + half * LEAN, view.top),
        vec2(x + half, foot),
        vec2(x - half, foot),
    ];
    poly::grad_v(&quad, faded(ink, ink.a * 0.55), ink);
}

fn motes(view: &View, m: &Match, x: f32, half: f32, salt: u32) {
    let time = if still() {
        0.0
    } else {
        m.game_time as f32 * 0.0022
    };
    additive(|| {
        for k in 0..DUST {
            let fall = (scatter(k, salt + 61) + time * (0.6 + 0.8 * scatter(k, salt + 62))).fract();
            let across = (scatter(k, salt + 63) * 2.0 - 1.0) * 0.86;
            let sway = (fall * 11.0 + k as f32).sin() * 0.06;
            let y = view.y(4.0) - (1.0 - fall) * 210.0 * view.scale;
            let ink = faded(WHITE, 0.75 * (fall * std::f32::consts::PI).sin());
            draw_circle(x + (across + sway) * half, y, 1.2 * view.scale, ink);
        }
    });
}

pub(super) fn veil(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    additive(|| {
        for beam in ordeal.moon.beams() {
            let (x, half) = (view.x(beam.x), BEAM_HALF * view.scale);
            if view.shows(x - half, x + half) {
                shaft(view, x, half * 0.9, faded(MOON, 0.07));
                glow(x, view.y(0.0), half * 1.1, faded(VIOLET, 0.10));
            }
        }
    });
}
