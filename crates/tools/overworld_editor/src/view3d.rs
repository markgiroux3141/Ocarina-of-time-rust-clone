//! The 3D view: the built level in perspective, textured with its baked lighting as the N64
//! draws it (texture x vertex colour; cutouts alpha-tested, water blended), with an orbit
//! camera. Rendered offscreen with the window's own wgpu device and shown as an egui image,
//! as the OoT Clone's viewer does. The placed actors are their captures (`crate::captures`),
//! drawn in the same pass by the game's own renderer (`eng_render`: the colour combiner, the
//! game's lights and fog), as are their thumbnails for the palette. The Reference mode's rooms
//! (`crate::reference`: a dungeon of the game's) are drawn by that renderer too, cut at `cut` like
//! the level.

use crate::scene::Mat;
use bytemuck::{Pod, Zeroable};
use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use glam::{Mat4, Vec3, Vec4};
use overworld::textures::Library;
use overworld::Level;
use std::collections::HashMap;
use wgpu::util::DeviceExt;

/// An actor's capture by key: its overlay, params and setting rotation.
pub type ActorKey = (String, u16, [i16; 3]);

/// A placed actor's capture to draw, and where: its editor-space transform.
pub struct ActorDraw {
    pub found: crate::captures::Found,
    pub transform: Mat4,
}

/// The game's axes in the editor's: x stays, the game's y (up) is the editor's z, the game's z
/// (south) is the editor's -y.
pub const GAME_TO_EDITOR: Mat4 = Mat4::from_cols(Vec4::X, Vec4::Z, Vec4::NEG_Y, Vec4::W);

/// An actor's transform in the editor: at `pos`, turned by its y rotation (binary angle) as the
/// game turns it.
pub fn actor_transform(pos: Vec3, rot_y: i16) -> Mat4 {
    Mat4::from_translation(pos) * GAME_TO_EDITOR * Mat4::from_rotation_y(rot_y as f32 * std::f32::consts::PI / 32768.0)
}

/// A thumbnail's side, in pixels (drawn at twice the size it's shown).
pub const THUMB: u32 = 96;

/// The thumbnails' background: the palette's raised colour.
const THUMB_BG: [f64; 4] = [0x26 as f64 / 255.0, 0x2e as f64 / 255.0, 0x2b as f64 / 255.0, 1.0];

/// How many thumbnails are drawn per frame at most (the rest the next frames).
const THUMBS_PER_FRAME: usize = 12;

const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;
pub const FOV: f32 = 50.0;
const SKY: [f64; 3] = [0.55, 0.70, 0.86];

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub target: Vec3,
    /// Radians: 0 looks from the east, -90 degrees from the south.
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
}

