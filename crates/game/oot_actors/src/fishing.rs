//! `ovl_Fishing` (`Fishing`): the fishing pond: its owner, its fish and all that's round them. The
//! overlay keeps nearly everything in file statics its instances share (`Statics`), so one of them, the
//! owner, moves and draws the rod, the line, the lure, the scenery and the particles.
//!
//! - **The owner** (`fishing_owner`): 20 rupees for the rod, the biggest fish weighed (`HIGH_SCORE(HS_FISHING)`,
//!   a record for each age), the prizes: a heart piece for a child's fish of 50 and over, the golden scale
//!   for an adult's of 60, rupees by its size else. Talk, small talk, and the way out: he wants the rod
//!   back. An adult can hook his cap, and lose it in the pond (50 rupees).
//! - **The rod** (`fishing_lure`): Player casts it (`func_8083C6B8`, `unk_860` 1), and the lure flies,
//!   falls, floats, is wound in (A, faster with R) and wiggled (the stick, B). The line is 200 lengths of
//!   5, moved from both ends in turn. The sinking lure lies in one of four places once the age's prize is won.
//! - **The fish** (`fishing_fish`): 15, and by the fourth game a loach or two. They look at the lure, bite,
//!   have to be hooked (the stick down, or A) in time, and pull; the loach comes up now and then.
//!   The aquarium's shows the record.
//! - **The rest** (`fishing_props`, `fishing_effects`): the reeds, the lily pads, the small fish; the
//!   ripples, the splashes, the rain. The weather goes by the games paid for: murky water on every
//!   eighth, storms on the one before.
//! - What the C works out as it draws (the fish's mouths, the rod, the line, the lure's hooks) is worked
//!   out in `draw_update`; `fishing_draw` draws it.
//!
//! The debug registers are left out, and `sReelLock`, a piracy check's (0 on this version).
//!
//! `@bug (game)`: the biggest fish's splashes are left at the middle size (`Fishing_SplashBySize`'s two
//! `if`s that should be `else if`s); a prize that isn't taken at once is offered again as the golden
//! scale, whatever it was (`Fishing_HandleOwnerDialog`'s 23).
//!
//! Params: under 100 the owner (it's placed as 0xFFFF, and becomes 1); 100 on the fish, by
//! `sFishInits`' row; 200 the aquarium's.
//!
//! Flags: none of the scene's; the records, the prizes, the games played and the cap are bits of
//! `HIGH_SCORE(HS_FISHING)`.

use eng_collision::math3d::Sphere16;
use eng_math::{atan2_s, binang_to_rad, f2s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::SEQ_PLAYER_BGM_MAIN;
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::SfxPos;
use oot_game::collision_check::*;
use oot_game::lights::{LightInfo, LightNode};
use oot_game::message::HS_FISHING;
use oot_game::pack::MeshBake;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, SkelAnimeStd};

use crate::bg_mori::actor_base;
use crate::boss_ganondrof::SUB_CAM_ID_DONE;
use crate::fishing_effects::{FISHING_EFFECT_COUNT, FishingEffect};
use crate::fishing_props::{FishingGroupFish, FishingProp, GROUP_FISH_COUNT, POND_PROP_COUNT, init_group_fishes, init_pond_props};
use crate::player::{BODYPART_R_HAND, Player};

/// `ACTOR_FISHING` (`actor_table.h`).
pub const ACTOR_FISHING: i16 = 0x00FE;
pub const OBJECT: &str = "object_fish";

/// `EN_FISH_OWNER`, `EN_FISH_PARAM`, `EN_FISH_AQUARIUM` (`z_fishing.h`).
pub const EN_FISH_OWNER: i16 = 1;
pub const EN_FISH_PARAM: i16 = 100;
pub const EN_FISH_AQUARIUM: i16 = 200;

/// `HS_FISH_*` (`save.h`): `HIGH_SCORE(HS_FISHING)`'s bits.
pub const HS_FISH_LENGTH_CHILD: i32 = 0x7F;
pub const HS_FISH_LENGTH_ADULT: i32 = 0x7F00_0000;
pub const HS_FISH_CHEAT_CHILD: i32 = 0x80;
pub const HS_FISH_CHEAT_ADULT: i32 = 0x8000_0000u32 as i32;
pub const HS_FISH_PLAYED_CHILD: i32 = 0x100;
pub const HS_FISH_PLAYED_ADULT: i32 = 0x200;
pub const HS_FISH_PRIZE_CHILD: i32 = 0x400;
pub const HS_FISH_PRIZE_ADULT: i32 = 0x800;
pub const HS_FISH_STOLE_HAT: i32 = 0x1000;
pub const HS_FISH_PLAYED: i32 = 0x1_0000;

