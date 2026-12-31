//! Entering scenes and changing rooms: `Play_Init`, `Play_SpawnScene` and the scene and room
//! header commands (`z_play.c`, `z_scene.c`), the room loads (`z_room.c`), exits and
//! respawns, and the transition state machine at the top of `Play_Update`.
//!
//! ## Entering a scene
//!
//! `PlayState::play_init` does what `Play_Init` does:
//! - `nightFlag` from the day time; the scene layer: a cutscene layer for a `cutsceneIndex` of
//!   0xFFF0 and up (`SCENE_LAYER_CUTSCENE_FIRST + (cutsceneIndex & 0xF)`), else from Link's age
//!   and the time (and the Hyrule Field / Kokiri Forest special cases, with no quest items or
//!   event flags set);
//! - `Play_SpawnScene` with the entrance table's scene and spawn for that layer: the scene's
//!   header (collision, the entrance, exit and transition-actor lists, the keep object, Link's
//!   object, the light settings) and the first room's load (`Room_SetupFirstRoom`: the entrance's
//!   room, or the respawn point's);
//! - `Actor_InitContext`: the actor context, and Player spawned from the spawn list's entry;
//! - the first room's load finished (`Room_ProcessRoomRequest`): its header (actor list, object list,
//!   behaviour) and the transition actors;
//! - the cameras on Player, `AnimTaskQueue_Update`, `respawnFlag` cleared;
//! - `transitionTrigger = TRANS_TRIGGER_END`, so the first frame starts the fade in.
//!
//! ## Leaving
//!
//! Player sets `nextEntranceIndex` and `transitionTrigger = TRANS_TRIGGER_START` on an exit
//! (or `Play_TriggerVoidOut`). The transition runs while play goes on, and when it covers the
//! screen `Play_Update` ends the game state: `gSaveContext.save.entranceIndex` becomes the next
//! entrance and a new `Play_Init` runs. Here that's `reinit` at the end of the frame: a new
//! play state from the same save, pad and assets.

use std::sync::Arc;

use anyhow::{Context, Result};
use eng_gfx::SegmentValues;
use glam::Vec3;

use crate::game_state::NextGameState;
use crate::actor_table::ActorTable;
use crate::env::{self, EnvLights, EnvState, EnvTables};
use crate::object_ctx::{OBJECT_LINK_BOY, OBJECT_LINK_CHILD, ObjectContext};
use crate::pack::GamePack;
use crate::play::PlayState;
use crate::room::{Room, RoomContext};
use crate::save::{RESPAWN_MODE_DOWN, SaveContext, TRANS_NEXT_TYPE_DEFAULT};
use crate::scene::{ActorEntry, LayerData, RoomData, SceneData, SceneTable, layer_for};
use crate::scene_table::{self, DrawConfigState};
use crate::spawn::Overlays;
use crate::audio::sfx::{NA_SE_EV_SAND_STORM, SFX_FLAG};
use crate::sandstorm::{SANDSTORM_DISSIPATE, SANDSTORM_FILL, SANDSTORM_UNFILL};
use crate::transition::*;

/// `SCENE_*` ids with special cases in `Play_Init` (`include/tables/scene_table.h`).
pub const SCENE_HYRULE_FIELD: u16 = 0x51;
pub const SCENE_KOKIRI_FOREST: u16 = 0x55;
/// `SCENE_SHADOW_TEMPLE`, `SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR`: special cases of Player's void check.
pub const SCENE_SHADOW_TEMPLE: u16 = 0x07;
pub const SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR: u16 = 0x1A;
/// `SCENE_FISHING_POND`, the fishing pond: Player leaves the sequence mode alone there.
pub const SCENE_FISHING_POND: u16 = 0x49;
/// `R_UPDATE_RATE`.
pub const R_UPDATE_RATE: u16 = 3;

/// In `PlayState::exit_list`: ground that would be a way out and leads nowhere.
pub const EXIT_NOWHERE: u16 = 0;

/// What play needs from the asset pack and the content crate, shared by every play state of a
/// session (a scene change keeps them).
pub struct GameAssets {
    pub pack: GamePack,
    /// The project's places and their entrances (`crate::places`), and the original's objects and
    /// room skyboxes.
    pub scenes: SceneTable,
    /// The project's own models that flow or are seen through, by name (`crate::places`).
    pub own_looks: std::collections::BTreeMap<String, crate::places::OwnLook>,
    /// The project's own creatures, and how large each is (`afar`).
    pub creature_sizes: std::collections::BTreeMap<String, f32>,
    /// What the project's places have of their own, by their ids.
    pub own_places: std::collections::HashMap<u16, crate::places::OwnPlace>,
    /// Which buttons work in each place (`sRestrictionFlags`' three bytes), by its id.
    pub hud_restrictions: std::collections::HashMap<u16, [u8; 3]>,
    pub actors: ActorTable,
    pub env: EnvTables,
    /// The ported actors' constructors.
    pub overlays: Overlays,
    /// Each place's things, by its id (`crate::places`).
    pub things: std::collections::HashMap<u16, Vec<Arc<crate::things::Thing>>>,
    /// The entrance to each spawn of each place by its name, `cave.mouth`, and `cave` for its first.
    pub ways: std::collections::BTreeMap<String, u16>,
    /// Where the numbers in each place's ground lead, by its id: `PlayState::exit_list`.
    pub exits: std::collections::HashMap<u16, Vec<u16>>,
    /// The fact of each place and room that something asks whether it's been cleared.
    pub cleared: std::collections::HashMap<(u16, i8), String>,
    /// Every fact of the project by its whole name: what it starts as and how long it lasts.
    pub facts: std::collections::BTreeMap<String, kit_project::FactInfo>,
    /// The English messages.
    pub messages: Arc<crate::message::MessageTable>,
    /// The messages as scenes with texts of their own play them (`messages_for`), by scene file.
    scene_messages: std::sync::Mutex<std::collections::HashMap<String, Arc<crate::message::MessageTable>>>,
    /// The random drops' tables.
    pub item_drops: crate::item::ItemDropTables,
    /// `sRestrictionFlags`.
    pub interface: crate::interface::InterfaceTables,
    /// `sGetItemTable`, `sDrawItemTable`.
    pub items: crate::item::ItemTables,
    /// `gMapDataTable`, `gMapMarkDataTable` (`crate::map`).
    pub map: crate::map::MapTables,
    /// The pause menu's tables (`crate::kaleido`).
    pub kaleido: crate::kaleido::equipment::KaleidoTables,
    /// The file select's vertices and keyboard (`crate::file_select`).
    pub file_select: Arc<crate::file_select::FileSelectTables>,
    /// `sEntranceCutsceneTable` and the scripts' keys (docs/adr/0022-cutscenes.md).
    pub cutscenes: crate::cutscene::CutsceneTables,
    /// Navi's C-Up texts and Saria's (`z_elf_message.c`).
    pub elf_messages: crate::elf_message::ElfMessageTables,
    /// The game's audio tables and the audio library's (docs/adr/0026-the-games-audio.md).
    pub audio: Arc<crate::audio::AudioGameTables>,
    pub audio_tables: Arc<eng_audio::AudioTables>,
    /// Cutscene scripts read so far, by symbol.
    scripts: std::sync::Mutex<std::collections::HashMap<String, Arc<crate::cutscene::CutsceneScript>>>,
    /// Skeletons and standard animations read so far (actors load theirs at init).
    skeletons: std::sync::Mutex<std::collections::HashMap<String, Arc<eng_anim::skeleton::Skeleton>>>,
    animations: std::sync::Mutex<std::collections::HashMap<String, Arc<eng_anim::anim::StandardAnimation>>>,
}

impl GameAssets {
    pub fn load(pack: GamePack, overlays: Overlays) -> Result<GameAssets> {
        Ok(GameAssets {
            own_looks: Default::default(),
            creature_sizes: Default::default(),
            own_places: Default::default(),
            scenes: SceneTable { scenes: vec![], entrances: vec![], ..pack.scene_table()? },
            hud_restrictions: Default::default(),
            actors: pack.actor_table()?,
            env: pack.env_tables()?,
            messages: Arc::new(pack.messages()?),
            scene_messages: Default::default(),
            item_drops: pack.item_drops()?,
            interface: pack.interface()?,
            items: pack.items()?,
            map: pack.map_tables()?,
            kaleido: pack.kaleido_tables()?,
            file_select: Arc::new(pack.file_select_tables()?),
            cutscenes: pack.cutscene_tables()?,
            elf_messages: pack.elf_messages()?,
            audio: Arc::new(pack.audio_game_tables()?),
            audio_tables: Arc::new(pack.audio_tables()?),
            scripts: Default::default(),
            overlays,
            things: Default::default(),
            exits: Default::default(),
            ways: Default::default(),
            cleared: Default::default(),
            facts: Default::default(),
            pack,
            skeletons: Default::default(),
            animations: Default::default(),
        })
    }

