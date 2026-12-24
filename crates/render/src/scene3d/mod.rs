mod buffers;
mod frame;
mod layouts;
mod pipelines;
pub mod shaders;
mod stage;
mod targets;

pub use frame::{Body, FxVertex, MeshVertex, Scene, Surface, View, MAX_JOINTS};
pub use stage::Stage3d;

pub trait Backdrop {
    fn draw(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, target: BackdropTarget);
}

pub struct BackdropTarget<'a> {
    pub view: &'a wgpu::TextureView,
    pub format: wgpu::TextureFormat,
    pub size: [u32; 2],
}
