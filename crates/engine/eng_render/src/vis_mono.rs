//! The monochrome tint (`eng_gfx::DrawLists::vis_mono`, `z_vismono.c`): the frame drawn so far, its
//! luminance in a colour, blended back over it. The N64 reads its framebuffer as a texture while it
//! draws into it; here the pass is ended (resolved), copied, and goes on with the copy to read.

use crate::device::{COLOR_FORMAT, DEPTH_FORMAT, SAMPLES, Target};

/// `VisMono_DesaturateTLUT`'s weights, 2 red, 4 green, 1 blue of 7 (it works on the 5-bit
/// framebuffer; here on 8), then the second cycle's `PRIMITIVE - ENVIRONMENT * COMBINED +
/// ENVIRONMENT` with a zero environment, blended by the primitive's alpha.
const SHADER: &str = r#"
@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var<uniform> color: vec4<f32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    var p = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    return vec4<f32>(p[i], 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let c = textureLoad(frame, vec2<i32>(at.xy), 0).rgb;
    return vec4<f32>(dot(c, vec3<f32>(2.0, 4.0, 1.0) / 7.0) * color.rgb, color.a);
}
"#;

pub(crate) struct VisMono {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
}

impl VisMono {
    pub(crate) fn new(device: &wgpu::Device) -> VisMono {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("vis mono"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("vis mono"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("vis mono"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("vis mono"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState { count: SAMPLES, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: COLOR_FORMAT, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor { label: Some("vis mono"), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        VisMono { layout, pipeline, uniform }
    }

    /// Copies `target`'s resolved image, and what `draw` binds to read it in `color`.
    pub(crate) fn prepare(&self, device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, target: &Target, color: [u8; 4]) -> wgpu::BindGroup {
        queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&color.map(|v| v as f32 / 255.0)));
        let size = wgpu::Extent3d { width: target.size.0, height: target.size.1, depth_or_array_layers: 1 };
        let frame = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("vis mono"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: COLOR_FORMAT,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        encoder.copy_texture_to_texture(target.resolve.as_image_copy(), frame.as_image_copy(), size);
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("vis mono"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&frame.create_view(&Default::default())) },
                wgpu::BindGroupEntry { binding: 1, resource: self.uniform.as_entire_binding() },
            ],
        })
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, bg: &wgpu::BindGroup) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, bg, &[]);
        pass.draw(0..3, 0..1);
    }
}