    /// The messages a scene is played with: the game's, with the scene's own texts over them where
    /// it has some (`keys::scene_texts`: a custom level's edited lines), read once. The game's scenes
    /// have none, so the real Kakariko keeps its own text whatever a level changes.
    pub fn messages_for(&self, scene_file: &str) -> Arc<crate::message::MessageTable> {
        if let Some(m) = self.scene_messages.lock().unwrap().get(scene_file) {
            return m.clone();
        }
        let own: Option<crate::message_text::SceneTexts> = match self.pack.assets.try_get(&crate::pack::keys::scene_texts(scene_file)) {
            Ok(t) => t,
            Err(e) => {
                log::warn!("{scene_file}'s texts: {e:#}");
                None
            }
        };
        let m = match own.filter(|t| !t.texts.is_empty()) {
            Some(t) => Arc::new(self.messages.layered(&t.texts)),
            None => self.messages.clone(),
        };
        self.scene_messages.lock().unwrap().insert(scene_file.to_string(), m.clone());
        m
    }

    /// The cutscene script named `name` (`gDekuTreeMeetingCs`, `gDekuTreeIntroCs`), read once.
    pub fn cutscene(&self, name: &str) -> Result<Arc<crate::cutscene::CutsceneScript>> {
        if let Some(s) = self.scripts.lock().unwrap().get(name) {
            return Ok(s.clone());
        }
        let key = self.cutscenes.key(name).with_context(|| format!("no cutscene script {name}"))?;
        let s = Arc::new(self.pack.cutscene(key)?);
        self.scripts.lock().unwrap().insert(name.to_string(), s.clone());
        Ok(s)
    }

    /// The script under pack key `key` (a scene layer's `cutscene`).
    pub fn cutscene_by_key(&self, key: &str) -> Result<Arc<crate::cutscene::CutsceneScript>> {
        let name = self.cutscenes.scripts.iter().find(|(_, k)| k == key).map(|(n, _)| n.clone()).with_context(|| format!("no cutscene script {key}"))?;
        self.cutscene(&name)
    }

    /// `file`'s skeleton `symbol`, read once.
    pub fn skeleton(&self, file: &str, symbol: &str) -> Result<Arc<eng_anim::skeleton::Skeleton>> {
        let key = crate::pack::keys::skeleton(file, symbol);
        if let Some(s) = self.skeletons.lock().unwrap().get(&key) {
            return Ok(s.clone());
        }
        let s = Arc::new(self.pack.skeleton(file, symbol)?);
        self.skeletons.lock().unwrap().insert(key, s.clone());
        Ok(s)
    }

    /// `file`'s standard animation `symbol`, read once.
    pub fn animation(&self, file: &str, symbol: &str) -> Result<crate::skelanime_std::Anim> {
        let key = crate::pack::keys::anim(file, symbol);
        let cached = self.animations.lock().unwrap().get(&key).cloned();
        let data = match cached {
            Some(a) => a,
            None => {
                let a = Arc::new(self.pack.standard_animation(file, symbol)?);
                self.animations.lock().unwrap().insert(key, a.clone());
                a
            }
        };
        Ok(crate::skelanime_std::Anim { name: symbol.to_string(), data })
    }
}

/// A scene as play has it loaded: the header for its layer, its rooms, the environment's
/// lights, and the scene draw config's state.
#[derive(Clone)]
pub struct SceneState {
    pub data: SceneData,
    /// `gSaveContext.sceneLayer`.
    pub layer: usize,
    /// Every room of the layer (the room context says which are loaded).
    pub rooms: Vec<Arc<RoomData>>,
    pub lights: EnvLights,
    /// The draw config's inputs and its state across frames, and this frame's segment values
    /// (OPA, XLU), or `None` if the draw config isn't ported.
    pub draw: DrawConfigState,
    pub segments: Option<[SegmentValues; 2]>,
    /// The textures the draw config points segments at this frame (OPA, XLU), each in place of
    /// what the rooms loaded from that segment (`scene_table::segment_textures`).
    pub segment_textures: [Vec<eng_gfx::SourceImage>; 2],
    /// Every texture the draw config can point a segment at, decoded, by symbol.
    pub texture_cache: std::collections::BTreeMap<&'static str, eng_gfx::DrawImage>,
    /// Draw every room (the spikes' view of a scene) instead of the room context's.
    pub all_rooms: bool,
}

impl SceneState {
    /// Loads `name`'s layer `layer` at `day_time`: its rooms, and the lights
    /// `Environment_Init` + `Environment_Update` give at that time (room 0's time settings
    /// apply, as `Scene_CommandTimeSettings` runs from the room header).
    pub fn load(pack: &GamePack, env_tables: &EnvTables, name: &str, layer: usize, child: bool, night: bool, day_time: u16) -> Result<SceneState> {
        let data = pack.scene(name)?;
        let (stored, ld) = data.layer(layer);
        let rooms = ld.rooms.iter().map(|k| pack.room_entered(k)).collect::<Result<Vec<_>>>()?;
        let (day, sky, _speed) = env::scene_times(day_time, rooms.first().and_then(|r| r.time));
        let lights = env::update(
            env_tables,
            &ld.light_settings,
            &EnvState { light_mode: ld.skybox.light_mode, light_config: 0, light_setting: 0, day_time: day, skybox_time: sky },
        );
        let draw = DrawConfigState { gameplay_frames: 0, child, night, scene_layer: layer, day_time: day, scene_id: data.id, ..Default::default() };
        // The textures the draw config can point at, by age and time.
        let mut texture_cache = std::collections::BTreeMap::new();
        for (c, n) in [(true, false), (true, true), (false, false), (false, true)] {
            let st = DrawConfigState { child: c, night: n, ..draw.clone() };
            for t in scene_table::segment_textures(&data.draw_config, &st) {
                if texture_cache.contains_key(t.symbol) {
                    continue;
                }
                let tex = pack.texture(t.file, t.symbol).with_context(|| format!("{}'s {}", data.draw_config, t.symbol))?;
                texture_cache.insert(t.symbol, eng_gfx::DrawImage { width: tex.width, height: tex.height, rgba: tex.rgba.into() });
            }
        }
        Ok(SceneState { data, layer: stored, rooms, lights, draw, segments: None, segment_textures: Default::default(), texture_cache, all_rooms: false })
    }

    pub fn layer_data(&self) -> &LayerData {
        &self.data.layers[self.layer]
    }

    pub fn room(&self, num: i8) -> Option<&Arc<RoomData>> {
        usize::try_from(num).ok().and_then(|i| self.rooms.get(i))
    }

    /// The scene's name without `_scene`.
    pub fn short_name(&self) -> &str {
        self.data.name.strip_suffix("_scene").unwrap_or(&self.data.name)
    }

    /// Runs the scene draw config for this game frame (`Scene_Draw`).
    pub fn run_draw_config(&mut self, gameplay_frames: u32) {
        self.draw.gameplay_frames = gameplay_frames;
        self.segments = scene_table::segment_values(&self.data.draw_config, &mut self.draw);
        let mut out: [Vec<eng_gfx::SourceImage>; 2] = Default::default();
        for t in scene_table::segment_textures(&self.data.draw_config, &self.draw) {
            if let Some(image) = self.texture_cache.get(t.symbol) {
                out[t.xlu as usize].push(eng_gfx::SourceImage { source: (t.segment as u32) << 24, image: image.clone() });
            }
        }
        self.segment_textures = out;
    }
}

/// The transition state `Play_Update` steps through.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TransitionState {
    /// `transitionTrigger`, `transitionMode`, `transitionType`.
    pub trigger: i8,
    pub mode: u8,
    pub ty: u8,
    /// The type `Play_SetupTransition` got (`transitionCtx.transitionType`).
    pub ctx_type: u8,
    /// `nextEntranceIndex`.
    pub next_entrance_index: u16,
    /// `transitionCtx`'s instance: a circle (`TransitionCircle`, the `TRANS_TYPE_CIRCLE` types), or
    /// a fade (every other instance type here).
    pub fade: TransitionFade,
    pub circle: Option<crate::transition::TransitionCircle>,
    /// `sTransitionFillTimer`, and `envCtx.fillScreen` / `screenFillColor`.
    pub fill_timer: u16,
    pub screen_fill: Option<[u8; 4]>,
}

/// The part of `PlayState` an actor's update may write besides the actors (what the decomp's
/// actors reach through `play->` and `gSaveContext`): the transition and exit fields, the
/// save, and the scene flags. `PlayState::take_io` lends it out for Player's update, and
/// `put_io` takes it back.
#[derive(Debug, Clone, Default)]
pub struct PlayIo {
    pub save: SaveContext,
    pub transition: TransitionState,
    pub flags: crate::spawn::SceneFlags,
    /// Read-only here: `sceneId`, `roomCtx.curRoom.num`, `curSpawn`.
    pub scene_id: u16,
    pub room: i8,
    pub cur_spawn: usize,
    /// `sRandInt`: the game's random numbers (Player's burning and shock draw from them).
    pub rand: crate::play::Rand,
    /// `sEffectSsInfo` (Player's flames and sparks spawn into it), and the sounds a reused
    /// slot's deletion stopped.
    pub effect_ss: crate::effect::EffectSsInfo,
    pub effect_ss_stops: Vec<crate::audio::sfx::SfxPos>,
}

