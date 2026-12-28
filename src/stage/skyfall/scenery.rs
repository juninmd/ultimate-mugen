use super::art::{get, Piece};
use super::{FLARE, STAR};
use crate::boss_arena::glow::{additive, faded, scatter, still, wave};
use crate::boss_arena::sky_window;
use crate::boss_arena::view::{Backdrop, View};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::Match;

const RUINS: Backdrop = Backdrop {
    height: 214.0,
    zoom_share: 0.70,
    drift: 0.58,
    lift: 1.0,
    sink: 16.0,
};
const STAR_AT: (f32, f32) = (0.5, 0.207);
const CHUNKS: u32 = 3;
const STREAKS: u32 = 26;

#[derive(Clone, Copy)]
pub(super) struct Fall {
    count: u32,
    size: f32,
    speed: f32,
    drift: f32,
    tone: Color,
    salt: u32,
    aside: f32,
}

pub(super) const FAR: Fall = Fall {
    count: 14,
    size: 26.0,
    speed: 0.0030,
    drift: 0.34,
    tone: Color::new(0.80, 0.62, 0.78, 1.0),
    salt: 40,
    aside: 1.0,
};
pub(super) const NEAR: Fall = Fall {
    count: 4,
    size: 60.0,
    speed: 0.0125,
    drift: 0.0,
    tone: Color::new(0.34, 0.24, 0.40, 1.0),
    salt: 60,
    aside: 0.12,
};

fn clock(m: &Match) -> f32 {
    if still() {
        0.0
    } else {
        m.game_time as f32
    }
}

pub(super) fn star(view: &View, m: &Match) {
    let window = sky_window(view, m.arena_half);
    let pulse = wave(m, 0.05, 0.0);
    let wrath = m.ordeal.as_ref().is_some_and(|ordeal| ordeal.rages());
    let heat = if wrath { 0.42 } else { 0.16 };
    additive(|| {
        glow(
            view.left + (STAR_AT.0 - window.x) / window.w * view.width,
            view.top + (STAR_AT.1 - window.y) / window.h * view.height,
            view.height * (0.22 + 0.05 * pulse),
            faded(STAR, heat + 0.14 * pulse),
        );
    });
}

pub(super) fn ruins(view: &View, m: &Match) {
    let sway = if still() {
        0.0
    } else {
        6.0 * (wave(m, 0.021, 0.0) - 0.5)
    };
    Backdrop {
        sink: RUINS.sink + sway,
        ..RUINS
    }
    .draw(view, get(Piece::Ruins));
}

pub(super) fn debris(view: &View, m: &Match, fall: Fall) {
    let Some(texture) = get(Piece::Debris) else {
        return;
    };
    let cell = texture.width() / CHUNKS as f32;
    let span = view.width + 2.0 * fall.size * view.scale;
    for k in 0..fall.count {
        let own = scatter(k, fall.salt);
        let pace = fall.speed * (0.7 + 0.6 * scatter(k, fall.salt + 1));
        let risen = own + clock(m) * pace;
        let lap = risen.floor() as u32;
        let size = fall.size * (0.55 + 0.7 * scatter(k, fall.salt + 2)) * view.scale;
        let spot = scatter(k + lap * 31, fall.salt + 3) * fall.aside;
        let spot = if k % 2 == 0 { spot } else { 1.0 - spot };
        let along = spot * span - view.camera_x * fall.drift * view.scale;
        let x = view.left - fall.size * view.scale + along.rem_euclid(span);
        let y = view.top + view.height - (view.height + 2.0 * size) * risen.fract() + size;
        draw_texture_ex(
            &texture,
            x - size / 2.0,
            y - size,
            fall.tone,
            DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                source: Some(Rect::new(
                    (k % CHUNKS) as f32 * cell,
                    0.0,
                    cell,
                    texture.height(),
                )),
                rotation: (own - 0.5) * 6.0 + clock(m) * (scatter(k, fall.salt + 4) - 0.5) * 0.05,
                ..Default::default()
            },
        );
    }
}

pub(super) fn rush(view: &View, m: &Match) {
    if still() {
        return;
    }
    additive(|| {
        for k in 0..STREAKS {
            let risen = scatter(k, 81) + clock(m) * (0.018 + 0.016 * scatter(k, 82));
            let x = view.left + scatter(k + risen.floor() as u32 * 17, 83) * view.width;
            let long = (30.0 + 60.0 * scatter(k, 84)) * view.scale;
            let y = view.top + (view.height + long) * (1.0 - risen.fract());
            let ink = faded(FLARE, 0.07 + 0.08 * scatter(k, 85));
            draw_line(x, y - long, x, y, 1.1 * view.scale, ink);
        }
    });
}
