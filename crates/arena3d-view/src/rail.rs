use glam::camera::rh::{proj::directx as proj, view};
use glam::{Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

const NEAR: f32 = 0.1;
const FAR: f32 = 400.0;
const LEAP: f32 = 2.6;
const SKY_HASTE: f32 = 5.0;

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

impl Shot {
    pub fn mirrored(self) -> Shot {
        match self {
            Shot::Entrance { actor, k } => Shot::Entrance {
                actor: 1 - actor,
                k,
            },
            Shot::Charge { actor, k } => Shot::Charge {
                actor: 1 - actor,
                k,
            },
            Shot::Knockout { actor } => Shot::Knockout { actor: 1 - actor },
            shot => shot,
        }
    }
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
    yaw: f32,
    eye: Vec3,
    look: Vec3,
    fov: f32,
    span: f32,
    clock: f32,
    fresh: bool,
    seated: bool,
}

fn wrap(a: f32) -> f32 {
    a.sin().atan2(a.cos())
}

fn damp(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

fn around(center: Vec3, angle: f32, reach: f32, height: f32) -> Vec3 {
    Vec3::new(
        center.x + angle.sin() * reach,
        height,
        center.z + angle.cos() * reach,
    )
}

impl Rail {
    pub fn new(mode: Mode) -> Rail {
        Rail {
            mode,
            aspect: 16.0 / 9.0,
            shift: [0.0; 2],
            yaw: PI,
            eye: Vec3::new(0.0, 4.0, 9.0),
            look: Vec3::Y,
            fov: 48.0,
            span: 5.0,
            clock: 0.0,
            fresh: true,
            seated: false,
        }
    }

    pub fn cut(&mut self) {
        self.fresh = true;
        self.seated = false;
    }

    fn still(&mut self, shot: Shot, cast: &[Actor; 2]) -> Goal {
        let middle = (cast[0].at + cast[1].at) * 0.5;
        match shot {
            Shot::Entrance { actor, k } => {
                let a = cast[actor];
                Goal {
                    eye: around(a.at, a.yaw + 0.75 - k * 0.5, 3.3 - k * 0.7, 1.25 + k * 0.35),
                    look: Vec3::new(a.at.x, 1.25, a.at.z),
                    fov: 40.0,
                    speed: 40.0,
                }
            }
            Shot::Charge { actor, k } => {
                let a = cast[actor];
                Goal {
                    eye: around(a.at, a.yaw - 0.7 + k * 0.45, 2.9, 0.75 + k * 0.3),
                    look: a.at + Vec3::Y * 1.35,
                    fov: 46.0,
                    speed: 30.0,
                }
            }
            Shot::Knockout { actor } => {
                let a = cast[actor].at;
                Goal {
                    eye: around(a, self.yaw + 0.9 + self.clock * 0.25, 4.6, 1.7),
                    look: Vec3::new(a.x, 0.9 + a.y * 0.7, a.z),
                    fov: 42.0,
                    speed: 5.0,
                }
            }
            _ => Goal {
                eye: around(middle, self.clock * 0.12, 6.2, 1.9),
                look: Vec3::new(middle.x, 1.35, middle.z),
                fov: 44.0,
                speed: 3.0,
            },
        }
    }

    fn behind(&mut self, dt: f32, hero: Vec3, rival: Vec3) -> Goal {
        let gap = (rival.x - hero.x).hypot(rival.z - hero.z);
        let bearing = (rival.x - hero.x).atan2(rival.z - hero.z);
        let agility = (gap / 3.0).min(1.0) * 6.5;
        self.yaw = wrap(
            self.yaw + wrap(bearing - self.yaw) * if self.fresh { 1.0 } else { damp(agility, dt) },
        );
        let (s, c) = (self.yaw + PI).sin_cos();
        let back = 4.3 + (hero.y * 0.4).min(1.6) + (2.4 - gap).max(0.0) * 0.55;
        let side = 1.35 + (2.6 - gap).max(0.0) * 1.15;
        let reach = (2.4 / gap.max(0.1)).min(0.5);
        let sky = (hero.y - LEAP).max(0.0);
        let shared = hero.y + rival.y.min(hero.y + LEAP);
        Goal {
            eye: Vec3::new(
                hero.x + s * back + c * side,
                2.4 + hero.y * 0.7 + sky * 0.3,
                hero.z + c * back - s * side,
            ),
            look: Vec3::new(
                hero.x + (rival.x - hero.x) * reach,
                1.15 + shared * 0.42 + (sky - (rival.y - LEAP).max(0.0)).max(0.0) * 0.58,
                hero.z + (rival.z - hero.z) * reach,
            ),
            fov: 54.0,
            speed: 9.0 + sky * SKY_HASTE,
        }
    }

    fn side(&mut self, dt: f32, hero: Vec3, rival: Vec3) -> Goal {
        let gap = (rival.x - hero.x).hypot(rival.z - hero.z);
        let bearing = (rival.x - hero.x).atan2(rival.z - hero.z);
        let (left, right) = (bearing - FRAC_PI_2, bearing + FRAC_PI_2);
        let goal = if self.seated && wrap(right - self.yaw).abs() < wrap(left - self.yaw).abs() {
            right
        } else {
            left
        };
        self.yaw = wrap(
            self.yaw
                + wrap(goal - self.yaw)
                    * if !self.seated {
                        1.0
                    } else {
                        damp((gap / 2.5).min(1.0) * 3.4, dt)
                    },
        );
        self.seated = true;
        self.span += (gap.max(3.2) - self.span) * damp(4.0, dt);
        let back = (3.2 + self.span * 0.82) * (1.45 / self.aspect).max(1.0);
        let middle = (hero + rival) * 0.5;
        let rise = middle.y.clamp(hero.y - LEAP * 0.5, hero.y + LEAP * 0.5);
        let sky = (rise - LEAP * 0.5).max(0.0);
        Goal {
            eye: around(
                middle,
                self.yaw,
                back,
                1.75 + rise * 0.8 + sky * 0.2 + self.span * 0.06,
            ),
            look: Vec3::new(middle.x, 1.05 + rise, middle.z),
            fov: 46.0,
            speed: 9.0 + sky * SKY_HASTE,
        }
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
    }

    pub fn lens(&self) -> (Mat4, Vec3) {
        let view = view::look_at_mat4(self.eye, self.look, Vec3::Y);
        let slide = Mat4::from_translation(Vec3::new(self.shift[0], self.shift[1], 0.0));
        (
            slide * proj::perspective(self.fov.to_radians(), self.aspect, NEAR, FAR) * view,
            self.eye,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(rail: &Rail, at: Vec3) -> f32 {
        rail.lens().0.project_point3(at + Vec3::Y).x
    }

    #[test]
    fn a_super_jump_never_leaves_the_view_of_whoever_plays() {
        let actor = |x: f32, y: f32| Actor {
            at: Vec3::new(x, y, 0.0),
            yaw: 0.0,
        };
        for mode in [Mode::Behind, Mode::Side] {
            for jumper in [0, 1] {
                let mut rail = Rail::new(mode);
                for tick in 0..240 {
                    let t = (tick as f32 - 60.0).clamp(0.0, 114.0) / 57.0;
                    let mut cast = [actor(-1.5, 0.0), actor(1.5, 0.0)];
                    cast[jumper].at.y = 14.0 * t * (2.0 - t);
                    rail.update(1.0 / 60.0, &cast, Shot::Play);
                    let y = rail.lens().0.project_point3(cast[0].at + Vec3::Y).y;
                    assert!(
                        y.abs() < 1.0,
                        "{mode:?}, jumper {jumper}, tick {tick}: hero at {y}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_side_view_opens_with_the_hero_on_the_left_and_keeps_its_side() {
        let actor = |x: f32, z: f32| Actor {
            at: Vec3::new(x, 0.0, z),
            yaw: 0.0,
        };
        let mut rail = Rail::new(Mode::Side);
        let mut cast = [actor(-2.0, 0.5), actor(2.0, -0.5)];
        rail.update(0.016, &cast, Shot::Entrance { actor: 0, k: 0.5 });
        for _ in 0..120 {
            rail.update(0.016, &cast, Shot::Play);
        }
        assert!(seen(&rail, cast[0].at) < seen(&rail, cast[1].at));
        cast.swap(0, 1);
        for _ in 0..120 {
            rail.update(0.016, &cast, Shot::Play);
        }
        assert!(
            seen(&rail, cast[0].at) > seen(&rail, cast[1].at),
            "crossing over does not spin the camera"
        );
    }
}
