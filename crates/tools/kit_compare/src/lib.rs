//! Runs the port and the kit on the same pad input in the same place, and finds the first update
//! where anything about Link, the camera, the save or the things around him differs.
//!
//! Both come from the same text (`side!`), one built on `oot_game` and `oot_actors`, the other on
//! `kit_world` and `kit_play`. What's compared is each value's `Debug` text, so a field added to
//! one side only shows up as a difference too.

pub mod pads;
pub mod shape;
pub mod things;

use std::fmt::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use eng_asset::MemSource;
use eng_gfx::DrawCmd;
use eng_input::pad::PadState;
use glam::Vec3;
use kit_project::{Age, DEFAULT_SPAWN, Facing, NewGame, Project, Spawn, TimeOfDay};
use oot_import::level::Level;

use things::{Flag, Pair};

/// How a run starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    pub child: bool,
    /// Every item, upgrade and song (the debug save), rather than the plain new save.
    pub all_items: bool,
    pub at: Option<(Vec3, i16)>,
    /// A dummy to target, this far in front.
    pub target: Option<f32>,
    /// What's on C-Left, C-Down and C-Right (`ITEM_*`), in place of the debug save's.
    pub items: Option<[u8; 3]>,
    /// The hour it starts at.
    pub hour: u16,
    /// 1 the bracelet, 2 the silver gauntlets, 3 the golden ones, in place of what the save has.
    pub strength: Option<u32>,
}

impl Start {
    fn time(&self) -> TimeOfDay {
        TimeOfDay::new(self.hour, 0).unwrap_or_default()
    }
}

/// How long both stand still before a run starts: the fade in and Link's walk in are over.
const SETTLE: usize = 40;

/// One part of the state after an update, by name.
pub type Part = (&'static str, String);

/// What something draws.
#[derive(Debug, PartialEq)]
pub struct Drawn {
    by: &'static str,
    opa: Vec<DrawCmd>,
    xlu: Vec<DrawCmd>,
}

/// The text hashed as it's written: most updates only need to know that nothing differs.
struct Hash(u64);

impl Write for Hash {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for b in s.as_bytes().chunks(8) {
            let mut w = [0u8; 8];
            w[..b.len()].copy_from_slice(b);
            self.0 = (self.0 ^ u64::from_le_bytes(w)).wrapping_mul(0x9FB2_1C65_1E98_DF25).rotate_left(29);
        }
        Ok(())
    }
}

