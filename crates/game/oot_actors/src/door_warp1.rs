//! `Door_Warp1` (`ovl_Door_Warp1/z_door_warp1.c`): the blue warp a boss leaves, and the warps
//! of the other kinds (the adult dungeons' crystal, the Sages', Ruto's, the coloured set pieces).
//!
//! The whole overlay is ported:
//! - **`WARP_DUNGEON_CHILD` (0)**, Queen Gohma's: it grows in (`DoorWarp1_WarpAppear`: the light
//!   rays and the ring to their size, `NA_SE_EV_WARP_HOLE`), then waits (`DoorWarp1_ChildWarpIdle`)
//!   until Link stands in it (within 60 across and 20 up or down): `NA_SE_EV_LINK_WARP`, one-point
//!   9703 (the camera round him), Link walking to its centre (`PLAYER_CSACTION_10`); then
//!   (`DoorWarp1_ChildWarpOut`) he floats up (his gravity 0.1 from 100 frames on), the rays fade
//!   and close in on him with its two lights, and 100 frames on: the Deku Tree's first time
//!   `EVENTCHKINF_07` and `_09`, the Kokiri Emerald (`Item_Give`), `ENTR_KOKIRI_FOREST_0` with
//!   cutscene 0xFFF1 (the Deku Tree's emerald, part 1); later `ENTR_KOKIRI_FOREST_11`; the slow
//!   white fade, white in. King Dodongo's room's: the first time `EVENTCHKINF_25`, the Goron's Ruby,
//!   `ENTR_DEATH_MOUNTAIN_TRAIL_0` with 0xFFF1 (`gDMTGoronRubyCs`); later
//!   `ENTR_DEATH_MOUNTAIN_TRAIL_5`. Barinade's room's, `ENTR_ZORAS_FOUNTAIN_0` (a plain warp: his
//!   cleared room's init spawns it once `EVENTCHKINF_37` is set).
//! - **`WARP_BLUE_RUTO` (5)**, Ruto's (`En_Ru1` type 0 spawns it under her in Barinade's room):
//!   grown in as the child's, it waits (`DoorWarp1_RutoWarpIdle`) until Ruto has set its
//!   `rutoWarpState` and Link stands in it: `ENTERED`, Link walking to its centre
//!   (`PLAYER_CSACTION_10`); when Ruto folds her arms (state 3, `func_80999EE0`) a sub camera at
//!   eye height (at the warp, from Link, fov 90), `TALKING` and her text 0x4022; the text closed
//!   (`func_80999FE4`): `NA_SE_EV_LINK_WARP`, one-point 9705, the sub camera copied into the
//!   one-point's and set waiting, `WARPING`; then (`DoorWarp1_RutoWarpOut`) Link floats up (his
//!   gravity 0.02 from 60 frames on) and 100 frames on: `EVENTCHKINF_37`, the Zora's Sapphire
//!   (`Item_Give`), `ENTR_ZORAS_FOUNTAIN_0` with `CS_INDEX_0` (`gZorasFountainSapphireCs`), the
//!   slow white fade (the next transition left as it is, unlike the child's warp).
//! - **`WARP_DESTINATION` (6)**, at a blue warp's arrival (Kokiri Forest's layer 5): killed at its
//!   init unless the entrance is an adult warp's arrival or a cutscene layer's, Link arrived by
//!   blue warp, and he's within 100; else it fades in and out over 80 frames
//!   (`DoorWarp1_Destination`).
//! - **`WARP_ORANGE` (8)**, the Great Fairy's (`Bg_Dy_Yoseizo`'s cues 19 to 21 spawn it, with
//!   `WARP_GREEN` and `WARP_RED`, at Link): the coloured warps' setup (no lights' colour, the
//!   rays low, `unk_194` 0.23 and `unk_198` 0.6) and `DoorWarp1_WarpAppear`'s short growth (the
//!   ring's width from -140 by 4 to -48, the rays' from -80 by 4 to 72, their alphas up), then
//!   `func_809998A4`: both alphas down (`Math_SmoothStepToF` by 0.1, 2 at most), the hole's sound
//!   while the rays show. Its rays are drawn with `warpAlpha` as the C's coloured cases have it.
//!
//! Its draw (`DoorWarp1_DrawWarp`) is `gWarpPortalDL` twice, a ring of 13 vertices at the warp
//! (segment 0x0A's matrix) joined to one raised and widened (segment 9's): the warp, then the
//! light rays; the textures scrolling (`Gfx_TwoTexScroll`). The matrices are the draw's bones
//! (`BakeSegment::Matrix`), its colours dynamic.
//!
//! - **`WARP_DUNGEON_ADULT` (-1)**, the adult bosses': the blue crystal (`gWarpCrystalSkel`,
//!   `DoorWarp1_DrawBlueCrystal`, unseen until he's in it) and the warp. It grows in to a tenth of
//!   the child's ring (`func_8099A3A4`: `scale` to 10), waits (`DoorWarp1_AdultWarpIdle`); Link in
//!   it: one-point 9704 (78 up, 200 before it), his walk to its centre; 20 frames on
//!   (`func_8099A508`) `NA_SE_EV_LINK_WARP`; then (`DoorWarp1_AdultWarpOut`) from 20 frames on he
//!   rises (gravity 0.014) to 35 above it (a child 45), from 50 on he turns, 40 a frame faster to
//!   4000; the crystal shows round him, turning; the room darkens to black over the last 100
//!   frames and is no longer drawn once the fog's near is under -300; a grey fill (160) comes in
//!   over 20 frames from 141; past 160 with no next cutscene, the way out by the boss room: the
//!   first time (`EVENTCHKINF_48`, `_49`, `_4A`; the Spirit and Shadow Medallions themselves) the
//!   medallion (`Item_Give`) and the Chamber of the Sages with its `chamberCutsceneNum` (the Fire
//!   Temple's: Kakariko with `CS_INDEX_3`), later the temple's door by Link's age; white fade out,
//!   the slow white in.
//! - **`WARP_CLEAR_FLAG` (1)**: waits for the room's temp clear flag (`DoorWarp1_AwaitClearFlag`),
//!   then `NA_BGM_BOSS_CLEAR` and 200 frames (`func_809995D4`: moved to (-98, 827, -3228) if Link
//!   is within 100), then as the child's.
//! - **`WARP_UNK_7` (7)**: at full size at once, its rays and warp to half (`func_8099B020`), the
//!   widths then closing.
//! - **`WARP_BLUE_CRYSTAL` (-2)**, the Chamber of the Sages' (layer 0): how Link arrives from an
//!   adult's warp: hung 55 above it in the crystal in a darkened room, let down as it lights and
//!   fades (`DoorWarp1_BlueCrystal`, `func_80999214`, `func_80999348`, `DoorWarp1_FloatPlayer`).
//! - **`WARP_PURPLE_CRYSTAL` (3)**, Zelda's: closing on her over 200 frames in the Temple of Time
//!   (`NA_SE_EV_SHUT_BY_CRYSTAL`), there at once elsewhere. Drawn with the materials' own
//!   highlight: `func_8002EB44`'s turning one (the eye by `play->state.frames`) isn't.
//!
//! Params (placed as `WARP_DESTINATION` at the blue warps' arrivals and as `WARP_BLUE_CRYSTAL` in
//! the Chamber of the Sages; the bosses, the Sages, Ruto
//! and Zelda spawn the others): `params` the whole (`DoorWarp1Type`: -2 `WARP_BLUE_CRYSTAL`, -1
//! `WARP_DUNGEON_ADULT`, 0 `WARP_DUNGEON_CHILD`, 1 `WARP_CLEAR_FLAG`, 2 `WARP_SAGES`, 3
//! `WARP_PURPLE_CRYSTAL`, 4 `WARP_YELLOW`, 5 `WARP_BLUE_RUTO`, 6 `WARP_DESTINATION`, 7
//! `WARP_UNK_7`, 8 `WARP_ORANGE`, 9 `WARP_GREEN`, 10 `WARP_RED`).
//! Flags: reads and sets EVENTCHKINF_07 and sets EVENTCHKINF_09 (Queen Gohma's warp, the first
//! time); reads and sets EVENTCHKINF_25 (King Dodongo's); sets EVENTCHKINF_37 (Ruto's warp: the
//! Zora's Sapphire); reads the room's temp clear flag (`WARP_CLEAR_FLAG`); reads and sets
//! EVENTCHKINF_48, `_49` and `_4A` (Phantom Ganon's, Volvagia's and Morpha's warps).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{smooth_step_to_f, step_to_f};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_BOSS_CLEAR, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::{CAM_ID_MAIN, CAM_STAT_ACTIVE, CAM_STAT_WAIT};
use oot_game::message::TEXT_STATE_NONE;
use oot_game::event_chk_inf;
use oot_game::lights::{LightInfo, LightNode};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::save::{EVENTCHKINF_07, EVENTCHKINF_09};
use oot_game::skelanime_std::{ANIMMODE_ONCE, ANIMTAPER_ACCEL, Anim, SkelAnimeStd};
use oot_game::sys_matrix::MtxF;

