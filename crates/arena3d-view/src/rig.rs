use crate::cast::Cast;
use crate::cloth::Cloth;
use crate::look::Look;
use crate::paint::linear;
use crate::trail::Trail;
use glam::{Mat4, Vec3};
use ume_render::scene3d::Body;

const RIM: f32 = 0.35;

#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub sole: f32,
}

pub struct Actor<'a> {
    pub cast: &'a Cast,
    pub skeleton: &'a [[f32; 16]],
    pub place: Place,
    pub look: Look,
    pub flash: f32,
    pub striking: bool,
}

#[derive(Default)]
pub struct Rig {
    pub cloths: Vec<Cloth>,
    pub trail: Trail,
}

impl Place {
    fn root(&self) -> Mat4 {
        Mat4::from_translation(self.at)
            * Mat4::from_rotation_y(self.yaw)
            * Mat4::from_scale(Vec3::splat(self.scale))
            * Mat4::from_translation(Vec3::NEG_Y * self.sole)
    }
}

impl Rig {
    pub fn new(cast: &Cast) -> Rig {
        Rig {
            cloths: cast
                .sockets
                .hems
                .iter()
                .map(|&hem| Cloth::new(hem))
                .collect(),
            trail: Trail::default(),
        }
    }

    pub fn settle(&mut self) {
        self.cloths.iter_mut().for_each(Cloth::settle);
    }

    pub fn update(&mut self, dt: f32, actor: &Actor) {
        let root = actor.place.root();
        let sockets = &actor.cast.sockets;
        if let Some(hips) = &sockets.hips {
            let core = root.transform_point3(Vec3::from(hips.origin(actor.skeleton)));
            let bone = root * Mat4::from_cols_array(&hips.matrix(actor.skeleton));
            self.cloths
                .iter_mut()
                .for_each(|cloth| cloth.update(dt, &bone, core));
        }
        if let Some((hand, ends)) = &sockets.blade {
            let hand = root * Mat4::from_cols_array(&hand.matrix(actor.skeleton));
            self.trail.update(
                dt,
                (actor.striking && dt > 0.0).then(|| ends.map(|p| hand.transform_point3(p))),
            );
        }
    }
}

pub fn body(actor: &Actor) -> Body {
    let [r, g, b] = linear(actor.look.rim);
    let mut body = Body::still([r, g, b, RIM], actor.look.outline);
    body.outline[3] = actor.flash;
    let root = actor.place.root();
    for (slot, bone) in body.joints.iter_mut().zip(&actor.cast.bones) {
        *slot = (root * Mat4::from_cols_array(&bone.matrix(actor.skeleton))).to_cols_array_2d();
    }
    body
}
