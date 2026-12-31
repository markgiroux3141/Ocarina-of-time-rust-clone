//! Vertex formats, the renderer's shared layouts, and the pipeline and sampler caches: one
//! pipeline per render-mode combination (`PipelineKey`), one sampler per wrap/filter pair.

use std::collections::HashMap;

use bytemuck::{Pod, Zeroable};
use eng_gfx::CullMode;
use eng_gfx::texture::WrapMode;

use crate::Renderer;
use crate::device::{COLOR_FORMAT, DEPTH_FORMAT, SAMPLES};
use crate::model::write_texture;
use crate::passes::Globals;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct GpuVertex {
    pub(crate) pos: [f32; 3],
    pub(crate) normal: [f32; 3],
    pub(crate) color: [u8; 4],
    pub(crate) uv0: [f32; 2],
    pub(crate) uv1: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct LineVertex {
    pub pos: [f32; 3],
    pub color: [f32; 4],
}

/// One copy of a mesh among many (`crate::model::Posing::Copies`): the shader's `Copy`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct CopyVertex {
    pub(crate) place: [[f32; 4]; 4],
    pub(crate) prim: [f32; 4],
    pub(crate) env: [f32; 4],
    pub(crate) uv_off: [f32; 4],
    pub(crate) prim_lod: f32,
}

/// Where a model's corners are moved to where they belong (`crate::model::Posing`).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Moves {
    Corners,
    Bones,
    Copies,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PipelineKey {
    pub(crate) moves: Moves,
    pub(crate) translucent: bool,
    pub(crate) cull: CullMode,
    pub(crate) depth_test: bool,
    pub(crate) depth_write: bool,
    pub(crate) decal: bool,
    pub(crate) color_write: bool,
}

fn wrap(w: WrapMode) -> wgpu::AddressMode {
    match w {
        WrapMode::Repeat => wgpu::AddressMode::Repeat,
        WrapMode::Mirror => wgpu::AddressMode::MirrorRepeat,
        WrapMode::Clamp => wgpu::AddressMode::ClampToEdge,
    }
}

