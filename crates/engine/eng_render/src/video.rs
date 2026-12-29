//! Frames for a video encoder: a target's picture as NV12 (BT.709, limited range), read back
//! without the game waiting for it.
//!
//! A pass packs the planes into an RGBA8 texture a quarter as wide as the picture and half as high
//! again: four bytes of a plane to a texel, the luma rows first and the chroma rows after them, as
//! the encoder wants them. The texture is copied into one of a few buffers, and the buffer handed
//! on once the GPU has filled it, to be read on any thread; it's used again when it's dropped.

use std::sync::mpsc::{Receiver, Sender, channel};

use anyhow::{Result, ensure};

use crate::device::Target;

const SHADER: &str = r#"
@group(0) @binding(0) var picture: texture_2d<f32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    var p = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    return vec4<f32>(p[i], 0.0, 1.0);
}

fn at(x: i32, y: i32) -> vec3<f32> {
    let last = vec2<i32>(textureDimensions(picture)) - 1;
    return textureLoad(picture, clamp(vec2<i32>(x, y), vec2<i32>(0), last), 0).rgb;
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn y_byte(x: i32, y: i32) -> f32 {
    return (16.0 + 219.0 * luma(at(x, y))) / 255.0;
}

// The chroma of the 2x2 pixels at (x, y). Its place is on the left column, between the rows, as
// H.264 has it unless told otherwise.
fn uv_bytes(x: i32, y: i32) -> vec2<f32> {
    let c = (at(x - 1, y) + 2.0 * at(x, y) + at(x + 1, y) + at(x - 1, y + 1) + 2.0 * at(x, y + 1) + at(x + 1, y + 1)) / 8.0;
    let l = luma(c);
    return (128.0 + 224.0 * vec2<f32>((c.b - l) / 1.8556, (c.r - l) / 1.5748)) / 255.0;
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let h = i32(textureDimensions(picture).y);
    let x = i32(pos.x) * 4;
    let y = i32(pos.y);
    if y < h {
        return vec4<f32>(y_byte(x, y), y_byte(x + 1, y), y_byte(x + 2, y), y_byte(x + 3, y));
    }
    let row = (y - h) * 2;
    return vec4<f32>(uv_bytes(x, row), uv_bytes(x + 2, row));
}
"#;

/// The most buffers (at 1440p 5.5 MB each). A few go round once the encoder runs; it takes a third
/// of a second or so to open, on its first frame, and the frames since then wait in the rest. They're made
/// as they're needed.
const MOST_BUFFERS: usize = 40;

/// Reads a target's frames back for an encoder.
pub struct VideoFrames {
    size: (u32, u32),
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    planes: wgpu::Texture,
    planes_view: wgpu::TextureView,
    /// Buffers made so far.
    made: usize,
    free: Receiver<wgpu::Buffer>,
    back: Sender<wgpu::Buffer>,
}

/// One frame, `size.0 * size.1 * 3 / 2` bytes of NV12. Its buffer goes back when it's dropped.
pub struct VideoFrame {
    buffer: Option<wgpu::Buffer>,
    back: Sender<wgpu::Buffer>,
}

impl VideoFrame {
    pub fn bytes(&self) -> Result<wgpu::BufferView> {
        let buffer = self.buffer.as_ref().expect("held until it's dropped");
        buffer.slice(..).get_mapped_range().map_err(|e| anyhow::anyhow!("mapping a video frame: {e:?}"))
    }
}

impl Drop for VideoFrame {
    fn drop(&mut self) {
        if let Some(b) = self.buffer.take() {
            b.unmap();
            let _ = self.back.send(b);
        }
    }
}

impl VideoFrames {
    /// For targets of `size`: the width a multiple of 256, so that the rows need no padding, and
    /// the height even.
    pub fn new(device: &wgpu::Device, size: (u32, u32)) -> Result<VideoFrames> {
        ensure!(size.0 > 0 && size.1 > 0 && size.0.is_multiple_of(256) && size.1.is_multiple_of(2), "no video of {}x{}", size.0, size.1);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("video"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("video"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("video"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("video"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let planes = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("video"),
            size: wgpu::Extent3d { width: size.0 / 4, height: size.1 * 3 / 2, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let (back, free) = channel();
        Ok(VideoFrames { size, layout, pipeline, planes_view: planes.create_view(&Default::default()), planes, made: 0, free, back })
    }

    /// Submits the read of `target`'s picture as it is now; `done` gets the frame from a later
    /// `device.poll`. False, and nothing's read, if the encoder is so far behind that every buffer is
    /// in use, or if the target isn't of this size.
    pub fn grab(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, target: &Target, done: impl FnOnce(VideoFrame) + Send + 'static) -> bool {
        if target.size != self.size {
            return false;
        }
        let buffer = match self.free.try_recv() {
            Ok(b) => b,
            Err(_) if self.made < MOST_BUFFERS => {
                self.made += 1;
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("video readback"),
                    size: self.size.0 as u64 * self.size.1 as u64 * 3 / 2,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                })
            }
            Err(_) => return false,
        };
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("video"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&target.resolve_view) }],
        });
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("video"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.planes_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        let (w, h) = (self.size.0 / 4, self.size.1 * 3 / 2);
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &self.planes, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.size.0), rows_per_image: Some(h) } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        queue.submit([enc.finish()]);
        let back = self.back.clone();
        let held = buffer.clone();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| match r {
            Ok(()) => done(VideoFrame { buffer: Some(held), back }),
            Err(_) => {
                let _ = back.send(held);
            }
        });
        true
    }
}