/// `FishingLureTypes`.
pub const FS_LURE_STOCK: u8 = 0;
pub const FS_LURE_UNK: u8 = 1;
pub const FS_LURE_SINKING: u8 = 2;

/// `FishingOwnerHair`.
pub const FS_OWNER_BALD: u8 = 0;
pub const FS_OWNER_CAPPED: u8 = 1;
pub const FS_OWNER_HAIR: u8 = 2;

/// `LINE_SEG_COUNT`, `SINKING_LURE_SEG_COUNT`.
pub const LINE_SEG_COUNT: usize = 200;
pub const SINKING_LURE_SEG_COUNT: usize = 20;

/// `ENKANBAN_FISHING` (`z_en_kanban.h`).
const ENKANBAN_FISHING: i16 = 0x300;

/// The owner's `sfx_pos`es: `sSoundPos` (the lure's), `sFishingStormSfxPos`, `sStreamSfxProjectedPos`.
pub(crate) const SFX_LURE: u8 = 0;
pub(crate) const SFX_STORM: u8 = 1;
pub(crate) const SFX_STREAM: u8 = 2;

/// `Fishing_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_FISHING,
    name: "Fishing",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `thisx->params`: which of the pond's.
pub const TYPE: Field = Field::whole(
    "params",
    Kind::Named(&[
        (-1, "the owner (as placed)"),
        (EN_FISH_OWNER as i32, "EN_FISH_OWNER"),
        (100, "EN_FISH_PARAM: fish 0"),
        (101, "fish 1"),
        (102, "fish 2"),
        (103, "fish 3"),
        (104, "fish 4"),
        (105, "fish 5"),
        (106, "fish 6"),
        (107, "fish 7"),
        (108, "fish 8"),
        (109, "fish 9"),
        (110, "fish 10"),
        (111, "fish 11"),
        (112, "fish 12"),
        (113, "fish 13"),
        (114, "fish 14"),
        (115, "loach 0"),
        (116, "loach 1"),
        (EN_FISH_AQUARIUM as i32, "EN_FISH_AQUARIUM"),
    ]),
    "the owner (what's placed), or what he spawns: a fish of the pond, or the aquarium's",
);

/// Fishing's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[FlagUse::new(Flag::Other("HIGH_SCORE(HS_FISHING)")).reads().sets().note("the records, the prizes won, the games played (the weather, the loaches), the owner's cap")],
    todo: false,
    objects: &[],
    texts: &[
        // Fishing_HandleOwnerDialog, in fishing_owner.
        TextLine::new(0x4093).cond("no rod out, an adult's first visit after a game as a child"),
        TextLine::new(0x407B).cond("no rod out: 20 rupees to fish, or not"),
        TextLine::new(0x4084).cond("the rod out: the fish weighed, a talk, or stop"),
        TextLine::new(0x4097).cond("his cap on the hook: give it back, or not"),
        TextLine::new(0x407C).cond("paid, no Rumble Pak"),
        TextLine::new(0x407D).cond("paid, a Rumble Pak in").note("a pad with a motor"),
        TextLine::new(0x407E).cond("not enough rupees"),
        TextLine::new(0x002D).cond("not fishing"),
        TextLine::new(0x407F).cond("the rules: understood, or again"),
        TextLine::new(0x4080).cond("the rules understood: the record, and off"),
        TextLine::new(0x40B2).cond("the cap given back"),
        TextLine::new(0x408C).cond("nothing to weigh"),
        TextLine::new(0x40B0).cond("a record with the sinking lure"),
        TextLine::new(0x4086).cond("a record"),
        TextLine::new(0x408B).cond("not a record"),
        TextLine::new(0x409B).cond("a loach"),
        TextLine::new(0x4088).cond("a talk, after half an hour of play"),
        TextLine::new(0x4096).cond("a talk, on a foggy day"),
        TextLine::new(0x408D).cond("a talk"),
        TextLine::new(0x40AF).cond("a talk with the sinking lure on, in 0x408D's place"),
        TextLine::new(0x408E).cond("a talk"),
        TextLine::new(0x408F).cond("a talk"),
        TextLine::new(0x4094).cond("a talk, adult"),
        TextLine::new(0x4095).cond("a talk, adult"),
        TextLine::new(0x4085).cond("stopping, nothing caught"),
        TextLine::new(0x4092).cond("stopping, as a child"),
        TextLine::new(0x409C).cond("the loach's prize given"),
        // Fishing_UpdateOwner.
        TextLine::new(0x4087).cond("his cap hooked"),
        TextLine::new(0x409E).cond("leaving with the rod"),
        TextLine::new(0x409A).cond("the sinking lure found: use it, or not"),
        TextLine::new(0x40B3).cond("the cap sunk: 50 rupees"),
        // Fishing_UpdateFish, in fishing_fish.
        TextLine::new(0x4081).cond("a bite, not hooked in time"),
        TextLine::new(0x4082).cond("a fish lost"),
        TextLine::new(0x409F).cond("caught, 75 and over: keep it, or not"),
        TextLine::new(0x4091).cond("caught, 50 and over: keep it, or not"),
        TextLine::new(0x4083).cond("caught: keep it, or not"),
        TextLine::new(0x4099).cond("a loach caught: keep it, or not"),
        TextLine::new(0x4098).cond("the one in hand is bigger: keep which"),
        // Fishing_HandleAquariumDialog.
        TextLine::new(0x40B1).cond("the aquarium, a record with the sinking lure"),
        TextLine::new(0x4089).cond("the aquarium, a record"),
        TextLine::new(0x40AE).cond("the aquarium, no record"),
    ],
};

