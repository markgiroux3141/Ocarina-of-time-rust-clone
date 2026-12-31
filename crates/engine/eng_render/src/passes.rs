//! Recording a frame: the globals (view, projection, lights, fog), then the posed models in
//! submission order, like the RDP, the world lines, the letterbox bars, the overlay models
//! (in the interface's orthographic projection) and the overlay lines.

use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

use crate::Renderer;
use crate::device::Target;
use crate::materials::MATERIAL_STRIDE;
use crate::model::{GpuModel, ONE};
use crate::pipelines::LineVertex;
use crate::view::{Camera, Fog, Lighting};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Globals {
    pub(crate) view_proj: [[f32; 4]; 4],
    pub(crate) view: [[f32; 4]; 4],
    pub(crate) light_dir: [f32; 4],
    pub(crate) light_color: [f32; 4],
    pub(crate) light2_dir: [f32; 4],
    pub(crate) light2_color: [f32; 4],
    pub(crate) ambient: [f32; 4],
    pub(crate) fog_color: [f32; 4],
    /// x: multiplier, y: offset (the RSP's fm/fo), z: near, w: far of the fog projection.
    pub(crate) fog: [f32; 4],
    /// `Renderer::set_clip`'s plane: xyz its normal, w its offset (zero xyz: nothing cut).
    pub(crate) clip: [f32; 4],
    /// The combiner's noise: x its seed, y the game's rows (of 240) to a row of the target.
    pub(crate) noise: [f32; 4],
}

/// What a frame draws over the 3D scene.
#[derive(Default)]
pub struct Screen<'a> {
    /// Models in the interface's orthographic projection (`eng_gfx::DrawLists::overlay_2d`).
    pub overlay_models: &'a [&'a GpuModel],
    /// The pause menu's models, in `pause_view`'s perspective (`eng_gfx::DrawLists::pause`):
    /// after the letterbox, before the overlay's fill.
    pub pause_models: &'a [&'a GpuModel],
    pub pause_view: Option<eng_gfx::Perspective>,
    /// Per pause model, whether it's drawn in the orthographic projection (a screen-space
    /// rectangle in the menu's list, `eng_gfx::DrawParams::screen`: the game over's message).
    /// Shorter than the models (or empty): the rest are in `pause_view`.
    pub pause_ortho: &'a [bool],
    /// The letterbox bars' height in rows of 240.
    pub letterbox_rows: f32,
    /// `eng_gfx::DrawLists::pillarbox`: black bars beside the middle 4:3, over the 3D lists and the
    /// pause menu, under the overlay's fill and models; the fills kept inside it.
    pub pillarbox: bool,
    /// `eng_gfx::DrawLists::noise_seed`.
    pub noise_seed: u32,
    /// Per model of the 3D lists, whether it's drawn in the orthographic projection (a
    /// screen-space draw in the middle of the list, `eng_gfx::DrawParams::screen`). Shorter
    /// than the models (or empty): the rest are 3D.
    pub ortho_models: &'a [bool],
    /// Per model of the 3D lists, which of its copies are drawn (`eng_gfx::DrawParams::together`).
    /// Shorter than the models (or empty): the rest are there once.
    pub copies: &'a [Range<u32>],
    /// How many of the models are the OPA list's (the OPA fill goes after them).
    pub opa_models: usize,
    /// `eng_gfx::DrawLists`' fills: after the OPA models, after all the models, and before the
    /// overlay models.
    pub opa_fill: Option<[u8; 4]>,
    pub xlu_fill: Option<[u8; 4]>,
    pub overlay_fill: Option<[u8; 4]>,
    /// `eng_gfx::DrawLists::vis_mono` (crate::vis_mono), after the overlay's fill.
    pub vis_mono: Option<[u8; 4]>,
    /// `eng_gfx::DrawLists::depth_probes`: the screen pixels whose depths are read back once the
    /// frame is drawn (crate::probe).
    pub depth_probes: Vec<[i32; 2]>,
    /// `eng_gfx::DrawLists::distortion`: after the 3D projection (`Mat4::default()`: none).
    pub distortion: glam::Mat4,
}

impl Renderer {
    /// For drawing into a render pass of the caller's (`draw_models`): the view, its projection,
    /// the lights and the fog the models are drawn with. `view` is what fog and texture generation
    /// measure from (the eye's space).
    pub fn set_view(&mut self, queue: &wgpu::Queue, view_proj: glam::Mat4, view: glam::Mat4, light: &Lighting) {
        let fog = light.fog.unwrap_or(Fog { color: Vec3::ZERO, multiplier: 0.0, offset: 0.0, near: 1.0, far: 2.0 });
        let globals = Globals {
            view_proj: view_proj.to_cols_array_2d(),
            view: view.to_cols_array_2d(),
            light_dir: light.dir.normalize_or_zero().extend(0.0).to_array(),
            light_color: light.color.extend(1.0).to_array(),
            light2_dir: light.dir2.normalize_or_zero().extend(0.0).to_array(),
            light2_color: light.color2.extend(1.0).to_array(),
            ambient: light.ambient.extend(1.0).to_array(),
            fog_color: fog.color.extend(1.0).to_array(),
            fog: [fog.multiplier, fog.offset, fog.near, fog.far],
            clip: self.clip,
            noise: [0.0, 1.0, 0.0, 0.0],
        };
        queue.write_buffer(&self.globals_buf, 0, bytemuck::bytes_of(&globals));
    }

