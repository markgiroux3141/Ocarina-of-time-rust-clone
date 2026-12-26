//! `En_Wallmas` (`ovl_En_Wallmas/z_en_wallmas.c`): the Wallmaster, the hand that drops from the
//! ceiling and carries Link back to where he came in (GAME-13 milestone 4). `object_wallmaster`,
//! which the Floormaster (`en_floormas.rs`) shares.
//!
//! Placed by the game's dungeons only, fourteen of them, by proximity or a switch flag and never by
//! the timer alone: the Forest Temple (two by proximity, the corridors of rooms 19 and 20), the Shadow
//! Temple and the Bottom of the Well (one each by proximity), the Spirit Temple (one by proximity,
//! one by flag 0x36), the Gerudo Training Ground (one, one by 0x11) and Inside Ganon's Castle (one,
//! five by flags 0x2D, 0x2E, 0x3B, 0x3C and 0x3D).
//!
//! - **Waiting** (`EnWallmas_WaitToDrop`): over Link wherever he goes, nothing drawn but its shadow,
//!   130 frames (`timer`); the count starts over while he climbs into first person
//!   (`PLAYER_STATE1_20`), swims or is off the ground (a proximity one's also while he's over 320
//!   from its home). At 80 `NA_SE_EN_FALL_AIM`, and its shadow grows on the floor under him, from
//!   nothing to 0.5, until it drops.
//! - **The drop** (`EnWallmas_Drop`): from 300 above Link, facing him, at -1.5 a frame each frame.
//!   Within 30 across of him and between 5 and his height + 10 above his feet it **takes him**
//!   (unless he's in a cutscene, invincible, or has `PLAYER_STATE2_4`): Link's cutscene mode 37
//!   (hanging), the one-point camera 9500, up at 2 a frame for 15 frames and at 10 for 15 more, and
//!   then `Play_TriggerRespawn`: to the dungeon's (or the grotto's) entrance.
//! - **Missed**, it lands at the height Link had, stands up, walks a turn of its animation at 3,
//!   its back towards him (`yawTowardsPlayer + 0x8000`), and jumps back to the ceiling (30 a frame
//!   from the jump's frame 20) until it's over 900 above him; then it waits again (`Timer`; the
//!   proximity kind if he's still within 200 of its home), or goes for good (`Flag`).
//! - **Hit** on the ground (4 health): knocked back at 5, then up to the ceiling
//!   (`EnWallmas_Cooldown`); at 0 it burns blue, shrinks away in 7 frames and drops from table 12.
//!   A Deku Nut, the boomerang and the hookshot stun it (blue) for 80 frames, light (white) too;
//!   fire puts a ring of fire round it.
//!
//! The draw: the hand (`gWallmasterSkel`, its root 1600 back, less and less so as it takes Link)
//! with a finger more on limb 2 (`gWallmasterFingerDL`, `EnWallMas_PostLimbDraw`), and the shadow
//! (`EnWallmas_DrawXlu`: `gCircleShadowDL` on the floor's plane).
//!
//! Params: bits 0 to 7 the type (`WallmasType`: 0 always, 1 while Link is near, 2 once a switch
//! flag is set); bits 8 to 15 the switch flag. Init keeps the type alone in `params`.
//! Flags: type 2 waits for its switch flag and drops 81 frames after it's set; placed with the flag
//! already set it's gone at once.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{scaled_step_to_s, step_to_f, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorImpl, ActorProfile, actor_spawn_floor_dust_ring, audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source, TextLine};
use oot_game::audio::sfx::{NA_SE_EN_DODO_M_GND, NA_SE_EN_GOMA_JR_FREEZE, NA_SE_OC_ABYSS, NA_SE_VO_LI_DAMAGE_S, NA_SE_VO_LI_TAKEN_AWAY};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIMMODE_ONCE, Anim, SkelAnimeStd};

use crate::player::{Player, STATE1_20, STATE1_27, STATE2_4};

/// `ACTOR_EN_WALLMAS` (`actor_table.h`: 0x0011).
pub const ACTOR_EN_WALLMAS: i16 = 0x0011;
/// `OBJECT_WALLMASTER` (`object_table.h`: 0x000B).
pub const OBJECT: &str = "object_wallmaster";
const SKEL: &str = "gWallmasterSkel";
const FINGER_DL: &str = "gWallmasterFingerDL";
/// `SkelAnime_InitFlex`'s 25 joints: the root's position and 24 limbs.
pub(crate) const LIMB_COUNT: usize = 24;

/// `En_Wallmas_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, always updating).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_WALLMAS,
    name: "En_Wallmas",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `WallmasType` (`z_en_wallmas.h`).
pub const WMT_TIMER: i16 = 0;
pub const WMT_PROXIMITY: i16 = 1;
pub const WMT_FLAG: i16 = 2;

