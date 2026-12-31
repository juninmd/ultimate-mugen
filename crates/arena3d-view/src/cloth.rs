use crate::look::Look;
use crate::paint::matte;
use glam::{Mat4, Vec3};
use ume_render::scene3d::{MeshVertex, Surface};

const SEGMENTS: usize = 7;
const COLUMNS: [f32; 4] = [-1.0, -0.82, 0.82, 1.0];
const GRAVITY: f32 = -14.0;
const FLARE: f32 = 1.35;
const LONGEST_STEP: f32 = 1.0 / 30.0;

#[derive(Clone, Copy, Debug)]
pub struct Hem {
    pub offset: Vec3,
    pub tangent: Vec3,
    pub width: f32,
    pub length: f32,
}

pub struct Cloth {
    hem: Hem,
    points: [Vec3; SEGMENTS + 1],
    before: [Vec3; SEGMENTS + 1],
    side: Vec3,
    fresh: bool,
}

impl Cloth {
    pub fn new(hem: Hem) -> Cloth {
        Cloth {
            hem,
            points: [Vec3::ZERO; SEGMENTS + 1],
            before: [Vec3::ZERO; SEGMENTS + 1],
            side: Vec3::X,
            fresh: true,
        }
    }

    pub fn settle(&mut self) {
        self.fresh = true;
    }

    pub fn update(&mut self, dt: f32, bone: &Mat4, core: Vec3) {
        let dt = dt.min(LONGEST_STEP);
        if dt <= 0.0 && !self.fresh {
            return;
        }
        let step = self.hem.length / SEGMENTS as f32;
        self.side = bone
            .transform_vector3(self.hem.tangent)
            .normalize_or(Vec3::X);
        self.points[0] = bone.transform_point3(self.hem.offset);
        if self.fresh || self.points[0].distance(self.points[1]) > 1.2 {
            self.points = std::array::from_fn(|i| self.points[0] - Vec3::Y * (i as f32 * step));
            self.before = self.points;
            self.fresh = false;
        }
        let drag = 0.9f32.powf(dt * 60.0);
        for i in 1..=SEGMENTS {
            let speed = ((self.points[i] - self.before[i]) * drag).clamp_length_max(0.25);
            self.before[i] = self.points[i];
            self.points[i] += speed + Vec3::Y * GRAVITY * dt * dt;
        }
        for _ in 0..3 {
            for i in 1..=SEGMENTS {
                self.points[i] = self.rest(i, step, core);
            }
        }
    }

    fn rest(&self, i: usize, step: f32, core: Vec3) -> Vec3 {
        let mut p = self.points[i];
        let (x, z) = (p.x - core.x, p.z - core.z);
        let away = x.hypot(z);
        let keep = 0.16 + i as f32 * 0.022;
        if away < keep && away > 1e-4 {
            p.x = core.x + x / away * keep;
            p.z = core.z + z / away * keep;
        }
        p.y = p.y.max(0.04);
        let above = self.points[i - 1];
        above + (p - above).normalize_or(Vec3::NEG_Y) * step
    }

    pub fn write(&self, look: &Look, out: &mut Surface) {
        let (plain, edge) = (matte(look.cloth), matte(look.cloth_edge));
        let row = |i: usize| {
            let half = self.hem.width * (1.0 + (FLARE - 1.0) * i as f32 / SEGMENTS as f32) * 0.5;
            let along = self.points[(i + 1).min(SEGMENTS)] - self.points[i.saturating_sub(1)];
            let normal = along.cross(self.side).normalize_or(Vec3::Z);
            (self.points[i], half, normal)
        };
        for i in 0..SEGMENTS {
            let (top, bottom) = (row(i), row(i + 1));
            for k in 0..COLUMNS.len() - 1 {
                let color = if k != 1 || i == SEGMENTS - 1 {
                    edge
                } else {
                    plain
                };
                let base = out.vertices.len() as u16;
                for (point, half, normal) in [top, bottom] {
                    for column in [COLUMNS[k], COLUMNS[k + 1]] {
                        out.vertices.push(loose_vertex(
                            point + self.side * half * column,
                            normal,
                            color,
                        ));
                    }
                }
                out.indices.extend([0, 2, 1, 1, 2, 3].map(|n| base + n));
            }
        }
    }
}

fn loose_vertex(place: Vec3, normal: Vec3, color: [u8; 4]) -> MeshVertex {
    let n = (normal * 127.0).to_array().map(|v| v as i8);
    MeshVertex {
        position: place.to_array(),
        normal: [n[0], n[1], n[2], 0],
        color,
        joints: [0; 4],
        weights: [255, 0, 0, 0],
        uv: [0; 2],
    }
}
