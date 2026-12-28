//! Uploaded meshes: vertex and material buffers, texture bind groups, the draw ranges, and
//! CPU skinning (every vertex follows the matrix of the bone it was loaded under).

use std::cell::Cell;
use std::collections::HashMap;

use eng_gfx::texture::WrapMode;
use eng_gfx::{BlendMode, CullMode, DrawList, Material, NO_BONE, SegmentValues, TextureSlot};
use glam::{Mat3, Mat4, Vec3};

use crate::Renderer;
use crate::device::COLOR_FORMAT;
use crate::materials::{MATERIAL_STRIDE, MaterialUniform, material_uniform, material_uniform_with, uses_fog};
use crate::pipelines::{GpuVertex, PipelineKey};

pub struct GpuModel {
    pub(crate) vertex_buf: wgpu::Buffer,
    /// Which corner each triangle takes, for a model whose triangles share them (`shared`); the others
    /// have three of their own each.
    index_buf: Option<wgpu::Buffer>,
    /// The skinned vertices changed since the last upload.
    pub(crate) dirty: Cell<bool>,
    pub(crate) materials: Vec<Material>,
    /// Materials whose uniforms depend on dynamic segments.
    pub(crate) dynamic: Vec<usize>,
    pub(crate) material_buf: wgpu::Buffer,
    /// What `material_buf` holds (the bytes last written to it): `set_draw_values` writes only
    /// the materials whose uniforms changed, in one write. Each `write_buffer` has a fixed cost
    /// (about 0.45 ms on Vulkan on Windows, 2026-10-27), so a write per material per frame
    /// (Link's 54) dominated the frame.
    pub(crate) material_shadow: std::cell::RefCell<Vec<u8>>,
    /// The draw's normals' length (`eng_gfx::DrawParams::normal_length`), 1 for full ones: written
    /// with the next `set_draw_values`.
    pub(crate) normal_length: f32,
    pub(crate) material_bg: wgpu::BindGroup,
    pub(crate) texture_bgs: Vec<wgpu::BindGroup>,
    /// Each texture bind group's slots and filter, and the mesh's texture views: what
    /// `Renderer::set_image` rebuilds them from.
    tex_keys: Vec<([Option<TextureSlot>; 2], bool)>,
    views: Vec<wgpu::TextureView>,
    /// Where each texture was loaded from (`TextureImage::source_addr`), what
    /// `DrawParams::texture_images` names.
    sources: Vec<Option<u32>>,
    /// The texture bind groups with the portrait in slot 0 (`eng_gfx::DrawParams::portrait`), and
    /// which portrait target they're for (`PortraitTarget::id`).
    portrait: Option<(u32, Vec<wgpu::BindGroup>)>,
    /// The draw's own texels (`eng_gfx::DrawParams::image` in texture slot 0,
    /// `DrawParams::texture_images` by source), if it has them.
    image: Option<ImageOverride>,
    /// (vertex start, count, material index, texture bind group index, pipeline key)
    pub(crate) draws: Vec<(u32, u32, u32, usize, PipelineKey)>,
    pub(crate) base: Vec<GpuVertex>,
    pub(crate) bones: Vec<u16>,
    pub(crate) skinned: Vec<GpuVertex>,
}

/// A draw's own images: slot 0's (`eng_gfx::DrawParams::image`) and the textures replaced by
/// source (`DrawParams::texture_images`, by the mesh's texture index), and the model's texture
/// bind groups with them in place.
struct ImageOverride {
    /// Slot 0's size, and each replaced texture's index and size: the bind groups are made again
    /// only when these change.
    shape: (Option<(u32, u32)>, Vec<(usize, (u32, u32))>),
    slot0: Option<wgpu::Texture>,
    replaced: Vec<wgpu::Texture>,
    bgs: Vec<wgpu::BindGroup>,
}

