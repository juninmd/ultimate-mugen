use super::sky_window;
use super::view::{View, COLOSSI, RUINS};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::Match;

const LAYER_ASPECT: f32 = 2.4;
const ECLIPSE: (f32, f32) = (0.5, 0.35);
const EYES: [(f32, f32); 2] = [(0.2396, 0.352), (0.7604, 0.352)];
const BRAZIERS: [(f32, f32); 2] = [(0.4104, 0.795), (0.6375, 0.795)];
const EMBERS: u32 = 46;
pub(crate) const FIRE: Color = Color::new(1.0, 0.42, 0.12, 1.0);
const EYE: Color = Color::new(1.0, 0.12, 0.05, 1.0);

pub(crate) fn still() -> bool {
    crate::tweaks::current().reduce_motion
}

pub(crate) fn wave(m: &Match, speed: f32, phase: f32) -> f32 {
    if still() {
        0.5
    } else {
        0.5 + 0.5 * (m.game_time as f32 * speed + phase).sin()
    }
}

pub(crate) fn additive(paint: impl FnOnce()) {
    set_blend(Blend::Add);
    paint();
    set_blend(Blend::Alpha);
}

pub(crate) fn faded(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, alpha)
}

pub(crate) fn eclipse(view: &View, m: &Match) {
    let window = sky_window(view, m.arena_half);
    let x = view.left + (ECLIPSE.0 - window.x) / window.w * view.width;
    let y = view.top + (ECLIPSE.1 - window.y) / window.h * view.height;
    additive(|| {
        glow(
            x,
            y,
            view.height * (0.42 + 0.04 * wave(m, 0.021, 0.0)),
            faded(FIRE, 0.05 + 0.10 * wave(m, 0.021, 0.0)),
        )
    });
}

pub(crate) fn eyes(view: &View, m: &Match) {
    additive(|| {
        COLOSSI.each_tile(view, LAYER_ASPECT, |x, y, w, h| {
            for (k, (u, v)) in EYES.into_iter().enumerate() {
                glow(
                    x + u * w,
                    y + v * h,
                    h * 0.075,
                    faded(EYE, 0.25 + 0.75 * wave(m, 0.035, k as f32 * 1.7)),
                );
            }
        });
    });
}

pub(crate) fn braziers(view: &View, m: &Match) {
    additive(|| {
        RUINS.each_tile(view, LAYER_ASPECT, |x, y, w, h| {
            for (k, (u, v)) in BRAZIERS.into_iter().enumerate() {
                let flicker = 0.6 * wave(m, 0.19, k as f32 * 2.3) + 0.4 * wave(m, 0.43, k as f32);
                let (cx, cy) = (x + u * w, y + v * h);
                glow(
                    cx,
                    cy - h * 0.02,
                    h * (0.20 + 0.03 * flicker),
                    faded(FIRE, 0.45 + 0.25 * flicker),
                );
                for tongue in 0..5 {
                    let lick = wave(m, 0.23, (tongue * 5 + k as i32 * 3) as f32 * 1.31);
                    let (side, tall) = (
                        (tongue - 2) as f32 * h * 0.011,
                        h * (0.035 + 0.045 * lick) * (1.0 - 0.16 * (tongue - 2).abs() as f32),
                    );
                    let half = h * 0.013;
                    draw_triangle(
                        vec2(cx + side - half, cy),
                        vec2(cx + side + half, cy),
                        vec2(cx + side + (lick - 0.5) * h * 0.02, cy - tall),
                        Color::new(1.0, 0.50, 0.16, 0.75),
                    );
                }
            }
        });
    });
}

pub(crate) fn scatter(k: u32, salt: u32) -> f32 {
    let mixed =
        (k.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B)).wrapping_mul(0xC2B2_AE35);
    ((mixed ^ (mixed >> 15)) & 0xFFFF) as f32 / 65535.0
}

pub(crate) fn embers(view: &View, m: &Match, tone: Color) {
    if still() {
        return;
    }
    let t = m.game_time as f32;
    additive(|| {
        for k in 0..EMBERS {
            let (a, b, c) = (scatter(k, 1), scatter(k, 2), scatter(k, 3));
            let near = 0.35 + 0.65 * c;
            let life = (b + t * (0.0011 + 0.0016 * a)).fract();
            let sway = (t * 0.018 + a * 40.0).sin() * 0.012;
            let across = (a + sway + t * 0.00035 * near).rem_euclid(1.0);
            let parallax = view.x(0.0) * near / view.width;
            let x = view.left + (across + parallax).rem_euclid(1.0) * view.width;
            let y = view.ground - life * view.height * 0.95;
            let size = view.height * (0.0022 + 0.0030 * near);
            let fade =
                (life * 9.0).min(1.0) * (1.0 - life) * (0.55 + 0.45 * (t * 0.2 + b * 50.0).sin());
            draw_rectangle(x, y, size, size, faded(tone, fade.max(0.0)));
        }
    });
}
