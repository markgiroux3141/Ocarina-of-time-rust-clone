//! Uploaded meshes: vertex and material buffers, texture bind groups, the draw ranges, and
//! posing (every vertex follows the matrix of the bone it was loaded under: `Posing`).

use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Range;

use eng_gfx::texture::WrapMode;
use eng_gfx::{BlendMode, CullMode, DrawList, Material, NO_BONE, SegmentValues, TextureSlot};
use glam::{Mat3, Mat4, Vec3};

use crate::Renderer;
use crate::device::COLOR_FORMAT;
use crate::materials::{MATERIAL_STRIDE, MaterialUniform, material_uniform, material_uniform_with, uses_fog};
use crate::mips;
use crate::pipelines::{CopyVertex, GpuVertex, Moves, PipelineKey};

/// Where a model's corners are moved to where they belong.
/// `GpuModel::draw`'s copies for a model that's there once.
pub(crate) const ONE: Range<u32> = 0..1;

enum Posing {
    /// Here, one by one, and sent to the card (`GpuModel::skinned`): the original's models, which have
    /// a few hundred corners.
    Corners,
    /// On the card, which only needs the bones: all that's a world's own (`G_PAINTED`, `G_AFAR`), with
    /// twenty times that and dozens of them in sight.
    Bones {
        /// The root, then each bone's place in the world.
        mats: Vec<Mat4>,
        buf: wgpu::Buffer,
        bg: wgpu::BindGroup,
        /// Which of `mats` each corner goes with.
        of: wgpu::Buffer,
        dirty: Cell<bool>,
    },
    /// On the card, many of them in one draw (`eng_gfx::DrawParams::together`).
    Copies { copies: Vec<CopyVertex>, buf: wgpu::Buffer, dirty: Cell<bool> },
}

pub struct GpuModel {
    vertex_buf: wgpu::Buffer,
    /// Which corner each triangle takes, for a model whose triangles share them (`shared`); the others
    /// have three of their own each.
    index_buf: Option<wgpu::Buffer>,
    posing: Posing,
    /// The skinned vertices changed since the last upload.
    dirty: Cell<bool>,
    pub(crate) materials: Vec<Material>,
    /// Materials whose uniforms depend on dynamic segments.
    pub(crate) dynamic: Vec<usize>,
    pub(crate) material_buf: wgpu::Buffer,
    /// What `material_buf` holds (the bytes last written to it): `set_draw_values` writes only
    /// the materials whose uniforms changed, in one write. Each `write_buffer` has a fixed cost
    /// (about 0.45 ms on Vulkan on Windows, 2026-10-27), so a write per material per frame
    /// (Link's 54) dominated the frame.
    pub(crate) material_shadow: std::cell::RefCell<Vec<u8>>,
    /// From where to where `material_buf` doesn't have it yet.
    material_unsent: Cell<Option<(usize, usize)>>,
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
    base: Vec<GpuVertex>,
    bones: Vec<u16>,
    /// What `vertex_buf` is to hold: the corners where they belong, or as they are with `Posing::Bones`
    /// and `Copies`.
    skinned: Vec<GpuVertex>,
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
            .zip(if self.smooth_afar { mips::all(draw) } else { vec![Vec::new(); draw.textures.len()] })
            .map(|(t, copies)| {
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("n64 texture"),
                    size: wgpu::Extent3d { width: t.image.width, height: t.image.height, depth_or_array_layers: 1 },
                    mip_level_count: 1 + copies.len() as u32,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: COLOR_FORMAT,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                write_texture(queue, &tex, t.image.width, t.image.height, &t.image.rgba);
                for (k, (w, h, rgba)) in copies.iter().enumerate() {
                    write_level(queue, &tex, k as u32 + 1, *w, *h, rgba);
                }
                tex.create_view(&Default::default())
            })
            .collect();