/// `sJntSphElementsInit`'s element, for each rock and post.
const JNT_SPH_ELEMENT: ColliderJntSphElementInit = ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x10 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    limb: 0,
    model_sphere: Sphere16 { center: [0, 0, 0], radius: 30 },
    scale: 100,
};
/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit = ColliderInit {
    col_type: COL_MATERIAL_NONE,
    at_flags: AT_TYPE_ENEMY,
    ac_flags: AC_NONE | AC_TYPE_PLAYER,
    oc_flags1: OC1_ON | OC1_TYPE_PLAYER,
    oc_flags2: OC2_TYPE_1,
    shape: COLSHAPE_JNTSPH,
};
/// The rocks and the posts come first in `sPondPropInits`: 12.
const POND_COLLIDER_COUNT: usize = 12;

/// `sFishInits`: `isLoach`, `pos`, `baseLength`, `perception`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishInit {
    pub is_loach: bool,
    pub pos: [i16; 3],
    pub base_length: u8,
    pub perception: f32,
}

const fn fish(pos: [i16; 3], base_length: u8, perception: f32) -> FishInit {
    FishInit { is_loach: false, pos, base_length, perception }
}
const fn loach(pos: [i16; 3], base_length: u8) -> FishInit {
    FishInit { is_loach: true, pos, base_length, perception: 0.0 }
}

pub const FISH_INITS: [FishInit; 17] = [
    fish([666, -45, 354], 38, 0.1),
    fish([681, -45, 240], 36, 0.1),
    fish([670, -45, 90], 41, 0.05),
    fish([615, -45, -450], 35, 0.2),
    fish([500, -45, -420], 39, 0.1),
    fish([420, -45, -550], 44, 0.05),
    fish([-264, -45, -640], 40, 0.1),
    fish([-470, -45, -540], 34, 0.2),
    fish([-557, -45, -430], 54, 0.01),
    fish([-260, -60, -330], 47, 0.05),
    fish([-500, -60, 330], 42, 0.06),
    fish([428, -40, -283], 33, 0.2),
    fish([409, -70, -230], 57, 0.0),
    fish([450, -67, -300], 63, 0.0),
    fish([-136, -65, -196], 71, 0.0),
    loach([-561, -35, -547], 45),
    loach([667, -35, 317], 43),
];

