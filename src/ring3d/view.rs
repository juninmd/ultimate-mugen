use crate::gfx::{vec2, Card, Vec2, Vec3};
use ume_arena3d_view::{Lens, Stand};
use ume_engine::ring3d::{Drift, Ring3d};

pub const METRE: f32 = 60.6;
const EDGE_ON: f32 = 0.12;

pub struct View {
    lens: Lens,
    ring: Ring3d,
    pub turned: f32,
}

pub fn heading(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(c, 0.0, s)
}

pub fn spot(ring: &Ring3d, x: f32, y: f32, side: f32) -> Vec3 {
    let [px, pz] = ring.point(x, side);
    Vec3::new(px, -y, pz) / METRE
}

impl View {
    pub fn new(lens: Lens, ring: Ring3d, before: f32) -> View {
        let along = heading(ring.angle).dot(lens.right);
        let turned = if along.abs() < EDGE_ON {
            before
        } else {
            along.signum()
        };
        View { lens, ring, turned }
    }

    pub fn pixel(&self, x: f32, y: f32) -> Vec2 {
        let at = self.lens.pixel(spot(&self.ring, x, y, 0.0));
        vec2(at.x, at.y)
    }

    pub fn pixel_scale(&self, x: f32) -> f32 {
        self.lens.metre(spot(&self.ring, x, 0.0, 0.0)) / METRE
    }

    pub fn away(&self, x: f32, side: f32) -> f32 {
        self.lens.eye.distance(spot(&self.ring, x, 0.0, side))
    }

    pub fn stand(&self, pivot: [f32; 2], x: f32, drift: Drift, along: bool, nearer: f32) -> Card {
        let side = if drift.loose { drift.side } else { 0.0 };
        let way = heading(self.ring.angle + drift.heading);
        let across = if along {
            way
        } else {
            let seen = way.dot(self.lens.right);
            let sign = if seen.abs() < EDGE_ON {
                self.turned * drift.heading.cos().signum()
            } else {
                seen.signum()
            };
            self.lens.right * sign
        };
        self.lens.card(
            &Stand {
                at: spot(&self.ring, x, 0.0, side),
                pivot,
                across,
                metre: METRE,
                nearer,
            },
            true,
        )
    }

    pub fn fight_line(&self, pivot: [f32; 2], x: f32) -> Card {
        self.lens.card(
            &Stand {
                at: spot(&self.ring, x, 0.0, 0.0),
                pivot,
                across: heading(self.ring.angle),
                metre: METRE,
                nearer: 0.0,
            },
            false,
        )
    }

    pub fn backdrop(&self, farthest: f32) -> Card {
        let middle = spot(&self.ring, 0.0, 0.0, 0.0);
        let ahead = (middle - self.lens.eye).normalize_or(Vec3::Z);
        self.lens.sheet(self.lens.eye + ahead * farthest)
    }
}
