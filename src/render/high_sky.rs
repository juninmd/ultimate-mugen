use super::Gfx;
use crate::gfx::*;
use crate::stages::{illustration_layout, Stage, StageArt};
use ume_engine::chardef::ImageData;
use ume_engine::matchs::Match;

const BLEND: f32 = 70.0;
const DEEPENS_OVER: f32 = 620.0;
const ZENITH: [f32; 3] = [0.03, 0.06, 0.2];
const UNKNOWN: [f32; 3] = [0.3, 0.42, 0.66];
const SAMPLED_ROWS: usize = 4;
const SAMPLED_COLUMNS: usize = 64;
const BANDS: usize = 6;
const CLOUD_SPACING: [f32; 2] = [170.0, 74.0];
const CLOUD_DEPTH: f32 = 0.55;
const PUFFS: i32 = 6;
const PUFF_CORE: f32 = 0.55;
const PUFF_SIDES: usize = 12;
const STARS: u32 = 48;

#[derive(Default)]
pub struct HighSky {
    horizon: Option<(u64, [f32; 3])>,
}

impl HighSky {
    pub fn draw(&mut self, g: &Gfx, m: &Match, stage: &Stage, shy: f32) {
        if m.sky_lift <= 0.0 {
            return;
        }
        let edge = top_edge(m, &stage.art, shy);
        if edge <= 0.0 {
            return;
        }
        let horizon = self.horizon(&stage.art);
        gradient(g, m, edge, horizon);
        stars(g, m, edge);
        clouds(g, m, edge, horizon);
    }

    fn horizon(&mut self, art: &StageArt) -> [f32; 3] {
        let Some(image) = backdrop(art) else {
            return UNKNOWN;
        };
        if let Some((id, colour)) = self.horizon {
            if id == image.id {
                return colour;
            }
        }
        let colour = top_colour(image).unwrap_or(UNKNOWN);
        self.horizon = Some((image.id, colour));
        colour
    }
}

fn backdrop(art: &StageArt) -> Option<&ImageData> {
    match art {
        StageArt::Illustrated { image, .. } => Some(image),
        StageArt::Procedural { back, .. } => back.first().map(|layer| &*layer.image),
        StageArt::Mugen(bg) => bg
            .stage
            .layers
            .iter()
            .filter(|l| l.layer != 1)
            .find_map(|l| bg.images.get(&l.sprite))
            .map(|image| &**image),
    }
}

fn top_edge(m: &Match, art: &StageArt, shy: f32) -> f32 {
    let rise = (m.stage.bound_high.min(0.0) - m.camera.y).min(0.0);
    match art {
        StageArt::Illustrated { image, span, .. } => {
            let top_ground = m.stage.zoffset - m.stage.bound_high.min(0.0);
            let bottom_ground = m.stage.zoffset - m.stage.bound_low.max(0.0);
            let fitted = (top_ground / 0.85)
                .max((m.view_h - bottom_ground) / 0.15)
                .max(m.view_h);
            let reach = m.stage.bound_left.abs().max(m.stage.bound_right.abs());
            let (h, _, _) = illustration_layout(
                *span,
                image.w as f32 / image.h as f32,
                fitted,
                m.view_w,
                m.camera.x,
                reach,
            );
            m.stage.zoffset - m.camera.y - h * 0.85 + shy
        }
        StageArt::Procedural { back, .. } => {
            shy + rise * back.first().map_or(0.0, |layer| layer.dy)
        }
        StageArt::Mugen(bg) => {
            shy + rise
                * bg.stage
                    .layers
                    .first()
                    .map_or(0.0, |layer| layer.delta[1].clamp(0.0, 1.0))
        }
    }
}

fn top_colour(image: &ImageData) -> Option<[f32; 3]> {
    let (w, rows) = (image.w as usize, (image.h as usize).min(SAMPLED_ROWS));
    let pixels = image.rgba();
    let step = (w / SAMPLED_COLUMNS).max(1);
    let (mut sum, mut weight) = ([0.0f32; 3], 0.0f32);
    for row in 0..rows {
        for x in (0..w).step_by(step) {
            let at = (row * w + x) * 4;
            let Some(px) = pixels.get(at..at + 4) else {
                continue;
            };
            let a = f32::from(px[3]) / 255.0;
            weight += a;
            for (total, c) in sum.iter_mut().zip(px) {
                *total += f32::from(*c) / 255.0 * a;
            }
        }
    }
    (weight > 1.0).then(|| sum.map(|c| c / weight))
}

fn colour_at(horizon: [f32; 3], altitude: f32) -> [f32; 3] {
    let k = (altitude / DEEPENS_OVER).clamp(0.0, 1.0);
    let k = k * (2.0 - k) * 0.9;
    std::array::from_fn(|i| horizon[i] + (ZENITH[i] - horizon[i]) * k)
}

fn paint(rgb: [f32; 3], a: f32) -> Color {
    Color::new(rgb[0], rgb[1], rgb[2], a)
}

