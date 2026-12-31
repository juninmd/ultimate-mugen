mod buffers;
mod frame;
mod layouts;
mod pipelines;
pub mod shaders;
mod stage;
mod targets;

pub use frame::{Body, Figure, FxVertex, MeshVertex, Paint, Scene, Surface, View, MAX_JOINTS};
pub use pipelines::DEPTH;
pub use stage::Stage3d;

pub type Sprites<'a> = &'a dyn Fn(&mut wgpu::RenderPass);

pub trait Backdrop {
    fn samples(&self) -> u32;
    fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: BackdropTarget,
        sprites: Sprites,
    );
}

pub struct BackdropTarget<'a> {
    pub view: &'a wgpu::TextureView,
    pub format: wgpu::TextureFormat,
    pub size: [u32; 2],
}