use crate::boss_goma::ACTOR_DOOR_WARP1;

const OBJECT: &str = "object_warp1";

/// `Door_Warp1_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_DOOR_WARP1, name: "Door_Warp1", category: ACTORCAT_ITEMACTION, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `this->actor.params`: the warp's type (`DoorWarp1Type`).
pub const TYPE: Field = Field::whole(
    "params",
    Kind::Named(&[
        (-2, "WARP_BLUE_CRYSTAL"),
        (-1, "WARP_DUNGEON_ADULT"),
        (0, "WARP_DUNGEON_CHILD"),
        (1, "WARP_CLEAR_FLAG"),
        (2, "WARP_SAGES"),
        (3, "WARP_PURPLE_CRYSTAL"),
        (4, "WARP_YELLOW"),
        (5, "WARP_BLUE_RUTO"),
        (6, "WARP_DESTINATION"),
        (7, "WARP_UNK_7"),
        (8, "WARP_ORANGE"),
        (9, "WARP_GREEN"),
        (10, "WARP_RED"),
    ]),
    "the warp: a boss's blue warp, the adult dungeons' crystal, the Sages', Ruto's, an arrival, the coloured set pieces",
);

/// Door_Warp1's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[
        FlagUse::new(event_chk_inf!(EVENTCHKINF_07)).reads().sets().note("Queen Gohma's warp: the first time"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_09)).sets().note("Queen Gohma's warp: the first time"),
        FlagUse::new(Flag::TempClear).reads().note("WARP_CLEAR_FLAG: appears once the room is cleared"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_25)).reads().sets().note("King Dodongo's warp: the first time the Goron's Ruby and the Ruby's cutscene"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_37)).sets().note("Ruto's warp (Barinade's room): the Zora's Sapphire and its cutscene"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_48", 0x48)).reads().sets().note("Phantom Ganon's warp"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_49", 0x49)).reads().sets().note("Volvagia's warp"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_4A", 0x4A)).reads().sets().note("Morpha's warp"),
    ],
    todo: false,
    objects: &[],
    texts: &[TextLine::new(0x4022).when("params", &[5]).cond("Ruto's warp: Link in it and Ruto's arms folded")],
};

/// `DoorWarp1Type`.
pub const WARP_BLUE_CRYSTAL: i16 = -2;
pub const WARP_DUNGEON_ADULT: i16 = -1;
pub const WARP_DUNGEON_CHILD: i16 = 0;
pub const WARP_CLEAR_FLAG: i16 = 1;
pub const WARP_SAGES: i16 = 2;
pub const WARP_PURPLE_CRYSTAL: i16 = 3;
pub const WARP_YELLOW: i16 = 4;
pub const WARP_BLUE_RUTO: i16 = 5;
pub const WARP_DESTINATION: i16 = 6;
pub const WARP_UNK_7: i16 = 7;
pub const WARP_ORANGE: i16 = 8;
pub const WARP_GREEN: i16 = 9;
pub const WARP_RED: i16 = 10;

/// `DoorWarp1RutoState` (`z_door_warp1.h`): `rutoWarpState`, how `WARP_BLUE_RUTO` and `En_Ru1`
/// talk to each other.
pub const WARP_BLUE_RUTO_STATE_INITIAL: i32 = 0;
/// Set by Ruto: the warp can work now.
pub const WARP_BLUE_RUTO_STATE_READY: i32 = 1;
/// Set by the warp: Link has stepped into it.
pub const WARP_BLUE_RUTO_STATE_ENTERED: i32 = 2;
/// Set by Ruto: folding her arms.
pub const WARP_BLUE_RUTO_STATE_3: i32 = 3;
/// Set by the warp: the dialog started.
pub const WARP_BLUE_RUTO_STATE_TALKING: i32 = 4;
/// Set by the warp: after the dialog closes.
pub const WARP_BLUE_RUTO_STATE_WARPING: i32 = 5;

/// `PLAYER_CSACTION_10` (`player.h`): walking to the warp's centre (`unk_450`).
const PLAYER_CSACTION_10: u8 = 10;
/// `SCENE_DEKU_TREE_BOSS`, `SCENE_DODONGOS_CAVERN_BOSS`, `SCENE_JABU_JABU_BOSS` (`scene_table.h`).
const SCENE_DEKU_TREE_BOSS: u16 = 0x11;
const SCENE_DODONGOS_CAVERN_BOSS: u16 = 0x12;
const SCENE_JABU_JABU_BOSS: u16 = 0x13;
/// `SCENE_FOREST_TEMPLE_BOSS` to `SCENE_SHADOW_TEMPLE_BOSS` (`scene_table.h`).
const SCENE_FOREST_TEMPLE_BOSS: u16 = 0x14;
const SCENE_FIRE_TEMPLE_BOSS: u16 = 0x15;
const SCENE_WATER_TEMPLE_BOSS: u16 = 0x16;
const SCENE_SPIRIT_TEMPLE_BOSS: u16 = 0x17;
const SCENE_SHADOW_TEMPLE_BOSS: u16 = 0x18;
/// `EVENTCHKINF_48`, `_49`, `_4A` (`save.h`): the Forest, Fire and Water Medallions' warps taken.
const EVENTCHKINF_48: u16 = 0x48;
const EVENTCHKINF_49: u16 = 0x49;
const EVENTCHKINF_4A: u16 = 0x4A;
/// `ITEM_MEDALLION_FOREST` to `_SHADOW` (`item.h`); `QUEST_MEDALLION_SPIRIT`, `_SHADOW`.
const ITEM_MEDALLION_FOREST: u8 = 0x66;
const ITEM_MEDALLION_FIRE: u8 = 0x67;
const ITEM_MEDALLION_WATER: u8 = 0x68;
const ITEM_MEDALLION_SPIRIT: u8 = 0x69;
const ITEM_MEDALLION_SHADOW: u8 = 0x6A;
const QUEST_MEDALLION_SPIRIT: u32 = 0x03;
const QUEST_MEDALLION_SHADOW: u32 = 0x04;
/// `CS_INDEX_3` (`save.h`).
const CS_INDEX_3: u16 = 0xFFF3;
/// `EVENTCHKINF_25` (`save.h`): King Dodongo's warp taken (the Goron's Ruby given).
const EVENTCHKINF_25: u16 = 0x25;
/// `ITEM_GORON_RUBY` (`item.h`).
const ITEM_GORON_RUBY: u8 = 0x6D;
/// `ITEM_KOKIRI_EMERALD` (`item.h`).
const ITEM_KOKIRI_EMERALD: u8 = 0x6C;
/// `EVENTCHKINF_37` (`save.h`): Ruto's warp taken (the Zora's Sapphire given).
const EVENTCHKINF_37: u16 = 0x37;
/// `CS_INDEX_0`, `CS_INDEX_1`, `NEXT_CS_INDEX_NONE`, `CS_INDEX_NONE` (`save.h`).
const CS_INDEX_0: u16 = 0xFFF0;
const CS_INDEX_1: u16 = 0xFFF1;
const NEXT_CS_INDEX_NONE: u16 = 0xFFEF;
const CS_INDEX_NONE: u16 = 0x0000;
/// The entrances an adult's warp arrives at (`DoorWarp1_SetupWarp`'s `WARP_DESTINATION` case).
const DESTINATION_ENTRANCES: [&str; 5] = ["ENTR_SACRED_FOREST_MEADOW_3", "ENTR_DEATH_MOUNTAIN_CRATER_5", "ENTR_LAKE_HYLIA_9", "ENTR_DESERT_COLOSSUS_8", "ENTR_GRAVEYARD_8"];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WarpAppear,
    ChildWarpIdle,
    ChildWarpOut,
    Destination,
    Func809998A4,
    RutoWarpIdle,
    Func80999EE0,
    Func80999FE4,
    RutoWarpOut,
    DoNothing,
    AwaitClearFlag,
    Func809995D4,
    BlueCrystal,
    Func80999214,
    Func80999348,
    FloatPlayer,
    PurpleCrystal,
    Func8099A3A4,
    AdultWarpIdle,
    Func8099A508,
    AdultWarpOut,
    Func8099B020,
}

