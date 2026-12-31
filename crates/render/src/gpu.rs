use crate::atlas::Rect;
use crate::batch::{Batch, DrawCall, Vertex};
use crate::sprite_pipes::{SpritePipes, Trio};
use crate::PALETTE_ROWS;
use wgpu::util::DeviceExt;

pub struct Target<'a> {
    pub view: &'a wgpu::TextureView,
    pub size: [f32; 2],
    pub clear: Option<wgpu::Color>,
}

pub struct Renderer {
    pub atlas_size: [u32; 2],
    pipes: SpritePipes,
    bind_groups: [wgpu::BindGroup; 2],
    pub large: crate::large::Large,
    linear: bool,
    scissor_scale: [f32; 2],
    globals: wgpu::Buffer,
    index_tex: wgpu::Texture,
    rgba_tex: wgpu::Texture,
    palette_tex: wgpu::Texture,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    vcap: u64,
    icap: u64,
    iscratch: Vec<u16>,
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    w: u32,
    h: u32,
    format: wgpu::TextureFormat,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn write_region(queue: &wgpu::Queue, tex: &wgpu::Texture, r: Rect, bpp: u32, data: &[u8]) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: r.x,
                y: r.y,
                z: 0,
            },
            aspect: wgpu::TextureAspect::All,
        },
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(r.w * bpp),
            rows_per_image: Some(r.h),
        },
        wgpu::Extent3d {
            width: r.w,
            height: r.h,
            depth_or_array_layers: 1,
        },
    );
}

fn prefill_web_atlas(queue: &wgpu::Queue, tex: &wgpu::Texture, w: u32, h: u32, bpp: u32) {
    const BAND: u32 = 256;
    let zeros = vec![0u8; (w * BAND.min(h) * bpp) as usize];
    let mut y = 0;
    while y < h {
        let rows = BAND.min(h - y);
        write_region(
            queue,
            tex,
            Rect {
                x: 0,
                y,
                w,
                h: rows,
            },
            bpp,
            &zeros[..(w * rows * bpp) as usize],
        );
        y += rows;
    }
}

