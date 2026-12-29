use super::art::{get, Piece};
use super::{CROWN, FLARE, STAR};
use crate::boss_arena::glow::{additive, faded, scatter, still};
use crate::boss_arena::view::{stamp, View};
use crate::caldera::perils::{tide, Brew};
use crate::gfx::*;
use crate::poly;
use crate::storm_eye::perils::lane_ahead;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Peril, PerilKind};

const STEEL: Color = Color::new(0.80, 0.84, 1.0, 1.0);
const SHOCK: Brew = Brew {
    crest: FLARE,
    body: CROWN,
    deep: Color::new(0.62, 0.10, 0.16, 1.0),
};
const LANCE: Vec2 = Vec2::new(236.0, 46.0);
const LANCE_HIGH: f32 = 96.0;
const GHOSTS: usize = 4;
const SPARKS: u32 = 14;
const RISE_TICKS: f32 = 8.0;
const FADE_TICKS: f32 = 12.0;

pub(crate) fn tone(kind: PerilKind) -> Color {
    match kind {
        PerilKind::Ray => CROWN,
        PerilKind::Blade => STEEL,
        PerilKind::Bolt => STAR,
    }
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        match peril.kind {
            PerilKind::Bolt => sights(view, m, peril),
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
            PerilKind::Ray => tide(view, peril, &SHOCK),
            PerilKind::Blade => lance(view, peril),
            PerilKind::Bolt => laser(view, peril),
        }
    }
}

pub(crate) fn sights(view: &View, m: &Match, peril: &Peril) {
    let (near, s) = (peril.warning(), view.scale);
    let (x, foot) = (view.x(peril.x), view.y(4.0));
    let reach = peril.nature.sweep * peril.nature.ticks as f32;
    let far = view.x(peril.x + peril.dir * reach * (near * 1.8).min(1.0));
    let half = peril.nature.half * s;
    poly::grad_v(
        &[
            vec2(x.min(far) - half, foot - 9.0 * s),
            vec2(x.max(far) + half, foot - 9.0 * s),
            vec2(x.max(far) + half, foot + 5.0 * s),
            vec2(x.min(far) - half, foot + 5.0 * s),
        ],
        faded(STAR, 0.0),
        faded(STAR, 0.30 + 0.35 * near),
    );
    draw_line(
        x,
        view.top,
        x,
        foot,
        (1.0 + 2.6 * near) * s,
        faded(STAR, 0.35 + 0.6 * near),
    );
    let turn = if still() {
        0.0
    } else {
        m.game_time as f32 * 0.09
    };
    let radius = half * (2.1 - 1.1 * near);
    for k in 0..5 {
        let tip = |k: usize| {
            let angle = k as f32 / 5.0 * std::f32::consts::TAU + turn;
            vec2(x + angle.cos() * radius, foot + angle.sin() * radius * 0.26)
        };
        let (a, b) = (tip(k), tip(k + 2));
        draw_line(a.x, a.y, b.x, b.y, 1.8 * s, faded(FLARE, 0.45 + 0.5 * near));
    }
    let run = if still() { 0.5 } else { turn.fract() };
    for k in 0..3 {
        let at = x + (far - x) * ((k as f32 + run) / 3.0);
        for way in [-1.0, 1.0] {
            draw_line(
                at,
                foot + way * 6.0 * s,
                at + peril.dir * 7.0 * s,
                foot,
                2.0 * s,
                faded(WHITE, 0.8 * near),
            );
        }
    }
}

pub(crate) fn laser(view: &View, peril: &Peril) {
    let s = view.scale;
    let left = (peril.nature.ticks - peril.age) as f32;
    let full = (peril.age as f32 / RISE_TICKS)
        .min(left / FADE_TICKS)
        .clamp(0.0, 1.0);
    let hum = if still() {
        1.0
    } else {
        1.0 + 0.08 * (peril.age as f32 * 1.7).sin()
    };
    let (x, foot) = (view.x(peril.x), view.y(5.0));
    let half = peril.nature.half * s * full * hum;
    additive(|| {
        for (share, ink) in [
            (1.7, faded(STAR, 0.20)),
            (1.0, faded(STAR, 0.62)),
            (0.62, faded(CROWN, 0.55)),
            (0.30, faded(WHITE, 0.95)),
        ] {
            draw_rectangle(
                x - half * share,
                view.top,
                half * share * 2.0,
                foot - view.top,
                ink,
            );
        }
        glow(x, foot, 96.0 * s * full, faded(STAR, 0.80));
        glow(x, foot, 44.0 * s * full, faded(FLARE, 0.95));
    });
    draw_ellipse_segments(
        x,
        foot,
        half * 1.5,
        8.0 * s * full,
        0.0,
        26,
        faded(FLARE, 0.8),
    );
    let clock = if still() {
        0.0
    } else {
        peril.age as f32 * 0.06
    };
    for k in 0..SPARKS {
        let hop = (clock + scatter(k, 91)).fract();
        let side = (scatter(k, 92) * 2.0 - 1.0) * 80.0 * hop;
        let rise = 70.0 * scatter(k, 93) * hop * (1.6 - hop);
        draw_circle(
            x + side * s,
            foot - rise * s,
            (3.4 - 2.4 * hop) * s * full,
            faded(CROWN, 1.0 - hop),
        );
    }
}

fn lance(view: &View, peril: &Peril) {
    let s = view.scale;
    let (x, y) = (view.x(peril.x), view.y(-LANCE_HIGH));
    let Some(texture) = get(Piece::Lance) else {
        return;
    };
    let tail = x - peril.dir * 260.0 * s;
    additive(|| {
        for (thick, ink) in [(20.0, faded(CROWN, 0.30)), (7.0, faded(FLARE, 0.75))] {
            let half = thick * s;
            let wedge = [
                vec2(x + peril.dir * 60.0 * s, y - half),
                vec2(x + peril.dir * 60.0 * s, y + half),
                vec2(tail, y),
            ];
            draw_triangle(wedge[0], wedge[1], wedge[2], ink);
        }
    });
    for ghost in (0..GHOSTS).rev() {
        let back = ghost as f32 * 26.0 * peril.dir;
        let alpha = if ghost == 0 {
            1.0
        } else {
            0.34 - 0.08 * ghost as f32
        };
        stamp(
            &texture,
            x - (LANCE.x * 0.72 * peril.dir.max(0.0)
                + LANCE.x * 0.28 * (-peril.dir).max(0.0)
                + back)
                * s,
            y - LANCE.y / 2.0 * s,
            LANCE.x * s,
            LANCE.y * s,
            None,
            peril.dir < 0.0,
            faded(WHITE, alpha),
        );
    }
    additive(|| glow(x + peril.dir * 44.0 * s, y, 58.0 * s, faded(CROWN, 0.60)));
}
