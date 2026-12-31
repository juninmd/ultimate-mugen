use crate::gfx::*;
use crate::poly;
use std::f32::consts::{PI, TAU};

pub(super) fn arc(center: Vec2, radii: (f32, f32), from: f32, to: f32, color: Color) {
    if to <= from {
        return;
    }
    let steps = (poly::facets(radii.1) as f32 * (to - from) / TAU)
        .ceil()
        .max(3.0) as usize;
    let mut mesh = Mesh {
        vertices: Vec::with_capacity(steps * 2 + 2),
        indices: Vec::with_capacity(steps * 6),
        texture: None,
    };
    for step in 0..=steps {
        let way = Vec2::from_angle(from + (to - from) * step as f32 / steps as f32);
        for radius in [radii.0, radii.1] {
            let at = center + way * radius;
            mesh.vertices
                .push(Vertex::new(at.x, at.y, 0.0, 0.0, 0.0, color));
        }
        if step > 0 {
            let i = step as u16 * 2;
            mesh.indices.extend([i - 2, i - 1, i + 1, i - 2, i + 1, i]);
        }
    }
    draw_mesh(&mesh);
}

pub(super) fn haze(center: Vec2, radius: f32, color: Color, alpha: f32) {
    let stops = [
        (0.0, alpha),
        (0.72, alpha * 0.92),
        (0.82, alpha * 0.6),
        (1.0, 0.0),
    ]
    .map(|(at, a)| (at, poly::with_a(color, a)));
    draw_radial_gradient(center.x, center.y, radius, 48, &stops);
}

pub(super) fn spark(center: Vec2, radius: f32, color: Color, alpha: f32) {
    let blend = current_blend();
    set_blend(Blend::Add);
    let stops = [(0.0, alpha), (0.45, alpha * 0.55), (1.0, 0.0)]
        .map(|(at, a)| (at, poly::with_a(color, a)));
    draw_radial_gradient(center.x, center.y, radius, 40, &stops);
    set_blend(blend);
}

pub(super) fn sunburst(center: Vec2, radii: [f32; 2], turn: f32, color: Color) {
    const RAYS: u16 = 14;
    let mut mesh = Mesh {
        vertices: Vec::with_capacity(RAYS as usize * 3),
        indices: (0..RAYS * 3).collect(),
        texture: None,
    };
    for ray in 0..RAYS {
        let angle = turn + f32::from(ray) * TAU / f32::from(RAYS);
        let long = if ray % 2 == 0 {
            radii[1]
        } else {
            radii[1] * 0.8
        };
        for (lean, radius, alpha) in [
            (-0.13, radii[0], color.a),
            (0.13, radii[0], color.a),
            (0.0, long, 0.0),
        ] {
            let at = center + Vec2::from_angle(angle + lean) * radius;
            mesh.vertices.push(Vertex::new(
                at.x,
                at.y,
                0.0,
                0.0,
                0.0,
                poly::with_a(color, alpha),
            ));
        }
    }
    draw_mesh(&mesh);
}

pub(super) fn padlock(center: Vec2, size: f32, color: Color) {
    let (w, h) = (size, size * 0.78);
    arc(
        center - vec2(0.0, size * 0.18),
        (size * 0.26, size * 0.42),
        PI,
        TAU,
        color,
    );
    poly::solid(
        &poly::chamfer(
            center.x - w / 2.0,
            center.y - size * 0.12,
            w,
            h,
            size * 0.14,
        ),
        color,
    );
    poly::circle(
        center + vec2(0.0, size * 0.24),
        size * 0.13,
        Color::new(0.05, 0.03, 0.12, 1.0),
    );
}