impl Camera {
    pub fn eye(&self) -> Vec3 {
        let (cp, sp) = (self.pitch.cos(), self.pitch.sin());
        self.target + Vec3::new(cp * self.yaw.cos(), cp * self.yaw.sin(), sp) * self.dist
    }

    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        let near = (self.dist * 0.01).clamp(2.0, 50.0);
        let proj = glam::camera::rh::proj::directx::perspective(FOV.to_radians(), aspect.max(0.01), near, self.dist * 8.0 + 60000.0);
        proj * glam::camera::rh::view::look_at_mat4(self.eye(), self.target, Vec3::Z)
    }

    /// The ray through a point in the view (`ndc` in -1..1, y up).
    pub fn ray(&self, aspect: f32, ndc: [f32; 2]) -> (Vec3, Vec3) {
        let inv = self.view_proj(aspect).inverse();
        let a = inv * Vec4::new(ndc[0], ndc[1], 0.0, 1.0);
        let b = inv * Vec4::new(ndc[0], ndc[1], 1.0, 1.0);
        let (a, b) = (a.truncate() / a.w, b.truncate() / b.w);
        (a, (b - a).normalize())
    }

    /// Screen position of a world point, if it's in front of the camera.
    pub fn project(&self, rect: egui::Rect, p: Vec3) -> Option<egui::Pos2> {
        let c = self.view_proj(rect.width() / rect.height()) * p.extend(1.0);
        if c.w <= 1e-3 {
            return None;
        }
        let n = c.truncate() / c.w;
        Some(egui::Pos2::new(rect.left() + (n.x * 0.5 + 0.5) * rect.width(), rect.top() + (0.5 - n.y * 0.5) * rect.height()))
    }

    /// Orbit drag: yaw and pitch, from above only or `under` the ground too, to see a ceiling.
    pub fn orbit(&mut self, d: egui::Vec2, under: bool) {
        self.yaw -= d.x * 0.008;
        self.pitch = (self.pitch + d.y * 0.008).clamp(if under { -1.55 } else { 0.03 }, 1.55);
    }

    /// Pan drag: the target moves with the pointer, across the view.
    pub fn pan(&mut self, d: egui::Vec2, view_h: f32) {
        let fwd = (self.target - self.eye()).normalize();
        let right = fwd.cross(Vec3::Z).normalize();
        let up = right.cross(fwd);
        let k = 2.0 * self.dist * (FOV.to_radians() * 0.5).tan() / view_h.max(1.0);
        self.target += (-right * d.x + up * d.y) * k;
    }

    pub fn zoom(&mut self, f: f32) {
        self.dist = (self.dist * f).clamp(40.0, 200000.0);
    }

    /// Looks at a box (x0, y0, x1, y1) at height z from the south, from above, far enough back
    /// that it fits a view of this aspect (width / height).
    pub fn frame(&mut self, bb: [f64; 4], z: f64, aspect: f32) {
        let (w, h) = (((bb[2] - bb[0]) as f32).max(500.0), ((bb[3] - bb[1]) as f32).max(500.0));
        self.target = Vec3::new(((bb[0] + bb[2]) * 0.5) as f32, ((bb[1] + bb[3]) * 0.5) as f32, z as f32);
        self.yaw = -90f32.to_radians();
        self.pitch = 50f32.to_radians();
        let half_v = (FOV.to_radians() * 0.5).tan();
        let half_h = half_v * aspect.max(0.1);
        // across: the level's width against the horizontal field; up the screen: its depth, foreshortened
        self.dist = (0.5 * w / half_h).max(0.5 * h * self.pitch.sin() / half_v) * 1.1;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    pos: [f32; 3],
    uv: [f32; 2],
    color: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    /// Fog start and end distances.
    fog: [f32; 4],
    sky: [f32; 4],
    /// The game's fog (`view3d.wgsl`): multiplier, offset, far plane (0: off), and how much nearer
    /// than the eye it's measured from.
    game: [f32; 4],
}

/// How far behind what it looks at the game's camera usually is: the 3D view measures the game's
/// fog from this far in front of its orbit target, so what it orbits looks as it does in play,
/// zoomed out or not.
const GAME_EYE: f32 = 250.0;

/// `gSPFogPosition(near, 1000)`'s (multiplier, offset), as `oot_game::env::fog_factor` makes them.
fn fog_factor(near: i32, far: i32) -> (f32, f32) {
    let far = if far == near { far + 1 } else { far };
    let (m, o) = if near >= 1000 {
        (0, 0)
    } else if near >= 997 {
        (0x7FFF, 0x8100u16 as i16 as i32)
    } else if near < 0 {
        (0, 255)
    } else {
        (128000 / (far - near), (500 - near) * 256 / (far - near))
    };
    (m as i16 as f32, o as i16 as f32)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Opaque,
    Cutout,
    Blend,
}

struct Batch {
    vbuf: wgpu::Buffer,
    count: u32,
    bind: wgpu::BindGroup,
    kind: Kind,
    cull: bool,
    decal: bool,
    /// Ceilings or roofs (`ceilings.rs`), hidden with `hide_covers`. Ceilings are always culled
    /// from behind, so from above you see into the rooms under them.
    cover: bool,
}

/// A triangle of an overlay (the Reference mode's collision or water boxes): in the editor's axes,
/// its colour (alpha under 255: blended, drawn over what's under it), and the room it's in (`None`:
/// drawn whichever rooms are).
pub struct OverlayTri {
    pub room: Option<usize>,
    pub tri: [Vec3; 3],
    pub color: [u8; 4],
}

/// The overlays: the collision, the water boxes.
#[derive(Clone, Copy)]
pub enum Overlay {
    Collision = 0,
    Water = 1,
}

/// One room's overlay triangles, opaque or blended.
struct OverlayBatch {
    room: Option<usize>,
    vbuf: wgpu::Buffer,
    count: u32,
    blend: bool,
}

/// One entry list of a reference room, uploaded and posed in the editor's axes.
struct RoomModel {
    room: usize,
    xlu: bool,
    model: eng_render::GpuModel,
    /// The list's site matrices' bases (Jabu-Jabu's walls), posed with the draw config's matrix.
    sites: Vec<Mat4>,
}

