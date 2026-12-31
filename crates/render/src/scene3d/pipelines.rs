use super::layouts::{fx_buffer, mesh_buffer, Layouts};
use super::shaders;

pub const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub struct Pipelines {
    pub shadow: wgpu::RenderPipeline,
    pub mesh: wgpu::RenderPipeline,
    pub outline: wgpu::RenderPipeline,
    pub floor: wgpu::RenderPipeline,
    pub wall: wgpu::RenderPipeline,
    pub sea: wgpu::RenderPipeline,
    pub sky: wgpu::RenderPipeline,
    pub glow: wgpu::RenderPipeline,
}

struct Recipe<'a> {
    layout: &'a wgpu::PipelineLayout,
    module: &'a wgpu::ShaderModule,
    entries: [&'static str; 2],
    buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    cull: Option<wgpu::Face>,
    writes_depth: bool,
    blend: Option<wgpu::BlendState>,
}

fn stencil(writes: bool, bias: wgpu::DepthBiasState) -> Option<wgpu::DepthStencilState> {
    Some(wgpu::DepthStencilState {
        format: DEPTH,
        depth_write_enabled: Some(writes),
        depth_compare: Some(wgpu::CompareFunction::LessEqual),
        stencil: Default::default(),
        bias,
    })
}

impl Pipelines {
    pub fn new(
        device: &wgpu::Device,
        layouts: &Layouts,
        format: wgpu::TextureFormat,
        samples: u32,
    ) -> Pipelines {
        let module = |label, source: &'static str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
        };
        let layout = |groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("ume-3d-pl"),
                bind_group_layouts: groups,
                immediate_size: 0,
            })
        };
        let build = |recipe: Recipe| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(recipe.entries[0]),
                layout: Some(recipe.layout),
                vertex: wgpu::VertexState {
                    module: recipe.module,
                    entry_point: Some(recipe.entries[0]),
                    compilation_options: Default::default(),
                    buffers: recipe.buffers,
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: recipe.cull,
                    ..Default::default()
                },
                depth_stencil: stencil(recipe.writes_depth, Default::default()),
                multisample: wgpu::MultisampleState {
                    count: samples,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: recipe.module,
                    entry_point: Some(recipe.entries[1]),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: recipe.blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let (lit, world, fx) = (
            module("ume-3d-lit", shaders::LIT),
            module("ume-3d-world", shaders::WORLD),
            module("ume-3d-fx", shaders::FX),
        );
        let with_body = layout(&[
            Some(&layouts.view),
            Some(&layouts.body),
            Some(&layouts.paint),
        ]);
        let alone = layout(&[Some(&layouts.view)]);
        let (mesh, sparks) = ([Some(mesh_buffer())], [Some(fx_buffer())]);
        let solid = |entries, cull| {
            build(Recipe {
                layout: &with_body,
                module: &lit,
                entries,
                buffers: &mesh,
                cull,
                writes_depth: true,
                blend: None,
            })
        };
        let scenery = |entries| {
            build(Recipe {
                layout: &alone,
                module: &world,
                entries,
                buffers: &[],
                cull: None,
                writes_depth: true,
                blend: None,
            })
        };
        Pipelines {
            shadow: shadow(
                device,
                &layout(&[Some(&layouts.sun_view), Some(&layouts.body)]),
                &module("ume-3d-shadow", shaders::SHADOW),
            ),
            mesh: solid(["vs_mesh", "fs_mesh"], None),
            outline: solid(["vs_outline", "fs_outline"], Some(wgpu::Face::Front)),
            floor: scenery(["vs_floor", "fs_floor"]),
            wall: scenery(["vs_wall", "fs_wall"]),
            sea: scenery(["vs_sea", "fs_sea"]),
            sky: scenery(["vs_sky", "fs_sky"]),
            glow: build(Recipe {
                layout: &alone,
                module: &fx,
                entries: ["vs_glow", "fs_glow"],
                buffers: &sparks,
                cull: None,
                writes_depth: false,
                blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            }),
        }
    }
}

fn shadow(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("vs_shadow"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("vs_shadow"),
            compilation_options: Default::default(),
            buffers: &[Some(mesh_buffer())],
        },
        primitive: Default::default(),
        depth_stencil: stencil(
            true,
            wgpu::DepthBiasState {
                constant: 2,
                slope_scale: 2.0,
                clamp: 0.0,
            },
        ),
        multisample: Default::default(),
        fragment: None,
        multiview_mask: None,
        cache: None,
    })
}
