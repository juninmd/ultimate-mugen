use super::ENERGY;
use crate::boss_arena::glow::{additive, faded, scatter, still, wave};
use crate::boss_arena::view::View;
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::{ArenaPlatform, Match};

const CLASHES: u32 = 3;
const CLASH_TICKS: f32 = 84.0;
const RUSH_SHARE: f32 = 0.45;
const RIVAL: Color = Color::new(1.0, 0.72, 0.28, 1.0);
const LIFT_DEPTH: f32 = 34.0;

pub(super) fn distant_clashes(view: &View, m: &Match) {
    if still() {
        return;
    }
    let t = m.game_time as f32;
    additive(|| {
        for k in 0..CLASHES {
            let clock = t / CLASH_TICKS + k as f32 / CLASHES as f32;
            let (bout, life) = (clock.floor() as u32, clock.fract());
            let seed = bout.wrapping_mul(CLASHES).wrapping_add(k);
            let parallax = view.camera_x * 0.05 * view.scale;
            let x = view.left + (scatter(seed, 21) * view.width - parallax).rem_euclid(view.width);
            let y = view.top + (0.10 + 0.42 * scatter(seed, 22)) * view.height;
            let tilt = (scatter(seed, 23) - 0.5) * 1.6;
            clash(view, (x, y), tilt, life);
        }
    });
}

fn clash(view: &View, (x, y): (f32, f32), tilt: f32, life: f32) {
    let unit = view.height;
    if life < RUSH_SHARE {
        let gap = (1.0 - life / RUSH_SHARE).powi(2) * unit * 0.34;
        for (way, tone) in [(-1.0, ENERGY), (1.0, RIVAL)] {
            let (dx, dy) = (way * tilt.cos(), way * tilt.sin());
            let (hx, hy) = (x + dx * gap, y + dy * gap);
            let tail = gap * 0.35 + unit * 0.01;
            draw_line(
                hx,
                hy,
                hx + dx * tail,
                hy + dy * tail,
                unit * 0.004,
                faded(tone, 0.55),
            );
            glow(hx, hy, unit * 0.014, faded(tone, 0.8));
        }
        return;
    }
    let burst = (life - RUSH_SHARE) / (1.0 - RUSH_SHARE);
    let fade = (1.0 - burst).powi(2);
    glow(x, y, unit * (0.02 + 0.05 * burst), faded(WHITE, fade * 0.7));
    draw_circle_lines(
        x,
        y,
        unit * 0.11 * burst.sqrt(),
        unit * 0.003,
        faded(ENERGY, fade * 0.5),
    );
}

pub(super) fn lift(view: &View, m: &Match, (left, right, top): ArenaPlatform) {
    let (from, to) = (view.x(left), view.x(right));
    if !view.shows(from, to) {
        return;
    }
    let pulse = 0.16 + 0.10 * wave(m, 0.045, left * 0.01);
    additive(|| {
        glow(
            (from + to) / 2.0,
            view.y(top + LIFT_DEPTH),
            (to - from) * 0.34,
            faded(ENERGY, pulse),
        )
    });
}