impl PlayIo {
    /// The effects' spawner on the lent table (no objects: Player spawns nothing that needs
    /// one; no collision: a ripple spawned through it finds no water box, see `ss_col`).
    pub fn ss(&mut self) -> crate::effect::SsSpawn<'_> {
        crate::effect::SsSpawn { info: &mut self.effect_ss, rand: &mut self.rand, objects: None, stops: &mut self.effect_ss_stops, state_frames: 0, col: None }
    }

    /// `ss` with the scene's collision (`play->colCtx`), for an effect whose init reads it
    /// (`Effect_Ss_G_Ripple`'s `BgCheck_FindWaterBox`).
    pub fn ss_col<'a>(&'a mut self, col: &'a eng_collision::bgcheck::CollisionContext) -> crate::effect::SsSpawn<'a> {
        crate::effect::SsSpawn { info: &mut self.effect_ss, rand: &mut self.rand, objects: None, stops: &mut self.effect_ss_stops, state_frames: 0, col: Some(col) }
    }
}

impl PlayIo {
    /// `Play_SetRespawnData`.
    pub fn set_respawn_data(&mut self, mode: usize, entrance_index: u16, room: u8, params: i16, pos: Vec3, yaw: i16) {
        let r = &mut self.save.respawn[mode];
        r.entrance_index = entrance_index;
        r.room_index = room;
        r.pos = pos;
        r.yaw = yaw;
        r.player_params = params;
        r.temp_swch_flags = self.flags.temp_swch;
        r.temp_collect_flags = self.flags.temp_collect;
    }

    /// `Play_SetupRespawnPoint` with Player at `pos` facing `yaw`.
    pub fn setup_respawn_point(&mut self, mode: usize, params: i16, pos: Vec3, yaw: i16) {
        let (entr, room) = (self.save.entrance_index, self.room as u8);
        self.set_respawn_data(mode, entr, room, params, pos, yaw);
    }

    /// `Play_TriggerVoidOut`.
    pub fn trigger_void_out(&mut self) {
        let r = &mut self.save.respawn[RESPAWN_MODE_DOWN];
        r.temp_swch_flags = self.flags.temp_swch;
        r.temp_collect_flags = self.flags.temp_collect;
        self.save.respawn_flag = 1;
        self.transition.trigger = TRANS_TRIGGER_START;
        self.transition.next_entrance_index = self.save.respawn[RESPAWN_MODE_DOWN].entrance_index;
        self.transition.ty = TRANS_TYPE_FADE_BLACK;
    }

    /// `Play_LoadToLastEntrance`.
    pub fn load_to_last_entrance(&mut self) {
        self.save.respawn_flag = -1;
        self.transition.trigger = TRANS_TRIGGER_START;
        self.transition.next_entrance_index = self.save.entrance_index;
        self.transition.ty = TRANS_TYPE_FADE_BLACK;
    }

    /// `Play_TriggerRespawn` with Player at `pos` facing `yaw`.
    pub fn trigger_respawn(&mut self, pos: Vec3, yaw: i16) {
        self.setup_respawn_point(RESPAWN_MODE_DOWN, 0xDFF, pos, yaw);
        self.load_to_last_entrance();
    }

    /// `Scene_SetTransitionForNextEntrance`: the leaving half of the next entrance's layer row.
    pub fn set_transition_for_next_entrance(&mut self, entrances: &[crate::scene::EntranceInfo]) {
        let i = self.transition.next_entrance_index as usize
            + match (self.save.is_day(), self.save.adult) {
                (false, false) => 1,
                (false, true) => 3,
                (true, false) => 0,
                (true, true) => 2,
            };
        if let Some(e) = crate::scene::entrance(entrances, i) {
            self.transition.ty = e.start_trans_type;
        }
    }
}

/// How fast Link comes in where he walks in, sent there by a script: as if he had come running.
const SENT_IN: f32 = 5.5;

impl PlayState {
    /// Takes Link to the entrance `to`, with the same fade as a way out he walks into, or a white one.
    /// He's held where he stands meanwhile. False if it can't be yet: another change of place is
    /// under way, or he's down.
    pub fn send_link(&mut self, to: u16, white: bool) -> bool {
        if self.transition.trigger != TRANS_TRIGGER_OFF || self.transition.mode != TRANS_MODE_OFF || self.save.health <= 0 {
            return false;
        }
        self.transition.next_entrance_index = to;
        self.transition.ty = if white { TRANS_TYPE_FADE_WHITE } else { TRANS_TYPE_FADE_BLACK };
        if white {
            self.save.next_transition_type = TRANS_TYPE_FADE_WHITE;
        }
        self.save.retain_weather_mode = true;
        self.save.entrance_speed = SENT_IN;
        self.transition.trigger = TRANS_TRIGGER_START;
        self.player_set_cs_action(self.player, 8);
        true
    }

    /// Lends out the fields an actor's update may write (`PlayIo`).
    pub fn take_io(&mut self) -> PlayIo {
        PlayIo {
            save: std::mem::take(&mut self.save),
            transition: self.transition,
            flags: self.flags,
            scene_id: self.scene_id,
            room: self.room_ctx.cur.num,
            cur_spawn: self.cur_spawn,
            rand: self.rand,
            effect_ss: std::mem::take(&mut self.effect_ss),
            effect_ss_stops: std::mem::take(&mut self.effect_ss_stops),
        }
    }

    /// Takes back what `take_io` lent.
    pub fn put_io(&mut self, io: PlayIo) {
        self.save = io.save;
        self.transition = io.transition;
        self.flags = io.flags;
        self.rand = io.rand;
        self.effect_ss = io.effect_ss;
        self.effect_ss_stops = io.effect_ss_stops;
        self.flush_effect_ss_stops();
    }

    fn with_io<R>(&mut self, f: impl FnOnce(&mut PlayIo) -> R) -> R {
        let mut io = self.take_io();
        let r = f(&mut io);
        self.put_io(io);
        r
    }

    /// `Play_Init` for `save.entrance_index`, with Player and every actor from the pack's
    /// actor table (`assets.overlays` for the ported ones, placeholders for the rest), as the
    /// game's first: the audio's game side just booted (`GameAudio::boot`).
    pub fn play_init(assets: Arc<GameAssets>, data: Arc<crate::data::GameData>, rules: Arc<crate::player_lib::PlayerRules>, save: SaveContext) -> Result<PlayState> {
        let audio = crate::audio::GameAudio::boot(assets.audio.clone(), assets.audio_tables.clone());
        Self::play_init_with(assets, data, rules, save, audio)
    }

    /// `Play_Init` with the audio's game side as the last game state left it.
    pub fn play_init_with(
        assets: Arc<GameAssets>,
        data: Arc<crate::data::GameData>,
        rules: Arc<crate::player_lib::PlayerRules>,
        save: SaveContext,
        audio: crate::audio::GameAudio,
    ) -> Result<PlayState> {
        Self::play_init_knowing(assets, data, rules, save, audio, env::WEATHER_MODE_CLEAR, Default::default())
    }

