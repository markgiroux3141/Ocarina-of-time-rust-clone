//! wgpu renderer for `eng_gfx` draw lists: posing (the original's flex-bound vertices on the
//! processor, a world's own creatures and copies on the card: `model::Posing`), per-material
//! colour-combiner uniforms, pipeline variants for the RDP render modes, and an offscreen
//! target that can be shown in a UI or read back to an image.
//!
//! - `device`: the headless device and the offscreen `Target`.
//! - `view`: the camera, lights and fog a frame is drawn with.
//! - `pipelines`: vertex formats and the render-mode pipeline and sampler caches.
//! - `materials`: material uniforms (combiner selectors, colours, dynamic-segment values).
//! - `mips`: smaller copies of a world's own pictures for afar.
//! - `model`: uploaded meshes (`GpuModel`), posing and per-frame segment values.
//! - `passes`: recording a frame (the 3D, the letterbox, the orthographic overlay).
//! - `lists`: drawing submitted OPA/XLU lists, with the mesh cache.
//! - `portrait`: a picture rendered before the frame and drawn in it as a texture.
//! - `probe`: some pixels of a frame's depth read back (`eng_gfx::DrawLists::depth_probes`).
//! - `video`: a target's frames read back for a video encoder, without waiting for them.

use std::collections::HashMap;

use eng_gfx::texture::WrapMode;

mod device;
mod lists;
mod materials;
mod mips;
mod model;
mod passes;
mod pipelines;
mod portrait;
mod probe;
pub mod video;
mod vis_mono;
mod view;

pub use device::{COLOR_FORMAT, NON_FEATURES, SAMPLES, Target, headless_device, headless_on, windows_backend};
pub use lists::{MeshCache, MeshSource};
pub use model::GpuModel;
pub use passes::Screen;
pub use pipelines::LineVertex;
pub use view::{Camera, Fog, Lighting};

use pipelines::PipelineKey;

pub struct Renderer {
    pub(crate) shader: wgpu::ShaderModule,
    pub(crate) globals_buf: wgpu::Buffer,
    /// What the models' corners go to the card through, used again from picture to picture: the queue
    /// makes a new buffer for each write, which with a hundred models a picture took most of its time.
    pub(crate) belt: wgpu::util::StagingBelt,
    pub(crate) globals_bg: wgpu::BindGroup,
    /// The overlay's globals (the orthographic interface projection).
    pub(crate) overlay_globals_buf: wgpu::Buffer,
    pub(crate) overlay_globals_bg: wgpu::BindGroup,
    /// The pause menu's globals (its own perspective, `eng_gfx::DrawLists::pause`).
    pub(crate) pause_globals_buf: wgpu::Buffer,
    pub(crate) pause_globals_bg: wgpu::BindGroup,
    /// The portrait's globals and target (`eng_gfx::DrawLists::portrait`).
    pub(crate) portrait_globals_buf: wgpu::Buffer,
    pub(crate) portrait_globals_bg: wgpu::BindGroup,
    pub(crate) portrait: Option<portrait::PortraitTarget>,
    /// Clip-space triangles (the letterbox bars).
    pub(crate) fill_pipeline: wgpu::RenderPipeline,
    pub(crate) material_layout: wgpu::BindGroupLayout,
    pub(crate) texture_layout: wgpu::BindGroupLayout,
    pub(crate) pipeline_layout: wgpu::PipelineLayout,
    /// For `Moves::Bones`: the same, and the bones.
    pub(crate) bones_layout: wgpu::BindGroupLayout,
    pub(crate) bones_pipeline_layout: wgpu::PipelineLayout,
    pub(crate) line_pipeline_depth: wgpu::RenderPipeline,
    pub(crate) line_pipeline_overlay: wgpu::RenderPipeline,
    pub(crate) pipelines: HashMap<PipelineKey, wgpu::RenderPipeline>,
    pub(crate) samplers: HashMap<(WrapMode, WrapMode, bool, bool), wgpu::Sampler>,
    /// Whether a world's own pictures get smaller copies for afar (`mips`): meshes uploaded from now on.
    pub smooth_afar: bool,
    pub(crate) white: wgpu::TextureView,
    pub(crate) probe: probe::DepthProbe,
    pub(crate) vis_mono: vis_mono::VisMono,
    /// `set_clip`'s plane.
    pub(crate) clip: [f32; 4],
}

impl Renderer {
    /// The depths the last frame's `depth_probes` read, in their order (1 is the far plane: nothing drawn there;
    /// 0 for a pixel off the target), once that frame's commands are submitted. `None` when the
    /// frame asked for none.
    pub fn read_depth_probes(&mut self, device: &wgpu::Device) -> Option<Vec<f32>> {
        self.probe.read(device)
    }
}
