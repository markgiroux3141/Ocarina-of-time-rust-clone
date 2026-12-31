//! Drawing submitted lists (`eng_gfx::DrawLists`): the OPA list, then the XLU list, in order.
//!
//! Meshes are uploaded the first time their key is drawn, from the app's `MeshSource`. A key
//! drawn several times in one frame gets one GPU instance per use (the N-th draw of a key uses
//! its N-th instance), since each carries its own pose and material values. A draw's segment
//! values are written into the instance's dynamic materials; its transform and bones re-skin
//! the instance only when they changed.
//!
//! Neighbours that may be drawn together (`eng_gfx::DrawParams::together`) are one model with many
//! copies.

use std::collections::HashMap;
use std::ops::Range;

use eng_gfx::{DrawCmd, DrawList, DrawLists, MeshKey};
use glam::Mat4;

use crate::model::ONE;
use crate::{Camera, GpuModel, Lighting, LineVertex, Renderer, Screen, Target};

/// Where meshes come from: the app resolves the game's mesh keys (asset-pack records and its
/// own built-in meshes).
pub trait MeshSource {
    /// The mesh for `key`, or `None` if there's none (the draw is skipped, once logged).
    fn mesh(&mut self, key: &MeshKey) -> Option<DrawList>;
}

struct Instance {
    model: GpuModel,
    /// The pose it was last skinned with.
    posed: Option<(Mat4, Vec<Mat4>)>,
    /// The point lights its lit materials were last written with.
    lights: Vec<eng_gfx::PointLight>,
    /// The fog its fogged materials were last written with.
    fog: Option<eng_gfx::FogOverride>,
    /// The vertex colours it was last given (`DrawParams::vertex_colors`).
    vertex_colors: Option<Vec<[u8; 4]>>,
    /// The image it was last given (`DrawParams::image`).
    image: Option<eng_gfx::DrawImage>,
    /// The textures it was last given by source (`DrawParams::texture_images`).
    texture_images: Vec<eng_gfx::SourceImage>,
    /// Whether it culls front faces in place of back ones (`DrawParams::cull_front`).
    cull_front: bool,
}

impl Instance {
    fn new(model: GpuModel) -> Instance {
        Instance { model, posed: None, lights: Vec::new(), fog: None, vertex_colors: None, image: None, texture_images: Vec::new(), cull_front: false }
    }
}

/// Uploaded meshes by key, with their per-frame instances.
#[derive(Default)]
pub struct MeshCache {
    meshes: HashMap<MeshKey, Vec<Instance>>,
    /// The meshes drawn many at once, each with all a frame's copies (`GpuModel::add_copies`), or `None`
    /// for one that can't be.
    many: HashMap<MeshKey, Option<GpuModel>>,
    missing: HashMap<MeshKey, ()>,
}

