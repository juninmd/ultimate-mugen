use super::pipelines::DEPTH;

pub struct Targets {
    pub key: ([u32; 2], u32),
    pub color: Option<wgpu::TextureView>,
    pub depth: wgpu::TextureView,
}

pub fn attachment(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 2],
    samples: u32,
    format: wgpu::TextureFormat,
    extra: wgpu::TextureUsages,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | extra,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

impl Targets {
    pub fn new(
        device: &wgpu::Device,
        size: [u32; 2],
        samples: u32,
        format: wgpu::TextureFormat,
    ) -> Targets {
        let none = wgpu::TextureUsages::empty();
        Targets {
            key: (size, samples),
            color: (samples > 1)
                .then(|| attachment(device, "ume-3d-color", size, samples, format, none)),
            depth: attachment(device, "ume-3d-depth", size, samples, DEPTH, none),
        }
    }
}
