use super::petal::petal;
use super::{AQUA, BLUSH, ROSE};
use crate::boss_arena::glow::{additive, faded, scatter, still};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::storm_eye::perils::{blade, lane_ahead};
use crate::toolkit::glow::glow;
use std::f32::consts::PI;
use ume_engine::matchs::{Match, Peril, PerilKind, BLADE_ROOF};

const BUD: u32 = 9;
const CREST: u32 = 12;
const CREST_STEP: f32 = 13.0;
const CREST_LIFE: f32 = 8.0;
const KNIVES: u32 = 7;
const KNIFE: f32 = 24.0;
const STEEL: Color = Color::new(0.80, 0.90, 0.98, 1.0);

pub(crate) fn tone(kind: PerilKind) -> Color {
    match kind {
        PerilKind::Ray => AQUA,
        PerilKind::Blade => BLUSH,
        PerilKind::Bolt => ROSE,
    }
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        match peril.kind {
            PerilKind::Bolt => budding(view, peril),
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
            PerilKind::Ray => tide(view, peril),
            PerilKind::Blade => knives(view, peril),
            PerilKind::Bolt => bloom(view, peril),
        }
    }
}

fn budding(view: &View, peril: &Peril) {
    let (near, s) = (peril.warning(), view.scale);
    let at = vec2(view.x(peril.x), view.y(5.0));
    let half = peril.nature.half * s;
    additive(|| glow(at.x, at.y, half * 1.5, faded(ROSE, 0.25 + 0.45 * near)));
    draw_ellipse_segments(
        at.x,
        at.y,
        half,
        8.0 * s,
        0.0,
        28,
        faded(ROSE, 0.20 + 0.30 * near),
    );
    for k in 0..BUD {
        let side = (k as f32 + 0.5) / BUD as f32 * 2.0 - 1.0;
        let lean = side * (1.30 - 0.85 * near);
        let way = vec2(lean.sin(), -lean.cos());
        let long = (18.0 + 22.0 * near) * (1.0 - 0.3 * side.abs()) * s;
        petal(
            at + vec2(side * half * 0.34, 0.0),
            way,
            long,
            6.0 * s,
            (ROSE, BLUSH),
            0.35 + 0.6 * near,
        );
    }
}

fn bloom(view: &View, peril: &Peril) {
    let s = view.scale;
    let life = peril.age as f32 / peril.nature.ticks as f32;
    let open = (peril.age as f32 / 7.0).min(1.0);
    let fade = 1.0 - ((life - 0.45) / 0.55).max(0.0);
    let at = vec2(view.x(peril.x), view.y(5.0));
    let half = peril.nature.half * s;
    additive(|| {
        glow(at.x, at.y - 40.0 * s, 104.0 * s, faded(ROSE, 0.85 * fade));
        glow(at.x, at.y - 30.0 * s, 46.0 * s, faded(BLUSH, 0.9 * fade));
    });
    for ring in 0..2 {
        for k in 0..BUD {
            let side = (k as f32 + 0.5) / BUD as f32 * 2.0 - 1.0;
            let lean = side * (0.55 + 0.75 * open) * (1.0 - 0.32 * ring as f32);
            let way = vec2(lean.sin(), -lean.cos());
            let long = (100.0 - 26.0 * ring as f32) * (0.35 + 0.65 * open) * s;
            let tones = if ring == 0 {
                (ROSE, BLUSH)
            } else {
                (BLUSH, WHITE)
            };
            petal(
                at + vec2(side * half * 0.3, 0.0),
                way,
                long,
                11.0 * s,
                tones,
                0.88 * fade,
            );
        }
    }
}

fn tide(view: &View, peril: &Peril) {
    let s = view.scale;
    let foot = view.y(6.0);
    let head = (peril.x * peril.dir / CREST_STEP).floor();
    additive(|| glow(view.x(peril.x), foot - 14.0 * s, 62.0 * s, faded(AQUA, 0.7)));
    for k in (0..CREST).rev() {
        let slot = head - k as f32;
        let along = slot * CREST_STEP * peril.dir;
        let age = (peril.x - along) * peril.dir / peril.nature.sweep.max(1.0);
        let grown = (age / 3.0).clamp(0.0, 1.0) * (1.0 - (age / 3.0 - CREST_LIFE).clamp(0.0, 1.0));
        let own = scatter(slot.abs() as u32, 95);
        let lean = peril.dir * (0.25 + 0.55 * own);
        let way = vec2(lean.sin(), -lean.cos());
        let tones = if k % 3 == 0 {
            (ROSE, BLUSH)
        } else {
            (AQUA, WHITE)
        };
        petal(
            vec2(view.x(along), foot),
            way,
            (28.0 + 18.0 * own) * grown * s,
            6.5 * s,
            tones,
            0.92,
        );
    }
}

fn knives(view: &View, peril: &Peril) {
    let s = view.scale;
    blade(view, peril, ROSE);
    let spin = if still() { 0.0 } else { peril.age as f32 * 0.2 };
    for k in 0..KNIVES {
        let lane = (k as f32 + 0.5) / KNIVES as f32;
        let high = 72.0 + (BLADE_ROOF - 78.0) * lane;
        let back = 60.0 * (lane * PI).sin() - 62.0 + 5.0 * (spin + k as f32).sin();
        let tip = vec2(view.x(peril.x + peril.dir * back * 0.4), view.y(-high));
        let long = peril.dir * KNIFE * s;
        let wide = 3.6 * s;
        let neck = tip - vec2(long * 0.62, 0.0);
        draw_triangle(tip, neck - vec2(0.0, wide), neck + vec2(0.0, wide), STEEL);
        let grip = tip - vec2(long, 0.0);
        draw_line(neck.x, neck.y, grip.x, grip.y, 1.9 * s, ROSE);
        draw_circle(grip.x, grip.y, 2.2 * s, faded(BLUSH, 0.95));
    }
}
