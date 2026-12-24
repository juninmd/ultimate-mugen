use crate::looks::Hero;
use std::rc::Rc;
use ume_model3d::{ModelError, Puppet};
use ume_render::scene3d::{MeshVertex, Surface, MAX_JOINTS};

pub struct Cast {
    pub puppet: Rc<Puppet>,
    pub surface: Rc<Surface>,
}

pub struct Kit {
    pub arena: Rc<Surface>,
    pub cast: [Cast; 2],
}

fn surface(puppet: &mut Puppet) -> Rc<Surface> {
    let mesh = std::mem::take(&mut puppet.mesh);
    let bytes = |v: [f32; 4]| v.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8);
    let vertices = (0..mesh.positions.len())
        .map(|i| {
            let [x, y, z] = mesh.normals[i].map(|v| (v.clamp(-1.0, 1.0) * 127.0).round() as i8);
            MeshVertex { position: mesh.positions[i], normal: [x, y, z, 0], color: bytes(mesh.colors[i]), joints: mesh.joints[i], weights: bytes(mesh.weights[i]) }
        })
        .collect();
    Rc::new(Surface { vertices, indices: mesh.indices })
}

impl Kit {
    pub fn read(arena: &[u8], alvor: &[u8], vespera: &[u8]) -> Result<Kit, ModelError> {
        let mut arena = Puppet::read(arena)?;
        let mut first = Puppet::read(alvor)?;
        let mut second = Puppet::read(vespera)?;
        second.borrow_clips(&first);
        for puppet in [&arena, &first, &second] {
            if puppet.mesh.joints.iter().flatten().any(|&j| j as usize >= MAX_JOINTS) {
                return Err(ModelError::OutOfRange("joint"));
            }
        }
        let cast = |puppet: &mut Puppet| surface(puppet);
        let surfaces = [cast(&mut first), cast(&mut second)];
        let [a, b] = surfaces;
        Ok(Kit { arena: surface(&mut arena), cast: [Cast { puppet: Rc::new(first), surface: a }, Cast { puppet: Rc::new(second), surface: b }] })
    }

    pub fn cast(&self, hero: Hero) -> &Cast {
        &self.cast[hero as usize]
    }
}
