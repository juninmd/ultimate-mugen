use wgpu::util::DeviceExt;

pub struct Mesh {
    pub vertices: wgpu::Buffer,
    pub indices: wgpu::Buffer,
    pub count: u32,
    pub paint: Option<wgpu::BindGroup>,
}

impl Mesh {
    pub fn fixed(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        surface: &super::Surface,
    ) -> Mesh {
        let buffer = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        Mesh {
            vertices: buffer(
                "ume-3d-vertices",
                bytemuck::cast_slice(&surface.vertices),
                wgpu::BufferUsages::VERTEX,
            ),
            indices: buffer(
                "ume-3d-indices",
                &even(&surface.indices),
                wgpu::BufferUsages::INDEX,
            ),
            count: surface.indices.len() as u32,
            paint: surface
                .paint
                .as_ref()
                .map(|p| paint(device, queue, layout, p)),
        }
    }
}

pub fn paint(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    image: &super::Paint,
) -> wgpu::BindGroup {
    let size = wgpu::Extent3d {
        width: image.size[0],
        height: image.size[1],
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ume-3d-paint"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let rows = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(size.width * 4),
        rows_per_image: None,
    };
    queue.write_texture(texture.as_image_copy(), &image.rgba, rows, size);
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("ume-3d-paint"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ume-3d-paint"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(
                    &texture.create_view(&Default::default()),
                ),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    })
}

fn even(indices: &[u16]) -> Vec<u8> {
    let mut bytes = bytemuck::cast_slice::<u16, u8>(indices).to_vec();
    bytes.resize(bytes.len().next_multiple_of(4), 0);
    bytes
}

pub struct Stream {
    buffer: wgpu::Buffer,
    usage: wgpu::BufferUsages,
}

impl Stream {
    pub fn new(device: &wgpu::Device, bytes: u64, usage: wgpu::BufferUsages) -> Stream {
        Stream {
            buffer: Self::make(device, bytes, usage),
            usage,
        }
    }

    fn make(device: &wgpu::Device, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ume-3d-stream"),
            size,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        if bytes.len() as u64 > self.buffer.size() {
            self.buffer = Self::make(device, (bytes.len() as u64).next_power_of_two(), self.usage);
        }
        let whole = bytes.len() / 4 * 4;
        queue.write_buffer(&self.buffer, 0, &bytes[..whole]);
        if whole < bytes.len() {
            let mut last = [0u8; 4];
            last[..bytes.len() - whole].copy_from_slice(&bytes[whole..]);
            queue.write_buffer(&self.buffer, whole as u64, &last);
        }
    }

    pub fn slice(&self) -> wgpu::BufferSlice<'_> {
        self.buffer.slice(..)
    }
}