    /// `Play_Init` with `gWeatherMode` too, as the last game state left it, and what the world
    /// remembers: it says which things are there from the start.
    pub fn play_init_knowing(
        assets: Arc<GameAssets>,
        data: Arc<crate::data::GameData>,
        rules: Arc<crate::player_lib::PlayerRules>,
        mut save: SaveContext,
        audio: crate::audio::GameAudio,
        weather_mode: u8,
        facts: crate::facts::Facts,
    ) -> Result<PlayState> {
        let t = &assets.scenes;
        // (Cutscene_InitContext comes with the new play state's idle csCtx.)
        if save.next_cutscene_index != 0xFFEF {
            save.cutscene_index = save.next_cutscene_index;
            save.next_cutscene_index = 0xFFEF;
        }
        if save.cutscene_index == 0xFFFD {
            save.cutscene_index = 0;
        }
        // A new day or night (the Sun's Song's, crate::clock): its time.
        if save.next_day_time != crate::clock::NEXT_TIME_NONE {
            save.day_time = save.next_day_time;
            save.skybox_time = save.next_day_time;
        }
        save.night_flag = save.day_time > env::clock_time(18, 0) as u16 || save.day_time < env::clock_time(6, 30) as u16;
        if save.game_mode != crate::save::GAMEMODE_NORMAL || save.cutscene_index >= 0xFFF0 {
            save.nayrus_love_timer = 0;
            crate::magic::magic_reset(&mut save);
            save.scene_layer = crate::scene::SCENE_LAYER_CUTSCENE_FIRST + (save.cutscene_index as usize & 0xF);
        } else {
            save.scene_layer = layer_for(!save.adult, save.night_flag);
        }
        let base_layer = save.scene_layer;
        let entr = t.entrance(save.entrance_index as usize + save.scene_layer).with_context(|| format!("entrance {:#x} has no layer {}", save.entrance_index, save.scene_layer))?;
        let (scene_id, spawn) = (entr.scene, entr.spawn as usize);
        let scene_file = t.scene(scene_id).with_context(|| format!("no scene {scene_id}"))?.file.clone();

        // Play_SpawnScene → Play_InitScene → Scene_ExecuteCommands.
        let scene = SceneState::load(&assets.pack, &assets.env, &scene_file, save.scene_layer, !save.adult, save.night_flag, save.day_time)?;
        let ld = scene.layer_data().clone();
        let mut col = assets.pack.ground_entered(&ld.collision)?;
        col.dyna.unlimited = true;
        let mut play = PlayState::new(data, rules, col, (Vec3::ZERO, 0), save.adult);
        // Rand_Seed((u32)osGetTime()), before anything of the scene draws a number.
        play.rand = save.play_seed.rand();
        play.audio = audio;
        // Audio_SetExtraFilter(0), before the scene; then Quake_Init.
        play.audio.set_extra_filter(0);
        play.quake.quake_init();
        play.assets = Some(assets.clone());
        // The scene's own texts over the game's (a custom level's), the game's elsewhere.
        play.messages = Some(assets.messages_for(&scene_file));
        play.scene_id = scene_id;
        play.facts = facts;
        play.facts.enter(scene_id);
        play.things = assets.things.get(&scene_id).into_iter().flatten().map(|t| crate::things::Placed::new(t.clone())).collect();
        // What's only for now is forgotten whichever way he comes in.
        for t in assets.things.get(&scene_id).into_iter().flatten() {
            for f in t.kind.prefab.facts.iter().filter(|f| f.for_now) {
                play.facts.here.remove(&t.fact(f.name));
            }
        }
        play.cur_spawn = spawn;
        play.object_ctx = ObjectContext::init_bank();
        play.room_ctx = RoomContext::default();
        // SCENE_CMD_ID_SPECIAL_FILES (the keep object, Navi's C-Up texts), then
        // SCENE_CMD_ID_PLAYER_ENTRY_LIST (Link's object).
        if let Some(k) = ld.keep_object_id {
            play.object_ctx.sub_keep_index = play.object_ctx.spawn(k);
        }
        if ld.c_up_elf_msg_num != 0 {
            play.c_up_elf_msgs = Some(ld.c_up_elf_msg_num as usize - 1);
        }
        let entrance = ld.entrances.get(spawn).copied().with_context(|| format!("{scene_file}: no entrance-list entry {spawn}"))?;
        let mut link_entry: ActorEntry = *ld.spawns.get(entrance.spawn as usize).with_context(|| format!("{scene_file}: no spawn {}", entrance.spawn))?;
        if std::mem::take(&mut play.facts.by_blue_warp) && save.respawn_flag == 0 {
            link_entry.params = crate::places::BY_BLUE_WARP;
        }
        // play->linkAgeOnLoad = linkAge.
        play.link_age_on_load = if save.adult { crate::save::LINK_AGE_ADULT } else { crate::save::LINK_AGE_CHILD };
        play.link_object_id = if save.adult { OBJECT_LINK_BOY } else { OBJECT_LINK_CHILD };
        play.object_ctx.spawn(play.link_object_id);
        // SCENE_CMD_ID_CUTSCENE_DATA: Scene_CommandCutsceneData.
        if let Some(k) = &ld.cutscene {
            match assets.cutscene_by_key(k) {
                Ok(s) => play.cs_ctx.segment = Some(s),
                Err(e) => log::error!("{e:#}"),
            }
        }
        play.scene = Some(scene);

        // Room_SetupFirstRoom: the first room.
        let front = if save.respawn_flag > 0 { save.respawn[save.respawn_flag as usize - 1].room_index } else { entrance.room };
        play.room_ctx.request(front as i8);

        play.transition.trigger = TRANS_TRIGGER_END;
        play.transition.ty = if save.game_mode == crate::save::GAMEMODE_TITLE_SCREEN {
            TRANS_TYPE_FADE_BLACK_SLOW
        } else if save.next_transition_type == TRANS_NEXT_TYPE_DEFAULT {
            t.entrance(save.entrance_index as usize + base_layer).map(|e| e.end_trans_type).unwrap_or(TRANS_TYPE_FADE_BLACK)
        } else {
            let ty = save.next_transition_type;
            save.next_transition_type = TRANS_NEXT_TYPE_DEFAULT;
            ty
        };
        play.save = save;
        // SCENE_CMD_ID_SOUND_SETTINGS: Scene_CommandSoundSettings, one of the scene header's
        // commands (nothing between them and here talks to the audio).
        if let Some(snd) = ld.sound {
            play.scene_command_sound_settings(snd);
        }
        // Environment_Init (SCENE_CMD_ID_SKYBOX_SETTINGS' Play_InitEnvironment):
        // cutsceneTransitionControl = 0 (z_kankyo.c:318), gUseCutsceneCam = 1 (z_kankyo.c:419), and no
        // cues.
        play.save.cutscene_transition_control = 0;
        play.demo.use_cutscene_cam = 1;
        // The rest of Environment_Init: envCtx, the lightning reset, gVisMonoColor's alpha
        // (Play_Init). The room's time settings come with its header (crate::clock).
        // Skybox_Init (Play_InitEnvironment, before Environment_Init): the room skyboxes' draw
        // type, the 128 skies' first textures by the sky's time so far (the last scene's, the
        // room's isn't in yet); a storm kept from the last scene (outside the cutscene layers)
        // picks the stormy config.
        let sky = play.save.skybox_time;
        play.env_statics.weather_mode = weather_mode;
        let storm = play.save.retain_weather_mode && play.save.scene_layer < 4 && play.env_statics.weather_mode > env::WEATHER_MODE_CLEAR && play.env_statics.weather_mode <= env::WEATHER_MODE_HEAVY_RAIN;
        let draw_type = assets.scenes.room_skybox(ld.skybox.skybox_id).map_or(crate::skybox::SKYBOX_DRAW_128, |r| r.draw_type);
        let (skybox_ctx, setup_blend) = crate::skybox::SkyboxContext::init(ld.skybox.skybox_id, draw_type, &assets.env, sky, storm);
        play.skybox_ctx = skybox_ctx;
        play.env_ctx = env::EnvCtx::init(ld.skybox.light_mode, play.save.day_time);
        // Environment_Init: the Sun's Song off, nightFlag by the time, gTimeSpeed 0 (the scene's
        // time speed, 0 until the room's header).
        play.save.suns_song_state = crate::clock::SUNSSONG_INACTIVE;
        play.save.night_flag = play.save.day_time > env::clock_time(18, 0) as u16 || play.save.day_time < env::clock_time(6, 30) as u16;
        play.env_statics.time_speed = 0;
        // Scene_CommandSkyboxSettings: skyboxConfig and changeSkyboxNextConfig (Environment_Init
        // keeps them, but a retained storm's: 1).
        play.env_ctx.skybox_config = if storm { 1 } else { ld.skybox.config };
        play.env_ctx.change_skybox_next_config = play.env_ctx.skybox_config;
        // Skybox_Setup's blend stays (Environment_Init resets the indices only).
        if let Some(b) = setup_blend {
            play.env_ctx.skybox_blend = b;
        }
        play.env_statics.init();
        // Environment_Init: the weather kept through an exit (Player sets retainWeatherMode).
        if storm {
            play.env_ctx.retain_weather(weather_mode, ld.skybox.skybox_id);
        } else if !play.save.retain_weather_mode {
            play.env_statics.weather_mode = env::WEATHER_MODE_CLEAR;
        }
        play.save.retain_weather_mode = false;
        play.vis_mono_color[3] = 0;
        // Play_Init, after Letterbox_Init: the flash (TransitionFade_Init, _SetType(FADE_FLASH),
        // _SetColor(RGBA8(160, 160, 160, 255)), _Start: clear).
        play.transition_fade_flash = crate::transition::TransitionFade::default();
        play.transition_fade_flash.set_type(crate::transition::TRANS_INSTANCE_TYPE_FADE_FLASH);
        play.transition_fade_flash.set_color(crate::transition::rgba8(160, 160, 160, 255));
        play.transition_fade_flash.start();
        // envCtx->timeSeqState = TIMESEQ_DAY_BGM (z_kankyo.c:292).
        play.time_seq_state = crate::audio::scene::TIMESEQ_DAY_BGM;
        play.cs_ctx.npc_actions = [None; 10];
        // Interface_Init (Interface_SetSceneRestrictions comes later in Play_Init; nothing reads
        // the restrictions between).
        play.interface_ctx = crate::interface::InterfaceContext::init(&mut play.save, assets.hud_restrictions.get(&scene_id).copied(), scene_id);
        // Interface_Init's Map_Init (Room_SetupFirstRoom has set roomCtx.curRoom.num).
        play.map_init();
        // After Interface_Init: a new day's count, or the night's (crate::clock).
        play.play_init_next_day_time();

        // Actor_InitContext: the scene's saved flags, then Player.
        let saved = play.save.scene_flags(scene_id);
        play.flags = crate::spawn::SceneFlags { chest: saved.chest, swch: saved.swch, clear: saved.clear, collect: saved.collect, ..Default::default() };
        // func_8002FA60: Farore's Wind's point.
        play.farores_wind_init();
        let p = play.actor_spawn_entry(&link_entry).map_err(|e| anyhow::anyhow!("spawning Player: {e:?}"))?;
        play.player = Some(p);
        // Player_Init's title card: on a fresh entry (no respawn), the scene's place name if it
        // has one and the entrance shows it (not in a cutscene layer; the Dodongo's Cavern and the
        // night shop only once seen).
        play.title_ctx.init();
        if play.save.respawn_flag == 0 || play.save.respawn_flag < -1 {
            let title = play.title_file();
            if !title.is_empty() && play.save.show_title_card {
                let shows = t.entrance(play.save.entrance_index as usize + play.save.scene_layer).is_some_and(|e| e.title_card);
                if play.save.scene_layer <= 3 && shows {
                    play.title_ctx.init_place_name(&title, 160, 120, 144, 24, 20);
                }
            }
            play.save.show_title_card = true;
        }
        // The end of Player_Init: the sound the entrance left (a door's), at Player.
        if play.save.entrance_sound != 0 {
            let id = play.save.entrance_sound;
            play.audio.play_sfx_at_pos(crate::audio::sfx::SfxPos::Actor(p), id);
            play.save.entrance_sound = 0;
        }
        // Player_Init's last call: Map_SavePlayerInitialInfo.
        play.map_save_player_initial_info();
        // Attention_Init (Actor_InitContext's, once Player is in): Navi's point at Player.
        if let Some(a) = play.actors.actor(p).cloned() {
            let eye = play.game_camera.eye;
            play.target_ctx.attention_init(&a, eye);
        }
        play.spawn = (Vec3::new(link_entry.pos[0] as f32, link_entry.pos[1] as f32, link_entry.pos[2] as f32), link_entry.rot[1]);
        while !play.room_finish_load() {}
        // Camera_InitDataUsingPlayer (with Camera_OverwriteStateFlags's 0xFF from earlier in Play_Init), then
        // Camera_RequestMode(NORMAL), and Player's start bg camera (params & 0xFF).
        play.reset_cameras();
        // Camera_Init's and Camera_InitDataUsingPlayer' shared state (sNextUID carries over).
        play.cam_globals = crate::camera::CameraGlobals { next_uid: play.cam_globals.next_uid, ..crate::camera::CameraGlobals::main_init() };
        play.game_camera.change_mode(&play.data.camera, crate::camera::CAM_MODE_NORMAL);
        play.view = crate::camera::CamView::new(play.game_camera.eye, play.game_camera.at, play.game_camera.fov);
        play.camera_sfx();
        let start_bg_cam = play.actors.actor(p).map(|a| a.params as u16 & 0xFF).unwrap_or(0xFF);
        if start_bg_cam != 0xFF {
            play.game_camera.change_bg_cam_index(&play.data.camera, &play.col, start_bg_cam as i32);
        }
        play.scene_cam_type = ld.scene_cam_type;
        crate::kaleido::world_map::scene_command_misc_settings(&mut play.save, play.scene_id, ld.world_map_area);
        play.viewpoint = match ld.scene_cam_type {
            crate::scene::SCENE_CAM_TYPE_FIXED_TOGGLE_VIEWPOINT => crate::play::VIEWPOINT_PIVOT,
            crate::scene::SCENE_CAM_TYPE_FIXED_SHOP_VIEWPOINT => crate::play::VIEWPOINT_LOCKED,
            _ => crate::play::VIEWPOINT_NONE,
        };
        // Environment_PlaySceneSequence, after Interface_SetSceneRestrictions (Interface_Init
        // above), then the save's record of what plays.
        play.environment_play_scene_sequence();
        play.save.seq_id = play.sequence_ctx.seq_id;
        play.save.nature_ambience_id = play.sequence_ctx.nature_ambience_id;
        // Actor_InitPlayerHorse: the adult's horse (crate::horse), before respawnFlag is cleared.
        crate::horse::horse_init_player_horse(&mut play);
        for h in play.actors.all() {
            if let Some(a) = play.actors.get_mut(h) {
                a.animation_update();
            }
        }
        play.save.respawn_flag = 0;
        play.reset_blending();
        Ok(play)
    }