impl Renderer {
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, draw: &DrawList) -> GpuModel {
        let views: Vec<wgpu::TextureView> = draw
            .textures
            .iter()
            .map(|t| {
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("n64 texture"),
                    size: wgpu::Extent3d { width: t.image.width, height: t.image.height, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: COLOR_FORMAT,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                write_texture(queue, &tex, t.image.width, t.image.height, &t.image.rgba);
                tex.create_view(&Default::default())
            })
            .collect();

        let uniforms: Vec<u8> = draw
            .materials
            .iter()
            .flat_map(|m| {
                let mut bytes = bytemuck::bytes_of(&material_uniform(m)).to_vec();
                bytes.resize(MATERIAL_STRIDE as usize, 0);
                bytes
            })
            .collect();
        let material_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("materials"),
            size: (uniforms.len() as u64).max(MATERIAL_STRIDE),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&material_buf, 0, &uniforms);
        let material_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("material"),
            layout: &self.material_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &material_buf,
                    offset: 0,
                    size: wgpu::BufferSize::new(std::mem::size_of::<MaterialUniform>() as u64),
                }),
            }],
        });

        let mut texture_bgs = Vec::new();
        let mut tex_keys = Vec::new();
        let mut tex_lookup: HashMap<([Option<TextureSlot>; 2], bool), usize> = HashMap::new();
        let mut draws = Vec::new();
        let mut base = Vec::new();
        let mut bones = Vec::new();
        // A world's own creatures have twenty times the triangles of the original's, and what each corner
        // takes to move and to send counts then. (Nothing replaces their corners' colours by number, as
        // `set_vertex_colors` does for some of the original's.)
        let shared = draw.materials.iter().any(|m| m.geometry_mode & eng_gfx::G_PAINTED != 0);
        let mut indices: Vec<u32> = Vec::new();
        let mut known: HashMap<([u8; std::mem::size_of::<GpuVertex>()], u16), u32> = HashMap::new();
        for batch in &draw.batches {
            let mat = &draw.materials[batch.material];
            let key = (mat.textures, mat.bilinear);
            let tbg = match tex_lookup.get(&key) {
                Some(&i) => i,
                None => {
                    let bg = self.texture_bind_group(device, &views, key, None);
                    texture_bgs.push(bg);
                    tex_keys.push(key);
                    tex_lookup.insert(key, texture_bgs.len() - 1);
                    texture_bgs.len() - 1
                }
            };
            let pkey = PipelineKey {
                translucent: mat.blend == BlendMode::Translucent,
                cull: mat.cull,
                depth_test: mat.depth_test,
                depth_write: mat.depth_write,
                decal: mat.decal,
                color_write: !matches!(mat.blend, BlendMode::DepthOnly(_)),
            };
            self.pipeline(device, pkey);
            draws.push((if shared { indices.len() } else { base.len() } as u32, batch.vertices.len() as u32, batch.material as u32, tbg, pkey));
            for v in &batch.vertices {
                let vertex = GpuVertex {
                    pos: v.pos.to_array(),
                    normal: v.normal.to_array(),
                    color: v.color,
                    uv0: v.uv[0].to_array(),
                    uv1: v.uv[1].to_array(),
                };
                if shared {
                    let new = base.len() as u32;
                    let at = *known.entry((bytemuck::cast(vertex), v.bone)).or_insert(new);
                    indices.push(at);
                    if at != new {
                        continue;
                    }
                }
                base.push(vertex);
                bones.push(v.bone);
            }
        }
        let vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("vertices"),
            size: ((base.len() * std::mem::size_of::<GpuVertex>()) as u64).max(64),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buf = shared.then(|| {
            let b = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("indices"),
                size: ((indices.len() * 4) as u64).max(4),
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&b, 0, bytemuck::cast_slice(&indices));
            b
        });
        let dynamic = draw.materials.iter().enumerate().filter(|(_, m)| m.is_dynamic()).map(|(i, _)| i).collect();
        GpuModel {
            vertex_buf,
            index_buf,
            dirty: Cell::new(true),
            materials: draw.materials.clone(),
            dynamic,
            material_buf,
            material_shadow: std::cell::RefCell::new(uniforms),
            normal_length: 1.0,
            material_bg,
            texture_bgs,
            tex_keys,
            views,
            sources: draw.textures.iter().map(|t| t.source_addr).collect(),
            portrait: None,
            image: None,
            draws,
            skinned: base.clone(),
            base,
            bones,
        }
    }
}

