use super::{EMBER, GOLD, STEEL};
use crate::boss_arena::glow::{additive, faded, still};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::poly;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{Duel, Match, PARRY_TICKS, WAKE_TICKS};

const CHEST: f32 = 52.0;
const RIM: f32 = 26.0;
const SWING: f32 = 1.55;
const HUSH: Color = Color::new(0.05, 0.025, 0.05, 1.0);

pub(super) fn hush(view: &View, m: &Match) {
    let Some(toll) = m.ordeal.as_ref().map(|ordeal| &ordeal.toll) else {
        return;
    };
    let depth = match toll.duel.as_ref() {
        Some(duel) => (duel.drawn() * 3.0).min(1.0),
        None => toll.wake as f32 / WAKE_TICKS as f32,
    };
    if depth > 0.0 {
        let ink = faded(HUSH, 0.66 * depth);
        draw_rectangle(view.left, view.top, view.width, view.height, ink);
    }
}

pub(super) fn draw(view: &View, m: &Match) {
    let Some(ordeal) = m.ordeal.as_ref() else {
        return;
    };
    let Some(villain) = m.roots().find(|f| f.id == ordeal.id) else {
        return;
    };
    if let Some(duel) = ordeal.toll.duel.as_ref() {
        draws_the_blade(view, villain.pos.x, villain.facing, duel);
        for (slot, f) in m.fighters.iter().enumerate() {
            if !f.is_helper && f.alive && f.faction != villain.faction {
                closing_ring(view, vec2(f.pos.x, f.pos.y), duel, duel.spent(slot));
            }
        }
    }
    if ordeal.toll.wake > 0 {
        the_cut(view, ordeal.toll.wake as f32 / WAKE_TICKS as f32);
    }
}

fn draws_the_blade(view: &View, x: f32, facing: f32, duel: &Duel) {
    let s = view.scale;
    let near = duel.drawn();
    let hilt = vec2(view.x(x + facing * 14.0), view.y(-46.0));
    let long = (20.0 + 74.0 * near * near) * s;
    additive(|| {
        glow(
            hilt.x,
            hilt.y,
            (30.0 + 44.0 * near) * s,
            faded(STEEL, 0.25 + 0.5 * near),
        );
        let tip = hilt - vec2(facing * long, -long * 0.30);
        draw_line(hilt.x, hilt.y, tip.x, tip.y, 5.0 * s, faded(STEEL, 0.30));
        draw_line(hilt.x, hilt.y, tip.x, tip.y, 1.8 * s, WHITE);
        for (long, wide) in [(34.0, 1.6), (15.0, 1.6)] {
            let reach = long * (0.3 + 0.7 * near) * s;
            let across = if long > 20.0 {
                vec2(reach, 0.0)
            } else {
                vec2(0.0, reach)
            };
            let (from, to) = (hilt - across, hilt + across);
            draw_line(
                from.x,
                from.y,
                to.x,
                to.y,
                wide * s,
                faded(WHITE, 0.8 * near),
            );
        }
    });
}

fn closing_ring(view: &View, at: Vec2, duel: &Duel, spent: bool) {
    let s = view.scale;
    let (x, y) = (view.x(at.x), view.y(at.y - CHEST));
    let now = duel.left <= PARRY_TICKS;
    let ink = match (spent, now) {
        (true, _) => EMBER,
        (false, true) => WHITE,
        (false, false) => GOLD,
    };
    let reach = (RIM + duel.left as f32 * SWING) * s;
    additive(|| {
        if now && !spent {
            glow(x, y, 74.0 * s, faded(GOLD, 0.75));
        }
        draw_circle_lines(
            x,
            y,
            reach,
            if now { 4.6 } else { 2.8 } * s,
            faded(ink, 0.95),
        );
        let inner = RIM + PARRY_TICKS as f32 * SWING;
        draw_circle_lines(x, y, RIM * s, 1.8 * s, faded(ink, 0.8));
        draw_circle_lines(x, y, inner * s, 1.2 * s, faded(ink, 0.5));
    });
}

fn the_cut(view: &View, left: f32) {
    let s = view.scale;
    let age = 1.0 - left;
    let y = view.y(-CHEST);
    let half = 15.0 * s * left * left;
    let (from, to) = (view.left, view.left + view.width);
    let slant = 16.0 * s;
    additive(|| {
        if !still() && age < 0.14 {
            let flash = faded(STEEL, 0.40 * (1.0 - age / 0.14));
            draw_rectangle(view.left, view.top, view.width, view.height, flash);
        }
        for (wide, ink, alpha) in [(4.0, GOLD, 0.22), (1.8, STEEL, 0.5), (0.6, WHITE, 1.0)] {
            let thick = half * wide;
            let blade = [
                vec2(from, y + slant),
                vec2((from + to) / 2.0, y - thick),
                vec2(to, y - slant),
                vec2((from + to) / 2.0, y + thick),
            ];
            poly::solid(&blade, faded(ink, alpha * left));
        }
    });
}