impl Action {
    pub fn decomp_name(self) -> &'static str {
        match self {
            Action::WarpAppear => "DoorWarp1_WarpAppear",
            Action::ChildWarpIdle => "DoorWarp1_ChildWarpIdle",
            Action::ChildWarpOut => "DoorWarp1_ChildWarpOut",
            Action::Destination => "DoorWarp1_Destination",
            Action::Func809998A4 => "func_809998A4",
            Action::RutoWarpIdle => "DoorWarp1_RutoWarpIdle",
            Action::Func80999EE0 => "func_80999EE0",
            Action::Func80999FE4 => "func_80999FE4",
            Action::RutoWarpOut => "DoorWarp1_RutoWarpOut",
            Action::DoNothing => "DoorWarp1_DoNothing",
            Action::AwaitClearFlag => "DoorWarp1_AwaitClearFlag",
            Action::Func809995D4 => "func_809995D4",
            Action::BlueCrystal => "DoorWarp1_BlueCrystal",
            Action::Func80999214 => "func_80999214",
            Action::Func80999348 => "func_80999348",
            Action::FloatPlayer => "DoorWarp1_FloatPlayer",
            Action::PurpleCrystal => "DoorWarp1_PurpleCrystal",
            Action::Func8099A3A4 => "func_8099A3A4",
            Action::AdultWarpIdle => "DoorWarp1_AdultWarpIdle",
            Action::Func8099A508 => "func_8099A508",
            Action::AdultWarpOut => "DoorWarp1_AdultWarpOut",
            Action::Func8099B020 => "func_8099B020",
        }
    }
}

/// The overlay's statics: `sWarpTimerTarget`, `sRutoWarpSubCamId`.
#[derive(Debug, Default)]
struct Statics {
    warp_timer_target: i16,
    ruto_warp_sub_cam_id: i16,
}

pub struct DoorWarp1 {
    pub actor: Actor,
    pub action: Action,
    pub warp_timer: u16,
    pub unk_194: f32,
    pub unk_198: f32,
    pub unk_19c: f32,
    pub light_ray_alpha: f32,
    pub warp_alpha: f32,
    pub crystal_alpha: f32,
    pub scale: i16,
    pub unk_1ae: i16,
    pub unk_1b0: i16,
    pub unk_1b2: i16,
    pub unk_1b4: f32,
    pub unk_1b8: i16,
    pub unk_1bc: f32,
    pub upper_light: Option<LightNode>,
    pub lower_light: Option<LightNode>,
    /// `rutoWarpState` (`DoorWarp1RutoState`): `En_Ru1` and the warp's Ruto states read and
    /// write it.
    pub ruto_warp_state: i32,
    /// `skelAnime` (`gWarpCrystalSkel`, `gWarpCrystalAnim`): the crystals' and the adult warp's.
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    crystal_anim: Option<Anim>,
}