    /// A cut through the scene for a tool's view: nothing on the far side of the plane through
    /// world space (`normal . p > offset`, in the models' posed space) is drawn, or nothing cut
    /// with `None`. Written with the next frame's globals. The game never sets one.
    pub fn set_clip(&mut self, plane: Option<(Vec3, f32)>) {
        self.clip = plane.map_or([0.0; 4], |(n, d)| [n.x, n.y, n.z, d]);
    }

    /// Records posed `models`, in order, into a pass of the caller's whose target has the
    /// renderer's formats (`COLOR_FORMAT`, 32-bit float depth, `SAMPLES`), with what `set_view`
    /// wrote: meshes drawn among another renderer's (a tool's view of its own scene).
    pub fn draw_models(&self, queue: &wgpu::Queue, pass: &mut wgpu::RenderPass<'_>, models: &[&GpuModel]) {
        for m in models {
            m.unsent(|buf, at, bytes| queue.write_buffer(buf, at, bytes));
        }
        pass.set_bind_group(0, &self.globals_bg, &[]);
        for m in models {
            m.bind(pass);
            for &(start, count, mat, tbg, key) in &m.draws {
                pass.set_pipeline(&self.pipelines[&key]);
                pass.set_bind_group(1, &m.material_bg, &[mat * MATERIAL_STRIDE as u32]);
                pass.set_bind_group(2, m.texture_bg(tbg), &[]);
                m.draw(pass, start, count, ONE);
            }
        }
    }