/// The overlay's statics. (`sReelLineUnk` is never read; `sFishingMain` is known by its handle.)
#[derive(Debug, Default)]
pub struct Statics {
    /// `sFishingMain`: the owner.
    pub fishing_main: Option<ActorHandle>,
    pub storm_strength: f32,
    pub storm_strength_target: u8,
    pub fishing_storm_shade: f32,
    pub storm_sfx_freq_scale: f32,
    /// `sSinkingLureLocation`: 0 nowhere, else `sSinkingLureLocations`' row and 1.
    pub sinking_lure_location: u8,
    pub fish_on_hand_length: f32,
    pub is_rod_visible: bool,
    pub fish_length_to_weigh: u16,
    pub fishing_caught_text_delay: u8,
    pub fishing_time_played: i32,
    pub owner_theft_timer: i16,
    pub owner_hair: u8,
    /// `sIsOwnersHatHooked`, `sIsOwnersHatSunk`: his cap is on the hook; is sinking.
    pub is_owners_hat_hooked: bool,
    pub is_owners_hat_sunk: bool,
    /// `sRodCastState`: 0 in hand, 1 the lure in the air, 2 landing, 3 out, 4 a fish on, 5 landed.
    pub rod_cast_state: i16,
    pub fish_mouth_offset: Vec3,
    pub d_80b7a6a4: u8,
    pub rod_bend_rot_y: f32,
    pub d_80b7a6ac: f32,
    pub d_80b7a6b0: f32,
    pub d_80b7a6b4: f32,
    pub d_80b7a6b8: f32,
    pub d_80b7a6bc: f32,
    pub d_80b7a6c0: f32,
    pub stick_adj_x_prev: i16,
    pub stick_adj_y_prev: i16,
    /// `sFishingPlayerCinematicState`: 0 none, 1 to 3 the lure's camera, 10 and 11 the owner's "the rod",
    /// 20 to 22 the sinking lure found, 100 a catch.
    pub fishing_player_cinematic_state: u8,
    pub fishing_cinematic_timer: u8,
    pub sinking_lure_found: bool,
    pub fish_group_var: f32,
    /// `sLinkAge`: an adult.
    pub adult: bool,
    pub fishing_foggy: bool,
    pub storm_chance_timer: u8,
    pub fishing_record_length: f32,
    pub fish_on_hand_is_loach: bool,
    pub fish_game_number: u8,
    pub lure_caught_with: u8,
    pub fish_fight_time: i16,
    pub pond_owner_text_id_index: u8,
    pub fishes_caught: u16,
    pub fishing_caught_text_id: u16,
    pub lure_camera_zoom_level: i8,
    pub owner_head_pos: Vec3,
    pub eff_owners_hat_rot: [i16; 3],
    pub lure_move_delay: u8,
    /// `sRumbleDelay`: a random number's called for, or not, by it.
    pub rumble_delay: i16,
    pub fishing_music_delay: i16,
    pub fishing_hooked_fish: Option<ActorHandle>,
    /// `sFishingPlayingState`: 0 no rod, 1 just given, 2 fishing.
    pub fishing_playing_state: i16,
    pub lure_timer: i16,
    pub d_80b7e0b0: i16,
    pub d_80b7e0b2: i16,
    pub rod_cast_timer: i16,
    pub lure_equipped: u8,
    pub lure_pos: Vec3,
    pub lure_draw_pos: Vec3,
    pub lure_rot: Vec3,
    pub lure_pos_delta: Vec3,
    pub lure_cast_delta: Vec3,
    pub lure1_rotate: f32,
    pub lure_pos_z_offset: f32,
    pub lure_rot_x_target: f32,
    pub lure_rot_x_step: f32,
    pub d_80b7e114: i8,
    pub rod_pullback: i16,
    pub d_80b7e118: u8,
    pub rod_reeling_speed: f32,
    pub wiggle_attraction: u8,
    pub lure_bit_timer: i16,
    pub line_hooked: bool,
    pub lure_line_seg_pos_delta: Vec3,
    pub lure_wiggle_rot_y_target: f32,
    pub lure_wiggle_pos_y: f32,
    pub lure_wiggle_rot_y: i16,
    pub lure_wiggle_sign: f32,
    /// `sRodLineSpooled`: 200 is all of it.
    pub rod_line_spooled: f32,
    pub d_80b7e148: f32,
    pub fishing_line_scale: f32,
    pub d_80b7e150: i16,
    pub reel_line_pos_step: f32,
    pub rod_tip_pos: Vec3,
    pub reel_line_pos: Vec<Vec3>,
    pub reel_line_rot: Vec<Vec3>,
    pub lure_hook_ref_pos: [Vec3; 2],
    pub lure_hook_rot_y: [f32; 2],
    pub rod_hit_timer: u8,
    pub sinking_lure_pos: [Vec3; SINKING_LURE_SEG_COUNT],
    pub sinking_lure_segment_index: i16,
    pub sub_cam_eye: Vec3,
    pub sub_cam_at: Vec3,
    pub sub_cam_id: i16,
    pub catch_cam_x: f32,
    pub sub_cam_vel_factor: f32,
    pub d_80b7fed0: f32,
    pub sinking_lure_base_pos: Vec3,
    pub sinking_lure_held_y: f32,
    pub pond_props: Vec<FishingProp>,
    pub group_fishes: Vec<FishingGroupFish>,
    /// `sFishGroupAngle1` to `3`.
    pub fish_group_angles: [f32; 3],
    pub effects: Vec<FishingEffect>,
}

