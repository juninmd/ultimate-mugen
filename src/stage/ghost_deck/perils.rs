use super::art::{get, Piece};
use super::{FOAM, GHOST};
use crate::boss_arena::glow::{additive, faded, scatter, still};
use crate::boss_arena::view::{stamp, View};
use crate::caldera::perils::{tide, Brew};
use crate::gfx::*;
use crate::storm_eye::perils::lane_ahead;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Peril, PerilKind, BLADE_ROOF, RAY_HEIGHT};

const SURF: Color = Color::new(0.34, 0.86, 0.90, 1.0);
const DEEP: Color = Color::new(0.06, 0.32, 0.44, 1.0);
const TIMBER: Color = Color::new(1.0, 0.80, 0.46, 1.0);
const ROPE: Color = Color::new(0.36, 0.28, 0.20, 1.0);
const SKIN: Color = Color::new(0.86, 0.36, 0.72, 1.0);
const SEA: Brew = Brew {
    crest: FOAM,
    body: SURF,
    deep: DEEP,
};
const BOOM: Vec2 = Vec2::new(176.0, 73.6);
const BOOM_HIGH: f32 = 128.0;
const RINGS: [f32; 2] = [-66.0, 66.0];
const ARM: Vec2 = Vec2::new(116.0, 193.5);
const SPOUTS: u32 = 12;
const SUDS: u32 = 26;
const RISE_TICKS: f32 = 6.0;
const SINK_TICKS: f32 = 14.0;

pub(crate) fn tone(kind: PerilKind) -> Color {
    match kind {
        PerilKind::Ray => SURF,
        PerilKind::Blade => TIMBER,
        PerilKind::Bolt => SKIN,
    }
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        match peril.kind {
            PerilKind::Bolt => creaking(view, m, peril),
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
            PerilKind::Ray => breaker(view, peril),
            PerilKind::Blade => boom(view, peril),
            PerilKind::Bolt => arm(view, peril),
        }
    }
}

fn breaker(view: &View, peril: &Peril) {
    tide(view, peril, &SEA);
    let s = view.scale;
    let front = view.x(peril.x);
    let clock = if still() {
        0.0
    } else {
        peril.age as f32 * 0.07
    };
    for k in 0..SUDS {
        let back = k as f32 / SUDS as f32;
        let roll = (clock + scatter(k, 21)).fract();
        let ridge = RAY_HEIGHT * 1.1 * (1.0 - back).powf(1.4);
        let at = vec2(
            front + peril.dir * (26.0 - 190.0 * back - 10.0 * roll) * s,
            view.y(-ridge * (0.94 + 0.16 * scatter(k, 22)) + 7.0 * roll),
        );
        let puff = (8.5 - 5.0 * back) * (1.0 - 0.45 * roll) * s;
        draw_circle(at.x, at.y, puff, faded(FOAM, 0.92 - 0.3 * roll));
    }
    for k in 0..SPOUTS {
        let roll = (clock * 1.4 + scatter(k, 23)).fract();
        let at = vec2(
            front + peril.dir * (16.0 + 26.0 * scatter(k, 24)) * s,
            view.y(4.0 - 12.0 * roll),
        );
        draw_circle(
            at.x,
            at.y,
            (6.0 - 3.0 * roll) * s,
            faded(FOAM, 0.85 * (1.0 - roll)),
        );
    }
}

fn creaking(view: &View, m: &Match, peril: &Peril) {
    let (x, near, s) = (view.x(peril.x), peril.warning(), view.scale);
    let wide = peril.nature.half * s;
    draw_ellipse_segments(
        x,
        view.y(5.0),
        wide,
        9.0 * s,
        0.0,
        28,
        Color::new(0.02, 0.05, 0.08, 0.35 + 0.45 * near),
    );
    draw_ellipse_segments(
        x,
        view.y(5.0),
        wide * near,
        9.0 * near * s,
        0.0,
        28,
        faded(SKIN, 0.55),
    );
    let clock = if still() {
        0.0
    } else {
        m.game_time as f32 * 0.05
    };
    for k in 0..SPOUTS {
        let hop = (clock + scatter(k, 5)).fract();
        let at = vec2(
            x + (scatter(k, 8) - 0.5) * wide * 1.8,
            view.y(4.0 - hop * 46.0 * near),
        );
        draw_circle(
            at.x,
            at.y,
            (3.2 - 2.0 * hop) * s,
            faded(FOAM, (1.0 - hop) * near),
        );
    }
    additive(|| glow(x, view.y(0.0), wide * 1.3, faded(SKIN, 0.30 * near)));
}

fn boom(view: &View, peril: &Peril) {
    let s = view.scale;
    let swing = if still() {
        0.0
    } else {
        (peril.age as f32 * 0.09).sin() * 5.0
    };
    let (x, top) = (view.x(peril.x), view.y(-BOOM_HIGH + swing));
    for ring in RINGS {
        let foot = vec2(x + ring * s, top + 8.0 * s);
        draw_line(
            x - peril.dir * 90.0 * s + ring * 0.4 * s,
            view.top,
            foot.x,
            foot.y,
            2.6 * s,
            ROPE,
        );
    }
    for k in 0..4 {
        let y = view.y(-BLADE_ROOF + 44.0 + 22.0 * k as f32);
        let back = x - peril.dir * (BOOM.x * 0.45 + 16.0 * k as f32) * s;
        draw_line(
            back,
            y,
            back - peril.dir * 70.0 * s,
            y,
            1.8 * s,
            faded(FOAM, 0.55 - 0.1 * k as f32),
        );
    }
    if let Some(texture) = get(Piece::Boom) {
        stamp(
            &texture,
            x - BOOM.x / 2.0 * s,
            top,
            BOOM.x * s,
            BOOM.y * s,
            None,
            peril.dir < 0.0,
            WHITE,
        );
    }
}

fn arm(view: &View, peril: &Peril) {
    let Some(texture) = get(Piece::Tentacle) else {
        return;
    };
    let s = view.scale;
    let left = (peril.nature.ticks - peril.age) as f32;
    let shown = (peril.age as f32 / RISE_TICKS)
        .min(left / SINK_TICKS)
        .clamp(0.0, 1.0);
    let whip = if still() {
        0.0
    } else {
        (peril.age as f32 * 0.45).sin() * 5.0 * s
    };
    let (x, foot) = (view.x(peril.x), view.y(6.0));
    let (wide, tall) = (ARM.x * s, ARM.y * s * shown);
    let source = Rect::new(0.0, 0.0, texture.width(), texture.height() * shown);
    stamp(
        &texture,
        x - wide * 0.42 + whip,
        foot - tall,
        wide,
        tall,
        Some(source),
        peril.dir < 0.0,
        WHITE,
    );
    let burst = (peril.age as f32 / 24.0).min(1.0);
    for k in 0..SPOUTS {
        let (side, push) = (scatter(k, 14) * 2.0 - 1.0, 0.5 + 0.7 * scatter(k, 15));
        let at = vec2(
            x + side * (22.0 + 62.0 * burst) * s,
            foot - (120.0 * push * burst * (1.0 - burst) * 2.0) * s,
        );
        draw_circle(
            at.x,
            at.y,
            (5.4 - 3.2 * burst) * s,
            faded(FOAM, 1.0 - burst),
        );
    }
    draw_ellipse_segments(
        x,
        foot,
        peril.nature.half * s,
        8.0 * s,
        0.0,
        26,
        faded(FOAM, 0.24 * shown),
    );
    additive(|| glow(x, foot, 60.0 * s, faded(GHOST, 0.35 * shown)));
}