fn gradient(g: &Gfx, m: &Match, edge: f32, horizon: [f32; 3]) {
    let s = g.view_scale;
    let solid = edge.min(m.view_h);
    let mut stops = [(0.0, 0.0); BANDS + 2];
    for (k, stop) in stops.iter_mut().take(BANDS + 1).enumerate() {
        *stop = (solid * k as f32 / BANDS as f32, 1.0);
    }
    stops[BANDS + 1] = (edge + BLEND, 0.0);
    let mut vertices = Vec::with_capacity(stops.len() * 2);
    let mut indices = Vec::with_capacity((stops.len() - 1) * 6);
    for (k, (y, a)) in stops.iter().enumerate() {
        let c = paint(colour_at(horizon, edge - y), *a);
        for x in [-2.0, m.view_w + 2.0] {
            vertices.push(Vertex::new(g.ox + x * s, g.oy + y * s, 0.0, 0.0, 0.0, c));
        }
        if k > 0 {
            let b = (k * 2) as u16;
            indices.extend([b - 2, b - 1, b, b - 1, b + 1, b]);
        }
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263))
        ^ seed.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

fn stars(g: &Gfx, m: &Match, edge: f32) {
    let s = g.view_scale;
    for n in 0..STARS {
        let x = hash(n as i32, 1, 11) * m.view_w;
        let y = hash(n as i32, 2, 11) * m.view_h * 1.4 + (edge - DEEPENS_OVER) * 0.25;
        let height = ((edge - y - DEEPENS_OVER * 0.45) / DEEPENS_OVER).clamp(0.0, 1.0);
        if height <= 0.0 || y < 0.0 {
            continue;
        }
        let twinkle = 0.7 + 0.3 * (m.bg_time as f32 * 0.05 + n as f32).sin();
        let size = (0.5 + hash(n as i32, 3, 11) * 0.7) * s;
        draw_rectangle(
            g.ox + x * s,
            g.oy + y * s,
            size,
            size,
            Color::new(1.0, 1.0, 1.0, height * twinkle),
        );
    }
}

fn clouds(g: &Gfx, m: &Match, edge: f32, horizon: [f32; 3]) {
    let [wide, tall] = CLOUD_SPACING;
    let base = edge * CLOUD_DEPTH;
    let across = m.camera.x * CLOUD_DEPTH - m.bg_time as f32 * 0.12;
    let (first, last) = (
        ((base - m.view_h) / tall).floor().max(0.0) as i32,
        (base / tall).ceil() as i32,
    );
    let (left, right) = (
        (across / wide).floor() as i32 - 1,
        ((across + m.view_w) / wide).ceil() as i32,
    );
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    for row in first..=last {
        for column in left..=right {
            if hash(column, row, 5) < 0.35 {
                continue;
            }
            let x = (column as f32 + hash(column, row, 6)) * wide - across;
            let y = base - (row as f32 + 0.3 + hash(column, row, 7) * 0.5) * tall;
            let above = edge - y;
            let a = 0.62
                * ((above - 20.0) / 60.0).clamp(0.0, 1.0)
                * (1.0 - above / (DEEPENS_OVER * 1.8)).clamp(0.3, 1.0);
            if a <= 0.01 {
                continue;
            }
            let sky = colour_at(horizon, above);
            let lit = |glow: f32| {
                std::array::from_fn(|i| sky[i] + ((horizon[i] + 1.0) * 0.5 - sky[i]) * glow)
            };
            let size = 0.6 + 0.6 * hash(column, row, 10);
            for puff in 0..PUFFS {
                let from_middle = (puff as f32 - (PUFFS - 1) as f32 * 0.5) / PUFFS as f32 * 2.0;
                let r = (30.0 - 15.0 * from_middle * from_middle
                    + 8.0 * hash(column * 7 + puff, row, 8))
                    * size;
                let at = [x + from_middle * 62.0 * size, y - (r * 0.35 - 6.0)];
                blob(
                    g,
                    &mut vertices,
                    &mut indices,
                    at,
                    r,
                    [paint(lit(0.75), a), paint(lit(0.3), a)],
                );
            }
        }
    }
    if !indices.is_empty() {
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: None,
        });
    }
}

fn blob(
    g: &Gfx,
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u16>,
    at: [f32; 2],
    r: f32,
    [crown, belly]: [Color; 2],
) {
    let s = g.view_scale;
    let first = vertices.len() as u16;
    let shade = |up: f32, a: f32| {
        let k = (up * 0.5 + 0.5).clamp(0.0, 1.0);
        let mix = |low: f32, high: f32| low + (high - low) * k;
        Color::new(
            mix(belly.r, crown.r),
            mix(belly.g, crown.g),
            mix(belly.b, crown.b),
            crown.a * a,
        )
    };
    let mut place = |x: f32, y: f32, c: Color| {
        vertices.push(Vertex::new(
            g.ox + (at[0] + x) * s,
            g.oy + (at[1] + y) * s,
            0.0,
            0.0,
            0.0,
            c,
        ))
    };
    place(0.0, 0.0, shade(0.0, 1.0));
    let sides = PUFF_SIDES as u16;
    for k in 0..PUFF_SIDES {
        let (sin, cos) = (k as f32 / PUFF_SIDES as f32 * std::f32::consts::TAU).sin_cos();
        let (x, y) = (cos * r, sin * r * 0.55);
        place(x * PUFF_CORE, y * PUFF_CORE, shade(-sin * PUFF_CORE, 0.8));
        place(x, y, shade(-sin, 0.0));
    }
    for k in 0..sides {
        let (core, next) = (first + 1 + k * 2, first + 1 + (k + 1) % sides * 2);
        indices.extend([
            first,
            core,
            next,
            core,
            core + 1,
            next,
            core + 1,
            next + 1,
            next,
        ]);
    }
}

#[cfg(test)]
#[path = "high_sky_tests.rs"]
mod tests;
