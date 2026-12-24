use super::view::{stamp, View, TEXELS};
use crate::gfx::*;
use crate::power_arena::draw_platform;

const FLOOR_LIP: f32 = 14.0;
const FLOOR_TILE: f32 = 554.0;
const FLOOR_DEEP: f32 = 128.0;
const EDGE_WIDTH: f32 = 140.0;
const EDGE_SOLID: f32 = 110.0;

pub(crate) fn floor(
    view: &View,
    half: f32,
    tile: Option<Texture2D>,
    edge: Option<Texture2D>,
    abyss: Color,
) {
    let (start, end) = (EDGE_SOLID - half, half - EDGE_SOLID);
    let top = view.y(-FLOOR_LIP);
    let under = view.y(FLOOR_DEEP - FLOOR_LIP);
    let (Some(tile), Some(edge)) = (tile, edge) else {
        draw_platform(
            view.x(-half),
            view.ground,
            half * 2.0 * view.scale,
            FLOOR_DEEP * view.scale,
        );
        return;
    };
    let deep = FLOOR_DEEP * view.scale;
    let mut left = start;
    while left < end {
        let width = FLOOR_TILE.min(end - left);
        if view.shows(view.x(left), view.x(left + width)) {
            let source = Rect::new(0.0, 0.0, width * TEXELS, FLOOR_DEEP * TEXELS);
            stamp(
                &tile,
                view.x(left),
                top,
                width * view.scale,
                deep,
                Some(source),
                false,
                WHITE,
            );
        }
        left += width;
    }
    for (x, flip) in [(end, false), (start - EDGE_WIDTH, true)] {
        if view.shows(view.x(x), view.x(x + EDGE_WIDTH)) {
            stamp(
                &edge,
                view.x(x),
                top,
                EDGE_WIDTH * view.scale,
                deep,
                None,
                flip,
                WHITE,
            );
        }
    }
    let bottom = view.top + view.height;
    if under < bottom {
        draw_rectangle(
            view.x(start),
            under,
            (end - start) * view.scale,
            bottom - under,
            abyss,
        );
    }
}