impl Renderer {
    /// A texture bind group: the slots' views and samplers (`image`'s view in place of slot 0's
    /// when it has one).
    fn texture_bind_group(&mut self, device: &wgpu::Device, views: &[wgpu::TextureView], key: ([Option<TextureSlot>; 2], bool), image: Option<&wgpu::TextureView>) -> wgpu::BindGroup {
        let (textures, bilinear) = key;
        let slot = |i: usize, this: &mut Self| -> (wgpu::TextureView, wgpu::Sampler) {
            match textures[i] {
                Some(s) => {
                    let view = match image {
                        Some(v) if i == 0 => v.clone(),
                        _ => views[s.image].clone(),
                    };
                    (view, this.sampler(device, s.wrap_s, s.wrap_t, bilinear))
                }
                None => (this.white.clone(), this.sampler(device, WrapMode::Clamp, WrapMode::Clamp, false)),
            }
        };
        let (v0, s0) = slot(0, self);
        let (v1, s1) = slot(1, self);
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("textures"),
            layout: &self.texture_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&v0) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&s0) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&v1) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&s1) },
            ],
        })
    }

    /// Makes the materials that cull back faces cull front ones (`DrawParams::cull_front`), or back
    /// ones again.
    pub fn set_cull_front(&mut self, device: &wgpu::Device, model: &mut GpuModel, front: bool) {
        for (_, _, mat, _, key) in &mut model.draws {
            if model.materials[*mat as usize].cull == CullMode::Back {
                key.cull = if front { CullMode::Front } else { CullMode::Back };
                self.pipeline(device, *key);
            }
        }
    }

    /// Gives the model a draw's own texels: `image` in texture slot 0 (`eng_gfx::DrawParams::image`)
    /// and `replaced` in place of the textures loaded from their sources
    /// (`DrawParams::texture_images`), or puts its own textures back when there are none. The
    /// textures and bind groups are made again only when the sizes or the replaced textures
    /// change; the texels are written each call.
    pub fn set_images(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, model: &mut GpuModel, image: Option<&eng_gfx::DrawImage>, replaced: &[eng_gfx::SourceImage]) {
        let mut by_index: Vec<(usize, &eng_gfx::DrawImage)> = Vec::new();
        for r in replaced {
            for (i, s) in model.sources.iter().enumerate() {
                if *s == Some(r.source) {
                    by_index.push((i, &r.image));
                }
            }
        }
        if image.is_none() && by_index.is_empty() {
            model.image = None;
            return;
        }
        let shape = (image.map(|i| (i.width, i.height)), by_index.iter().map(|(i, img)| (*i, (img.width, img.height))).collect::<Vec<_>>());
        if model.image.as_ref().is_none_or(|o| o.shape != shape) {
            let make = |w: u32, h: u32| {
                device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("draw image"),
                    size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: COLOR_FORMAT,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                })
            };
            let slot0 = image.map(|i| make(i.width, i.height));
            let replaced: Vec<wgpu::Texture> = by_index.iter().map(|(_, img)| make(img.width, img.height)).collect();
            let mut views = model.views.clone();
            for ((i, _), t) in by_index.iter().zip(&replaced) {
                views[*i] = t.create_view(&Default::default());
            }
            let slot0_view = slot0.as_ref().map(|t| t.create_view(&Default::default()));
            let bgs = model.tex_keys.clone().into_iter().map(|k| self.texture_bind_group(device, &views, k, slot0_view.as_ref())).collect();
            model.image = Some(ImageOverride { shape, slot0, replaced, bgs });
        }
        if let Some(o) = &model.image {
            if let (Some(t), Some(img)) = (&o.slot0, image) {
                write_texture(queue, t, img.width, img.height, &img.rgba);
            }
            for (t, (_, img)) in o.replaced.iter().zip(&by_index) {
                write_texture(queue, t, img.width, img.height, &img.rgba);
            }
        }
    }
}

impl Renderer {
    /// Gives the model the frame's portrait in texture slot 0 (`eng_gfx::DrawParams::portrait`), or
    /// takes it back. The bind groups are made again only for a new target.
    pub(crate) fn set_portrait(&mut self, device: &wgpu::Device, model: &mut GpuModel, on: bool) {
        let target = self.portrait.as_ref().filter(|_| on).map(|p| (p.id, p.target.resolve_view.clone()));
        let Some((id, view)) = target else {
            model.portrait = None;
            return;
        };
        if model.portrait.as_ref().is_none_or(|(i, _)| *i != id) {
            let views = model.views.clone();
            let bgs = model.tex_keys.clone().into_iter().map(|k| self.texture_bind_group(device, &views, k, Some(&view))).collect();
            model.portrait = Some((id, bgs));
        }
    }
}

impl GpuModel {
    /// The bind group of texture set `i`: the draw's own image in slot 0 when it has one.
    pub(crate) fn texture_bg(&self, i: usize) -> &wgpu::BindGroup {
        if let Some((_, bgs)) = &self.portrait {
            return &bgs[i];
        }
        match &self.image {
            Some(o) => &o.bgs[i],
            None => &self.texture_bgs[i],
        }
    }