/// `PARAMS_GET_U(thisx->params, 0, 8)`.
pub const TYPE: Field = Field::params(
    "PARAMS_GET_U(params, 0, 8)",
    0,
    8,
    Kind::Named(&[(0, "WMT_TIMER: over Link all the time he's in the room"), (1, "WMT_PROXIMITY: while he's within 200 (320 once it waits) of where it's placed"), (2, "WMT_FLAG: once, when its switch flag is set")]),
    "when it drops",
);
/// `PARAMS_GET_U(thisx->params, 8, 8)` (`switchFlag`).
pub const SWITCH_FLAG: Field = Field::params("PARAMS_GET_U(params, 8, 8)", 8, 8, Kind::SwitchFlag, "the switch flag that brings it down").when("PARAMS_GET_U(params, 0, 8)", &[WMT_FLAG as i32]);
/// `shape.rot.z`.
pub const ROT_Z: Field = Field::rot("shape.rot.z", Source::RotZ, 0, 16, Kind::Rotation, "the hand's roll (the Spirit Temple's: -1 degree)");

/// En_Wallmas' configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, ROT_Z],
    flags: &[FlagUse::new(Flag::Switch("PARAMS_GET_U(params, 8, 8)")).reads().note("type 2: drops when it's set; gone if it's set already as the room loads")],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0630).cond("C-Up while it's targeted").note("Navi: a Wallmaster: its shadow"),
    ],
};

/// `EnWallmasDamageReaction`.
pub const WALLMAS_DMG_REACT_NONE: u8 = 0;
pub const WALLMAS_DMG_REACT_STUN_BLUE: u8 = 1;
pub const WALLMAS_DMG_REACT_BURN: u8 = 2;
pub const WALLMAS_DMG_REACT_STUN_WHITE: u8 = 4;

