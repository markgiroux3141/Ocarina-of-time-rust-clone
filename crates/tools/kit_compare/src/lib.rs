//! Runs the port and the kit on the same pad input in the same place, and finds the first update
//! where anything about Link, the camera, the save or the things around him differs.
//!
//! Both come from the same text (`side!`), one built on `oot_game` and `oot_actors`, the other on
//! `kit_world` and `kit_play`. What's compared is each value's `Debug` text, so a field added to
//! one side only shows up as a difference too.

pub mod pads;
pub mod things;

use std::fmt::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use eng_asset::MemSource;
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
            use $game::save::SaveContext;

            /// `Play_Init` with `save`, in the place it enters.
            pub fn begin(g: Arc<$game::play_scene::GameAssets>, mut save: SaveContext, start: Start) -> Result<PlayState> {
                let (data, rules) = (Arc::new(g.pack.game_data()?), Arc::new(g.pack.player_rules()?));
                for (i, item) in start.items.into_iter().flatten().enumerate() {
                    save.equip_item_on_c(i, item);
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
                f("effects", format_args!("{:?}", w.effect_ss));
            }

            pub fn parts(w: &PlayState) -> Vec<Part> {
                let mut v = Vec::new();
                visit(w, &mut |n, a| v.push((n, a.to_string())));
                v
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
side!(kit, kit_world, kit_play, |_: &PlayState| kit_world::places::FIRST_ENTRANCE);

/// One level both sides can enter: the port as a custom level of its editor's, the kit as the only
/// place of a project.
pub struct Ground {
    pub level: Level,
    records: MemSource,
    project: Project,
    pairs: Vec<Pair>,
    /// The original's place it is, by its scene file.
    original: Option<String>,
    /// Things by name, and parts, left out: what they do differs on purpose.
    pub but: Vec<&'static str>,
}

/// The project's one place.
const PLACE: &str = "ground";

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

    /// A square of flat ground 2000 across with `pairs` on it. The first door among them is, in the
    /// port, one between its room and itself, as a door that leads nowhere else is there.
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
        let door = pairs.iter().position(|p| p.actor == "En_Door");
        level.actors = pairs.iter().enumerate().filter(|(i, _)| Some(*i) != door).map(|(_, p)| p.level_actor()).collect();
        level.texts = pairs.iter().filter_map(Pair::level_text).collect();
        let mut p = oot_game::pack::GamePack::open(pack)?;
        let records = MemSource::new(p.header().clone());
        oot_import::level::write_scene(&level, &p, &records, level.spawn, &things::needs)?;
        if let Some(d) = door.map(|i| &pairs[i]) {
            p.assets.layer(Box::new(records.clone()));
            let mut s = p.scene(oot_import::level::SCENE_FILE)?;
            for l in &mut s.layers {
                l.transition_actors =
                    vec![oot_game::scene::TransitionActorEntry { sides: [(0, -1); 2], id: oot_actors::en_door::ACTOR_EN_DOOR, pos: d.at.to_array().map(|c| c as i16), rot_y: d.yaw, params: d.params }];
            }
            records.put(&oot_game::pack::keys::scene(oot_import::level::SCENE_FILE), &s)?;
        }
        let mut project = Project::create(&temp_folder("project"), "Comparison", PLACE, folder)?;
        let (at, angle) = level.spawn;
        if let Some(p) = project.places.get_mut(PLACE) {
            p.spawns.insert(DEFAULT_SPAWN.into(), Spawn { at: at.to_array(), facing: Facing::from_game_angle(angle), ..Default::default() });
            p.things = pairs.iter().map(Pair::thing).collect();
        }
        Ok(Ground { level, records, project, pairs, original: None, but: vec![] })
    }

    /// The original's place `name` with nothing in it but the actors `kit_convert` makes things of,
    /// at the time of `layer` (`SCENE_LAYER_*`): the port in its own scene, the kit in the place
    /// converted. Link stands at `at`, in `room`.
    pub fn original(pack: &Path, name: &str, layer: usize, at: (Vec3, i16), room: u8, pairs: Vec<Pair>) -> Result<Ground> {
        use oot_game::pack::{GamePack, keys};
        let p = GamePack::open(pack)?;
        let converted = kit_convert::place(&kit_world::pack::GamePack::open(pack)?, name)?;
        let table = p.scene_table()?;
        let entry = table.scenes.iter().find(|s| s.file.strip_suffix("_scene") == Some(name)).with_context(|| format!("no scene {name}"))?;
        let records = MemSource::new(p.header().clone());
        let mut s = p.scene(&entry.file)?;
        let kept: Vec<i16> = pairs.iter().filter_map(|p| oot_actors::PROFILES.iter().find(|x| x.name == p.actor)).map(|x| x.id).collect();
        let l = &mut s.layers[layer];
        for r in &l.rooms {
            let mut data = p.room(r)?;
            data.actors.retain(|a| kept.contains(&a.id));
            records.put(r, &data)?;
        }
        let pos = at.0.to_array().map(|c| c as i16);
        l.spawns = vec![oot_game::scene::ActorEntry { id: 0, pos, rot: [0, at.1, 0], params: 0x0DFF }];
        l.entrances = vec![oot_game::scene::Spawn { spawn: 0, room }];
        l.transition_actors.clear();
        l.cutscene = None;
        records.put(&keys::scene(&entry.file), &s)?;

        // A level to make the project with; the place isn't it.
        let dir = temp_folder("original");
        floor(&dir)?;
        let mut project = Project::create(&temp_folder("project"), "Comparison", "nowhere", &dir)?;
        project.places.clear();
        project.add_ready(PLACE, converted.place, converted.conversations)?;
        let level = oot_import::level::load(&dir)?;
        std::fs::remove_dir_all(&dir)?;
        if let Some(p) = project.places.get_mut(PLACE) {
            p.spawns = [(DEFAULT_SPAWN.into(), Spawn { at: at.0.to_array(), facing: Facing::from_game_angle(at.1), walks_in: false, room })].into();
        }
        project.info.start.place = PLACE.into();
        Ok(Ground { level, records, project, pairs, original: Some(entry.file.clone()), but: vec![] })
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
        save.file_num = 1;
        save.newf = *b"ZELDAZ";
        port::begin(std::sync::Arc::new(g), save, start)
    }

    fn kit(&self, pack: &Path, start: Start) -> Result<kit_world::play::PlayState> {
        let w = kit_world::places::World::load(kit_world::pack::GamePack::open(pack)?, kit_play::overlays(), &self.project)?;
        ensure!(w.problems.is_empty(), "the project: {}", w.problems[0]);
        // The course's collision isn't its drawing's; an exported level's is the same read twice.
        if self.level.name == "course" {
            w.records.put(&kit_world::pack::keys::scene_collision(&w.assets.scenes.scenes[0].file, 0), &self.level.collision)?;
        }
        let new_game = NewGame {
            place: PLACE.into(),
            spawn: DEFAULT_SPAWN.into(),
            link: if start.child { Age::Child } else { Age::Adult },
            time: start.time(),
            all_items: start.all_items,
        };
        let save = w.new_game(&new_game)?;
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
    /// Link's actions, as the port names them.
    pub actions: std::collections::BTreeSet<String>,
}

fn first_difference(ground: &Ground, update: usize, p: &oot_game::play::PlayState, k: &kit_world::play::PlayState) -> Option<Difference> {
    let (mut a, mut b) = (port::parts(p), kit::parts(k));
    if !ground.pairs.is_empty() {
        (a, b) = (things::level_out(a, &ground.pairs), things::level_out(b, &ground.pairs));
    }
    if ground.original.is_some() {
        // The minimap and the world map are of the original's own places.
        for (part, s) in a.iter_mut().chain(&mut b) {
            match *part {
                "the HUD" => things::without(s, "minimap_alpha"),
                "the save" => ["map_index", "world_map_area_data"].iter().for_each(|f| things::without(s, f)),
                _ => {}
            }
        }
    }
    let but = |v: &mut Vec<Part>| v.retain(|(part, s)| !ground.but.iter().any(|b| b == part || (*part == "a thing" && s.starts_with(b))));
    but(&mut a);
    but(&mut b);
    for t in &ground.pairs {
        for &(flag, fact) in &t.same {
            let was = match flag {
                Flag::Switch(n) => p.flags.get_switch(n),
                Flag::Chest(n) => p.flags.get_treasure(n),
                Flag::Inf(n) => p.save.get_inf_table(n),
                Flag::ItemGet(n) => p.save.get_item_get_inf(n),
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
    (a.len() != b.len()).then(|| Difference { update, part: "how many things there are", port: a.len().to_string(), kit: b.len().to_string() })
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
        port::step(&mut p, prev, cur);
        kit::step(&mut k, kit_prev, kit_cur);
        // The port goes to its title screen, which a project hasn't got.
        if k.given_up {
            break;
        }
        (prev, kit_prev) = (cur, kit_cur);
        c.updates = i + 1;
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