/// What a frame draws: the n-th use of a mesh, or some of its copies.
enum Drawn<'a> {
    One(&'a MeshKey, usize),
    Many(&'a MeshKey),
}

fn may_be_together(c: &DrawCmd) -> bool {
    c.params.together && !c.params.screen && c.bones.is_empty()
}

/// How many of `all`, from the first, are drawn together.
fn together(all: &[(&DrawCmd, u8)]) -> usize {
    let first = all[0].0;
    all.iter().take_while(|(c, list)| *list == 0 && may_be_together(c) && c.mesh == first.mesh).count()
}

/// The opaque list as it's drawn: what may be drawn together after everything else, each mesh's next to
/// each other. (They're shadows, one after each of the people who cast them. They lie on the ground
/// and leave the depth as it is, so it looks the same.)
fn opaque(opa: &[DrawCmd]) -> Vec<&DrawCmd> {
    let (last, mut all): (Vec<&DrawCmd>, Vec<&DrawCmd>) = opa.iter().partition(|c| may_be_together(c));
    let mut meshes: Vec<&MeshKey> = Vec::new();
    for c in &last {
        if !meshes.contains(&&c.mesh) {
            meshes.push(&c.mesh);
        }
    }
    for m in meshes {
        all.extend(last.iter().filter(|c| c.mesh == *m));
    }
    all
}

impl MeshCache {
    pub fn new() -> MeshCache {
        MeshCache::default()
    }

    /// Drops every uploaded mesh (after a scene change).
    pub fn clear(&mut self) {
        self.meshes.clear();
        self.many.clear();
        self.missing.clear();
    }

    /// Uploads `key`'s mesh before anything draws it, so that nothing has to wait when it comes into
    /// sight.
    pub fn ready(&mut self, r: &mut Renderer, device: &wgpu::Device, queue: &wgpu::Queue, source: &mut dyn MeshSource, key: &MeshKey) {
        if !self.meshes.contains_key(key)
            && !self.missing.contains_key(key)
            && let Some(d) = source.mesh(key)
        {
            self.meshes.insert(key.clone(), vec![Instance::new(r.upload(device, queue, &d))]);
        }
    }

    /// How many distinct meshes are uploaded.
    pub fn len(&self) -> usize {
        self.meshes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.meshes.is_empty()
    }

    /// Gets all of `run` ready in one, if they can be: which of their mesh's copies they are.
    fn prepare_many(&mut self, r: &mut Renderer, device: &wgpu::Device, queue: &wgpu::Queue, source: &mut dyn MeshSource, run: &[(&DrawCmd, u8)]) -> Option<Range<u32>> {
        let key = &run[0].0.mesh;
        if self.missing.contains_key(key) {
            return None;
        }
        if !self.many.contains_key(key) {
            let m = source.mesh(key).and_then(|d| r.upload_copies(device, queue, &d));
            self.many.insert(key.clone(), m);
        }
        let model = self.many.get_mut(key)?.as_mut()?;
        Some(model.add_copies(device, run.iter().map(|(c, _)| (c.transform, c.params.segments.as_ref()))))
    }

    /// The model of one of a frame's draws.
    fn model(&self, of: &Drawn) -> &GpuModel {
        match of {
            Drawn::One(k, n) => &self.meshes[*k][*n].model,
            Drawn::Many(k) => self.many[*k].as_ref().expect("one that can be"),
        }
    }

    /// Gets the `n`-th instance of `cmd`'s mesh ready for this draw.
    fn prepare(&mut self, r: &mut Renderer, device: &wgpu::Device, queue: &wgpu::Queue, source: &mut dyn MeshSource, cmd: &DrawCmd, n: usize) -> bool {
        if self.missing.contains_key(&cmd.mesh) {
            return false;
        }
        let list = self.meshes.entry(cmd.mesh.clone()).or_default();
        while list.len() <= n {
            if let Some(model) = list.first().and_then(|i| r.another(device, queue, &i.model)) {
                list.push(Instance::new(model));
                continue;
            }
            let Some(d) = source.mesh(&cmd.mesh) else {
                log::warn!("no mesh {:?}", cmd.mesh);
                self.missing.insert(cmd.mesh.clone(), ());
                return false;
            };
            list.push(Instance::new(r.upload(device, queue, &d)));
        }
        let inst = &mut list[n];
        r.set_portrait(device, &mut inst.model, cmd.params.portrait);
        if inst.posed.as_ref().is_none_or(|(t, b)| *t != cmd.transform || *b != cmd.bones) {
            inst.model.pose(&cmd.bones, cmd.transform);
            inst.posed = Some((cmd.transform, cmd.bones.clone()));
        }
        if inst.vertex_colors != cmd.params.vertex_colors {
            inst.model.set_vertex_colors(cmd.params.vertex_colors.as_deref());
            inst.vertex_colors = cmd.params.vertex_colors.clone();
        }
        if inst.image != cmd.params.image || inst.texture_images != cmd.params.texture_images {
            r.set_images(device, queue, &mut inst.model, cmd.params.image.as_ref(), &cmd.params.texture_images);
            inst.image = cmd.params.image.clone();
            inst.texture_images = cmd.params.texture_images.clone();
        }
        if inst.cull_front != cmd.params.cull_front {
            r.set_cull_front(device, &mut inst.model, cmd.params.cull_front);
            inst.cull_front = cmd.params.cull_front;
        }
        let lights_changed = inst.lights != cmd.params.lights;
        let fog_changed = inst.fog != cmd.params.fog;
        let normal_length = cmd.params.normal_length.unwrap_or(1.0);
        let normals_changed = inst.model.normal_length != normal_length;
        inst.model.normal_length = normal_length;
        if (cmd.params.segments.is_some() && inst.model.has_dynamic_materials()) || lights_changed || fog_changed || normals_changed {
            inst.model.set_draw_values(cmd.params.segments.as_ref(), &cmd.params.lights, cmd.params.fog.as_ref(), fog_changed);
            inst.lights = cmd.params.lights.clone();
            inst.fog = cmd.params.fog;
        }
        true
    }
}

impl Renderer {
    /// Records `lists` (OPA, then XLU) with the world lines, then the letterbox, the overlay
    /// meshes and the overlay lines.
    #[allow(clippy::too_many_arguments)]
    pub fn render_lists(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &Target,
        lists: &DrawLists,
        cache: &mut MeshCache,
        source: &mut dyn MeshSource,
        camera: &Camera,
        light: &Lighting,
        world_lines: &[LineVertex],
        clear: [f64; 4],
    ) {
        let mut uses: HashMap<&MeshKey, usize> = HashMap::new();
        let mut order: Vec<Drawn> = Vec::new();
        let mut ortho: Vec<bool> = Vec::new();
        let mut copies: Vec<Range<u32>> = Vec::new();
        cache.many.values_mut().flatten().for_each(GpuModel::no_copies);
        let mut order_2d: Vec<(&MeshKey, usize)> = Vec::new();
        let mut order_pause: Vec<(&MeshKey, usize)> = Vec::new();
        let mut ortho_pause: Vec<bool> = Vec::new();
        let mut opa_models = 0;
        // The portrait first: its target is what the frame's draws bind.
        let mut portrait_order: Vec<(&MeshKey, usize)> = Vec::new();
        if let Some(p) = &lists.portrait {
            self.prepare_portrait(device, p.width, p.height);
            for cmd in &p.cmds {
                let n = uses.entry(&cmd.mesh).or_default();
                if cache.prepare(self, device, queue, source, cmd, *n) {
                    portrait_order.push((&cmd.mesh, *n));
                }
                *n += 1;
            }
        }
        let n_opa = lists.opa.len();
        // 0: the 3D lists, 1: the pause menu's, 2: the overlay's.
        let all = opaque(&lists.opa).into_iter().chain(&lists.xlu).map(|c| (c, 0)).chain(lists.pause.iter().map(|c| (c, 1))).chain(lists.overlay_2d.iter().map(|c| (c, 2)));
        let all: Vec<(&DrawCmd, u8)> = all.collect();
        // Up to here, what's drawn together has been.
        let mut done = 0;
        for (k, &(cmd, list)) in all.iter().enumerate() {
            if k == n_opa {
                opa_models = order.len();
            }
            if k < done {
                continue;
            }
            let run = together(&all[k..if k < n_opa { n_opa } else { all.len() }]);
            if run > 0 {
                if let Some(of) = cache.prepare_many(self, device, queue, source, &all[k..k + run]) {
                    order.push(Drawn::Many(&cmd.mesh));
                    ortho.push(false);
                    copies.push(of);
                    done = k + run;
                    continue;
                }
            }
            let n = uses.entry(&cmd.mesh).or_default();
            if cache.prepare(self, device, queue, source, cmd, *n) {
                if list == 2 {
                    order_2d.push((&cmd.mesh, *n));
                } else if list == 1 {
                    order_pause.push((&cmd.mesh, *n));
                    ortho_pause.push(cmd.params.screen);
                } else {
                    order.push(Drawn::One(&cmd.mesh, *n));
                    ortho.push(cmd.params.screen);
                    copies.push(ONE);
                }
            }
            *n += 1;
        }
        let models: Vec<&GpuModel> = order.iter().map(|d| cache.model(d)).collect();
        let models_2d: Vec<&GpuModel> = order_2d.iter().map(|(k, n)| &cache.meshes[*k][*n].model).collect();
        let models_pause: Vec<&GpuModel> = order_pause.iter().map(|(k, n)| &cache.meshes[*k][*n].model).collect();
        if let Some(p) = &lists.portrait {
            let models: Vec<&GpuModel> = portrait_order.iter().map(|(k, n)| &cache.meshes[*k][*n].model).collect();
            self.render_portrait(queue, encoder, p, &models);
        }
        let overlay: Vec<LineVertex> = lists.overlay.iter().map(|p| LineVertex { pos: p.pos.to_array(), color: p.color }).collect();
        if n_opa >= lists.opa.len() + lists.xlu.len() + lists.pause.len() + lists.overlay_2d.len() {
            opa_models = order.len();
        }
        let screen = Screen {
            overlay_models: &models_2d,
            pause_models: &models_pause,
            pause_view: lists.pause_view,
            pause_ortho: &ortho_pause,
            letterbox_rows: lists.letterbox_rows,
            pillarbox: lists.pillarbox,
            noise_seed: lists.noise_seed,
            ortho_models: &ortho,
            copies: &copies,
            opa_models,
            opa_fill: lists.opa_fill,
            xlu_fill: lists.xlu_fill,
            overlay_fill: lists.overlay_fill,
            vis_mono: lists.vis_mono,
            depth_probes: lists.depth_probes.clone(),
            distortion: lists.distortion,
        };
        self.render_screen(device, queue, encoder, target, &models, camera, light, world_lines, &overlay, clear, &screen);
    }
}
