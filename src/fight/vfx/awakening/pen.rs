use crate::gfx::*;

pub(in crate::fight::vfx) type Rgb = [f32; 3];

pub(in crate::fight::vfx) const WHITE: Rgb = [1.0, 1.0, 1.0];

pub(in crate::fight::vfx) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

pub(in crate::fight::vfx) fn shade(c: Rgb, k: f32) -> Rgb {
    c.map(|v| (v * k).clamp(0.0, 1.0))
}

pub(in crate::fight::vfx) fn polar(angle: f32, radius: f32) -> Vec2 {
    vec2(angle.cos() * radius, angle.sin() * radius)
}

pub(in crate::fight::vfx) fn hash(seed: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

pub(in crate::fight::vfx) struct Pen {
    mesh: Mesh,
    origin: Vec2,
    scale: Vec2,
    fade: f32,
}

impl Pen {
    pub fn new(origin: Vec2, scale: f32, fade: f32) -> Self {
        Pen::facing(origin, vec2(scale, scale), fade)
    }

    pub fn facing(origin: Vec2, scale: Vec2, fade: f32) -> Self {
        let mesh = Mesh {
            vertices: Vec::with_capacity(1024),
            indices: Vec::with_capacity(2048),
            texture: None,
        };
        Pen {
            mesh,
            origin,
            scale,
            fade,
        }
    }

    fn vertex(&mut self, at: Vec2, color: Rgb, alpha: f32) -> u16 {
        let p = self.origin + at * self.scale;
        let color = Color::new(
            color[0],
            color[1],
            color[2],
            (alpha * self.fade).clamp(0.0, 1.0),
        );
        self.mesh
            .vertices
            .push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, color));
        (self.mesh.vertices.len() - 1) as u16
    }

    pub fn tri(&mut self, points: [Vec2; 3], colors: [Rgb; 3], alphas: [f32; 3]) {
        let [a, b, c] = [0, 1, 2].map(|i| self.vertex(points[i], colors[i], alphas[i]));
        self.mesh.indices.extend([a, b, c]);
    }

    pub fn quad(&mut self, points: [Vec2; 4], colors: [Rgb; 4], alphas: [f32; 4]) {
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| self.vertex(points[i], colors[i], alphas[i]));
        self.mesh.indices.extend([a, b, c, a, c, d]);
    }

    pub fn fan(&mut self, points: &[Vec2], color: Rgb, alpha: f32) {
        let ids: Vec<u16> = points
            .iter()
            .map(|p| self.vertex(*p, color, alpha))
            .collect();
        for pair in ids[1..].windows(2) {
            self.mesh.indices.extend([ids[0], pair[0], pair[1]]);
        }
    }

    pub fn stroke(&mut self, from: Vec2, to: Vec2, widths: [f32; 2], color: Rgb, alphas: [f32; 2]) {
        let along = (to - from).normalize_or_zero();
        let side = vec2(-along.y, along.x) * 0.5;
        self.quad(
            [
                from - side * widths[0],
                from + side * widths[0],
                to + side * widths[1],
                to - side * widths[1],
            ],
            [color; 4],
            [alphas[0], alphas[0], alphas[1], alphas[1]],
        );
    }

    pub fn path(&mut self, points: &[Vec2], width: f32, color: Rgb, alpha: f32) {
        for pair in points.windows(2) {
            self.stroke(pair[0], pair[1], [width; 2], color, [alpha; 2]);
        }
    }

    pub fn outline(&mut self, points: &[Vec2], width: f32, color: Rgb, alpha: f32) {
        self.path(points, width, color, alpha);
        if let [first, .., last] = points {
            self.stroke(*last, *first, [width; 2], color, [alpha; 2]);
        }
    }

    pub fn arc(
        &mut self,
        center: Vec2,
        radii: Vec2,
        span: [f32; 2],
        width: f32,
        color: Rgb,
        alphas: [f32; 2],
    ) {
        let steps = (((span[1] - span[0]).abs() * 6.0) as usize).clamp(3, 40);
        let mut last = None;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (sin, cos) = (span[0] + (span[1] - span[0]) * t).sin_cos();
            let at = center + vec2(cos * radii.x, sin * radii.y);
            let side = vec2(cos * radii.y, sin * radii.x).normalize_or_zero() * width * 0.5;
            let alpha = alphas[0] + (alphas[1] - alphas[0]) * t;
            let (inner, outer) = (
                self.vertex(at - side, color, alpha),
                self.vertex(at + side, color, alpha),
            );
            if let Some((a, b)) = last {
                self.mesh.indices.extend([a, b, outer, a, outer, inner]);
            }
            last = Some((inner, outer));
        }
    }

    pub fn ring(&mut self, center: Vec2, radius: f32, width: f32, color: Rgb, alpha: f32) {
        self.arc(
            center,
            vec2(radius, radius),
            [0.0, std::f32::consts::TAU],
            width,
            color,
            [alpha; 2],
        );
    }

    pub fn disc(&mut self, center: Vec2, radii: Vec2, colors: [Rgb; 2], alphas: [f32; 2]) {
        let steps = if radii.x.max(radii.y) > 120.0 { 60 } else { 24 };
        let middle = self.vertex(center, colors[0], alphas[0]);
        let rim: Vec<u16> = (0..steps)
            .map(|i| {
                let angle = i as f32 / steps as f32 * std::f32::consts::TAU;
                self.vertex(
                    center + vec2(angle.cos() * radii.x, angle.sin() * radii.y),
                    colors[1],
                    alphas[1],
                )
            })
            .collect();
        for i in 0..steps {
            self.mesh
                .indices
                .extend([middle, rim[i], rim[(i + 1) % steps]]);
        }
    }

    pub fn crescent(&mut self, center: Vec2, radius: f32, bite: Vec2, color: Rgb, alpha: f32) {
        const STEPS: usize = 18;
        let lean = bite.y.atan2(bite.x);
        let half = std::f32::consts::FRAC_PI_2 * 1.25;
        let edge = |i: usize, inner: bool| {
            let t = i as f32 / STEPS as f32 * 2.0 - 1.0;
            let angle = lean + std::f32::consts::PI + t * half;
            let depth = if inner {
                bite.length() * (1.0 - t * t)
            } else {
                0.0
            };
            center + polar(angle, radius - depth)
        };
        for i in 0..STEPS {
            self.quad(
                [
                    edge(i, false),
                    edge(i + 1, false),
                    edge(i + 1, true),
                    edge(i, true),
                ],
                [color; 4],
                [alpha, alpha, alpha * 0.55, alpha * 0.55],
            );
        }
    }

    pub fn blade(&mut self, base: Vec2, tip: Vec2, width: f32, colors: [Rgb; 2], alpha: f32) {
        let along = tip - base;
        let side = vec2(-along.y, along.x).normalize_or_zero() * width * 0.5;
        let shoulder = base + along * 0.72;
        self.fan(
            &[base - side * 0.6, shoulder - side, tip, shoulder, base],
            colors[0],
            alpha,
        );
        self.fan(
            &[base + side * 0.6, base, shoulder, tip, shoulder + side],
            colors[1],
            alpha,
        );
    }

    pub fn keep_within(&mut self, center: Vec2, radius: f32) {
        for vertex in &mut self.mesh.vertices {
            let away = vec2(vertex.position.x, vertex.position.y).distance(center) / radius;
            vertex.color[3] =
                (f32::from(vertex.color[3]) * ((1.0 - away) * 5.0).clamp(0.0, 1.0)) as u8;
        }
    }

    pub fn flush(self) {
        if !self.mesh.indices.is_empty() {
            draw_mesh(&self.mesh);
        }
    }
}
