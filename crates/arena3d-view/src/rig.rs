use crate::cloth::{Cloth, Hem};
use crate::kit::Cast;
use crate::looks::{Hero, Look};
use crate::paint::linear;
use crate::trail::Trail;
use glam::{Mat4, Vec3};
use std::rc::Rc;
use ume_arena3d::{Anim, Clip, Place};
use ume_model3d::{pose, skeleton_read::Node, Puppet};
use ume_render::scene3d::Body;

const RIM: f32 = 0.35;

fn vec3(value: &serde_json::Value) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|i| value[i].as_f64().unwrap_or_default() as f32))
}

struct Sockets {
    hand: usize,
    pelvis: usize,
    blade: [Vec3; 2],
    spine: Vec<(usize, Vec<bool>)>,
    hems: Vec<Hem>,
}

impl Sockets {
    fn read(puppet: &Puppet) -> Sockets {
        let extras = &puppet.extras;
        let joint = |value: &serde_json::Value| value.as_u64().unwrap_or_default() as usize;
        let hems = extras["cloths"].as_array().into_iter().flatten();
        Sockets {
            hand: joint(&extras["hand"]),
            pelvis: joint(&extras["pelvis"]),
            blade: [vec3(&extras["blade"][0]), vec3(&extras["blade"][1])],
            spine: extras["spine"].as_array().into_iter().flatten().filter_map(|s| puppet.joint_node(joint(s))).map(|node| (node, puppet.branch(node))).collect(),
            hems: hems.map(|c| Hem { offset: vec3(&c["offset"]), tangent: vec3(&c["tangent"]), width: c["width"].as_f64().unwrap_or(0.16) as f32, length: c["length"].as_f64().unwrap_or(0.6) as f32 }).collect(),
        }
    }
}

pub struct Rig {
    pub look: &'static Look,
    pub flash: f32,
    puppet: Rc<Puppet>,
    clips: [Option<usize>; Clip::ALL.len()],
    sockets: Sockets,
    cloths: Vec<Cloth>,
    trail: Trail,
    joints: Vec<Mat4>,
    pose: Vec<Node>,
    frozen: Vec<Node>,
    seen: Option<u32>,
    time: f32,
    blend: f32,
    lean: f32,
}

impl Rig {
    pub fn new(cast: &Cast, hero: Hero) -> Rig {
        let puppet = cast.puppet.clone();
        let sockets = Sockets::read(&puppet);
        Rig {
            look: hero.look(),
            flash: 0.0,
            clips: Clip::ALL.map(|clip| puppet.clip(clip.name())),
            cloths: sockets.hems.iter().map(|&hem| Cloth::new(hem)).collect(),
            sockets,
            trail: Trail::default(),
            joints: Vec::new(),
            pose: puppet.nodes.clone(),
            frozen: puppet.nodes.clone(),
            seen: None,
            time: 0.0,
            blend: f32::MAX,
            lean: 0.0,
            puppet,
        }
    }

    pub fn settle(&mut self) {
        self.cloths.iter_mut().for_each(Cloth::settle);
    }

    fn animate(&mut self, dt: f32, anim: &Anim) {
        if self.seen != Some(anim.seq) {
            self.time = anim.from;
            self.blend = if self.seen.is_some() { 0.0 } else { f32::MAX };
            self.frozen.clone_from(&self.pose);
            self.seen = Some(anim.seq);
        }
        self.time += dt * anim.speed;
        self.blend += dt;
        let clip = self.clips[anim.clip as usize].map(|i| &self.puppet.clips[i]);
        let length = clip.map_or(0.0, |c| c.duration).max(f32::EPSILON);
        let at = if anim.looped { self.time.rem_euclid(length) } else { self.time.min(length) };
        self.pose = pose::locals(&self.puppet.nodes, clip, at);
        if self.blend < anim.fade {
            pose::mix(&self.frozen, &mut self.pose, self.blend / anim.fade);
        }
    }

    pub fn update(&mut self, dt: f32, anim: &Anim, place: &Place, striking: bool) {
        self.animate(dt, anim);
        self.lean += (place.legs - self.lean) * (dt * 14.0).min(1.0);
        let mut world = pose::world(&self.pose);
        if self.lean.abs() > 0.01 {
            for (node, branch) in &self.sockets.spine {
                twist(&mut world, *node, branch, -self.lean * 0.5);
            }
        }
        let group = Mat4::from_translation(Vec3::from(place.at)) * Mat4::from_rotation_y(place.yaw + self.lean);
        self.joints.clear();
        self.joints.extend(self.puppet.joints(&world).iter().map(|m| group * Mat4::from_cols_array(m)));
        let core = self.puppet.joint_node(self.sockets.pelvis).map_or(Vec3::ZERO, |n| group.transform_point3(Mat4::from_cols_array(&world[n]).w_axis.truncate()));
        let bone = self.joint(self.sockets.pelvis);
        for cloth in &mut self.cloths {
            cloth.update(dt, &bone, core);
        }
        self.flash = (self.flash - dt * 7.0).max(0.0);
        let hand = self.joint(self.sockets.hand);
        let blade = self.sockets.blade.map(|p| hand.transform_point3(p));
        self.trail.update(dt, (striking && dt > 0.0).then_some(blade));
    }

    fn joint(&self, index: usize) -> Mat4 {
        self.joints.get(index).copied().unwrap_or_default()
    }

    pub fn body(&self) -> Body {
        let [r, g, b] = linear(self.look.rim);
        let mut body = Body::still([r, g, b, RIM], self.look.outline);
        body.outline[3] = self.flash;
        for (slot, joint) in body.joints.iter_mut().zip(&self.joints) {
            *slot = joint.to_cols_array_2d();
        }
        body
    }

    pub fn cloths(&self) -> &[Cloth] {
        &self.cloths
    }

    pub fn trail(&self) -> &Trail {
        &self.trail
    }
}

fn twist(world: &mut [[f32; 16]], node: usize, branch: &[bool], angle: f32) {
    let pivot = Mat4::from_cols_array(&world[node]).w_axis.truncate();
    let turn = Mat4::from_translation(pivot) * Mat4::from_rotation_y(angle) * Mat4::from_translation(-pivot);
    for (matrix, _) in world.iter_mut().zip(branch).filter(|(_, inside)| **inside) {
        *matrix = (turn * Mat4::from_cols_array(matrix)).to_cols_array();
    }
}
