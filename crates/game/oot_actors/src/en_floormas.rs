//! `En_Floormas` (`ovl_En_Floormas/z_en_floormas.c`): the Floormaster, the hand that runs along the
//! floor, flies at Link and, cut down, comes apart into three small ones that cling to him and grow
//! together again (GAME-13 milestone 4). The Wallmaster's object and hand (`en_wallmas.rs`).
//!
//! The game's: the Forest Temple's room 18 (one), the Shadow Temple (two together, and an invisible
//! one) and the Spirit Temple (an invisible one).
//!
//! - **Three actors from the start**: a placed Floormaster spawns two small ones (params 0x10, its
//!   invisible bit with them) hidden inside it (`EnFloormas_SmallWait`: nothing drawn, no
//!   collision), the three linked in a ring by `parent` and `child`. Any of the three is the whole
//!   one after a merge.
//! - **Big** (scale 0.01, 4 health): it waits (`EnFloormas_BigDecideAction`), turns to Link within
//!   400 behind it, walks two to five turns of its animation at 1.5 (turning from the walls), runs
//!   at him at 5 within 320 in front of it; within 280, facing him, it **rises** 10 a frame
//!   (`EnFloormas_Hover`) and **flies** at him (`EnFloormas_Charge`: 0.5 up to 15, sliding on dust
//!   10 above the floor, 25 frames or to a wall): 0x10 damage, knocking him back, and it's thrown
//!   back itself. From the hover to its landing it's hard (`AC_HARD`, green fog pulsing over 40
//!   frames): every blow bounces.
//! - **Cut down** (`EnFloormas_Die`): the three fly apart at 4, a third of a turn between them,
//!   scale 0.004, 2 health each. A small one runs for 50 frames (away from Link within 120), then
//!   at him, and jumps from within 80. On Link's body it **clings** (`play->grabPlayer`,
//!   `EnFloormas_GrabLink`), 8 damage every 20 frames of its count, until he shakes it off.
//! - **The merge**: once each of the three has let go of Link or is dead, the one just shaken off
//!   leads (params 0x40), hard and green, and the others left (0x20) run to it and jump in from 80.
//!   `EnFloormas_Merge` grows by 0.0005 a frame to 0.007 while one is still out, to 0.01 with none;
//!   1500 frames on, the stragglers shrink away and it grows without them. Whole, it has 4 health
//!   and both smalls inside it again.
//! - A small one killed shrinks away (blue flame) and waits hidden; it drops from table 9. When the
//!   last one goes, all three do.
//! - The Deku Nut, the boomerang and the hookshot stun the big one (80 frames); light too (white);
//!   the hookshot does a small one 2 damage instead. Fire puts a ring of fire round it.
//!
//! The draw: the Wallmaster's hand and finger, its root `zOffset` along z (-1600, to 1200 as it
//! flies: standing on its wrist, then flying fingers first). **The invisible type** is drawn
//! (`EnFloormas_DrawHighlighted`, `Gfx_SetupDL_25Xlu`) only through the Lens of Truth
//! (`ACTOR_FLAG_REACT_TO_LENS`), its small ones too.
//!
//! Params: bit 15 invisible (init clears it); bits 0 to 14 0x10 a small one, waiting hidden (its
//! parent's spawns, never placed), else a big one (it's written over: 0x10 small, 0x20 merging,
//! 0x40 the merge's leader, 0 whole again).
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_math::{approach_s, cos_s, f2s, scaled_step_to_s, sin_s, step_to_f, step_to_s, vec3f_yaw};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorHandle, ActorImpl, ActorProfile, actor_spawn_floor_dust_ring, audio_play_actor_sfx2, enemy_start_finishing_blow, player_play_sfx};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::{NA_SE_EN_DODO_M_GND, NA_SE_EN_GOMA_JR_FREEZE, NA_SE_VO_LI_DAMAGE_S, SFX_FLAG};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};

use crate::en_wallmas::{LIMB_COUNT, NA_SE_EN_FALL_DAMAGE, NA_SE_EN_FALL_DEAD, NA_SE_EN_FALL_LAND, NA_SE_EN_FALL_WALK, NA_SE_VO_LI_DAMAGE_S_KID, OBJECT, draw_hand, load_skeleton};
use crate::player::{Player, STATE2_7, play_damage_player, play_grab_player};

/// `ACTOR_EN_FLOORMAS` (`actor_table.h`: 0x008E).
pub const ACTOR_EN_FLOORMAS: i16 = 0x008E;

/// `ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER` (`actor.h`: 1 << 10).
const ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER: u32 = 1 << 10;

/// `En_Floormas_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, the hookshot
/// pulling Link to it).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_FLOORMAS,
    name: "En_Floormas",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `SPAWN_INVISIBLE` (0x8000).
pub const INVISIBLE: Field = Field::params("SPAWN_INVISIBLE", 15, 1, Kind::Named(&[(0, "seen"), (1, "invisible: seen only through the Lens of Truth")]), "whether it needs the Lens of Truth");
/// The params without `SPAWN_INVISIBLE`: `SPAWN_SMALL` (0x10) or a big one.
pub const KIND: Field = Field::params(
    "params & 0x7FFF",
    0,
    15,
    Kind::Range(0, 0x7FFF),
    "0 a Floormaster; 0x10 (SPAWN_SMALL) one of the two small ones it spawns, hidden and waiting for it: never placed (alone it does nothing)",
);

/// En_Floormas' configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[INVISIBLE, KIND], flags: &[], todo: false, objects: &[], texts: &[] };

/// `SPAWN_SMALL`, `MERGE_FOLLOWER`, `MERGE_LEADER`.
pub const SPAWN_SMALL: i16 = 0x10;
pub const MERGE_FOLLOWER: i16 = 0x20;
pub const MERGE_LEADER: i16 = 0x40;

/// `NAVI_ENEMY_FLOORMASTER` (`actor.h`: 0x31).
pub const NAVI_ENEMY_FLOORMASTER: u8 = 0x31;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_9, false)` (`z_en_item00.h`: the table
/// × 16).
const DROP_TABLE_9: i16 = 9 * 16;
/// `sColChkInfoInit.health`.
const HEALTH: u8 = 4;

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_FLOORMASTER_SLIDING` (0x3834).
pub const NA_SE_EN_FLOORMASTER_SLIDING: u16 = 0x3834;
/// `NA_SE_EN_FLOORMASTER_ATTACK` (0x3930).
pub const NA_SE_EN_FLOORMASTER_ATTACK: u16 = 0x3930;
/// `NA_SE_EN_FLOORMASTER_SM_WALK` (0x3931).
pub const NA_SE_EN_FLOORMASTER_SM_WALK: u16 = 0x3931;
/// `NA_SE_EN_FLOORMASTER_SM_DEAD` (0x3932).
pub const NA_SE_EN_FLOORMASTER_SM_DEAD: u16 = 0x3932;
/// `NA_SE_EN_FLOORMASTER_RESTORE` (0x3933).
pub const NA_SE_EN_FLOORMASTER_RESTORE: u16 = 0x3933;
/// `NA_SE_EN_FLOORMASTER_EXPAND` (0x3934).
pub const NA_SE_EN_FLOORMASTER_EXPAND: u16 = 0x3934;
/// `NA_SE_EN_FLOORMASTER_SPLIT` (0x3935).
pub const NA_SE_EN_FLOORMASTER_SPLIT: u16 = 0x3935;
/// `NA_SE_EN_FLOORMASTER_SM_STICK` (0x3936).
pub const NA_SE_EN_FLOORMASTER_SM_STICK: u16 = 0x3936;
/// `NA_SE_EN_FLOORMASTER_SM_LAND` (0x3937).
pub const NA_SE_EN_FLOORMASTER_SM_LAND: u16 = 0x3937;

