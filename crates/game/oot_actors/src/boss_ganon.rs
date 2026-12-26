//! `Boss_Ganon` (`ovl_Boss_Ganon/z_boss_ganon.c`): Ganondorf, at the top of his tower. Every actor of
//! the fight but his cape (`En_Ganon_Mant`), the organ (`En_Ganon_Organ`) and the floor's tiles
//! (`Bg_Ganon_Otyuka`) is of the one kind, its `params` say which: the scene places him, and he spawns
//! the light balls.
//!
//! The parts: his two cutscenes in `boss_ganon_cs`, the balls in `boss_ganon_balls`, the particles (200,
//! shared) in `boss_ganon_effects`, every draw in `boss_ganon_draw`; here the statics, the init, the
//! fight and the update's end.
//!
//! - **The intro** (`IntroCutscene`): he plays the organ, Zelda in her crystal over him; about 1000
//!   frames and five lines of his, once. A second try starts as he turns round.
//! - **In the air** (`Wait`): round the room's middle, 150 up. Link on the middle tiles (110 a side)
//!   and he pounds the floor (`PoundFloor`: a shock wave, tiles down); every 30 to 93 frames he throws a
//!   light ball (`ChargeLightBall`, `PlayTennis`) which the sword (or the bottle) sends back, him too,
//!   or, under 20 health, half the times the big magic (`ChargeBigMagic`: five balls at once) or the
//!   pound. A shot, or a swing at the ready, and he blocks (`Block`, `unk_A73`).
//! - **Struck by a ball** of his own or his big magic's (`HitByLightBall`): 70 frames helpless; a light
//!   arrow then, or while he charges the big magic, brings him down (`Vulnerable`), 70 frames on the
//!   floor: the sword hurts him by its strength, anything else but the hookshot (which pulls Link to
//!   him) by 2 down to 2 of his 40 health.
//! - **The death** (`DeathAndTowerCutscene`): his last lines, the windows shattering, a white fade into
//!   the tower's outside, where the actor of params 1 goes on with it: he falls dead, Zelda comes down,
//!   and they run.
//!
//! The draw places what the updates read (the hands, the body's parts, the triforce) and gives the
//! cape its four points: `draw_update` here.
//!
//! **@bug (game)**s, kept:
//! - the ball is to miss Link now and then, on `Rand_ZeroOne() < 0`: never;
//! - the big magic's light rays are to fade at `timers[0] < -4`, a timer that stops at 0;
//! - a shot that does nothing plays the sound 0 (`Actor_PlaySfx(&this->actor, 0)`): silence;
//! - the tower's part times its first animation by another one's length (`gGanondorfDefeatedStartAnim`
//!   for `gGanondorfCollapseAnim`), unread;
//! - he's placed with params 0xFFFF and keeps them, and the tiles look for a Ganondorf of params 0 to
//!   know a cutscene's on (`bg_ganon_otyuka`).
//!
//! Left out: the fields nothing reads (`animObjectSlot`: every object is there).
//!
//! Zelda (`En_Zl3` 0x2000, `Statics::zelda`) is moved and told what to do by `boss_ganon_cs`'s `zelda_*`.
//!
//! Placed once: Ganondorf's room (`SCENE_GANONDORF_BOSS`), params 0xFFFF; params 1 in the tower's
//! collapse (`ganon_final`).
//!
//! **Params**: under 0x64 him: 0 (-1 as placed) the fight, 1 the scene on the tower's outside after it.
//! What he and his balls spawn, none of it to be placed: 0x64 the light ball, 0xC8 to 0xD1 the light
//! that closes on him under the light arrow (0xC8 with the burst), 0xFA to 0xFF the big magic gathering,
//! 0x104 to 0x108 the big magic, 0x12C the flash on him, 0x190 the big magic's burst.
//! **Flags**: sets switch 0x14 as he comes; reads and sets `EVENTCHKINF_BEGAN_GANONDORF_BATTLE` (0x78: a
//! second try has the end of the intro only); params 1 reads and sets switch 0x37 (the collapse on: he's
//! gone).

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_math::{approach_f, approach_s, approach_zero_f, cos_s, sin_s, smooth_step_to_f};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ACTORCAT_EXPLOSIVE, ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2, player_play_sfx};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed, TextLine};
use oot_game::audio::SEQ_PLAYER_BGM_MAIN;
use oot_game::audio::bgm::seq_cmd1;
use oot_game::audio::sfx::*;
use oot_game::collision_check::*;
use oot_game::event_chk_inf;
use oot_game::pack::{ForeignAnim, MeshBake};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::scene_table::CustomLensFlare;
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};
use oot_game::sys_matrix::MtxF;

use crate::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
use crate::bg_ganon_otyuka::{ACTOR_BG_GANON_OTYUKA, BgGanonOtyuka, FLASH_NONE, OTYUKA_SIDE_ALL};
use crate::bg_mori::actor_base;
use crate::boss_fd::SubCam;
use crate::boss_ganon_draw::Drawn;
use crate::boss_ganon_effects::*;
use crate::boss_tw::{binang_to_rad_alt, centered, turned, with_player};
use crate::en_ganon_mant::{ACTOR_EN_GANON_MANT, EnGanonMant, PARAMS_BOSS};
use crate::player::STATE1_13;

/// `ACTOR_BOSS_GANON` (`actor_table.h`).
pub const ACTOR_BOSS_GANON: i16 = 0x00E8;
pub const OBJECT: &str = "object_ganon";
/// `OBJECT_GANON_ANIME1`, `OBJECT_GANON_ANIME2`: the fight's animations and the cutscenes'.
const ANIME1: &str = "object_ganon_anime1";
const ANIME2: &str = "object_ganon_anime2";
pub(crate) const SKEL: &str = "gGanondorfSkel";

/// `this->actor.params`.
pub const PARAMS_TOWER: i16 = 1;
pub const PARAMS_LIGHT_BALL: i16 = 0x64;
pub const PARAMS_LIGHT_ENERGY: i16 = 0xC8;
pub const PARAMS_BIG_MAGIC_CHARGE: i16 = 0xFA;
pub const PARAMS_BIG_MAGIC: i16 = 0x104;
pub const PARAMS_FLASH: i16 = 0x12C;
pub const PARAMS_BURST: i16 = 0x190;

/// `GanondorfFwork`: `fwork[]`'s indices.
pub const FWORK_0: usize = 0;
/// The animation's last frame, a ball's alpha.
pub const FWORK_1: usize = 1;
pub const CENTER_POS: usize = 2;
pub const TRIFORCE_PRIM_B: usize = 3;
pub const TRIFORCE_PRIM_A: usize = 4;
pub const TRIFORCE_ENV_G: usize = 5;
pub const TRIFORCE_SCALE: usize = 6;
pub const VORTEX_ALPHA: usize = 7;
pub const VORTEX_SCALE: usize = 8;
const FWORK_MAX: usize = 10;

/// `WindowShatterState`.
pub const WINDOW_SHATTER_OFF: u8 = 0;
pub const WINDOW_SHATTER_PARTIAL: u8 = 1;
pub const WINDOW_SHATTER_FULL: u8 = 2;

/// `GanondorfTriforceType`: whose hand it's on.
pub const TRIFORCE_PLAYER: i16 = 0;
pub const TRIFORCE_ZELDA: i16 = 1;
pub const TRIFORCE_DORF: i16 = 2;

/// `NAVI_ENEMY_GANONDORF` (`actor.h`).
const NAVI_ENEMY_GANONDORF: u8 = 0x3D;
/// `EVENTCHKINF_BEGAN_GANONDORF_BATTLE` (`save.h`).
pub const EVENTCHKINF_BEGAN_GANONDORF_BATTLE: u16 = 0x78;
/// The switches: he's here; the tower's collapse is on.
pub const SWITCH_BATTLE: i32 = 0x14;
pub const SWITCH_COLLAPSE: i32 = 0x37;
/// `BOMB_EXPLOSION` (`EnBomType`).
const BOMB_EXPLOSION: i16 = 1;
/// `NA_SE_PL_WALK_GROUND + SURFACE_SFX_OFFSET_TALL_GRASS`.
const NA_SE_PL_WALK_TALL_GRASS: u16 = NA_SE_PL_WALK_GROUND + 6;

/// The animations: `object_ganon_anime1`'s.
const FLOAT: &str = "gGanondorfFloatAnim";
const POUND: &str = "gGanondorfPoundAnim";
const POUND_END: &str = "gGanondorfPoundEndAnim";
pub(crate) const GET_UP_3: &str = "gGanondorfGetUp3Anim";
const VULNERABLE: &str = "gGanondorfVulnerableAnim";
const ANIMS_1: [&str; 25] = [
    FLOAT,
    POUND,
    POUND_END,
    GET_UP_3,
    VULNERABLE,
    "gGanondorfBigMagicWindupAnim",
    "gGanondorfBigMagicThrowAnim",
    "gGanondorfBigMagicThrowEndAnim",
    "gGanondorfBigMagicChargeStartAnim",
    "gGanondorfBigMagicChargeHoldAnim",
    "gGanondorfDownedAnim",
    "gGanondorfLightArrowHitAnim",
    "gGanondorfLightEnergyHitAnim",
    "gGanondorfGetUp1Anim",
    "gGanondorfGetUp2Anim",
    "gGanondorfLandAnim",
    "gGanondorfThrowAnim",
    "gGanondorfBigMagicHitAnim",
    "gGanondorfLightArrowWaitAnim",
    "gGanondorfDamageAnim",
    "gGanondorfBlockAnim",
    "gGanondorfBlockReleaseAnim",
    "gGanondorfChargeLightBallAnim",
    "gGanondorfVolleyLeftAnim",
    "gGanondorfVolleyRightAnim",
];
/// `object_ganon_anime2`'s, the cutscenes' (its three others are nobody's).
const ANIMS_2: [&str; 16] = [
    "gGanondorfPlayOrganAnim",
    "gGanondorfStopPlayingOrganAnim",
    "gGanondorfLeanOnOrganAnim",
    "gGanondorfStandUpFromOrganAnim",
    "gGanondorfStandBackwardsAnim",
    "gGanondorfTurnAroundAnim",
    "gGanondorfStandIdleAnim",
    "gGanondorfRaiseHandStartAnim",
    "gGanondorfRaiseHandLoopAnim",
    "gGanondorfDefeatedStartAnim",
    "gGanondorfDefeatedLoopAnim",
    "gGanondorfVomitStartAnim",
    "gGanondorfVomitLoopAnim",
    "gGanondorfYellStartAnim",
    "gGanondorfYellLoopAnim",
    "gGanondorfCollapseAnim",
];