        let uniforms = material_bytes(&draw.materials);
        let (material_buf, material_bg) = self.material_buffer(device, queue, &uniforms);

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
        // So have its places and what moves in them, but few of those share a corner.
        let there = shared || draw.materials.iter().any(|m| m.geometry_mode & eng_gfx::G_AFAR != 0);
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
                moves: if there { Moves::Bones } else { Moves::Corners },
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
        let posing = if there {
            // the root for a corner without a bone
            let of: Vec<u32> = bones.iter().map(|&b| if b == NO_BONE { 0 } else { b as u32 + 1 }).collect();
            let mats = vec![Mat4::IDENTITY; of.iter().max().map_or(1, |&b| b as usize + 1)];
            let of_buf = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("corners' bones"),
                size: ((of.len() * 4) as u64).max(4),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&of_buf, 0, bytemuck::cast_slice(&of));
            self.bones(device, mats, of_buf)
        } else {
            Posing::Corners
        };
        let dynamic = draw.materials.iter().enumerate().filter(|(_, m)| m.is_dynamic()).map(|(i, _)| i).collect();
        GpuModel {
            vertex_buf,
            index_buf,
            posing,
            dirty: Cell::new(true),
            materials: draw.materials.clone(),
            dynamic,
            material_buf,
            material_shadow: std::cell::RefCell::new(uniforms),
            material_unsent: Cell::new(None),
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

    /// Another of `model`, for a second one in the same frame, with all that's the same for both (their
    /// corners, triangles and textures) only once on the card and never read again: `None` unless its
    /// bones are all that moves it.
    pub(crate) fn another(&self, device: &wgpu::Device, queue: &wgpu::Queue, model: &GpuModel) -> Option<GpuModel> {
        let Posing::Bones { mats, of, .. } = &model.posing else { return None };
        // as it was uploaded: a draw's own values are the first one's alone
        let uniforms = material_bytes(&model.materials);
        let (material_buf, material_bg) = self.material_buffer(device, queue, &uniforms);
        let mut draws = model.draws.clone();
        for (_, _, mat, _, key) in &mut draws {
            key.cull = model.materials[*mat as usize].cull;
        }
        Some(GpuModel {
            vertex_buf: model.vertex_buf.clone(),
            index_buf: model.index_buf.clone(),
            posing: self.bones(device, vec![Mat4::IDENTITY; mats.len()], of.clone()),
            // the first one's are sent before anything is drawn
            dirty: Cell::new(false),
            materials: model.materials.clone(),
            dynamic: model.dynamic.clone(),
            material_buf,
            material_shadow: std::cell::RefCell::new(uniforms),
            material_unsent: Cell::new(None),
            normal_length: 1.0,
            material_bg,
            texture_bgs: model.texture_bgs.clone(),
            tex_keys: model.tex_keys.clone(),
            views: model.views.clone(),
            sources: model.sources.clone(),
            portrait: None,
            image: None,
            draws,
            base: Vec::new(),
            bones: Vec::new(),
            skinned: Vec::new(),
        })
    }

    fn bones(&self, device: &wgpu::Device, mats: Vec<Mat4>, of: wgpu::Buffer) -> Posing {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("bones"),
            size: std::mem::size_of_val(&mats[..]) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("bones"), layout: &self.bones_layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }] });
        Posing::Bones { mats, buf, bg, of, dirty: Cell::new(true) }
    }

    fn material_buffer(&self, device: &wgpu::Device, queue: &wgpu::Queue, uniforms: &[u8]) -> (wgpu::Buffer, wgpu::BindGroup) {
        let material_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("materials"),
            size: (uniforms.len() as u64).max(MATERIAL_STRIDE),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&material_buf, 0, uniforms);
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
        (material_buf, material_bg)
    }
}

/// What a material buffer holds at first.
fn material_bytes(materials: &[Material]) -> Vec<u8> {
    materials
        .iter()
        .flat_map(|m| {
            let mut bytes = bytemuck::bytes_of(&material_uniform(m)).to_vec();
            bytes.resize(MATERIAL_STRIDE as usize, 0);
            bytes
        })
        .collect()
}