    /// Ends this play state and runs `Play_Init` for `save.entrance_index` in its place, keeping
    /// the save, the pad, the camera choice and the debug switches.
    pub(crate) fn reinit(&mut self) {
        self.next_game_state(NextGameState::Play);
    }

    /// Ends this state (`Play_Destroy`; the file select's `FileSelect_Destroy` does nothing) and
    /// inits `state` in its place, as `reinit`.    ///
    /// A project has no title screen: where the original goes to it (after "Continue?", "No"), this
    /// state stays, and says so (`given_up`).
    pub(crate) fn next_game_state(&mut self, state: NextGameState) {
        let Some(assets) = self.assets.clone() else { return };
        if state == NextGameState::TitleSetup || (state == NextGameState::Play && self.save.entrance_index == crate::save::ENTR_LOAD_OPENING) {
            self.given_up = true;
            return;
        }
        if self.file_select.is_none() {
            self.play_destroy();
        }
        let audio = std::mem::take(&mut self.audio);
        let fallback = audio.clone();
        let side = self.audio_side.take();
        let mut save = self.save.clone();
        // Play_Update: horseback archery's scene is left: it's over.
        if state == NextGameState::Play && save.minigame_state == 1 {
            save.minigame_state = 3;
        }
        let (data, rules) = (self.data.clone(), self.rules.clone());
        let since = std::time::Instant::now();
        let next = match state {
            NextGameState::FileSelect => Ok(PlayState::file_select_init(assets, data, rules, save, std::mem::take(&mut self.sram), audio)),
            NextGameState::Play | NextGameState::TitleSetup => PlayState::play_init_knowing(assets, data, rules, save, audio, self.env_statics.weather_mode, self.facts.clone()),
        };
        log::info!("{state:?} ready in {:.0?}", since.elapsed());
        match next {
            Ok(mut next) => {
                // Until the new state's first frame runs, the screen keeps the fade-out this
                // one finished on.
                next.pre_update_fill = self.screen_fill();
                next.pad = std::mem::take(&mut self.pad);
                next.debug = self.debug;
                next.scene_changes = self.scene_changes + 1;
                if next.camera_kind != self.camera_kind {
                    next.toggle_camera();
                }
                next.respawn_player = self.respawn_player;
                next.audio_side = side;
                // z_demo.c's statics and sNextUID are the code segment's: they carry over.
                next.demo = crate::cutscene::DemoStatics { use_cutscene_cam: next.demo.use_cutscene_cam, ..self.demo };
                next.cam_globals.next_uid = self.cam_globals.next_uid;
                next.onepoint = std::mem::replace(&mut self.onepoint, crate::onepoint::OnePointStatics::new(&Default::default()));
                // So is sQuakeRequests, which Play_Init's Quake_Init clears.
                next.quake = self.quake;
                next.quake.quake_init();
                // So are Scene_DrawConfigJabuJabu's statics.
                if let (Some(n), Some(s)) = (&mut next.scene, &self.scene) {
                    n.draw.jabu = s.draw.jabu;
                }
                // gWeatherMode is z_kankyo.c's: the file select keeps it, Environment_Init has
                // settled it already.
                if next.file_select.is_some() {
                    next.env_statics.weather_mode = self.env_statics.weather_mode;
                }
                // R_TRANS_FADE_FLASH_ALPHA_STEP is a debug register (gRegEditor's), and so are
                // MREG(64) to MREG(68).
                next.trans_fade_flash_alpha_step = self.trans_fade_flash_alpha_step;
                next.mreg_fill = self.mreg_fill;
                // Interface_Draw's timer statics and sEnvHazardActive are z_parameter.c's.
                next.interface_ctx.timers = self.interface_ctx.timers;
                // So are the magic meter's border statics.
                next.interface_ctx.magic = self.interface_ctx.magic;
                // The cartridge's SRAM outlives the game states (FileSelect_Init has it already).
                if next.file_select.is_none() {
                    next.sram = std::mem::take(&mut self.sram);
                }
                *self = next;
            }
            Err(e) => {
                log::error!("Play_Init for entrance {:#x}: {e:#}", self.save.entrance_index);
                self.audio = fallback;
                self.audio_side = side;
                self.transition = TransitionState::default();
            }
        }
    }

    /// `Play_Destroy`, but for what a Rust value drops by itself.
    fn play_destroy(&mut self) {
        // Play_Destroy (z_play.c:300-303): a new age's equips, while the old age is still
        // current (Player_Destroy makes linkAgeOnLoad the age as the actors go, below).
        let age = if self.save.adult { crate::save::LINK_AGE_ADULT } else { crate::save::LINK_AGE_CHILD };
        if age != self.link_age_on_load {
            log::info!("Play_Destroy: linkAge {age} -> {}: Inventory_SwapAgeEquipment", self.link_age_on_load);
            self.save.inventory_swap_age_equipment();
            self.player_set_equipment_data();
        }
        // Play_Destroy → Actor_CleanupContext (func_80031C3C): every actor deleted, category by
        // category, each list from its head (Actor_Delete: its sounds stopped, its destroy run,
        // so a destroy's flags are kept, as Bg_Relay_Objects' EVENTCHKINF_65); then
        // Play_SaveSceneFlags.
        for cat in 0..crate::actor_ctx::ACTORCAT_MAX {
            while let Some(&h) = self.actors.category(cat).first() {
                self.audio.stop_sfx_by_pos(crate::audio::sfx::SfxPos::Actor(h));
                self.delete_actor(h);
            }
        }
        // Actor_CleanupContext's func_80030488.
        self.farores_wind_destroy();
        self.save_scene_flags();
        // Interface_Destroy: Map_Destroy.
        self.map_destroy();
    }