/// `sCylinderInit`: 25 by 40, hitting for 0x10 with a knockback, hit by Player and hooked.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_KNOCKBACK, damage: 0x10 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_HARD,
        ac_elem_flags: ACELEM_ON | ACELEM_HOOKABLE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 25, height: 40, y_shift: 0, pos: [0; 3] },
};

/// `sDamageTable`'s reactions (numbers in the C): 1 a stun (blue), 2 fire, 4 light (white).
pub const DMG_REACT_NONE: u8 = 0x0;
pub const DMG_REACT_STUN: u8 = 0x1;
pub const DMG_REACT_FIRE: u8 = 0x2;
pub const DMG_REACT_LIGHT: u8 = 0x4;

/// `sDamageTable`: the Wallmaster's (`EnWallmasDamageReaction`'s numbers are the same).
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, DMG_REACT_STUN),  // Deku nut
        dmg_entry(2, DMG_REACT_NONE),  // Deku stick
        dmg_entry(1, DMG_REACT_NONE),  // Slingshot
        dmg_entry(2, DMG_REACT_NONE),  // Explosive
        dmg_entry(0, DMG_REACT_STUN),  // Boomerang
        dmg_entry(2, DMG_REACT_NONE),  // Normal arrow
        dmg_entry(2, DMG_REACT_NONE),  // Hammer swing
        dmg_entry(0, DMG_REACT_STUN),  // Hookshot
        dmg_entry(1, DMG_REACT_NONE),  // Kokiri sword
        dmg_entry(2, DMG_REACT_NONE),  // Master sword
        dmg_entry(4, DMG_REACT_NONE),  // Giant's Knife
        dmg_entry(4, DMG_REACT_FIRE),  // Fire arrow
        dmg_entry(2, DMG_REACT_NONE),  // Ice arrow
        dmg_entry(4, DMG_REACT_LIGHT), // Light arrow
        dmg_entry(4, DMG_REACT_NONE),  // Unk arrow 1
        dmg_entry(2, DMG_REACT_NONE),  // Unk arrow 2
        dmg_entry(2, DMG_REACT_NONE),  // Unk arrow 3
        dmg_entry(4, DMG_REACT_FIRE),  // Fire magic
        dmg_entry(0, DMG_REACT_NONE),  // Ice magic
        dmg_entry(4, DMG_REACT_LIGHT), // Light magic
        dmg_entry(0, DMG_REACT_NONE),  // Shield
        dmg_entry(0, DMG_REACT_NONE),  // Mirror Ray
        dmg_entry(1, DMG_REACT_NONE),  // Kokiri spin
        dmg_entry(4, DMG_REACT_NONE),  // Giant spin
        dmg_entry(2, DMG_REACT_NONE),  // Master spin
        dmg_entry(2, DMG_REACT_NONE),  // Kokiri jump
        dmg_entry(8, DMG_REACT_NONE),  // Giant jump
        dmg_entry(4, DMG_REACT_NONE),  // Master jump
        dmg_entry(0, DMG_REACT_NONE),  // Unknown 1
        dmg_entry(0, DMG_REACT_NONE),  // Unblockable
        dmg_entry(4, DMG_REACT_NONE),  // Hammer jump
        dmg_entry(0, DMG_REACT_NONE),  // Unknown 2
    ],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    BigDecideAction,
    Stand,
    BigWalk,
    BigStopWalk,
    Run,
    Turn,
    Hover,
    Charge,
    Land,
    Split,
    SmallWalk,
    SmallDecideAction,
    SmallShrink,
    JumpAtLink,
    GrabLink,
    SmallFollowerJumpAtLeader,
    Merge,
    SmallWait,
    TakeDamage,
    Recover,
    Freeze,
}

impl Action {
    pub fn decomp_name(self) -> &'static str {
        match self {
            Action::BigDecideAction => "EnFloormas_BigDecideAction",
            Action::Stand => "EnFloormas_Stand",
            Action::BigWalk => "EnFloormas_BigWalk",
            Action::BigStopWalk => "EnFloormas_BigStopWalk",
            Action::Run => "EnFloormas_Run",
            Action::Turn => "EnFloormas_Turn",
            Action::Hover => "EnFloormas_Hover",
            Action::Charge => "EnFloormas_Charge",
            Action::Land => "EnFloormas_Land",
            Action::Split => "EnFloormas_Split",
            Action::SmallWalk => "EnFloormas_SmallWalk",
            Action::SmallDecideAction => "EnFloormas_SmallDecideAction",
            Action::SmallShrink => "EnFloormas_SmallShrink",
            Action::JumpAtLink => "EnFloormas_JumpAtLink",
            Action::GrabLink => "EnFloormas_GrabLink",
            Action::SmallFollowerJumpAtLeader => "EnFloormas_SmallFollowerJumpAtLeader",
            Action::Merge => "EnFloormas_Merge",
            Action::SmallWait => "EnFloormas_SmallWait",
            Action::TakeDamage => "EnFloormas_TakeDamage",
            Action::Recover => "EnFloormas_Recover",
            Action::Freeze => "EnFloormas_Freeze",
        }
    }
}

/// The animations of `object_wallmaster` the overlay plays.
struct Anims {
    damage: Anim,
    recover_from_damage: Anim,
    jump: Anim,
    walk: Anim,
    stop_walk: Anim,
    hover: Anim,
    wait: Anim,
    stand_up: Anim,
    turn: Anim,
    tap_finger: Anim,
}

impl Anims {
    fn load(play: &PlayState) -> Option<Anims> {
        let a = play.assets.clone()?;
        let get = |s: &str| a.animation(OBJECT, s).map_err(|e| log::error!("En_Floormas: {e:#}")).ok();
        Some(Anims {
            damage: get("gWallmasterDamageAnim")?,
            recover_from_damage: get("gWallmasterRecoverFromDamageAnim")?,
            jump: get("gWallmasterJumpAnim")?,
            walk: get("gWallmasterWalkAnim")?,
            stop_walk: get("gWallmasterStopWalkAnim")?,
            hover: get("gWallmasterHoverAnim")?,
            wait: get("gWallmasterWaitAnim")?,
            stand_up: get("gWallmasterStandUpAnim")?,
            turn: get("gFloormasterTurnAnim")?,
            tap_finger: get("gFloormasterTapFingerAnim")?,
        })
    }
}

