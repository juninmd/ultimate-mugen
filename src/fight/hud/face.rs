use super::portrait_thumb;
use crate::gfx::*;
use crate::render::Gfx;
use ume_engine::fighter::Fighter;

pub(super) const SIZE: f32 = 31.0;

fn contain(image: (f32, f32), side: f32) -> (f32, f32) {
    let scale = (side / image.0).min(side / image.1);
    (image.0 * scale, image.1 * scale)
}

pub(super) fn draw<P: Fn(f32, f32) -> Vec2>(
    p: &P,
    g: &mut Gfx,
    s: f32,
    f: &Fighter,
    at: (f32, f32),
    side: usize,
) {
    let Some((sprite, image, full)) =
        crate::model3d::hud_portrait(&f.def).or_else(|| f.def.portrait_pick())
    else {
        return;
    };
    let image = portrait_thumb::fit(&image);
    let texture = g.texture(&image, sprite.scale >= 0.99);
    let (w, h) = contain((image.w as f32, image.h as f32), SIZE);
    let corner = p(at.0 + (SIZE - w) / 2.0, at.1 + (SIZE - h) / 2.0);
    let tint = if f.alive {
        WHITE
    } else {
        Color::new(0.35, 0.32, 0.42, 1.0)
    };
    let params = DrawTextureParams {
        dest_size: Some(vec2(w * s, h * s)),
        flip_x: side == 1 && !full,
        ..Default::default()
    };
    draw_texture_ex(&texture, corner.x, corner.y, tint, params);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_portrait_of_any_shape_is_shown_whole() {
        for image in [(25.0, 25.0), (120.0, 140.0), (300.0, 80.0)] {
            let (w, h) = contain(image, SIZE);
            assert!(
                w <= SIZE + 0.01 && h <= SIZE + 0.01 && w.max(h) >= SIZE - 0.01,
                "{image:?}"
            );
        }
    }
}
