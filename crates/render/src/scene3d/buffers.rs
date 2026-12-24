use wgpu::util::DeviceExt;

pub struct Mesh {
    pub vertices: wgpu::Buffer,
    pub indices: wgpu::Buffer,
    pub count: u32,
}

impl Mesh {
    pub fn fixed(device: &wgpu::Device, surface: &super::Surface) -> Mesh {
        let buffer = |label, contents: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(label), contents, usage });
        Mesh {
            vertices: buffer("ume-3d-vertices", bytemuck::cast_slice(&surface.vertices), wgpu::BufferUsages::VERTEX),
            indices: buffer("ume-3d-indices", &even(&surface.indices), wgpu::BufferUsages::INDEX),
            count: surface.indices.len() as u32,
        }
    }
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
        Stream { buffer: Self::make(device, bytes, usage), usage }
    }

    fn make(device: &wgpu::Device, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor { label: Some("ume-3d-stream"), size, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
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