impl Renderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Renderer {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("combiner"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let uniform_entry = |binding, dynamic| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: dynamic,
                min_binding_size: None,
            },
            count: None,
        };
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[uniform_entry(0, false)],
        });
        let material_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("material"),
            entries: &[uniform_entry(0, true)],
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
        let samp_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("textures"),
            entries: &[tex_entry(0), samp_entry(1), tex_entry(2), samp_entry(3)],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("main"),
            bind_group_layouts: &[Some(&globals_layout), Some(&material_layout), Some(&texture_layout)],
            immediate_size: 0,
        });
        let bones_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bones"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let bones_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("bones"),
            bind_group_layouts: &[Some(&globals_layout), Some(&material_layout), Some(&texture_layout), Some(&bones_layout)],
            immediate_size: 0,
        });
        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: globals_buf.as_entire_binding() }],
        });
        let overlay_globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("overlay globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let overlay_globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("overlay globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: overlay_globals_buf.as_entire_binding() }],
        });

        let pause_globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("pause globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pause_globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("pause globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: pause_globals_buf.as_entire_binding() }],
        });

        let portrait_globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("portrait globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let portrait_globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("portrait globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: portrait_globals_buf.as_entire_binding() }],
        });

        let line_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("lines"),
            bind_group_layouts: &[Some(&globals_layout)],
            immediate_size: 0,
        });
        // Lines (world or overlay), or clip-space triangles (the letterbox bars).
        let line_pipeline = |depth: bool, fill: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(if fill { "fill" } else { "lines" }),
                layout: Some(&line_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(if fill { "vs_fill" } else { "vs_line" }),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<LineVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4],
                    })],
                },
                primitive: wgpu::PrimitiveState {
                    topology: if fill { wgpu::PrimitiveTopology::TriangleList } else { wgpu::PrimitiveTopology::LineList },
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(if depth { wgpu::CompareFunction::LessEqual } else { wgpu::CompareFunction::Always }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: SAMPLES, ..Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_line"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: COLOR_FORMAT,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let line_pipeline_depth = line_pipeline(true, false);
        let line_pipeline_overlay = line_pipeline(false, false);
        let fill_pipeline = line_pipeline(false, true);

        let white_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("white"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: COLOR_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        write_texture(queue, &white_tex, 1, 1, &[255, 255, 255, 255]);

        Renderer {
            probe: crate::probe::DepthProbe::new(device),
            vis_mono: crate::vis_mono::VisMono::new(device),
            clip: [0.0; 4],
            white: white_tex.create_view(&Default::default()),
            shader,
            globals_buf,
            belt: wgpu::util::StagingBelt::new(device.clone(), 4 << 20),
            globals_bg,
            overlay_globals_buf,
            overlay_globals_bg,
            pause_globals_buf,
            pause_globals_bg,
            portrait_globals_buf,
            portrait_globals_bg,
            portrait: None,
            fill_pipeline,
            material_layout,
            texture_layout,
            pipeline_layout,
            bones_layout,
            bones_pipeline_layout,
            line_pipeline_depth,
            line_pipeline_overlay,
            pipelines: HashMap::new(),
            samplers: HashMap::new(),
            smooth_afar: false,
        }
    }

    pub(crate) fn pipeline(&mut self, device: &wgpu::Device, key: PipelineKey) -> &wgpu::RenderPipeline {
        let shader = &self.shader;
        let layout = if key.moves == Moves::Bones { &self.bones_pipeline_layout } else { &self.pipeline_layout };
        self.pipelines.entry(key).or_insert_with(|| {
            let cull = match key.cull {
                CullMode::Back => Some(wgpu::Face::Back),
                CullMode::Front => Some(wgpu::Face::Front),
                // Culling both faces draws nothing; approximate as no culling so it stays visible.
                CullMode::None | CullMode::Both => None,
            };
            let corners = wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![
                    0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4, 3 => Float32x2, 4 => Float32x2
                ],
            };
            let (vs, fs, second) = match key.moves {
                Moves::Corners => ("vs_main", "fs_main", None),
                Moves::Bones => ("vs_bones", "fs_main", Some(wgpu::VertexBufferLayout { array_stride: 4, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![5 => Uint32] })),
                Moves::Copies => (
                    "vs_copies",
                    "fs_copies",
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<CopyVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4, 10 => Float32x4, 11 => Float32x4, 12 => Float32
                        ],
                    }),
                ),
            };
            let buffers: Vec<Option<wgpu::VertexBufferLayout>> = std::iter::once(Some(corners)).chain(second.map(Some)).collect();
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("material"),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: cull,
                    // The NoN microcode: no clipping at the near plane, the depth clamped
                    // instead (shader.wgsl's fs_main keeps the far plane), where the device has
                    // it (`crate::device::NON_FEATURES`).
                    unclipped_depth: device.features().contains(wgpu::Features::DEPTH_CLIP_CONTROL),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(key.depth_write),
                    depth_compare: Some(if key.depth_test { wgpu::CompareFunction::LessEqual } else { wgpu::CompareFunction::Always }),
                    stencil: Default::default(),
                    // A decal (`ZMODE_DEC`) pulled towards the eye, the slope's part clamped: the
                    // RDP draws it only where it meets the depth already there, and a huge decal
                    // triangle seen at a grazing angle (Hyrule Field's paths) would otherwise be
                    // pulled in front of what stands on it.
                    bias: if key.decal {
                        wgpu::DepthBiasState { constant: -2, slope_scale: -1.0, clamp: -2.0e-3 }
                    } else {
                        Default::default()
                    },
                }),
                multisample: wgpu::MultisampleState { count: SAMPLES, ..Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: COLOR_FORMAT,
                        blend: key.translucent.then_some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: if key.color_write { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::empty() },
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        })
    }

    pub(crate) fn sampler(&mut self, device: &wgpu::Device, s: WrapMode, t: WrapMode, bilinear: bool, afar: bool) -> wgpu::Sampler {
        self.samplers
            .entry((s, t, bilinear, afar))
            .or_insert_with(|| {
                let f = if bilinear { wgpu::FilterMode::Linear } else { wgpu::FilterMode::Nearest };
                device.create_sampler(&wgpu::SamplerDescriptor {
                    label: Some("n64"),
                    address_mode_u: wrap(s),
                    address_mode_v: wrap(t),
                    mag_filter: f,
                    min_filter: f,
                    // for a picture with smaller copies: along a floor that runs away from the eye they
                    // aren't taken any sooner than across it, or it would blur
                    mipmap_filter: if bilinear && afar { wgpu::MipmapFilterMode::Linear } else { wgpu::MipmapFilterMode::Nearest },
                    anisotropy_clamp: if bilinear && afar { 8 } else { 1 },
                    ..Default::default()
                })
            })
            .clone()
    }
}