/// `DECR`.
fn decr(v: &mut i16) {
    if *v != 0 {
        *v -= 1;
    }
}

pub struct EnFloormas {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anims: Option<Anims>,
    pub action: Action,
    pub action_timer: i16,
    /// `actionTarget`: the turn's yaw, then its step a frame; hard, the 40-frame count of the fog
    /// and of the clinging one's bites.
    pub action_target: i16,
    /// `zOffset`: the skeleton's root along z.
    pub z_offset: i16,
    /// `smallActionTimer`: a small one's frames before it goes at Link; the merge's 1500.
    pub small_action_timer: i16,
    pub collider: ColliderCylinder,
    /// `actor.draw` isn't `NULL` (`EnFloormas_Draw`, or `_DrawHighlighted` with
    /// `ACTOR_FLAG_REACT_TO_LENS`).
    pub drawn: bool,
}

impl EnFloormas {
    /// `Animation_Change(anim, speed, start, end, mode, morph)`; `end` `None` its last frame.
    fn change(&mut self, f: impl Fn(&Anims) -> &Anim, speed: f32, start: f32, end: Option<f32>, mode: u8, morph: f32) {
        if let Some(a) = self.anims.as_ref().map(|a| f(a).clone()) {
            let end = end.unwrap_or_else(|| a.last_frame());
            self.skel.change(a, speed, start, end, mode, morph);
        }
    }

    /// `Animation_PlayOnce` (`Animation_MorphToPlayOnce` with a `morph`).
    fn play_once(&mut self, f: impl Fn(&Anims) -> &Anim, morph: f32) {
        self.change(f, 1.0, 0.0, None, ANIMMODE_ONCE, morph);
    }

    /// Any of `frames` passed (`Animation_OnFrame`).
    fn on_frames(&self, frames: &[f32]) -> bool {
        frames.iter().any(|&f| self.skel.on_frame(f))
    }

    /// Not split (`scale.x > 0.004f`).
    fn is_big(&self) -> bool {
        self.actor.scale.x > 0.004
    }