    /// The overworld editor's live reload of a custom level entered by `Play_Init`: its records
    /// were just rewritten, so `Play_Init` runs again for `entrance` in this play state's place,
    /// as `reinit` does for a scene change (the save, the audio and its sequence, the pad and the
    /// debug switches kept), with no transition and no respawn. The actors start over.
    pub fn reload_scene(&mut self, entrance: u16) {
        self.save.entrance_index = entrance;
        self.save.respawn_flag = 0;
        self.save.next_transition_type = crate::transition::TRANS_TYPE_INSTANT;
        self.transition = TransitionState::default();
        self.reinit();
    }

    /// The console's reset, as the port stands it in (the window's F5, a scripted run's
    /// `Task::Reset`): the title screen and the file select load `file` (1 to 3; file 1 by the
    /// map select's `map_select_entrance`) from this play state's SRAM
    /// (`crate::file_select::load_game`), and `Play_Init` runs on it in this one's place. The
    /// SRAM, the pad, the camera choice and the debug switches are kept; nothing is saved
    /// (no `Play_SaveSceneFlags`: a reset isn't a scene change). The audio's game side carries
    /// on, as `reinit` keeps it.
    pub fn console_reset(&mut self, file: usize, map_select_entrance: Option<u16>) -> Result<()> {
        let assets = self.assets.clone().context("the reset needs a play state entered by Play_Init")?;
        let mut sram = std::mem::take(&mut self.sram);
        let save = match crate::file_select::load_game(&mut sram, file, map_select_entrance) {
            Ok(s) => s,
            Err(e) => {
                self.sram = sram;
                return Err(e.into());
            }
        };
        let mut audio = std::mem::take(&mut self.audio);
        // Sram_OpenSave's scarecrows' songs.
        audio.ocarina.sram_open_save_scarecrow_songs(&save);
        let fallback = audio.clone();
        let side = self.audio_side.take();
        match PlayState::play_init_with(assets, self.data.clone(), self.rules.clone(), save, audio) {
            Ok(mut next) => {
                next.pad = std::mem::take(&mut self.pad);
                next.debug = self.debug;
                next.scene_changes = self.scene_changes + 1;
                if next.camera_kind != self.camera_kind {
                    next.toggle_camera();
                }
                next.respawn_player = self.respawn_player;
                next.audio_side = side;
                next.sram = sram;
                *self = next;
                Ok(())
            }
            Err(e) => {
                self.audio = fallback;
                self.audio_side = side;
                self.sram = sram;
                Err(e)
            }
        }
    }

    /// `Play_SaveSceneFlags`: the scene's chest, switch, clear and collectible flags into the
    /// save, for the next visit.
    pub fn save_scene_flags(&mut self) {
        let f = self.flags;
        if let Some(s) = self.save.scene_flags.get_mut(self.scene_id as usize) {
            s.chest = f.chest;
            s.swch = f.swch;
            s.clear = f.clear;
            s.collect = f.collect;
        }
    }

    /// `Room_RequestNewRoom`.
    pub fn room_request(&mut self, num: i8) -> bool {
        self.room_ctx.request(num)
    }

    /// `Room_ProcessRoomRequest`: finishes a room load: the room's header, then the transition actors.
    /// True when no load is in flight.
    pub fn room_finish_load(&mut self) -> bool {
        if self.room_ctx.status != 1 {
            return true;
        }
        self.room_ctx.status = 0;
        self.room_ctx.cur.loaded = true;
        // The new room's file over its buffer's RAM: only the other buffer's room keeps what was
        // written into it.
        let other = self.room_ctx.prev.num;
        let keep = if other != self.room_ctx.cur.num { vec![other] } else { Vec::new() };
        self.room_ram.keep_only(&keep);
        self.execute_room_commands();
        // Player_SetBootData(play, GET_PLAYER(play)).
        let (data, room_type) = (self.data.clone(), self.room_ctx.cur.behavior_type1);
        if let Some(p) = self.player.and_then(|h| self.actors.get_mut(h)).and_then(|p| p.as_player_mut()) {
            p.set_boot_data(&data, room_type);
        }
        self.place_links();
        true
    }

    /// `Scene_ExecuteCommands` on the current room's header.
    fn execute_room_commands(&mut self) {
        let Some(room) = self.scene.as_ref().and_then(|s| s.room(self.room_ctx.cur.num)).cloned() else { return };
        // SCENE_CMD_ID_ROOM_BEHAVIOR (Scene_CommandRoomBehavior), _ECHO_SETTINGS.
        let cur = &mut self.room_ctx.cur;
        cur.behavior_type1 = room.behavior[0];
        cur.behavior_type2 = room.behavior[1];
        cur.lens_mode = room.lens_mode;
        self.msg_ctx.disable_warp_songs = room.disable_warp_songs as i16;
        cur.echo = room.echo;
        // SCENE_CMD_ID_SKYBOX_DISABLES, _TIME_SETTINGS (crate::clock).
        self.env_ctx.skybox_disabled = room.skybox_disabled;
        self.env_ctx.sun_moon_disabled = room.sun_moon_disabled;
        if let Some(t) = room.time {
            self.scene_command_time_settings(t);
        }
        // SCENE_CMD_ID_WIND_SETTINGS (Scene_CommandWindSettings).
        if let Some((dir, speed)) = room.wind {
            self.env_ctx.wind_direction = dir.map(|d| d as i16);
            self.env_ctx.wind_speed = speed as f32;
        }
        // SCENE_CMD_ID_ACTOR_LIST: spawned by the next Actor_UpdateAll.
        self.setup_actors = room.actors.clone();
        // SCENE_CMD_ID_OBJECT_LIST.
        if self.object_ctx.command_object_list(&room.objects) {
            self.kill_actors_without_objects();
        }
        // BgCheck_GetWaterSurface reads roomCtx.curRoom.num.
        self.col.water_room = self.room_ctx.cur.num.max(0) as u32;
    }

    /// `Room_FinishRoomChange`: Player is through: the previous room goes, and with it the actors
    /// that were only in it; the transition actors of the new pair spawn.
    pub fn room_change_done(&mut self) {
        self.room_ctx.prev = Room::EMPTY;
        self.room_ram.keep_only(&[self.room_ctx.cur.num]);
        self.kill_actors_outside_rooms();
        self.place_links();
        self.col.water_room = self.room_ctx.cur.num.max(0) as u32;
        // Map_InitRoomData, then Map_SavePlayerInitialInfo outside SCENE_HYRULE_FIELD .. SCENE_LON_LON_RANCH;
        // Audio_SetEnvReverb.
        let room = self.room_ctx.cur.num as i16;
        self.map_init_room_data(room);
        if crate::map::room_change_saves_initial_info(self.scene_id) {
            self.map_save_player_initial_info();
        }
        let echo = self.room_ctx.cur.echo as i8;
        self.audio.set_env_reverb(echo);
    }

    /// `Play_SetupRespawnPoint`.
    pub fn setup_respawn_point(&mut self, mode: usize, params: i16) {
        if let Some(pv) = self.player_view() {
            self.with_io(|io| io.setup_respawn_point(mode, params, pv.pos, pv.shape_yaw));
        }
    }

    /// `Play_TriggerVoidOut`.
    pub fn trigger_void_out(&mut self) {
        self.with_io(|io| io.trigger_void_out());
    }

    /// `Play_TriggerRespawn`.
    pub fn trigger_respawn(&mut self) {
        if let Some(pv) = self.player_view() {
            self.with_io(|io| io.trigger_respawn(pv.pos, pv.shape_yaw));
        }
    }

    /// `play->exitList`: the entrance the ground of each number leads to, or `EXIT_NOWHERE`.
    pub fn exit_list(&self) -> &[u16] {
        self.assets.as_ref().and_then(|a| a.exits.get(&self.scene_id)).map_or(&[], Vec::as_slice)
    }

    /// `play->pathList` (`Scene_CommandPathList`); empty without a scene from the pack.
    pub fn setup_path_list(&self) -> &[crate::scene::Path] {
        self.scene.as_ref().map(|s| s.layer_data().paths.as_slice()).unwrap_or(&[])
    }

