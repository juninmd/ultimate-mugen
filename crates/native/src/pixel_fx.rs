mod burst;
mod ground;
mod noise;
mod owl;
mod ramp;
mod travel;

use super::effects::FrameArt;
use serde_json::Value;
use std::sync::Arc;
use ume_engine::chardef::ImageData;

const CELL: f32 = 0.6;
const UPSCALE: usize = 2;
const MAX_SIZE: f32 = 160.0;
const MAX_LENGTH: f32 = 480.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Flavor {
    Flame,
    Crystal,
    Arc,
    Liquid,
    Stone,
    Gust,
    Radiant,
    Void,
}

impl Flavor {
    fn parse(name: &str) -> Flavor {
        match name {
            "fire" => Flavor::Flame,
            "ice" => Flavor::Crystal,
            "lightning" => Flavor::Arc,
            "water" => Flavor::Liquid,
            "earth" => Flavor::Stone,
            "wind" => Flavor::Gust,
            "dark" => Flavor::Void,
            _ => Flavor::Radiant,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Brush {
    pub flavor: Flavor,
    pub size: f32,
    pub length: f32,
    pub phase: f32,
}

type Field = fn(&Brush, f32, f32) -> f32;

struct Shape {
    field: Field,
    bounds: [f32; 4],
    body: [f32; 4],
}

fn shape(name: &str, b: &Brush) -> Shape {
    let (s, l) = (b.size, b.length);
    match name {
        "slash" => Shape {
            field: burst::slash,
            bounds: [-s * 1.5, -s * 1.5, s * 1.5, s * 1.5],
            body: [-s * 0.4, -s, s, s],
        },
        "charge" => Shape {
            field: burst::charge,
            bounds: [-s * 2.2, -s * 2.2, s * 2.2, s * 2.2],
            body: [-s, -s, s, s],
        },
        "orb" => Shape {
            field: travel::orb,
            bounds: [-s * 4.2, -s * 1.8, s * 1.8, s * 1.8],
            body: [-s * 0.8, -s * 0.8, s * 0.9, s * 0.8],
        },
        "beam" => Shape {
            field: travel::beam,
            bounds: [-s * 1.6, -s * 2.0, l + s * 1.8, s * 2.0],
            body: [0.0, -s, l, s],
        },
        "crescent" => Shape {
            field: travel::crescent,
            bounds: [-s * 1.9, -s * 1.3, s * 1.1, s * 1.3],
            body: [-s * 0.35, -s, s * 0.6, s],
        },
        "owl" => Shape {
            field: owl::owl,
            bounds: [-s * 3.2, -s * 1.7, s * 1.3, s * 1.7],
            body: [-s * 0.6, -s * 0.9, s, s * 0.9],
        },
        "wave" => Shape {
            field: ground::wave,
            bounds: [-s * 2.4, -s * 2.4, s * 1.8, s * 0.3],
            body: [-s, -s * 1.5, s * 1.1, 0.0],
        },
        "pillar" => Shape {
            field: ground::pillar,
            bounds: [-s * 2.4, -l * 1.12, s * 2.4, s * 0.4],
            body: [-s, -l, s, 0.0],
        },
        "ring" => Shape {
            field: ground::ring,
            bounds: [-s * 2.5, -s * 1.3, s * 2.5, s * 0.8],
            body: [-s, -s * 0.6, s, 0.0],
        },
        "vortex" => Shape {
            field: ground::vortex,
            bounds: [-s * 1.7, -l * 1.05, s * 1.7, s * 0.3],
            body: [-s, -l, s, 0.0],
        },
        "dust" => Shape {
            field: ground::dust,
            bounds: [-s * 2.4, -s * 1.7, s * 2.4, s * 0.3],
            body: [-s, -s, s, 0.0],
        },
        "bolt" => Shape {
            field: ground::bolt,
            bounds: [-s * 2.4, -l, s * 2.4, s * 0.5],
            body: [-s, -l, s, 0.0],
        },
        _ => Shape {
            field: burst::impact,
            bounds: [-s * 2.4, -s * 2.4, s * 2.4, s * 2.4],
            body: [-s * 0.6, -s * 0.6, s * 0.6, s * 0.6],
        },
    }
}

fn number(effect: &Value, key: &str, default: f32) -> f32 {
    effect
        .get(key)
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite())
        .map_or(default, |n| n as f32)
}

pub(super) fn is_pixel(effect: &Value) -> bool {
    effect.get("type").and_then(Value::as_str) == Some("pixel")
}

pub(super) fn render(effect: &Value, with_images: bool) -> FrameArt {
    let text = |key: &str| effect.get(key).and_then(Value::as_str).unwrap_or_default();
    let brush = Brush {
        flavor: Flavor::parse(text("element")),
        size: number(effect, "size", 18.0).clamp(2.0, MAX_SIZE),
        length: number(effect, "length", 110.0).clamp(4.0, MAX_LENGTH),
        phase: number(effect, "phase", 0.0).clamp(0.0, 1.0),
    };
    let Shape {
        field,
        bounds,
        body,
    } = shape(text("shape"), &brush);
    let ramp = ramp::pick(text("color"), brush.flavor);
    let [left, top] = [(bounds[0] / CELL).floor(), (bounds[1] / CELL).floor()];
    let columns = ((bounds[2] / CELL).ceil() - left).max(1.0) as usize;
    let rows = ((bounds[3] / CELL).ceil() - top).max(1.0) as usize;
    let (width, height) = (columns * UPSCALE, rows * UPSCALE);
    let image = with_images.then(|| {
        ImageData::lazy(width as u32, height as u32, move || {
            Arc::new(paint(field, &brush, &ramp, [left, top], columns, rows))
        })
    });
    let solid = !effect
        .get("nohit")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let boxes = if solid {
        vec![body.map(f32::round)]
    } else {
        vec![]
    };
    FrameArt {
        image,
        width: width as f32,
        height: height as f32,
        axis_x: -left * UPSCALE as f32,
        axis_y: -top * UPSCALE as f32,
        scale: CELL / UPSCALE as f32,
        hurt: boxes.clone(),
        hit: boxes,
    }
}

fn paint(
    field: Field,
    brush: &Brush,
    ramp: &ramp::Ramp,
    origin: [f32; 2],
    columns: usize,
    rows: usize,
) -> Vec<u8> {
    let opacity = ramp::opacity(brush.flavor);
    let stride = columns * UPSCALE * 4;
    let mut out = vec![0u8; stride * rows * UPSCALE];
    for row in 0..rows {
        let y = (origin[1] + row as f32 + 0.5) * CELL;
        let line = row * UPSCALE * stride;
        for column in 0..columns {
            let x = (origin[0] + column as f32 + 0.5) * CELL;
            let Some(color) = ramp::tone(ramp, &opacity, field(brush, x, y), column, row) else {
                continue;
            };
            for copy in 0..UPSCALE {
                let at = line + (column * UPSCALE + copy) * 4;
                out[at..at + 4].copy_from_slice(&color);
            }
        }
        for copy in 1..UPSCALE {
            out.copy_within(line..line + stride, line + copy * stride);
        }
    }
    out
}

#[cfg(test)]
#[path = "pixel_fx/tests.rs"]
mod tests;
