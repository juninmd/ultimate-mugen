use super::{EMBER, LAVA};
use crate::boss_arena::glow::{additive, faded, scatter, still};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::poly;
use crate::storm_eye::perils::{blade, lane_ahead};
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Peril, PerilKind, RAY_HEIGHT};

const CORE: Color = Color::new(1.0, 0.93, 0.66, 1.0);
const TIDE: Color = Color::new(1.0, 0.30, 0.10, 1.0);
const PLUME: f32 = 230.0;
const DROPS: u32 = 16;
const BUBBLES: u32 = 7;
const SWELL_STEPS: usize = 14;
const JETS: usize = 5;
const VEIL_TICKS: f32 = 18.0;
const RIM_STEPS: u32 = 28;

pub(crate) struct Brew {
    pub crest: Color,
    pub body: Color,
    pub deep: Color,
}

const MOLTEN: Brew = Brew {
    crest: CORE,
    body: LAVA,
    deep: TIDE,
};

pub(crate) fn tone(kind: PerilKind) -> Color {
    match kind {
        PerilKind::Ray => TIDE,
        PerilKind::Blade => EMBER,
        PerilKind::Bolt => LAVA,
    }
}

pub(super) fn warnings(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| !peril.loose()) {
        match peril.kind {
            PerilKind::Bolt => boiling(view, m, peril),
            kind => lane_ahead(view, m, peril, tone(kind)),
        }
    }
}

fn rim(center: Vec2, radius: f32, width: f32, ink: Color) {
    let at = |step: u32| {
        let angle = step as f32 / RIM_STEPS as f32 * std::f32::consts::TAU;
        center + vec2(angle.cos() * radius, angle.sin() * radius * 0.22)
    };
    for step in 0..RIM_STEPS {
        let (from, to) = (at(step), at(step + 1));
        draw_line(from.x, from.y, to.x, to.y, width, ink);
    }
}

fn boiling(view: &View, m: &Match, peril: &Peril) {
    let (x, near, s) = (view.x(peril.x), peril.warning(), view.scale);
    let half = peril.nature.half * s;
    let tall = PLUME * near * near * s;
    let shaft = [
        vec2(x - half * 0.7, view.ground - tall),
        vec2(x + half * 0.7, view.ground - tall),
        vec2(x + half, view.ground),
        vec2(x - half, view.ground),
    ];
    poly::grad_v(&shaft, faded(LAVA, 0.0), faded(LAVA, 0.14 + 0.36 * near));
    let ring = half * (1.7 - 0.7 * near);
    for (radius, alpha) in [(half, 0.9), (ring, 0.35 + 0.6 * near)] {
        rim(vec2(x, view.y(4.0)), radius, 2.0 * s, faded(CORE, alpha));
    }
    let clock = if still() {
        0.0
    } else {
        m.game_time as f32 * 0.035
    };
    for k in 0..BUBBLES {
        let rise = (clock + scatter(k, 3)).fract();
        let at = vec2(
            x + (scatter(k, 9) - 0.5) * half * 1.7,
            view.y(-rise * 60.0 * (0.4 + near)),
        );
        draw_circle(
            at.x,
            at.y,
            (3.4 - 2.2 * rise) * s,
            faded(CORE, (1.0 - rise) * (0.35 + 0.6 * near)),
        );
    }
}

pub(super) fn loose(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    for peril in ordeal.live_perils().filter(|peril| peril.loose()) {
        match peril.kind {
            PerilKind::Ray => tide(view, peril, &MOLTEN),
            PerilKind::Blade => blade(view, peril, EMBER),
            PerilKind::Bolt => geyser(view, peril),
        }
    }
}

