use super::art::{get, Piece};
use super::{EMBER, LAVA};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::sky_window;
use crate::boss_arena::view::{stamp, Backdrop, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, Peril, PerilKind, VENT_STEP};

const SPIRES: Backdrop = Backdrop {
    height: 200.0,
    zoom_share: 0.30,
    drift: 0.20,
    lift: 0.50,
    sink: -12.0,
};
const SHACKLES: Backdrop = Backdrop {
    height: 142.0,
    zoom_share: 0.72,
    drift: 0.60,
    lift: 1.0,
    sink: -8.0,
};
const HEART: (f32, f32) = (0.5, 0.375);
const VENT: Vec2 = Vec2::new(150.0, 44.0);
const VENT_FEET: f32 = 22.0;
const POOL: f32 = 5.0;

pub(super) fn spires(view: &View) {
    SPIRES.draw(view, get(Piece::Spires));
}

pub(super) fn shackles(view: &View) {
    SHACKLES.draw(view, get(Piece::Shackles));
}

pub(super) fn heartbeat(view: &View, m: &Match) {
    let window = sky_window(view, m.arena_half);
    let x = view.left + (HEART.0 - window.x) / window.w * view.width;
    let y = view.top + (HEART.1 - window.y) / window.h * view.height;
    let beat = wave(m, 0.075, 0.0).powi(3) + 0.5 * wave(m, 0.075, 1.1).powi(6);
    additive(|| {
        glow(
            x,
            y,
            view.height * (0.26 + 0.06 * beat),
            faded(LAVA, 0.06 + 0.22 * beat),
        );
    });
}

fn waking(m: &Match, x: f32) -> Option<&Peril> {
    m.ordeal
        .as_ref()?
        .live_perils()
        .find(|peril| peril.kind == PerilKind::Bolt && (peril.x - x).abs() < 1.0)
}

pub(super) fn vents(view: &View, m: &Match) {
    let texture = get(Piece::Vent);
    let last = (m.arena_half / VENT_STEP).round() as i32 - 1;
    let (wide, tall) = (VENT.x * view.scale, VENT.y * view.scale);
    for k in -last..=last {
        let world = k as f32 * VENT_STEP;
        let x = view.x(world);
        if !view.shows(x - wide, x + wide) {
            continue;
        }
        if let Some(texture) = texture.as_ref() {
            stamp(
                texture,
                x - wide / 2.0,
                view.y(-VENT_FEET),
                wide,
                tall,
                None,
                false,
                WHITE,
            );
        }
        let live = waking(m, world).map_or(
            0.0,
            |peril| if peril.loose() { 1.0 } else { peril.warning() },
        );
        let calm = 0.10 + 0.08 * wave(m, 0.045, k as f32 * 1.9);
        additive(|| {
            glow(
                x,
                view.y(POOL),
                (54.0 + 40.0 * live) * view.scale,
                faded(LAVA, calm + 0.6 * live),
            );
            glow(x, view.y(POOL), 26.0 * view.scale, faded(EMBER, 0.6 * live));
        });
    }
}