/// His animations, in objects of their own (no skeleton there), on `gGanondorfSkel`.
pub fn foreign_anims() -> Vec<ForeignAnim> {
    let of = |file: &'static str, names: &'static [&'static str]| {
        names.iter().map(move |&anim| ForeignAnim { anim_file: file.into(), anim: anim.into(), skel_file: OBJECT.into(), skel: SKEL.into() })
    };
    of(ANIME1, &ANIMS_1).chain(of(ANIME2, &ANIMS_2)).collect()
}

/// `Boss_Ganon_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BOSS_GANON,
    name: "Boss_Ganon",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `this->actor.params`: which of the fight's actors.
pub const TYPE: Field = Field::whole(
    "params",
    Kind::Named(&[
        (-1, "Ganondorf (as placed)"),
        (0, "Ganondorf"),
        (PARAMS_TOWER as i32, "Ganondorf dead, the tower about to fall"),
        (PARAMS_LIGHT_BALL as i32, "a light ball"),
        (PARAMS_LIGHT_ENERGY as i32, "the light arrow's light, with the burst (to 0xD1 without)"),
        (PARAMS_BIG_MAGIC_CHARGE as i32, "the big magic gathering (to 0xFF)"),
        (PARAMS_BIG_MAGIC as i32, "the big magic (to 0x108)"),
        (PARAMS_FLASH as i32, "the flash on him under the light arrow"),
        (PARAMS_BURST as i32, "the big magic's burst"),
    ]),
    "Ganondorf (what's placed), or what he and his balls spawn",
);

/// Boss_Ganon's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[
        FlagUse::new(Flag::Switch("0x14")).sets().note("he's here"),
        FlagUse::new(Flag::Switch("0x37")).reads().sets().note("the tower's collapse is on: params 1 is gone").indirect("set as its scene ends, in boss_ganon_cs"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_BEGAN_GANONDORF_BATTLE)).reads().sets().note("the fight begun: a second try has the intro's end only").indirect("read and set in boss_ganon_cs"),
    ],
    todo: false,
    objects: &[ObjectNeed::new(ANIME1).when("params", &[-1, 0]).note("the fight's animations"), ObjectNeed::new(ANIME2).note("the intro's and the death's")],
    texts: &[
        // Said in boss_ganon_cs, in order.
        TextLine::new(0x70C8).cond("the intro, off the organ"),
        TextLine::new(0x70C9).cond("the intro, the three of them"),
        TextLine::new(0x70CA).cond("the intro, on his feet"),
        TextLine::new(0x70CB).cond("the intro, turned round"),
        TextLine::new(0x70CC).cond("the intro, his hand up"),
        TextLine::new(0x70CD).cond("the intro, the vortex"),
        TextLine::new(0x70CE).cond("the death"),
        TextLine::new(0x70CF).cond("the death, once he's coughed blood"),
        TextLine::new(0x70D0).cond("Zelda, on the tower's outside"),
        TextLine::new(0x70D1).cond("Zelda, the tower shaking"),
        TextLine::new(0x70D2).cond("Zelda, last"),
        TextLine::new(0x063D).cond("C-Up while it's targeted").note("Navi: Ganondorf: no idea"),
    ],
};

/// `sDorfCylinderInit`.
pub const DORF_CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_HIT3,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_ALL,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x10 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFE, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON | ACELEM_HOOKABLE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 80, y_shift: -50, pos: [0, 0, 0] },
};

/// `sLightBallCylinderInit`.
pub const LIGHT_BALL_CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_NONE,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_ALL,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK6,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0010_0700, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0D90_0740, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 30, y_shift: -15, pos: [0, 0, 0] },
};

/// `D_808E4C58`: how long the sparks stay on each part of a body.
pub const SPARK_TIMES: [i16; 18] = [0, 12, 10, 12, 14, 16, 12, 14, 16, 12, 14, 16, 12, 14, 16, 10, 16, 14];
/// `D_808E4D44`: the light ball's lightnings' angles, in fifths of a half turn, last first.
const LIGHTNING_ANGLES: [f32; 15] = [1.0, 3.0, 0.0, 7.0, 13.0, 4.0, 6.0, 11.0, 5.0, 2.0, 8.0, 14.0, 10.0, 12.0, 9.0];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    IntroCutscene,
    DeathAndTowerCutscene,
    Wait,
    PoundFloor,
    ChargeBigMagic,
    ChargeLightBall,
    PlayTennis,
    Block,
    HitByLightBall,
    Vulnerable,
    Damaged,
    /// A ball's: none (`update` itself is another).
    None,
}

/// Which of the overlay's actors (`update` and `draw`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Dorf,
    /// `BossGanon_LightBall_Update`: the ball, the flash, the burst.
    LightBall,
    /// `func_808E1EB4`.
    LightEnergy,
    /// `func_808E2544`.
    BigMagic,
}

/// The overlay's statics.
#[derive(Debug)]
pub struct Statics {
    /// `sCape`.
    pub cape: Option<ActorHandle>,
    /// `sZelda`: what's known of her till `En_Zl3` is ported (`boss_ganon_cs`).
    pub zelda: Option<ActorHandle>,
    /// `gCustomLensFlarePos`.
    pub lens_flare_pos: Vec3,
    /// `sEffects` (`play->specialEffects`).
    pub effects: Vec<GanondorfEffect>,
}

impl Default for Statics {
    fn default() -> Statics {
        Statics { cape: None, zelda: None, lens_flare_pos: Vec3::ZERO, effects: vec![GanondorfEffect::NONE; BOSSGANON_EFFECT_COUNT] }
    }
}

/// The statics, as they come with the overlay's first instance.
pub fn st(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_BOSS_GANON)
}

/// `f` with `sCape`.
pub(crate) fn cape(play: &mut PlayState, f: impl FnOnce(&mut EnGanonMant)) {
    if let Some(c) = st(play).cape.and_then(|h| play.actors.downcast_mut::<EnGanonMant>(h)) {
        f(c);
    }
}

/// `sCape->backPush`, `backSwayMagnitude`, `sideSwayMagnitude`, and `minDist` where it's set too.
pub(crate) fn cape_sway(play: &mut PlayState, back_push: f32, back: f32, side: f32, min_dist: Option<f32>) {
    cape(play, |c| {
        c.back_push = back_push;
        c.back_sway_magnitude = back;
        c.side_sway_magnitude = side;
        if let Some(d) = min_dist {
            c.min_dist = d;
        }
    });
}

/// `sinf(this->unk_1A2 * n)` of a binary angle: `Math_SinS`.
pub(crate) fn sin_of(t: i16, n: i32) -> f32 {
    sin_s((t as i32 * n) as i16)
}

/// `Math_CosS(t * n)`.
pub(crate) fn cos_of(t: i16, n: i32) -> f32 {
    cos_s((t as i32 * n) as i16)
}

/// `BossGanon_CheckFallingPlatforms`: the tile under `pos` falls, every side of it seen.
pub(crate) fn check_falling_platforms(play: &mut PlayState, pos: Vec3) -> u8 {
    for h in play.actors.category(ACTORCAT_PROP).to_vec() {
        let Some(p) = play.actors.downcast_mut::<BgGanonOtyuka>(h) else { continue };
        let d = p.actor.world_pos - pos;
        if d.x.abs() < 60.0 && d.y < 20.0 && d.y > -20.0 && d.z.abs() < 60.0 {
            p.is_falling = true;
            p.visible_sides = OTYUKA_SIDE_ALL;
            return 1;
        }
    }
    0
}