macro_rules! side {
    ($name:ident, $game:ident, $actors:ident, $first_entrance:expr) => {
        pub mod $name {
            use super::*;
            use std::sync::Arc;
            use $actors::PlayExt;
            use $game::play::{PlayState, scripted_input};
            use $game::effect::{EFFECT_SS_HAHEN as HAHEN, EFFECT_SS_KAKERA as KAKERA};
            use $game::save::SaveContext;

            /// `Play_Init` with `save`, in the place it enters.
            pub fn begin(g: Arc<$game::play_scene::GameAssets>, mut save: SaveContext, start: Start) -> Result<PlayState> {
                let (data, rules) = (Arc::new(g.pack.game_data()?), Arc::new(g.pack.player_rules()?));
                for (i, item) in start.items.into_iter().flatten().enumerate() {
                    save.equip_item_on_c(i, item);
                }
                if let Some(s) = start.strength {
                    save.inventory_change_upgrade($game::item::UPG_STRENGTH, s);
                }
                let audio = $game::audio::GameAudio::boot(g.audio.clone(), g.audio_tables.clone());
                let mut w = PlayState::play_init_with(g, data, rules, save, audio)?;
                for _ in 0..SETTLE {
                    step(&mut w, PadState::default(), PadState::default());
                }
                if let Some((pos, yaw)) = start.at {
                    w.place_player(pos, yaw);
                }
                if let Some(d) = start.target {
                    let a = &w.player().actor;
                    let r = eng_math::binang_to_rad(a.shape_rot.y);
                    let pos = a.world_pos + Vec3::new(r.sin(), 0.0, r.cos()) * d;
                    w.spawn_target(pos);
                }
                Ok(w)
            }

            pub fn step(w: &mut PlayState, prev: PadState, cur: PadState) {
                w.tick_with(scripted_input(prev, cur));
            }

            /// Each part of the state, handed to `f` by name. The two number the place and its
            /// entrance differently: here it's place 0, entered by entrance 0.
            pub fn visit(w: &PlayState, f: &mut dyn FnMut(&'static str, std::fmt::Arguments)) {
                let first: u16 = $first_entrance(w);
                let entrance = |e: u16| if (first..first + 4).contains(&e) { e - first } else { e };
                let mut save = w.save.clone();
                save.entrance_index = entrance(save.entrance_index);
                for r in &mut save.respawn {
                    r.entrance_index = entrance(r.entrance_index);
                }
                if let Some(s) = save.scene_flags.get_mut(w.scene_id as usize) {
                    *s = Default::default();
                }
                if save.saved_scene_id as i32 == w.scene_id as i32 {
                    save.saved_scene_id = 0;
                    // (It's a sum of all the rest.)
                    save.checksum = 0;
                }
                let mut transition = w.transition;
                transition.next_entrance_index = entrance(transition.next_entrance_index);
                let mut camera = w.game_camera.clone();
                camera.scene_id = 0;
                let mut subs = w.sub_cameras.clone();
                for c in subs.iter_mut().flatten() {
                    c.scene_id = 0;
                }
                let mut hud = w.interface_ctx.clone();
                hud.scene_id = 0;
                if let Some(p) = w.player.and_then(|h| w.actors.downcast::<$actors::player::Player>(h)) {
                    f("Link's action", format_args!("{:?}", p.action));
                    f("Link's position", format_args!("{:?}", p.actor.world_pos));
                    f("Link", format_args!("{p:?}"));
                }
                f("the camera", format_args!("{camera:?}"));
                f("the sub cameras", format_args!("{} {subs:?}", w.active_cam_id));
                f("the view", format_args!("{:?}", w.view));
                f("targeting", format_args!("{:?}", w.target_ctx));
                f("which things there are", format_args!("{:?}", w.actors.all().iter().filter_map(|&h| Some(w.actors.get(h)?.name())).collect::<Vec<_>>()));
                for h in w.actors.all() {
                    if let Some(a) = w.actors.get(h) {
                        f("a thing", format_args!("{} {:?}", a.name(), a.base()));
                    }
                }
                f("random numbers", format_args!("{:?}", w.rand));
                f("the transition", format_args!("{transition:?}"));
                f("the letterbox", format_args!("{:?}", w.letterbox));
                f("the HUD", format_args!("{hud:?}"));
                f("the message box", format_args!("{:?}", w.msg_ctx));
                f("the pause menu", format_args!("{:?}", w.pause_ctx));
                f("the environment", format_args!("{:?}", w.env_ctx));
                f("the save", format_args!("{save:?}"));
                f("the place's flags", format_args!("{:?}", w.flags));
                f("quakes and rumble", format_args!("{:?} {:?}", w.quake, w.rumble));
                // (Which slot of the loaded files a piece's is in: the kit loads only what's needed.)
                let mut effects = w.effect_ss.clone();
                for e in &mut effects.table {
                    match e.ty {
                        HAHEN => e.regs[5] = 0,
                        KAKERA => e.regs[11] = 0,
                        _ => {}
                    }
                }
                f("effects", format_args!("{effects:?}"));
            }

            pub fn parts(w: &PlayState) -> Vec<Part> {
                let mut v = Vec::new();
                visit(w, &mut |n, a| v.push((n, a.to_string())));
                v
            }

            /// What each thing draws, by name, then all there is with its shadows and lights.
            pub fn drawn(w: &PlayState) -> Vec<Drawn> {
                let frame = w.current_frame();
                let v = frame.view;
                let view = $game::play::ViewInfo::new(v.eye, glam::camera::rh::view::look_at_mat4(v.eye, v.at, v.up));
                let mut all = vec![];
                for (h, rs) in frame.actors.iter().chain(&frame.lens_actors) {
                    if let Some(a) = w.actors.get(*h).filter(|a| !a.base().killed) {
                        let mut out = Default::default();
                        a.draw(rs, w, &view, &mut out);
                        all.push(Drawn { by: a.name(), opa: out.opa, xlu: out.xlu });
                    }
                }
                let mut out = Default::default();
                w.draw(&frame, &view, &mut out);
                all.push(Drawn { by: "everything", opa: out.opa, xlu: out.xlu });
                all
            }

            pub fn hash(w: &PlayState) -> u64 {
                let mut h = Hash(1);
                visit(w, &mut |n, a| {
                    let _ = h.write_str(n);
                    let _ = h.write_fmt(a);
                });
                h.0
            }
        }
    };
}

side!(port, oot_game, oot_actors, |w: &PlayState| w.assets.as_ref().map_or(0, |a| a.scenes.entrances.len() as u16 - 4));
// (There's only one way in that's used, among those the place has.)
side!(kit, kit_world, kit_play, |w: &PlayState| w.save.entrance_index);

/// One level both sides can enter: the port as a custom level of its editor's, the kit as the only
/// place of a project.
pub struct Ground {
    pub level: Level,
    records: MemSource,
    project: Project,
    pairs: Vec<Pair>,
    /// The original's place it is, by its scene file.
    original: Option<String>,
    /// Things by name, parts, and lists and places of every thing's (`.shape_feet_pos`), left out: what they do differs on purpose.
    pub but: Vec<&'static str>,
    pub story: Story,
    /// The update Epona's Song has been played at. (There's no sound here to play it by.)
    pub epona: Option<usize>,
    /// What's done to both before an update, to get to something without playing up to it.
    pub then: Vec<(usize, Both)>,
}

/// The same done to the port and to the kit.
#[derive(Clone, Copy)]
pub struct Both {
    pub port: fn(&mut oot_game::play::PlayState),
    pub kit: fn(&mut kit_world::play::PlayState),
}

/// How far the story has got as Link comes, both sides alike.
#[derive(Debug, Clone, Copy, Default)]
pub struct Story {
    /// The stones, medallions and songs he has (`QUEST_*`).
    pub has: &'static [u32],
    /// He's been given Zelda's letter, which the port knows by its flag.
    pub letter: bool,
    /// What else he has (`ITEM_*`).
    pub items: &'static [u8],
    /// What he wears (`equips.equipment`'s bits).
    pub wears: u16,
    /// Those he has, if not the save's.
    pub rupees: Option<i16>,
    /// `health`, if he's hurt.
    pub health: Option<i16>,
    /// What the port remembers by its flags (`EVENTCHKINF_*`, `INFTABLE_*`), and the kit by its facts.
    pub events: &'static [u16],
    pub inf: &'static [u16],
    pub facts: &'static [&'static str],
    /// The room he comes to has been cleared, in the port.
    pub cleared: bool,
}