impl Statics {
    /// The statics as the overlay is loaded with them.
    fn loaded() -> Statics {
        Statics {
            is_rod_visible: true,
            fish_mouth_offset: Vec3::new(500.0, 500.0, 0.0),
            reel_line_pos: vec![Vec3::ZERO; LINE_SEG_COUNT],
            reel_line_rot: vec![Vec3::ZERO; LINE_SEG_COUNT],
            pond_props: vec![FishingProp::default(); POND_PROP_COUNT],
            group_fishes: vec![FishingGroupFish::default(); GROUP_FISH_COUNT],
            effects: vec![FishingEffect::default(); FISHING_EFFECT_COUNT],
            ..Default::default()
        }
    }

    /// Has the age's prize been won (`HS_FISH_PRIZE_CHILD`, `HS_FISH_PRIZE_ADULT`)?
    pub(crate) fn prize_won(&self, play: &PlayState) -> bool {
        high_score(play) & if self.adult { HS_FISH_PRIZE_ADULT } else { HS_FISH_PRIZE_CHILD } != 0
    }
}

/// Where the statics are kept: taken out by whichever instance is at work (`take`), and put back.
#[derive(Default)]
struct Slot(Option<Box<Statics>>);

/// The statics, in place.
pub fn st(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Slot>(ACTOR_FISHING).0.get_or_insert_with(|| Box::new(Statics::loaded()))
}

pub(crate) fn take(play: &mut PlayState) -> Box<Statics> {
    play.overlay_static::<Slot>(ACTOR_FISHING).0.take().unwrap_or_else(|| Box::new(Statics::loaded()))
}

pub(crate) fn put(play: &mut PlayState, s: Box<Statics>) {
    play.overlay_static::<Slot>(ACTOR_FISHING).0 = Some(s);
}

/// `HIGH_SCORE(HS_FISHING)`.
pub(crate) fn high_score(play: &PlayState) -> i32 {
    play.save.high_scores[HS_FISHING as usize]
}
pub(crate) fn high_score_mut(play: &mut PlayState) -> &mut i32 {
    &mut play.save.high_scores[HS_FISHING as usize]
}

/// `Math_Atan2F(x, y)`.
pub(crate) fn atan2f(x: f32, y: f32) -> f32 {
    binang_to_rad(atan2_s(x, y))
}

/// `SkinMatrix_Vec3fMtxFMultXYZW(&play->viewProjectionMtxF, ..)`, without its w.
pub(crate) fn project(play: &PlayState, pos: Vec3) -> Vec3 {
    (play.view_proj * pos.extend(1.0)).truncate()
}

/// `Fishing_SmoothStepToS`: the step it took.
pub(crate) fn smooth_step_to_s(v: &mut i16, target: i16, scale: i16, step: i16) -> i16 {
    let diff = target.wrapping_sub(*v);
    let mut step_size = (diff as i32 / scale as i32) as i16;
    if step_size > step {
        step_size = step;
    }
    if (step_size as i32) < -(step as i32) {
        step_size = step.wrapping_neg();
    }
    *v = v.wrapping_add(step_size);
    step_size
}

/// `SEQCMD_STOP_SEQUENCE(SEQ_PLAYER_BGM_MAIN, fade)`.
pub(crate) fn stop_bgm(play: &mut PlayState, fade: u8) {
    play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, fade));
}

/// `SEQCMD_PLAY_SEQUENCE(SEQ_PLAYER_BGM_MAIN, 0, prio, seq)`: `prio` (`seqArgs`) is the id's upper byte.
pub(crate) fn play_bgm(play: &mut PlayState, seq_args: u16, seq: u16) {
    play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, (seq_args << 8) | seq));
}

/// What the overlay reads of Player.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Link {
    pub pos: Vec3,
    pub speed: f32,
    pub yaw: i16,
    pub floor_height: f32,
    pub state1: u32,
    pub unk_860: i16,
    /// `bodyPartsPos[PLAYER_BODYPART_R_HAND]`.
    pub r_hand: Vec3,
}

