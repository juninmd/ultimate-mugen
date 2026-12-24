use crate::bursts::Lie;
use crate::dice::Dice;
use crate::glow::Glow;
use crate::kit::Kit;
use crate::looks::Hero;
use crate::paint::{hex, linear};
use crate::rail::{Actor, Mode, Rail, Shot};
use crate::reactions::{Cue, Fx, Scene as Reaction};
use crate::rig::Rig;
use crate::sparks::{Spray, SPRAY};
use crate::veil::{Veil, DEPTH};
use crate::waves;
use glam::camera::rh::{proj::directx, view as camera};
use glam::{Mat4, Vec3};
use std::cell::RefCell;
use std::rc::Rc;
use ume_arena3d::{bout::ENTRANCE, Beat, Bout, Phase, Place, ShotKind, State, PILLARS};
use ume_render::scene3d::{Body, Scene, Stage3d, Surface, View};

const SUN: Vec3 = Vec3::new(9.0, 13.0, -7.0);
const SUN_REACH: f32 = 8.0;
const STANDING: usize = 1;
const FLAME: usize = STANDING + PILLARS;

#[derive(Clone, Copy, Debug)]
pub struct Framing {
    pub aspect: f32,
    pub shift: [f32; 2],
    pub shadows: bool,
    pub smooth_edges: bool,
    pub calm: bool,
}

pub struct Theater {
    pub rail: Rail,
    pub cues: Vec<Cue>,
    stage: Rc<RefCell<Stage3d>>,
    rigs: [Rig; 2],
    fx: Fx,
    dice: Dice,
    veil: Veil,
    time: f32,
}

fn still(tone: u32, power: f32) -> Body {
    let [r, g, b] = linear(hex(tone));
    Body::still([r, g, b, power], hex(0x2a1e30))
}

impl Theater {
    pub fn new(kit: &Kit, heroes: [Hero; 2], mode: Mode) -> Theater {
        let mut surfaces = vec![kit.arena.clone()];
        surfaces.extend(heroes.map(|h| kit.cast(h).surface.clone()));
        let rigs = heroes.map(|h| Rig::new(kit.cast(h), h));
        let scene = Scene {
            view: View::default(),
            bodies: vec![still(0xffe9d0, 0.25), rigs[0].body(), rigs[1].body()],
            loose: Surface::default(),
            loose_body: still(0xffe0c0, 0.2),
            glow: Vec::new(),
            shadows: true,
            smooth_edges: true,
        };
        Theater { rail: Rail::new(mode), cues: Vec::new(), stage: Rc::new(RefCell::new(Stage3d::new(surfaces, scene))), rigs, fx: Fx::default(), dice: Dice::new(0x9e37_79b9), veil: Veil::default(), time: 0.0 }
    }

    pub fn stage(&self) -> Rc<RefCell<Stage3d>> {
        self.stage.clone()
    }

    pub fn settle(&mut self) {
        self.rigs.iter_mut().for_each(Rig::settle);
        self.rail.cut();
    }

    fn shot(&self, bout: &Bout) -> Shot {
        if bout.demo {
            return Shot::Showcase;
        }
        let world = &bout.world;
        if world.ring.phase == Phase::Ready {
            return Shot::Entrance { actor: usize::from(bout.clock < ENTRANCE), k: (bout.clock % ENTRANCE) / ENTRANCE };
        }
        if let Some(actor) = world.caster().filter(|_| !self.rail.calm) {
            return Shot::Charge { actor, k: world.fighters[actor].charging().unwrap_or_default() };
        }
        match world.winner.filter(|_| world.ring.phase == Phase::Over) {
            Some(winner) => Shot::Knockout { actor: if bout.clock < 1.6 { 1 - winner } else { winner } },
            None => Shot::Play,
        }
    }

