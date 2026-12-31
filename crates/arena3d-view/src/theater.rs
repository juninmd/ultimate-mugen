use crate::cast::Cast;
use crate::glow::Glow;
use crate::lens::Lens;
use crate::paint::{hex, linear};
use crate::rail::{Actor as Mark, Mode, Rail, Shot};
use crate::rig::{body, Actor, Rig};
use crate::veil::{Veil, DEPTH, PILLARS, SPOTS};
use glam::camera::rh::{proj::directx, view as camera};
use glam::{Mat4, Vec3};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use ume_render::scene3d::{Body, Figure, Scene, Stage3d, Surface, View};

const SUN: Vec3 = Vec3::new(9.0, 13.0, -7.0);
const SUN_REACH: f32 = 8.0;
const STANDING: usize = 1;
const FLAME: usize = STANDING + PILLARS;
const CONTACT_SIDES: usize = 20;

#[derive(Clone, Copy, Debug)]
pub struct Framing {
    pub screen: [f32; 2],
    pub shift: [f32; 2],
    pub shadows: bool,
    pub smooth_edges: bool,
    pub light: f32,
}

pub struct Theater {
    pub rail: Rail,
    arena: Rc<Surface>,
    stage: Rc<RefCell<Stage3d>>,
    rigs: HashMap<u32, (*const Surface, Rig)>,
    veil: Veil,
    time: f32,
}

fn still(tone: u32, power: f32) -> Body {
    let [r, g, b] = linear(hex(tone));
    Body::still([r, g, b, power], hex(0x2a1e30))
}

impl Theater {
    pub fn new(arena: &Cast, mode: Mode) -> Theater {
        let arena = arena.surface.clone();
        let scene = Scene {
            view: View::default(),
            figures: Vec::new(),
            loose: Surface::default(),
            loose_body: still(0xffe0c0, 0.2),
            marks: Vec::new(),
            glow: Vec::new(),
            shadows: true,
            smooth_edges: true,
        };
        Theater {
            rail: Rail::new(mode),
            arena,
            stage: Rc::new(RefCell::new(Stage3d::new(scene))),
            rigs: HashMap::new(),
            veil: Veil::default(),
            time: 0.0,
        }
    }

    pub fn stage(&self) -> Rc<RefCell<Stage3d>> {
        self.stage.clone()
    }

    pub fn settle(&mut self) {
        self.rigs.values_mut().for_each(|(_, rig)| rig.settle());
        self.rail.cut();
    }

    pub fn open(&mut self, dt: f32, marks: &[Mark; 2], shot: Shot, framing: Framing) -> Lens {
        self.time += dt;
        self.rail.aspect = framing.screen[0] / framing.screen[1];
        self.rail.shift = framing.shift;
        self.rail.update(dt, marks, shot);
        let (proj, eye) = self.rail.lens();
        self.veil.update(dt, eye, marks.map(|m| m.at));
        let mut stage = self.stage.borrow_mut();
        let scene = &mut stage.scene;
        let focus = (marks[0].at + marks[1].at) * 0.5 * Vec3::new(1.0, 0.0, 1.0);
        let sun = directx::orthographic(-SUN_REACH, SUN_REACH, -SUN_REACH, SUN_REACH, 2.0, 40.0)
            * camera::look_at_mat4(focus + SUN, focus, Vec3::Y);
        scene.view = View {
            proj: proj.to_cols_array_2d(),
            unproj: proj.inverse().to_cols_array_2d(),
            sun_proj: sun.to_cols_array_2d(),
            eye: eye.extend(1.0).to_array(),
            sun: SUN.normalize().extend(1.0).to_array(),
            params: [self.time, 0.0, framing.light, 0.0],
        };
        scene.shadows = framing.shadows;
        scene.smooth_edges = framing.smooth_edges;
        scene.loose.vertices.clear();
        scene.loose.indices.clear();
        scene.marks.clear();
        scene.glow.clear();
        scene.figures.clear();
        scene.figures.push(Figure {
            surface: self.arena.clone(),
            body: self.pillars(),
        });
        Lens::new(proj, eye, framing.screen)
    }

    fn pillars(&self) -> Body {
        let mut body = still(0xffe9d0, 0.25);
        for (i, [x, z]) in SPOTS.into_iter().enumerate() {
            let sunk = self.veil.depth(i);
            let root = Mat4::from_translation(Vec3::new(x, -DEPTH * sunk, z));
            let bob = Vec3::Y * (5.35 + (self.time * 2.0 + i as f32).sin() * 0.08);
            body.joints[STANDING + i] = root.to_cols_array_2d();
            body.joints[FLAME + i] = (root
                * Mat4::from_translation(bob)
                * Mat4::from_rotation_y(self.time * 1.4)
                * Mat4::from_scale(Vec3::splat(1.0 - sunk)))
            .to_cols_array_2d();
        }
        body
    }

    pub fn act(&mut self, id: u32, dt: f32, actor: Actor) {
        let key = Rc::as_ptr(&actor.cast.surface);
        let (seen, rig) = self
            .rigs
            .entry(id)
            .or_insert_with(|| (key, Rig::new(actor.cast)));
        if *seen != key {
            (*seen, *rig) = (key, Rig::new(actor.cast));
        }
        rig.update(dt, &actor);
        let mut stage = self.stage.borrow_mut();
        let scene = &mut stage.scene;
        rig.cloths
            .iter()
            .for_each(|cloth| cloth.write(&actor.look, &mut scene.loose));
        rig.trail.shine(
            actor.look.glow,
            &mut Glow {
                eye: Vec3::from_slice(&scene.view.eye),
                out: &mut scene.glow,
            },
        );
        scene.figures.push(Figure {
            surface: actor.cast.surface.clone(),
            body: body(&actor),
        });
    }

    pub fn contact(&mut self, at: Vec3, reach: f32, dark: f32) {
        let mut stage = self.stage.borrow_mut();
        let mut glow = Glow {
            eye: Vec3::splat(f32::MAX),
            out: &mut stage.scene.marks,
        };
        let rim = |i: usize| {
            let (s, c) = (i as f32 / CONTACT_SIDES as f32 * std::f32::consts::TAU).sin_cos();
            Vec3::new(at.x + s * reach, 0.015, at.z + c * reach)
        };
        for i in 0..CONTACT_SIDES {
            glow.corner(
                Vec3::new(at.x, 0.015, at.z),
                [0, 0, 0, (dark * 255.0) as u8],
            );
            glow.corner(rim(i), [0; 4]);
            glow.corner(rim(i + 1), [0; 4]);
        }
    }
}
