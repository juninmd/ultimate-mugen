use super::art::{get, Piece};
use crate::boss_arena::glow::{additive, faded, scatter, still, wave};
use crate::boss_arena::view::{stamp, Backdrop, View, TEXELS};
use crate::gfx::*;
use crate::toolkit::glow::glow;
use ume_engine::matchs::Match;

const ORBS: Backdrop = Backdrop {
    height: 150.0,
    zoom_share: 0.15,
    drift: 0.10,
    lift: 0.30,
    sink: -66.0,
};
const STANDS: Backdrop = Backdrop {
    height: 176.0,
    zoom_share: 0.35,
    drift: 0.22,
    lift: 0.50,
    sink: -8.0,
};
const RUBBLE: Backdrop = Backdrop {
    height: 112.0,
    zoom_share: 0.72,
    drift: 0.60,
    lift: 1.0,
    sink: -10.0,
};
const PILLAR_DRIFT: f32 = 0.16;
const PILLAR_ZOOM_SHARE: f32 = 0.45;
const PILLAR_TALL: f32 = 262.0;
const PILLAR_SUNK: f32 = 150.0;
const PILLAR_FLAME: f32 = 0.045;
const FLAME: Color = Color::new(1.0, 0.86, 0.42, 1.0);
const ROCKS: u32 = 13;
const ROCK_CELL: f32 = 96.0;
const ROCK_ROOM: f32 = 1.3;

fn floating(shape: &Backdrop, view: &View, m: &Match, piece: Piece, swing: f32, speed: f32) {
    let sway = if still() {
        0.0
    } else {
        (m.game_time as f32 * speed).sin() * swing
    };
    Backdrop {
        sink: shape.sink + sway,
        ..*shape
    }
    .draw(view, get(piece));
}

pub(super) fn orbs(view: &View, m: &Match) {
    floating(&ORBS, view, m, Piece::Orbs, 5.0, 0.013);
}

pub(super) fn stands(view: &View, m: &Match) {
    floating(&STANDS, view, m, Piece::Stands, 3.0, 0.021);
}

pub(super) fn rubble(view: &View) {
    RUBBLE.draw(view, get(Piece::Rubble));
}

pub(super) fn pillar(view: &View, m: &Match) {
    let Some(texture) = get(Piece::Pillar) else {
        return;
    };
    let scale = view.scale * view.zoom / (1.0 + (view.zoom - 1.0) * PILLAR_ZOOM_SHARE);
    let left_of_clock = m.timer as f32 / m.round_ticks.max(1) as f32;
    let sunk = (1.0 - left_of_clock.clamp(0.0, 1.0)) * PILLAR_SUNK;
    let tall = PILLAR_TALL * scale;
    let wide = tall * texture.width() / texture.height();
    let x = view.middle - view.camera_x * PILLAR_DRIFT * scale - wide / 2.0;
    if !view.shows(x - tall * 0.3, x + wide + tall * 0.3) {
        return;
    }
    let y = view.rest + (view.ground - view.rest) * 0.8 - tall + sunk * scale;
    let (cx, cy) = (x + wide / 2.0, y + tall * PILLAR_FLAME);
    let flicker = 0.6 * wave(m, 0.17, 0.0) + 0.4 * wave(m, 0.39, 1.3);
    additive(|| glow(cx, cy, tall * (0.20 + 0.03 * flicker), faded(FLAME, 0.45)));
    stamp(&texture, x, y, wide, tall, None, false, WHITE);
    additive(|| {
        glow(
            cx,
            cy,
            tall * (0.055 + 0.012 * flicker),
            faded(FLAME, 0.5 + 0.4 * flicker),
        )
    });
}

pub(super) fn rocks(view: &View, m: &Match) {
    let Some(texture) = get(Piece::Rocks) else {
        return;
    };
    let t = if still() { 0.0 } else { m.game_time as f32 };
    let cells = (texture.width() / ROCK_CELL) as u32;
    let span = view.width * ROCK_ROOM;
    for k in 0..ROCKS {
        let (a, b, c) = (scatter(k, 11), scatter(k, 12), scatter(k, 13));
        let near = 0.55 + 0.35 * c;
        let drift = view.camera_x * near * view.scale - t * 0.05 * near * view.scale;
        let size = ROCK_CELL / TEXELS * (0.35 + 0.45 * b) * view.scale;
        let x = view.left - size + (a * span - drift).rem_euclid(span);
        let bob = (t * (0.010 + 0.012 * b) + a * 40.0).sin() * 6.0 * view.scale;
        let y = view.ground - (40.0 + 330.0 * b) * view.scale + bob;
        if !view.shows(x, x + size) || y < view.top - size {
            continue;
        }
        let source = Rect::new((k % cells) as f32 * ROCK_CELL, 0.0, ROCK_CELL, ROCK_CELL);
        draw_texture_ex(
            &texture,
            x,
            y,
            Color::new(0.80, 0.78, 0.92, 0.92),
            DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                source: Some(source),
                rotation: (t * 0.004 * (a - 0.5)) + a * 6.0,
                linear: true,
                ..Default::default()
            },
        );
    }
}