/// `BossGanon`.
pub struct BossGanon {
    pub actor: Actor,
    pub role: Role,
    pub action: Action,
    /// A cutscene's on: 1 on the organ (or dying), 2 on his feet, 0 none; the cape's points by it.
    pub unk_198: u8,
    pub leg_sway_enabled: bool,
    /// The pound's first wave has been: the sixteen tiles in the middle are down.
    pub unk_19a: u8,
    /// The pound's wave's timer, and how many tiles it's brought down (4 at most).
    pub unk_19c: i16,
    pub unk_19e: u8,
    /// Dust under him this frame.
    pub unk_19f: u8,
    pub env_light_mode: i8,
    /// Frames.
    pub unk_1a2: i16,
    /// Frames since the light arrow; a ball's volleys.
    pub unk_1a4: i16,
    /// Red for this long; a trail's slot.
    pub unk_1a6: i16,
    /// A `BossGanon_LightBall`'s: 1 the burst, 2 the flash.
    pub unk_1a8: i16,
    /// The big magic's rays' seed, and how many there are.
    pub unk_1aa: i16,
    pub unk_1ac: i16,
    pub triforce_type: i16,
    pub timers: [i16; 5],
    pub start_volley: bool,
    /// The action's step.
    pub unk_1c2: i16,
    pub screen_flash_timer: i16,
    pub fwork: [f32; FWORK_MAX],
    /// The big magic's target.
    pub unk_1f0: Vec3,
    /// His chest, his jewel, the cape's four points (the arms' and the hands').
    pub unk_1fc: Vec3,
    pub unk_208: Vec3,
    pub unk_214: Vec3,
    pub unk_220: Vec3,
    pub unk_22c: Vec3,
    pub unk_238: Vec3,
    pub hand_light_ball_scale: f32,
    pub unk_258: f32,
    /// 1: the ball's left his hand this frame, `unk_260` stays.
    pub unk_25c: u8,
    pub unk_260: Vec3,
    /// The light ball's lightnings: how many are to come, and their turn.
    pub unk_26c: i16,
    pub unk_270: f32,
    /// The gathering ball to spawn, and 1.
    pub unk_274: u8,
    /// The big magic's place, scales, alphas and rays' alphas.
    pub unk_278: Vec3,
    pub unk_284: f32,
    pub unk_288: f32,
    pub unk_28c: f32,
    pub unk_290: f32,
    pub unk_294: [f32; 15],
    pub unk_2d0: f32,
    /// He can't be hit for this long.
    pub unk_2d4: i16,
    pub triforce_pos: Vec3,
    pub shock_glow: bool,
    /// The sparks on him, and on Link.
    pub unk_2e6: i16,
    pub unk_2e8: i16,
    /// His body's parts; a ball's trail.
    pub unk_2ec: [Vec3; 18],
    /// The trail's pitches and yaws.
    pub unk_3c4: [Vec3; 18],
    /// The sparks' scales and timers by body part, and the scale they go to.
    pub unk_49c: [f32; 18],
    pub unk_4e4: [i16; 18],
    pub unk_508: f32,
    pub leg_rot: Vec3,
    pub collider: ColliderCylinder,
    pub lens_flare_mode: u8,
    pub lens_flare_timer: i16,
    pub lens_flare_scale: f32,
    pub cs_timer: u32,
    pub cs_state: i16,
    /// `csCam*`: the index, the eye and the at, their targets.
    pub cam: SubCam,
    pub cs_cam_eye_max_step: Vec3,
    pub cs_cam_at_max_step: Vec3,
    /// The big magic's turn a frame too.
    pub cs_cam_max_step_scale: f32,
    pub cs_cam_movement_scale: f32,
    pub cs_cam_fov: f32,
    pub unk_704: f32,
    /// The at's shake, and how much.
    pub unk_70c: f32,
    pub unk_710: f32,
    pub white_fill_alpha: f32,
    pub organ_alpha: i16,
    pub use_open_hand: bool,
    pub window_shatter_state: u8,
    pub(crate) skeleton: Option<Arc<Skeleton>>,
    pub skel: SkelAnimeStd,
    anims: HashMap<&'static str, Anim>,
    /// What the draws read of the rest of the game.
    pub(crate) drawn: Drawn,
}

impl BossGanon {
    fn new(actor: Actor, role: Role, skeleton: Option<Arc<Skeleton>>, anims: HashMap<&'static str, Anim>) -> BossGanon {
        BossGanon {
            actor,
            role,
            action: Action::None,
            unk_198: 0,
            leg_sway_enabled: false,
            unk_19a: 0,
            unk_19c: 0,
            unk_19e: 0,
            unk_19f: 0,
            env_light_mode: 0,
            unk_1a2: 0,
            unk_1a4: 0,
            unk_1a6: 0,
            unk_1a8: 0,
            unk_1aa: 0,
            unk_1ac: 0,
            triforce_type: 0,
            timers: [0; 5],
            start_volley: false,
            unk_1c2: 0,
            screen_flash_timer: 0,
            fwork: [0.0; FWORK_MAX],
            unk_1f0: Vec3::ZERO,
            unk_1fc: Vec3::ZERO,
            unk_208: Vec3::ZERO,
            unk_214: Vec3::ZERO,
            unk_220: Vec3::ZERO,
            unk_22c: Vec3::ZERO,
            unk_238: Vec3::ZERO,
            hand_light_ball_scale: 0.0,
            unk_258: 0.0,
            unk_25c: 0,
            unk_260: Vec3::ZERO,
            unk_26c: 0,
            unk_270: 0.0,
            unk_274: 0,
            unk_278: Vec3::ZERO,
            unk_284: 0.0,
            unk_288: 0.0,
            unk_28c: 0.0,
            unk_290: 0.0,
            unk_294: [0.0; 15],
            unk_2d0: 0.0,
            unk_2d4: 0,
            triforce_pos: Vec3::ZERO,
            shock_glow: false,
            unk_2e6: 0,
            unk_2e8: 0,
            unk_2ec: [Vec3::ZERO; 18],
            unk_3c4: [Vec3::ZERO; 18],
            unk_49c: [0.0; 18],
            unk_4e4: [0; 18],
            unk_508: 0.0,
            leg_rot: Vec3::ZERO,
            collider: ColliderCylinder::new(if role == Role::Dorf { &DORF_CYLINDER_INIT } else { &LIGHT_BALL_CYLINDER_INIT }),
            lens_flare_mode: 0,
            lens_flare_timer: 0,
            lens_flare_scale: 0.0,
            cs_timer: 0,
            cs_state: 0,
            cam: SubCam::default(),
            cs_cam_eye_max_step: Vec3::ZERO,
            cs_cam_at_max_step: Vec3::ZERO,
            cs_cam_max_step_scale: 0.0,
            cs_cam_movement_scale: 0.0,
            cs_cam_fov: 0.0,
            unk_704: 0.0,
            unk_70c: 0.0,
            unk_710: 0.0,
            white_fill_alpha: 0.0,
            organ_alpha: 0,
            use_open_hand: false,
            window_shatter_state: WINDOW_SHATTER_OFF,
            skel: SkelAnimeStd::init_flex(skeleton.as_ref().map_or(0, |s| s.limbs.len()), None),
            skeleton,
            anims,
            drawn: Drawn::default(),
        }
    }

