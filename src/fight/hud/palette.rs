use crate::gfx::{Color, Vec2};

const COLORBLIND_TINTS: [[f32; 3]; 2] = [[0.0, 0.447, 0.698], [0.902, 0.624, 0.0]];

pub(crate) fn side_tint(side: usize) -> [f32; 3] {
    let tweaks = crate::tweaks::current();
    if tweaks.colorblind {
        return COLORBLIND_TINTS[side.min(1)];
    }
    tweaks.tint(side)
}

const EXTRA_TINTS: [[f32; 3]; 2] = [[0.24, 1.0, 0.54], [0.72, 0.5, 1.0]];
const COLORBLIND_EXTRA: [[f32; 3]; 2] = [[0.0, 0.62, 0.451], [0.8, 0.475, 0.655]];

pub(crate) fn team_tint(team: usize) -> [f32; 3] {
    if team < 2 {
        return side_tint(team);
    }
    let k = (team - 2).min(1);
    if crate::tweaks::current().colorblind {
        COLORBLIND_EXTRA[k]
    } else {
        EXTRA_TINTS[k]
    }
}

pub(super) fn side_color(side: usize) -> Color {
    let [r, g, b] = side_tint(side);
    Color::new(r, g, b, 1.0)
}

pub(super) fn poly_pt(p: impl Fn(f32, f32) -> Vec2, x: f32, y: f32) -> Vec2 {
    p(x, y)
}
