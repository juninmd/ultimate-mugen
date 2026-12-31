use crate::boss_arena::glow::faded;
use crate::gfx::*;
use crate::poly;

pub(crate) fn petal(
    base: Vec2,
    way: Vec2,
    long: f32,
    wide: f32,
    tones: (Color, Color),
    alpha: f32,
) {
    let side = vec2(-way.y, way.x) * wide;
    let belly = base + way * long * 0.55;
    let tip = base + way * long;
    let hull = [
        base,
        base + way * long * 0.22 + side * 0.72,
        belly + side,
        tip,
        belly - side,
        base + way * long * 0.22 - side * 0.72,
    ];
    let (core, rim) = tones;
    for k in 1..5 {
        let shade = if k < 3 { core } else { rim };
        draw_triangle(hull[0], hull[k], hull[k + 1], faded(shade, alpha));
    }
    poly::outline(&hull, wide * 0.10, faded(rim, alpha * 0.8));
    draw_line(
        base.x,
        base.y,
        tip.x,
        tip.y,
        wide * 0.09,
        faded(WHITE, alpha * 0.6),
    );
}