impl Renderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        atlas_size: [u32; 2],
    ) -> Self {
        let [aw, ah] = atlas_size;
        let index_tex = texture(
            device,
            "ume-index-atlas",
            aw,
            ah,
            wgpu::TextureFormat::R8Unorm,
        );
        let rgba_tex = texture(
            device,
            "ume-rgba-atlas",
            aw,
            ah,
            wgpu::TextureFormat::Rgba8Unorm,
        );
        let palette_tex = texture(
            device,
            "ume-palettes",
            256,
            PALETTE_ROWS,
            wgpu::TextureFormat::Rgba8Unorm,
        );
        if cfg!(target_arch = "wasm32") {
            prefill_web_atlas(queue, &index_tex, aw, ah, 1);
            prefill_web_atlas(queue, &rgba_tex, aw, ah, 4);
            prefill_web_atlas(queue, &palette_tex, 256, PALETTE_ROWS, 4);
        }
        let globals = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ume-globals"),
            contents: &[0u8; 16],
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let nearest = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ume-nearest"),
            ..Default::default()
        });
        let linear = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ume-linear"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let tex_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ume-sprite-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                tex_entry(1),
                tex_entry(2),
                tex_entry(3),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let view = |t: &wgpu::Texture| t.create_view(&wgpu::TextureViewDescriptor::default());
        let (iv, rv, pv) = (view(&index_tex), view(&rgba_tex), view(&palette_tex));
        let bind_group = |sampler: &wgpu::Sampler| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ume-sprite-bind"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: globals.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&iv),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&rv),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&pv),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            })
        };
        let bind_groups = [bind_group(&nearest), bind_group(&linear)];
        let large = crate::large::Large::new(
            layout.clone(),
            globals.clone(),
            [nearest.clone(), linear.clone()],
            iv.clone(),
            pv.clone(),
        );
        let pipes = SpritePipes::new(device, &layout, format);
        let (vcap, icap) = (4096u64, 6144u64);
        let vbuf = Self::buffer(
            device,
            vcap * std::mem::size_of::<Vertex>() as u64,
            wgpu::BufferUsages::VERTEX,
        );
        let ibuf = Self::buffer(device, icap * 4, wgpu::BufferUsages::INDEX);
        Renderer {
            atlas_size,
            pipes,
            bind_groups,
            large,
            linear: false,
            scissor_scale: [1.0, 1.0],
            globals,
            index_tex,
            rgba_tex,
            palette_tex,
            vbuf,
            ibuf,
            vcap,
            icap,
            iscratch: Vec::new(),
        }
    }

    fn buffer(device: &wgpu::Device, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ume-batch"),
            size,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn set_linear(&mut self, linear: bool) {
        self.linear = linear;
    }

    pub fn set_scissor_scale(&mut self, scale: [f32; 2]) {
        self.scissor_scale = scale;
    }

    pub fn upload_indexed(&self, queue: &wgpu::Queue, r: Rect, pixels: &[u8]) {
        write_region(queue, &self.index_tex, r, 1, pixels);
    }

    pub fn upload_rgba(&self, queue: &wgpu::Queue, r: Rect, pixels: &[u8]) {
        if r.x == 0
            || r.y == 0
            || r.x + r.w >= self.atlas_size[0]
            || r.y + r.h >= self.atlas_size[1]
            || r.w == 0
            || r.h == 0
        {
            write_region(queue, &self.rgba_tex, r, 4, pixels);
            return;
        }
        let stride = r.w as usize * 4;
        let mut padded = Vec::with_capacity((stride + 8) * (r.h as usize + 2));
        for y in 0..r.h as usize + 2 {
            let row = y.saturating_sub(1).min(r.h as usize - 1);
            let pixels = &pixels[row * stride..(row + 1) * stride];
            padded.extend_from_slice(&pixels[..4]);
            padded.extend_from_slice(pixels);
            padded.extend_from_slice(&pixels[stride - 4..]);
        }
        let outer = Rect {
            x: r.x - 1,
            y: r.y - 1,
            w: r.w + 2,
            h: r.h + 2,
        };
        write_region(queue, &self.rgba_tex, outer, 4, &padded);
    }

    pub fn set_palette(&self, queue: &wgpu::Queue, row: u32, colors: &[[u8; 4]; 256]) {
        write_region(
            queue,
            &self.palette_tex,
            Rect {
                x: 0,
                y: row,
                w: 256,
                h: 1,
            },
            4,
            bytemuck::cast_slice(colors),
        );
    }

    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: Target,
        batch: &Batch,
    ) {
        self.prepare(device, queue, target.size, batch);
        self.draw_calls(encoder, target, batch, 0..batch.calls.len());
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: [f32; 2],
        batch: &Batch,
    ) {
        if batch.vertices.len() as u64 > self.vcap {
            self.vcap = (batch.vertices.len() as u64).next_power_of_two();
            self.vbuf = Self::buffer(
                device,
                self.vcap * std::mem::size_of::<Vertex>() as u64,
                wgpu::BufferUsages::VERTEX,
            );
        }
        if batch.indices.len() as u64 > self.icap {
            self.icap = (batch.indices.len() as u64).next_power_of_two();
            self.ibuf = Self::buffer(device, self.icap * 4, wgpu::BufferUsages::INDEX);
        }
        queue.write_buffer(
            &self.globals,
            0,
            bytemuck::cast_slice(&[screen[0], screen[1], 0.0, 0.0]),
        );
        if batch.vertices.is_empty() {
            return;
        }
        queue.write_buffer(&self.vbuf, 0, bytemuck::cast_slice(&batch.vertices));
        if batch.fits_u16() {
            self.iscratch.clear();
            self.iscratch
                .extend(batch.indices.iter().map(|&i| i as u16));
            if self.iscratch.len() % 2 == 1 {
                self.iscratch.push(0);
            }
            queue.write_buffer(&self.ibuf, 0, bytemuck::cast_slice(&self.iscratch));
        } else {
            queue.write_buffer(&self.ibuf, 0, bytemuck::cast_slice(&batch.indices));
        }
    }

    pub fn draw_calls(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: Target,
        batch: &Batch,
        calls: std::ops::Range<usize>,
    ) {
        let load = target
            .clear
            .map(wgpu::LoadOp::Clear)
            .unwrap_or(wgpu::LoadOp::Load);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ume-sprites"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        let calls =
            &batch.calls[calls.start.min(batch.calls.len())..calls.end.min(batch.calls.len())];
        let [w, h] =
            [0, 1].map(|i| (target.size[i] * self.scissor_scale[i]).round().max(1.0) as u32);
        self.run(
            &mut pass,
            batch,
            calls.iter().filter(|c| !c.world),
            &self.pipes.flat,
            [w, h],
        );
    }

    pub fn prepare_world(&mut self, device: &wgpu::Device, samples: u32) {
        self.pipes.ready(device, samples);
    }

    pub fn draw_world(&self, pass: &mut wgpu::RenderPass, batch: &Batch, size: [u32; 2]) {
        let Some(pipelines) = self.pipes.world() else {
            return;
        };
        self.run(
            pass,
            batch,
            batch.calls.iter().filter(|c| c.world),
            pipelines,
            size,
        );
    }

    fn run<'a>(
        &self,
        pass: &mut wgpu::RenderPass,
        batch: &Batch,
        calls: impl Iterator<Item = &'a DrawCall>,
        pipelines: &Trio,
        [tw, th]: [u32; 2],
    ) {
        let mut bound = u32::MAX;
        pass.set_vertex_buffer(0, self.vbuf.slice(..));
        pass.set_index_buffer(
            self.ibuf.slice(..),
            if batch.fits_u16() {
                wgpu::IndexFormat::Uint16
            } else {
                wgpu::IndexFormat::Uint32
            },
        );
        let [kx, ky] = self.scissor_scale;
        let scaled = |v: u32, k: f32| (v as f32 * k).round() as u32;
        for c in calls {
            let [x, y, w, h] = c
                .scissor
                .map(|[x, y, w, h]| {
                    let (x, y) = (scaled(x, kx).min(tw), scaled(y, ky).min(th));
                    [x, y, scaled(w, kx).min(tw - x), scaled(h, ky).min(th - y)]
                })
                .unwrap_or([0, 0, tw, th]);
            if w == 0 || h == 0 {
                continue;
            }
            pass.set_scissor_rect(x, y, w, h);
            if c.bind != bound {
                let group = if c.bind == 0 {
                    Some(&self.bind_groups[self.linear as usize])
                } else {
                    self.large.group(c.bind, self.linear)
                };
                let Some(group) = group else { continue };
                bound = c.bind;
                pass.set_bind_group(0, group, &[]);
            }
            pass.set_pipeline(&pipelines[c.blend as usize]);
            pass.draw_indexed(c.first_index..c.first_index + c.index_count, 0, 0..1);
        }
    }
}
