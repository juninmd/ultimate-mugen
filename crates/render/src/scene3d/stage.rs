use super::buffers::{Mesh, Stream};
use super::frame::{Body, Scene, Surface, View};
use super::layouts::Layouts;
use super::pipelines::{Pipelines, DEPTH};
use super::targets::{attachment, Targets};
use super::{Backdrop, BackdropTarget};
use std::rc::Rc;

const SHADOW_SIDE: u32 = 1024;
const SMOOTH: u32 = 4;
const FLOOR_VERTICES: u32 = 96 * 3;
const WALL_VERTICES: u32 = 72 * 16 * 6;
const SEA_VERTICES: u32 = 64 * 6;

struct Device {
    device: wgpu::Device,
    samples: u32,
    layouts: Layouts,
    pipelines: Pipelines,
    meshes: Vec<Mesh>,
    view: wgpu::Buffer,
    bodies: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    sun_group: wgpu::BindGroup,
    view_group: wgpu::BindGroup,
    shadow: wgpu::TextureView,
    targets: Option<Targets>,
    loose: [Stream; 2],
    glow: Stream,
}

pub struct Stage3d {
    surfaces: Vec<Rc<Surface>>,
    pub scene: Scene,
    live: Option<Device>,
}

impl Stage3d {
    pub fn new(surfaces: Vec<Rc<Surface>>, scene: Scene) -> Stage3d {
        Stage3d { surfaces, scene, live: None }
    }
}

fn uniform(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, size: usize) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ume-3d-uniform"), size: size as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("ume-3d-uniform"), layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() }] });
    (buffer, group)
}

impl Device {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat, samples: u32, surfaces: &[Rc<Surface>]) -> Device {
        let layouts = Layouts::new(device);
        let (view, sun_group) = uniform(device, &layouts.sun_view, size_of::<View>());
        let shadow = attachment(device, "ume-3d-shadow", [SHADOW_SIDE; 2], 1, DEPTH, wgpu::TextureUsages::TEXTURE_BINDING);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ume-3d-shadow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let view_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ume-3d-view"),
            layout: &layouts.view,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: view.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&shadow) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });
        Device {
            device: device.clone(),
            samples,
            pipelines: Pipelines::new(device, &layouts, format, samples),
            meshes: surfaces.iter().map(|s| Mesh::fixed(device, s)).collect(),
            bodies: (0..surfaces.len() + 1).map(|_| uniform(device, &layouts.body, size_of::<Body>())).collect(),
            layouts,
            view,
            sun_group,
            view_group,
            shadow,
            targets: None,
            loose: [Stream::new(device, 32 << 10, wgpu::BufferUsages::VERTEX), Stream::new(device, 8 << 10, wgpu::BufferUsages::INDEX)],
            glow: Stream::new(device, 64 << 10, wgpu::BufferUsages::VERTEX),
        }
    }

    fn upload(&mut self, queue: &wgpu::Queue, scene: &Scene) {
        let mut view = scene.view;
        view.params[1] = 1.0 / SHADOW_SIDE as f32;
        view.sun[3] = if scene.shadows { 1.0 } else { 0.0 };
        queue.write_buffer(&self.view, 0, bytemuck::bytes_of(&view));
        for (body, (buffer, _)) in scene.bodies.iter().chain([&scene.loose_body]).zip(&self.bodies) {
            queue.write_buffer(buffer, 0, bytemuck::bytes_of(body));
        }
        self.loose[0].write(&self.device, queue, bytemuck::cast_slice(&scene.loose.vertices));
        self.loose[1].write(&self.device, queue, bytemuck::cast_slice(&scene.loose.indices));
        self.glow.write(&self.device, queue, bytemuck::cast_slice(&scene.glow));
    }

    fn draw_bodies(&self, pass: &mut wgpu::RenderPass, loose: u32) {
        for (mesh, (_, group)) in self.meshes.iter().zip(&self.bodies) {
            pass.set_bind_group(1, group, &[]);
            pass.set_vertex_buffer(0, mesh.vertices.slice(..));
            pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..mesh.count, 0, 0..1);
        }
        if loose > 0 {
            pass.set_bind_group(1, &self.bodies[self.meshes.len()].1, &[]);
            pass.set_vertex_buffer(0, self.loose[0].slice());
            pass.set_index_buffer(self.loose[1].slice(), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..loose, 0, 0..1);
        }
    }

    fn cast(&self, encoder: &mut wgpu::CommandEncoder, loose: u32) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ume-3d-shadow"),
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.shadow,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipelines.shadow);
        pass.set_bind_group(0, &self.sun_group, &[]);
        self.draw_bodies(&mut pass, loose);
    }

    fn paint(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, targets: &Targets, loose: u32, glow: u32) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ume-3d"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: targets.color.as_ref().unwrap_or(view),
                depth_slice: None,
                resolve_target: targets.color.as_ref().map(|_| view),
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: if targets.color.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store } },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let p = &self.pipelines;
        pass.set_bind_group(0, &self.view_group, &[]);
        pass.set_pipeline(&p.mesh);
        self.draw_bodies(&mut pass, loose);
        pass.set_pipeline(&p.outline);
        self.draw_bodies(&mut pass, 0);
        for (pipeline, vertices) in [(&p.floor, FLOOR_VERTICES), (&p.wall, WALL_VERTICES), (&p.sea, SEA_VERTICES), (&p.sky, 3)] {
            pass.set_pipeline(pipeline);
            pass.draw(0..vertices, 0..1);
        }
        if glow > 0 {
            pass.set_pipeline(&p.glow);
            pass.set_vertex_buffer(0, self.glow.slice());
            pass.draw(0..glow, 0..1);
        }
    }
}

impl Backdrop for Stage3d {
    fn draw(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, target: BackdropTarget) {
        let scene = &self.scene;
        let samples = if scene.smooth_edges { SMOOTH } else { 1 };
        let live = match self.live.take().filter(|live| live.device == *device) {
            Some(mut live) if live.samples != samples => {
                live.pipelines = Pipelines::new(device, &live.layouts, target.format, samples);
                live.samples = samples;
                live
            }
            Some(live) => live,
            None => Device::new(device, target.format, samples, &self.surfaces),
        };
        let live = self.live.insert(live);
        live.upload(queue, scene);
        let (loose, glow) = (scene.loose.indices.len() as u32, scene.glow.len() as u32);
        if scene.shadows {
            live.cast(encoder, loose);
        }
        let targets = live.targets.take().filter(|t| t.key == (target.size, samples)).unwrap_or_else(|| Targets::new(device, target.size, samples, target.format));
        live.paint(encoder, target.view, &targets, loose, glow);
        live.targets = Some(targets);
    }
}