    /// `BossGanon_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        if TYPE.get(actor.params) >= PARAMS_LIGHT_BALL {
            return Self::init_ball(actor, play);
        }
        play.flags.set_switch(SWITCH_BATTLE);
        st(play).effects.fill(GanondorfEffect::NONE);
        let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no assets")).and_then(|assets| {
            let mut anims = HashMap::new();
            for (file, names) in [(ANIME1, &ANIMS_1[..]), (ANIME2, &ANIMS_2[..])] {
                for &n in names {
                    anims.insert(n, assets.animation(file, n)?);
                }
            }
            Ok((assets.skeleton(OBJECT, SKEL)?, anims))
        });
        let (skeleton, anims) = match loaded {
            Ok((s, a)) => (Some(s), a),
            Err(e) => {
                log::error!("Boss_Ganon: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        actor.col_chk_info.health = 40;
        // sInitChain.
        actor.target_mode = 5;
        actor.navi_enemy_id = NAVI_ENEMY_GANONDORF;
        actor.gravity = 0.0;
        actor.target_arrow_offset = 0.0;
        actor.shape_init(0.0, ShadowDraw::None, 0.0);
        actor.scale = Vec3::splat(0.01);
        let mut this = BossGanon::new(actor, Role::Dorf, skeleton, anims);
        if TYPE.get(this.actor.params) != PARAMS_TOWER {
            this.setup_intro_cutscene();
            this.organ_alpha = 255;
        } else {
            if play.flags.get_switch(SWITCH_COLLAPSE) && crate::en_encount2::is_collapse_scene(play.scene_id) {
                this.actor.kill();
                return Box::new(this);
            }
            // Twice in the C: once by its actionFunc's being the waiting for the object.
            this.setup_tower_cutscene(play);
        }
        match play.actor_spawn_as_child(&mut this.actor, ACTOR_EN_GANON_MANT, Vec3::ZERO, [0; 3], PARAMS_BOSS) {
            Ok(h) => {
                st(play).cape = Some(h);
                // Actor_ChangeCategory(.., ACTORCAT_BOSS): he goes ahead of his cape.
                play.go_ahead_from_init(h);
            }
            Err(e) => log::warn!("Boss_Ganon: the cape not spawned: {e:?}"),
        }
        Box::new(this)
    }

    /// `BossGanon_Init`'s balls (their updates and draws in `boss_ganon_balls`, `boss_ganon_draw`).
    fn init_ball(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        let params = TYPE.get(actor.params);
        let role = match params {
            PARAMS_FLASH | PARAMS_BURST => Role::LightBall,
            PARAMS_BIG_MAGIC_CHARGE.. => Role::BigMagic,
            PARAMS_LIGHT_ENERGY.. => Role::LightEnergy,
            _ => Role::LightBall,
        };
        let mut this = BossGanon::new(actor, role, None, HashMap::new());
        this.fwork[FWORK_1] = 255.0;
        let pos = this.actor.world_pos;
        match params {
            PARAMS_FLASH => this.unk_1a8 = 2,
            PARAMS_BURST => this.unk_1a8 = 1,
            PARAMS_BIG_MAGIC.. => {
                this.unk_1c2 = 10;
                this.unk_1a2 = 520 - params * 2;
                this.unk_2ec[..15].fill(pos);
                this.timers[1] = 3;
            }
            PARAMS_BIG_MAGIC_CHARGE.. => {
                this.unk_1a2 = play.rand.zero_float(10000.0) as i16;
                this.unk_2ec[..15].fill(pos);
                this.fwork[FWORK_1] = 0.0;
            }
            PARAMS_LIGHT_ENERGY.. => {
                this.actor.speed_xz = 11.0;
                this.timers[0] = if params == PARAMS_LIGHT_ENERGY { 7 } else { play.rand.zero_float(3.0) as i16 + 3 };
                for p in &mut this.unk_2ec[..15] {
                    p.y = 5000.0;
                }
            }
            _ => {
                this.actor.speed_xz = 12.0;
                let link = crate::bg_mori::player_pos(play);
                this.aim_at(link + Vec3::new(0.0, 30.0, 0.0));
                // @bug (game): never.
                if play.rand.zero_one() < 0.0 {
                    this.actor.world_rot.y = this.actor.world_rot.y.wrapping_add(play.rand.centered_float(5000.0) as i16);
                    this.actor.world_rot.x = this.actor.world_rot.x.wrapping_add(play.rand.centered_float(5000.0) as i16);
                }
                this.timers[1] = 3;
            }
        }
        Box::new(this)
    }

    /// `Animation_GetLastFrame`.
    pub(crate) fn last_frame(&self, name: &str) -> f32 {
        self.anims.get(name).map_or(0.0, |a| a.last_frame())
    }

    /// `Animation_MorphToLoop`.
    pub(crate) fn morph_to_loop(&mut self, name: &str, morph: f32) {
        if let Some(a) = self.anims.get(name) {
            self.skel.change(a.clone(), 1.0, 0.0, 0.0, ANIMMODE_LOOP, morph);
        }
    }

    /// `Animation_MorphToPlayOnce`.
    pub(crate) fn morph_to_play_once(&mut self, name: &str, morph: f32) {
        if let Some(a) = self.anims.get(name).cloned() {
            let last = a.last_frame();
            self.skel.change(a, 1.0, 0.0, last, ANIMMODE_ONCE, morph);
        }
    }

    /// `Animation_MorphToPlayOnce`, its last frame in `fwork[GDF_FWORK_1]`.
    pub(crate) fn play_once_to_end(&mut self, name: &str, morph: f32) {
        self.fwork[FWORK_1] = self.last_frame(name);
        self.morph_to_play_once(name, morph);
    }

    /// `Animation_MorphToLoop`, its last frame in `fwork[GDF_FWORK_1]`.
    fn loop_to_end(&mut self, name: &str) {
        self.fwork[FWORK_1] = self.last_frame(name);
        self.morph_to_loop(name, 0.0);
    }

    /// `Animation_OnFrame(&this->skelAnime, this->fwork[GDF_FWORK_1])`.
    pub(crate) fn anim_done(&self) -> bool {
        self.skel.on_frame(self.fwork[FWORK_1])
    }

    /// `Actor_PlaySfx(&this->actor, id)`.
    pub(crate) fn sfx(&self, play: &mut PlayState, id: u16) {
        audio_play_actor_sfx2(play, id);
    }

    /// `sCape->attachShouldersTimer = timer`, and its sound.
    pub(crate) fn cape_to_shoulders(&self, play: &mut PlayState, timer: f32) {
        cape(play, |c| c.attach_shoulders_timer = timer);
        self.sfx(play, NA_SE_EV_GANON_MANTLE);
    }

    /// `gGanondorfGetUp3Anim`: he's up, the cape back on his shoulders.
    fn get_up(&mut self, play: &mut PlayState) {
        self.play_once_to_end(GET_UP_3, 0.0);
        self.skel.update();
        self.cape_to_shoulders(play, 18.0);
    }

    // --- The pound.

    /// `BossGanon_SetupPoundFloor`.
    pub fn setup_pound_floor(&mut self) {
        self.unk_1c2 = 0;
        self.actor.velocity.x = 0.0;
        self.actor.velocity.y = 0.0;
        self.timers[0] = 40;
        self.action = Action::PoundFloor;
        self.fwork[CENTER_POS] = 100.0;
    }

    /// He goes round, nearer and nearer the middle.
    fn close_on_middle(&mut self) {
        let r = self.fwork[CENTER_POS];
        let (x, z) = (sin_of(self.unk_1a2, 1280) * r, cos_of(self.unk_1a2, 1792) * r);
        approach_f(&mut self.actor.world_pos.x, x, 0.05, self.fwork[FWORK_0]);
        approach_f(&mut self.actor.world_pos.z, z, 0.05, self.fwork[FWORK_0]);
        approach_f(&mut self.fwork[CENTER_POS], 0.0, 1.0, 1.5);
    }

    /// Up (or down) to `y`, faster and faster to 20 a frame.
    fn rise_to(&mut self, y: f32, fraction: f32) {
        let v = &mut self.actor.velocity.y;
        approach_f(&mut self.actor.world_pos.y, y, fraction, *v);
        approach_f(v, 20.0, 1.0, 1.0);
    }

    /// `BossGanon_PoundFloor`.
    fn pound_floor(&mut self, play: &mut PlayState) {
        self.skel.update();
        match self.unk_1c2 {
            0 => {
                self.close_on_middle();
                if self.timers[0] == 5 {
                    self.sfx(play, NA_SE_EN_GANON_HIT_GND);
                }
                let mut height = 200.0;
                if self.timers[0] < 14 {
                    height = 250.0;
                    self.unk_258 += play.rand.zero_float(PI / 2.0) + (PI / 2.0);
                    approach_f(&mut self.hand_light_ball_scale, 7.0, 0.5, 1.0);
                    self.env_light_mode = 1;
                }
                self.rise_to(height, 0.1);
                if self.timers[0] == 14 {
                    self.play_once_to_end(POUND, 0.0);
                    self.actor.velocity.y = 0.0;
                }
                if self.timers[0] == 0 {
                    self.unk_1c2 = 1;
                    self.actor.velocity.y = 0.0;
                }
            }
            1 => {
                cape(play, |c| c.gravity = -1.0);
                self.env_light_mode = 1;
                approach_f(&mut self.actor.velocity.y, -50.0, 1.0, 10.0);
                self.actor.world_pos.y += self.actor.velocity.y;
                if self.actor.world_pos.y < 60.0 {
                    self.actor.world_pos.y = 60.0;
                    self.unk_1c2 = 2;
                    self.timers[0] = 10;
                    play.actor_request_quake_and_rumble(self.actor.xyz_dist_to_player_sq, 10, 20);
                    self.unk_19c = 35;
                    self.unk_19e = 0;
                    self.sfx(play, NA_SE_EN_GANON_HIT_GND_IMP);
                    self.hand_light_ball_scale = 0.0;
                    let at = self.unk_260.with_y(0.0);
                    for _ in 0..80 {
                        let x = play.rand.centered_float(25.0);
                        let y = play.rand.zero_float(17.0);
                        let vel = Vec3::new(x, y, play.rand.centered_float(25.0));
                        let scale = play.rand.zero_float(300.0) + 500.0;
                        spawn_light_ray(play, at, vel, Vec3::ZERO, scale, 13.0, 0x1E);
                    }
                }
            }
            2 => {
                self.env_light_mode = 1;
                if self.timers[0] == 0 {
                    self.play_once_to_end(POUND_END, 0.0);
                    self.unk_1c2 = 3;
                    self.unk_19f = 1;
                    self.actor.velocity.y = 0.0;
                }
            }
            3 => {
                self.rise_to(150.0, 0.1);
                if self.anim_done() {
                    self.get_up(play);
                    self.unk_1c2 = 4;
                }
            }
            4 => {
                self.rise_to(150.0, 0.1);
                if self.anim_done() {
                    self.setup_wait(play);
                }
            }
            _ => {}
        }
        let floor = self.actor.world_pos.with_y(0.0);
        if matches!(self.unk_19c, 35 | 30 | 25) {
            spawn_dust_light(play, floor, 0.0, 3.0, (self.unk_19c - 25) as usize);
        }
        if self.unk_19c == 35 {
            spawn_shockwave(play, floor, 0.0, 3.0);
        }
    }

    // --- The big magic.

    /// `BossGanon_SetupChargeBigMagic`.
    pub fn setup_charge_big_magic(&mut self, play: &mut PlayState) {
        self.unk_1c2 = 0;
        self.actor.velocity.x = 0.0;
        self.actor.velocity.y = 0.0;
        self.timers[0] = 30;
        self.fwork[CENTER_POS] = 100.0;
        self.unk_1aa = play.rand.zero_float(20000.0) as i16;
        self.unk_1ac = 0;
        self.action = Action::ChargeBigMagic;
    }

    /// The big magic's gathered over his head.
    fn place_big_magic(&mut self) {
        self.unk_278 = self.unk_2ec[0];
        self.unk_278.y = self.unk_2ec[0].y + 50.0 + 30.0;
    }

    /// `BossGanon_ChargeBigMagic`.
    fn charge_big_magic(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.close_on_middle();
        self.rise_to(200.0, 0.05);
        match self.unk_1c2 {
            0 => {
                if self.timers[0] == 0 {
                    self.play_once_to_end("gGanondorfBigMagicChargeStartAnim", 0.0);
                    self.unk_1c2 = 1;
                }
            }
            1 => {
                if self.anim_done() {
                    self.loop_to_end("gGanondorfBigMagicChargeHoldAnim");
                    self.unk_1c2 = 2;
                    self.timers[0] = 100;
                }
            }
            2 => self.gather_big_magic(play),
            3 => {
                self.env_light_mode = 2;
                for a in &mut self.unk_294 {
                    approach_f(a, 0.0, 1.0, 40.0);
                }
                if self.timers[0] == 1 {
                    cape(play, |c| c.attach_left_arm_timer = 15.0);
                    self.sfx(play, NA_SE_EV_GANON_MANTLE);
                }
                if self.timers[0] == 0 {
                    approach_zero_f(&mut self.unk_284, 1.0, 0.08);
                    self.unk_28c = self.unk_284;
                    approach_zero_f(&mut self.unk_2d0, 1.0, 10.0);
                    crate::boss_tw::approach_vec(&mut self.unk_278, self.unk_1fc, 0.5, 30.0);
                }
                if self.timers[1] == 0 {
                    self.loop_to_end("gGanondorfBigMagicThrowAnim");
                    self.unk_1c2 = 4;
                    self.hide_big_magic();
                }
            }
            4 => {
                self.env_light_mode = 2;
                if self.skel.on_frame(5.0) {
                    for i in 0..5 {
                        self.spawn(play, self.unk_1fc, [0, self.actor.yaw_towards_player, 0], PARAMS_BIG_MAGIC + i);
                    }
                    self.sfx(play, NA_SE_EN_GANON_BIGMASIC);
                    self.sfx(play, NA_SE_EN_GANON_THROW_BIG);
                }
                if self.skel.on_frame(3.0) {
                    self.cape_to_shoulders(play, 26.0);
                }
                if self.anim_done() {
                    self.loop_to_end("gGanondorfBigMagicThrowEndAnim");
                    self.unk_1c2 = 5;
                }
            }
            5 => {
                self.env_light_mode = 2;
                if self.anim_done() {
                    self.setup_wait(play);
                }
            }
            _ => {}
        }
    }

    /// `unk_288`, `unk_290`, `unk_284`, `unk_28C`: 0.
    fn hide_big_magic(&mut self) {
        self.unk_288 = 0.0;
        self.unk_290 = 0.0;
        self.unk_284 = 0.0;
        self.unk_28c = 0.0;
    }

    /// `Actor_SpawnAsChild(.., ACTOR_BOSS_GANON, ..)`.
    pub(crate) fn spawn(&mut self, play: &mut PlayState, pos: Vec3, rot: [i16; 3], params: i16) {
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_BOSS_GANON, pos, rot, params) {
            log::warn!("Boss_Ganon: {params:#x} not spawned: {e:?}");
        }
    }

    /// `ChargeBigMagic`, step 2: 100 frames.
    fn gather_big_magic(&mut self, play: &mut PlayState) {
        self.env_light_mode = 2;
        self.sfx(play, NA_SE_EN_GANON_CHARGE_MASIC - SFX_FLAG);
        self.place_big_magic();
        approach_f(&mut self.unk_284, 0.25, 0.1, 0.006);
        approach_f(&mut self.unk_288, 255.0, 1.0, 255.0);
        approach_f(&mut self.unk_28c, 0.25, 0.1, 0.006);
        let t = self.timers[0];
        if t > 20 && t < 60 {
            approach_f(&mut self.unk_290, 255.0, 1.0, 15.0);
        }
        if t == 0 {
            self.play_once_to_end("gGanondorfBigMagicWindupAnim", 0.0);
            self.unk_1c2 = 3;
            self.timers[0] = 6;
            self.timers[1] = 15;
            self.sfx(play, NA_SE_EN_GANON_DARKWAVE);
            return;
        }
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x3E8);
        if t < -4 {
            // @bug (game): the timer stops at 0.
            for a in &mut self.unk_294 {
                approach_f(a, 0.0, 1.0, 40.0);
            }
        } else if (7..26).contains(&t) {
            if self.unk_1ac < self.unk_294.len() as i16 {
                self.unk_1ac += 1;
            }
            for a in &mut self.unk_294[..self.unk_1ac as usize] {
                approach_f(a, 200.0, 1.0, 40.0);
            }
        }
        if t <= 30 {
            approach_f(&mut self.unk_284, 0.4, 0.5, 0.017);
            self.unk_28c = self.unk_284;
            approach_f(&mut self.unk_2d0, 45.0, 0.1, 10.0);
            self.lens_flare_timer = 1;
            self.lens_flare_mode = 2;
            st(play).lens_flare_pos = self.unk_278;
        }
        if (42..=47).contains(&t) {
            self.unk_274 = (48 - t) as u8;
        }
        if t > 30 {
            let y = play.rand.zero_float(10.0) + 150.0;
            let mut m = MtxF::IDENTITY;
            m.rotate_y(binang_to_rad_alt(self.actor.yaw_towards_player));
            m.rotate_z(play.rand.zero_float(65536.0));
            spawn_black_dot(play, self.unk_278 + m.mult_vec3f(Vec3::new(0.0, y, 0.0)), 20.0);
        }
    }

    // --- In the air.

    /// `BossGanon_SetupWait`.
    pub fn setup_wait(&mut self, play: &mut PlayState) {
        self.morph_to_loop(FLOAT, -10.0);
        self.action = Action::Wait;
        self.fwork[FWORK_0] = 0.0;
        self.timers[0] = play.rand.zero_float(64.0) as i16 + 30;
        self.unk_1c2 = 0;
        cape(play, |c| c.min_y = 2.0);
    }

    /// `BossGanon_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        self.leg_sway_enabled = true;
        cape_sway(play, -3.0, 0.25, -3.0, Some(20.0));
        self.skel.update();
        let (link, busy) = with_player(play, |p| (p.actor.world_pos, p.state1 & STATE1_13 != 0)).unwrap_or_default();
        if self.unk_1c2 == 0 && link.y >= 0.0 && !busy {
            if link.x.abs() < 110.0 && link.z.abs() < 110.0 {
                self.setup_pound_floor();
            } else if self.timers[0] == 0 {
                self.timers[0] = play.rand.zero_float(30.0) as i16 + 30;
                if self.actor.col_chk_info.health as i8 >= 20 {
                    self.setup_charge_light_ball();
                } else if play.rand.zero_one() >= 0.5 {
                    if play.rand.zero_one() >= 0.5 || self.actor.xz_dist_to_player > 350.0 {
                        self.setup_charge_big_magic(play);
                    } else {
                        self.setup_pound_floor();
                    }
                } else {
                    self.setup_charge_light_ball();
                }
            }
        }
        let (x, z) = (sin_of(self.unk_1a2, 1280) * 100.0, cos_of(self.unk_1a2, 1792) * 100.0);
        let f = self.fwork[FWORK_0];
        let a = &mut self.actor;
        approach_f(&mut a.world_pos.x, x, 0.05, f);
        approach_f(&mut a.world_pos.y, 150.0, 0.05, f * 0.2);
        approach_f(&mut a.world_pos.z, z, 0.05, f);
        approach_f(&mut self.fwork[FWORK_0], 50.0, 1.0, 0.5);
        a.velocity.x = a.world_pos.x - a.prev_pos.x;
        a.velocity.z = a.world_pos.z - a.prev_pos.z;
        a.velocity.y = self.fwork[FWORK_0] * sin_of(self.unk_1a2, 1500) * 0.04;
        a.world_pos.y += a.velocity.y;
        approach_s(&mut a.shape_rot.y, a.yaw_towards_player, 5, 0xBB8);
        self.sfx(play, NA_SE_EN_FANTOM_FLOAT - SFX_FLAG);
    }

    // --- The light ball.

    /// `BossGanon_SetupChargeLightBall`.
    pub fn setup_charge_light_ball(&mut self) {
        self.play_once_to_end("gGanondorfChargeLightBallAnim", -3.0);
        self.action = Action::ChargeLightBall;
        self.timers[0] = 25;
    }

    /// Up and down where he is.
    fn bob(&mut self) {
        self.actor.velocity.y = sin_of(self.unk_1a2, 1500) * 2.0;
        self.actor.world_pos.y += self.actor.velocity.y;
    }

    /// `BossGanon_ChargeLightBall`.
    fn charge_light_ball(&mut self, play: &mut PlayState) {
        self.skel.update();
        cape_sway(play, -3.0, 1.25, -2.0, Some(10.0));
        if self.timers[0] < 17 {
            self.env_light_mode = 1;
        }
        if self.timers[0] == 17 {
            self.unk_26c = 10;
            self.unk_270 = play.rand.zero_float(PI);
            self.sfx(play, NA_SE_EN_GANON_SPARK);
        }
        if self.timers[0] < 10 {
            self.unk_258 += play.rand.zero_float(PI / 2.0) + (PI / 2.0);
            approach_f(&mut self.hand_light_ball_scale, 10.0, 0.5, 1.25);
            if self.timers[0] == 0 {
                self.setup_play_tennis();
            }
        }
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x7D0);
        self.actor.world_pos.x += self.actor.velocity.x;
        self.actor.world_pos.z += self.actor.velocity.z;
        approach_zero_f(&mut self.actor.velocity.x, 1.0, 0.5);
        approach_zero_f(&mut self.actor.velocity.z, 1.0, 0.5);
        self.bob();
    }

    /// `BossGanon_SetupPlayTennis`.
    pub fn setup_play_tennis(&mut self) {
        self.play_once_to_end("gGanondorfThrowAnim", 0.0);
        self.action = Action::PlayTennis;
    }

    /// `BossGanon_PlayTennis`: the throw, then a swing for each time the ball comes back
    /// (`startVolley`, the ball's to set).
    fn play_tennis(&mut self, play: &mut PlayState) {
        // volleyAnims, capeRightArmDurations.
        const VOLLEYS: [(&str, f32); 2] = [("gGanondorfVolleyLeftAnim", 26.0), ("gGanondorfVolleyRightAnim", 20.0)];
        self.skel.update();
        approach_zero_f(&mut self.hand_light_ball_scale, 1.0, 0.2);
        match self.unk_1c2 {
            0 => {
                self.env_light_mode = 1;
                if self.anim_done() {
                    self.unk_1c2 = 1;
                    self.morph_to_loop(FLOAT, 0.0);
                }
                if self.skel.cur_frame <= 12.0 {
                    self.lens_flare_timer = 2;
                    self.lens_flare_mode = 2;
                    st(play).lens_flare_pos = self.unk_260;
                }
                if self.skel.on_frame(12.0) {
                    self.hand_light_ball_scale = 0.0;
                }
                if self.skel.on_frame(11.0) {
                    self.unk_25c = 1;
                    self.sfx(play, NA_SE_EN_GANON_THROW);
                    self.sfx(play, NA_SE_EN_GANON_THROW_MASIC);
                    self.spawn(play, self.unk_260, [0; 3], PARAMS_LIGHT_BALL);
                }
            }
            1 if self.start_volley => {
                let (anim, duration) = VOLLEYS[(play.rand.zero_one() * 1.99) as i16 as usize];
                self.play_once_to_end(anim, 0.0);
                cape(play, |c| c.attach_right_arm_timer = duration);
                self.sfx(play, NA_SE_EV_GANON_MANTLE);
                self.start_volley = false;
            }
            _ => {}
        }
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x7D0);
        self.actor.world_pos.x += self.actor.velocity.x;
        self.actor.world_pos.z += self.actor.velocity.z;
        smooth_step_to_f(&mut self.actor.velocity.x, 0.0, 1.0, 0.5, 0.0);
        smooth_step_to_f(&mut self.actor.velocity.z, 0.0, 1.0, 0.5, 0.0);
        self.bob();
    }

    // --- The block.

    /// `BossGanon_SetupBlock`.
    pub fn setup_block(&mut self, play: &mut PlayState) {
        if self.action != Action::Block || self.unk_1c2 != 0 {
            self.play_once_to_end("gGanondorfBlockAnim", 0.0);
            self.action = Action::Block;
        }
        self.unk_1c2 = 0;
        self.timers[0] = 10;
        cape(play, |c| c.attach_left_arm_timer = 10.0);
        self.sfx(play, NA_SE_EV_GANON_MANTLE);
        self.hand_light_ball_scale = 0.0;
    }

    /// `BossGanon_Block`.
    fn block(&mut self, play: &mut PlayState) {
        self.collider.base.col_type = COL_MATERIAL_METAL;
        self.skel.update();
        cape_sway(play, -9.0, 0.25, -2.0, Some(13.0));
        if self.unk_1c2 == 0 {
            if self.timers[0] == 0 {
                self.unk_1c2 = 1;
                self.play_once_to_end("gGanondorfBlockReleaseAnim", 0.0);
                self.skel.update();
                self.cape_to_shoulders(play, 15.0);
            }
        } else {
            cape(play, |c| c.side_sway_magnitude = -13.0);
            if self.anim_done() {
                self.setup_wait(play);
            }
        }
        self.actor.world_pos += self.actor.velocity;
        approach_zero_f(&mut self.actor.velocity.x, 1.0, 0.5);
        approach_zero_f(&mut self.actor.velocity.y, 1.0, 0.5);
        approach_zero_f(&mut self.actor.velocity.z, 1.0, 0.5);
    }

    // --- Struck.

    /// `BossGanon_SetupHitByLightBall` (a ball's to call).
    pub fn setup_hit_by_light_ball(&mut self, play: &mut PlayState) {
        self.play_once_to_end("gGanondorfBigMagicHitAnim", 0.0);
        self.timers[0] = 70;
        cape(play, |c| {
            c.attach_left_arm_timer = 0.0;
            c.attach_right_arm_timer = 0.0;
        });
        self.unk_4e4[1..15].copy_from_slice(&SPARK_TIMES[1..15]);
        self.unk_2e6 = 80;
        self.unk_2e8 = 0;
        self.action = Action::HitByLightBall;
        self.actor.velocity.x = 0.0;
        self.actor.velocity.z = 0.0;
        self.unk_1c2 = 0;
        self.unk_1a6 = 15;
        self.unk_508 = 6.0;
    }

    /// The sparkles as he shakes it off, 100.
    fn shake_off(&mut self, play: &mut PlayState) {
        for _ in 0..100 {
            let vel = centered(play, 25.0);
            let scale = play.rand.zero_float(200.0) + 500.0;
            spawn_sparkle(play, self.unk_1fc, vel, Vec3::ZERO, scale, 0x14);
        }
        self.sfx(play, NA_SE_PL_WALK_TALL_GRASS);
    }

    /// `BossGanon_HitByLightBall`.
    fn hit_by_light_ball(&mut self, play: &mut PlayState) {
        self.skel.update();
        match self.unk_1c2 {
            0 => {
                spawn_shock(play, 1500.0, SHOCK_DORF_YELLOW);
                if self.anim_done() {
                    self.loop_to_end("gGanondorfLightArrowWaitAnim");
                    self.unk_1c2 = 1;
                }
            }
            1 => {
                spawn_shock(play, 1000.0, SHOCK_DORF_YELLOW);
                if self.timers[0] == 0 {
                    self.unk_1c2 = 2;
                    self.get_up(play);
                    self.sfx(play, NA_SE_EN_GANON_RESTORE);
                    self.timers[2] = 130;
                }
            }
            _ => {
                if self.skel.on_frame(7.0) {
                    self.shake_off(play);
                }
                if self.anim_done() {
                    self.setup_wait(play);
                }
            }
        }
        self.bob();
    }

    /// `BossGanon_SetupVulnerable`.
    pub fn setup_vulnerable(&mut self, play: &mut PlayState) {
        if self.action == Action::Vulnerable {
            return;
        }
        self.play_once_to_end("gGanondorfLightArrowHitAnim", 0.0);
        cape(play, |c| {
            c.attach_left_arm_timer = 0.0;
            c.attach_right_arm_timer = 0.0;
        });
        self.action = Action::Vulnerable;
        self.actor.velocity = Vec3::ZERO;
        self.unk_1c2 = 0;
        cape_sway(play, -4.0, 0.75, -3.0, Some(20.0));
        for i in 0..10 {
            let x = play.rand.centered_float(0x8000 as f32) as i16;
            let y = (play.rand.centered_float(0x8000 as f32) as i16).wrapping_add(self.actor.yaw_towards_player);
            self.spawn(play, self.unk_1fc, [x, y, 0], PARAMS_LIGHT_ENERGY + i);
        }
        self.unk_1a4 = 0;
        self.hide_big_magic();
    }

    /// `BossGanon_Vulnerable`.
    fn vulnerable(&mut self, play: &mut PlayState) {
        if self.timers[3] == 0 {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        }
        self.skel.update();
        self.env_light_mode = 1;
        self.actor.world_pos.y += self.actor.velocity.y;
        if self.unk_1a4 < 0x28 {
            approach_f(&mut self.unk_508, 4.0, 0.1, 0.1);
        }
        if (0x28..0x37).contains(&self.unk_1a4) {
            approach_f(&mut self.unk_508, 0.0, 1.0, 0.5);
        }
        self.glow();
        match self.unk_1c2 {
            0 => {
                if self.anim_done() {
                    self.unk_1c2 = 1;
                    self.play_once_to_end("gGanondorfLightEnergyHitAnim", 0.0);
                }
            }
            1 => {
                if self.anim_done() {
                    self.unk_1c2 = 2;
                    self.play_once_to_end("gGanondorfDownedAnim", 0.0);
                }
            }
            2 => {
                cape(play, |c| c.min_dist = 0.0);
                self.actor.velocity.y -= 0.5;
                if self.actor.world_pos.y < 40.0 {
                    self.actor.world_pos.y = 40.0;
                    self.actor.velocity.y = 0.0;
                    self.unk_1c2 = 3;
                    self.play_once_to_end("gGanondorfLandAnim", 0.0);
                    self.timers[0] = 70;
                    self.actor.flags |= ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
                }
            }
            3 => {
                if self.timers[0] == 68 {
                    self.unk_19f = 1;
                }
                if self.anim_done() {
                    self.unk_1c2 = 4;
                    self.loop_to_end(VULNERABLE);
                }
            }
            4 => {
                if self.skel.on_frame(5.0) {
                    self.sfx(play, NA_SE_EN_GANON_DOWN);
                }
                if self.timers[0] == 0 {
                    self.unk_1c2 = 5;
                    self.play_once_to_end("gGanondorfGetUp1Anim", 0.0);
                    self.unk_2d4 = 80;
                    for t in &mut self.unk_4e4[1..15] {
                        *t = play.rand.zero_float(10.0) as i16;
                    }
                    self.unk_2e6 = 80;
                    self.unk_2e8 = 0;
                    self.actor.flags &= !ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
                }
            }
            5 => {
                spawn_shock(play, 1000.0, SHOCK_DORF_YELLOW);
                if self.anim_done() {
                    self.unk_1c2 = 6;
                    self.play_once_to_end("gGanondorfGetUp2Anim", 0.0);
                    cape(play, |c| c.min_dist = 20.0);
                    self.unk_19f = 1;
                }
            }
            6 => {
                self.env_light_mode = 0;
                approach_f(&mut self.actor.world_pos.y, 200.0, 0.1, 1000.0);
                if self.anim_done() {
                    self.unk_1c2 = 7;
                }
            }
            7 => {
                self.env_light_mode = 0;
                approach_f(&mut self.actor.world_pos.y, 150.0, 0.05, 30.0);
                self.unk_1c2 = 8;
                self.get_up(play);
                self.sfx(play, NA_SE_EN_GANON_RESTORE);
            }
            8 => {
                self.env_light_mode = 0;
                if self.skel.on_frame(7.0) {
                    self.shake_off(play);
                    self.timers[3] = 50;
                }
                if self.anim_done() {
                    self.setup_wait(play);
                }
            }
            _ => {}
        }
    }

    /// 55 frames after the light arrow the light's on him, not sparks.
    fn glow(&mut self) {
        if self.unk_1a4 >= 0x37 {
            approach_f(&mut self.unk_508, 5.0, 0.1, 0.15);
            self.shock_glow = true;
        }
    }

    /// `BossGanon_SetupDamaged`.
    fn setup_damaged(&mut self) {
        self.play_once_to_end("gGanondorfDamageAnim", 0.0);
        self.action = Action::Damaged;
    }

    /// `BossGanon_Damaged`.
    fn damaged(&mut self) {
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.skel.update();
        self.glow();
        if self.anim_done() {
            self.action = Action::Vulnerable;
            self.unk_1c2 = 4;
            self.loop_to_end(VULNERABLE);
        }
    }

    /// The cape blown about: every joint but the two ends.
    fn blow_cape(play: &mut PlayState) {
        for i in 0..crate::en_ganon_mant::NUM_STRANDS {
            for j in 1..12 {
                let x = play.rand.centered_float(15.0);
                let z = play.rand.centered_float(15.0);
                cape(play, |c| {
                    c.strands[i].velocities[j].x = x;
                    c.strands[i].velocities[j].z = z;
                });
            }
        }
    }

    /// `BossGanon_UpdateDamage`.
    fn update_damage(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.unk_2d4 = 2;
        self.collider.base.ac_flags &= !AC_HIT;
        let dmg_flags = self.collider.info.ac_hit_elem.map_or(0, |e| e.at_dmg_info.dmg_flags);
        if matches!(self.action, Action::HitByLightBall | Action::ChargeBigMagic) {
            if dmg_flags & DMG_ARROW_LIGHT != 0 {
                self.setup_vulnerable(play);
                self.timers[2] = 0;
                self.sfx(play, NA_SE_EN_GANON_DAMAGE1);
                self.unk_1a6 = 15;
            }
        } else if self.action == Action::Vulnerable && self.unk_1c2 >= 3 {
            if dmg_flags & DMG_HOOKSHOT != 0 {
                return;
            }
            for _ in 0..30 {
                let vel = centered(play, 20.0);
                let scale = play.rand.zero_float(200.0) + 500.0;
                spawn_sparkle(play, self.unk_1fc, vel, Vec3::ZERO, scale, 0x1E);
            }
            let sword = collision_check_get_sword_damage(dmg_flags);
            let damage = if sword == 0 { 2 } else { sword };
            let health = &mut self.actor.col_chk_info.health;
            if *health as i8 >= 3 || sword != 0 {
                *health = health.wrapping_sub(damage);
            }
            let dead = *health as i8 <= 0;
            Self::blow_cape(play);
            if dead {
                self.setup_death_cutscene();
                self.sfx(play, NA_SE_EN_GANON_DEAD);
                self.sfx(play, NA_SE_EN_GANON_DD_THUNDER);
                // Sfx_PlaySfxAtPos(&sZeroVec, ..): the middle of the screen.
                play.audio.play_sfx_centered(NA_SE_EN_LAST_DAMAGE);
                play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1));
                self.screen_flash_timer = 4;
            } else {
                self.sfx(play, NA_SE_EN_GANON_DAMAGE2);
                self.sfx(play, NA_SE_EN_GANON_CUTBODY);
                self.setup_damaged();
                self.unk_1a6 = 15;
                cape(play, |c| c.tear_timer = 1);
            }
        } else if dmg_flags & DMG_RANGED != 0 {
            // @bug (game): Actor_PlaySfx(&this->actor, 0), no sound's id.
            Self::blow_cape(play);
        }
    }

    // --- The update.

    /// `actionFunc(this, play)`.
    fn act(&mut self, play: &mut PlayState) {
        match self.action {
            Action::IntroCutscene => self.intro_cutscene(play),
            Action::DeathAndTowerCutscene => self.death_and_tower_cutscene(play),
            Action::Wait => self.wait(play),
            Action::PoundFloor => self.pound_floor(play),
            Action::ChargeBigMagic => self.charge_big_magic(play),
            Action::ChargeLightBall => self.charge_light_ball(play),
            Action::PlayTennis => self.play_tennis(play),
            Action::Block => self.block(play),
            Action::HitByLightBall => self.hit_by_light_ball(play),
            Action::Vulnerable => self.vulnerable(play),
            Action::Damaged => self.damaged(),
            Action::None => {}
        }
    }

    /// `timers[i]`, each down to 0.
    pub(crate) fn count_timers(&mut self) {
        for t in &mut self.timers {
            if *t != 0 {
                *t -= 1;
            }
        }
    }

    /// `BossGanon_Update`.
    fn update_dorf(&mut self, play: &mut PlayState) {
        if self.window_shatter_state != WINDOW_SHATTER_OFF {
            self.shatter(play);
        }
        self.collider.base.col_type = COL_MATERIAL_HIT3;
        cape(play, |c| c.gravity = -3.0);
        self.shock_glow = false;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.unk_1a2 = self.unk_1a2.wrapping_add(1);
        self.unk_1a4 = self.unk_1a4.wrapping_add(1);
        if matches!(self.action, Action::Wait | Action::Block) && with_player(play, |p| p.unk_A73 != 0) == Some(true) {
            self.setup_block(play);
        }
        self.act(play);
        self.count_timers();
        for t in [&mut self.unk_1a6, &mut self.unk_2d4, &mut self.unk_2e8, &mut self.unk_2e6, &mut self.unk_19c] {
            if *t != 0 {
                *t -= 1;
            }
        }
        if self.cs_state == 0 {
            self.update_damage(play);
            // BossGanon_SetColliderPos.
            self.collider.dim.pos = self.unk_1fc.to_array().map(|v| v as i16);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
            if self.unk_2d4 == 0 {
                play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
                if !matches!(self.action, Action::HitByLightBall | Action::Vulnerable | Action::Damaged) {
                    play.collision_check_set_at(&self.actor, 0, &mut self.collider);
                }
            }
        }
        self.sway_legs();
        if self.timers[2] == 1 {
            self.sfx(play, NA_SE_EN_GANON_LAUGH);
        }
        if self.timers[2] == 100 {
            self.sfx(play, NA_SE_EN_FANTOM_ST_LAUGH);
            self.timers[2] = 0;
        }
        self.update_sparks(play);
        if self.unk_19f != 0 {
            self.unk_19f = 0;
            let floor = self.actor.world_pos.with_y(0.0);
            spawn_dust_dark(play, floor, 0.2, 0.7);
            spawn_dust_dark(play, floor, 0.3, 0.8);
        }
        if self.unk_26c != 0 {
            self.unk_26c -= 1;
            if self.unk_26c == 0 {
                spawn_lightning(play, 1.0, 0.0, 0.0);
            }
            let tilt = play.rand.centered_float(PI / 5.0) + (PI / 2.0);
            spawn_lightning(play, 1.0, LIGHTNING_ANGLES[self.unk_26c as usize] * (PI / 5.0) + self.unk_270, tilt);
        }
        self.drop_platforms(play);
        self.update_effects(play);
        // A tile lit up lights the room.
        let lit = play.actors.category(ACTORCAT_PROP).iter().any(|&h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BG_GANON_OTYUKA) && play.actors.downcast::<BgGanonOtyuka>(h).is_some_and(|p| p.flash_state != FLASH_NONE));
        if lit {
            self.env_light_mode = 1;
        }
        self.update_light(play);
        self.update_screen(play);
        self.update_lens_flare(play);
        if self.unk_274 != 0 {
            // The balls that go into the big magic.
            let i = self.unk_274 as i16 - 1;
            self.place_big_magic();
            let angle = i as f32 * (2.0 * PI / 5.0);
            let pos = self.unk_1fc + Vec3::new(angle.sin() * 600.0, 0.0, angle.cos() * 600.0);
            let yaw = ((i as f32 * 13107.2) as i32 as i16).wrapping_add(0x6000);
            self.spawn(play, pos, [0, yaw, 0], PARAMS_BIG_MAGIC_CHARGE + i);
            self.unk_274 = 0;
        }
    }

    /// The windows' shards, 10 a frame off the two walls the camera sees.
    fn shatter(&mut self, play: &mut PlayState) {
        shatter_windows(play, self.window_shatter_state);
        for _ in 0..10 {
            let y = play.rand.zero_float(240.0) + 20.0;
            let on_x = play.rand.zero_one() < 0.5;
            let along = play.rand.zero_float(463.0);
            let off = play.rand.zero_float(2.0);
            let side = play.rand.zero_float(1.0);
            let (pos, vel) = if on_x { (Vec3::new(463.0, y, along), Vec3::new(off, 0.0, side)) } else { (Vec3::new(along, y, 463.0), Vec3::new(side, 0.0, off)) };
            let scale = play.rand.zero_float(0.075) + 0.08;
            spawn_window_shard(play, pos, vel, scale);
        }
    }

    /// `legRot`: his legs trail behind him as he flies.
    fn sway_legs(&mut self) {
        let mut target = Vec3::ZERO;
        if self.leg_sway_enabled {
            let yaw = self.actor.shape_rot.y.wrapping_neg();
            let (sin, cos) = (sin_s(yaw), cos_s(yaw));
            let v = self.actor.velocity;
            target = Vec3::new(((v.z * sin) + (cos * v.x)) * 300.0, ((-sin * v.x) + (cos * v.z)) * 300.0, (sin_of(self.unk_1a2, 2268) * -500.0) - 500.0);
        }
        self.leg_sway_enabled = false;
        smooth_step_to_f(&mut self.leg_rot.x, target.x, 1.0, 600.0, 0.0);
        smooth_step_to_f(&mut self.leg_rot.y, target.y, 1.0, 600.0, 0.0);
        smooth_step_to_f(&mut self.leg_rot.z, target.z, 1.0, 100.0, 0.0);
    }

    /// The sparks on him or on Link.
    fn update_sparks(&mut self, play: &mut PlayState) {
        if self.unk_2e6 == 0 && self.unk_2e8 == 0 {
            return;
        }
        for i in 1..self.unk_49c.len() {
            if self.unk_4e4[i] != 0 {
                self.unk_4e4[i] -= 1;
                approach_f(&mut self.unk_49c[i], self.unk_508, 1.0, 2.0);
            } else {
                approach_zero_f(&mut self.unk_49c[i], 1.0, 0.2);
            }
        }
        if self.unk_2e8 != 0 {
            if let Some(h) = play.player {
                player_play_sfx(play, h, NA_SE_PL_SPARK - SFX_FLAG);
            }
            spawn_shock(play, 700.0, SHOCK_PLAYER_YELLOW);
        }
    }

    /// The tiles the pound's wave brings down, and those a bomb does.
    fn drop_platforms(&mut self, play: &mut PlayState) {
        if self.unk_19c != 0 && self.unk_19e < 4 {
            if self.unk_19a == 0 && self.unk_19c == 20 {
                self.unk_19a = 1;
                for i in 0..4 {
                    for j in 0..4 {
                        check_falling_platforms(play, Vec3::new(-180.0 + 120.0 * i as f32, 0.0, -180.0 + 120.0 * j as f32));
                    }
                }
            } else if self.unk_19c < 30 {
                let r = 15.0 * (30.0 - self.unk_19c as f32);
                let angle = play.rand.zero_float(6.283_185_5);
                self.unk_19e += check_falling_platforms(play, turned(angle, Vec3::new(0.0, 0.0, r)));
            }
        }
        for h in play.actors.category(ACTORCAT_EXPLOSIVE).to_vec() {
            // schema: a bomb's params.
            let Some(pos) = play.actors.actor(h).filter(|a| a.params == BOMB_EXPLOSION).map(|a| a.world_pos) else { continue };
            for i in 0..8 {
                let off = turned(i as f32 * (PI / 4.0), Vec3::new(0.0, 0.0, 60.0));
                check_falling_platforms(play, Vec3::new(pos.x + off.x, pos.y, pos.z + off.z));
            }
        }
    }

    /// The room's light, by `envLightMode`.
    fn update_light(&mut self, play: &mut PlayState) {
        let e = &mut play.env_ctx;
        e.light_setting_override = 0;
        e.prev_light_setting = 0;
        e.light_blend_override = oot_game::env::LIGHT_BLEND_OVERRIDE_FULL_CONTROL;
        match self.env_light_mode {
            0 => approach_f(&mut e.light_blend, 0.0, 1.0, 0.02),
            1 | 2 => {
                e.light_setting = 1;
                approach_f(&mut e.light_blend, 1.0, 1.0, if self.env_light_mode == 1 { 0.1 } else { 0.02 });
            }
            3 => {
                e.light_setting = 3;
                e.light_blend = 1.0;
            }
            35 => {
                e.light_setting = 0;
                e.light_blend = 1.0;
            }
            4 => {
                e.light_setting = 4;
                e.light_blend = 1.0;
            }
            5 => {
                e.prev_light_setting = 5;
                e.light_setting = 3;
                approach_zero_f(&mut e.light_blend, 1.0, 0.075);
            }
            6 => {
                e.prev_light_setting = 5;
                e.light_blend = 0.0;
            }
            65 => {
                e.prev_light_setting = 3;
                e.light_setting = 6;
                approach_zero_f(&mut e.light_blend, 1.0, 0.05);
            }
            7 => {
                e.prev_light_setting = 7;
                e.light_blend = 0.0;
            }
            75 => {
                e.prev_light_setting = 4;
                e.light_setting = 8;
                approach_zero_f(&mut e.light_blend, 1.0, 0.05);
            }
            8 => {
                e.prev_light_setting = 3;
                e.light_setting = 9;
                approach_f(&mut e.light_blend, 1.0, 1.0, 0.05);
            }
            9 => {
                e.prev_light_setting = 3;
                e.light_setting = 10;
                approach_zero_f(&mut e.light_blend, 1.0, 0.05);
            }
            10 => {
                e.prev_light_setting = 3;
                e.light_setting = 11;
                approach_f(&mut e.light_blend, 1.0, 1.0, 0.05);
                self.unk_1a4 = 0;
            }
            11 => {
                e.prev_light_setting = 12;
                e.light_setting = 11;
                approach_f(&mut e.light_blend, (cos_of(self.unk_1a4, 0x1800) * 0.5) + 0.5, 1.0, 1.0);
            }
            12 => {
                e.prev_light_setting = 12;
                e.light_setting = 3;
                approach_f(&mut e.light_blend, 1.0, 1.0, 0.05);
            }
            13 => {
                e.light_setting = 13;
                approach_f(&mut e.light_blend, 1.0, 1.0, 0.025);
            }
            14 => {
                e.light_setting = 14;
                e.light_blend = 1.0;
            }
            15 => {
                e.prev_light_setting = 14;
                e.light_setting = 15;
                approach_f(&mut e.light_blend, 1.0, 1.0, 0.01);
            }
            16 => {
                e.prev_light_setting = 16;
                e.light_setting = 15;
                approach_zero_f(&mut e.light_blend, 1.0, 0.05);
            }
            20 => {
                e.prev_light_setting = 2;
                e.light_setting = 1;
            }
            _ => {}
        }
        self.env_light_mode = 0;
    }

    /// `envCtx.fillScreen`: the white fades, the flashes.
    fn update_screen(&mut self, play: &mut PlayState) {
        use crate::boss_va::{screen_fill_color, set_fill_screen, set_screen_fill_color};
        if self.white_fill_alpha != 0.0 {
            set_screen_fill_color(play, [255, 255, 255, self.white_fill_alpha as i32 as u8]);
            set_fill_screen(play, true);
        } else if self.screen_flash_timer != 0 {
            set_fill_screen(play, true);
            set_screen_fill_color(play, [255, 255, 255, if self.screen_flash_timer % 2 != 0 { 100 } else { 0 }]);
            self.screen_flash_timer -= 1;
        } else {
            let [r, g, b, _] = screen_fill_color(play);
            set_screen_fill_color(play, [r, g, b, 0]);
            set_fill_screen(play, false);
        }
    }

    /// The lens flare: 1 on him, 2 where `gCustomLensFlarePos` is.
    fn update_lens_flare(&mut self, play: &mut PlayState) {
        if self.lens_flare_timer != 0 {
            self.lens_flare_timer -= 1;
            let target = match self.lens_flare_mode {
                1 => 40.0,
                4 => 25.0,
                _ => 10.0,
            };
            approach_f(&mut self.lens_flare_scale, target, 0.3, 10.0);
        } else {
            approach_zero_f(&mut self.lens_flare_scale, 1.0, 5.0);
            if self.lens_flare_scale == 0.0 {
                self.lens_flare_mode = 0;
            }
        }
        if self.lens_flare_mode == 1 {
            st(play).lens_flare_pos = self.actor.world_pos;
        }
        let pos = st(play).lens_flare_pos.to_array();
        play.env_statics.custom_lens_flare = (self.lens_flare_mode != 0).then_some(CustomLensFlare { pos, scale: self.lens_flare_scale as i16, color_intensity: 10.0, glare_strength: 0 });
    }
}

