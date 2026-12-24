use super::art::{get, Piece};
use super::view::{stamp, View, TEXELS};
use crate::gfx::*;
use crate::power_arena::draw_platform;
use ume_engine::matchs::ArenaPlatform;

const SLAB_LIP: f32 = 7.0;
const SLAB_DEEP: f32 = 44.0;
const SLAB_CAP: f32 = 40.0;
const SLAB_SPAN: f32 = 80.0;
const CHAIN_WIDTH: f32 = 16.0;
const CHAIN_INSET: f32 = 11.0;
const CHAIN_TONE: Color = Color::new(0.5, 0.42, 0.52, 0.6);

pub(super) fn chains(view: &View, &(left, right, top): &ArenaPlatform) {
    let Some(texture) = get(Piece::Chain) else {
        return;
    };
    let length = texture.height() / TEXELS;
    for x in [left + CHAIN_INSET, right - CHAIN_INSET - CHAIN_WIDTH] {
        let (sx, width) = (view.x(x), CHAIN_WIDTH * view.scale);
        if !view.shows(sx, sx + width) {
            continue;
        }
        let mut y = view.y(top);
        while y > view.top {
            y -= length * view.scale;
            stamp(
                &texture,
                sx,
                y,
                width,
                length * view.scale,
                None,
                false,
                CHAIN_TONE,
            );
        }
    }
}

pub(crate) fn slab(view: &View, &(left, right, top): &ArenaPlatform, texture: Option<&Texture2D>) {
    let (sx, sy) = (view.x(left), view.y(top - SLAB_LIP));
    if !view.shows(sx, view.x(right)) || sy > view.top + view.height {
        return;
    }
    let Some(texture) = texture else {
        draw_platform(
            sx,
            view.y(top),
            (right - left) * view.scale,
            SLAB_DEEP * 0.5 * view.scale,
        );
        return;
    };
    let mut part = |x: f32, from: f32, width: f32| {
        let source = Rect::new(from * TEXELS, 0.0, width * TEXELS, SLAB_DEEP * TEXELS);
        stamp(
            texture,
            view.x(x),
            sy,
            width * view.scale,
            SLAB_DEEP * view.scale,
            Some(source),
            false,
            WHITE,
        );
    };
    part(left, 0.0, SLAB_CAP);
    let mut x = left + SLAB_CAP;
    while x < right - SLAB_CAP {
        part(x, SLAB_CAP, SLAB_SPAN);
        x += SLAB_SPAN;
    }
    part(right - SLAB_CAP, SLAB_CAP + SLAB_SPAN, SLAB_CAP);
}