impl Renderer {
    /// `upload`, for `set_copies`. `None` for a mesh of more than one draw: its copies would be drawn
    /// first draw by draw, not one after another.
    pub(crate) fn upload_copies(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, draw: &DrawList) -> Option<GpuModel> {
        let mut m = self.upload(device, queue, draw);
        let [(_, _, _, _, key)] = &mut m.draws[..] else { return None };
        if key.moves != Moves::Corners {
            return None;
        }
        key.moves = Moves::Copies;
        self.pipeline(device, *key);
        m.posing = Posing::Copies { copies: Vec::new(), buf: copies_buffer(device, 64), dirty: Cell::new(false) };
        Some(m)
    }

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
                    {
                        let afar = view.texture().mip_level_count() > 1;
                        (view, this.sampler(device, s.wrap_s, s.wrap_t, bilinear, afar))
                    }
                }
                None => (this.white.clone(), this.sampler(device, WrapMode::Clamp, WrapMode::Clamp, false, false)),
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

    /// What the card doesn't have yet of its corners, materials, bones or copies: `send` takes each buffer,
    /// from where in it, and the bytes, at least one.
    pub(crate) fn unsent(&self, mut send: impl FnMut(&wgpu::Buffer, u64, &[u8])) {
        if let Some((from, to)) = self.material_unsent.take() {
            send(&self.material_buf, from as u64, &self.material_shadow.borrow()[from..to]);
        }
        let mut take = |dirty: &Cell<bool>, buf: &wgpu::Buffer, bytes: &[u8]| {
            if dirty.replace(false) && !bytes.is_empty() {
                send(buf, 0, bytes);
            }
        };
        take(&self.dirty, &self.vertex_buf, bytemuck::cast_slice(&self.skinned));
        match &self.posing {
            Posing::Corners => {}
            Posing::Bones { mats, buf, dirty, .. } => take(dirty, buf, bytemuck::cast_slice(mats)),
            Posing::Copies { copies, buf, dirty } => take(dirty, buf, bytemuck::cast_slice(copies)),
        }
    }

    /// For a model of `Renderer::upload_copies`: a new frame's begin.
    pub(crate) fn no_copies(&mut self) {
        if let Posing::Copies { copies, .. } = &mut self.posing {
            copies.clear();
        }
    }

    /// For a model of `Renderer::upload_copies`: where each copy goes, and its segment values. Drawn in
    /// this order. Gives back which of the frame's they are, for `draw`.
    pub(crate) fn add_copies<'a>(&mut self, device: &wgpu::Device, all: impl Iterator<Item = (Mat4, Option<&'a SegmentValues>)>) -> Range<u32> {
        let Posing::Copies { copies, buf, dirty } = &mut self.posing else { return 0..0 };
        let material = &self.materials[self.draws[0].2 as usize];
        let from = copies.len() as u32;
        copies.extend(all.map(|(place, v)| {
            let u = material_uniform_with(material, v, &[], None);
            CopyVertex { place: place.to_cols_array_2d(), prim: u.prim, env: u.env, uv_off: u.uv_off, prim_lod: u.params[0] }
        }));
        if copies.len() * std::mem::size_of::<CopyVertex>() > buf.size() as usize {
            *buf = copies_buffer(device, copies.len().next_power_of_two());
        }
        dirty.set(true);
        from..copies.len() as u32
    }

    /// Its corners, for `draw`.
    pub(crate) fn bind(&self, pass: &mut wgpu::RenderPass) {
        pass.set_vertex_buffer(0, self.vertex_buf.slice(..));
        if let Some(b) = &self.index_buf {
            pass.set_index_buffer(b.slice(..), wgpu::IndexFormat::Uint32);
        }
        match &self.posing {
            Posing::Corners => {}
            Posing::Bones { of, bg, .. } => {
                pass.set_vertex_buffer(1, of.slice(..));
                pass.set_bind_group(3, bg, &[]);
            }
            Posing::Copies { buf, .. } => pass.set_vertex_buffer(1, buf.slice(..)),
        }
    }

    /// One of its `draws`, for these `copies` of it: `ONE`, but for a model of `Renderer::upload_copies`.
    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass, start: u32, count: u32, copies: Range<u32>) {
        if self.index_buf.is_some() {
            pass.draw_indexed(start..start + count, 0, copies);
        } else {
            pass.draw(start..start + count, copies);
        }
    }

    /// Every vertex follows the matrix of the bone it was loaded under. A
    /// projective `root` (a bottom row other than `0 0 0 1`, such as a perspective placed on
    /// part of the overlay) is divided by w here, so the texture is interpolated affinely
    /// across each triangle.
    /// (The shader's `vs_bones` does the same for `Posing::Bones`.)
    pub fn pose(&mut self, bone_mats: &[Mat4], root: Mat4) {
        if let Posing::Bones { mats, dirty, .. } = &mut self.posing {
            for (i, m) in mats.iter_mut().enumerate() {
                *m = i.checked_sub(1).and_then(|b| bone_mats.get(b)).map_or(root, |&b| root * b);
            }
            dirty.set(true);
            return;
        }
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
    /// Only the uniforms that differ from what the buffer holds are sent with the next frame drawn, all
    /// the range they span at once (`material_shadow`).
    pub fn set_draw_values(&self, v: Option<&SegmentValues>, lights: &[eng_gfx::PointLight], fog: Option<&eng_gfx::FogOverride>, fog_changed: bool) {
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
            let (from, to) = (lo * stride, (hi + 1) * stride);
            self.material_unsent.set(Some(self.material_unsent.get().map_or((from, to), |(a, b)| (a.min(from), b.max(to)))));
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

fn copies_buffer(device: &wgpu::Device, room: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("copies"),
        size: (room * std::mem::size_of::<CopyVertex>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(crate) fn write_texture(queue: &wgpu::Queue, tex: &wgpu::Texture, w: u32, h: u32, rgba: &[u8]) {
    write_level(queue, tex, 0, w, h, rgba);
}

fn write_level(queue: &wgpu::Queue, tex: &wgpu::Texture, mip_level: u32, w: u32, h: u32, rgba: &[u8]) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: tex, mip_level, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        rgba,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
}
