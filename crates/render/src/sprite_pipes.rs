use crate::batch::{Blend, Vertex};
use crate::scene3d::DEPTH;
use crate::SHADER;

const ATTRIBUTES: [wgpu::VertexAttribute; 7] = wgpu::vertex_attr_array![0 => Float32x2, 6 => Float32x2, 1 => Float32x2, 2 => Uint32, 3 => Unorm16x4, 4 => Unorm16x4, 5 => Float32];

pub type Trio = [wgpu::RenderPipeline; 3];

pub struct SpritePipes {
    pub flat: Trio,
    world: Option<(u32, Trio)>,
    layout: wgpu::PipelineLayout,
    module: wgpu::ShaderModule,
    format: wgpu::TextureFormat,
}

fn blend_state(b: Blend) -> wgpu::BlendState {
    let c = |src, dst, operation| wgpu::BlendComponent {
        src_factor: src,
        dst_factor: dst,
        operation,
    };
    use wgpu::{BlendFactor as F, BlendOperation as O};
    match b {
        Blend::Alpha => wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
        Blend::Add => wgpu::BlendState {
            color: c(F::One, F::One, O::Add),
            alpha: c(F::Zero, F::One, O::Add),
        },
        Blend::Sub => wgpu::BlendState {
            color: c(F::One, F::One, O::ReverseSubtract),
            alpha: c(F::Zero, F::One, O::Add),
        },
    }
}

fn trio(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    world: Option<u32>,
) -> Trio {
    let depth = world.map(|_| wgpu::DepthStencilState {
        format: DEPTH,
        depth_write_enabled: Some(false),
        depth_compare: Some(wgpu::CompareFunction::LessEqual),
        stencil: Default::default(),
        bias: Default::default(),
    });
    [Blend::Alpha, Blend::Add, Blend::Sub].map(|blend| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ume-sprite-pipeline"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &ATTRIBUTES,
                })],
            },
            primitive: Default::default(),
            depth_stencil: depth.clone(),
            multisample: wgpu::MultisampleState {
                count: world.unwrap_or(1),
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend_state(blend)),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    })
}

impl SpritePipes {
    pub fn new(
        device: &wgpu::Device,
        group: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> SpritePipes {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ume-sprite"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ume-sprite-pl"),
            bind_group_layouts: &[Some(group)],
            immediate_size: 0,
        });
        SpritePipes {
            flat: trio(device, &layout, &module, format, None),
            world: None,
            layout,
            module,
            format,
        }
    }

    pub fn ready(&mut self, device: &wgpu::Device, samples: u32) {
        if self
            .world
            .as_ref()
            .is_none_or(|(count, _)| *count != samples)
        {
            self.world = Some((
                samples,
                trio(
                    device,
                    &self.layout,
                    &self.module,
                    self.format,
                    Some(samples),
                ),
            ));
        }
    }

    pub fn world(&self) -> Option<&Trio> {
        self.world.as_ref().map(|(_, trio)| trio)
    }
}