/// `NAVI_ENEMY_WALLMASTER` (`actor.h`: 0x30).
pub const NAVI_ENEMY_WALLMASTER: u8 = 0x30;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_12, false)` (`z_en_item00.h`: the table
/// × 16).
const DROP_TABLE_12: i16 = 12 * 16;
/// `PLAYER_CSACTION_37` (`player.h`): hanging (`gPlayerAnim_link_normal_hang_up_down`).
pub const PLAYER_CSACTION_37: u8 = 37;
/// `TIMER_SCALE`: `OS_CLOCK_RATE` (62,500,000) / 10,000,000,000.
const TIMER_SCALE: f32 = 62_500_000.0 / 10_000_000_000.0;

// The sounds (`include/tables/sfx/enemybank_table.h`, `voicebank_table.h`).
/// `NA_SE_EN_FALL_AIM` (0x3890).
pub const NA_SE_EN_FALL_AIM: u16 = 0x3890;
/// `NA_SE_EN_FALL_UP` (0x3891).
pub const NA_SE_EN_FALL_UP: u16 = 0x3891;
/// `NA_SE_EN_FALL_CATCH` (0x3892).
pub const NA_SE_EN_FALL_CATCH: u16 = 0x3892;
/// `NA_SE_EN_FALL_LAND` (0x3893).
pub const NA_SE_EN_FALL_LAND: u16 = 0x3893;
/// `NA_SE_EN_FALL_WALK` (0x3894).
pub const NA_SE_EN_FALL_WALK: u16 = 0x3894;
/// `NA_SE_EN_FALL_DAMAGE` (0x3895).
pub const NA_SE_EN_FALL_DAMAGE: u16 = 0x3895;
/// `NA_SE_EN_FALL_DEAD` (0x3896).
pub const NA_SE_EN_FALL_DEAD: u16 = 0x3896;
/// `NA_SE_VO_LI_DAMAGE_S_KID` (0x6825).
pub const NA_SE_VO_LI_DAMAGE_S_KID: u16 = 0x6825;
/// `NA_SE_VO_LI_TAKEN_AWAY_KID` (0x682C).
pub const NA_SE_VO_LI_TAKEN_AWAY_KID: u16 = 0x682C;

/// `sCylinderInit`: 30 by 40, hit by Player, pushing everything.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 30, height: 40, y_shift: 0, pos: [0; 3] },
};

/// `sDamageTable`.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, WALLMAS_DMG_REACT_STUN_BLUE),  // Deku nut
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Deku stick
        dmg_entry(1, WALLMAS_DMG_REACT_NONE),       // Slingshot
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Explosive
        dmg_entry(0, WALLMAS_DMG_REACT_STUN_BLUE),  // Boomerang
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Normal arrow
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Hammer swing
        dmg_entry(0, WALLMAS_DMG_REACT_STUN_BLUE),  // Hookshot
        dmg_entry(1, WALLMAS_DMG_REACT_NONE),       // Kokiri sword
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Master sword
        dmg_entry(4, WALLMAS_DMG_REACT_NONE),       // Giant's Knife
        dmg_entry(4, WALLMAS_DMG_REACT_BURN),       // Fire arrow
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Ice arrow
        dmg_entry(4, WALLMAS_DMG_REACT_STUN_WHITE), // Light arrow
        dmg_entry(4, WALLMAS_DMG_REACT_NONE),       // Unk arrow 1
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Unk arrow 2
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Unk arrow 3
        dmg_entry(4, WALLMAS_DMG_REACT_BURN),       // Fire magic
        dmg_entry(0, WALLMAS_DMG_REACT_NONE),       // Ice magic
        dmg_entry(4, WALLMAS_DMG_REACT_STUN_WHITE), // Light magic
        dmg_entry(0, WALLMAS_DMG_REACT_NONE),       // Shield
        dmg_entry(0, WALLMAS_DMG_REACT_NONE),       // Mirror Ray
        dmg_entry(1, WALLMAS_DMG_REACT_NONE),       // Kokiri spin
        dmg_entry(4, WALLMAS_DMG_REACT_NONE),       // Giant spin
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Master spin
        dmg_entry(2, WALLMAS_DMG_REACT_NONE),       // Kokiri jump
        dmg_entry(8, WALLMAS_DMG_REACT_NONE),       // Giant jump
        dmg_entry(4, WALLMAS_DMG_REACT_NONE),       // Master jump
        dmg_entry(0, WALLMAS_DMG_REACT_NONE),       // Unknown 1
        dmg_entry(0, WALLMAS_DMG_REACT_NONE),       // Unblockable
        dmg_entry(4, WALLMAS_DMG_REACT_NONE),       // Hammer jump
        dmg_entry(0, WALLMAS_DMG_REACT_NONE),       // Unknown 2
    ],
};

/// The bakes, the Floormaster's too: the hand and the finger more, after `Gfx_SetupDL_25Opa` (or
/// `_25Xlu`, the same setup).
pub const BAKE_HAND: &str = "En_Wallmas/hand";
pub const BAKE_FINGER: &str = "En_Wallmas/finger";

pub fn bakes() -> Vec<MeshBake> {
    let bake = |name: &str, body: BakeBody| MeshBake { name: name.into(), object: OBJECT.into(), segments: Vec::new(), prelude: Vec::new(), body };
    vec![
        bake(BAKE_HAND, BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() }),
        bake(BAKE_FINGER, BakeBody::DLists(vec![(OBJECT.into(), FINGER_DL.into())])),
    ]
}

/// The hand's skeleton (`gWallmasterSkel`).
pub(crate) fn load_skeleton(play: &PlayState, who: &str) -> Option<Arc<Skeleton>> {
    play.assets.clone()?.skeleton(OBJECT, SKEL).map_err(|e| log::error!("{who}: {e:#}")).ok()
}

/// `EnWallmas_Draw`'s and `EnFloormas_Draw`'s hand under `model`: the skeleton with `OverrideLimbDraw`
/// putting its root (limb 1) `root_z` along z, and `PostLimbDraw`'s finger on limb 2 (1600, -700,
/// -1700, turned 60° about y and 15° about z, twice the size).
pub(crate) fn draw_hand(skeleton: &Skeleton, joints: &[[i16; 3]], root_z: f32, model: Mat4) -> [DrawCmd; 2] {
    let bones = skeleton.pose_override(joints, |limb, pos, _rot| {
        if limb == 1 {
            pos.z += root_z;
        }
        Mat4::IDENTITY
    });
    let finger = model
        * bones.get(1).copied().unwrap_or(Mat4::IDENTITY)
        * Mat4::from_translation(Vec3::new(1600.0, -700.0, -1700.0))
        * Mat4::from_rotation_y(60f32.to_radians())
        * Mat4::from_rotation_z(15f32.to_radians())
        * Mat4::from_scale(Vec3::splat(2.0));
    [
        DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_HAND)), transform: model, bones, params: Default::default() },
        DrawCmd::new(MeshKey::named(keys::bake(BAKE_FINGER)), finger),
    ]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitToDrop,
    Drop,
    Land,
    Stand,
    Walk,
    JumpToCeiling,
    ReturnToCeiling,
    TakeDamage,
    Cooldown,
    Die,
    TakePlayer,
    WaitForProximity,
    WaitForSwitchFlag,
    Stun,
}

impl Action {
    pub fn decomp_name(self) -> &'static str {
        match self {
            Action::WaitToDrop => "EnWallmas_WaitToDrop",
            Action::Drop => "EnWallmas_Drop",
            Action::Land => "EnWallmas_Land",
            Action::Stand => "EnWallmas_Stand",
            Action::Walk => "EnWallmas_Walk",
            Action::JumpToCeiling => "EnWallmas_JumpToCeiling",
            Action::ReturnToCeiling => "EnWallmas_ReturnToCeiling",
            Action::TakeDamage => "EnWallmas_TakeDamage",
            Action::Cooldown => "EnWallmas_Cooldown",
            Action::Die => "EnWallmas_Die",
            Action::TakePlayer => "EnWallmas_TakePlayer",
            Action::WaitForProximity => "EnWallmas_WaitForProximity",
            Action::WaitForSwitchFlag => "EnWallmas_WaitForSwitchFlag",
            Action::Stun => "EnWallmas_Stun",
        }
    }
}

/// The animations of `object_wallmaster` the overlay plays.
struct Anims {
    damage: Anim,
    recover_from_damage: Anim,
    jump: Anim,
    lunge: Anim,
    walk: Anim,
    stop_walk: Anim,
    hover: Anim,
    wait: Anim,
    stand_up: Anim,
}

impl Anims {
    fn load(play: &PlayState) -> Option<Anims> {
        let a = play.assets.clone()?;
        let get = |s: &str| a.animation(OBJECT, s).map_err(|e| log::error!("En_Wallmas: {e:#}")).ok();
        Some(Anims {
            damage: get("gWallmasterDamageAnim")?,
            recover_from_damage: get("gWallmasterRecoverFromDamageAnim")?,
            jump: get("gWallmasterJumpAnim")?,
            lunge: get("gWallmasterLungeAnim")?,
            walk: get("gWallmasterWalkAnim")?,
            stop_walk: get("gWallmasterStopWalkAnim")?,
            hover: get("gWallmasterHoverAnim")?,
            wait: get("gWallmasterWaitAnim")?,
            stand_up: get("gWallmasterStandUpAnim")?,
        })
    }
}

/// `Math_Vec3f_DistXZ`.
fn dist_xz(a: Vec3, b: Vec3) -> f32 {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    (dx * dx + dz * dz).sqrt()
}

/// `GET_PLAYER(play)`.
fn player(play: &PlayState) -> Option<&Player> {
    play.player.and_then(|h| play.actors.downcast::<Player>(h))
}

pub struct EnWallmas {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anims: Option<Anims>,
    pub action: Action,
    /// `timer`: the frames to the drop (130), of the stun (80), and in the carrying (from -30 by 2)
    /// and the return (by 9, its shadow fading) counting up.
    pub timer: i16,
    pub switch_flag: i16,
    /// `yTarget`: where it lands (Link's height as it dropped).
    pub y_target: f32,
    pub collider: ColliderCylinder,
    /// `actor.draw` isn't `NULL`.
    pub drawn: bool,
}

impl EnWallmas {
    /// `Animation_Change(anim, speed, start, end, ANIMMODE_ONCE, morph)`; `end` `None` its last
    /// frame.
    fn change(&mut self, f: impl Fn(&Anims) -> &Anim, speed: f32, start: f32, end: Option<f32>, morph: f32) {
        if let Some(a) = self.anims.as_ref().map(|a| f(a).clone()) {
            let end = end.unwrap_or_else(|| a.last_frame());
            self.skel.change(a, speed, start, end, ANIMMODE_ONCE, morph);
        }
    }

    /// `Animation_PlayOnce`.
    fn play_once(&mut self, f: impl Fn(&Anims) -> &Anim) {
        self.change(f, 1.0, 0.0, None, 0.0);
    }

    /// `EnWallmas_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain: naviEnemyId NAVI_ENEMY_WALLMASTER, lockOnArrowOffset 5500, gravity -1.5.
        actor.navi_enemy_id = NAVI_ENEMY_WALLMASTER;
        actor.target_arrow_offset = 5500.0;
        actor.gravity = -1.5;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::None, 0.5);
        // sColChkInfoInit: health 4, 30 by 40, mass 150.
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.col_chk_info.health = 4;
        actor.col_chk_info.cyl_radius = 30;
        actor.col_chk_info.cyl_height = 40;
        actor.col_chk_info.mass = 150;
        let anims = Anims::load(play);
        let mut this = EnWallmas {
            // SkelAnime_InitFlex(.., gWallmasterWaitAnim, .., 25).
            skel: SkelAnimeStd::init_flex(LIMB_COUNT, anims.as_ref().map(|a| a.wait.clone())),
            skeleton: load_skeleton(play, "En_Wallmas"),
            anims,
            action: Action::WaitToDrop,
            timer: 0,
            switch_flag: SWITCH_FLAG.get(actor.params),
            y_target: 0.0,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            drawn: true,
            actor,
        };
        // schema: init keeps the type alone in the params
        this.actor.params = TYPE.get(this.actor.params);
        match TYPE.get(this.actor.params) {
            WMT_FLAG => {
                if play.flags.get_switch(this.switch_flag as i32) {
                    this.actor.kill();
                } else {
                    this.proximity_or_switch_init();
                }
            }
            WMT_PROXIMITY => this.proximity_or_switch_init(),
            _ => this.timer_init(play),
        }
        Box::new(this)
    }

    /// `EnWallmas_TimerInit`: over Link, not targetable, 130 frames.
    fn timer_init(&mut self, play: &PlayState) {
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.flags |= ACTOR_FLAG_DRAW_CULLING_DISABLED;
        self.timer = 0x82;
        self.actor.velocity.y = 0.0;
        if let Some(p) = player(play) {
            self.actor.world_pos.y = p.actor.world_pos.y;
            self.actor.floor_height = p.actor.floor_height;
        }
        self.drawn = true;
        self.action = Action::WaitToDrop;
    }

    /// `EnWallmas_SetupDrop`: 300 over Link, facing him.
    fn setup_drop(&mut self, play: &PlayState) {
        self.change(|a| &a.lunge, 0.0, 20.0, None, 0.0);
        if let Some(p) = player(play) {
            self.y_target = p.actor.world_pos.y;
            self.actor.world_pos.y = p.actor.world_pos.y + 300.0;
            self.actor.world_rot.y = p.actor.shape_rot.y.wrapping_add(i16::MIN);
            self.actor.floor_height = p.actor.floor_height;
        }
        // (The renderer: not blended from Link's feet.)
        self.actor.teleported = true;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.flags &= !ACTOR_FLAG_DRAW_CULLING_DISABLED;
        self.action = Action::Drop;
    }

    /// `EnWallmas_SetupLand`.
    fn setup_land(&mut self, play: &mut PlayState) {
        self.change(|a| &a.jump, 1.0, 41.0, None, -3.0);
        actor_spawn_floor_dust_ring(play, &self.actor, self.actor.world_pos, 15.0, 6, 20.0, 300, 100, true);
        audio_play_actor_sfx2(play, NA_SE_EN_FALL_LAND);
        self.action = Action::Land;
    }

    /// `EnWallmas_SetupStand`.
    fn setup_stand(&mut self) {
        self.play_once(|a| &a.stand_up);
        self.action = Action::Stand;
    }

    /// `EnWallmas_SetupWalk`: the walk once at 3 (`Animation_PlayOnceSetSpeed`), moving at 3.
    fn setup_walk(&mut self) {
        self.change(|a| &a.walk, 3.0, 0.0, None, 0.0);
        self.action = Action::Walk;
        self.actor.speed_xz = 3.0;
    }

    /// `EnWallmas_SetupJumpToCeiling`.
    fn setup_jump_to_ceiling(&mut self) {
        self.play_once(|a| &a.stop_walk);
        self.action = Action::JumpToCeiling;
        self.actor.speed_xz = 0.0;
    }

    /// `EnWallmas_SetupReturnToCeiling`.
    fn setup_return_to_ceiling(&mut self) {
        self.timer = 0;
        self.actor.speed_xz = 0.0;
        self.change(|a| &a.jump, 3.0, 0.0, None, -3.0);
        self.action = Action::ReturnToCeiling;
    }

    /// `EnWallmas_SetupTakeDamage`: knocked 5 back and 10 up, away from what hit it (an arrow's or
    /// a seed's own way).
    fn setup_take_damage(&mut self, play: &PlayState) {
        // Animation_MorphToPlayOnce.
        self.change(|a| &a.damage, 1.0, 0.0, None, -3.0);
        let dmg_flags = self.collider.info.ac_hit_elem.map(|h| h.at_dmg_info.dmg_flags).unwrap_or(0);
        if let Some(ac) = self.collider.base.ac.and_then(|h| play.actors.actor(h)) {
            self.actor.world_rot.y = if dmg_flags & (DMG_ARROW | DMG_SLINGSHOT) != 0 { ac.world_rot.y } else { vec3f_yaw(self.actor.world_pos, ac.world_pos).wrapping_add(i16::MIN) };
        }
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 20);
        self.action = Action::TakeDamage;
        self.actor.speed_xz = 5.0;
        self.actor.velocity.y = 10.0;
    }

    /// `EnWallmas_SetupCooldown`.
    fn setup_cooldown(&mut self) {
        self.play_once(|a| &a.recover_from_damage);
        self.actor.speed_xz = 0.0;
        self.actor.velocity.y = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.action = Action::Cooldown;
    }

    /// `EnWallmas_SetupDie`: the blue flame (`EffectSsDeadDb`), and a drop from table 12.
    fn setup_die(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = 0.0;
        self.actor.velocity.y = 0.0;
        let pos = self.actor.world_pos;
        play.with_ss(|s| s.dead_db_spawn(pos, Vec3::ZERO, Vec3::ZERO, 250, -10, [255, 255, 255, 255], [0, 0, 255], 1, 9, 1));
        // @bug (game): this drop and EnWallmas_Die's: two for one Wallmaster.
        crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_12);
        self.action = Action::Die;
    }

    /// `EnWallmas_SetupTakePlayer`: Link hanging (cutscene mode 37), the camera 9500.
    fn setup_take_player(&mut self, play: &mut PlayState) {
        self.change(|a| &a.hover, 1.0, 0.0, None, -5.0);
        self.timer = -0x1E;
        self.action = Action::TakePlayer;
        self.actor.speed_xz = 0.0;
        self.actor.velocity.y = 0.0;
        self.y_target = self.actor.y_dist_to_player;
        play.player_set_cs_action(play.cur_actor, PLAYER_CSACTION_37);
        let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
        play.onepoint_cutscene_init(9500, 9999, me, CAM_ID_MAIN);
    }

    /// `EnWallmas_ProximityOrSwitchInit`: nothing drawn, not targetable.
    fn proximity_or_switch_init(&mut self) {
        self.timer = 0;
        self.drawn = false;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = if TYPE.get(self.actor.params) == WMT_PROXIMITY { Action::WaitForProximity } else { Action::WaitForSwitchFlag };
    }

    /// `EnWallmas_SetupStun`: 80 frames.
    fn setup_stun(&mut self, play: &mut PlayState) {
        self.change(|a| &a.jump, 1.5, 0.0, Some(20.0), -3.0);
        self.actor.speed_xz = 0.0;
        if self.actor.col_chk_info.damage_reaction == WALLMAS_DMG_REACT_STUN_WHITE {
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_GRAY, 255, COLORFILTER_BUFFLAG_OPA, 80);
        } else {
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 255, COLORFILTER_BUFFLAG_OPA, 80);
            audio_play_actor_sfx2(play, NA_SE_EN_GOMA_JR_FREEZE);
        }
        self.timer = 0x50;
        self.action = Action::Stun;
    }

    /// `EnWallmas_WaitToDrop`: see the module's docs.
    fn wait_to_drop(&mut self, play: &mut PlayState) {
        let Some(p) = player(play) else { return };
        let (pos, state1, bg_flags) = (p.actor.world_pos, p.state1, p.actor.bg_check_flags);
        self.actor.world_pos = pos;
        self.actor.floor_height = p.actor.floor_height;
        self.actor.floor_poly = p.actor.floor_poly;
        if self.timer != 0 {
            self.timer -= 1;
        }
        if state1 & STATE1_20 != 0 || state1 & STATE1_27 != 0 || bg_flags & BGCHECKFLAG_GROUND == 0 || (TYPE.get(self.actor.params) == WMT_PROXIMITY && 320.0 < dist_xz(self.actor.home_pos, pos)) {
            play.audio.stop_sfx_by_id(NA_SE_EN_FALL_AIM);
            self.timer = 0x82;
        }
        if self.timer == 0x50 {
            audio_play_actor_sfx2(play, NA_SE_EN_FALL_AIM);
        }
        if self.timer == 0 {
            self.setup_drop(play);
        }
    }

    /// `EnWallmas_Drop`: Link caught under it.
    fn drop_(&mut self, play: &mut PlayState) {
        let Some((state2, invincibility_timer, height)) = player(play).map(|p| (p.state2, p.invincibility_timer, p.cylinder.dim.height)) else { return };
        if !play.player_in_cs_mode()
            && state2 & STATE2_4 == 0
            && invincibility_timer >= 0
            && self.actor.xz_dist_to_player < 30.0
            && self.actor.y_dist_to_player < -5.0
            && -((height as i32 + 10) as f32) < self.actor.y_dist_to_player
        {
            self.setup_take_player(play);
        }
    }

    /// `EnWallmas_Land`.
    fn land(&mut self) {
        if self.skel.update() {
            self.setup_stand();
        }
    }

    /// `EnWallmas_Stand`: turning its back on Link, 0xB6 a frame.
    fn stand(&mut self) {
        if self.skel.update() {
            self.setup_walk();
        }
        scaled_step_to_s(&mut self.actor.world_rot.y, self.actor.yaw_towards_player.wrapping_add(i16::MIN), 0xB6);
    }

    /// `EnWallmas_Walk`.
    fn walk(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.setup_jump_to_ceiling();
        }
        scaled_step_to_s(&mut self.actor.world_rot.y, self.actor.yaw_towards_player.wrapping_add(i16::MIN), 0xB6);
        if [0.0, 12.0, 24.0, 36.0].into_iter().any(|f| self.skel.on_frame(f)) {
            audio_play_actor_sfx2(play, NA_SE_EN_FALL_WALK);
        }
    }

    /// `EnWallmas_JumpToCeiling`.
    fn jump_to_ceiling(&mut self) {
        if self.skel.update() {
            self.setup_return_to_ceiling();
        }
    }

    /// `EnWallmas_ReturnToCeiling`: up 30 a frame from the jump's frame 20, until it's over 900
    /// above Link.
    fn return_to_ceiling(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.cur_frame > 20.0 {
            self.timer += 9;
            self.actor.world_pos.y += 30.0;
        }
        if self.skel.on_frame(20.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_FALL_UP);
        }
        if self.actor.y_dist_to_player < -900.0 {
            if TYPE.get(self.actor.params) == WMT_FLAG {
                self.actor.kill();
                return;
            }
            let near = player(play).is_some_and(|p| dist_xz(self.actor.home_pos, p.actor.world_pos) < 200.0);
            if TYPE.get(self.actor.params) == WMT_TIMER || near {
                self.timer_init(play);
            } else {
                self.proximity_or_switch_init();
            }
        }
    }

    /// `EnWallmas_TakeDamage`.
    fn take_damage(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if self.actor.col_chk_info.health == 0 {
                self.setup_die(play);
            } else {
                self.setup_cooldown();
            }
        }
        if self.skel.on_frame(13.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
        }
        step_to_f(&mut self.actor.speed_xz, 0.0, 0.2);
    }

    /// `EnWallmas_Cooldown`.
    fn cooldown(&mut self) {
        if self.skel.update() {
            self.setup_return_to_ceiling();
        }
    }

    /// `EnWallmas_Die`: shrinking 0.0015 a frame, then the drop and gone.
    fn die(&mut self, play: &mut PlayState) {
        if step_to_f(&mut self.actor.scale.x, 0.0, 0.0015) {
            self.actor.scale = Vec3::splat(0.01);
            let pos = self.actor.world_pos;
            crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_12);
            self.actor.kill();
        }
        self.actor.scale.z = self.actor.scale.x;
        self.actor.scale.y = self.actor.scale.x;
    }

    /// `EnWallmas_TakePlayer`: down to Link's shoulders while its fingers close (`gWallmasterHoverAnim`),
    /// then up with him under it, and at 30 his respawn.
    fn take_player(&mut self, play: &mut PlayState) {
        let adult = play.save.adult;
        if self.skel.on_frame(1.0) {
            // Player_PlaySfx((Player*)&this->actor, ..): Link's cry where the Wallmaster is.
            // @bug (game): the cast is unsafe; only projectedPos is read.
            audio_play_actor_sfx2(play, if adult { NA_SE_VO_LI_DAMAGE_S } else { NA_SE_VO_LI_DAMAGE_S_KID });
            audio_play_actor_sfx2(play, NA_SE_EN_FALL_CATCH);
        }
        let Some(ph) = play.player else { return };
        if self.skel.update() {
            self.actor.world_pos.y += if self.timer < 0 { 2.0 } else { 10.0 };
            let pos = self.actor.world_pos;
            if let Some(p) = play.actors.actor_mut(ph) {
                p.world_pos = Vec3::new(pos.x, pos.y - if adult { 50.0 } else { 30.0 }, pos.z);
            }
            if self.timer == -0x1E {
                // @bug (game): the same cast.
                audio_play_actor_sfx2(play, if adult { NA_SE_VO_LI_TAKEN_AWAY } else { NA_SE_VO_LI_TAKEN_AWAY_KID });
            }
            if self.timer == 0 {
                audio_play_actor_sfx2(play, NA_SE_EN_FALL_UP);
            }
            self.timer += 2;
        } else if let Some(p) = play.actors.actor(ph) {
            step_to_f(&mut self.actor.world_pos.y, p.world_pos.y + if adult { 50.0 } else { 30.0 }, 5.0);
        }
        if let Some(p) = play.actors.actor(ph) {
            step_to_f(&mut self.actor.world_pos.x, p.world_pos.x, 3.0);
            step_to_f(&mut self.actor.world_pos.z, p.world_pos.z, 3.0);
        }
        if self.timer == 0x1E {
            play.audio.play_sfx_centered(NA_SE_OC_ABYSS);
            play.trigger_respawn();
        }
    }

    /// `EnWallmas_WaitForProximity`: Link within 200 of its home.
    fn wait_for_proximity(&mut self, play: &PlayState) {
        if player(play).is_some_and(|p| dist_xz(self.actor.home_pos, p.actor.world_pos) < 200.0) {
            self.timer_init(play);
        }
    }

    /// `EnWallmas_WaitForSwitchFlag`: its flag set, 81 frames to the drop.
    fn wait_for_switch_flag(&mut self, play: &PlayState) {
        if play.flags.get_switch(self.switch_flag as i32) {
            self.timer_init(play);
            self.timer = 0x51;
        }
    }

    /// `EnWallmas_Stun`.
    fn stun(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 0 {
            if self.actor.col_chk_info.health == 0 {
                self.setup_die(play);
            } else {
                self.setup_return_to_ceiling();
            }
        }
    }

    /// `EnWallmas_ColUpdate`: a hit.
    fn col_update(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        let elem = self.collider.info;
        self.actor.set_drop_flag(&elem, true);
        let (reaction, damage) = (self.actor.col_chk_info.damage_reaction, self.actor.col_chk_info.damage);
        if reaction == WALLMAS_DMG_REACT_NONE && damage == 0 {
            return;
        }
        if self.actor.apply_damage() == 0 {
            enemy_start_finishing_blow(play, &self.actor);
            audio_play_actor_sfx2(play, NA_SE_EN_FALL_DEAD);
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        } else if damage != 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_FALL_DAMAGE);
        }
        if reaction == WALLMAS_DMG_REACT_STUN_WHITE || reaction == WALLMAS_DMG_REACT_STUN_BLUE {
            if self.action != Action::Stun {
                self.setup_stun(play);
            }
        } else {
            if reaction == WALLMAS_DMG_REACT_BURN
                && let Some(me) = play.cur_actor
            {
                let r = self.actor.shape_rot;
                let pos = self.actor.world_pos;
                let a = oot_game::effect::SsActor { handle: me, world_pos: pos, shape_rot: [r.x, r.y, r.z] };
                play.with_ss(|s| s.fcircle_spawn(a, pos, 40, 40));
            }
            self.setup_take_damage(play);
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitToDrop => self.wait_to_drop(play),
            Action::Drop => self.drop_(play),
            Action::Land => self.land(),
            Action::Stand => self.stand(),
            Action::Walk => self.walk(play),
            Action::JumpToCeiling => self.jump_to_ceiling(),
            Action::ReturnToCeiling => self.return_to_ceiling(play),
            Action::TakeDamage => self.take_damage(play),
            Action::Cooldown => self.cooldown(),
            Action::Die => self.die(play),
            Action::TakePlayer => self.take_player(play),
            Action::WaitForProximity => self.wait_for_proximity(play),
            Action::WaitForSwitchFlag => self.wait_for_switch_flag(play),
            Action::Stun => self.stun(play),
        }
    }

    /// `EnWallmas_DrawXlu`'s `xzScale`, `None` when it draws no shadow: no floor, or over 80
    /// frames from the drop.
    pub fn shadow_scale(&self) -> Option<f32> {
        if self.actor.floor_poly.is_none() || (self.timer >= 0x51 && self.action != Action::Stun) {
            return None;
        }
        Some(match self.action {
            Action::WaitToDrop | Action::ReturnToCeiling | Action::TakePlayer | Action::WaitForSwitchFlag => (0x50 - self.timer as i32).min(0x50) as f32 * TIMER_SCALE,
            _ => self.actor.scale.x * 50.0,
        })
    }

    /// `EnWallMas_OverrideLimbDraw`: the root 1600 back, less as it takes Link.
    fn root_z(&self) -> f32 {
        if self.action != Action::TakePlayer { -1600.0 } else { -((1600.0 * (self.skel.end_frame - self.skel.cur_frame)) / self.skel.end_frame) }
    }
}