impl DoorWarp1 {
    /// `DoorWarp1_Init`: its two lights (but for the Sages', the blue crystal, the yellow warp and
    /// the destination), then `DoorWarp1_ChooseInitialAction`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain: scale 1 (then the update's Actor_SetScale); cullingVolumeDistance 4000,
        // cullingVolumeScale 800, cullingVolumeDownward 4000.
        actor.scale = Vec3::ONE;
        actor.culling_volume_distance = 4000.0;
        actor.culling_volume_scale = 800.0;
        actor.culling_volume_downward = 4000.0;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::None, 0.0);
        actor.shape_y_offset = 0.0;
        log::debug!("BOSSWARP arg_data=[{}]", TYPE.get(actor.params));
        let mut w = DoorWarp1 {
            actor,
            action: Action::DoNothing,
            warp_timer: 0,
            unk_194: 0.0,
            unk_198: 0.0,
            unk_19c: 0.0,
            light_ray_alpha: 0.0,
            warp_alpha: 0.0,
            crystal_alpha: 0.0,
            scale: 0,
            unk_1ae: 0,
            unk_1b0: 0,
            unk_1b2: 0,
            unk_1b4: 0.0,
            unk_1b8: 0,
            unk_1bc: 0.0,
            upper_light: None,
            lower_light: None,
            ruto_warp_state: WARP_BLUE_RUTO_STATE_INITIAL,
            skel: SkelAnimeStd::init_flex(0, None),
            skeleton: None,
            crystal_anim: None,
        };
        let p = TYPE.get(w.actor.params);
        if p != WARP_SAGES && p != WARP_BLUE_CRYSTAL && p != WARP_YELLOW && p != WARP_DESTINATION {
            let info = w.light_at(0, 0, 0, 0);
            w.upper_light = play.light_ctx.insert_light(info);
            w.lower_light = play.light_ctx.insert_light(info);
        }
        w.choose_initial_action(play);
        Box::new(w)
    }

    /// `Lights_PointNoGlowSetInfo(info, world.pos, r, g, b, radius)` at the warp.
    fn light_at(&self, r: u8, g: u8, b: u8, radius: i16) -> LightInfo {
        let p = self.actor.world_pos;
        LightInfo::point_no_glow(p.x as i16, p.y as i16, p.z as i16, [r, g, b], radius)
    }

    fn statics(play: &mut PlayState) -> &mut Statics {
        play.overlay_static::<Statics>(ACTOR_DOOR_WARP1)
    }

    /// `DoorWarp1_ChooseInitialAction`.
    fn choose_initial_action(&mut self, play: &mut PlayState) {
        match TYPE.get(self.actor.params) {
            WARP_DUNGEON_CHILD | WARP_CLEAR_FLAG | WARP_SAGES | WARP_YELLOW | WARP_BLUE_RUTO | WARP_DESTINATION | WARP_UNK_7 | WARP_ORANGE | WARP_GREEN | WARP_RED => self.setup_warp(play),
            WARP_DUNGEON_ADULT => self.setup_adult_dungeon_warp(play),
            WARP_BLUE_CRYSTAL => self.setup_blue_crystal(play),
            WARP_PURPLE_CRYSTAL => self.setup_purple_crystal(play),
            _ => {}
        }
    }

    /// `SkelAnime_Init(play, &this->skelAnime, &gWarpCrystalSkel, &gWarpCrystalAnim, NULL, NULL, 0)`.
    fn init_crystal(&mut self, play: &PlayState) {
        let Some(assets) = play.assets.as_ref() else { return };
        match (assets.skeleton(OBJECT, "gWarpCrystalSkel"), assets.animation(OBJECT, "gWarpCrystalAnim")) {
            (Ok(s), Ok(a)) => {
                self.skel = SkelAnimeStd::init_flex(s.limbs.len(), Some(a.clone()));
                self.skeleton = Some(s);
                self.crystal_anim = Some(a);
            }
            (Err(e), _) | (_, Err(e)) => log::error!("Door_Warp1's crystal: {e:#}"),
        }
    }

    /// `Animation_ChangeImpl(&this->skelAnime, &gWarpCrystalAnim, playSpeed, frame, frame,
    /// ANIMMODE_ONCE, morphFrames, ANIMTAPER_ACCEL)`, `frame` the last one for `None`.
    fn change_crystal_anim(&mut self, play_speed: f32, frame: Option<f32>, morph_frames: f32) {
        let Some(a) = self.crystal_anim.clone() else { return };
        let f = frame.unwrap_or_else(|| a.last_frame());
        self.skel.change_impl(a, play_speed, f, f, ANIMMODE_ONCE, morph_frames, ANIMTAPER_ACCEL);
    }

    /// The room's light adjustments: the ambient, fog and first light's colours to `color`, the
    /// fog's near to `near`.
    fn adj_lights(play: &mut PlayState, color: i16, near: i16) {
        play.env_ctx.adj_ambient_color = [color; 3];
        play.env_ctx.adj_fog_color = [color; 3];
        play.env_ctx.adj_light1_color = [color; 3];
        play.env_ctx.adj_fog_near = near;
    }

    /// The setups' two lights at the warp: (200, 255, 255), radius 255.
    fn lights_at_warp(&self, play: &mut PlayState) {
        let info = self.light_at(200, 255, 255, 255);
        play.light_ctx.set_info(self.upper_light, info);
        play.light_ctx.set_info(self.lower_light, info);
    }

    /// `DoorWarp1_SetupAdultDungeonWarp`.
    fn setup_adult_dungeon_warp(&mut self, play: &mut PlayState) {
        self.init_crystal(play);
        self.change_crystal_anim(1.0, Some(1.0), 40.0);
        self.scale = 0;
        self.unk_1ae = -140;
        self.unk_1b0 = -80;
        Self::statics(play).warp_timer_target = 160;
        self.actor.shape_y_offset = -400.0;
        self.warp_timer = 0;
        self.unk_1bc = 1.0;
        self.unk_194 = 0.3;
        self.unk_198 = 0.3;
        self.light_ray_alpha = 0.0;
        self.warp_alpha = 0.0;
        self.crystal_alpha = 0.0;
        self.unk_19c = 0.0;
        self.lights_at_warp(play);
        self.action = Action::Func8099A3A4;
    }

    /// `DoorWarp1_SetupBlueCrystal`: the crystal whole, the room darkened.
    fn setup_blue_crystal(&mut self, play: &mut PlayState) {
        self.init_crystal(play);
        self.change_crystal_anim(0.0, None, 0.0);
        self.skel.cur_frame = self.crystal_anim.as_ref().map(|a| a.last_frame()).unwrap_or(0.0);
        self.scale = 10;
        self.unk_1ae = 120;
        self.unk_1b0 = 230;
        self.unk_194 = 0.3;
        self.unk_198 = 0.3;
        self.light_ray_alpha = 0.0;
        self.warp_alpha = 0.0;
        self.crystal_alpha = 0.0;
        self.unk_19c = 0.0;
        self.unk_1bc = 1.0;
        self.actor.shape_y_offset = 800.0;
        Self::adj_lights(play, -255, -500);
        self.warp_timer = 30;
        self.unk_1b8 = 4000;
        self.action = Action::BlueCrystal;
    }

    /// `DoorWarp1_SetupPurpleCrystal`: outside the Temple of Time's own entrance (a later scene of
    /// Zelda's) it's there at once.
    fn setup_purple_crystal(&mut self, play: &mut PlayState) {
        self.init_crystal(play);
        self.change_crystal_anim(0.0, None, 0.0);
        self.skel.cur_frame = self.crystal_anim.as_ref().map(|a| a.last_frame()).unwrap_or(0.0);
        self.unk_1ae = 120;
        self.unk_1b0 = 230;
        self.warp_timer = 200;
        self.unk_1b8 = 4000;
        self.actor.scale = Vec3::ONE;
        self.unk_194 = 0.3;
        self.unk_198 = 0.3;
        self.light_ray_alpha = 0.0;
        self.warp_alpha = 0.0;
        self.crystal_alpha = 0.0;
        self.unk_19c = 0.0;
        self.unk_1bc = 1.0;
        self.actor.shape_y_offset = 800.0;
        if play.entrance_by_name("ENTR_TEMPLE_OF_TIME_0") != Some(play.save.entrance_index) {
            self.actor.scale = Vec3::new(0.0499, 0.077, 0.09);
            self.crystal_alpha = 255.0;
        } else {
            audio_play_actor_sfx2(play, NA_SE_EV_SHUT_BY_CRYSTAL);
        }
        self.action = Action::PurpleCrystal;
    }

    /// `DoorWarp1_SetPlayerPos`: Link still, 55 above the warp.
    fn set_player_pos(&self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            p.velocity.y = 0.0;
            p.world_pos = Vec3::new(pos.x, pos.y + 55.0, pos.z);
        }
    }

    /// `DoorWarp1_BlueCrystal`: 30 frames.
    fn blue_crystal(&mut self, play: &mut PlayState) {
        if self.warp_timer != 0 {
            self.warp_timer -= 1;
        } else {
            self.action = Action::Func80999214;
        }
        self.set_player_pos(play);
    }

    /// `func_80999214`: the crystal in, the room lit again over 40 frames.
    fn func_80999214(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.crystal_alpha, 255.0, 0.2, 5.0, 0.1);
        let darkness = ((40 - self.warp_timer as i32) as f32 / 40.0).max(0.0);
        Self::adj_lights(play, (-255.0 * darkness) as i16, (-500.0 * darkness) as i16);
        self.warp_timer = self.warp_timer.wrapping_add(1);
        if darkness <= 0.0 {
            self.action = Action::Func80999348;
        }
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x320);
        self.set_player_pos(play);
    }

    /// `func_80999348`: held until `warpTimer` is down, then the crystal out, Link let go.
    fn func_80999348(&mut self, play: &mut PlayState) {
        self.set_player_pos(play);
        if self.warp_timer == 0 {
            smooth_step_to_f(&mut self.crystal_alpha, 0.0, 0.1, 4.0, 1.0);
            if self.crystal_alpha <= 150.0 {
                self.float_player(play);
            }
            if self.crystal_alpha <= 0.0 {
                self.action = Action::FloatPlayer;
            }
        } else {
            self.warp_timer -= 1;
        }
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x320);
    }

    /// `DoorWarp1_FloatPlayer`: Link's gravity -0.1.
    fn float_player(&mut self, play: &mut PlayState) {
        if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            p.gravity = -0.1;
        }
    }

    /// `DoorWarp1_PurpleCrystal`: closing over 200 frames.
    fn purple_crystal(&mut self) {
        if self.warp_timer != 0 {
            self.warp_timer -= 1;
            smooth_step_to_f(&mut self.actor.scale.x, 0.0499, 0.2, 0.05, 0.001);
            smooth_step_to_f(&mut self.actor.scale.y, 0.077, 0.2, 0.05, 0.001);
            smooth_step_to_f(&mut self.actor.scale.z, 0.09, 0.2, 0.05, 0.001);
            smooth_step_to_f(&mut self.crystal_alpha, 255.0, 0.2, 5.0, 0.1);
        }
    }

    /// `DoorWarp1_AwaitClearFlag`: the room's temp clear flag: the boss's fanfare, 200 frames.
    fn await_clear_flag(&mut self, play: &mut PlayState) {
        if play.flags.get_temp_clear(self.actor.room) {
            self.warp_timer = 200;
            play.audio.queue_seq_cmd(oot_game::audio::bgm::start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_BOSS_CLEAR));
            self.action = Action::Func809995D4;
        }
    }

    /// `func_809995D4`: the 200 frames, then the warp in (out of Link's way at one fixed place).
    fn func_809995d4(&mut self, play: &mut PlayState) {
        if self.warp_timer == 0 {
            if self.actor.xz_dist_to_player < 100.0 {
                self.actor.world_pos = Vec3::new(-98.0, 827.0, -3228.0);
            }
            self.lights_at_warp(play);
            self.action = Action::WarpAppear;
        }
        self.warp_timer = self.warp_timer.wrapping_sub(1);
    }

    /// `func_8099B020`: `WARP_UNK_7`'s: half lit, then its widths closing.
    fn func_8099b020(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.light_ray_alpha, 128.0, 0.2, 2.0, 0.1);
        smooth_step_to_f(&mut self.warp_alpha, 128.0, 0.2, 2.0, 0.1);
        if self.light_ray_alpha >= 128.0 {
            step_to_f(&mut self.unk_194, 2.0, 0.01);
            step_to_f(&mut self.unk_198, 10.0, 0.02);
        }
        audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
    }

    /// `func_8099A3A4`: the adult's warp growing in: the ring 2 a frame to 10, the widths 4 a
    /// frame to 120 and 230.
    fn func_8099a3a4(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
        smooth_step_to_f(&mut self.light_ray_alpha, 255.0, 0.2, 2.0, 0.1);
        smooth_step_to_f(&mut self.warp_alpha, 255.0, 0.2, 2.0, 0.1);
        if self.scale < 10 {
            self.scale += 2;
        }
        if self.unk_1ae < 120 {
            self.unk_1ae += 4;
        }
        if self.unk_1b0 < 230 {
            self.unk_1b0 += 4;
        } else {
            self.action = Action::AdultWarpIdle;
        }
    }

    /// `DoorWarp1_AdultWarpIdle`: Link in it: one-point 9704 (0x25E8) for 999 frames, his walk to
    /// its centre.
    fn adult_warp_idle(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
        if self.player_in_range(play) {
            let Some(ph) = play.player else { return };
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(9704, 999, me, CAM_ID_MAIN);
            let cur = play.cur_actor;
            play.player_set_cs_action_with_halted_actors(cur, PLAYER_CSACTION_10);
            let pos = self.actor.world_pos;
            if let Some(p) = play.actors.downcast_mut::<crate::player::Player>(ph) {
                p.unk_450.x = pos.x;
                p.unk_450.z = pos.z;
            }
            self.unk_1b2 = 20;
            self.action = Action::Func8099A508;
        }
    }

    /// `func_8099A508`: 20 frames, then `NA_SE_EV_LINK_WARP` and the crystal closing (its last
    /// frame morphed to over 40).
    fn func_8099a508(&mut self, play: &mut PlayState) {
        if self.unk_1b2 != 0 {
            self.unk_1b2 -= 1;
            return;
        }
        if let Some(ph) = play.player {
            play.audio.play_sfx_at_pos(SfxPos::Actor(ph), NA_SE_EV_LINK_WARP);
        }
        self.change_crystal_anim(1.0, None, 40.0);
        self.unk_1b2 = 0x32;
        self.action = Action::AdultWarpOut;
    }

    /// `DoorWarp1_AdultWarpOut`: see the module's docs.
    fn adult_warp_out(&mut self, play: &mut PlayState) {
        let Some(ph) = play.player else { return };
        if self.unk_1b2 != 0 {
            self.unk_1b2 -= 1;
        }
        if self.unk_1b2 < 31 {
            // LINK_IS_ADULT ? 35 : 45.
            let height = if play.save.adult { 35.0 } else { 45.0 };
            let pos = self.actor.world_pos;
            let turning = self.unk_1b2 <= 0;
            if turning && self.unk_1b8 < 4000 {
                self.unk_1b8 += 40;
            }
            let turn = self.unk_1b8;
            if let Some(p) = play.actors.actor_mut(ph) {
                if p.world_pos.y - pos.y <= height {
                    p.gravity = 0.014;
                } else {
                    p.gravity = 0.0;
                    p.velocity.y = 0.0;
                }
                if turning {
                    p.world_rot.y = p.world_rot.y.wrapping_sub(turn);
                    p.shape_rot.y = p.shape_rot.y.wrapping_sub(turn);
                }
                smooth_step_to_f(&mut p.world_pos.x, pos.x, 0.5, 0.1, 0.01);
                smooth_step_to_f(&mut p.world_pos.z, pos.z, 0.5, 0.1, 0.01);
            }
        }
        self.warp_timer = self.warp_timer.wrapping_add(1);
        let target = Self::statics(play).warp_timer_target as i32;
        let timer = self.warp_timer as i32;
        if timer > target && play.save.next_cutscene_index == NEXT_CS_INDEX_NONE {
            self.adult_way_out(play);
            play.transition.trigger = oot_game::transition::TRANS_TRIGGER_START;
            play.transition.ty = oot_game::transition::TRANS_TYPE_FADE_WHITE;
            play.save.next_transition_type = oot_game::transition::TRANS_TYPE_FADE_WHITE_SLOW;
        }
        if timer >= 141 {
            // envCtx.fillScreen, screenFillColor.
            let alpha = ((timer - 140) as f32 / 20.0).min(1.0);
            play.transition.screen_fill = Some([160, 160, 160, (255.0 * alpha) as u8]);
        }
        self.lights_round_player(play, ph);
        smooth_step_to_f(&mut self.actor.shape_y_offset, 800.0, 0.5, 15.0, 0.1);
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x320);
        smooth_step_to_f(&mut self.unk_1bc, 1.13, 0.2, 0.1, 0.01);
        step_to_f(&mut self.unk_194, 2.0, 0.003);
        step_to_f(&mut self.unk_198, 10.0, 0.006);
        smooth_step_to_f(&mut self.light_ray_alpha, 0.0, 0.2, 3.0, 0.01);
        smooth_step_to_f(&mut self.warp_alpha, 0.0, 0.2, 2.0, 0.01);
        smooth_step_to_f(&mut self.crystal_alpha, 255.0, 0.1, 1.0, 0.01);
        // 1 - (target - timer) / (target - (target - 100)).
        let dark = 1.0 - (target - timer) as f32 / 100.0;
        if dark > 0.0 {
            Self::adj_lights(play, (-255.0 * dark) as i16, (-500.0 * dark) as i16);
            if play.env_ctx.adj_fog_near < -300 {
                // play->roomCtx.curRoom.segment = NULL.
                play.room_ctx.cur.loaded = false;
            }
        }
    }

    /// `DoorWarp1_AdultWarpOut`'s way out, by the boss's room: the first time's medallion and the
    /// Chamber of the Sages, or the temple's door by Link's age.
    fn adult_way_out(&mut self, play: &mut PlayState) {
        use oot_game::save::{CHAMBER_CS_FOREST, CHAMBER_CS_SHADOW, CHAMBER_CS_SPIRIT, CHAMBER_CS_WATER};
        let give = |play: &mut PlayState, item: u8| {
            oot_game::item::item_give(&mut play.save, Some(&mut play.audio), item);
        };
        let adult = play.save.adult;
        let (chamber, child_door, adult_door) = match play.scene_id {
            SCENE_FOREST_TEMPLE_BOSS => {
                let f = !play.save.get_event_chk_inf(EVENTCHKINF_48);
                play.save.set_event_chk_inf(EVENTCHKINF_48);
                (f.then_some((ITEM_MEDALLION_FOREST, CHAMBER_CS_FOREST)), "ENTR_SACRED_FOREST_MEADOW_2", "ENTR_SACRED_FOREST_MEADOW_3")
            }
            SCENE_FIRE_TEMPLE_BOSS => {
                if !play.save.get_event_chk_inf(EVENTCHKINF_49) {
                    play.save.set_event_chk_inf(EVENTCHKINF_49);
                    give(play, ITEM_MEDALLION_FIRE);
                    self.go(play, "ENTR_KAKARIKO_VILLAGE_0");
                    play.save.next_cutscene_index = CS_INDEX_3;
                    return;
                }
                (None, "ENTR_DEATH_MOUNTAIN_CRATER_4", "ENTR_DEATH_MOUNTAIN_CRATER_5")
            }
            SCENE_WATER_TEMPLE_BOSS => {
                let f = !play.save.get_event_chk_inf(EVENTCHKINF_4A);
                play.save.set_event_chk_inf(EVENTCHKINF_4A);
                (f.then_some((ITEM_MEDALLION_WATER, CHAMBER_CS_WATER)), "ENTR_LAKE_HYLIA_8", "ENTR_LAKE_HYLIA_9")
            }
            SCENE_SPIRIT_TEMPLE_BOSS => {
                let f = !play.save.check_quest_item(QUEST_MEDALLION_SPIRIT);
                (f.then_some((ITEM_MEDALLION_SPIRIT, CHAMBER_CS_SPIRIT)), "ENTR_DESERT_COLOSSUS_5", "ENTR_DESERT_COLOSSUS_8")
            }
            SCENE_SHADOW_TEMPLE_BOSS => {
                let f = !play.save.check_quest_item(QUEST_MEDALLION_SHADOW);
                (f.then_some((ITEM_MEDALLION_SHADOW, CHAMBER_CS_SHADOW)), "ENTR_GRAVEYARD_7", "ENTR_GRAVEYARD_8")
            }
            _ => return,
        };
        match chamber {
            Some((item, cs)) => {
                give(play, item);
                self.go(play, "ENTR_CHAMBER_OF_THE_SAGES_0");
                play.save.chamber_cutscene_num = cs;
            }
            None => self.go(play, if adult { adult_door } else { child_door }),
        }
        play.save.next_cutscene_index = CS_INDEX_NONE;
    }

    /// `DoorWarp1_SetupWarp`.
    fn setup_warp(&mut self, play: &mut PlayState) {
        self.scale = 0;
        self.unk_1ae = -140;
        self.unk_1b0 = -80;
        Self::statics(play).warp_timer_target = 100;
        self.unk_1bc = 1.0;
        self.light_ray_alpha = 0.0;
        self.warp_alpha = 0.0;
        self.crystal_alpha = 0.0;
        match TYPE.get(self.actor.params) {
            WARP_YELLOW | WARP_ORANGE | WARP_GREEN | WARP_RED => {
                self.unk_194 = 0.23;
                self.unk_198 = 0.6;
            }
            WARP_DESTINATION => {
                self.unk_194 = 0.0;
                self.unk_198 = 0.0;
            }
            WARP_UNK_7 => {
                self.scale = 100;
                self.unk_1ae = 120;
                self.unk_1b0 = 230;
                self.unk_194 = 0.3;
                self.unk_198 = 0.3;
            }
            _ => {
                self.unk_194 = 0.3;
                self.unk_198 = 0.3;
            }
        }
        self.unk_19c = 0.0;
        self.actor.shape_y_offset = 1.0;
        self.warp_timer = 0;
        match TYPE.get(self.actor.params) {
            WARP_CLEAR_FLAG | WARP_SAGES | WARP_YELLOW | WARP_DESTINATION | WARP_ORANGE | WARP_GREEN | WARP_RED => {}
            _ => {
                self.lights_at_warp(play);
            }
        }
        match TYPE.get(self.actor.params) {
            WARP_CLEAR_FLAG => self.action = Action::AwaitClearFlag,
            WARP_DESTINATION => {
                let entrance = play.save.entrance_index;
                let arrival = DESTINATION_ENTRANCES.iter().any(|e| play.entrance_by_name(e) == Some(entrance));
                let cutscene_layer = play.save.scene_layer >= 4;
                let player = play.player.and_then(|h| play.actors.actor(h));
                // PARAMS_GET_NOSHIFT(GET_PLAYER(play)->actor.params, 8, 4): Link's start mode.
                // PLAYER_GET_START_MODE == PLAYER_START_MODE_BLUE_WARP.
                let blue_warp = player.is_some_and(|p| crate::player::START_MODE.get(p.params) == 2);
                if (!arrival && !cutscene_layer) || !blue_warp {
                    self.actor.kill();
                }
                let near = player.is_some_and(|p| {
                    let (dx, dz) = (p.world_pos.x - self.actor.world_pos.x, p.world_pos.z - self.actor.world_pos.z);
                    (dx * dx + dz * dz).sqrt() <= 100.0
                });
                if !near {
                    self.actor.kill();
                }
                self.action = Action::Destination;
            }
            WARP_UNK_7 => self.action = Action::Func8099B020,
            _ => self.action = Action::WarpAppear,
        }
    }

    /// `DoorWarp1_WarpAppear`: `NA_SE_EV_WARP_HOLE`, the rays and the warp to 255; the ring grows
    /// (2 a frame to 100), the rays' widths (4 a frame to 120 and 230); then idle.
    fn warp_appear(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
        smooth_step_to_f(&mut self.light_ray_alpha, 255.0, 0.4, 10.0, 0.01);
        smooth_step_to_f(&mut self.warp_alpha, 255.0, 0.4, 10.0, 0.01);
        let p = TYPE.get(self.actor.params);
        if p != WARP_YELLOW && p != WARP_ORANGE && p != WARP_GREEN && p != WARP_RED {
            if self.scale < 100 {
                self.scale += 2;
            }
            if self.unk_1ae < 120 {
                self.unk_1ae += 4;
            }
            if self.unk_1b0 < 230 {
                self.unk_1b0 += 4;
            } else if p == WARP_BLUE_RUTO {
                self.action = Action::RutoWarpIdle;
            } else if p != WARP_SAGES && p != WARP_YELLOW {
                self.action = Action::ChildWarpIdle;
            } else {
                self.action = Action::Func809998A4;
            }
        } else {
            if self.unk_1ae < -50 {
                self.unk_1ae += 4;
            }
            if self.unk_1b0 < 70 {
                self.unk_1b0 += 4;
            } else {
                self.action = Action::Func809998A4;
            }
        }
    }

    /// `func_809998A4`: the Sages', the yellow and the coloured warps' fade once grown: the rays'
    /// and the warp's alphas down (`Math_SmoothStepToF` by 0.1, at most 2, at least 0.01), the
    /// hole's sound while the rays are there.
    fn func_809998a4(&mut self, play: &mut PlayState) {
        if self.light_ray_alpha != 0.0 {
            audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
        }
        smooth_step_to_f(&mut self.light_ray_alpha, 0.0, 0.1, 2.0, 0.01);
        smooth_step_to_f(&mut self.warp_alpha, 0.0, 0.1, 2.0, 0.01);
    }

    /// `DoorWarp1_PlayerInRange`: Link within 60 across, and within 20 up or down.
    fn player_in_range(&self, play: &PlayState) -> bool {
        let Some(py) = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos.y) else { return false };
        self.actor.xz_dist_to_player.abs() < 60.0 && (py - 20.0) < self.actor.world_pos.y && self.actor.world_pos.y < (py + 20.0)
    }

    /// `DoorWarp1_ChildWarpIdle`: Link in it: `NA_SE_EV_LINK_WARP`, one-point 9703 for 999 frames,
    /// his walk to its centre (`PLAYER_CSACTION_10`, `unk_450`).
    fn child_warp_idle(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
        if self.player_in_range(play) {
            let Some(ph) = play.player else { return };
            // SFX_PLAY_AT_POS(&player->actor.projectedPos, NA_SE_EV_LINK_WARP).
            play.audio.play_sfx_at_pos(SfxPos::Actor(ph), NA_SE_EV_LINK_WARP);
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(9703, 999, me, CAM_ID_MAIN);
            let cur = play.cur_actor;
            play.player_set_cs_action_with_halted_actors(cur, PLAYER_CSACTION_10);
            let pos = self.actor.world_pos;
            if let Some(p) = play.actors.downcast_mut::<crate::player::Player>(ph) {
                p.unk_450.x = pos.x;
                p.unk_450.z = pos.z;
            }
            self.unk_1b2 = 1;
            self.action = Action::ChildWarpOut;
        }
    }

    /// `DoorWarp1_ChildWarpOut`: Link floating up (his gravity 0.1 while he rises slower than 10,
    /// from frame 101); the rays fading; past `sWarpTimerTarget` (100) with no next cutscene: the
    /// way out (the Deku Tree's room: its first time the emerald and the flags, then
    /// `ENTR_KOKIRI_FOREST_0` with 0xFFF1; later `ENTR_KOKIRI_FOREST_11`), the slow white fade,
    /// white in; the warp's widths and its two lights round him, its offset down to 0.
    fn child_warp_out(&mut self, play: &mut PlayState) {
        let Some(ph) = play.player else { return };
        if self.unk_1b2 >= 101 {
            if let Some(p) = play.actors.actor_mut(ph) {
                p.gravity = if p.velocity.y < 10.0 { 0.1 } else { 0.0 };
            }
        } else {
            self.unk_1b2 += 1;
        }
        smooth_step_to_f(&mut self.light_ray_alpha, 0.0, 0.2, 6.0, 0.01);
        self.warp_timer = self.warp_timer.wrapping_add(1);
        let target = Self::statics(play).warp_timer_target;
        if (target as i32) < self.warp_timer as i32 && play.save.next_cutscene_index == NEXT_CS_INDEX_NONE {
            log::debug!("The time has come, so it's over. fade_direction=[{}]", play.transition.trigger);
            if play.scene_id == SCENE_DODONGOS_CAVERN_BOSS {
                if !play.save.get_event_chk_inf(EVENTCHKINF_25) {
                    play.save.set_event_chk_inf(EVENTCHKINF_25);
                    oot_game::item::item_give(&mut play.save, Some(&mut play.audio), ITEM_GORON_RUBY);
                    self.go(play, "ENTR_DEATH_MOUNTAIN_TRAIL_0");
                    play.save.next_cutscene_index = CS_INDEX_1;
                } else {
                    self.go(play, "ENTR_DEATH_MOUNTAIN_TRAIL_5");
                    play.save.next_cutscene_index = CS_INDEX_NONE;
                }
            } else if play.scene_id == SCENE_DEKU_TREE_BOSS {
                if !play.save.get_event_chk_inf(EVENTCHKINF_07) {
                    play.save.set_event_chk_inf(EVENTCHKINF_07);
                    play.save.set_event_chk_inf(EVENTCHKINF_09);
                    oot_game::item::item_give(&mut play.save, Some(&mut play.audio), ITEM_KOKIRI_EMERALD);
                    self.go(play, "ENTR_KOKIRI_FOREST_0");
                    play.save.next_cutscene_index = CS_INDEX_1;
                } else {
                    self.go(play, "ENTR_KOKIRI_FOREST_11");
                    play.save.next_cutscene_index = CS_INDEX_NONE;
                }
            } else if play.scene_id == SCENE_JABU_JABU_BOSS {
                self.go(play, "ENTR_ZORAS_FOUNTAIN_0");
                play.save.next_cutscene_index = CS_INDEX_NONE;
            }
            log::debug!("The end The end");
            play.transition.trigger = oot_game::transition::TRANS_TRIGGER_START;
            play.transition.ty = oot_game::transition::TRANS_TYPE_FADE_WHITE_SLOW;
            play.save.next_transition_type = oot_game::transition::TRANS_TYPE_FADE_WHITE;
        }
        step_to_f(&mut self.unk_194, 2.0, 0.01);
        step_to_f(&mut self.unk_198, 10.0, 0.02);
        self.lights_round_player(play, ph);
        smooth_step_to_f(&mut self.actor.shape_y_offset, 0.0, 0.5, 2.0, 0.1);
    }

    /// `DoorWarp1_RutoWarpIdle`: once Ruto has set its state, Link in it: `ENTERED`, his walk to
    /// its centre (`PLAYER_CSACTION_10`; `unk_450` isn't set here, unlike the child's warp).
    fn ruto_warp_idle(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
        if self.ruto_warp_state != WARP_BLUE_RUTO_STATE_INITIAL && self.player_in_range(play) {
            self.ruto_warp_state = WARP_BLUE_RUTO_STATE_ENTERED;
            let cur = play.cur_actor;
            play.player_set_cs_action_with_halted_actors(cur, PLAYER_CSACTION_10);
            self.unk_1b2 = 1;
            self.action = Action::Func80999EE0;
        }
    }

    /// `func_80999EE0`: Ruto's arms folded (state 3): the main camera waiting, a sub camera at the
    /// warp from Link (both at eye height: at y 49, eye y 43), fov 90; `TALKING`, her text 0x4022.
    fn func_80999ee0(&mut self, play: &mut PlayState) {
        if self.ruto_warp_state == WARP_BLUE_RUTO_STATE_3 {
            play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
            let sub = play.create_sub_camera();
            Self::statics(play).ruto_warp_sub_cam_id = sub;
            play.change_camera_status(sub, CAM_STAT_ACTIVE);
            let pp = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos).unwrap_or_default();
            let at = Vec3::new(self.actor.world_pos.x, 49.0, self.actor.world_pos.z);
            let eye = Vec3::new(pp.x, 43.0, pp.z);
            play.camera_set_at_eye(sub, at, eye);
            play.camera_set_fov(sub, 90.0);
            self.ruto_warp_state = WARP_BLUE_RUTO_STATE_TALKING;
            play.start_textbox(0x4022, None);
            self.action = Action::Func80999FE4;
        }
    }

    /// `func_80999FE4`: the text closed: `NA_SE_EV_LINK_WARP`, one-point 9705 for 999 frames,
    /// the sub camera copied into the active one (`CAM_ID_NONE`: the one-point's) and set
    /// waiting; `WARPING`.
    fn func_80999fe4(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_NONE {
            if let Some(me) = play.cur_actor {
                // SFX_PLAY_AT_POS(&this->actor.projectedPos, NA_SE_EV_LINK_WARP).
                play.audio.play_sfx_at_pos(SfxPos::Actor(me), NA_SE_EV_LINK_WARP);
            }
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(9705, 999, me, CAM_ID_MAIN);
            let sub = Self::statics(play).ruto_warp_sub_cam_id;
            // Using `CAM_ID_NONE` here defaults to the active camera.
            let active = play.active_cam_id;
            play.copy_camera(active, sub);
            play.change_camera_status(sub, CAM_STAT_WAIT);
            self.ruto_warp_state = WARP_BLUE_RUTO_STATE_WARPING;
            self.action = Action::RutoWarpOut;
        }
    }

    /// `DoorWarp1_RutoWarpOut`: as the child's warp out, Link's gravity 0.02 from frame 61; past
    /// `sWarpTimerTarget` with no next cutscene: `EVENTCHKINF_37`, the Zora's Sapphire,
    /// `ENTR_ZORAS_FOUNTAIN_0` with `CS_INDEX_0`, the slow white fade.
    fn ruto_warp_out(&mut self, play: &mut PlayState) {
        let Some(ph) = play.player else { return };
        if self.unk_1b2 >= 61 {
            if let Some(p) = play.actors.actor_mut(ph) {
                p.gravity = if p.velocity.y < 10.0 { 0.02 } else { 0.0 };
            }
        } else {
            self.unk_1b2 += 1;
        }
        smooth_step_to_f(&mut self.light_ray_alpha, 0.0, 0.2, 6.0, 0.01);
        self.warp_timer = self.warp_timer.wrapping_add(1);
        let target = Self::statics(play).warp_timer_target;
        if self.warp_timer as i32 > target as i32 && play.save.next_cutscene_index == NEXT_CS_INDEX_NONE {
            play.save.set_event_chk_inf(EVENTCHKINF_37);
            oot_game::item::item_give(&mut play.save, Some(&mut play.audio), oot_game::item::ITEM_ZORA_SAPPHIRE);
            self.go(play, "ENTR_ZORAS_FOUNTAIN_0");
            play.save.next_cutscene_index = CS_INDEX_0;
            play.transition.trigger = oot_game::transition::TRANS_TRIGGER_START;
            play.transition.ty = oot_game::transition::TRANS_TYPE_FADE_WHITE_SLOW;
        }
        step_to_f(&mut self.unk_194, 2.0, 0.01);
        step_to_f(&mut self.unk_198, 10.0, 0.02);
        self.lights_round_player(play, ph);
        smooth_step_to_f(&mut self.actor.shape_y_offset, 0.0, 0.5, 2.0, 0.1);
    }

    /// The warp out's two lights round Link: `Lights_PointNoGlowSetInfo` at
    /// `(s16)player->actor.world.pos +/- 10`, (235, 255, 255), radius 255.
    fn lights_round_player(&self, play: &mut PlayState, ph: ActorHandle) {
        let pp = play.actors.actor(ph).map(|p| p.world_pos).unwrap_or_default();
        // (s16)player->actor.world.pos.x + 10.0f, as the light's s16 coordinates.
        let at = |v: f32, d: f32| ((v as i16) as f32 + d) as i16;
        play.light_ctx.set_info(self.upper_light, LightInfo::point_no_glow(at(pp.x, 10.0), at(pp.y, 10.0), at(pp.z, 10.0), [235, 255, 255], 255));
        play.light_ctx.set_info(self.lower_light, LightInfo::point_no_glow(at(pp.x, -10.0), at(pp.y, -10.0), at(pp.z, -10.0), [235, 255, 255], 255));
    }

    /// `play->nextEntranceIndex = entrance`.
    fn go(&self, play: &mut PlayState, entrance: &str) {
        match play.entrance_by_name(entrance) {
            Some(e) => play.transition.next_entrance_index = e,
            None => log::error!("Door_Warp1: no entrance {entrance}"),
        }
    }

    /// `DoorWarp1_Destination`: in over 20 frames, held, out over 20 from 60, then nothing;
    /// `NA_SE_EV_WARP_HOLE`.
    fn destination(&mut self, play: &mut PlayState) {
        let mut alpha_frac = 1.0f32;
        self.unk_194 = 5.0;
        self.warp_timer = self.warp_timer.wrapping_add(1);
        if self.warp_timer < 20 {
            alpha_frac = self.warp_timer as f32 / 20.0;
        } else if self.warp_timer >= 60 {
            alpha_frac = 1.0 - ((self.warp_timer as f32 - 60.0) / 20.0);
        }
        self.warp_alpha = 255.0 * alpha_frac;
        self.light_ray_alpha = 0.0;
        if self.warp_timer as f32 >= 80.0 {
            self.warp_alpha = 0.0;
            self.action = Action::DoNothing;
        }
        audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
    }
}

