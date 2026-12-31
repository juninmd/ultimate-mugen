use super::buffers::{paint, Mesh, Stream};
use super::frame::{Body, FxVertex, Paint, Scene, Surface, View};
use super::layouts::Layouts;
use super::pipelines::{Pipelines, DEPTH};
use super::targets::{attachment, Targets};
use super::{Backdrop, BackdropTarget, Sprites};
use std::collections::HashMap;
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
    meshes: HashMap<*const Surface, (Rc<Surface>, Mesh)>,
    plain: wgpu::BindGroup,
    view: wgpu::Buffer,
    bodies: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    sun_group: wgpu::BindGroup,
    view_group: wgpu::BindGroup,
    shadow: wgpu::TextureView,
    targets: Option<Targets>,
    loose: [Stream; 2],
    marks: Stream,
    glow: Stream,
}

pub struct Stage3d {
    pub scene: Scene,
    live: Option<Device>,
}

impl Stage3d {
    pub fn new(scene: Scene) -> Stage3d {
        Stage3d { scene, live: None }
    }
}

fn uniform(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    size: usize,
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ume-3d-uniform"),
        size: size as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ume-3d-uniform"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    (buffer, group)
}

impl Device {
    fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        samples: u32,
    ) -> Device {
        let layouts = Layouts::new(device);
        let (view, sun_group) = uniform(device, &layouts.sun_view, size_of::<View>());
        let shadow = attachment(
            device,
            "ume-3d-shadow",
            [SHADOW_SIDE; 2],
            1,
            DEPTH,
            wgpu::TextureUsages::TEXTURE_BINDING,
        );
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
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: view.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        Device {
            device: device.clone(),
            samples,
            pipelines: Pipelines::new(device, &layouts, format, samples),
            meshes: HashMap::new(),
            plain: paint(
                device,
                queue,
                &layouts.paint,
                &Paint {
                    size: [1, 1],
                    rgba: vec![255; 4],
                },
            ),
            bodies: Vec::new(),
            layouts,
            view,
            sun_group,
            view_group,
            shadow,
            targets: None,
            loose: [
                Stream::new(device, 32 << 10, wgpu::BufferUsages::VERTEX),
                Stream::new(device, 8 << 10, wgpu::BufferUsages::INDEX),
            ],
            marks: Stream::new(device, 8 << 10, wgpu::BufferUsages::VERTEX),
            glow: Stream::new(device, 64 << 10, wgpu::BufferUsages::VERTEX),
        }
    }

    fn upload(&mut self, queue: &wgpu::Queue, scene: &Scene) {
        let mut view = scene.view;
        view.params[1] = 1.0 / SHADOW_SIDE as f32;
        view.sun[3] = if scene.shadows { 1.0 } else { 0.0 };
        queue.write_buffer(&self.view, 0, bytemuck::bytes_of(&view));
        while self.bodies.len() <= scene.figures.len() {
            self.bodies
                .push(uniform(&self.device, &self.layouts.body, size_of::<Body>()));
        }
        for figure in &scene.figures {
            self.meshes
                .entry(Rc::as_ptr(&figure.surface))
                .or_insert_with(|| {
                    (
                        figure.surface.clone(),
                        Mesh::fixed(&self.device, queue, &self.layouts.paint, &figure.surface),
                    )
                });
        }
        for (body, (buffer, _)) in scene
            .figures
            .iter()
            .map(|f| &f.body)
            .chain([&scene.loose_body])
            .zip(&self.bodies)
        {
            queue.write_buffer(buffer, 0, bytemuck::bytes_of(body));
        }
        self.loose[0].write(
            &self.device,
            queue,
            bytemuck::cast_slice(&scene.loose.vertices),
        );
        self.loose[1].write(
            &self.device,
            queue,
            bytemuck::cast_slice(&scene.loose.indices),
        );
        self.marks
            .write(&self.device, queue, bytemuck::cast_slice(&scene.marks));
        self.glow
            .write(&self.device, queue, bytemuck::cast_slice(&scene.glow));
    }

    fn draw_bodies(&self, pass: &mut wgpu::RenderPass, scene: &Scene, painted: bool, loose: bool) {
        let meshes = scene
            .figures
            .iter()
            .filter_map(|f| self.meshes.get(&Rc::as_ptr(&f.surface)));
        for ((_, mesh), (_, group)) in meshes.zip(&self.bodies) {
            pass.set_bind_group(1, group, &[]);
            if painted {
                pass.set_bind_group(2, mesh.paint.as_ref().unwrap_or(&self.plain), &[]);
            }
            pass.set_vertex_buffer(0, mesh.vertices.slice(..));
            pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..mesh.count, 0, 0..1);
        }
        if loose && !scene.loose.indices.is_empty() {
            pass.set_bind_group(1, &self.bodies[scene.figures.len()].1, &[]);
            if painted {
                pass.set_bind_group(2, &self.plain, &[]);
            }
            pass.set_vertex_buffer(0, self.loose[0].slice());
            pass.set_index_buffer(self.loose[1].slice(), wgpu::IndexFormat::Uint16);
            pass.draw_indexed(0..scene.loose.indices.len() as u32, 0, 0..1);
        }
    }

    fn shine(&self, pass: &mut wgpu::RenderPass, stream: &Stream, vertices: &[FxVertex]) {
        if !vertices.is_empty() {
            pass.set_bind_group(0, &self.view_group, &[]);
            pass.set_pipeline(&self.pipelines.glow);
            pass.set_vertex_buffer(0, stream.slice());
            pass.draw(0..vertices.len() as u32, 0..1);
        }
    }

    fn cast(&self, encoder: &mut wgpu::CommandEncoder, scene: &Scene) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ume-3d-shadow"),
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.shadow,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipelines.shadow);
        pass.set_bind_group(0, &self.sun_group, &[]);
        self.draw_bodies(&mut pass, scene, false, true);
    }

    fn paint(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        targets: &Targets,
        scene: &Scene,
        sprites: Sprites,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ume-3d"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: targets.color.as_ref().unwrap_or(view),
                depth_slice: None,
                resolve_target: targets.color.as_ref().map(|_| view),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: if targets.color.is_some() {
                        wgpu::StoreOp::Discard
                    } else {
                        wgpu::StoreOp::Store
                    },
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        let p = &self.pipelines;
        pass.set_bind_group(0, &self.view_group, &[]);
        pass.set_pipeline(&p.mesh);
        self.draw_bodies(&mut pass, scene, true, true);
        pass.set_pipeline(&p.outline);
        self.draw_bodies(&mut pass, scene, true, false);
        for (pipeline, vertices) in [
            (&p.floor, FLOOR_VERTICES),
            (&p.wall, WALL_VERTICES),
            (&p.sea, SEA_VERTICES),
            (&p.sky, 3),
        ] {
            pass.set_pipeline(pipeline);
            pass.draw(0..vertices, 0..1);
        }
        self.shine(&mut pass, &self.marks, &scene.marks);
        sprites(&mut pass);
        pass.set_scissor_rect(0, 0, targets.key.0[0], targets.key.0[1]);
        self.shine(&mut pass, &self.glow, &scene.glow);
    }
}

impl Backdrop for Stage3d {
    fn samples(&self) -> u32 {
        if self.scene.smooth_edges {
            SMOOTH
        } else {
            1
        }
    }

    fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: BackdropTarget,
        sprites: Sprites,
    ) {
        let samples = self.samples();
        let scene = &self.scene;
        let live = match self.live.take().filter(|live| live.device == *device) {
            Some(mut live) if live.samples != samples => {
                live.pipelines = Pipelines::new(device, &live.layouts, target.format, samples);
                live.samples = samples;
                live
            }
            Some(live) => live,
            None => Device::new(device, queue, target.format, samples),
        };
        let live = self.live.insert(live);
        live.upload(queue, scene);
        if scene.shadows {
            live.cast(encoder, scene);
        }
        let targets = live
            .targets
            .take()
            .filter(|t| t.key == (target.size, samples))
            .unwrap_or_else(|| Targets::new(device, target.size, samples, target.format));
        live.paint(encoder, target.view, &targets, scene, sprites);
        live.targets = Some(targets);
    }
}
