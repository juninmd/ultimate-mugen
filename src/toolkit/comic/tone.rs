use super::hash;
use crate::gfx::*;
use crate::poly;
use crate::ui::Ui;
use std::cell::RefCell;
use std::f32::consts::TAU;

const TILE: usize = 256;
const PITCH: f32 = 16.0;
const TILE_VIRTUAL: f32 = 128.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dense {
    Top,
    Bottom,
}

thread_local! {
    static DOTS: RefCell<Option<Texture2D>> = const { RefCell::new(None) };
}

fn dot_pixels() -> Vec<u8> {
    let mut pixels = vec![255u8; TILE * TILE * 4];
    for y in 0..TILE {
        let strength = (y as f32 + 0.5) / TILE as f32;
        let radius = strength * PITCH * 0.72;
        for x in 0..TILE {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let near = |shift: f32| {
                let fold = |v: f32| (v + shift).rem_euclid(PITCH) - PITCH / 2.0;
                (fold(px).powi(2) + fold(py).powi(2)).sqrt()
            };
            let distance = near(0.0).min(near(PITCH / 2.0));
            pixels[(y * TILE + x) * 4 + 3] =
                ((radius - distance + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    pixels
}

fn dots() -> Texture2D {
    DOTS.with(|slot| {
        slot.borrow_mut()
            .get_or_insert_with(|| Texture2D::from_rgba8(TILE as u16, TILE as u16, &dot_pixels()))
            .clone()
    })
}

pub fn halftone(ui: &Ui, area: Rect, dense: Dense, color: Color) {
    let texture = dots();
    let mut x = area.x;
    while x < area.x + area.w {
        let wide = TILE_VIRTUAL.min(area.x + area.w - x);
        let source = Rect::new(0.0, 0.0, wide / TILE_VIRTUAL * TILE as f32, TILE as f32);
        let params = DrawTextureParams {
            source: Some(source),
            dest_size: Some(vec2(wide * ui.s, area.h * ui.s)),
            flip_y: dense == Dense::Top,
            linear: true,
            ..Default::default()
        };
        draw_texture_ex(&texture, ui.x(x), ui.y(area.y), color, params);
        x += TILE_VIRTUAL;
    }
}

pub fn focus_lines(
    ui: &Ui,
    (cx, cy): (f32, f32),
    clear: f32,
    count: usize,
    step: f32,
    color: Color,
) {
    let at = vec2(ui.x(cx), ui.y(cy));
    for i in 0..count {
        let seed = i as f32 + step * 31.0;
        let angle = (i as f32 + hash(seed)) * TAU / count as f32;
        let inner = clear * (0.8 + 0.7 * hash(seed + 7.0)) * ui.s;
        let width = (0.006 + 0.016 * hash(seed + 3.0)) * TAU / count as f32 * 24.0;
        let reach = 1600.0 * ui.s;
        let ray = |angle: f32, length: f32| at + vec2(angle.cos(), angle.sin()) * length;
        draw_triangle(
            ray(angle, inner),
            ray(angle - width, reach),
            ray(angle + width, reach),
            color,
        );
    }
}

pub fn sunburst(ui: &Ui, (cx, cy): (f32, f32), rays: usize, turn: f32, color: Color) {
    let at = vec2(ui.x(cx), ui.y(cy));
    let reach = 1700.0 * ui.s;
    let wedge = TAU / rays as f32;
    for i in 0..rays {
        let angle = i as f32 * wedge + turn;
        let edge = |angle: f32| at + vec2(angle.cos(), angle.sin()) * reach;
        draw_triangle(at, edge(angle), edge(angle + wedge * 0.5), color);
    }
}

pub fn rush(ui: &Ui, area: Rect, t: f32, heading: f32, color: Color) {
    for i in 0..18 {
        let seed = i as f32;
        let y = area.y + hash(seed) * area.h;
        let long = area.w * (0.25 + 0.4 * hash(seed + 5.0));
        let travel = area.w + long;
        let along =
            (t * area.w * (2.2 + 2.0 * hash(seed + 9.0)) + hash(seed + 2.0) * travel) % travel;
        let head = if heading > 0.0 {
            area.x - long + along
        } else {
            area.x + area.w - along
        };
        let thick = 2.0 + 5.0 * hash(seed + 4.0);
        let bar = [
            (head, y),
            (head + long, y - thick),
            (head + long, y + thick),
        ]
        .map(|(x, y)| vec2(ui.x(x), ui.y(y)));
        poly::solid(&bar, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dots_grow_from_nothing_to_a_nearly_solid_edge() {
        let pixels = dot_pixels();
        let covered = |rows: std::ops::Range<usize>| {
            let count = rows.len() * TILE;
            rows.flat_map(|y| (0..TILE).map(move |x| (y * TILE + x) * 4 + 3))
                .map(|i| pixels[i] as f32 / 255.0)
                .sum::<f32>()
                / count as f32
        };
        let (light, middle, dark) = (covered(0..32), covered(112..144), covered(224..256));
        assert!(
            light < 0.05 && light < middle && middle < dark && dark > 0.7,
            "{light} {middle} {dark}"
        );
    }

    #[test]
    fn two_tiles_side_by_side_show_no_seam() {
        let pixels = dot_pixels();
        for y in 0..TILE {
            let alpha = |x: usize| pixels[(y * TILE + x) * 4 + 3] as i32;
            assert!((alpha(0) - alpha(TILE - 1)).abs() <= 1, "row {y}");
        }
    }
}
