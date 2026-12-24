use std::path::Path;
use ume_arena3d::{Bout, Intent, Level};
use ume_arena3d_view::{Framing, Hero, Kit, Mode, Theater};
use ume_render::scene3d::{Backdrop, BackdropTarget};

const SIZE: [u32; 2] = [1280, 720];
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

struct Studio {
    device: wgpu::Device,
    queue: wgpu::Queue,
    texture: wgpu::Texture,
}

impl Studio {
    fn open() -> Studio {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("a graphics adapter");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_limits: wgpu::Limits::downlevel_webgl2_defaults(), ..Default::default() })).expect("a device");
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: SIZE[0], height: SIZE[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        Studio { device, queue, texture }
    }

    fn shoot(&self, theater: &Theater, path: &Path) {
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (SIZE[0] * SIZE[1] * 4) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let view = self.texture.create_view(&Default::default());
        theater.stage().borrow_mut().draw(&self.device, &self.queue, &mut encoder, BackdropTarget { view: &view, format: FORMAT, size: SIZE });
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIZE[0] * 4), rows_per_image: None };
        encoder.copy_texture_to_buffer(self.texture.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buffer, layout }, self.texture.size());
        self.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("readback"));
        self.device.poll(wgpu::PollType::wait_indefinitely()).expect("finished frame");
        let mut png = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).expect("image file")), SIZE[0], SIZE[1]);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.write_header().and_then(|mut w| w.write_image_data(&buffer.slice(..).get_mapped_range().expect("mapped image"))).expect("image");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = Path::new(args.get(1).map_or("target", String::as_str));
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/arena3d");
    let read = |name: &str| std::fs::read(assets.join(name)).expect("arena asset");
    let kit = Kit::read(&read("arena.glb"), &read("alvor.glb"), &read("vespera.glb")).expect("arena assets");
    let studio = Studio::open();
    let framing = Framing { aspect: 16.0 / 9.0, shift: [0.0; 2], shadows: true, smooth_edges: true, calm: false };
    for (name, mode) in [("behind", Mode::Behind), ("side", Mode::Side)] {
        let mut theater = Theater::new(&kit, [Hero::Alvor, Hero::Vespera], mode);
        let mut bout = Bout::versus(Level::Hard, 11);
        for frame in 0..=600 {
            let intent = Intent { z: if frame % 90 < 40 { 1.0 } else { 0.0 }, x: if frame % 200 > 150 { 1.0 } else { 0.0 }, light: frame % 23 == 0, heavy: frame % 91 == 0, wave: frame % 170 == 0, ..Intent::default() };
            let beat = bout.advance(1.0 / 60.0, theater.rail.steer(intent));
            theater.update(&mut bout, beat, framing);
            if [40, 300, 420, 520, 600].contains(&frame) {
                studio.shoot(&theater, &out.join(format!("{name}-{frame}.png")));
            }
        }
    }
}