pub(crate) fn tide(view: &View, peril: &Peril, brew: &Brew) {
    let s = view.scale;
    let front = view.x(peril.x);
    let clock = if still() { 0.0 } else { peril.age as f32 * 0.3 };
    let foot = view.y(5.0);
    let crest = |step: usize| {
        let back = step as f32 / SWELL_STEPS as f32;
        let roll = 1.0 + 0.2 * back.sqrt() * (back * 21.0 + clock).sin();
        vec2(
            front + peril.dir * (12.0 - 176.0 * back) * s,
            view.ground - RAY_HEIGHT * 1.1 * (1.0 - back).powf(1.4) * roll * s,
        )
    };
    let lip = vec2(
        front + peril.dir * 32.0 * s,
        view.ground - RAY_HEIGHT * 0.62 * s,
    );
    let toe = vec2(front + peril.dir * 20.0 * s, foot);
    let mut last = crest(0);
    poly::grad_v(&[last, lip, toe, vec2(last.x, foot)], brew.body, brew.body);
    draw_line(last.x, last.y, lip.x, lip.y, 3.4 * s, brew.crest);
    for step in 1..=SWELL_STEPS {
        let next = crest(step);
        poly::grad_v(
            &[last, next, vec2(next.x, foot), vec2(last.x, foot)],
            brew.body,
            faded(brew.deep, 0.94),
        );
        draw_line(last.x, last.y, next.x, next.y, 3.0 * s, brew.crest);
        last = next;
    }
    for k in 0..DROPS {
        let hop = (clock * 0.16 + scatter(k, 31)).fract();
        let x = front + peril.dir * (44.0 - 150.0 * scatter(k, 32)) * s;
        let y =
            view.ground - (RAY_HEIGHT * 0.6 + 58.0 * hop * (1.0 - hop) * 4.0 * scatter(k, 33)) * s;
        draw_circle(x, y, (3.6 - 2.0 * hop) * s, faded(brew.body, 1.0 - hop));
    }
    additive(|| glow(front, view.y(-14.0), 60.0 * s, faded(brew.body, 0.55)));
}

fn tongue(foot: Vec2, half: f32, tall: f32, lean: f32, crown: Color, root: Color) {
    let at = |side: f32, rise: f32| {
        vec2(
            foot.x + side * half + lean * rise * rise,
            foot.y - tall * rise,
        )
    };
    let shape = [
        at(-1.0, 0.0),
        at(-0.88, 0.4),
        at(-0.56, 0.75),
        at(0.0, 1.0),
        at(0.56, 0.75),
        at(0.88, 0.4),
        at(1.0, 0.0),
    ];
    poly::grad_v(&shape, crown, root);
}

fn geyser(view: &View, peril: &Peril) {
    let s = view.scale;
    let life = (peril.age as f32 / peril.nature.ticks as f32).clamp(0.0, 1.0);
    let rise = (peril.age as f32 / 7.0).min(1.0);
    let ebb = ((1.0 - life) / 0.38).min(1.0);
    let veil = ebb * (0.95 - 0.5 * (peril.age as f32 / VEIL_TICKS).min(1.0));
    let half = peril.nature.half * s;
    let (x, tall) = (view.x(peril.x), PLUME * rise * (0.35 + 0.65 * ebb) * s);
    let clock = if still() {
        0.0
    } else {
        peril.age as f32 * 0.55
    };
    for (girth, reach, crown, root) in [
        (0.40, 1.0, TIDE, LAVA),
        (0.26, 0.82, LAVA, EMBER),
        (0.13, 0.6, EMBER, CORE),
    ] {
        for jet in 0..JETS {
            let side = jet as f32 / (JETS - 1) as f32 * 2.0 - 1.0;
            let beat = 1.0 + 0.13 * (clock + jet as f32 * 2.3 + reach * 5.0).sin();
            let high = tall * reach * beat * (1.0 - 0.42 * side * side);
            let foot = vec2(x + side * half * (0.72 - 0.12 * reach), view.y(6.0));
            tongue(
                foot,
                half * girth * (0.5 + 0.5 * ebb),
                high,
                side * half * 0.4,
                faded(crown, veil),
                faded(root, veil),
            );
        }
    }
    for k in 0..DROPS {
        let (side, push) = (scatter(k, 21) * 2.0 - 1.0, 0.6 + 0.6 * scatter(k, 22));
        let t = (life * 1.5 - 0.25 * scatter(k, 23)).clamp(0.0, 1.0);
        let at = vec2(
            x + side * 130.0 * t * push * s,
            view.ground - tall * 0.8 + (260.0 * t * t - 150.0 * t * push) * s,
        );
        if t > 0.0 && at.y < view.ground {
            draw_circle(at.x, at.y, (5.0 - 2.6 * t) * s, faded(EMBER, ebb));
        }
    }
    additive(|| glow(x, view.ground, 105.0 * s, faded(LAVA, 0.5 * ebb)));
}
