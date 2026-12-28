use super::art::{get, Piece};
use super::mantle::shard;
use super::{FROST, GLACIER, ICE};
use crate::boss_arena::glow::{additive, faded, scatter, still};
use crate::boss_arena::view::{stamp, View};
use crate::gfx::*;
use crate::poly;
use crate::storm_eye::perils::{blade, lane_ahead};
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Peril, PerilKind, BLADE_ROOF};

const DEEP: Color = Color::new(0.08, 0.28, 0.56, 1.0);
const ICICLE: Vec2 = Vec2::new(40.0, 116.0);
const HANG: f32 = 262.0;
const DROP_AT: f32 = 0.82;
const SPIKES: u32 = 10;
const SPIKE_STEP: f32 = 17.0;
const SPIKE_LIFE: f32 = 8.0;
const SHARDS: u32 = 8;
const STREAKS: u32 = 16;

pub(crate) fn tone(kind: PerilKind) -> Color {
    match kind {
        PerilKind::Ray => ICE,
        PerilKind::Blade => FROST,
        PerilKind::Bolt => GLACIER,
    }
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        match peril.kind {
            PerilKind::Bolt => hanging(view, m, peril),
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
            PerilKind::Ray => thorns(view, peril),
            PerilKind::Blade => gale(view, peril),
            PerilKind::Bolt => shattered(view, peril),
        }
    }
}

fn icicle(view: &View, x: f32, tip: f32, alpha: f32) {
    let Some(texture) = get(Piece::Icicle) else {
        return;
    };
    let s = view.scale;
    stamp(
        &texture,
        x - ICICLE.x / 2.0 * s,
        view.y(tip - ICICLE.y),
        ICICLE.x * s,
        ICICLE.y * s,
        None,
        false,
        faded(WHITE, alpha),
    );
}

fn hanging(view: &View, m: &Match, peril: &Peril) {
    let (near, s) = (peril.warning(), view.scale);
    let (x, foot) = (view.x(peril.x), view.y(3.0));
    let half = peril.nature.half * s;
    poly::grad_v(
        &[
            vec2(x - half * 0.5, view.y(-HANG)),
            vec2(x + half * 0.5, view.y(-HANG)),
            vec2(x + half, foot),
            vec2(x - half, foot),
        ],
        faded(GLACIER, 0.0),
        faded(GLACIER, 0.12 + 0.34 * near),
    );
    for (share, alpha) in [(1.0, 0.9), (1.9 - 0.9 * near, 0.3 + 0.6 * near)] {
        draw_ellipse_segments(
            x,
            foot,
            half * share,
            6.0 * s * share,
            0.0,
            26,
            faded(FROST, alpha * 0.38),
        );
    }
    let shake = if still() || near > DROP_AT {
        0.0
    } else {
        (m.game_time as f32 * 1.9).sin() * 2.6 * near * s
    };
    let fallen = ((near - DROP_AT) / (1.0 - DROP_AT)).max(0.0).powi(2);
    let tip = -HANG + ICICLE.y + (HANG - ICICLE.y) * fallen;
    icicle(view, x + shake, tip, (near * 4.0).min(1.0));
}

fn shattered(view: &View, peril: &Peril) {
    let s = view.scale;
    let life = peril.age as f32 / peril.nature.ticks as f32;
    let (x, foot) = (view.x(peril.x), view.y(4.0));
    additive(|| {
        glow(
            x,
            foot - 20.0 * s,
            96.0 * s * (0.6 + 0.6 * life),
            faded(ICE, 0.75 * (1.0 - life)),
        )
    });
    if life < 0.35 {
        icicle(view, x, 14.0, 1.0 - life / 0.35);
    }
    for k in 0..SHARDS {
        let side = (k as f32 + 0.5) / SHARDS as f32 * 2.0 - 1.0;
        let hop = 74.0 * (0.6 + 0.6 * scatter(k, 31)) * life * (1.35 - life) * 1.9;
        let at = vec2(x + side * (18.0 + 96.0 * life) * s, foot - hop * s);
        shard(at, 0.30 + 0.30 * scatter(k, 32), s, 1.0 - life);
    }
}

fn thorns(view: &View, peril: &Peril) {
    let s = view.scale;
    let foot = view.y(5.0);
    let head = (peril.x * peril.dir / SPIKE_STEP).floor();
    additive(|| glow(view.x(peril.x), foot - 12.0 * s, 58.0 * s, faded(ICE, 0.60)));
    for k in (0..SPIKES).rev() {
        let slot = head - k as f32;
        let along = slot * SPIKE_STEP * peril.dir;
        let age = (peril.x - along) * peril.dir / peril.nature.sweep.max(1.0);
        let grown = (age / 3.0).clamp(0.0, 1.0) * (1.0 - (age / 3.0 - SPIKE_LIFE).clamp(0.0, 1.0));
        let own = scatter(slot.abs() as u32, 41);
        let tall = (22.0 + 24.0 * own) * grown * s;
        let half = (7.0 + 3.0 * own) * s;
        let x = view.x(along);
        let tip = vec2(x + peril.dir * (4.0 + 9.0 * own) * s, foot - tall);
        let seam = vec2(x + half * 0.2, foot);
        poly::grad_v(&[tip, seam, vec2(x - half, foot)], FROST, faded(ICE, 0.95));
        poly::grad_v(
            &[tip, vec2(x + half, foot), seam],
            faded(ICE, 0.95),
            faded(DEEP, 0.95),
        );
    }
}

fn gale(view: &View, peril: &Peril) {
    let s = view.scale;
    blade(view, peril, ICE);
    let clock = if still() { 0.0 } else { peril.age as f32 };
    for k in 0..STREAKS {
        let back = (scatter(k, 51) * 200.0 + clock * (3.0 + 3.0 * scatter(k, 52))) % 200.0;
        let high = 62.0 + (BLADE_ROOF - 62.0) * scatter(k, 53);
        let x = view.x(peril.x - peril.dir * back);
        let y = view.y(-high);
        let fade = 1.0 - back / 200.0;
        let long = peril.dir * (22.0 + 26.0 * scatter(k, 54)) * s;
        draw_line(x - long, y, x, y, 1.5 * s, faded(FROST, 0.8 * fade));
        draw_circle(x, y, 2.4 * s * fade, faded(WHITE, 0.9 * fade));
    }
}