/// The windows' textures in the scene's file, both of the same picture (`ganon_boss_sceneTex_006C18`,
/// `_007418`), and `gGanondorfWindowShatterTemplateTex`.
const WINDOW_TEX: [(u32, &str); 2] = [(0x6C18, "ganon_boss_sceneTex_006C18"), (0x7418, "ganon_boss_sceneTex_007418")];
const SCENE_FILE: &str = "ganon_boss_scene";
pub(crate) const OVERLAY: &str = "ovl_Boss_Ganon";

/// `BossGanon_ShatterWindows`: 3 in 100 of the texels left broken a frame, in the scene's file itself:
/// off the template (the leading) till `GDF_WINDOW_SHATTER_FULL`.
fn shatter_windows(play: &mut PlayState, state: u8) {
    let Some(assets) = play.assets.clone() else { return };
    let texture = |file: &str, name: &str| assets.pack.texture(file, name).map_err(|e| log::error!("Boss_Ganon: {name}: {e:#}")).ok();
    let Some(template) = texture(OVERLAY, "gGanondorfWindowShatterTemplateTex") else { return };
    for (offset, name) in WINDOW_TEX {
        if !play.room_ram.scene.contains_key(&offset) {
            let Some(t) = texture(SCENE_FILE, name) else { return };
            play.room_ram.scene.insert(offset, oot_game::room::SceneRegion { indices: t.texels, tlut: t.tlut.unwrap_or_default(), texture: (t.width, t.height) });
        }
    }
    for i in 0..2048 {
        if play.room_ram.scene[&WINDOW_TEX[0].0].indices[i] != 0 && play.rand.zero_one() < 0.03 && (template.texels[i] == 0 || state == WINDOW_SHATTER_FULL) {
            for (offset, _) in WINDOW_TEX {
                if let Some(r) = play.room_ram.scene.get_mut(&offset) {
                    r.indices[i] = 1;
                }
            }
        }
    }
}