/// The segments of its bake: the two matrices (`gSPMatrix` of 0x0A, then of 9), the scroll (8),
/// and the colours (`gDPSetPrimColor`, `gDPSetEnvColor` before the list).
const SEG_MTX_BASE: u8 = 0x0A;
const SEG_MTX_RING: u8 = 0x09;
const SEG_SCROLL: u8 = 0x08;
const SEG_COLOR: u8 = 0x0B;
const BAKE_PORTAL: &str = "Door_Warp1/portal";
const BAKE_BLUE_CRYSTAL: &str = "Door_Warp1/blue_crystal";
const BAKE_PURPLE_CRYSTAL: &str = "Door_Warp1/purple_crystal";

/// `gWarpCrystalSkel` after `Gfx_SetupDL_25Xlu`, its colours dynamic. `lod_frac`:
/// the draws' `gDPSetPrimColor` fraction, which the crystal's combiner reads (`PRIM_LOD_FRAC`).
fn crystal_bake(name: &str, lod_frac: u8) -> MeshBake {
    MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_COLOR, BakeSegment::Dynamic(vec![(0xFA00_0000 | lod_frac as u32, 0xFF), (0xFB00_0000, 0xFF)]))],
        prelude: vec![SEG_COLOR],
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: "gWarpCrystalSkel".into(), limbs: Vec::new() },
    }
}

