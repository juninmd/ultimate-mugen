use glam::camera::rh::{proj::directx as proj, view};
use glam::{Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};
use ume_arena3d::{angles::wrap, Intent};

const NEAR: f32 = 0.1;
const FAR: f32 = 400.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Behind,
    Side,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shot {
    Play,
    Showcase,
    Entrance { actor: usize, k: f32 },
    Charge { actor: usize, k: f32 },
    Knockout { actor: usize },
}

#[derive(Clone, Copy, Debug)]
pub struct Actor {
    pub at: Vec3,
    pub yaw: f32,
}

struct Goal {
    eye: Vec3,
    look: Vec3,
    fov: f32,
    speed: f32,
}

pub struct Rail {
    pub mode: Mode,
    pub aspect: f32,
    pub shift: [f32; 2],
    pub calm: bool,
    yaw: f32,
    eye: Vec3,
    look: Vec3,
    fov: f32,
    span: f32,
    shake: f32,
    clock: f32,
    fresh: bool,
}

fn damp(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

fn around(center: Vec3, angle: f32, reach: f32, height: f32) -> Vec3 {
    Vec3::new(center.x + angle.sin() * reach, height, center.z + angle.cos() * reach)
}

impl Rail {
    pub fn new(mode: Mode) -> Rail {
        Rail { mode, aspect: 16.0 / 9.0, shift: [0.0; 2], calm: false, yaw: PI, eye: Vec3::new(0.0, 4.0, 9.0), look: Vec3::Y, fov: 48.0, span: 5.0, shake: 0.0, clock: 0.0, fresh: true }
    }

    pub fn cut(&mut self) {
        self.fresh = true;
    }

    pub fn jolt(&mut self, amount: f32) {
        if !self.calm {
            self.shake = (self.shake + amount).min(1.0);
        }
    }

    pub fn aim(&self, x: f32, z: f32) -> [f32; 2] {
        let ahead = self.look - self.eye;
        let (s, c) = ahead.x.atan2(ahead.z).sin_cos();
        [s * z - c * x, c * z + s * x]
    }

    pub fn steer(&self, intent: Intent) -> Intent {
        let [x, z] = self.aim(intent.x, intent.z);
        Intent { x, z, ..intent }
    }

    fn still(&mut self, shot: Shot, cast: &[Actor; 2]) -> Goal {
        let middle = (cast[0].at + cast[1].at) * 0.5;
        match shot {
            Shot::Entrance { actor, k } => {
                let a = cast[actor];
                Goal { eye: around(a.at, a.yaw + 0.75 - k * 0.5, 3.3 - k * 0.7, 1.25 + k * 0.35), look: Vec3::new(a.at.x, 1.25, a.at.z), fov: 40.0, speed: 40.0 }
            }
            Shot::Charge { actor, k } => {
                let a = cast[actor];
                Goal { eye: around(a.at, a.yaw - 0.7 + k * 0.45, 2.9, 0.75 + k * 0.3), look: a.at + Vec3::Y * 1.35, fov: 46.0, speed: 30.0 }
            }
            Shot::Knockout { actor } => {
                let a = cast[actor].at;
                Goal { eye: around(a, self.yaw + 0.9 + self.clock * 0.25, 4.6, 1.7), look: Vec3::new(a.x, 0.9 + a.y * 0.7, a.z), fov: 42.0, speed: 5.0 }
            }
            _ => Goal { eye: around(middle, self.clock * 0.12, 6.2, 1.9), look: Vec3::new(middle.x, 1.35, middle.z), fov: 44.0, speed: 3.0 },
        }
    }

    fn behind(&mut self, dt: f32, hero: Vec3, rival: Vec3) -> Goal {
        let gap = (rival.x - hero.x).hypot(rival.z - hero.z);
        let bearing = (rival.x - hero.x).atan2(rival.z - hero.z);
        let agility = (gap / 3.0).min(1.0) * 6.5;
        self.yaw = wrap(self.yaw + wrap(bearing - self.yaw) * if self.fresh { 1.0 } else { damp(agility, dt) });
        let (s, c) = (self.yaw + PI).sin_cos();
        let back = 4.3 + (hero.y * 0.4).min(1.6) + (2.4 - gap).max(0.0) * 0.55;
        let side = 1.35;
        let reach = (2.4 / gap.max(0.1)).min(0.5);
        Goal {
            eye: Vec3::new(hero.x + s * back + c * side, 2.4 + hero.y * 0.7, hero.z + c * back - s * side),
            look: Vec3::new(hero.x + (rival.x - hero.x) * reach, 1.15 + (hero.y + rival.y) * 0.42, hero.z + (rival.z - hero.z) * reach),
            fov: 54.0,
            speed: 9.0,
        }
    }

    fn side(&mut self, dt: f32, hero: Vec3, rival: Vec3) -> Goal {
        let gap = (rival.x - hero.x).hypot(rival.z - hero.z);
        let bearing = (rival.x - hero.x).atan2(rival.z - hero.z);
        let (left, right) = (bearing - FRAC_PI_2, bearing + FRAC_PI_2);
        let goal = if self.fresh || wrap(left - self.yaw).abs() < wrap(right - self.yaw).abs() { left } else { right };
        self.yaw = wrap(self.yaw + wrap(goal - self.yaw) * if self.fresh { 1.0 } else { damp((gap / 2.5).min(1.0) * 3.4, dt) });
        self.span += (gap.max(3.2) - self.span) * damp(4.0, dt);
        let back = (3.2 + self.span * 0.82) * (1.45 / self.aspect).max(1.0);
        let middle = (hero + rival) * 0.5;
        Goal { eye: around(middle, self.yaw, back, 1.75 + middle.y * 0.8 + self.span * 0.06), look: Vec3::new(middle.x, 1.05 + middle.y, middle.z), fov: 46.0, speed: 9.0 }
    }

    pub fn update(&mut self, dt: f32, cast: &[Actor; 2], shot: Shot) {
        self.clock += dt;
        let goal = match (shot, self.mode) {
            (Shot::Play, Mode::Behind) => self.behind(dt, cast[0].at, cast[1].at),
            (Shot::Play, Mode::Side) => self.side(dt, cast[0].at, cast[1].at),
            _ => self.still(shot, cast),
        };
        let fov = goal.fov * if self.aspect < 1.0 { 1.3 } else { 1.0 };
        let pull = |rate: f32| if self.fresh { 1.0 } else { damp(rate, dt) };
        let (eye, look, lens) = (pull(goal.speed), pull(goal.speed * 1.2), pull(8.0));
        self.eye = self.eye.lerp(goal.eye, eye);
        self.look = self.look.lerp(goal.look, look);
        self.fov += (fov - self.fov) * lens;
        self.fresh = false;
        self.shake = (self.shake - dt * 3.2).max(0.0);
    }

    pub fn lens(&self) -> (Mat4, Vec3) {
        let s = self.shake * self.shake * 0.16;
        let eye = self.eye + Vec3::new((self.clock * 71.0).sin() * s, (self.clock * 93.0).sin() * s, 0.0);
        let roll = Mat4::from_rotation_z((self.clock * 57.0).sin() * s * 0.18);
        let view = roll * view::look_at_mat4(eye, self.look + (eye - self.eye), Vec3::Y);
        let slide = Mat4::from_translation(Vec3::new(self.shift[0], self.shift[1], 0.0));
        (slide * proj::perspective(self.fov.to_radians(), self.aspect, NEAR, FAR) * view, eye)
    }
}