/// Player as he is now.
pub(crate) fn link(play: &PlayState) -> Link {
    play.player.and_then(|h| play.actors.downcast::<Player>(h)).map_or_else(Link::default, |p| Link {
        pos: p.actor.world_pos,
        speed: p.actor.speed_xz,
        yaw: p.actor.shape_rot.y,
        floor_height: p.actor.floor_height,
        state1: p.state1,
        unk_860: p.unk_860,
        r_hand: p.body_parts_pos[BODYPART_R_HAND],
    })
}

/// `f` with Player.
pub(crate) fn with_player<R>(play: &mut PlayState, f: impl FnOnce(&mut Player) -> R) -> Option<R> {
    play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)).map(f)
}

/// The three skeletons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Model {
    Owner,
    Fish,
    Loach,
}

impl Model {
    /// The skeleton, its animation and its limbs' count.
    pub const fn names(self) -> (&'static str, &'static str, usize) {
        match self {
            Model::Owner => ("gFishingOwnerSkel", "gFishingOwnerAnim", 8),
            Model::Fish => ("gFishingFishSkel", "gFishingFishAnim", 15),
            Model::Loach => ("gFishingLoachSkel", "gFishingLoachAnim", 11),
        }
    }

    /// `SkelAnime_InitFlex`, `Animation_MorphToLoop(.., 0.0f)`.
    pub fn skel_anime(self, play: &PlayState) -> anyhow::Result<SkelAnimeStd> {
        let (_, anim, limbs) = self.names();
        let assets = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no assets"))?;
        let anim = assets.animation(OBJECT, anim)?;
        let last = anim.last_frame();
        let mut skel = SkelAnimeStd::init_flex(limbs, None);
        skel.change(anim, 1.0, 0.0, last, ANIMMODE_LOOP, 0.0);
        Ok(skel)
    }
}

pub struct Fishing {
    pub actor: Actor,
    pub is_loach: bool,
    /// `lilyTimer`: the pads near it bob.
    pub lily_timer: u8,
    pub unk_152: u8,
    pub unk_154: i16,
    pub unk_156: u8,
    /// `unk_157`: never set.
    pub unk_157: u8,
    pub fish_state: i16,
    pub fish_state_next: i16,
    /// `stateAndTimer`: the owner's talk's state; a fish's frames.
    pub state_and_timer: i16,
    pub unk_15e: i16,
    /// `unk_160`, `unk_162`, `unk_164`: a fish's turn beyond `shape.rot`; the owner's eye's texture, his
    /// blink and his head's turn.
    pub unk_160: i16,
    pub unk_162: i16,
    pub unk_164: i16,
    pub rotation_target: Rot,
    pub fish_limb23_rot_y_delta: i16,
    pub unk_16e: i16,
    pub fish_limb_d_rot_z_delta: i16,
    pub fish_limb_ef_rot_y_delta: i16,
    pub fish_limb89_rot_y_delta: i16,
    pub fish_limb4_rot_y_delta: i16,
    pub unk_178: i16,
    pub timer_array: [i16; 4],
    pub unk_184: f32,
    pub speed_target: f32,
    pub fish_limb_rot_phase: f32,
    pub unk_190: f32,
    pub unk_194: f32,
    pub fish_limb_rot_phase_step: f32,
    pub fish_limb_rot_phase_mag: f32,
    pub bump_timer: i16,
    pub unk_1a2: i16,
    pub unk_1a4: i16,
    pub perception: f32,
    pub fish_length: f32,
    pub rotation_step: f32,
    pub fish_target_pos: Vec3,
    pub fish_mouth_pos: Vec3,
    pub loach_rot_y_delta: [i16; 3],
    pub bubble_time: u8,
    pub is_aquarium_message: bool,
    pub aquarium_wait_timer: u8,
    pub keep_state: u8,
    pub skel: SkelAnimeStd,
    pub light_node: Option<LightNode>,
    pub light_info: LightInfo,
    /// The rocks' and the posts', the owner's.
    pub collider: ColliderJntSph,
    /// `sSoundPos`, `sFishingStormSfxPos`, `sStreamSfxProjectedPos`: the owner's.
    pub sfx_vecs: [Vec3; 3],
    /// The owner's draw, packed (`fishing_draw`).
    pub(crate) drawn: crate::fishing_draw::Drawn,
}

