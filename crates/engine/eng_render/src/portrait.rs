//! A picture rendered before the frame into its own target and drawn in the frame as a texture
//! (`eng_gfx::DrawLists::portrait`, `eng_gfx::DrawParams::portrait`): the pause menu's Link, which
//! the game renders at 64x112 into a frame buffer of its own.

use crate::device::Target;
use crate::materials::MATERIAL_STRIDE;
use crate::model::GpuModel;
use crate::passes::Globals;
use crate::Renderer;

pub(crate) struct PortraitTarget {
    /// Counts the targets made: what a mesh's bind groups are for.
    pub(crate) id: u32,
    pub(crate) target: Target,
}

impl Renderer {
    /// The portrait's target, made again when its size changes.
    pub(crate) fn prepare_portrait(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        if self.portrait.as_ref().is_none_or(|p| p.target.size != (width, height)) {
            let id = self.portrait.as_ref().map_or(0, |p| p.id + 1);
            self.portrait = Some(PortraitTarget { id, target: Target::new(device, width, height) });
        }
    }

    /// Records the portrait's pass: its models in order, under its own view and light, no fog.
    pub(crate) fn render_portrait(&self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, p: &eng_gfx::Portrait, models: &[&GpuModel]) {
        let Some(PortraitTarget { target, .. }) = &self.portrait else { return };
        let globals = Globals {
            view_proj: (p.proj * p.view).to_cols_array_2d(),
            view: p.view.to_cols_array_2d(),
            light_dir: p.light_dir.normalize_or_zero().extend(0.0).to_array(),
            light_color: p.light_color.extend(1.0).to_array(),
            light2_dir: [0.0; 4],
            light2_color: [0.0; 4],
            ambient: p.ambient.extend(1.0).to_array(),
            fog_color: [0.0; 4],
            fog: [0.0, 0.0, 1.0, 2.0],
            clip: [0.0; 4],
            noise: [0.0, 1.0, 0.0, 0.0],
        };
        queue.write_buffer(&self.portrait_globals_buf, 0, bytemuck::bytes_of(&globals));
        for m in models {
            if m.dirty.replace(false) {
                queue.write_buffer(&m.vertex_buf, 0, bytemuck::cast_slice(&m.skinned));
            }
        }
        let [r, g, b, a] = p.clear.map(|v| v as f64);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("portrait"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.msaa,
                depth_slice: None,
                resolve_target: Some(&target.resolve_view),
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }), store: wgpu::StoreOp::Discard },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &self.portrait_globals_bg, &[]);
        for m in models {
            pass.set_vertex_buffer(0, m.vertex_buf.slice(..));
            for &(start, count, mat, tbg, key) in &m.draws {
                pass.set_pipeline(&self.pipelines[&key]);
                pass.set_bind_group(1, &m.material_bg, &[mat * MATERIAL_STRIDE as u32]);
                pass.set_bind_group(2, m.texture_bg(tbg), &[]);
                pass.draw(start..start + count, 0..1);
            }
        }
    }
}
