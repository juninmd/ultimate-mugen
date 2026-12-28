use super::art::{get, Piece};
use super::strokes::arc;
use crate::boss_arena::glow::{additive, faded, scatter, still, wave};
use crate::boss_arena::view::{stamp, Backdrop, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, PerilKind, ROD_STEP};

const GATES: Backdrop = Backdrop {
    height: 196.0,
    zoom_share: 0.30,
    drift: 0.18,
    lift: 0.50,
    sink: -14.0,
};
const WRECK: Backdrop = Backdrop {
    height: 128.0,
    zoom_share: 0.72,
    drift: 0.60,
    lift: 1.0,
    sink: -8.0,
};
const ROD: Vec2 = Vec2::new(48.0, 160.0);
const ROD_SUNK: f32 = 10.0;
const TIP: f32 = 142.0;
const SPARK: Color = Color::new(0.70, 0.98, 1.0, 1.0);
const FLASH_TICKS: f32 = 150.0;
const FLASH_SHARE: f32 = 0.16;

pub(super) fn gates(view: &View, m: &Match) {
    let sway = if still() {
        0.0
    } else {
        (m.game_time as f32 * 0.011).sin() * 2.0
    };
    Backdrop {
        sink: GATES.sink + sway,
        ..GATES
    }
    .draw(view, get(Piece::Gates));
}

pub(super) fn wreck(view: &View) {
    WRECK.draw(view, get(Piece::Wreck));
}

pub(super) fn far_lightning(view: &View, m: &Match) {
    if still() || crate::tweaks::current().flash_reduced() {
        return;
    }
    let clock = m.game_time as f32 / FLASH_TICKS;
    let (turn, life) = (clock.floor() as u32, clock.fract());
    if life > FLASH_SHARE {
        return;
    }
    let fade = 1.0 - life / FLASH_SHARE;
    let x = view.left + (0.08 + 0.84 * scatter(turn, 5)) * view.width;
    let from = vec2(x, view.top);
    let to = vec2(
        x + (scatter(turn, 6) - 0.5) * view.width * 0.2,
        view.top + view.height * (0.34 + 0.2 * scatter(turn, 7)),
    );
    additive(|| {
        glow(from.x, from.y, view.height * 0.3, faded(SPARK, 0.20 * fade));
        arc(
            from,
            to,
            turn,
            0.35,
            view.height * 0.0022,
            faded(SPARK, 0.7 * fade),
        );
    });
}

fn charge(m: &Match, x: f32) -> f32 {
    let ordeal = m.ordeal.as_ref();
    ordeal.map_or(0.0, |ordeal| {
        ordeal
            .live_perils()
            .filter(|peril| peril.kind != PerilKind::Bolt && !peril.loose())
            .filter(|peril| (peril.x - x).abs() < 1.0)
            .map(|peril| peril.warning())
            .fold(0.0, f32::max)
    })
}

pub(super) fn rods(view: &View, m: &Match) {
    let Some(texture) = get(Piece::Rod) else {
        return;
    };
    let reach = m.view_w / 2.0 + ROD.x;
    let first = ((m.camera.x - reach).max(-m.arena_half) / ROD_STEP).ceil() as i32;
    let last = ((m.camera.x + reach).min(m.arena_half) / ROD_STEP).floor() as i32;
    let (wide, tall) = (ROD.x * view.scale, ROD.y * view.scale);
    for k in first..=last {
        let world = k as f32 * ROD_STEP;
        let x = view.x(world);
        let foot = view.y(-ROD_SUNK) + ROD_SUNK * 0.4 * view.scale;
        stamp(
            &texture,
            x - wide / 2.0,
            foot - tall,
            wide,
            tall,
            None,
            false,
            WHITE,
        );
        let tip = vec2(x, foot - TIP * view.scale);
        let live = charge(m, world);
        let rest = 0.10 + 0.08 * wave(m, 0.05, k as f32);
        additive(|| {
            glow(
                tip.x,
                tip.y,
                (22.0 + 50.0 * live) * view.scale,
                faded(SPARK, rest + 0.7 * live),
            );
            if live > 0.0 {
                let seed = (m.game_time / 3) as u32 ^ (k as u32).wrapping_mul(97);
                arc(
                    tip,
                    vec2(x, view.ground),
                    seed,
                    0.12,
                    (0.8 + live) * view.scale,
                    faded(SPARK, 0.35 + 0.6 * live),
                );
            }
        });
    }
}