    /// `Play_SetupTransition`: which mode the type starts in.
    fn setup_transition(&mut self, ty: u8) {
        let tr = &mut self.transition;
        tr.ctx_type = ty;
        tr.mode = if is_instance_type(ty) {
            TRANS_MODE_INSTANCE_INIT
        } else {
            match ty {
                TRANS_TYPE_FILL_WHITE2 | TRANS_TYPE_FILL_WHITE => TRANS_MODE_FILL_WHITE_INIT,
                TRANS_TYPE_INSTANT => TRANS_MODE_INSTANT,
                TRANS_TYPE_FILL_BROWN => TRANS_MODE_FILL_BROWN_INIT,
                TRANS_TYPE_SANDSTORM_PERSIST => TRANS_MODE_SANDSTORM_INIT,
                TRANS_TYPE_SANDSTORM_END => TRANS_MODE_SANDSTORM_END_INIT,
                TRANS_TYPE_CS_BLACK_FILL => TRANS_MODE_CS_BLACK_FILL_INIT,
                _ => TRANS_MODE_INSTANCE_INIT,
            }
        };
    }

    /// The scene ends: `SET_NEXT_GAMESTATE(Play_Init)` with the next entrance.
    fn end_scene(&mut self) {
        self.save.entrance_index = self.transition.next_entrance_index;
        self.next_state = Some(NextGameState::Play);
    }

    /// The transition part of `Play_Update`, before the frame's actors update.
    pub(crate) fn update_transition(&mut self) {
        if self.transition.mode == TRANS_MODE_OFF && self.transition.trigger != TRANS_TRIGGER_OFF {
            self.transition.mode = TRANS_MODE_SETUP;
        }
        if self.transition.mode == TRANS_MODE_OFF {
            return;
        }
        if self.transition.mode == TRANS_MODE_SETUP {
            if self.transition.trigger != TRANS_TRIGGER_END {
                // The HUD fades out as the scene ends.
                crate::interface::change_alpha(&mut self.save, crate::interface::HUD_VISIBILITY_NOTHING);
                // SCENE_LAYER_CHILD_DAY.
                let mut scene_layer = 0;
                if self.save.cutscene_index >= 0xFFF0 {
                    scene_layer = crate::scene::SCENE_LAYER_CUTSCENE_FIRST + (self.save.cutscene_index as usize & 0xF);
                }
                // fade out bgm if "continue bgm" flag is not set
                let continue_bgm = self
                    .assets
                    .as_ref()
                    .and_then(|a| a.scenes.entrance(self.transition.next_entrance_index as usize + scene_layer))
                    .is_some_and(|e| e.continue_bgm);
                if !continue_bgm {
                    log::debug!("Sound initialized. 111");
                    if self.transition.ty < TRANS_TYPE_MAX && !self.environment_is_forced_sequence_disabled() {
                        log::debug!("Sound initialized. 222");
                        self.audio.func_800f6964(0x14);
                        self.save.seq_id = crate::audio::NA_BGM_DISABLED as u8;
                        self.save.nature_ambience_id = crate::audio::NATURE_ID_DISABLED;
                    }
                }
            }
            self.setup_transition(self.transition.ty);
        }
        match self.transition.mode {
            TRANS_MODE_INSTANCE_INIT => {
                let ty = self.transition.ctx_type;
                // transitionCtx.init; a circle's setType(transitionType | TC_SET_PARAMS).
                let mut circle = crate::transition::is_circle_type(ty).then(crate::transition::TransitionCircle::init);
                if let Some(c) = &mut circle {
                    c.set_type(ty as i32 | crate::transition::TC_SET_PARAMS);
                }
                self.save.trans_wipe_speed = if ty == TRANS_TYPE_WIPE_FAST { 28 } else { 14 };
                self.save.trans_fade_duration = match ty {
                    TRANS_TYPE_FADE_BLACK_FAST | TRANS_TYPE_FADE_WHITE_FAST => 20,
                    TRANS_TYPE_FADE_BLACK_SLOW | TRANS_TYPE_FADE_WHITE_SLOW => 150,
                    TRANS_TYPE_FADE_WHITE_INSTANT => 2,
                    _ => 60,
                };
                let tr = &mut self.transition;
                let color = match ty {
                    TRANS_TYPE_FADE_WHITE | TRANS_TYPE_FADE_WHITE_FAST | TRANS_TYPE_FADE_WHITE_SLOW | TRANS_TYPE_FADE_WHITE_CS_DELAYED | TRANS_TYPE_FADE_WHITE_INSTANT => {
                        rgba8(160, 160, 160, 255)
                    }
                    TRANS_TYPE_FADE_GREEN => rgba8(140, 140, 100, 255),
                    TRANS_TYPE_FADE_BLUE => rgba8(70, 100, 110, 255),
                    _ => rgba8(0, 0, 0, 0),
                };
                tr.fade = TransitionFade::default();
                let fill_type = if tr.trigger == TRANS_TRIGGER_END { crate::transition::TRANS_INSTANCE_TYPE_FILL_OUT } else { crate::transition::TRANS_INSTANCE_TYPE_FILL_IN };
                let mut sfx = None;
                if let Some(c) = &mut circle {
                    // setColor and setUnkColor (TransitionCircle_Start picks its own colour).
                    c.set_color(color);
                    c.set_unk_color(color);
                    c.set_type(fill_type);
                    sfx = c.start();
                } else {
                    tr.fade.set_color(color);
                    tr.fade.set_type(fill_type);
                    tr.fade.start();
                }
                tr.circle = circle;
                // TRANS_TYPE_FADE_WHITE_CS_DELAYED waits, covering the screen, until a script's
                // cutsceneTransitionControl lets it run (its TRANSITION_FX 9).
                tr.mode = if ty == TRANS_TYPE_FADE_WHITE_CS_DELAYED { TRANS_MODE_INSTANCE_WAIT } else { TRANS_MODE_INSTANCE_RUNNING };
                if let Some(id) = sfx {
                    self.audio.play_sfx_centered(id);
                }
            }
            TRANS_MODE_INSTANCE_WAIT => {
                if self.save.cutscene_transition_control != 0 {
                    self.transition.mode = TRANS_MODE_INSTANCE_RUNNING;
                }
            }
            TRANS_MODE_INSTANCE_RUNNING => {
                let done = match &self.transition.circle {
                    Some(c) => c.is_done,
                    None => self.transition.fade.is_done,
                };
                if done {
                    if self.transition.trigger != TRANS_TRIGGER_END {
                        // (The title screen's Start: En_Mag.) Only an instance's end asks.
                        if self.save.game_mode == crate::save::GAMEMODE_FILE_SELECT {
                            self.next_state = Some(NextGameState::FileSelect);
                        } else {
                            self.end_scene();
                        }
                    } else {
                        self.transition.mode = TRANS_MODE_OFF;
                    }
                    self.transition.trigger = TRANS_TRIGGER_OFF;
                } else if let Some(c) = &mut self.transition.circle {
                    if let Some(id) = c.update(R_UPDATE_RATE as i32) {
                        self.audio.play_sfx_centered(id);
                    }
                } else {
                    let d = self.save.trans_fade_duration;
                    self.transition.fade.update(R_UPDATE_RATE, d, &mut self.trans_fade_flash_alpha_step);
                }
            }
            _ => {}
        }
        // The transitions Play_Update runs itself.
        let tr = &mut self.transition;
        match tr.mode {
            TRANS_MODE_FILL_WHITE_INIT | TRANS_MODE_FILL_BROWN_INIT => {
                tr.fill_timer = 0;
                let rgb = if tr.mode == TRANS_MODE_FILL_WHITE_INIT { [160, 160, 160] } else { [170, 160, 150] };
                if tr.trigger != TRANS_TRIGGER_END {
                    tr.screen_fill = Some([rgb[0], rgb[1], rgb[2], 0]);
                    tr.mode = TRANS_MODE_FILL_IN;
                } else {
                    tr.screen_fill = Some([rgb[0], rgb[1], rgb[2], 255]);
                    tr.mode = TRANS_MODE_FILL_OUT;
                }
            }
            TRANS_MODE_FILL_IN => {
                if let Some(f) = &mut tr.screen_fill {
                    f[3] = ((tr.fill_timer as f32 / 20.0) * 255.0) as u8;
                }
                if tr.fill_timer >= 20 {
                    tr.trigger = TRANS_TRIGGER_OFF;
                    tr.mode = TRANS_MODE_OFF;
                    self.end_scene();
                } else {
                    tr.fill_timer += 1;
                }
            }
            TRANS_MODE_FILL_OUT => {
                if let Some(f) = &mut tr.screen_fill {
                    f[3] = ((1.0 - tr.fill_timer as f32 / 20.0) * 255.0) as u8;
                }
                if tr.fill_timer >= 20 {
                    tr.trigger = TRANS_TRIGGER_OFF;
                    tr.mode = TRANS_MODE_OFF;
                    tr.screen_fill = None;
                } else {
                    tr.fill_timer += 1;
                }
            }
            TRANS_MODE_CS_BLACK_FILL_INIT => {
                tr.fill_timer = 0;
                tr.screen_fill = Some([0, 0, 0, 255]);
                tr.mode = TRANS_MODE_CS_BLACK_FILL;
            }
            TRANS_MODE_CS_BLACK_FILL => {
                // The script's TRANSITION_FX 12 lowers cutsceneTransitionControl from 255; the
                // fill follows it, and the transition ends at 100 or less, the fill left as it is.
                let c = self.save.cutscene_transition_control;
                if c != 0 {
                    if let Some(f) = &mut tr.screen_fill {
                        f[3] = c;
                    }
                    if c <= 100 {
                        tr.trigger = TRANS_TRIGGER_OFF;
                        tr.mode = TRANS_MODE_OFF;
                    }
                }
            }
            // The desert's sand (crate::sandstorm): over the screen, then the scene ends; arriving, it
            // thins to the wasteland's storm (the transition over once primA is under 110).
            TRANS_MODE_SANDSTORM_INIT => {
                if tr.trigger != TRANS_TRIGGER_END {
                    self.env_ctx.sandstorm_state = SANDSTORM_FILL;
                } else {
                    self.env_ctx.sandstorm_state = SANDSTORM_UNFILL;
                    self.env_ctx.sandstorm_prim_a = 255;
                    self.env_ctx.sandstorm_env_a = 255;
                }
                tr.mode = TRANS_MODE_SANDSTORM;
            }
            TRANS_MODE_SANDSTORM => {
                self.audio.play_sfx_centered(NA_SE_EV_SAND_STORM - SFX_FLAG);
                if tr.trigger == TRANS_TRIGGER_END {
                    if self.env_ctx.sandstorm_prim_a < 110 {
                        tr.trigger = TRANS_TRIGGER_OFF;
                        tr.mode = TRANS_MODE_OFF;
                    }
                } else if self.env_ctx.sandstorm_env_a == 255 {
                    tr.trigger = TRANS_TRIGGER_OFF;
                    tr.mode = TRANS_MODE_OFF;
                    self.end_scene();
                }
            }
            // The other: the same leaving; arriving, it clears.
            TRANS_MODE_SANDSTORM_END_INIT => {
                if tr.trigger == TRANS_TRIGGER_END {
                    self.env_ctx.sandstorm_state = SANDSTORM_DISSIPATE;
                    self.env_ctx.sandstorm_prim_a = 255;
                    self.env_ctx.sandstorm_env_a = 255;
                    tr.mode = TRANS_MODE_SANDSTORM_END;
                } else {
                    tr.mode = TRANS_MODE_SANDSTORM_INIT;
                }
            }
            TRANS_MODE_SANDSTORM_END => {
                self.audio.play_sfx_centered(NA_SE_EV_SAND_STORM - SFX_FLAG);
                if tr.trigger == TRANS_TRIGGER_END && self.env_ctx.sandstorm_prim_a == 0 {
                    tr.trigger = TRANS_TRIGGER_OFF;
                    tr.mode = TRANS_MODE_OFF;
                }
            }
            TRANS_MODE_INSTANT => {
                let leaving = tr.trigger != TRANS_TRIGGER_END;
                tr.trigger = TRANS_TRIGGER_OFF;
                tr.mode = TRANS_MODE_OFF;
                if leaving {
                    self.end_scene();
                }
            }
            _ => {}
        }
    }

