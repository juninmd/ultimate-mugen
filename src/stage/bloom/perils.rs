use super::{INDIGO, PEARL, SAKURA};
use crate::boss_arena::glow::{additive, faded, scatter};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::mirage::petal::petal;
use crate::storm_eye::perils::{blade, lane_ahead};
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Peril, PerilKind};

const ROW: u32 = 11;
const ROW_STEP: f32 = 15.0;
const ROW_LIFE: f32 = 8.0;
const SWORD: f32 = 132.0;
const HOVER: f32 = 190.0;
const BURST: u32 = 9;
const STEEL: Color = Color::new(0.88, 0.88, 1.0, 1.0);

pub(crate) fn tone(kind: PerilKind) -> Color {
    match kind {
        PerilKind::Ray => INDIGO,
        PerilKind::Blade => SAKURA,
        PerilKind::Bolt => PEARL,
    }
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        match peril.kind {
            PerilKind::Bolt => aimed(view, peril),
            kind => lane_ahead(view, m, peril, tone(kind)),
        }
    }
}

pub(super) fn loose(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils() {
        match (peril.kind, peril.loose()) {
            (PerilKind::Bolt, false) => {
                let near = peril.warning();
                sword(view, peril.x, HOVER - 14.0 * near, near, STEEL);
            }
            (PerilKind::Bolt, true) => planted(view, peril),
            (PerilKind::Ray, true) => marching(view, peril),
            (PerilKind::Blade, true) => gust(view, peril),
            _ => {}
        }
    }
}

fn aimed(view: &View, peril: &Peril) {
    let (near, s) = (peril.warning(), view.scale);
    let (x, foot) = (view.x(peril.x), view.y(4.0));
    let half = peril.nature.half * s;
    draw_ellipse_segments(
        x,
        foot,
        half,
        8.0 * s,
        0.0,
        28,
        faded(SAKURA, 0.18 + 0.30 * near),
    );
    additive(|| {
        glow(x, foot, half * 1.4, faded(SAKURA, 0.2 + 0.4 * near));
        let top = view.y(-HOVER + SWORD);
        draw_line(x, top, x, foot, 1.4 * s, faded(PEARL, 0.25 + 0.5 * near));
    });
    for way in [-1.0, 1.0] {
        let at = x + way * half;
        let ink = faded(WHITE, 0.4 + 0.6 * near);
        draw_line(at, foot - 9.0 * s, at, foot + 4.0 * s, 2.0 * s, ink);
    }
}

fn sword(view: &View, x: f32, high: f32, alpha: f32, ink: Color) {
    let s = view.scale;
    let (x, hilt) = (view.x(x), view.y(-high));
    let tip = hilt + SWORD * 0.78 * s;
    let wide = 5.2 * s;
    additive(|| {
        glow(
            x,
            hilt + SWORD * 0.4 * s,
            46.0 * s,
            faded(SAKURA, 0.5 * alpha),
        )
    });
    let blade = [
        vec2(x - wide, hilt),
        vec2(x + wide, hilt),
        vec2(x + wide * 0.8, tip - 12.0 * s),
        vec2(x, tip),
        vec2(x - wide * 0.8, tip - 12.0 * s),
    ];
    for (a, b, c) in [(0, 1, 2), (0, 2, 4), (2, 3, 4)] {
        draw_triangle(blade[a], blade[b], blade[c], faded(ink, alpha));
    }
    let core = faded(SAKURA, 0.9 * alpha);
    draw_line(x, hilt, x, tip - 8.0 * s, 1.3 * s, core);
    draw_line(
        x - 12.0 * s,
        hilt,
        x + 12.0 * s,
        hilt,
        4.0 * s,
        faded(SAKURA, alpha),
    );
    draw_line(x, hilt, x, hilt - 24.0 * s, 4.2 * s, faded(INDIGO, alpha));
}

fn planted(view: &View, peril: &Peril) {
    let s = view.scale;
    let life = peril.age as f32 / peril.nature.ticks as f32;
    let fade = 1.0 - ((life - 0.55) / 0.45).max(0.0);
    let fall = (peril.age as f32 / 4.0).min(1.0);
    let foot = view.y(4.0);
    let x = view.x(peril.x);
    sword(
        view,
        peril.x,
        HOVER - 14.0 - (HOVER - 14.0 - SWORD * 0.70) * fall,
        fade,
        STEEL,
    );
    if fall < 1.0 {
        return;
    }
    additive(|| glow(x, foot, 92.0 * s, faded(SAKURA, 0.8 * fade)));
    for k in 0..BURST {
        let side = (k as f32 + 0.5) / BURST as f32 * 2.0 - 1.0;
        let lean = side * 1.35;
        let far = (14.0 + 46.0 * life) * s;
        let way = vec2(lean.sin(), -lean.cos());
        petal(
            vec2(x, foot) + way * far,
            way,
            19.0 * s,
            5.0 * s,
            (SAKURA, PEARL),
            0.9 * fade,
        );
    }
}

fn marching(view: &View, peril: &Peril) {
    let s = view.scale;
    let foot = view.y(5.0);
    let head = (peril.x * peril.dir / ROW_STEP).floor();
    additive(|| {
        glow(
            view.x(peril.x),
            foot - 12.0 * s,
            60.0 * s,
            faded(INDIGO, 0.8),
        )
    });
    for k in (0..ROW).rev() {
        let slot = head - k as f32;
        let along = slot * ROW_STEP * peril.dir;
        let age = (peril.x - along) * peril.dir / peril.nature.sweep.max(1.0);
        let grown = (age / 3.0).clamp(0.0, 1.0) * (1.0 - (age / 3.0 - ROW_LIFE).clamp(0.0, 1.0));
        let own = scatter(slot.abs() as u32, 171);
        let lean = peril.dir * (0.10 + 0.30 * own);
        petal(
            vec2(view.x(along), foot),
            vec2(lean.sin(), -lean.cos()),
            (30.0 + 16.0 * own) * grown * s,
            4.0 * s,
            (INDIGO, STEEL),
            0.95,
        );
    }
}

fn gust(view: &View, peril: &Peril) {
    let s = view.scale;
    blade(view, peril, SAKURA);
    for k in 0..BURST {
        let own = scatter(k, 181 + peril.age as u32 / 3);
        let back = 20.0 + k as f32 * 13.0;
        let at = vec2(
            view.x(peril.x - peril.dir * back),
            view.y(-(74.0 + 88.0 * own)),
        );
        let way = vec2(peril.dir, (own - 0.5) * 0.9);
        petal(
            at,
            way,
            14.0 * s,
            4.0 * s,
            (SAKURA, PEARL),
            0.9 - 0.07 * k as f32,
        );
    }
}