/// `Gfx_TwoTexScroll(G_TX_RENDERTILE, x, y, 0x100, 0x100, 1, x, y, 0x100, 0x100)`: both tiles
/// scrolled alike.
fn portal_scroll(x: u32, y: i32) -> Vec<(u32, u32)> {
    oot_game::scene_table::gfx_two_tex_scroll(0, x, y as u32, 0x100, 0x100, 1, x, y as u32, 0x100, 0x100)
}

/// The crystals' meshes, and `DoorWarp1_DrawWarp`'s: `gWarpPortalDL` after `Gfx_SetupDL_25Xlu`, its two matrices on
/// bones 0 (segment 0x0A) and 1 (segment 9), its scroll and colours dynamic.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE_PORTAL.into(),
        object: OBJECT.into(),
        segments: vec![
            (SEG_MTX_BASE, BakeSegment::Matrix(0)),
            (SEG_MTX_RING, BakeSegment::Matrix(1)),
            (SEG_SCROLL, BakeSegment::Dynamic(portal_scroll(0, 0))),
            (SEG_COLOR, BakeSegment::DynamicColor { env: true, prim: true }),
        ],
        prelude: vec![SEG_COLOR],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gWarpPortalDL".into())]),
    }, crystal_bake(BAKE_BLUE_CRYSTAL, 0xFF), crystal_bake(BAKE_PURPLE_CRYSTAL, 0)]
}