    /// `Actor_IsFacingPlayer`: Link within `max_angle` of its shape's facing.
    fn is_facing_player(&self, max_angle: i32) -> bool {
        (self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y) as i32).abs() < max_angle
    }

    /// Hard (`colMaterial == COL_MATERIAL_HARD`): in the air, clinging or merging.
    pub fn is_hard(&self) -> bool {
        self.collider.base.col_type == COL_MATERIAL_HARD
    }

    /// `EnFloormas_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain: naviEnemyId NAVI_ENEMY_FLOORMASTER, lockOnArrowOffset 5500, gravity -1.
        actor.navi_enemy_id = NAVI_ENEMY_FLOORMASTER;
        actor.target_arrow_offset = 5500.0;
        actor.gravity = -1.0;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 50.0);
        // sColChkInfoInit: health 4, 30 by 40, mass 150.
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.col_chk_info.health = HEALTH;
        actor.col_chk_info.cyl_radius = 30;
        actor.col_chk_info.cyl_height = 40;
        actor.col_chk_info.mass = 150;
        let invisible = INVISIBLE.get(actor.params) != 0;
        // schema: the invisible bit off
        actor.params = KIND.get(actor.params);
        if invisible {
            actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
        }
        let anims = Anims::load(play);
        let mut this = EnFloormas {
            // SkelAnime_InitFlex(.., gWallmasterWaitAnim, .., 25).
            skel: SkelAnimeStd::init_flex(LIMB_COUNT, anims.as_ref().map(|a| a.wait.clone())),
            skeleton: load_skeleton(play, "En_Floormas"),
            anims,
            action: Action::SmallWait,
            action_timer: 0,
            action_target: 0,
            z_offset: -1600,
            small_action_timer: 0,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            drawn: true,
            actor,
        };
        if KIND.get(this.actor.params) == SPAWN_SMALL {
            this.drawn = false;
            this.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            this.action = Action::SmallWait;
            return Box::new(this);
        }
        let small = INVISIBLE.put(SPAWN_SMALL, invisible as i32);
        let pos = this.actor.world_pos;
        let Ok(parent) = play.actor_spawn(ACTOR_EN_FLOORMAS, pos, [0; 3], small) else {
            this.actor.kill();
            return Box::new(this);
        };
        this.actor.parent = Some(parent);
        let Ok(child) = play.actor_spawn(ACTOR_EN_FLOORMAS, pos, [0; 3], small) else {
            if let Some(p) = play.actors.actor_mut(parent) {
                p.kill();
            }
            this.actor.kill();
            return Box::new(this);
        };
        this.actor.child = Some(child);
        // The ring: parent->child and child->parent this one (it has no handle yet: linked once
        // it's spawned), parent->parent the child, child->child the parent.
        play.adopt_as_child_from_init(parent);
        play.adopt_from_init(child);
        if let Some(p) = play.actors.actor_mut(parent) {
            p.parent = Some(child);
        }
        if let Some(c) = play.actors.actor_mut(child) {
            c.child = Some(parent);
        }
        this.setup_big_decide_action();
        Box::new(this)
    }

    /// `EnFloormas_MakeInvulnerable`: hard, its count at 40.
    fn make_invulnerable(&mut self) {
        self.collider.base.col_type = COL_MATERIAL_HARD;
        self.collider.base.ac_flags |= AC_HARD;
        self.action_target = 0x28;
    }

    /// `EnFloormas_MakeVulnerable`.
    fn make_vulnerable(&mut self) {
        self.collider.base.col_type = COL_MATERIAL_HIT0;
        self.action_target = 0;
        self.collider.base.ac_flags &= !AC_HARD;
    }

    /// `EnFloormas_SetupBigDecideAction`.
    fn setup_big_decide_action(&mut self) {
        self.play_once(|a| &a.wait, 0.0);
        self.action = Action::BigDecideAction;
        self.actor.speed_xz = 0.0;
    }

    /// `EnFloormas_SetupStand`.
    fn setup_stand(&mut self) {
        self.play_once(|a| &a.stand_up, -3.0);
        self.action = Action::Stand;
    }

    /// `EnFloormas_SetupBigWalk`: at 1.5, two to five turns of the walk.
    fn setup_big_walk(&mut self, play: &mut PlayState) {
        if self.action != Action::Run {
            self.change(|a| &a.walk, 1.5, 0.0, None, ANIMMODE_LOOP, 0.0);
        } else {
            self.skel.play_speed = 1.5;
        }
        self.action_timer = play.rand.s16_offset(2, 4);
        self.action = Action::BigWalk;
        self.actor.speed_xz = 1.5;
    }

    /// `EnFloormas_SetupBigStopWalk`.
    fn setup_big_stop_walk(&mut self) {
        self.play_once(|a| &a.stop_walk, 0.0);
        self.action = Action::BigStopWalk;
        self.actor.speed_xz = 0.0;
    }

    /// `EnFloormas_SetupRun`: at 5.
    fn setup_run(&mut self) {
        self.action_timer = 0;
        self.action = Action::Run;
        self.actor.speed_xz = 5.0;
        self.skel.play_speed = 3.0;
    }

    /// `EnFloormas_SetupTurn`: to `actionTarget`, 15 steps (a small one's animation twice as fast,
    /// each step twice as long).
    fn setup_turn(&mut self) {
        let rot_delta = self.action_target.wrapping_sub(self.actor.shape_rot.y);
        self.actor.speed_xz = 0.0;
        if rot_delta > 0 {
            self.play_once(|a| &a.turn, -3.0);
        } else {
            let last = self.anims.as_ref().map(|a| a.turn.last_frame()).unwrap_or(0.0);
            self.change(|a| &a.turn, -1.0, last, Some(0.0), ANIMMODE_ONCE, -3.0);
        }
        if self.is_big() {
            self.action_target = f2s(rot_delta as f32 * (2.0 / 30.0));
        } else {
            self.skel.play_speed *= 2.0;
            self.action_target = f2s(rot_delta as f32 * (2.0 / 15.0));
        }
        self.action = Action::Turn;
    }

    /// `EnFloormas_SetupHover`: hard, no gravity, a ring of dust.
    fn setup_hover(&mut self, play: &mut PlayState) {
        self.change(|a| &a.hover, 3.0, 0.0, None, ANIMMODE_ONCE, -3.0);
        self.actor.speed_xz = 0.0;
        self.actor.gravity = 0.0;
        self.make_invulnerable();
        actor_spawn_floor_dust_ring(play, &self.actor, self.actor.world_pos, 15.0, 6, 20.0, 300, 100, true);
        audio_play_actor_sfx2(play, NA_SE_EN_FLOORMASTER_ATTACK);
        self.action = Action::Hover;
    }

    /// `EnFloormas_SetupCharge`: 25 frames.
    fn setup_charge(&mut self) {
        self.action_timer = 25;
        self.actor.gravity = -0.15;
        self.action = Action::Charge;
        self.actor.speed_xz = 0.5;
    }

    /// `EnFloormas_SetupLand`: 45 frames on the ground after a charge that hit nothing, else 30.
    fn setup_land(&mut self) {
        self.change(|a| &a.jump, 1.0, 41.0, Some(42.0), ANIMMODE_ONCE, 5.0);
        self.action_timer = if self.actor.speed_xz < 0.0 || self.action != Action::Charge { 30 } else { 45 };
        self.actor.gravity = -1.0;
        self.action = Action::Land;
    }

    /// `EnFloormas_SetupSplit` with its parent's facing and place: a small one, a third of a turn
    /// on from its parent, thrown 4 out and 7 up.
    fn setup_split(&mut self, parent: (i16, Vec3)) {
        self.actor.scale = Vec3::splat(0.004);
        self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        self.drawn = true;
        self.actor.shape_rot.y = parent.0.wrapping_add(0x5555);
        self.actor.world_pos = parent.1;
        self.actor.params = SPAWN_SMALL;
        self.change(|a| &a.jump, 1.0, 41.0, None, ANIMMODE_ONCE, 0.0);
        self.collider.dim.radius = f2s(CYLINDER_INIT.dim.radius as f32 * 0.6);
        self.collider.dim.height = f2s(CYLINDER_INIT.dim.height as f32 * 0.6);
        self.collider.info.ac_elem_flags &= !ACELEM_HOOKABLE;
        self.actor.speed_xz = 4.0;
        self.actor.velocity.y = 7.0;
        self.actor.col_chk_info.health = HEALTH >> 1;
        self.action = Action::Split;
    }

    /// `EnFloormas_SetupSmallWalk`: at 5.
    fn setup_small_walk(&mut self) {
        self.change(|a| &a.walk, 4.5, 0.0, None, ANIMMODE_LOOP, 0.0);
        self.action = Action::SmallWalk;
        self.actor.speed_xz = 5.0;
    }

    /// `EnFloormas_SetupSmallDecideAction`: at 5.
    fn setup_small_decide_action(&mut self) {
        if self.action != Action::SmallWalk {
            self.change(|a| &a.walk, 4.5, 0.0, None, ANIMMODE_LOOP, 0.0);
        }
        self.action = Action::SmallDecideAction;
        self.actor.speed_xz = 5.0;
    }

    /// `EnFloormas_SetupSmallShrink`: a blue flame 15 over it.
    fn setup_small_shrink(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = 0.0;
        self.actor.velocity.y = 0.0;
        let pos = self.actor.world_pos + Vec3::Y * 15.0;
        play.with_ss(|s| s.dead_db_spawn(pos, Vec3::ZERO, Vec3::ZERO, 150, -10, [255, 255, 255, 255], [0, 0, 255], 1, 9, 1));
        self.action = Action::SmallShrink;
    }

    /// `EnFloormas_SetupSmallFollowerJumpAtLeader`, `EnFloormas_SetupJumpAtLink` (`action`).
    fn setup_jump_at(&mut self, action: Action) {
        self.change(|a| &a.jump, 2.0, 0.0, Some(41.0), ANIMMODE_ONCE, 0.0);
        self.action = action;
        self.actor.speed_xz = 0.0;
    }

    /// Its place on Link: `yDelta` up him (its own height over his feet, within the limits for his
    /// age) and `xzDelta` (a tenth) along its facing.
    fn hold_on(&mut self, play: &PlayState, adult: bool, xz_delta: f32) {
        let Some(p) = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos) else { return };
        let up = -self.actor.y_dist_to_player;
        let y_delta = if adult { up.clamp(25.0, 45.0) } else { up.clamp(20.0, 30.0) };
        self.actor.world_pos.y = p.y + y_delta;
        self.actor.world_pos.x = sin_s(self.actor.shape_rot.y) * (xz_delta * 0.1) + p.x;
        self.actor.world_pos.z = cos_s(self.actor.shape_rot.y) * (xz_delta * 0.1) + p.z;
    }

    /// `EnFloormas_SetupGrabLink`: hard, not targetable, pitched down onto him.
    fn setup_grab_link(&mut self, play: &PlayState) {
        self.change(|a| &a.jump, 1.0, 36.0, Some(45.0), ANIMMODE_ONCE, -3.0);
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.speed_xz = 0.0;
        self.actor.velocity.y = 0.0;
        self.make_invulnerable();
        let adult = play.save.adult;
        self.hold_on(play, adult, if adult { -70.0 } else { -10.0 });
        self.actor.shape_rot.x = -0x4CE0;
        self.action = Action::GrabLink;
    }

    /// `EnFloormas_SetupMerge`: hard, 1500 frames for the others.
    fn setup_merge(&mut self) {
        self.play_once(|a| &a.wait, 0.0);
        self.action_timer = 0;
        self.small_action_timer = self.small_action_timer.wrapping_add(1500);
        self.make_invulnerable();
        self.action = Action::Merge;
    }

    /// `actionFunc` of one of the other two.
    fn action_of(play: &PlayState, h: Option<ActorHandle>) -> Option<Action> {
        h.and_then(|h| play.actors.downcast::<EnFloormas>(h)).map(|a| a.action)
    }

    /// `actor.params` of one of the other two.
    fn params_of(play: &PlayState, h: Option<ActorHandle>) -> Option<i16> {
        h.and_then(|h| play.actors.actor(h)).map(|a| KIND.get(a.params))
    }

    /// The merge's leader among the other two (its `parent` asked first), and its place.
    fn leader(&self, play: &PlayState) -> Option<Vec3> {
        [self.actor.parent, self.actor.child].into_iter().find(|&h| Self::params_of(play, h) == Some(MERGE_LEADER)).flatten().and_then(|h| play.actors.actor(h)).map(|a| a.world_pos)
    }

    /// `EnFloormas_SetupSmallWait`: hidden; the last of the three, all of them gone.
    fn setup_small_wait(&mut self, play: &mut PlayState) {
        let (parent, child) = (self.actor.parent, self.actor.child);
        if [parent, child].into_iter().all(|h| Self::action_of(play, h).is_none_or(|a| a == Action::SmallWait)) {
            for h in [parent, child].into_iter().flatten() {
                if let Some(a) = play.actors.actor_mut(h) {
                    a.kill();
                }
            }
            self.actor.kill();
            return;
        }
        self.drawn = false;
        self.action = Action::SmallWait;
        self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_UPDATE_CULLING_DISABLED);
    }

    /// `EnFloormas_SetupTakeDamage`: knocked 5 back and 5.5 up, away from what hit it (an arrow's
    /// or a seed's own way).
    fn setup_take_damage(&mut self, play: &PlayState) {
        self.play_once(|a| &a.damage, -3.0);
        let dmg_flags = self.ac_hit_dmg_flags();
        if let Some(ac) = self.collider.base.ac.and_then(|h| play.actors.actor(h)) {
            self.actor.world_rot.y = if dmg_flags & (DMG_ARROW | DMG_SLINGSHOT) != 0 { ac.world_rot.y } else { vec3f_yaw(self.actor.world_pos, ac.world_pos).wrapping_add(i16::MIN) };
        }
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 20);
        self.action = Action::TakeDamage;
        self.actor.speed_xz = 5.0;
        self.actor.velocity.y = 5.5;
    }

    /// `collider.elem.acHitElem->atDmgInfo.dmgFlags`.
    fn ac_hit_dmg_flags(&self) -> u32 {
        self.collider.info.ac_hit_elem.map(|h| h.at_dmg_info.dmg_flags).unwrap_or(0)
    }

    /// `EnFloormas_SetupRecover`.
    fn setup_recover(&mut self) {
        self.play_once(|a| &a.recover_from_damage, 0.0);
        self.actor.speed_xz = 0.0;
        self.actor.velocity.y = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.action = Action::Recover;
    }

    /// `EnFloormas_SetupFreeze`: 80 frames.
    fn setup_freeze(&mut self, play: &mut PlayState) {
        self.change(|a| &a.jump, 1.5, 0.0, Some(20.0), ANIMMODE_ONCE, -3.0);
        self.actor.speed_xz = 0.0;
        if self.actor.col_chk_info.damage_reaction == DMG_REACT_LIGHT {
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_GRAY, 255, COLORFILTER_BUFFLAG_OPA, 80);
        } else {
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 255, COLORFILTER_BUFFLAG_OPA, 80);
            // (The same sound big and small.)
            audio_play_actor_sfx2(play, NA_SE_EN_GOMA_JR_FREEZE);
        }
        self.action_timer = 80;
        self.action = Action::Freeze;
    }

    /// `EnFloormas_Die`: a big one splits (its child from it, its parent from the child, itself
    /// from the parent); a small one drops and shrinks away.
    fn die(&mut self, play: &mut PlayState) {
        if self.is_big() {
            self.actor.shape_rot.y = self.actor.yaw_towards_player.wrapping_add(i16::MIN);
            let mut from = (self.actor.shape_rot.y, self.actor.world_pos);
            for h in [self.actor.child, self.actor.parent].into_iter().flatten() {
                if let Some(s) = play.actors.downcast_mut::<EnFloormas>(h) {
                    s.setup_split(from);
                    // (The renderer: from where it was hidden.)
                    s.actor.teleported = true;
                    from = (s.actor.shape_rot.y, s.actor.world_pos);
                }
            }
            self.setup_split(from);
            audio_play_actor_sfx2(play, NA_SE_EN_FLOORMASTER_SPLIT);
        } else {
            let pos = self.actor.world_pos;
            crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_9);
            self.setup_small_shrink(play);
        }
    }

    /// `EnFloormas_BigDecideAction`.
    fn big_decide_action(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if self.actor.xz_dist_to_player < 400.0 && !self.is_facing_player(0x4000) {
                self.action_target = self.actor.yaw_towards_player;
                self.setup_turn();
            } else if self.actor.xz_dist_to_player < 280.0 && self.is_facing_player(0x2000) {
                self.setup_hover(play);
            } else {
                self.setup_stand();
            }
        }
    }

    /// `EnFloormas_Stand`.
    fn stand(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if self.is_big() {
                self.setup_big_walk(play);
            } else if KIND.get(self.actor.params) == MERGE_FOLLOWER {
                self.setup_small_decide_action();
            } else {
                self.setup_small_walk();
            }
        }
    }

    /// `EnFloormas_BigWalk`.
    fn big_walk(&mut self, play: &mut PlayState) {
        self.skel.update();
        let anim_past_frame = self.skel.on_frame(0.0);
        if anim_past_frame {
            decr(&mut self.action_timer);
        }
        if anim_past_frame || self.on_frames(&[12.0, 24.0, 36.0]) {
            audio_play_actor_sfx2(play, NA_SE_EN_FALL_WALK);
        }
        if self.actor.xz_dist_to_player < 320.0 && self.is_facing_player(0x4000) {
            self.setup_run();
        } else if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.action_target = self.actor.wall_yaw;
            self.setup_turn();
        } else if self.actor.xz_dist_to_player < 400.0 && !self.is_facing_player(0x4000) {
            self.action_target = self.actor.yaw_towards_player;
            self.setup_turn();
        } else if self.action_timer == 0 {
            self.setup_big_stop_walk();
        }
    }

    /// `EnFloormas_BigStopWalk`.
    fn big_stop_walk(&mut self) {
        if self.skel.update() {
            self.setup_big_decide_action();
        }
    }

    /// `EnFloormas_Run`.
    fn run(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.on_frames(&[0.0, 12.0, 24.0, 36.0]) {
            audio_play_actor_sfx2(play, NA_SE_EN_FALL_WALK);
        }
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 3, 0x71C);
        if self.actor.xz_dist_to_player < 280.0 && self.is_facing_player(0x2000) && self.actor.bg_check_flags & BGCHECKFLAG_WALL == 0 {
            self.setup_hover(play);
        } else if self.actor.xz_dist_to_player > 400.0 {
            self.setup_big_walk(play);
        }
    }

    /// `EnFloormas_Turn`: in the animation's frames 7 to 21, a step of `actionTarget` about its
    /// thumb (`scale.x × 2700` off at 0x4268).
    fn turn(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.setup_stand();
        }
        let speed = self.skel.play_speed;
        if (speed > 0.0 && self.skel.on_frame(21.0)) || (speed < 0.0 && self.skel.on_frame(6.0)) {
            audio_play_actor_sfx2(play, if self.is_big() { NA_SE_EN_FALL_WALK } else { NA_SE_EN_FLOORMASTER_SM_WALK });
        }
        if self.skel.cur_frame >= 7.0 && self.skel.cur_frame < 22.0 {
            let before = self.actor.shape_rot.y.wrapping_add(0x4268);
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(self.action_target);
            let after = self.actor.shape_rot.y.wrapping_add(0x4268);
            let r = self.actor.scale.x * 2700.0;
            self.actor.world_pos.x -= r * (sin_s(after) - sin_s(before));
            self.actor.world_pos.z -= r * (cos_s(after) - cos_s(before));
        }
    }

    /// `EnFloormas_Hover`: up 10 a frame, tipping forward.
    fn hover(&mut self) {
        if self.skel.update() {
            self.setup_charge();
        }
        self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_add(0x140);
        self.actor.world_pos.y += 10.0;
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 3, 2730);
        step_to_s(&mut self.z_offset, 1200, 100);
    }

    /// `EnFloormas_Slide`: a puff of dust off each side, and the sliding's sound.
    fn slide(&mut self, play: &mut PlayState) {
        let pos = Vec3::new(self.actor.world_pos.x, self.actor.floor_height, self.actor.world_pos.z);
        let yaw = self.actor.shape_rot.y;
        for side in [yaw.wrapping_add(0x6000), yaw.wrapping_sub(0x6000)] {
            let velocity = Vec3::new(sin_s(side) * 7.0, 2.0, cos_s(side) * 7.0);
            play.with_ss(|s| s.func_800286cc(pos, velocity, Vec3::ZERO, 450, 100));
        }
        self.actor.play_sfx_flagged(NA_SE_EN_FLOORMASTER_SLIDING - SFX_FLAG);
    }

    /// `EnFloormas_Charge`.
    fn charge(&mut self, play: &mut PlayState) {
        decr(&mut self.action_timer);
        let step = self.actor.speed_xz * self.actor.speed_xz * (1.0 / 3.0);
        step_to_f(&mut self.actor.speed_xz, 15.0, step);
        scaled_step_to_s(&mut self.actor.shape_rot.x, -0x1680, 0x140);
        let dist_from_ground = self.actor.world_pos.y - self.actor.floor_height;
        if dist_from_ground < 10.0 {
            self.actor.world_pos.y = self.actor.floor_height + 10.0;
            self.actor.gravity = 0.0;
            self.actor.velocity.y = 0.0;
        }
        if dist_from_ground < 12.0 {
            self.slide(play);
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 || self.action_timer == 0 {
            self.setup_land();
        }
    }

    /// `EnFloormas_Land`: soft again as it touches the ground (not the merge's leader), then its
    /// count, and up (the leader merging).
    fn land(&mut self, play: &mut PlayState) {
        let is_on_ground = self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0;
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            if KIND.get(self.actor.params) != MERGE_LEADER {
                self.make_vulnerable();
            }
            if self.actor.velocity.y < -4.0 {
                audio_play_actor_sfx2(play, if self.is_big() { NA_SE_EN_FALL_LAND } else { NA_SE_EN_FLOORMASTER_SM_LAND });
            }
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.actor.speed_xz = 0.0;
        }
        if is_on_ground {
            step_to_f(&mut self.actor.speed_xz, 0.0, 2.0);
        }
        if self.actor.speed_xz > 0.0 && self.actor.world_pos.y - self.actor.floor_height < 12.0 {
            self.slide(play);
        }
        if self.skel.update() {
            decr(&mut self.action_timer);
            if self.action_timer == 0 && is_on_ground {
                if self.skel.end_frame < 45.0 {
                    self.skel.end_frame = self.anims.as_ref().map(|a| a.jump.last_frame()).unwrap_or(45.0);
                } else if KIND.get(self.actor.params) == MERGE_LEADER {
                    self.setup_merge();
                } else {
                    self.setup_stand();
                    self.small_action_timer = 50;
                }
            }
        }
        scaled_step_to_s(&mut self.actor.shape_rot.x, 0, 0x140);
        step_to_s(&mut self.z_offset, -1600, 100);
    }

    /// `EnFloormas_Split`: landed, 50 frames before it goes at Link.
    fn split(&mut self, play: &mut PlayState) {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            if self.skel.update() {
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                self.small_action_timer = 50;
                self.setup_stand();
            }
            step_to_f(&mut self.actor.speed_xz, 0.0, 1.0);
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_FLOORMASTER_SM_LAND);
        }
    }

    /// `EnFloormas_SmallWalk`: away from Link within 120.
    fn small_walk(&mut self, play: &mut PlayState) {
        self.skel.update();
        decr(&mut self.small_action_timer);
        if self.on_frames(&[0.0, 18.0]) {
            audio_play_actor_sfx2(play, NA_SE_EN_FLOORMASTER_SM_WALK);
        }
        if self.small_action_timer == 0 {
            self.setup_small_decide_action();
        } else if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.action_target = self.actor.wall_yaw;
            self.setup_turn();
        } else if self.actor.xz_dist_to_player < 120.0 {
            scaled_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player.wrapping_add(i16::MIN), 0x38E);
        }
    }

    /// `EnFloormas_SmallDecideAction`: at the merge's leader, or at Link.
    fn small_decide_action(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.on_frames(&[0.0, 18.0]) {
            audio_play_actor_sfx2(play, NA_SE_EN_FLOORMASTER_SM_WALK);
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.action_target = self.actor.wall_yaw;
            self.setup_turn();
            return;
        }
        if KIND.get(self.actor.params) == MERGE_FOLLOWER {
            let Some(leader) = self.leader(play) else {
                self.actor.params = SPAWN_SMALL;
                return;
            };
            scaled_step_to_s(&mut self.actor.shape_rot.y, vec3f_yaw(self.actor.world_pos, leader), 0x38E);
            let d = leader - self.actor.world_pos;
            if (d.x * d.x + d.z * d.z).sqrt() < 80.0 {
                self.setup_jump_at(Action::SmallFollowerJumpAtLeader);
            }
        } else {
            approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 3, 0x71C);
            if self.actor.xz_dist_to_player < 80.0 {
                self.setup_jump_at(Action::JumpAtLink);
            }
        }
    }

    /// `EnFloormas_SmallShrink`.
    fn small_shrink(&mut self, play: &mut PlayState) {
        if step_to_f(&mut self.actor.scale.x, 0.0, 0.0015) {
            self.setup_small_wait(play);
        }
        self.actor.scale.z = self.actor.scale.x;
        self.actor.scale.y = self.actor.scale.x;
    }

    /// `EnFloormas_JumpAtLink`: off the ground on the jump's frame 20; coming down on Link, it
    /// clings.
    fn jump_at_link(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.cur_frame < 20.0 {
            approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 2, 0xE38);
        } else if self.skel.on_frame(20.0) {
            self.actor.speed_xz = 5.0;
            self.actor.velocity.y = 7.0;
        } else if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            self.action_timer = 0x32;
            self.actor.speed_xz = 0.0;
            audio_play_actor_sfx2(play, NA_SE_EN_FLOORMASTER_SM_LAND);
            self.setup_land();
        } else if self.actor.y_dist_to_player < -10.0 && self.collider.base.oc_flags1 & OC1_HIT != 0 && play.player.is_some() && self.collider.base.oc == play.player {
            // (play->grabPlayer's answer isn't looked at: held or not, it clings, and lets go the
            // next frame if he isn't.)
            play_grab_player(play);
            self.setup_grab_link(play);
        }
    }

    /// `EnFloormas_GrabLink`.
    fn grab_link(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if self.skel.play_speed > 0.0 {
                self.skel.play_speed = -1.0;
                self.skel.end_frame = 36.0;
                self.skel.start_frame = 45.0;
            } else {
                self.skel.play_speed = 1.0;
                self.skel.end_frame = 45.0;
                self.skel.start_frame = 36.0;
            }
        }
        let adult = play.save.adult;
        self.hold_on(play, adult, if adult { -30.0 } else { -10.0 });
        let held = play.player.and_then(|h| play.actors.downcast::<Player>(h)).is_some_and(|p| p.state2 & STATE2_7 != 0 && p.invincibility_timer >= 0);
        if !held {
            let (parent, child) = (self.actor.parent, self.actor.child);
            let done = |h| matches!(Self::action_of(play, h), None | Some(Action::GrabLink | Action::SmallWait));
            if done(parent) && done(child) {
                for h in [parent, child].into_iter().flatten() {
                    if let Some(a) = play.actors.actor_mut(h) {
                        a.params = MERGE_FOLLOWER;
                    }
                }
                self.actor.params = MERGE_LEADER;
            }
            self.actor.shape_rot.x = 0;
            self.actor.velocity.y = 6.0;
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            self.actor.speed_xz = -3.0;
            self.setup_land();
        } else if self.action_target % 20 == 0 {
            if let Some(h) = play.player {
                player_play_sfx(play, h, if adult { NA_SE_VO_LI_DAMAGE_S } else { NA_SE_VO_LI_DAMAGE_S_KID });
            }
            play_damage_player(play, -8);
        }
        audio_play_actor_sfx2(play, NA_SE_EN_FLOORMASTER_SM_STICK - SFX_FLAG);
    }

    /// `EnFloormas_SmallFollowerJumpAtLeader`: into the leader, 10 above it.
    fn small_follower_jump_at_leader(&mut self, play: &mut PlayState) {
        self.skel.update();
        let Some(leader) = self.leader(play) else {
            if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
                self.actor.params = SPAWN_SMALL;
                self.setup_land();
            }
            return;
        };
        let near = |this: &Self, d: f32| (this.actor.world_pos.x - leader.x).abs() < d && (this.actor.world_pos.z - leader.z).abs() < d;
        if self.skel.on_frame(20.0) {
            self.actor.speed_xz = 5.0;
            self.actor.velocity.y = 7.0;
        } else if self.skel.cur_frame < 20.0 {
            approach_s(&mut self.actor.shape_rot.y, vec3f_yaw(self.actor.world_pos, leader), 2, 0xE38);
        } else if leader.y - self.actor.world_pos.y < -10.0 && near(self, 10.0) {
            self.setup_small_wait(play);
            self.collider.base.oc_flags1 |= OC1_ON;
        } else if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            self.actor.speed_xz = 0.0;
            audio_play_actor_sfx2(play, NA_SE_EN_FLOORMASTER_SM_LAND);
            self.setup_land();
        }
        if near(self, 5.0) {
            step_to_f(&mut self.actor.speed_xz, 0.0, 2.0);
        }
    }

    /// `EnFloormas_Merge`: see the module's docs.
    fn merge(&mut self, play: &mut PlayState) {
        decr(&mut self.small_action_timer);
        let mut merge_cnt = 0;
        for h in [self.actor.parent, self.actor.child].into_iter().flatten() {
            let Some(action) = Self::action_of(play, Some(h)) else { continue };
            if self.small_action_timer == 0 {
                // EnFloormas_SetupSmallShrink on the other (its flame's effects need play).
                if action != Action::SmallWait
                    && let Some(mut other) = play.actors.take(h)
                {
                    if let Some(o) = other.as_any_mut().downcast_mut::<EnFloormas>() {
                        o.setup_small_shrink(play);
                    }
                    play.actors.put_back(h, other);
                }
            } else if action != Action::SmallWait && action != Action::SmallShrink {
                merge_cnt += 1;
            }
        }
        let prev_scale = self.actor.scale.x;
        if merge_cnt == 1 {
            step_to_f(&mut self.actor.scale.x, 0.007, 0.0005);
        } else if merge_cnt == 0 {
            step_to_f(&mut self.actor.scale.x, 0.01, 0.0005);
        }
        let cur_scale = self.actor.scale.x;
        self.actor.scale = Vec3::splat(cur_scale);
        if (prev_scale == 0.007 || prev_scale == 0.004) && prev_scale != cur_scale {
            audio_play_actor_sfx2(play, NA_SE_EN_FLOORMASTER_EXPAND);
        }
        self.collider.dim.radius = f2s((CYLINDER_INIT.dim.radius as f32 * 100.0) * cur_scale);
        self.collider.dim.height = f2s((CYLINDER_INIT.dim.height as f32 * 100.0) * cur_scale);
        if self.skel.update() {
            if self.actor.scale.x >= 0.01 {
                self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                self.make_vulnerable();
                self.actor.params = 0;
                self.collider.info.ac_elem_flags |= ACELEM_HOOKABLE;
                self.actor.col_chk_info.health = HEALTH;
                self.setup_stand();
            } else if self.action_timer == 0 {
                self.play_once(|a| &a.tap_finger, 0.0);
                self.action_timer = 1;
            } else {
                self.play_once(|a| &a.wait, 0.0);
                self.action_timer = 0;
            }
        }
        self.actor.play_sfx_flagged(NA_SE_EN_FLOORMASTER_RESTORE - SFX_FLAG);
    }

    /// `EnFloormas_TakeDamage`.
    fn take_damage(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if self.actor.col_chk_info.health == 0 {
                self.die(play);
            } else {
                self.setup_recover();
            }
        }
        if self.skel.on_frame(13.0) {
            // (The same sound big and small.)
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
        }
        step_to_f(&mut self.actor.speed_xz, 0.0, 0.2);
    }

    /// `EnFloormas_Recover`.
    fn recover(&mut self) {
        if self.skel.update() {
            self.setup_stand();
        }
    }

    /// `EnFloormas_Freeze`.
    fn freeze(&mut self, play: &mut PlayState) {
        self.skel.update();
        decr(&mut self.action_timer);
        if self.action_timer == 0 {
            if self.actor.col_chk_info.health == 0 {
                self.die(play);
                return;
            }
            self.setup_stand();
        }
    }

    /// `EnFloormas_ColliderCheck`: a hit, nothing while it's hard.
    fn collider_check(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        let elem = self.collider.info;
        self.actor.set_drop_flag(&elem, true);
        let c = &self.actor.col_chk_info;
        if (c.damage_reaction == DMG_REACT_NONE && c.damage == 0) || self.is_hard() {
            return;
        }
        let is_small = self.actor.scale.x < 0.01;
        if is_small && self.ac_hit_dmg_flags() & DMG_HOOKSHOT != 0 {
            self.actor.col_chk_info.damage = 2;
            self.actor.col_chk_info.damage_reaction = DMG_REACT_NONE;
        }
        if self.actor.apply_damage() == 0 {
            audio_play_actor_sfx2(play, if is_small { NA_SE_EN_FLOORMASTER_SM_DEAD } else { NA_SE_EN_FALL_DEAD });
            enemy_start_finishing_blow(play, &self.actor);
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        } else if self.actor.col_chk_info.damage != 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_FALL_DAMAGE);
        }
        let reaction = self.actor.col_chk_info.damage_reaction;
        if reaction == DMG_REACT_LIGHT || reaction == DMG_REACT_STUN {
            if self.action != Action::Freeze {
                self.setup_freeze(play);
            }
        } else {
            if reaction == DMG_REACT_FIRE
                && let Some(me) = play.cur_actor
            {
                let r = self.actor.shape_rot;
                let pos = self.actor.world_pos;
                let size = f2s(self.actor.scale.x * 4000.0);
                let a = oot_game::effect::SsActor { handle: me, world_pos: pos, shape_rot: [r.x, r.y, r.z] };
                play.with_ss(|s| s.fcircle_spawn(a, pos, size, size));
            }
            self.setup_take_damage(play);
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::BigDecideAction => self.big_decide_action(play),
            Action::Stand => self.stand(play),
            Action::BigWalk => self.big_walk(play),
            Action::BigStopWalk => self.big_stop_walk(),
            Action::Run => self.run(play),
            Action::Turn => self.turn(play),
            Action::Hover => self.hover(),
            Action::Charge => self.charge(play),
            Action::Land => self.land(play),
            Action::Split => self.split(play),
            Action::SmallWalk => self.small_walk(play),
            Action::SmallDecideAction => self.small_decide_action(play),
            Action::SmallShrink => self.small_shrink(play),
            Action::JumpAtLink => self.jump_at_link(play),
            Action::GrabLink => self.grab_link(play),
            Action::SmallFollowerJumpAtLeader => self.small_follower_jump_at_leader(play),
            Action::Merge => self.merge(play),
            Action::SmallWait => {}
            Action::TakeDamage => self.take_damage(play),
            Action::Recover => self.recover(),
            Action::Freeze => self.freeze(play),
        }
    }

    /// Hidden by `Actor_DrawAll` for want of the Lens of Truth: `ACTOR_FLAG_REACT_TO_LENS` in a
    /// room whose lens actors show only through it (`LENS_MODE_SHOW_ACTORS`), or out of its room.
    pub fn lens_hidden(&self, play: &PlayState) -> bool {
        self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0 && !play.actors.lens_active && (play.room_ctx.cur.lens_mode == 0 || self.actor.room != play.room_ctx.cur.num)
    }
}

