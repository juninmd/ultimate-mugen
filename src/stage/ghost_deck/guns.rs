use super::art::{get, Piece};
use super::{FLAME, FOAM, GHOST};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::view::{stamp, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Gun, Match, FUSE_TICKS, RELOAD_TICKS, SHOT_HIGH};

const SIZE: Vec2 = Vec2::new(112.0, 65.5);
const FEET: f32 = 9.0;
const TOUCH_HOLE: (f32, f32) = (-37.0, -58.0);
const MUZZLE: (f32, f32) = (50.0, -46.0);
const KICK_TICKS: i32 = 26;
const TRAIL: usize = 6;

fn aim(m: &Match, gun: &Gun) -> f32 {
    let villain = m.ordeal.as_ref().map(|ordeal| ordeal.id);
    let foe = m.roots().find(|f| Some(f.id) == villain);
    foe.map_or(1.0, |f| if f.pos.x < gun.x { -1.0 } else { 1.0 })
}

pub(super) fn draw(view: &View, m: &Match) {
    let (Some(ordeal), Some(texture)) = (m.ordeal.as_ref(), get(Piece::Cannon)) else {
        return;
    };
    let s = view.scale;
    for gun in ordeal.battery.guns() {
        let x = view.x(gun.x);
        if !view.shows(x - SIZE.x * s, x + SIZE.x * s) {
            continue;
        }
        let way = aim(m, gun);
        let since = RELOAD_TICKS - gun.reload;
        let kick = if gun.reload > 0 {
            (1.0 - since as f32 / KICK_TICKS as f32).max(0.0)
        } else {
            0.0
        };
        let left = x - way * 12.0 * kick * s - SIZE.x / 2.0 * s;
        let tone = if gun.ready() || gun.fuse > 0 {
            WHITE
        } else {
            Color::new(0.52, 0.60, 0.64, 1.0)
        };
        stamp(
            &texture,
            left,
            view.y(FEET - SIZE.y),
            SIZE.x * s,
            SIZE.y * s,
            None,
            way < 0.0,
            tone,
        );
        lamp(view, m, gun, way);
    }
}

fn lamp(view: &View, m: &Match, gun: &Gun, way: f32) {
    let s = view.scale;
    let hole = vec2(
        view.x(gun.x + way * TOUCH_HOLE.0),
        view.y(TOUCH_HOLE.1 + FEET),
    );
    if gun.fuse > 0 {
        let burnt = 1.0 - gun.fuse as f32 / FUSE_TICKS as f32;
        additive(|| {
            glow(hole.x, hole.y, (12.0 + 22.0 * burnt) * s, faded(FLAME, 0.9));
            glow(hole.x, hole.y, 6.0 * s, faded(WHITE, 0.95));
        });
        return;
    }
    if gun.ready() {
        let beat = wave(m, 0.10, gun.x * 0.01);
        additive(|| {
            glow(
                view.x(gun.x),
                view.y(-24.0),
                46.0 * s,
                faded(GHOST, 0.16 + 0.22 * beat),
            )
        });
        let y = view.y(-78.0 - 4.0 * beat);
        let mark = [
            vec2(hole.x - 6.0 * s, y),
            vec2(hole.x + 6.0 * s, y),
            vec2(hole.x, y + 7.0 * s),
        ];
        draw_triangle(mark[0], mark[1], mark[2], faded(GHOST, 0.95));
        return;
    }
    let share = 1.0 - gun.reload as f32 / RELOAD_TICKS as f32;
    let (wide, y) = (34.0 * s, view.y(6.0));
    let left = view.x(gun.x) - wide / 2.0;
    draw_rectangle(left, y, wide, 2.4 * s, Color::new(0.0, 0.05, 0.07, 0.75));
    draw_rectangle(left, y, wide * share, 2.4 * s, faded(GHOST, 0.75));
}

pub(super) fn shots(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    let s = view.scale;
    for shot in ordeal.battery.shots() {
        let (x, y) = (view.x(shot.x), view.y(-SHOT_HIGH));
        for step in 0..TRAIL {
            let back = step as f32 / TRAIL as f32;
            let puff = x - shot.dir * (14.0 + 78.0 * back) * s;
            draw_circle(
                puff,
                y,
                (8.0 - 5.0 * back) * s,
                faded(FOAM, 0.34 * (1.0 - back)),
            );
        }
        draw_circle(x, y, 9.0 * s, Color::new(0.05, 0.09, 0.11, 1.0));
        draw_circle(
            x - 2.6 * s,
            y - 2.8 * s,
            3.2 * s,
            Color::new(0.42, 0.62, 0.62, 1.0),
        );
        additive(|| {
            glow(x, y, 34.0 * s, faded(FLAME, 0.65));
            if shot.age < 7 {
                let muzzle =
                    view.x(shot.x - shot.dir * shot.age as f32 * 21.0 + shot.dir * MUZZLE.0);
                glow(
                    muzzle,
                    view.y(MUZZLE.1),
                    70.0 * s,
                    faded(FLAME, 1.0 - shot.age as f32 / 7.0),
                );
            }
        });
    }
}