struct Target {
    size: (u32, u32),
    msaa: wgpu::TextureView,
    depth: wgpu::TextureView,
    resolve: wgpu::TextureView,
    /// `resolve`'s texture, for reading it back (`read_rgba`).
    #[cfg_attr(not(test), allow(dead_code))]
    resolve_tex: wgpu::Texture,
}

pub struct View3d {
    rs: egui_wgpu::RenderState,
    shader: wgpu::ShaderModule,
    layout: wgpu::PipelineLayout,
    tex_layout: wgpu::BindGroupLayout,
    globals: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    pipelines: HashMap<(Kind, bool, bool), wgpu::RenderPipeline>,
    batches: Vec<Batch>,
    /// By texture name.
    textures: HashMap<String, wgpu::TextureView>,
    white: wgpu::TextureView,
    target: Option<(Target, egui::TextureId)>,
    pub cam: Camera,
    /// Don't draw ceilings or the roofs over them: a cutaway, to see into caves from above.
    pub hide_covers: bool,
    /// With storeys, the ceiling of the one being edited: nothing over it is drawn, so you see into
    /// it from above, unless `show_above`.
    pub cut: Option<f32>,
    pub show_above: bool,
    /// The theme's scene's fog (`Theme::fog`), drawn as the game draws it while `game_fog` is on.
    pub fog: Option<overworld::theme::FogLook>,
    pub game_fog: bool,
    pub framed: bool,
    /// The last rendered view's width / height.
    pub aspect: f32,
    /// The game's renderer for the actors in the view, and another for their thumbnails (each
    /// writes its own frame's globals).
    game: eng_render::Renderer,
    thumb_game: eng_render::Renderer,
    /// The placed actors' meshes by capture, one posed instance per use, with the transform it was
    /// posed with; this frame's in drawing order; and the captures' generation they're from.
    actor_models: HashMap<ActorKey, Vec<(eng_render::GpuModel, Option<Mat4>)>>,
    actor_order: Vec<(ActorKey, usize)>,
    actor_gen: u64,
    /// The lights the actors were captured under, in the game's axes (`set_capture_light`).
    capture_light: eng_render::Lighting,
    thumbs: HashMap<ActorKey, egui::TextureId>,
    thumb_target: Option<eng_render::Target>,
    thumb_budget: usize,
    /// The Reference mode's rooms, which of them are drawn (by room index), the scene's lights
    /// in the editor's axes, and the draw config's textures they were last given.
    rooms: Vec<RoomModel>,
    pub rooms_shown: Vec<bool>,
    room_light: eng_render::Lighting,
    room_textures: [Vec<eng_gfx::SourceImage>; 2],
    /// What's behind everything instead of the sky (the Reference mode's dungeons).
    pub background: Option<[f64; 3]>,
    /// The overlays (`Overlay`) and whether each is drawn; whether the rooms' own meshes are.
    overlays: [Vec<OverlayBatch>; 2],
    pub show_overlay: [bool; 2],
    pub draw_rooms: bool,
    /// The white texture bound for the overlays.
    white_bind: wgpu::BindGroup,
}