impl ActorImpl for BossGanon {
    actor_base!();

    /// `BossGanon_Update`, `BossGanon_LightBall_Update`, `func_808E1EB4`, `func_808E2544`.
    fn update(&mut self, play: &mut PlayState) {
        match self.role {
            Role::Dorf => self.update_dorf(play),
            Role::LightBall => self.update_light_ball(play),
            Role::LightEnergy => self.update_light_energy(play),
            Role::BigMagic => self.update_big_magic(play),
        }
    }

    /// `BossGanon_Destroy`; then, the last instance gone, the overlay's unload (`Actor_FreeOverlay`).
    fn destroy(&mut self, play: &mut PlayState) {
        if !play.actors.all().into_iter().any(|h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BOSS_GANON)) {
            play.overlay_statics.remove(&ACTOR_BOSS_GANON);
        }
    }

    fn draw_update(&mut self, play: &mut PlayState) {
        self.update_drawn(play);
    }

    fn has_draw(&self) -> bool {
        true
    }

    fn render_state(&self) -> RenderState {
        self.state_to_draw()
    }

    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        self.draw_state(rs, view, out);
    }

    fn collider_mut(&mut self, _id: u8) -> Option<ColliderMut<'_>> {
        Some(ColliderMut::Cylinder(&mut self.collider))
    }
}

/// The fight's meshes (`boss_ganon_draw`).
pub fn bakes() -> Vec<MeshBake> {
    crate::boss_ganon_draw::bakes()
}
