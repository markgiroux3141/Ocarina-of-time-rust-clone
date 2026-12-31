//! Drawing a play state, as the port's client does (`oot::draw_frame`).

use eng_gfx::{DrawList, DrawLists, MeshKey};
use eng_render::{Camera, Lighting, LineVertex, MeshCache, MeshSource, Renderer, Target};
use kit_world::play::{PlayState, RenderFrame, ViewInfo};
use kit_world::play_scene::{GameAssets, SceneState};

use crate::{meshes, rooms};

/// `z_camera.c`'s eye, at and fov (`View_SetPerspective`), with the place's far plane.
fn camera_of(f: &RenderFrame, scene: Option<&SceneState>) -> Camera {
    let d = f.view.eye - f.view.at;
    let distance = d.length().max(0.01);
    Camera {
        target: f.view.at,
        yaw: d.x.atan2(d.z),
        pitch: (d.y / distance).clamp(-1.0, 1.0).asin(),
        distance,
        fov_y: f.view.fov.to_radians(),
        clip: Some((rooms::Z_NEAR, scene.map_or(12800.0, rooms::fog_far))),
        up: f.view.up,
    }
}

/// The meshes frames have drawn so far.
pub struct SceneGfx {
    cache: MeshCache,
    link: meshes::LinkGfx,
    wire: Vec<LineVertex>,
    /// The play state's scene change count the wireframe is for.
    wire_for: u32,
    /// How many things there were when their meshes were last made ready.
    things: usize,
}

impl SceneGfx {
    pub fn new(pack: &kit_world::pack::GamePack) -> anyhow::Result<SceneGfx> {
        Ok(SceneGfx { cache: MeshCache::new(), link: meshes::LinkGfx::load(pack)?, wire: Vec::new(), wire_for: u32::MAX, things: 0 })
    }

    /// What the kit's own things draw: anything but a place's rooms.
    pub fn mesh(&self, assets: &GameAssets, key: &MeshKey) -> Option<DrawList> {
        Meshes { link: &self.link, assets: Some(assets), scene: None }.mesh(key)
    }

    /// Forgets the meshes: a place's shape has changed.
    pub fn forget(&mut self) {
        self.cache = MeshCache::new();
        self.wire_for = u32::MAX;
        self.things = 0;
    }
}

/// Resolves mesh keys: Link with his face, the loaded rooms, the built-in boxes, the pack.
struct Meshes<'a> {
    link: &'a meshes::LinkGfx,
    assets: Option<&'a GameAssets>,
    scene: Option<&'a SceneState>,
}

impl MeshSource for Meshes<'_> {
    fn mesh(&mut self, key: &MeshKey) -> Option<DrawList> {
        let n = key.name.as_str();
        if n.starts_with("player/") {
            let t = |seg: u8| key.segment_textures.iter().find(|x| x.0 == seg).map(|x| x.1 as usize).unwrap_or(0);
            return self.link.mesh(n, t(8), t(9));
        }
        if let Some(rest) = n.strip_prefix("room/") {
            return rooms::entry_mesh(self.scene?, rest).or_else(|| rooms::background_mesh(self.scene?, rest));
        }
        match n {
            kit_world::play::builtin::TARGET_BOX => Some(meshes::target_draw_list()),
            kit_world::play::builtin::PLACEHOLDER => Some(meshes::placeholder_draw_list()),
            _ => self.assets?.pack.assets.try_get::<DrawList>(n).ok().flatten(),
        }
    }
}

/// Draws one frame: `Play_Draw`'s OPA buffer (the sky, the sun and the moon and the skybox
/// filters, the rooms, then actors and their shadows), then its XLU buffer (rooms, then actors'
/// translucent parts, then the lens flare). The frame
/// starts black (`Gfx_SetupFrame(gfxCtx, 0, 0, 0)`).
///
/// Returns the depths read at the frame's `depth_probes` once it's drawn (for
/// `PlayState::environment_graph_callback`).
#[allow(clippy::too_many_arguments)]
pub fn draw_frame(r: &mut Renderer, device: &wgpu::Device, queue: &wgpu::Queue, target: &Target, gfx: &mut SceneGfx, play: &PlayState, frame: &RenderFrame, show_wire: bool) -> Option<Vec<f32>> {
    let cam = camera_of(frame, play.scene.as_ref());
    if gfx.wire_for != play.scene_changes {
        gfx.wire = meshes::collision_lines(&play.col.header, 0.5);
        gfx.wire_for = play.scene_changes;
    }
    let lines = if show_wire { gfx.wire.clone() } else { Vec::new() };
    let mut lists = DrawLists::default();
    let mut light = Lighting::default();
    // Room_Draw, with the draw config's segment values for this frame.
    if let Some(s) = &play.scene {
        light = rooms::lighting(play, s);
        rooms::submit_sky(play, cam.eye(), &mut lists);
        // Environment_DrawSunAndMoon, _DrawSkyboxFilters, the lightning's flash.
        play.draw_environment(&ViewInfo::new(cam.eye(), cam.view()), &mut lists);
        rooms::submit_rooms(play, s, cam.view(), &mut lists);
        rooms::submit_room_skybox(play, s, cam.eye(), &mut lists);
    }
    // Actor_DrawAll.
    play.draw(frame, &ViewInfo::new(cam.eye(), cam.view()), &mut lists);
    let mut enc = device.create_command_encoder(&Default::default());
    let mut meshes = Meshes { link: &gfx.link, assets: play.assets.as_deref(), scene: play.scene.as_ref() };
    // While a place opens, not as one looks round in it: a creature takes some 12 ms.
    if std::mem::replace(&mut gfx.things, play.actors.total()) != play.actors.total() {
        for key in play.actors.all().into_iter().filter_map(|h| play.actors.get(h)).flat_map(|a| a.looks()) {
            gfx.cache.ready(r, device, queue, &mut meshes, &key);
        }
    }
    r.render_lists(device, queue, &mut enc, target, &lists, &mut gfx.cache, &mut meshes, &cam, &light, &lines, [0.0, 0.0, 0.0, 1.0]);
    queue.submit([enc.finish()]);
    r.read_depth_probes(device)
}