    pub fn update(&mut self, bout: &mut Bout, beat: Beat, framing: Framing) {
        self.time += beat.real;
        self.rail.aspect = framing.aspect;
        self.rail.shift = framing.shift;
        self.rail.calm = framing.calm;
        let events = std::mem::take(&mut bout.events);
        let mut reaction = Reaction { world: &bout.world, fx: &mut self.fx, rail: &mut self.rail, rigs: &mut self.rigs, dice: &mut self.dice, cues: &mut self.cues };
        events.into_iter().for_each(|event| reaction.react(event));
        let shot = self.shot(bout);
        let held = matches!(shot, Shot::Charge { .. });
        let places = [0, 1].map(|id| bout.place(id));
        for (id, rig) in self.rigs.iter_mut().enumerate() {
            let f = &bout.world.fighters[id];
            let waits = held && shot != (Shot::Charge { actor: id, k: f.charging().unwrap_or(-1.0) });
            rig.update(if waits { 0.0 } else { beat.dt }, &f.anim, &places[id], f.state == State::Attack);
        }
        self.follow_shots(bout, if held { 0.0 } else { beat.dt });
        if let Shot::Charge { actor, .. } = shot {
            let at = Vec3::from(places[actor].at) * Vec3::new(1.0, 0.0, 1.0) + Vec3::Y * 0.1;
            self.fx.sparks.spray(&mut self.dice, at, self.rigs[actor].look.glow, Spray { count: 3, speed: 2.4, lift: 6.0, life: 0.5, ..SPRAY });
        }
        let dt = if beat.frozen { beat.real * 0.25 } else { beat.dt };
        self.fx.sparks.update(dt);
        self.fx.bursts.update(dt);
        self.fx.quake.iter_mut().for_each(|q| *q = (*q - beat.real * 3.0).max(0.0));
        self.rail.update(beat.real, &places.map(|p| Actor { at: Vec3::from(p.at), yaw: p.yaw }), shot);
        let (_, eye) = self.rail.lens();
        self.veil.update(beat.real, &bout.world.pillars, eye, places.map(|p| Vec3::from(p.at)));
        self.compose(bout, &places, framing);
    }

    fn follow_shots(&mut self, bout: &Bout, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        for shot in &bout.world.ring.shots {
            let special = shot.kind == ShotKind::Special;
            let glow = self.rigs[shot.owner].look.glow;
            self.fx.sparks.spray(&mut self.dice, waves::center(shot), glow, Spray { count: if special { 6 } else { 1 }, speed: 3.0, life: 0.4, ..SPRAY });
            if special {
                self.fx.bursts.ring(Vec3::new(shot.at[0], 0.06, shot.at[2]), glow, 2.2, 0.2, Lie::Flat);
            }
        }
    }

    fn compose(&mut self, bout: &Bout, places: &[Place; 2], framing: Framing) {
        let mut stage = self.stage.borrow_mut();
        let scene = &mut stage.scene;
        let (proj, eye) = self.rail.lens();
        let focus = (Vec3::from(places[0].at) + Vec3::from(places[1].at)) * 0.5 * Vec3::new(1.0, 0.0, 1.0);
        let sun = directx::orthographic(-SUN_REACH, SUN_REACH, -SUN_REACH, SUN_REACH, 2.0, 40.0) * camera::look_at_mat4(focus + SUN, focus, Vec3::Y);
        scene.view = View {
            proj: proj.to_cols_array_2d(),
            unproj: proj.inverse().to_cols_array_2d(),
            sun_proj: sun.to_cols_array_2d(),
            eye: eye.extend(1.0).to_array(),
            sun: SUN.normalize().extend(1.0).to_array(),
            params: [self.time, 0.0, 0.0, 0.0],
        };
        scene.shadows = framing.shadows;
        scene.smooth_edges = framing.smooth_edges;
        for (i, pillar) in bout.world.pillars.iter().enumerate() {
            let sunk = self.veil.depth(i);
            let size = Mat4::from_scale(Vec3::splat(if pillar.standing() { 1.0 } else { 0.0 }));
            let root = Mat4::from_translation(Vec3::new(pillar.x, -DEPTH * sunk, pillar.z)) * Mat4::from_rotation_z((self.time * 60.0).sin() * 0.05 * self.fx.quake[i]) * size;
            let bob = Vec3::Y * (5.35 + (self.time * 2.0 + i as f32).sin() * 0.08);
            scene.bodies[0].joints[STANDING + i] = root.to_cols_array_2d();
            scene.bodies[0].joints[FLAME + i] = (root * Mat4::from_translation(bob) * Mat4::from_rotation_y(self.time * 1.4) * Mat4::from_scale(Vec3::splat(1.0 - sunk))).to_cols_array_2d();
        }
        scene.loose.vertices.clear();
        scene.loose.indices.clear();
        scene.glow.clear();
        let mut glow = Glow { eye, out: &mut scene.glow };
        for (i, rig) in self.rigs.iter().enumerate() {
            scene.bodies[1 + i] = rig.body();
            rig.cloths().iter().for_each(|cloth| cloth.write(rig.look, &mut scene.loose));
            rig.trail().shine(rig.look.glow, &mut glow);
        }
        for shot in &bout.world.ring.shots {
            waves::shine(shot, self.rigs[shot.owner].look.glow, &mut glow);
        }
        self.fx.sparks.pile(&mut scene.loose);
        self.fx.sparks.shine(&mut glow);
        self.fx.bursts.shine(&mut glow);
    }
}