/// `func_80026230(play, &sMergeColor, actionTarget % 0x28, 0x28)` (and `func_80026690`, the XLU
/// list's): green fog (`sMergeColor`: 0, 255, 0, 0) from 0 to `|cos| × 3000 + 1500`, half a turn in
/// 40 frames.
pub fn merge_fog(action_target: i16) -> eng_gfx::FogOverride {
    let cos = cos_s(((0x8000 / 0x28) * (action_target % 0x28) as i32) as i16);
    oot_game::gbi::sp_fog_position([0, 255, 0, 0], 0, (cos.abs() * 3000.0) as i16 as i32 + 1500)
}

impl ActorImpl for EnFloormas {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnFloormas_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.action == Action::SmallWait {
            return;
        }
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            self.actor.speed_xz *= -0.5;
            // CLAMP_MAX(speed, -5).
            if self.actor.speed_xz > -5.0 {
                self.actor.speed_xz = -5.0;
            }
            self.actor.velocity.y = 5.0;
            self.setup_land();
        }
        self.collider_check(play);
        self.run_action(play);
        if self.action != Action::TakeDamage {
            self.actor.world_rot.y = self.actor.shape_rot.y;
        }
        if self.action != Action::GrabLink {
            // Actor_MoveXZGravity.
            self.actor.move_forward();
        }
        let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
        self.actor.update_bg_check_info(&play.col, 20.0, self.actor.scale.x * 3000.0, 0.0, flags);
        self.collider.update(&self.actor);
        if self.action == Action::Charge {
            self.actor.flags |= ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        if self.action != Action::GrabLink {
            if self.action != Action::Split && self.action != Action::TakeDamage && self.actor.freeze_timer == 0 {
                play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            }
            if self.action != Action::SmallFollowerJumpAtLeader || self.skel.cur_frame < 20.0 {
                play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
            }
        }
        self.actor.set_focus(self.actor.scale.x * 2500.0);
        if self.is_hard() {
            decr(&mut self.action_target);
            if self.action_target == 0 {
                self.action_target = 0x28;
            }
        }
    }

    fn has_draw(&self) -> bool {
        self.drawn
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.values = vec![self.z_offset as f32];
        rs.switches = vec![self.is_hard() as u32, self.action_target as u16 as u32];
        rs
    }

    /// `EnFloormas_Draw`, or `EnFloormas_DrawHighlighted` for the invisible one (the XLU list, by
    /// the lens only): the hand, green while it's hard.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        let ([z_offset], [hard, action_target]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        if self.lens_hidden(play) {
            return;
        }
        let mut cmds = draw_hand(skeleton, &joints.rot, *z_offset, actor_draw_matrix(rs));
        if *hard != 0 {
            for c in &mut cmds {
                c.params.fog = Some(merge_fog(*action_target as u16 as i16));
            }
        }
        if self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0 {
            out.xlu.extend(cmds);
        } else {
            out.opa.extend(cmds);
        }
    }

    /// `EnFloormas_Destroy`: its collider (nothing to free here).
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