impl View3d {
    pub fn new(rs: &egui_wgpu::RenderState) -> View3d {
        let device = &rs.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("level"),
            source: wgpu::ShaderSource::Wgsl(include_str!("view3d.wgsl").into()),
        });
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("texture"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("level"),
            bind_group_layouts: &[Some(&globals_layout), Some(&tex_layout)],
            immediate_size: 0,
        });
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: globals.as_entire_binding() }],
        });
        let white = upload_texture(device, &rs.queue, &image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 255, 255, 255])));
        let white_sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());
        let white_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("overlay"),
            layout: &tex_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&white) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&white_sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&white) },
            ],
        });
        View3d {
            rs: rs.clone(),
            shader,
            layout,
            tex_layout,
            globals,
            globals_bg,
            pipelines: HashMap::new(),
            batches: vec![],
            textures: HashMap::new(),
            white,
            target: None,
            cam: Camera { target: Vec3::ZERO, yaw: -90f32.to_radians(), pitch: 0.7, dist: 4000.0 },
            hide_covers: false,
            cut: None,
            show_above: false,
            fog: None,
            game_fog: true,
            framed: false,
            aspect: 1.0,
            game: eng_render::Renderer::new(device, &rs.queue),
            thumb_game: eng_render::Renderer::new(device, &rs.queue),
            actor_models: HashMap::new(),
            actor_order: vec![],
            actor_gen: u64::MAX,
            capture_light: eng_render::Lighting::default(),
            thumbs: HashMap::new(),
            thumb_target: None,
            thumb_budget: THUMBS_PER_FRAME,
            rooms: vec![],
            rooms_shown: vec![],
            room_light: eng_render::Lighting::default(),
            room_textures: Default::default(),
            background: None,
            overlays: Default::default(),
            show_overlay: [true; 2],
            draw_rooms: true,
            white_bind,
        }
    }

    /// The lights the captures were made under (the manifest's), in the game's axes.
    pub fn set_capture_light(&mut self, l: &oot_game::actor_capture::CaptureLight) {
        let c = |v: [u8; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32) / 255.0;
        let d = |v: [i8; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
        self.capture_light = eng_render::Lighting { dir: d(l.dirs[0]), color: c(l.colors[0]), dir2: d(l.dirs[1]), color2: c(l.colors[1]), ambient: c(l.ambient), fog: None };
    }

    /// A new frame: the thumbnails' budget again.
    pub fn new_frame(&mut self) {
        self.thumb_budget = THUMBS_PER_FRAME;
    }

    /// Drops what was made from another generation of the captures (read again).
    fn check_generation(&mut self, generation: u64) {
        if generation != self.actor_gen {
            self.actor_models.clear();
            let mut er = self.rs.renderer.write();
            for (_, id) in self.thumbs.drain() {
                er.free_texture(&id);
            }
            self.actor_gen = generation;
        }
    }

    /// The actors to draw in the next render: each capture uploaded once per use, posed when its
    /// transform changes.
    pub fn set_actors(&mut self, generation: u64, draws: &[ActorDraw]) {
        self.check_generation(generation);
        self.actor_order.clear();
        let mut uses: HashMap<ActorKey, usize> = HashMap::new();
        for d in draws {
            let key = d.found.key();
            let n = uses.entry(key.clone()).or_default();
            let list = self.actor_models.entry(key.clone()).or_default();
            while list.len() <= *n {
                list.push((self.game.upload(&self.rs.device, &self.rs.queue, &d.found.capture().mesh), None));
            }
            let (m, t) = &mut list[*n];
            if *t != Some(d.transform) {
                m.pose(&[], d.transform);
                *t = Some(d.transform);
            }
            self.actor_order.push((key, *n));
            *n += 1;
        }
    }

    /// The rooms to draw: every room of a dungeon of the game's, each entry's lists uploaded once,
    /// in the editor's axes; the scene's lights (no fog). All are shown to begin with.
    pub fn set_rooms(&mut self, l: &crate::reference::Loaded) {
        self.clear_rooms();
        for r in &l.rooms {
            self.add_room(r.index, &r.opa, &r.xlu);
        }
        let e = &l.scene.lights;
        let c = |v: [u8; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32) / 255.0;
        let d = |v: [i8; 3]| GAME_TO_EDITOR.transform_vector3(Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32));
        self.room_light = eng_render::Lighting { dir: d(e.light1_dir), color: c(e.light1_color), dir2: d(e.light2_dir), color2: c(e.light2_color), ambient: c(e.ambient), fog: None };
        self.set_room_values(&l.scene, true);
    }

    /// A level's own rooms, lit already.
    pub fn set_level_rooms(&mut self, rooms: &[crate::reference::Room]) {
        self.clear_rooms();
        for r in rooms {
            self.add_room(r.index, &r.opa, &r.xlu);
        }
        let l = &self.capture_light;
        let to = |v: Vec3| GAME_TO_EDITOR.transform_vector3(v);
        self.room_light = eng_render::Lighting { dir: to(l.dir), color: l.color, dir2: to(l.dir2), color2: l.color2, ambient: l.ambient, fog: None };
        for m in &mut self.rooms {
            let bones: Vec<Mat4> = m.sites.clone();
            m.model.pose(&bones, GAME_TO_EDITOR);
        }
    }

    pub fn clear_rooms(&mut self) {
        self.rooms.clear();
        self.rooms_shown.clear();
        self.room_textures = Default::default();
    }

    /// No level of the builder's to draw.
    pub fn clear_level(&mut self) {
        self.batches.clear();
        self.fog = None;
        self.cut = None;
    }

    fn add_room(&mut self, room: usize, opa: &[eng_gfx::DrawList], xlu: &[eng_gfx::DrawList]) {
        for (xlu, lists) in [(false, opa), (true, xlu)] {
            for d in lists {
                let model = self.game.upload(&self.rs.device, &self.rs.queue, d);
                let sites = d.site_bases.iter().map(Mat4::from_cols_array).collect();
                self.rooms.push(RoomModel { room, xlu, model, sites });
            }
        }
        self.rooms_shown.resize(self.rooms_shown.len().max(room + 1), true);
    }

    /// An overlay's triangles, in place of what it had: a batch per room, opaque and blended apart.
    pub fn set_overlay(&mut self, which: Overlay, tris: &[OverlayTri]) {
        // culled from behind, as the game's meshes are: from above you see into a room, not its
        // ceiling
        self.pipeline(Kind::Opaque, true, false);
        self.pipeline(Kind::Blend, true, true);
        let mut groups: HashMap<(Option<usize>, bool), Vec<Vertex>> = HashMap::new();
        for t in tris {
            let g = groups.entry((t.room, t.color[3] < 255)).or_default();
            for p in t.tri {
                g.push(Vertex { pos: p.to_array(), uv: [0.0; 2], color: t.color });
            }
        }
        let device = &self.rs.device;
        self.overlays[which as usize] = groups
            .into_iter()
            .map(|((room, blend), vs)| OverlayBatch {
                room,
                vbuf: device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("overlay"), contents: bytemuck::cast_slice(&vs), usage: wgpu::BufferUsages::VERTEX }),
                count: vs.len() as u32,
                blend,
            })
            .collect();
    }

    /// The scene draw config's values for this frame (`SceneState::run_draw_config`): the
    /// scrolling and colours of the rooms' dynamic materials, the textures it points segments at,
    /// and the site matrices (posed again only when `pose`, or when there are any).
    pub fn set_room_values(&mut self, s: &oot_game::play_scene::SceneState, pose: bool) {
        let device = self.rs.device.clone();
        let queue = self.rs.queue.clone();
        let textures = s.segment_textures != self.room_textures;
        for m in &mut self.rooms {
            let k = m.xlu as usize;
            if m.model.has_dynamic_materials() {
                m.model.set_draw_values(&queue, s.segments.as_ref().map(|v| &v[k]), &[], None, false);
            }
            if textures {
                self.game.set_images(&device, &queue, &mut m.model, None, &s.segment_textures[k]);
            }
            if pose || !m.sites.is_empty() {
                // as `submit_rooms` does: the OPA list's sites times the draw config's matrix
                let sm = if m.xlu { None } else { s.draw.segment_matrix }.unwrap_or(Mat4::IDENTITY);
                let bones: Vec<Mat4> = m.sites.iter().map(|b| *b * sm).collect();
                m.model.pose(&bones, GAME_TO_EDITOR);
            }
        }
        if textures {
            self.room_textures = s.segment_textures.clone();
        }
    }

    /// A capture's thumbnail, drawn by the game's renderer from the front and a little to the
    /// side (as the props' are), the first time it's asked for (a few per frame: `None` until
    /// then).
    pub fn actor_thumb(&mut self, generation: u64, f: &crate::captures::Found) -> Option<egui::TextureId> {
        self.check_generation(generation);
        let key = f.key();
        if let Some(id) = self.thumbs.get(&key) {
            return Some(*id);
        }
        if self.thumb_budget == 0 {
            return None;
        }
        self.thumb_budget -= 1;
        let device = self.rs.device.clone();
        let queue = self.rs.queue.clone();
        let target = self.thumb_target.get_or_insert_with(|| eng_render::Target::new(&device, THUMB, THUMB));
        let c = f.capture();
        let mut model = self.thumb_game.upload(&device, &queue, &c.mesh);
        model.pose(&[], Mat4::IDENTITY);
        let cam = eng_render::Camera::framing(Vec3::from(c.lo), Vec3::from(c.hi), 0.6, 0.35, 30f32.to_radians());
        let mut enc = device.create_command_encoder(&Default::default());
        self.thumb_game.render(&device, &queue, &mut enc, target, &[&model], &cam, &self.capture_light, &[], &[], THUMB_BG);
        let size = wgpu::Extent3d { width: THUMB, height: THUMB, depth_or_array_layers: 1 };
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("actor thumbnail"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: COLOR,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        enc.copy_texture_to_texture(target.resolve.as_image_copy(), tex.as_image_copy(), size);
        queue.submit([enc.finish()]);
        let id = self.rs.renderer.write().register_native_texture(&device, &tex.create_view(&Default::default()), wgpu::FilterMode::Linear);
        self.thumbs.insert(key, id);
        Some(id)
    }

    /// A pipeline per alpha kind, culling and decal (drawn on the surface it lies on: pulled
    /// towards the eye, as the N64's decal depth mode lets it win ties).
    fn pipeline(&mut self, kind: Kind, cull: bool, decal: bool) {
        if self.pipelines.contains_key(&(kind, cull, decal)) {
            return;
        }
        let fs = match kind {
            Kind::Opaque => "fs_opaque",
            Kind::Cutout => "fs_cutout",
            Kind::Blend => "fs_blend",
        };
        let p = self.rs.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs),
            layout: Some(&self.layout),
            vertex: wgpu::VertexState {
                module: &self.shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Unorm8x4],
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: if cull { Some(wgpu::Face::Back) } else { None },
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(kind != Kind::Blend),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: if decal { wgpu::DepthBiasState { constant: -8, slope_scale: -2.0, clamp: 0.0 } } else { Default::default() },
            }),
            multisample: wgpu::MultisampleState { count: SAMPLES, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &self.shader,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR,
                    blend: (kind == Kind::Blend).then_some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        self.pipelines.insert((kind, cull, decal), p);
    }

    /// Uploads a built level: one batch per material, and one per material the ceilings and the
    /// roofs use.
    pub fn set_level(&mut self, lvl: &Level, mats: &[Mat], lib: Option<&Library>) {
        let mut verts: Vec<Vec<Vertex>> = vec![vec![]; 3 * mats.len()];
        for o in lvl.mesh.objects.iter().filter(|o| !o.collision_only) {
            let k = match o.name.as_str() {
                "ceilings" => 1,
                "roofs" => 2,
                _ => 0,
            };
            for (t, tri) in o.tris.iter().enumerate() {
                let m = o.mat[t];
                let slot = m + k * mats.len();
                let alpha = if mats[m].info.alpha == "blend" { (mats[m].info.opacity * 255.0) as u8 } else { 255 };
                for c in 0..3 {
                    let v = o.verts[tri[c]];
                    let col = o.colors.get(tri[c]).copied().unwrap_or([255, 255, 255]);
                    let uv = mats[m].info.uv(o.uvs[t][c]);
                    // a blend material's alpha is how much of its second texture shows
                    let a = match (&mats[m].overlay, o.blend.get(tri[c])) {
                        (Some(_), Some(w)) => (w * 255.0).round().clamp(0.0, 255.0) as u8,
                        (Some(_), None) => 0,
                        _ => alpha,
                    };
                    verts[slot].push(Vertex {
                        pos: [v[0] as f32, v[1] as f32, v[2] as f32],
                        uv: [uv[0] as f32, 1.0 - uv[1] as f32],
                        color: [col[0], col[1], col[2], a],
                    });
                }
            }
        }
        let device = self.rs.device.clone();
        let queue = self.rs.queue.clone();
        self.batches.clear();
        for (slot, vs) in verts.into_iter().enumerate() {
            if vs.is_empty() {
                continue;
            }
            let (m, k) = (slot % mats.len(), slot / mats.len());
            let (ceiling, cover) = (k == 1, k > 0);
            let info = &mats[m].info;
            let name = &mats[m].name;
            for n in std::iter::once(name).chain(mats[m].overlay.as_ref()) {
                if !self.textures.contains_key(n) {
                    if let Some((w, h, px)) = lib.and_then(|l| l.rgba(n)) {
                        if let Some(img) = image::RgbaImage::from_raw(w, h, px) {
                            let v = upload_texture(&device, &queue, &img);
                            self.textures.insert(n.clone(), v);
                        }
                    }
                }
            }
            let view = self.textures.get(name).unwrap_or(&self.white);
            let view2 = mats[m].overlay.as_ref().and_then(|o| self.textures.get(o)).unwrap_or(view);
            let wrap = |w: &str| match w {
                "clamp" => wgpu::AddressMode::ClampToEdge,
                "mirror" => wgpu::AddressMode::MirrorRepeat,
                _ => wgpu::AddressMode::Repeat,
            };
            let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("material"),
                address_mode_u: wrap(&info.wrap_u),
                address_mode_v: wrap(&info.wrap_v),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            });
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("material"),
                layout: &self.tex_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(view2) },
                ],
            });
            let vbuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("material verts"),
                contents: bytemuck::cast_slice(&vs),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let kind = match info.alpha.as_str() {
                "cutout" => Kind::Cutout,
                "blend" => Kind::Blend,
                _ => Kind::Opaque,
            };
            let cull = info.cull != "none" || ceiling;
            self.pipeline(kind, cull, info.decal);
            self.batches.push(Batch { vbuf, count: vs.len() as u32, bind, kind, cull, decal: info.decal, cover });
        }
        // opaque, then cutouts, then blended (water) last
        self.batches.sort_by_key(|b| b.kind as u8);
    }

    /// Renders the view at `w` x `h` pixels and returns its egui texture.
    pub fn render(&mut self, w: u32, h: u32) -> egui::TextureId {
        let (w, h) = (w.max(1), h.max(1));
        self.aspect = w as f32 / h as f32;
        let device = self.rs.device.clone();
        if self.target.as_ref().is_none_or(|(t, _)| t.size != (w, h)) {
            let t = make_target(&device, w, h);
            let mut er = self.rs.renderer.write();
            let id = match self.target.take() {
                Some((_, id)) => {
                    er.update_egui_texture_from_wgpu_texture(&device, &t.resolve, wgpu::FilterMode::Linear, id);
                    id
                }
                None => er.register_native_texture(&device, &t.resolve, wgpu::FilterMode::Linear),
            };
            self.target = Some((t, id));
        }
        let eye = self.cam.eye();
        // the game's fog, into its colour (the sandbox clears to it too), or the editor's haze into the sky
        let (sky, game) = match self.fog.as_ref().filter(|_| self.game_fog) {
            Some(f) => {
                let (m, o) = fog_factor(f.near, 1000);
                (f.color.map(|c| c as f64 / 255.0), [m, o, f.far as f32, (self.cam.dist - GAME_EYE).max(0.0)])
            }
            None => (self.background.unwrap_or(SKY), [0.0; 4]),
        };
        let g = Globals {
            view_proj: self.cam.view_proj(w as f32 / h as f32).to_cols_array_2d(),
            // w: the height over which nothing is drawn (`cut`)
            eye: [eye.x, eye.y, eye.z, self.cut.filter(|_| !self.show_above).map_or(1e30, |c| c + 1.0)],
            fog: [self.cam.dist * 1.6 + 2000.0, self.cam.dist * 5.0 + 9000.0, 0.0, 0.0],
            sky: [sky[0] as f32, sky[1] as f32, sky[2] as f32, 1.0],
            game,
        };
        self.rs.queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&g));
        // the game's meshes are cut where the level is
        self.game.set_clip(self.cut.filter(|_| !self.show_above).map(|c| (Vec3::Z, c + 1.0)));
        if !self.actor_order.is_empty() || !self.rooms.is_empty() {
            // the game's lights turned into the editor's axes; its fog as the level's (measured from
            // the same spot in front of the orbit target)
            let l = &self.capture_light;
            let to = |v: Vec3| GAME_TO_EDITOR.transform_vector3(v);
            let fog = self.fog.as_ref().filter(|_| self.game_fog).map(|f| {
                let (m, o) = fog_factor(f.near, 1000);
                eng_render::Fog { color: Vec3::new(f.color[0] as f32, f.color[1] as f32, f.color[2] as f32) / 255.0, multiplier: m, offset: o, near: 10.0, far: f.far as f32 }
            });
            let mut light = eng_render::Lighting { dir: to(l.dir), color: l.color, dir2: to(l.dir2), color2: l.color2, ambient: l.ambient, fog };
            // a dungeon's rooms in its own lights (the actors share them: one set of globals)
            if !self.rooms.is_empty() {
                let r = &self.room_light;
                light = eng_render::Lighting { dir: r.dir, color: r.color, dir2: r.dir2, color2: r.color2, ambient: r.ambient, fog: None };
            }
            let view = glam::camera::rh::view::look_at_mat4(eye, self.cam.target, Vec3::Z);
            let fog_view = Mat4::from_translation(Vec3::new(0.0, 0.0, game[3])) * view;
            self.game.set_view(&self.rs.queue, self.cam.view_proj(w as f32 / h as f32), fog_view, &light);
        }
        let (t, id) = self.target.as_ref().unwrap();
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("level"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.msaa,
                    depth_slice: None,
                    resolve_target: Some(&t.resolve),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: sky[0], g: sky[1], b: sky[2], a: 1.0 }),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.globals_bg, &[]);
            for b in self.batches.iter().filter(|b| !(b.cover && self.hide_covers)) {
                pass.set_pipeline(&self.pipelines[&(b.kind, b.cull, b.decal)]);
                pass.set_bind_group(1, &b.bind, &[]);
                pass.set_vertex_buffer(0, b.vbuf.slice(..));
                pass.draw(0..b.count, 0..1);
            }
            // the overlays: opaque before the game's meshes, blended (over them) after
            let overlay = |pass: &mut wgpu::RenderPass<'_>, blend: bool| {
                if self.overlays.iter().all(|o| o.is_empty()) {
                    return;
                }
                pass.set_bind_group(0, &self.globals_bg, &[]);
                pass.set_bind_group(1, &self.white_bind, &[]);
                pass.set_pipeline(&self.pipelines[&if blend { (Kind::Blend, true, true) } else { (Kind::Opaque, true, false) }]);
                for (k, batches) in self.overlays.iter().enumerate() {
                    if !self.show_overlay[k] {
                        continue;
                    }
                    for b in batches.iter().filter(|b| b.blend == blend && b.room.is_none_or(|r| self.rooms_shown.get(r).copied().unwrap_or(false))) {
                        pass.set_vertex_buffer(0, b.vbuf.slice(..));
                        pass.draw(0..b.count, 0..1);
                    }
                }
            };
            overlay(&mut pass, false);
            // the rooms' OPA lists, the actors, then the rooms' XLU lists, as the game draws them
            let (rooms, rooms_shown, draw_rooms) = (&self.rooms, &self.rooms_shown, self.draw_rooms);
            let shown = |xlu: bool| rooms.iter().filter(move |m| draw_rooms && m.xlu == xlu && rooms_shown.get(m.room).copied().unwrap_or(false)).map(|m| &m.model);
            let mut models: Vec<&eng_render::GpuModel> = shown(false).collect();
            models.extend(self.actor_order.iter().filter_map(|(k, n)| self.actor_models.get(k).and_then(|l| l.get(*n)).map(|m| &m.0)));
            models.extend(shown(true));
            if !models.is_empty() {
                self.game.draw_models(&self.rs.queue, &mut pass, &models);
            }
            overlay(&mut pass, true);
        }
        self.rs.queue.submit([enc.finish()]);
        *id
    }
}

