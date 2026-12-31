use bytemuck::{Pod, Zeroable};
use std::rc::Rc;

pub const MAX_JOINTS: usize = 128;
pub type Mat4 = [[f32; 4]; 4];

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [i8; 4],
    pub color: [u8; 4],
    pub joints: [u8; 4],
    pub weights: [u8; 4],
    pub uv: [u16; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct FxVertex {
    pub position: [f32; 3],
    pub color: [u8; 4],
}

pub struct Paint {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
}

#[derive(Default)]
pub struct Surface {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u16>,
    pub paint: Option<Paint>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Body {
    pub rim: [f32; 4],
    pub outline: [f32; 4],
    pub joints: [Mat4; MAX_JOINTS],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct View {
    pub proj: Mat4,
    pub unproj: Mat4,
    pub sun_proj: Mat4,
    pub eye: [f32; 4],
    pub sun: [f32; 4],
    pub params: [f32; 4],
}

pub struct Figure {
    pub surface: Rc<Surface>,
    pub body: Body,
}

pub struct Scene {
    pub view: View,
    pub figures: Vec<Figure>,
    pub loose: Surface,
    pub loose_body: Body,
    pub marks: Vec<FxVertex>,
    pub glow: Vec<FxVertex>,
    pub shadows: bool,
    pub smooth_edges: bool,
}

impl Body {
    pub fn still(rim: [f32; 4], outline: [f32; 3]) -> Body {
        let mut joint = [[0.0; 4]; 4];
        for (i, column) in joint.iter_mut().enumerate() {
            column[i] = 1.0;
        }
        Body {
            rim,
            outline: [outline[0], outline[1], outline[2], 0.0],
            joints: [joint; MAX_JOINTS],
        }
    }
}