impl Story {
    pub const NEW: Story = Story { has: &[], letter: false, items: &[], wears: 0, rupees: None, health: None, events: &[], inf: &[], facts: &[], cleared: false };
}

/// The project's one place.
const PLACE: &str = "ground";
/// `SLOT_TRADE_CHILD`.
const LETTERS_SLOT: usize = 23;

impl Drop for Ground {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.project.folder);
    }
}

fn temp_folder(what: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    std::env::temp_dir().join(format!("kit_compare_{what}_{}_{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)))
}

/// A level as the builder exports one, a square of flat ground, in `dir`.
fn floor(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir.join("textures"))?;
    image::RgbaImage::from_pixel(2, 2, image::Rgba([120, 160, 90, 255])).save(dir.join("textures/g.png"))?;
    let j = serde_json::json!({
        "name": "course",
        "materials": [{"name": "ground", "file": "textures/g.png", "wrap_u": "repeat", "wrap_v": "repeat", "alpha": "opaque", "opacity": 1.0, "cull": "back"}],
        "surfaces": ["ground"],
        "objects": [{"name": "ground", "verts": [-1000, -1000, 0, 1000, -1000, 0, 1000, 1000, 0, -1000, 1000, 0], "tris": [0, 1, 2, 0, 2, 3],
            "uvs": [0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1], "colors": [], "material": [0, 0], "surface": [0, 0]}],
    });
    std::fs::write(dir.join("level.json"), j.to_string())?;
    Ok(())
}

impl Ground {
    /// A level the builder exported. What's placed in it is left out of both: the original's actors
    /// aren't the kit's things.
    pub fn exported(pack: &Path, folder: &Path) -> Result<Ground> {
        Ground::new(pack, folder, vec![], |_| Ok(()))
    }

    /// A square of flat ground 2000 across with `pairs` on it. A door among them is, in the port,
    /// one between its room and itself, as a door that leads nowhere else is there.
    pub fn things(pack: &Path, pairs: Vec<Pair>) -> Result<Ground> {
        let dir = temp_folder("things");
        floor(&dir)?;
        let g = Ground::new(pack, &dir, pairs, |level| {
            level.spawn = (Vec3::new(0.0, 0.0, 300.0), i16::MIN);
            Ok(())
        });
        std::fs::remove_dir_all(&dir)?;
        g
    }

    /// The test course (`oot_game::course`: ramps, stairs, ledges, a pit, a pool): a floor's
    /// drawing with the course's collision.
    pub fn course(pack: &Path) -> Result<Ground> {
        let dir = temp_folder("course");
        floor(&dir)?;
        let g = Ground::new(pack, &dir, vec![], |level| {
            let c = oot_game::course::build();
            level.collision = c.collision;
            level.spawn = (c.spawn, c.spawn_yaw);
            Ok(())
        });
        std::fs::remove_dir_all(&dir)?;
        g
    }

    fn new(pack: &Path, folder: &Path, pairs: Vec<Pair>, change: impl FnOnce(&mut Level) -> Result<()>) -> Result<Ground> {
        let mut level = oot_import::level::load(folder)?;
        level.actors.clear();
        level.texts.clear();
        change(&mut level)?;
        let links: Vec<_> = pairs.iter().filter(|p| p.is_link()).map(Pair::transition).collect();
        level.actors = pairs.iter().filter(|p| !p.is_link()).flat_map(Pair::level_actors).collect();
        level.texts = pairs.iter().filter_map(Pair::level_text).collect();
        let mut p = oot_game::pack::GamePack::open(pack)?;
        let records = MemSource::new(p.header().clone());
        oot_import::level::write_scene(&level, &p, &records, level.spawn, &things::needs)?;
        if !links.is_empty() || pairs.iter().any(|p| !p.path.is_empty()) {
            p.assets.layer(Box::new(records.clone()));
            let mut s = p.scene(oot_import::level::SCENE_FILE)?;
            for l in &mut s.layers {
                l.transition_actors = links.clone();
                l.paths = pairs.iter().filter(|p| !p.path.is_empty()).map(|p| oot_game::scene::Path { points: p.path.iter().map(|c| c.map(|c| c as i16)).collect() }).collect();
            }
            records.put(&oot_game::pack::keys::scene(oot_import::level::SCENE_FILE), &s)?;
        }
        let mut project = Project::create(&temp_folder("project"), "Comparison", PLACE, folder)?;
        let (at, angle) = level.spawn;
        if let Some(p) = project.places.get_mut(PLACE) {
            p.spawns.insert(DEFAULT_SPAWN.into(), Spawn { at: at.to_array(), facing: Facing::from_game_angle(angle), ..Default::default() });
            p.things = pairs.iter().map(Pair::thing).collect();
            p.paths = pairs.iter().filter(|p| !p.path.is_empty()).map(|p| (p.id.into(), p.path.clone())).collect();
        }
        Ok(Ground { level, records, project, pairs, original: None, but: vec![], story: Story::default(), epona: None, then: vec![] })
    }

    /// The original's place `name` with nothing in it but the actors `kit_convert` makes things of,
    /// at the time of `layer` (`SCENE_LAYER_*`): the port in its own scene, the kit in the place
    /// converted. Link stands at `at`, in `room`. With pairs between two rooms, the pairs
    /// are all there is, the others in Link's.
    pub fn original(pack: &Path, name: &str, layer: usize, at: (Vec3, i16), room: u8, pairs: Vec<Pair>) -> Result<Ground> {
        Ground::original_but(pack, name, layer, at, room, pairs, None)
    }

    /// The same without the actor of these params, which is the thing of this name, for the ways it's
    /// known to differ in.
    pub fn original_but(pack: &Path, name: &str, layer: usize, at: (Vec3, i16), room: u8, pairs: Vec<Pair>, but: Option<(i16, &str)>) -> Result<Ground> {
        use oot_game::pack::{GamePack, keys};
        let p = GamePack::open(pack)?;
        let converted = kit_convert::place(&kit_world::pack::GamePack::open(pack)?, name)?;
        let table = p.scene_table()?;
        let entry = table.scenes.iter().find(|s| s.file.strip_suffix("_scene") == Some(name)).with_context(|| format!("no scene {name}"))?;
        let records = MemSource::new(p.header().clone());
        let mut s = p.scene(&entry.file)?;
        let links: Vec<_> = pairs.iter().filter(|p| p.rooms.is_some()).collect();
        let kept: Vec<i16> = pairs.iter().filter(|p| p.rooms.is_none()).filter_map(|p| oot_actors::PROFILES.iter().find(|x| x.name == p.actor)).map(|x| x.id).collect();
        let l = &mut s.layers[layer];
        for r in &l.rooms {
            let mut data = p.room(r)?;
            data.actors.retain(|a| links.is_empty() && kept.contains(&a.id) && but.is_none_or(|b| b.0 != a.params));
            // Queen Gohma hangs 23 from the middle until she's met; the kit's is put in it.
            for a in data.actors.iter_mut().filter(|a| a.id == oot_actors::boss_goma::PROFILE.id) {
                if let Some(t) = converted.place.things.iter().find(|t| t.prefab == "bosses/gohma") {
                    a.pos = t.at.map(|c| c as i16);
                }
            }
            // First, so that they stay from room to room.
            for o in links.iter().flat_map(|p| things::needs(p.actor, p.params, [0, p.yaw, p.rot_z])).filter_map(|n| table.object_id(n)) {
                data.objects.retain(|x| *x != o);
                data.objects.insert(0, o);
            }
            if !links.is_empty() && *r == l.rooms[room as usize] {
                data.actors.extend(pairs.iter().filter(|p| p.rooms.is_none()).map(Pair::entry));
            }
            records.put(r, &data)?;
        }
        let pos = at.0.to_array().map(|c| c as i16);
        l.spawns = vec![oot_game::scene::ActorEntry { id: 0, pos, rot: [0, at.1, 0], params: 0x0DFF }];
        l.entrances = vec![oot_game::scene::Spawn { spawn: 0, room }];
        l.transition_actors = links.iter().map(|p| p.transition()).collect();
        l.cutscene = None;
        records.put(&keys::scene(&entry.file), &s)?;
        // Nor does its ground lead anywhere.
        let mut ground = p.collision(&keys::scene_collision(&entry.file, 0))?;
        ground.surface_types.iter_mut().for_each(|t| t.data[0] &= !(0x1F << 8));
        (0..4).try_for_each(|l| records.put(&keys::scene_collision(&entry.file, l), &ground))?;

        // A level to make the project with; the place isn't it.
        let dir = temp_folder("original");
        floor(&dir)?;
        let mut project = Project::create(&temp_folder("project"), "Comparison", "nowhere", &dir)?;
        project.places.clear();
        project.add_ready(PLACE, converted.place, converted.conversations, converted.facts)?;
        let mut level = oot_import::level::load(&dir)?;
        level.collision = ground;
        std::fs::remove_dir_all(&dir)?;
        if let Some(p) = project.places.get_mut(PLACE) {
            if !links.is_empty() {
                p.things = pairs.iter().map(Pair::thing).collect();
                p.things.iter_mut().filter(|t| t.rooms.is_empty()).for_each(|t| t.rooms = vec![room]);
            } else {
                p.things.retain(|t| pairs.iter().any(|p| p.prefab == t.prefab) && but.is_none_or(|b| b.1 != t.id));
            }
            p.exits.clear();
            // The places its things go by stay, and what leads out leads back here.
            let named: Vec<String> = p.things.iter().filter_map(|t| Some(t.settings.get("meets_at")?.as_str()?.to_string())).collect();
            p.spawns.retain(|n, _| named.contains(n));
            p.spawns.insert(DEFAULT_SPAWN.into(), Spawn { at: at.0.to_array(), facing: Facing::from_game_angle(at.1), walks_in: false, room });
            p.things.iter_mut().filter_map(|t| t.settings.get_mut("leads_to")).for_each(|w| *w = PLACE.into());
        }
        project.info.start.place = PLACE.into();
        Ok(Ground { level, records, project, pairs, original: Some(entry.file.clone()), but: vec![], story: Story::default(), epona: None, then: vec![] })
    }

    fn port(&self, pack: &Path, start: Start) -> Result<oot_game::play::PlayState> {
        let mut p = oot_game::pack::GamePack::open(pack)?;
        p.assets.layer(Box::new(self.records.clone()));
        let mut g = oot_game::play_scene::GameAssets::load(p, oot_actors::overlays())?;
        let e = match &self.original {
            None => oot_import::level::add_scene(&mut g, &self.level)?.entrance,
            Some(file) => {
                let t = &mut g.scenes;
                let scene = t.by_file(file).context("no such scene")?.id;
                let e = t.entrances.len() as u16;
                let row = oot_game::scene::EntranceInfo {
                    name: String::new(),
                    scene,
                    spawn: 0,
                    continue_bgm: false,
                    title_card: false,
                    end_trans_type: oot_game::transition::TRANS_TYPE_FADE_BLACK,
                    start_trans_type: oot_game::transition::TRANS_TYPE_FADE_BLACK,
                };
                t.entrances.extend(std::iter::repeat_n(row, 4));
                e
            }
        };
        use oot_game::save::SaveContext;
        let time = start.time().game_clock();
        let mut save = if start.all_items { SaveContext::debug(e, !start.child, time) } else { SaveContext::new(e, !start.child, time) };
        let story = self.story;
        story.has.iter().for_each(|q| save.inventory.quest_items |= 1 << q);
        story.items.iter().for_each(|&i| {
            oot_game::item::item_give(&mut save, None, i);
        });
        story.events.iter().for_each(|&e| save.set_event_chk_inf(e));
        story.inf.iter().for_each(|&e| save.set_inf_table(e));
        save.equips.equipment |= story.wears;
        save.rupees = story.rupees.unwrap_or(save.rupees);
        save.health = story.health.unwrap_or(save.health);
        if story.letter {
            save.set_event_chk_inf(oot_game::save::EVENTCHKINF_OBTAINED_ZELDAS_LETTER);
            save.inventory.items[LETTERS_SLOT] = oot_game::item::ITEM_ZELDAS_LETTER;
        }
        save.file_num = 1;
        save.newf = *b"ZELDAZ";
        if self.original.is_some() {
            save.scene_flags.iter_mut().for_each(|f| *f = Default::default());
            if let Some(f) = g.scenes.by_file(self.original.as_deref().unwrap_or_default()).and_then(|s| save.scene_flags.get_mut(s.id as usize)).filter(|_| story.cleared) {
                f.clear = u32::MAX;
            }
        }
        port::begin(std::sync::Arc::new(g), save, start)
    }

    fn kit(&self, pack: &Path, start: Start) -> Result<kit_world::play::PlayState> {
        let mut project = self.project.clone();
        let (things, story): (Vec<&str>, Vec<&str>) = self.story.facts.iter().partition(|f| f.contains('.'));
        for f in &story {
            project.info.facts.get_mut(*f).with_context(|| format!("no fact {f}"))?.starts = 1;
        }
        let mut w = kit_world::places::World::load(kit_world::pack::GamePack::open(pack)?, kit_play::overlays(), &project)?;
        ensure!(w.problems.is_empty(), "the project: {}", w.problems[0]);
        for f in things {
            std::sync::Arc::get_mut(&mut w.assets).and_then(|a| a.facts.get_mut(f)).with_context(|| format!("no fact {f}"))?.starts = 1;
        }
        // The course's collision isn't its drawing's, nor the original's quite its own; an exported level's is the same read twice.
        if self.level.name == "course" || self.original.is_some() {
            w.records.put(&kit_world::pack::keys::scene_collision(self.original.as_ref().unwrap_or(&w.assets.scenes.scenes[0].file), 0), &self.level.collision)?;
        }
        let new_game = NewGame {
            place: PLACE.into(),
            spawn: DEFAULT_SPAWN.into(),
            link: if start.child { Age::Child } else { Age::Adult },
            time: start.time(),
            hearts: 3,
            has: vec![],
            all_items: start.all_items,
        };
        let mut save = w.new_game(&new_game)?;
        if start.all_items {
            // as the port's debug save has them
            save.inventory.dungeon_keys = [8; 19];
            save.inventory.dungeon_items = std::array::from_fn(|i| if i < 10 { 7 } else { 0 });
        }
        let story = self.story;
        story.has.iter().for_each(|q| save.inventory.quest_items |= 1 << q);
        story.items.iter().for_each(|&i| {
            kit_world::item::item_give(&mut save, None, i);
        });
        save.equips.equipment |= story.wears;
        save.rupees = story.rupees.unwrap_or(save.rupees);
        save.health = story.health.unwrap_or(save.health);
        if story.letter {
            save.inventory.items[LETTERS_SLOT] = kit_world::item::ITEM_ZELDAS_LETTER;
        }
        if self.original.is_some() {
            save.scene_flags.iter_mut().for_each(|f| *f = Default::default());
        }
        kit::begin(w.assets, save, start)
    }
}

/// Where the two came apart.
#[derive(Debug, Clone)]
pub struct Difference {
    pub update: usize,
    pub part: &'static str,
    pub port: String,
    pub kit: String,
}

impl std::fmt::Display for Difference {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        // Some of the text around the first byte that differs.
        let (a, b) = (self.port.as_bytes(), self.kit.as_bytes());
        let i = a.iter().zip(b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
        let cut = |s: &[u8]| String::from_utf8_lossy(&s[i.saturating_sub(120).min(s.len())..(i + 80).min(s.len())]).into_owned();
        write!(f, "update {}: {} differs\n  port: ..{}\n  kit:  ..{}", self.update, self.part, cut(a), cut(b))
    }
}

/// What a run covered.
#[derive(Debug, Clone, Default)]
pub struct Covered {
    pub updates: usize,
    /// The kit's facts as it ended.
    pub facts: std::collections::BTreeMap<String, i32>,
    /// Those that weren't 0 at some time.
    pub ever: std::collections::BTreeSet<String>,
    /// Link's actions, as the port names them.
    pub actions: std::collections::BTreeSet<String>,
    /// The rooms Link was in.
    pub rooms: std::collections::BTreeSet<i8>,
    /// The texts in the box, one after the other, and at which update each came.
    pub texts: Vec<(u16, usize)>,
}

/// In `Ground::but`: which thing ticks while something lasts. In the port it's what a switch works, in
/// the kit the switch.
pub const TICKING: &str = "the ticking";
/// How each sound of an actor's is to be played, kept from the last one there was.
const SFX_FLAGS: u32 = {
    use kit_world::actor::*;
    ACTOR_FLAG_SFX_TIMER | ACTOR_AUDIO_FLAG_SFX_CENTERED_2
};

fn first_difference(ground: &Ground, update: usize, p: &oot_game::play::PlayState, k: &kit_world::play::PlayState) -> Option<Difference> {
    let (mut a, mut b) = (port::parts(p), kit::parts(k));
    if !ground.pairs.is_empty() {
        (a, b) = (things::level_out(a, &ground.pairs), things::level_out(b, &ground.pairs));
    }
    if ground.original.is_some() {
        // The minimap and the world map are of the original's own places. (A boss's room is marked in its
        // dungeon's flags, the first.)
        for (part, s) in a.iter_mut().chain(&mut b) {
            match *part {
                "the HUD" => things::without(s, "minimap_alpha"),
                "the save" => {
                    ["map_index", "world_map_area", "world_map_area_data", "rooms", "floors"].iter().for_each(|f| things::without(s, f));
                    // The dungeons visited, for the minimap's marks.
                    things::without_list(s, "inf_table");
                    things::without_list(s, "event_chk_inf");
                }
                _ => {}
            }
        }
    }
    if ground.but.contains(&TICKING) {
        a.iter_mut().chain(&mut b).filter(|p| p.0 == "a thing").for_each(|(_, s)| {
            things::without_flag(s, SFX_FLAGS);
            things::without(s, "sfx");
        });
    }
    for field in ground.but.iter().filter_map(|b| b.strip_prefix('.')) {
        a.iter_mut().chain(&mut b).filter(|p| p.0 == "a thing").for_each(|(_, s)| things::without_list(s, field));
    }
    let but = |v: &mut Vec<Part>| v.retain(|(part, s)| !ground.but.iter().any(|b| b == part || (*part == "a thing" && s.starts_with(b))));
    but(&mut a);
    but(&mut b);
    for t in &ground.pairs {
        for &(flag, fact) in &t.same {
            let was = match flag {
                Flag::Switch(n) => p.flags.get_switch(n),
                Flag::Chest(n) => p.flags.get_treasure(n),
                Flag::Collectible(n) => p.flags.get_collectible(n),
                Flag::Inf(n) => p.save.get_inf_table(n),
                Flag::Event(n) => p.save.get_event_chk_inf(n),
                Flag::ItemGet(n) => p.save.get_item_get_inf(n),
                Flag::Token(i, bits) => p.save.get_gs_flags(i) & bits != 0,
            };
            let is = k.fact(&format!("{PLACE}.{}.{fact}", t.id)) != 0;
            if was != is {
                return Some(Difference { update, part: "what's remembered", port: format!("{flag:?} {was}"), kit: format!("{}.{fact} {is}", t.id) });
            }
        }
    }
    for (x, y) in a.iter().zip(&b) {
        if x != y {
            return Some(Difference { update, part: x.0, port: x.1.clone(), kit: y.1.clone() });
        }
    }
    if a.len() != b.len() {
        return Some(Difference { update, part: "how many things there are", port: a.len().to_string(), kit: b.len().to_string() });
    }
    // Every third is enough to see it, and takes a third of the time.
    if update.is_multiple_of(3) { drawn_apart(ground, port::drawn(p), kit::drawn(k)).map(|d| Difference { update, ..d }) } else { None }
}

/// `Pair::apart` and `Ground::but`: what it draws differs on purpose.
pub const DRAWN: &str = "what's drawn";

fn drawn_apart(ground: &Ground, mut a: Vec<Drawn>, mut b: Vec<Drawn>) -> Option<Difference> {
    a.retain(|x| x.by != things::MAKES_A_BLOCK);
    // (One of them can have it where the other hasn't.)
    let but = |by: &str| ground.but.contains(&by) || ground.pairs.iter().any(|p| p.prefab == by && ground.but.contains(&p.actor));
    let mut all = !a.iter().chain(&b).any(|x| but(x.by));
    a.retain(|x| !but(x.by));
    b.retain(|x| !but(x.by));
    if ground.but.contains(&DRAWN) {
        return None;
    }
    for (x, y) in a.iter().zip(&b) {
        let left_out = ground.pairs.iter().any(|p| p.actor == x.by && p.apart.contains(&DRAWN));
        if left_out || (x.by == "everything" && !all) {
            all = false;
            continue;
        }
        let by = x.by;
        // (By their text too: what isn't a number is never itself.)
        for (x, y) in [(&x.opa, &y.opa), (&x.xlu, &y.xlu)] {
            if let Some((x, y)) = x.iter().map(Some).chain([None]).zip(y.iter().map(Some).chain([None])).find(|(x, y)| x != y && format!("{x:?}") != format!("{y:?}")) {
                return Some(Difference { update: 0, part: DRAWN, port: format!("{by} {x:?}"), kit: format!("{by} {y:?}") });
            }
        }
    }
    None
}

/// The current pack, if there is one (`OOT_DATA_DIR`).
pub fn current_pack() -> Option<PathBuf> {
    oot_game::pack::default_pack_path().ok().filter(|p| oot_game::pack::is_current(p, None))
}

/// Runs both sides through `pad` and stops at the first difference.
pub fn run(pack: &Path, ground: &Ground, start: Start, pad: &[PadState]) -> Result<(Covered, Option<Difference>)> {
    run_each(pack, ground, start, pad, pad)
}

/// The same with a pad each, to check that a difference is found.
pub fn run_each(pack: &Path, ground: &Ground, start: Start, pad: &[PadState], kit_pad: &[PadState]) -> Result<(Covered, Option<Difference>)> {
    let mut p = ground.port(pack, start).context("the port")?;
    let mut k = ground.kit(pack, start).context("the kit")?;
    ensure!(p.player.is_some(), "no Link");
    let mut c = Covered::default();
    if let Some(d) = first_difference(ground, 0, &p, &k) {
        return Ok((c, Some(d)));
    }
    let (mut prev, mut kit_prev) = (PadState::default(), PadState::default());
    for (i, (&cur, &kit_cur)) in pad.iter().zip(kit_pad).enumerate() {
        if ground.epona == Some(i) {
            (p.msg_ctx.r_eponas_song_played, k.msg_ctx.r_eponas_song_played) = (true, true);
        }
        for (_, b) in ground.then.iter().filter(|t| t.0 == i) {
            (b.port)(&mut p);
            (b.kit)(&mut k);
        }
        port::step(&mut p, prev, cur);
        kit::step(&mut k, kit_prev, kit_cur);
        // The port goes to its title screen, which a project hasn't got.
        if k.given_up {
            break;
        }
        (prev, kit_prev) = (cur, kit_cur);
        c.updates = i + 1;
        for (f, _) in k.facts.for_good.iter().chain(&k.facts.here).filter(|(_, v)| **v != 0) {
            if !c.ever.contains(f) {
                c.ever.insert(f.clone());
            }
        }
        c.rooms.insert(k.room_ctx.cur.num);
        let text = k.msg_ctx.text_id;
        if k.message_state() != kit_world::message::TEXT_STATE_NONE && c.texts.last().is_none_or(|t| t.0 != text) {
            c.texts.push((text, i + 1));
        }
        if let Some(l) = p.player.and_then(|h| p.actors.downcast::<oot_actors::player::Player>(h)) {
            let a = format!("{:?}", l.action);
            if !c.actions.contains(&a) {
                c.actions.insert(a);
            }
        }
        if (!ground.pairs.is_empty() || port::hash(&p) != kit::hash(&k))
            && let Some(d) = first_difference(ground, i + 1, &p, &k)
        {
            return Ok((c, Some(d)));
        }
    }
    c.facts = k.facts.for_good.iter().chain(&k.facts.here).map(|(f, v)| (f.clone(), *v)).collect();
    Ok((c, None))
}
