use super::{AQUA, BLUSH, LAMP};
use crate::boss_arena::glow::{additive, faded, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::poly;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Match, CLARITY_TICKS};

const PANE: [(f32, f32); 8] = [
    (-24.0, -8.0),
    (-34.0, -44.0),
    (-28.0, -88.0),
    (-6.0, -114.0),
    (22.0, -98.0),
    (34.0, -58.0),
    (27.0, -14.0),
    (4.0, 2.0),
];
const CRACK: Vec2 = Vec2::new(4.0, -62.0);
const FADE: f32 = 30.0;

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref().filter(|ordeal| ordeal.crack == 0) else {
        return;
    };
    let Some(villain) = m.roots().find(|f| f.id == ordeal.id && f.alive) else {
        return;
    };
    let ticks = ordeal.mirage.clarity as f32;
    if ticks <= 0.0 {
        return;
    }
    let shown = (ticks / FADE).min(1.0) * ((CLARITY_TICKS as f32 - ticks) / 8.0).min(1.0);
    let s = view.scale;
    for gap in ordeal.mirage.gaps() {
        pane(view, vec2(villain.pos.x + gap, villain.pos.y), shown);
    }
    let (x, y) = (view.x(villain.pos.x), view.y(villain.pos.y - 54.0));
    let beat = wave(m, 0.22, 0.0);
    additive(|| glow(x, y, (74.0 + 10.0 * beat) * s, faded(LAMP, 0.55 * shown)));
    let tip = view.y(villain.pos.y - 132.0 - 6.0 * beat);
    let arrow = [
        vec2(x - 9.0 * s, tip - 13.0 * s),
        vec2(x + 9.0 * s, tip - 13.0 * s),
        vec2(x, tip),
    ];
    poly::solid(&arrow, faded(LAMP, shown));
    poly::outline(&arrow, 1.2 * s, faded(WHITE, shown));
}

fn pane(view: &View, foot: Vec2, shown: f32) {
    let s = view.scale;
    let at = |dx: f32, dy: f32| vec2(view.x(foot.x) + dx * s, view.y(foot.y + dy));
    let hull = PANE.map(|(dx, dy)| at(dx, dy));
    poly::grad_v(&hull, faded(BLUSH, 0.34 * shown), faded(AQUA, 0.50 * shown));
    poly::outline(&hull, 1.6 * s, faded(WHITE, 0.95 * shown));
    let heart = at(CRACK.x, CRACK.y);
    for (k, corner) in hull.iter().enumerate() {
        let bend =
            heart + (*corner - heart) * 0.5 + vec2(0.0, if k % 2 == 0 { 5.0 } else { -5.0 }) * s;
        draw_line(
            heart.x,
            heart.y,
            bend.x,
            bend.y,
            1.5 * s,
            faded(WHITE, 0.9 * shown),
        );
        draw_line(
            bend.x,
            bend.y,
            corner.x,
            corner.y,
            1.0 * s,
            faded(WHITE, 0.7 * shown),
        );
    }
}