impl ActorImpl for EnWallmas {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnWallmas_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.col_update(play);
        self.run_action(play);
        if matches!(self.action, Action::WaitToDrop | Action::WaitForProximity | Action::TakePlayer | Action::WaitForSwitchFlag) {
            return;
        }
        if self.action != Action::ReturnToCeiling {
            // Actor_MoveXZGravity.
            self.actor.move_forward();
        }
        if self.action != Action::Drop {
            let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
            self.actor.update_bg_check_info(&play.col, 20.0, 25.0, 0.0, flags);
        } else if self.actor.world_pos.y <= self.y_target {
            self.actor.world_pos.y = self.y_target;
            self.actor.velocity.y = 0.0;
            self.setup_land(play);
        }
        if self.action != Action::Die && self.action != Action::Drop {
            self.collider.update(&self.actor);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
            if self.action != Action::TakeDamage && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && self.actor.freeze_timer == 0 {
                play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            }
        }
        self.actor.set_focus(25.0);
        if self.action == Action::TakeDamage {
            return;
        }
        self.actor.shape_rot.y = self.actor.world_rot.y;
    }

    fn has_draw(&self) -> bool {
        self.drawn
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        let shadow = self.shadow_scale();
        rs.values = vec![self.root_z(), self.actor.floor_height, shadow.unwrap_or(0.0)];
        rs.switches = vec![(self.action != Action::WaitToDrop) as u32, shadow.is_some() as u32];
        rs
    }

    /// `EnWallmas_Draw`: the hand (not while it waits), and `EnWallmas_DrawXlu`'s shadow.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let ([root_z, floor_height, shadow_scale], [hand, shadow]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        if *hand != 0
            && let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton)
        {
            out.opa.extend(draw_hand(skeleton, &joints.rot, *root_z, actor_draw_matrix(rs)));
        }
        // Gfx_SetupDL_44Xlu, prim (0, 0, 0, 255), gCircleShadowDL on the floor's plane
        // (func_80038A28), in POLY_XLU_DISP. (No shadow combiner: SETUPDL_44's
        // G_CC_MODULATEIA_PRIM with the black prim is the same black.)
        if *shadow != 0
            && let Some(f) = self.actor.floor_poly
        {
            let m = oot_game::shadow::func_80038a28(play.col.poly(f).normal, Vec3::new(rs.pos.x, *floor_height, rs.pos.z)) * Mat4::from_scale(Vec3::new(*shadow_scale, 1.0, *shadow_scale));
            out.xlu.push(oot_game::shadow::shadow_cmd(oot_game::shadow::BAKE_CIRCLE, m, [0, 0, 0], 255));
        }
    }

    /// `EnWallmas_Destroy`: its collider (nothing to free here).
    fn destroy(&mut self, _play: &mut PlayState) {}

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