    /// Records the scene: the posed models (each in submission order, like the RDP) and debug
    /// lines.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &Target,
        models: &[&GpuModel],
        camera: &Camera,
        light: &Lighting,
        world_lines: &[LineVertex],
        overlay_lines: &[LineVertex],
        clear: [f64; 4],
    ) {
        self.render_screen(device, queue, encoder, target, models, camera, light, world_lines, overlay_lines, clear, &Screen::default());
    }

    /// `render`, then the letterbox and the overlay models before the overlay lines.
    #[allow(clippy::too_many_arguments)]
    pub fn render_screen(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &Target,
        models: &[&GpuModel],
        camera: &Camera,
        light: &Lighting,
        world_lines: &[LineVertex],
        overlay_lines: &[LineVertex],
        clear: [f64; 4],
        screen: &Screen,
    ) {
        let aspect = target.size.0 as f32 / target.size.1 as f32;
        let view = camera.view();
        // No fog: a zero factor, against the frame's own projection (a draw's own fog,
        // `eng_gfx::DrawParams::fog`, is computed against it).
        let (near, far) = camera.clip_planes();
        let fog = light.fog.unwrap_or(Fog { color: Vec3::ZERO, multiplier: 0.0, offset: 0.0, near, far });
        // The seed's low bits only, which an f32 holds whole.
        let noise = [(screen.noise_seed & 0xFFFF) as f32, 240.0 / target.size.1 as f32, 0.0, 0.0];
        let globals = Globals {
            view_proj: (camera.proj(aspect) * screen.distortion * view).to_cols_array_2d(),
            view: view.to_cols_array_2d(),
            light_dir: light.dir.normalize_or_zero().extend(0.0).to_array(),
            light_color: light.color.extend(1.0).to_array(),
            light2_dir: light.dir2.normalize_or_zero().extend(0.0).to_array(),
            light2_color: light.color2.extend(1.0).to_array(),
            ambient: light.ambient.extend(1.0).to_array(),
            fog_color: fog.color.extend(1.0).to_array(),
            fog: [fog.multiplier, fog.offset, fog.near, fog.far],
            clip: self.clip,
            noise,
        };
        queue.write_buffer(&self.globals_buf, 0, bytemuck::bytes_of(&globals));
        // View_ApplyOrthoToOverlay: guOrtho(-160, 160, -120, 120) on a 4:3 screen; x widens with
        // the target. No lights or fog.
        let ortho = glam::camera::rh::proj::directx::orthographic(-120.0 * aspect, 120.0 * aspect, -120.0, 120.0, -1.0, 1.0);
        let overlay_globals = Globals {
            view_proj: ortho.to_cols_array_2d(),
            view: glam::Mat4::IDENTITY.to_cols_array_2d(),
            light_dir: [0.0; 4],
            light_color: [0.0; 4],
            light2_dir: [0.0; 4],
            light2_color: [0.0; 4],
            ambient: [1.0; 4],
            fog_color: [0.0; 4],
            fog: [0.0, 0.0, 1.0, 2.0],
            clip: [0.0; 4],
            noise,
        };
        queue.write_buffer(&self.overlay_globals_buf, 0, bytemuck::bytes_of(&overlay_globals));
        // The pause menu's View_Apply: guPerspective with the target's aspect (the 3D view's
        // way of widening), the view already in each model's transform. No lights or fog.
        if let Some(p) = screen.pause_view {
            let proj = glam::camera::rh::proj::directx::perspective(p.fovy.to_radians(), aspect, p.near, p.far);
            let pause_globals = Globals { view_proj: proj.to_cols_array_2d(), fog: [0.0, 0.0, p.near, p.far], ..overlay_globals };
            queue.write_buffer(&self.pause_globals_buf, 0, bytemuck::bytes_of(&pause_globals));
        }
        let line_buf = |lines: &[LineVertex]| {
            (!lines.is_empty()).then(|| {
                let b = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("lines"),
                    size: std::mem::size_of_val(lines) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                queue.write_buffer(&b, 0, bytemuck::cast_slice(lines));
                b
            })
        };
        let world_buf = line_buf(world_lines);
        let overlay_buf = line_buf(overlay_lines);
        // The letterbox: black bars `rows` of 240 high at the top and bottom, in clip space.
        let rows = screen.letterbox_rows.clamp(0.0, 120.0);
        let black = [0.0, 0.0, 0.0, 1.0];
        let quad = |x0: f32, x1: f32, y0: f32, y1: f32| [[x0, y0], [x1, y0], [x1, y1], [x0, y0], [x1, y1], [x0, y1]].map(|[x, y]| LineVertex { pos: [x, y, 0.0], color: black });
        let mut bars: Vec<LineVertex> = Vec::new();
        if rows > 0.0 {
            let h = 2.0 * rows / 240.0;
            bars.extend(quad(-1.0, 1.0, 1.0 - h, 1.0));
            bars.extend(quad(-1.0, 1.0, -1.0, -1.0 + h));
        }
        // The pillarbox: beside the middle 4:3, whose half-width is (4/3) / aspect of clip space.
        let aspect = target.size.0 as f32 / target.size.1 as f32;
        let pillar_w = if screen.pillarbox && aspect > 4.0 / 3.0 { (4.0 / 3.0) / aspect } else { 1.0 };
        let bars_buf = line_buf(&bars);
        // Drawn after the pause menu too (its neighbouring pages lie beyond the 4:3 frame).
        let pillars: Vec<LineVertex> = if pillar_w < 1.0 { quad(-1.0, -pillar_w, -1.0, 1.0).into_iter().chain(quad(pillar_w, 1.0, -1.0, 1.0)).collect() } else { Vec::new() };
        let pillars_buf = line_buf(&pillars);
        // The fills: a clip-space quad each, over the game's frame (the middle 4:3 with the
        // pillarbox: a fade doesn't colour the bars).
        let fill_quad = |c: Option<[u8; 4]>| {
            c.filter(|c| c[3] > 0).map(|c| {
                let color = c.map(|v| v as f32 / 255.0);
                let w = pillar_w;
                [[-w, -1.0], [w, -1.0], [w, 1.0], [-w, -1.0], [w, 1.0], [-w, 1.0]].map(|[x, y]| LineVertex { pos: [x, y, 0.0], color })
            })
        };
        let fill_bufs = [screen.opa_fill, screen.xlu_fill, screen.overlay_fill].map(|f| fill_quad(f).and_then(|q| line_buf(&q)));
        // The last picture's commands have been submitted (its globals are written over above as well).
        self.belt.recall();
        for m in models.iter().chain(screen.pause_models).chain(screen.overlay_models) {
            m.unsent(|buf, at, bytes| {
                if let Some(size) = wgpu::BufferSize::new(bytes.len() as u64) {
                    self.belt.write_buffer(encoder, buf, at, size).copy_from_slice(bytes);
                }
            });
        }
        self.belt.finish();

        // The tint ends the pass and goes on in another: what it drew is kept for that.
        let vis_mono = screen.vis_mono.filter(|c| c[3] > 0);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.msaa,
                depth_slice: None,
                resolve_target: Some(&target.resolve_view),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r: clear[0], g: clear[1], b: clear[2], a: clear[3] }),
                    store: if vis_mono.is_some() { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard },
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                // Kept for the depth probes.
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: if !screen.depth_probes.is_empty() || vis_mono.is_some() { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard },
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &self.globals_bg, &[]);
        let mut in_ortho = false;
        let draw_fill = |pass: &mut wgpu::RenderPass, k: usize| {
            if let Some(b) = &fill_bufs[k] {
                pass.set_pipeline(&self.fill_pipeline);
                pass.set_bind_group(0, &self.globals_bg, &[]);
                pass.set_vertex_buffer(0, b.slice(..));
                pass.draw(0..6, 0..1);
            }
        };
        for (i, m) in models.iter().enumerate() {
            if i == screen.opa_models && fill_bufs[0].is_some() {
                draw_fill(&mut pass, 0);
                pass.set_bind_group(0, if in_ortho { &self.overlay_globals_bg } else { &self.globals_bg }, &[]);
            }
            let copies = screen.copies.get(i).cloned().unwrap_or(ONE);
            let ortho = screen.ortho_models.get(i).copied().unwrap_or(false);
            if ortho != in_ortho {
                pass.set_bind_group(0, if ortho { &self.overlay_globals_bg } else { &self.globals_bg }, &[]);
                in_ortho = ortho;
            }
            m.bind(&mut pass);
            for &(start, count, mat, tbg, key) in &m.draws {
                pass.set_pipeline(&self.pipelines[&key]);
                pass.set_bind_group(1, &m.material_bg, &[mat * MATERIAL_STRIDE as u32]);
                pass.set_bind_group(2, m.texture_bg(tbg), &[]);
                m.draw(&mut pass, start, count, copies.clone());
            }
        }
        if screen.opa_models >= models.len() {
            draw_fill(&mut pass, 0);
        }
        draw_fill(&mut pass, 1);
        // World lines after the models: they are depth-tested but don't write depth, so the
        // models would otherwise paint over them.
        if let Some(b) = &world_buf {
            pass.set_pipeline(&self.line_pipeline_depth);
            pass.set_bind_group(0, &self.globals_bg, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..world_lines.len() as u32, 0..1);
        }
        if let Some(b) = &bars_buf {
            pass.set_pipeline(&self.fill_pipeline);
            pass.set_bind_group(0, &self.globals_bg, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..bars.len() as u32, 0..1);
        }
        if screen.pause_view.is_some() && !screen.pause_models.is_empty() {
            pass.set_bind_group(0, &self.pause_globals_bg, &[]);
            let mut in_ortho = false;
            for (i, m) in screen.pause_models.iter().enumerate() {
                let ortho = screen.pause_ortho.get(i).copied().unwrap_or(false);
                if ortho != in_ortho {
                    pass.set_bind_group(0, if ortho { &self.overlay_globals_bg } else { &self.pause_globals_bg }, &[]);
                    in_ortho = ortho;
                }
                m.bind(&mut pass);
                for &(start, count, mat, tbg, key) in &m.draws {
                    pass.set_pipeline(&self.pipelines[&key]);
                    pass.set_bind_group(1, &m.material_bg, &[mat * MATERIAL_STRIDE as u32]);
                    pass.set_bind_group(2, m.texture_bg(tbg), &[]);
                    m.draw(&mut pass, start, count, ONE);
                }
            }
        }
        if let Some(b) = &pillars_buf {
            pass.set_pipeline(&self.fill_pipeline);
            pass.set_bind_group(0, &self.globals_bg, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..pillars.len() as u32, 0..1);
        }
        draw_fill(&mut pass, 2);
        if let Some(color) = vis_mono {
            drop(pass);
            let bg = self.vis_mono.prepare(device, queue, encoder, target, color);
            pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene after the tint"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.msaa,
                    depth_slice: None,
                    resolve_target: Some(&target.resolve_view),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: if !screen.depth_probes.is_empty() { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard } }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.vis_mono.draw(&mut pass, &bg);
        }
        if !screen.overlay_models.is_empty() {
            pass.set_bind_group(0, &self.overlay_globals_bg, &[]);
            for m in screen.overlay_models {
                m.bind(&mut pass);
                for &(start, count, mat, tbg, key) in &m.draws {
                    pass.set_pipeline(&self.pipelines[&key]);
                    pass.set_bind_group(1, &m.material_bg, &[mat * MATERIAL_STRIDE as u32]);
                    pass.set_bind_group(2, m.texture_bg(tbg), &[]);
                    m.draw(&mut pass, start, count, ONE);
                }
            }
        }
        if let Some(b) = &overlay_buf {
            pass.set_pipeline(&self.line_pipeline_overlay);
            pass.set_bind_group(0, &self.globals_bg, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..overlay_lines.len() as u32, 0..1);
        }
        drop(pass);
        if !screen.depth_probes.is_empty() {
            self.probe.encode(device, queue, encoder, target, &screen.depth_probes);
        }
    }
}