/// `render_state`'s values: `unk_194`, `unk_198`, `unk_19C`, `lightRayAlpha`, `warpAlpha`, `scale`
/// as a float... (see `draw`); switches: the params, `unk_1AE`, `unk_1B0`, `play->state.frames`.
mod rs {
    pub const UNK_194: usize = 0;
    pub const UNK_198: usize = 1;
    pub const UNK_19C: usize = 2;
    pub const RAY_ALPHA: usize = 3;
    pub const WARP_ALPHA: usize = 4;
    pub const CRYSTAL_ALPHA: usize = 5;
}

impl ActorImpl for DoorWarp1 {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `DoorWarp1_Update`: its action, then its scale (`scale / 100`) but for the purple crystal.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WarpAppear => self.warp_appear(play),
            Action::ChildWarpIdle => self.child_warp_idle(play),
            Action::ChildWarpOut => self.child_warp_out(play),
            Action::Destination => self.destination(play),
            Action::Func809998A4 => self.func_809998a4(play),
            Action::RutoWarpIdle => self.ruto_warp_idle(play),
            Action::Func80999EE0 => self.func_80999ee0(play),
            Action::Func80999FE4 => self.func_80999fe4(play),
            Action::RutoWarpOut => self.ruto_warp_out(play),
            Action::AwaitClearFlag => self.await_clear_flag(play),
            Action::Func809995D4 => self.func_809995d4(play),
            Action::BlueCrystal => self.blue_crystal(play),
            Action::Func80999214 => self.func_80999214(play),
            Action::Func80999348 => self.func_80999348(play),
            Action::FloatPlayer => self.float_player(play),
            Action::PurpleCrystal => self.purple_crystal(),
            Action::Func8099A3A4 => self.func_8099a3a4(play),
            Action::AdultWarpIdle => self.adult_warp_idle(play),
            Action::Func8099A508 => self.func_8099a508(play),
            Action::AdultWarpOut => self.adult_warp_out(play),
            Action::Func8099B020 => self.func_8099b020(play),
            Action::DoNothing => {}
        }
        if TYPE.get(self.actor.params) != WARP_PURPLE_CRYSTAL {
            self.actor.scale = Vec3::splat(self.scale as f32 / 100.0);
        }
    }

    /// `DoorWarp1_Destroy`: its lights out, the room's light adjustments back to 0. (The crystals'
    /// `SkelAnime_Free` missing is the C's `//! @bug`: nothing to leak here.)
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.upper_light.take());
        play.light_ctx.remove_light(self.lower_light.take());
        for i in 0..3 {
            play.env_ctx.adj_ambient_color[i] = 0;
            play.env_ctx.adj_fog_color[i] = 0;
            play.env_ctx.adj_light1_color[i] = 0;
        }
    }

    /// The draws' changes to the warp: the crystals' `SkelAnime_Update`
    /// (`DoorWarp1_DrawBlueCrystal`, `_DrawPurpleCrystal`); `DoorWarp1_DrawWarp`'s `unk_19C` turned by `(s16)(temp_f0 × 15)` (but
    /// for the coloured and destination warps), and by `-(s16)(temp_f0 × 2)` for the destination,
    /// once per game frame.
    fn draw_update(&mut self, _play: &mut PlayState) {
        if self.actor.killed {
            return;
        }
        let p = TYPE.get(self.actor.params);
        if matches!(p, WARP_DUNGEON_ADULT | WARP_BLUE_CRYSTAL | WARP_PURPLE_CRYSTAL) {
            self.skel.update();
            if p != WARP_DUNGEON_ADULT {
                return;
            }
        }
        let temp_f0 = 1.0 - (2.0 - self.unk_194) / 1.7;
        if p != WARP_YELLOW && p != WARP_DESTINATION && p != WARP_ORANGE && p != WARP_GREEN && p != WARP_RED {
            self.unk_19c += (temp_f0 * 15.0) as i16 as f32;
        }
        if p == WARP_DESTINATION {
            self.unk_19c -= (temp_f0 * 2.0) as i16 as f32;
        }
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        r.values = vec![self.unk_194, self.unk_198, self.unk_19c, self.light_ray_alpha, self.warp_alpha, self.crystal_alpha];
        if self.skeleton.is_some() {
            r.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        }
        r.switches = vec![TYPE.get(self.actor.params) as u16 as u32, self.unk_1ae as u16 as u32, self.unk_1b0 as u16 as u32];
        r
    }

    /// `DoorWarp1_Draw` for the warps (`DoorWarp1_DrawWarp`): the warp's ring raised by
    /// `unk_194 × 230` and widened by `unk_1AE`, then, with rays, the rays' raised by `unk_198 × 60`
    /// and widened by `unk_1B0`; both from the warp 1 above its position, their textures scrolling
    /// by `play->state.frames` (twice as fast for the rays) and `unk_19C`, prim and env colours by
    /// `temp_f0` (or the coloured warps' own). The adult's draws its crystal first
    /// (`DoorWarp1_DrawBlueCrystal`), the crystals only themselves.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let ([params, unk_1ae, unk_1b0], v) = (rs.switches.as_slice(), rs.values.as_slice()) else { return };
        if v.len() < 6 {
            return;
        }
        let params = *params as u16 as i16;
        if let (WARP_DUNGEON_ADULT | WARP_BLUE_CRYSTAL | WARP_PURPLE_CRYSTAL, Some(skeleton), Some(joints)) = (params, &self.skeleton, &rs.joints) {
            // gDPSetPrimColor(0xFF, 0xFF, ..), gDPSetEnvColor by the crystal.
            let a = v[rs::CRYSTAL_ALPHA] as u8;
            let purple = params == WARP_PURPLE_CRYSTAL;
            let (bake, prim, env) = if purple { (BAKE_PURPLE_CRYSTAL, [255, 255, 255, a], [150, 0, 100, a]) } else { (BAKE_BLUE_CRYSTAL, [200, 255, 255, a], [0, 100, 255, a]) };
            let mut sv = SegmentValues::default();
            sv.prim[SEG_COLOR as usize] = Some(prim);
            sv.env[SEG_COLOR as usize] = Some(env);
            out.xlu.push(DrawCmd {
                mesh: MeshKey::named(keys::bake(bake)),
                transform: oot_game::play::actor_draw_matrix(rs),
                bones: skeleton.pose(joints),
                params: DrawParams { segments: Some(sv), ..Default::default() },
            });
        }
        if matches!(params, WARP_BLUE_CRYSTAL | WARP_PURPLE_CRYSTAL) {
            return;
        }
        let (unk_1ae, unk_1b0) = (*unk_1ae as u16 as i16, *unk_1b0 as u16 as i16);
        let (unk_194, unk_198, unk_19c, ray_alpha, warp_alpha) = (v[rs::UNK_194], v[rs::UNK_198], v[rs::UNK_19C], v[rs::RAY_ALPHA], v[rs::WARP_ALPHA]);
        let sp_ec = play.state_frames.wrapping_mul(10);
        let sp_e8 = if unk_194 >= 1.0 { 0.0 } else { 1.0 - unk_194 };
        let sp_e4 = if unk_198 >= 1.0 { 0.0 } else { 1.0 - unk_198 };
        let temp_f0 = 1.0 - (2.0 - unk_194) / 1.7;
        // The coloured warps' prim and env, or the blue warp's by temp_f0.
        let colors = |alpha: f32| -> ([u8; 4], [u8; 4]) {
            let a = alpha as u8;
            match params {
                WARP_YELLOW => ([255, 255, 255, a], [200, 255, 0, 255]),
                WARP_ORANGE => ([255, 255, 255, a], [255, 150, 0, 255]),
                WARP_GREEN => ([255, 255, 255, a], [0, 200, 0, 255]),
                WARP_RED => ([255, 255, 255, a], [255, 50, 0, 255]),
                _ => ([(255.0 * temp_f0) as u8, 255, 255, a], [0, (255.0 * temp_f0) as u8, 255, 255]),
            }
        };
        // Matrix_Translate(world.x, world.y + 1, world.z, MTXMODE_NEW): segment 0x0A.
        let p = rs.pos;
        let base = MtxF::set_translate(p.x, p.y + 1.0, p.z);
        let draw_ring = |out: &mut DrawOut, raise: f32, width: i16, widen: f32, scroll_y: i32, scroll_x: u32, alpha: f32| {
            let mut m = base;
            m.translate(0.0, raise, 0.0);
            let xz = (width as f32 * widen) / 100.0 + 1.0;
            m.scale(xz, 1.0, xz);
            let (prim, env) = colors(alpha);
            let mut sv = SegmentValues::default();
            sv.read(SEG_SCROLL, &portal_scroll(scroll_x, scroll_y));
            sv.prim[SEG_COLOR as usize] = Some(prim);
            sv.env[SEG_COLOR as usize] = Some(env);
            out.xlu.push(DrawCmd {
                mesh: MeshKey::named(keys::bake(BAKE_PORTAL)),
                transform: Mat4::IDENTITY,
                bones: vec![base.to_mat4(), m.to_mat4()],
                params: DrawParams { segments: Some(sv), ..Default::default() },
            });
        };
        // The warp: -((s16)(unk_19C + unk_19C) & 511).
        let y1 = -(((unk_19c + unk_19c) as i32 as i16 as i32) & 511);
        draw_ring(out, unk_194 * 230.0, unk_1ae, sp_e8, y1, sp_ec & 0xFF, warp_alpha);
        if ray_alpha > 0.0 {
            let sp_ec2 = sp_ec.wrapping_mul(2);
            let y2 = -((unk_19c as i32 as i16 as i32) & 511);
            // The coloured warps' rays take warpAlpha (their cases' gDPSetPrimColor), the others
            // lightRayAlpha.
            let alpha = if matches!(params, WARP_YELLOW | WARP_ORANGE | WARP_GREEN | WARP_RED) { warp_alpha } else { ray_alpha };
            draw_ring(out, unk_198 * 60.0, unk_1b0, sp_e4, y2, sp_ec2 & 0xFF, alpha);
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
