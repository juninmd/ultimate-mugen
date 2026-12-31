use super::weather::Climate;
use crate::app::App;
use crate::gfx::*;
use crate::render::PlacedSprite;

const REFLECTED: f32 = 0.15;
const SQUASHED: f32 = 0.42;
const SLICES: usize = 4;

pub(super) fn shadow(app: &App, (x, y): (f32, f32), tall: f32) {
    let ui = &app.ui;
    for (spread, strength) in [(0.36, 0.16), (0.27, 0.2), (0.17, 0.2)] {
        draw_ellipse_segments(
            ui.x(x),
            ui.y(y),
            tall * spread * ui.s,
            tall * spread * 0.17 * ui.s,
            0.0,
            28,
            Color::new(0.0, 0.0, 0.02, strength),
        );
    }
}

pub(super) fn reflection(sprite: &PlacedSprite, floor: f32, tint: Color) {
    let feet = sprite.at.y + sprite.size.y;
    let top = floor + (floor - feet) * SQUASHED;
    let (wide, tall) = (sprite.size.x, sprite.size.y * SQUASHED);
    for slice in 0..SLICES {
        let (from, to) = (
            slice as f32 / SLICES as f32,
            (slice as f32 + 1.0) / SLICES as f32,
        );
        let band = [
            vec2(sprite.at.x, top + tall * from),
            vec2(sprite.at.x + wide, top + tall * from),
            vec2(sprite.at.x + wide, top + tall * to),
            vec2(sprite.at.x, top + tall * to),
        ];
        set_clip(Some(&band));
        let strength = REFLECTED * (1.0 - from);
        let params = DrawTextureParams {
            dest_size: Some(vec2(wide, tall)),
            flip_y: true,
            ..sprite.params()
        };
        sprite.tex.draw(
            sprite.at.x,
            top,
            Color::new(tint.r, tint.g, tint.b, strength),
            params,
        );
    }
    set_clip(None);
}

pub(super) fn rim(sprite: &PlacedSprite, climate: &Climate, width: f32, strength: f32) {
    let color = Color::new(climate.rim.r, climate.rim.g, climate.rim.b, strength);
    sprite.silhouette(-width, -width * 0.6, color);
    sprite.silhouette(width, -width * 0.6, color);
}