    /// What covers the screen this frame: `Play_Draw` draws the environment's fill
    /// (`envCtx.fillScreen`, a cutscene's `TRANSITION_FX`), and the transition's fade and the
    /// flash over it, as one fill (two full-screen blends compose into one).
    pub fn screen_fill(&self) -> Option<[u8; 4]> {
        if self.file_select.is_some() {
            return self.file_select_fill();
        }
        let tr = &self.transition;
        // A state from Play_Init that hasn't run a frame yet: its fade starts in its first
        // Play_Update, and until then the screen is still what the last state left.
        if !self.updated && tr.trigger != TRANS_TRIGGER_OFF {
            return self.pre_update_fill;
        }
        let env = self.env_fills();
        let fade = self.transition_fills();
        match (env, fade) {
            (Some(e), Some(f)) => Some(compose_fill(e, f)),
            (e, f) => f.or(e),
        }
    }
}

impl PlayState {
    /// The fills as `Play_Draw` draws them: the cutscene's (`envCtx.fillScreen`,
    /// `Environment_FillScreen(.., FILL_SCREEN_OPA | FILL_SCREEN_XLU)`: at the end of both the OPA
    /// and the XLU lists, so the opaque scene takes it twice) and the transition's with the flash
    /// over it (at the start of `OVERLAY_DISP`, under the HUD and the message box).
    /// `(cutscene, transition)`.
    pub fn draw_fills(&self) -> (Option<[u8; 4]>, Option<[u8; 4]>) {
        let tr = &self.transition;
        if !self.updated && tr.trigger != TRANS_TRIGGER_OFF {
            return (None, self.pre_update_fill);
        }
        (self.env_fills(), self.transition_fills())
    }

    /// `Play_Draw`'s fills after the actors, in the OPA and XLU lists, as one fill: `MREG(64)`'s
    /// (`mreg_fill`), then `envCtx.fillScreen`'s over it.
    fn env_fills(&self) -> Option<[u8; 4]> {
        let m = self.mreg_fill;
        let mreg = (m[0] != 0).then(|| [m[1] as u8, m[2] as u8, m[3] as u8, m[4] as u8]).filter(|f| f[3] > 0);
        let env = self.lids().or(self.transition.screen_fill).filter(|f| f[3] > 0);
        match (mreg, env) {
            (Some(b), Some(t)) => Some(compose_fill(b, t)),
            (b, t) => t.or(b),
        }
    }

    /// What `Play_Draw` draws at the start of `OVERLAY_DISP`, as one fill: the transition's fade
    /// (while an instance runs), then the flash (`TransitionFade_Draw(&this->transitionFadeFlash)`,
    /// whatever the transition).
    fn transition_fills(&self) -> Option<[u8; 4]> {
        let tr = &self.transition;
        let fade = (tr.mode == TRANS_MODE_INSTANCE_RUNNING || tr.mode == TRANS_MODE_INSTANCE_INIT || tr.mode == TRANS_MODE_INSTANCE_WAIT).then(|| tr.fade.fill()).flatten();
        // A circle is a mesh (`circle_draw_cmd`), but one shut (`texY` 0) covers the screen in its
        // colour: what a new state shows until its first frame.
        let fade = fade.or_else(|| tr.circle.filter(|c| c.direction == crate::transition::TRANS_CIRCLE_DIR_IN && c.is_done && c.tex_y == 0).map(|c| c.color));
        match (fade, self.transition_fade_flash.fill()) {
            (Some(f), Some(flash)) => Some(compose_fill(f, flash)),
            (f, flash) => flash.or(f),
        }
    }
}

impl PlayState {
    /// `TransitionCircle_Draw` (`Play_Draw`'s cover elements, while the instance runs or waits,
    /// or for a type of 56 on): the circle's mesh in its own view, for the pause pass
    /// (`eng_gfx::DrawLists::pause`, with `transition::CIRCLE_VIEW`).
    pub fn circle_draw_cmd(&self) -> Option<eng_gfx::DrawCmd> {
        let tr = &self.transition;
        let c = tr.circle?;
        if !(tr.mode == TRANS_MODE_INSTANCE_RUNNING || tr.mode == TRANS_MODE_INSTANCE_WAIT || tr.ctx_type >= TRANS_TYPE_MAX) {
            return None;
        }
        let key = eng_gfx::MeshKey::named(crate::pack::keys::bake(&c.bake()));
        Some(eng_gfx::DrawCmd { mesh: key, transform: crate::transition::TransitionCircle::transform(), bones: Vec::new(), params: eng_gfx::DrawParams { segments: Some(c.segment_values()), ..Default::default() } })
    }
}

/// `top` blended over `bottom`, both full-screen fills, as one fill: the same pixels as drawing
/// `bottom` then `top`.
pub(crate) fn compose_fill(bottom: [u8; 4], top: [u8; 4]) -> [u8; 4] {
    let (ab, at) = (bottom[3] as f32 / 255.0, top[3] as f32 / 255.0);
    let a = at + ab * (1.0 - at);
    if a <= 0.0 {
        return [0, 0, 0, 0];
    }
    let c = |k: usize| ((top[k] as f32 * at + bottom[k] as f32 * ab * (1.0 - at)) / a).round() as u8;
    [c(0), c(1), c(2), (a * 255.0).round() as u8]
}

#[cfg(test)]
mod tests {
    use super::compose_fill;

    #[test]
    fn a_fade_over_the_cutscenes_fill_covers_as_both_drawn() {
        // A full fill stays full whatever fades over it (the nightmare's black under the
        // entrance's FADE_BLACK_FAST).
        assert_eq!(compose_fill([0, 0, 0, 255], [0, 0, 0, 26]), [0, 0, 0, 255]);
        // Half over half: 1 - 0.5 * 0.5 of the scene covered.
        assert_eq!(compose_fill([0, 0, 0, 128], [0, 0, 0, 128]), [0, 0, 0, 192]);
        // White over black, both opaque: the white.
        assert_eq!(compose_fill([0, 0, 0, 255], [160, 160, 160, 255]), [160, 160, 160, 255]);
        assert_eq!(compose_fill([0, 0, 0, 0], [0, 0, 0, 0]), [0, 0, 0, 0]);
    }
}