/// The last rendered view's pixels, tightly packed RGBA: for the headless tests.
#[cfg(test)]
impl View3d {
    pub fn read_rgba(&self) -> (u32, u32, Vec<u8>) {
        let (t, _) = self.target.as_ref().expect("rendered");
        let (w, h) = t.size;
        let (device, queue) = (&self.rs.device, &self.rs.queue);
        let row = (w * 4).div_ceil(256) * 256;
        let buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some("readback"), size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut enc = device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            t.resolve_tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        queue.submit([enc.finish()]);
        let slice = buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = slice.get_mapped_range().unwrap();
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let s = (y * row) as usize;
            out.extend_from_slice(&data[s..s + (w * 4) as usize]);
        }
        (w, h, out)
    }
}

fn make_target(device: &wgpu::Device, w: u32, h: u32) -> Target {
    let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let tex = |label, format, samples, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let mk = |label, format, samples, usage| tex(label, format, samples, usage).create_view(&Default::default());
    let resolve_tex = tex("resolve", COLOR, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC);
    Target {
        size: (w, h),
        msaa: mk("msaa", COLOR, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT),
        depth: mk("depth", DEPTH, SAMPLES, wgpu::TextureUsages::RENDER_ATTACHMENT),
        resolve: resolve_tex.create_view(&Default::default()),
        resolve_tex,
    }
}

/// A texture with its mip chain (box-filtered on the CPU), so distant ground doesn't shimmer.
fn upload_texture(device: &wgpu::Device, queue: &wgpu::Queue, img: &image::RgbaImage) -> wgpu::TextureView {
    let (w, h) = img.dimensions();
    let levels = 32 - w.max(h).max(1).leading_zeros();
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("material"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: COLOR,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut cur = img.clone();
    for level in 0..levels {
        let (lw, lh) = cur.dimensions();
        queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: level, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            cur.as_raw(),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(lw * 4), rows_per_image: Some(lh) },
            wgpu::Extent3d { width: lw, height: lh, depth_or_array_layers: 1 },
        );
        if level + 1 < levels {
            cur = image::imageops::resize(&cur, (lw / 2).max(1), (lh / 2).max(1), image::imageops::FilterType::Triangle);
        }
    }
    tex.create_view(&Default::default())
}