    /// Its corners, for `draw`.
    pub(crate) fn bind(&self, pass: &mut wgpu::RenderPass) {
        pass.set_vertex_buffer(0, self.vertex_buf.slice(..));
        if let Some(b) = &self.index_buf {
            pass.set_index_buffer(b.slice(..), wgpu::IndexFormat::Uint32);
        }
    }

    /// One of its `draws`.
    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass, start: u32, count: u32) {
        if self.index_buf.is_some() {
            pass.draw_indexed(start..start + count, 0, 0..1);
        } else {
            pass.draw(start..start + count, 0..1);
        }
    }

    /// CPU skinning: every vertex follows the matrix of the bone it was loaded under. A
    /// projective `root` (a bottom row other than `0 0 0 1`, such as a perspective placed on
    /// part of the overlay) is divided by w here, so the texture is interpolated affinely
    /// across each triangle.
    pub fn pose(&mut self, bone_mats: &[Mat4], root: Mat4) {
        let projective = root.row(3) != glam::Vec4::W;
        let mats: Vec<Mat4> = bone_mats.iter().map(|&b| root * b).collect();
        let without = root * Mat4::IDENTITY;
        for ((out, v), &bone) in self.skinned.iter_mut().zip(&self.base).zip(&self.bones) {
            let m = if bone == NO_BONE { &root } else { mats.get(bone as usize).unwrap_or(&without) };
            let n = Mat3::from_mat4(*m) * Vec3::from(v.normal);
            let p = Vec3::from(v.pos);
            out.pos = if projective { m.project_point3(p) } else { m.transform_point3(p) }.to_array();
            out.normal = n.normalize_or_zero().to_array();
        }
        self.dirty.set(true);
    }

    /// Replaces the vertex colours (`DrawParams::vertex_colors`), or puts the mesh's own back
    /// with `None`.
    pub fn set_vertex_colors(&mut self, colors: Option<&[[u8; 4]]>) {
        for (i, (out, v)) in self.skinned.iter_mut().zip(&self.base).enumerate() {
            out.color = colors.and_then(|c| c.get(i)).copied().unwrap_or(v.color);
        }
        self.dirty.set(true);
    }

    /// Rewrites the uniforms of materials that read dynamic segments (scrolling tile sizes,
    /// draw-config colours) for this frame's values, of the lit ones for the draw's point
    /// lights, and of the fogged ones for the draw's fog (`fog_changed`: it differs from the
    /// one they were last written with).
    /// Only the uniforms that differ from what the buffer holds are written, in one write over
    /// the range they span (`material_shadow`).
    pub fn set_draw_values(&self, queue: &wgpu::Queue, v: Option<&SegmentValues>, lights: &[eng_gfx::PointLight], fog: Option<&eng_gfx::FogOverride>, fog_changed: bool) {
        let mut shadow = self.material_shadow.borrow_mut();
        let stride = MATERIAL_STRIDE as usize;
        let mut changed: Option<(usize, usize)> = None;
        for (i, m) in self.materials.iter().enumerate() {
            let dynamic = self.dynamic.contains(&i);
            if !(dynamic && v.is_some()) && !m.lit && !(fog_changed && uses_fog(m)) {
                continue;
            }
            let mut u = material_uniform_with(m, v.filter(|_| dynamic), lights, fog);
            u.lights[0][3] = 1.0 - self.normal_length;
            let bytes = bytemuck::bytes_of(&u);
            let held = &mut shadow[i * stride..i * stride + bytes.len()];
            if held != bytes {
                held.copy_from_slice(bytes);
                changed = Some(changed.map_or((i, i), |(lo, _)| (lo, i)));
            }
        }
        if let Some((lo, hi)) = changed {
            queue.write_buffer(&self.material_buf, (lo * stride) as u64, &shadow[lo * stride..(hi + 1) * stride]);
        }
    }

    pub fn has_dynamic_materials(&self) -> bool {
        !self.dynamic.is_empty()
    }

    pub fn draw_count(&self) -> usize {
        self.draws.len()
    }
    pub fn vertex_count(&self) -> usize {
        self.base.len()
    }
    pub fn material_buffer(&self) -> &wgpu::Buffer {
        &self.material_buf
    }
}

pub(crate) fn write_texture(queue: &wgpu::Queue, tex: &wgpu::Texture, w: u32, h: u32, rgba: &[u8]) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        rgba,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}
