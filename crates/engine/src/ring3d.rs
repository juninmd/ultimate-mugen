use crate::fighter::Fighter;
use crate::matchs::{Match, BASE_W};

mod cpu;
mod drift;
mod footwork;

pub(crate) use cpu::ring_bits;
pub use drift::Drift;
pub use footwork::Footwork;

pub const RING_RADIUS: f32 = 800.0;
pub const RING_SPAWN: f32 = 130.0;
pub const RING_REACH: f32 = 34.0;
const CLOSEST: f32 = 30.0;
const WALL: f32 = 16.0;
const VIEW_MARGIN: f32 = 170.0;
const WIDEST_ZOOM: f32 = (RING_RADIUS * 2.0 + VIEW_MARGIN) / BASE_W;

#[derive(Clone, Debug)]
pub struct Ring3d {
    pub origin: [f32; 2],
    pub angle: f32,
    pub radius: f32,
}

impl Default for Ring3d {
    fn default() -> Self {
        Ring3d {
            origin: [0.0; 2],
            angle: 0.0,
            radius: RING_RADIUS,
        }
    }
}

impl Ring3d {
    pub fn axis(&self) -> [f32; 2] {
        [self.angle.cos(), self.angle.sin()]
    }

    pub fn point(&self, x: f32, side: f32) -> [f32; 2] {
        let [c, s] = self.axis();
        [
            self.origin[0] + c * x - s * side,
            self.origin[1] + s * x + c * side,
        ]
    }

    pub fn locate(&self, at: [f32; 2]) -> [f32; 2] {
        let [c, s] = self.axis();
        let (dx, dz) = (at[0] - self.origin[0], at[1] - self.origin[1]);
        [dx * c + dz * s, dz * c - dx * s]
    }

    pub fn chord(&self) -> [f32; 2] {
        let [c, s] = self.axis();
        let along = self.origin[0] * c + self.origin[1] * s;
        let off = self.origin[1] * c - self.origin[0] * s;
        let half = (self.radius * self.radius - off * off).max(0.0).sqrt();
        [-along - half, -along + half]
    }

    fn turn(&mut self, pivot: f32, by: f32) {
        let held = self.point(pivot, 0.0);
        self.angle = (self.angle + by).rem_euclid(std::f32::consts::TAU);
        let [c, s] = self.axis();
        self.origin = [held[0] - c * pivot, held[1] - s * pivot];
    }
}

fn apart(gap: f32) -> f32 {
    if gap.abs() < CLOSEST {
        CLOSEST.copysign(gap)
    } else {
        gap
    }
}

impl Match {
    pub fn enable_ring3d(&mut self) {
        self.ring3d = Some(Ring3d::default());
        self.stage.p1x = -RING_SPAWN;
        self.stage.p2x = RING_SPAWN;
        self.zoom_max = WIDEST_ZOOM;
        for f in self.fighters.iter_mut().filter(|f| !f.is_helper) {
            f.pos.x = if f.side == 0 { -RING_SPAWN } else { RING_SPAWN };
        }
        self.hold_ring_bounds();
        self.track_ring();
    }

    pub(crate) fn reset_ring3d(&mut self) {
        if self.ring3d.is_none() {
            return;
        }
        self.ring3d = Some(Ring3d::default());
        for f in &mut self.fighters {
            f.drift = Drift::default();
        }
        self.hold_ring_bounds();
    }

    pub fn ring_heading(&self, f: &Fighter) -> f32 {
        let Some(ring) = &self.ring3d else { return 0.0 };
        ring.angle
            + f.drift.heading
            + if f.facing < 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            }
    }

    pub(crate) fn ring_step(&mut self) {
        if self.ring3d.is_none() {
            return;
        }
        self.carry_loose();
        self.carry_attackers();
        self.walk_around();
        self.hold_ring_bounds();
        for f in &mut self.fighters {
            f.drift.x = f.pos.x;
        }
    }

    fn turn_ring(&mut self, pivot: f32, by: f32) {
        let Some(ring) = self.ring3d.as_mut() else {
            return;
        };
        let before = ring.clone();
        ring.turn(pivot, by);
        let after = ring.clone();
        let moved = |x: &mut f32, drift: &mut Drift| {
            [*x, drift.side] = after.locate(before.point(*x, drift.side));
            drift.x = *x;
            drift.heading -= by;
        };
        for f in &mut self.fighters {
            if f.is_helper {
                if f.drift.loose {
                    moved(&mut f.pos.x, &mut f.drift);
                }
            } else if f.move_type == 'A' && f.bind.is_none() {
                f.drift.heading = (f.drift.heading - by).clamp(-1.4, 1.4);
            }
        }
        for p in &mut self.projectiles {
            moved(&mut p.pos.x, &mut p.drift);
        }
        for e in self.explods.iter_mut().filter(|e| e.drift.loose) {
            moved(&mut e.pos.x, &mut e.drift);
        }
    }

    pub(crate) fn step_around(&mut self, i: usize, rival: usize, side: f32) {
        let pivot = self.fighters[rival].pos.x;
        let x = self.fighters[i].pos.x;
        let Some(ring) = &self.ring3d else { return };
        let from_center = |at: [f32; 2]| at[0].hypot(at[1]);
        let (now, next) = (
            from_center(ring.point(x, 0.0)),
            from_center(ring.point(x, side)),
        );
        if next > now && next > ring.radius - WALL {
            return;
        }
        self.turn_ring(pivot, (side / apart(x - pivot)).atan());
    }

    pub(crate) fn hold_ring_bounds(&mut self) {
        let Some(ring) = &self.ring3d else { return };
        [self.stage.bound_left, self.stage.bound_right] = ring.chord();
    }

    pub(crate) fn wall_edges(&self) -> [f32; 4] {
        if self.ring3d.is_some() {
            let (l, r) = (self.stage.bound_left, self.stage.bound_right);
            return [l, r, l, r];
        }
        let half = self.view_w / 2.0;
        [
            self.camera.x - half,
            self.camera.x + half,
            self.stage.bound_left - half,
            self.stage.bound_right + half,
        ]
    }

    pub(crate) fn track_ring(&mut self) {
        let (lo, hi) = self
            .roots()
            .filter(|f| !f.destroyed)
            .fold((f32::MAX, f32::MIN), |(lo, hi), f| {
                (lo.min(f.pos.x), hi.max(f.pos.x))
            });
        if lo > hi {
            return;
        }
        let need = ((hi - lo + VIEW_MARGIN) / BASE_W).clamp(1.0, WIDEST_ZOOM);
        self.zoom = (self.zoom + (need - self.zoom) * 0.15).max(need.min(self.zoom + 0.2));
        self.apply_zoom();
        self.camera.x = (lo + hi) / 2.0;
        self.camera.y = 0.0;
        self.camera_target_y = 0.0;
    }
}