impl Fishing {
    /// `Fishing_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let params = TYPE.get(actor.params) as i16;
        let model = if params < EN_FISH_PARAM {
            Model::Owner
        } else if params < EN_FISH_PARAM + 15 || params == EN_FISH_AQUARIUM {
            Model::Fish
        } else {
            Model::Loach
        };
        let skel = match model.skel_anime(play) {
            Ok(s) => s,
            Err(e) => {
                log::error!("Fishing: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        // sInitChain.
        actor.target_mode = 5;
        actor.target_arrow_offset = 0.0;
        actor.shape_init(0.0, ShadowDraw::None, 0.0);
        let mut this = Fishing {
            actor,
            is_loach: false,
            lily_timer: 0,
            unk_152: 0,
            unk_154: 0,
            unk_156: 0,
            unk_157: 0,
            fish_state: 0,
            fish_state_next: 0,
            state_and_timer: 0,
            unk_15e: 0,
            unk_160: 0,
            unk_162: 0,
            unk_164: 0,
            rotation_target: Rot::default(),
            fish_limb23_rot_y_delta: 0,
            unk_16e: 0,
            fish_limb_d_rot_z_delta: 0,
            fish_limb_ef_rot_y_delta: 0,
            fish_limb89_rot_y_delta: 0,
            fish_limb4_rot_y_delta: 0,
            unk_178: 0,
            timer_array: [0; 4],
            unk_184: 0.0,
            speed_target: 0.0,
            fish_limb_rot_phase: 0.0,
            unk_190: 0.0,
            unk_194: 0.0,
            fish_limb_rot_phase_step: 0.0,
            fish_limb_rot_phase_mag: 0.0,
            bump_timer: 0,
            unk_1a2: 0,
            unk_1a4: 0,
            perception: 0.0,
            fish_length: 0.0,
            rotation_step: 0.0,
            fish_target_pos: Vec3::ZERO,
            fish_mouth_pos: Vec3::ZERO,
            loach_rot_y_delta: [0; 3],
            bubble_time: 0,
            is_aquarium_message: false,
            aquarium_wait_timer: 0,
            keep_state: 0,
            skel,
            light_node: None,
            light_info: LightInfo::point_no_glow(0, 0, 0, [0; 3], 0),
            collider: ColliderJntSph::new(&JNT_SPH_INIT, &[JNT_SPH_ELEMENT; POND_COLLIDER_COUNT]),
            sfx_vecs: [Vec3::ZERO; 3],
            drawn: Default::default(),
        };
        st(play).adult = play.save.adult;
        if model == Model::Owner {
            this.init_owner(play);
        } else {
            this.init_fish(play, params);
        }
        Box::new(this)
    }

    /// `Fishing_Init`'s owner, and the pond with him.
    fn init_owner(&mut self, play: &mut PlayState) {
        self.actor.params = EN_FISH_OWNER;
        self.actor.shape_rot.y = -0x6000;
        self.actor.world_pos = Vec3::new(160.0, -2.0, 1208.0);
        self.actor.scale = Vec3::splat(0.011);
        self.actor.focus_pos = self.actor.world_pos + Vec3::new(0.0, 75.0, 0.0);
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY;
        let mut s = take(play);
        let record = high_score(play);
        s.owner_hair = if !s.adult {
            FS_OWNER_HAIR
        } else if record & HS_FISH_STOLE_HAT != 0 {
            FS_OWNER_BALD
        } else {
            FS_OWNER_CAPPED
        };
        s.owner_theft_timer = 20;
        play.env_statics.time_speed = 1;
        s.fishing_playing_state = 0;
        s.fishing_music_delay = 10;
        stop_bgm(play, 1);
        s.fishing_record_length = if !s.adult {
            match record & HS_FISH_LENGTH_CHILD {
                0 => 40.0, // 6 lbs
                l => l as f32,
            }
        } else {
            match (record & HS_FISH_LENGTH_ADULT) >> 0x18 {
                0 => 45.0, // 7 lbs
                l => l as f32,
            }
        };
        s.fish_game_number = ((record & (HS_FISH_PLAYED * 255)) >> 0x10) as u8;
        s.fishing_foggy = s.fish_game_number & 7 == 7;
        if let Some(scene) = &mut play.scene {
            scene.draw.room_draw_params[0] = if s.fishing_foggy { 90 } else { 40 };
        }
        s.storm_chance_timer = if s.fish_game_number & 7 == 6 { 100 } else { 0 };
        s.effects.fill(FishingEffect::default());
        s.pond_props.fill(FishingProp::default());
        init_group_fishes(&mut s, play);
        init_pond_props(&mut s, play, &mut self.collider);
        let fish_count = match (s.fish_game_number & 3 == 3, s.adult) {
            (true, true) => 16,
            (true, false) => 17,
            _ => 15,
        };
        put(play, s);
        let _ = play.actor_spawn_as_child(&mut self.actor, crate::en_kanban::ACTOR_EN_KANBAN, Vec3::new(53.0, -17.0, 982.0), [0; 3], ENKANBAN_FISHING);
        let _ = play.actor_spawn(ACTOR_FISHING, Vec3::ZERO, [0; 3], EN_FISH_AQUARIUM);
        for (i, fish) in FISH_INITS.iter().enumerate().take(fish_count) {
            let yaw = f2s(play.rand.zero_float(0x1_0000 as f32));
            let [x, y, z] = fish.pos.map(|v| v as f32);
            let _ = play.actor_spawn(ACTOR_FISHING, Vec3::new(x, y, z), [0, yaw, 0], EN_FISH_PARAM + i as i16);
        }
    }

    /// `Fishing_Init`'s fish.
    fn init_fish(&mut self, play: &mut PlayState, params: i16) {
        self.skel.update();
        if params == EN_FISH_AQUARIUM {
            self.fish_state = 100;
            // Actor_ChangeCategory.
            self.actor.category = ACTORCAT_PROP;
            self.actor.target_mode = 0;
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY;
            self.light_node = play.light_ctx.insert_light(self.light_info);
        } else {
            self.fish_state = 10;
            self.fish_state_next = 10;
            let init = FISH_INITS[((params - EN_FISH_PARAM) as usize).min(FISH_INITS.len() - 1)];
            self.is_loach = init.is_loach;
            self.perception = init.perception;
            self.fish_length = init.base_length as f32;
            self.fish_length += play.rand.zero_float(4.99999);
            // Now and then a big one's bigger still.
            if self.fish_length >= 65.0 && play.rand.zero_one() < 0.05 {
                self.fish_length += play.rand.zero_float(7.99999);
            }
            if !st(play).adult {
                self.fish_length *= 0.73;
            }
        }
    }

    pub(crate) fn is_owner(&self) -> bool {
        TYPE.get(self.actor.params) as i16 == EN_FISH_OWNER
    }

    /// `sFishInits`' row, a fish's.
    pub(crate) fn fish_index(&self) -> usize {
        (TYPE.get(self.actor.params) as i16 - EN_FISH_PARAM).clamp(0, FISH_INITS.len() as i16 - 1) as usize
    }

    pub(crate) fn model(&self) -> Model {
        match (self.is_owner(), self.is_loach) {
            (true, _) => Model::Owner,
            (_, true) => Model::Loach,
            _ => Model::Fish,
        }
    }
}

impl ActorImpl for Fishing {
    actor_base!();

    fn update(&mut self, play: &mut PlayState) {
        let mut s = take(play);
        if self.is_owner() {
            s.fishing_main = play.cur_actor;
            self.update_owner(&mut s, play);
        } else {
            self.update_fish(&mut s, play);
        }
        put(play, s);
    }

    fn draw_update(&mut self, play: &mut PlayState) {
        let mut s = take(play);
        if self.is_owner() {
            self.draw_update_owner(&mut s, play);
        } else {
            self.draw_update_fish(&s, play);
        }
        put(play, s);
    }

    fn render_state(&self) -> RenderState {
        self.pack()
    }

    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        if self.is_owner() {
            self.draw_owner(rs, play, view, out);
        } else {
            self.draw_fish(rs, play, out);
        }
    }

    /// `Fishing_Destroy`. The statics go with the overlay's last instance.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.is_owner() {
            if let Some(h) = st(play).fishing_main {
                for i in [SFX_LURE, SFX_STORM, SFX_STREAM] {
                    play.audio.stop_sfx_by_pos(SfxPos::ActorVec(h, i));
                }
            }
        } else if self.fish_state == 100 {
            play.light_ctx.remove_light(self.light_node.take());
        }
        let left = play.actors.all().into_iter().any(|h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_FISHING));
        if !left {
            play.overlay_statics.remove(&ACTOR_FISHING);
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0 && self.is_owner()).then_some(ColliderMut::JntSph(&mut self.collider))
    }

    fn sfx_pos(&self, i: u8) -> Vec3 {
        self.sfx_vecs.get(i as usize).copied().unwrap_or(Vec3::ZERO)
    }
}

/// `SUB_CAM_ID_DONE`: no camera of the overlay's.
pub(crate) fn no_sub_cam(s: &Statics) -> bool {
    s.sub_cam_id == SUB_CAM_ID_DONE
}

/// The overlay's meshes.
pub fn bakes() -> Vec<MeshBake> {
    crate::fishing_draw::bakes()
}
