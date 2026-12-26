//! `En_Reeba` (`ovl_En_Reeba/z_en_reeba.c`): the Leever, which comes up out of the desert's sand
//! round Link and spins at him (GAME-18).
//!
//! `En_Encount1` spawns them on sand (floor types 4 and 7; elsewhere one's killed at its init): a
//! small one's scale 0.04, 4 health, 8 damage; the big one (after ten small ones killed) half as
//! large again, 20 health, 16 damage and a knock down, an enemy (`ACTORCAT_ENEMY`; the small
//! ones stay `ACTORCAT_MISC`).
//!
//! - **Surfacing** (`EnReeba_Surface`): under the sand for up to 20 frames (2 fewer for each unit
//!   of Link's speed), then up faster and faster; at the top aimed by its place in the spawner's
//!   round (`aimType`: at Link, or ahead of him by his speed).
//! - **A small one** (`EnReeba_Move`): straight on at 6 to 10, till it's off the sand, 130 frames
//!   are up, Link's within 30 or beyond 400, it's at a wall, or it has hit him: then it sinks
//!   (`EnReeba_Sink`).
//! - **The big one** (`EnReeba_MoveBig`): turning after Link, away for 30 frames once within 70.
//! - **Off the shield** (`EnReeba_Recoiled`): back the other way for 14 frames.
//! - **Hit** (`EnReeba_CheckDamage`): the boomerang and the hookshot stun it if it has the health
//!   to live through them; the ice arrow freezes it (`EnReeba_Stunned`, then `_StunRecover`, or
//!   `_StunDie`); the rest knock it back (`EnReeba_Damaged`) or kill it (`EnReeba_Die`: shrinking,
//!   a burst of flame, a drop from table 14, or 12 for the big one, its spawner's `killCount` up).
//!
//! The whole overlay is ported but for `unkDamageField` (written, never read) and the debug arrow
//! (`BREG(0)`).
//!
//! Params: `params` whole (`LeeverType`: 0 small, anything else big; `En_Encount1` spawns 0 and 1;
//! never placed).
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, approach_zero_f};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_MISC, ActorImpl, ActorProfile, actor_spawn_floor_dust_ring, audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::*;
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIMMODE_LOOP, Anim, SkelAnimeStd};
use oot_game::surface::SurfaceType;

use crate::en_encount1::EnEncount1;

/// `ACTOR_EN_REEBA` (`actor_table.h`: 0x001C).
pub const ACTOR_EN_REEBA: i16 = 0x001C;
pub const OBJECT: &str = "object_reeba";
const SKEL: &str = "object_reeba_Skel_001EE8";
const ANIM: &str = "object_reeba_Anim_0001E4";

/// `En_Reeba_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_REEBA,
    name: "En_Reeba",
    category: ACTORCAT_MISC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_LOCK_ON_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `LeeverType` (`z_en_reeba.h`).
pub const LEEVER_TYPE_SMALL: i16 = 0;
pub const LEEVER_TYPE_BIG: i16 = 1;

/// `this->actor.params`: `type`.
pub const TYPE: Field = Field::whole("type", Kind::Named(&[(0, "LEEVER_TYPE_SMALL"), (1, "LEEVER_TYPE_BIG")]), "small, or (anything but 0) big");

/// En_Reeba's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0647).cond("C-Up while it's targeted").note("Navi: a Leever: let it go by"),
    ],
};

/// `NAVI_ENEMY_LEEVER` (`actor.h`: 0x47); `ATTENTION_RANGE_3`.
const NAVI_ENEMY_LEEVER: u8 = 0x47;
const ATTENTION_RANGE_3: u8 = 3;
/// `COLLECTIBLE_DROP_TABLE_14`, `_12` (`z_en_item00.h`), as `COLLECTIBLE_DROP_RANDOM_PARAMS`.
const DROP_TABLE_14: i16 = 14 << 4;
const DROP_TABLE_12: i16 = 12 << 4;

/// `LeeverDamageReaction`.
pub const LEEVER_DMG_REACT_NONE: u8 = 0;
pub const LEEVER_DMG_REACT_UNK: u8 = 1;
pub const LEEVER_DMG_REACT_ICE: u8 = 3;
pub const LEEVER_DMG_REACT_UNUSED: u8 = 11;
pub const LEEVER_DMG_REACT_BOOMERANG: u8 = 12;
pub const LEEVER_DMG_REACT_HOOKSHOT: u8 = 13;
pub const LEEVER_DMG_REACT_OTHER: u8 = 14;

/// `LEEVER_STUN_*`.
pub const LEEVER_STUN_NONE: i16 = 0;
pub const LEEVER_STUN_ICE: i16 = 2;
pub const LEEVER_STUN_OTHER: i16 = 4;

/// `sDamageTable`.
static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, LEEVER_DMG_REACT_NONE),      // Deku nut
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Deku stick
        dmg_entry(1, LEEVER_DMG_REACT_OTHER),     // Slingshot
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Explosive
        dmg_entry(1, LEEVER_DMG_REACT_BOOMERANG), // Boomerang
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Normal arrow
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Hammer swing
        dmg_entry(2, LEEVER_DMG_REACT_HOOKSHOT),  // Hookshot
        dmg_entry(1, LEEVER_DMG_REACT_OTHER),     // Kokiri sword
        dmg_entry(4, LEEVER_DMG_REACT_OTHER),     // Master sword
        dmg_entry(6, LEEVER_DMG_REACT_OTHER),     // Giant's Knife
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Fire arrow
        dmg_entry(4, LEEVER_DMG_REACT_ICE),       // Ice arrow
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Light arrow
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Unk arrow 1
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Unk arrow 2
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Unk arrow 3
        dmg_entry(0, LEEVER_DMG_REACT_NONE),      // Fire magic
        dmg_entry(4, LEEVER_DMG_REACT_ICE),       // Ice magic
        dmg_entry(0, LEEVER_DMG_REACT_NONE),      // Light magic
        dmg_entry(0, LEEVER_DMG_REACT_NONE),      // Shield
        dmg_entry(0, LEEVER_DMG_REACT_NONE),      // Mirror Ray
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Kokiri spin
        dmg_entry(8, LEEVER_DMG_REACT_OTHER),     // Giant spin
        dmg_entry(4, LEEVER_DMG_REACT_OTHER),     // Master spin
        dmg_entry(2, LEEVER_DMG_REACT_OTHER),     // Kokiri jump
        dmg_entry(8, LEEVER_DMG_REACT_OTHER),     // Giant jump
        dmg_entry(4, LEEVER_DMG_REACT_OTHER),     // Master jump
        dmg_entry(0, LEEVER_DMG_REACT_UNK),       // Unknown 1
        dmg_entry(0, LEEVER_DMG_REACT_NONE),      // Unblockable
        dmg_entry(0, LEEVER_DMG_REACT_NONE),      // Hammer jump
        dmg_entry(0, LEEVER_DMG_REACT_NONE),      // Unknown 2
    ],
};

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_HIT5,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_ALL,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_8, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON | ACELEM_HOOKABLE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 40, y_shift: 0, pos: [0, 0, 0] },
};

const BAKE: &str = "En_Reeba/skeleton";
/// The primitive colour its lists multiply their textures by.
const SEG_COLOR: u8 = 0x0B;

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        // gDPSetPrimColor(0, 1, ..): no list reads its LOD fraction.
        segments: vec![(SEG_COLOR, BakeSegment::DynamicColor { env: false, prim: true })],
        prelude: vec![SEG_COLOR],
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
    }]
}

/// `actionfunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    SetupSurface,
    Surface,
    Move,
    SetupMoveBig,
    MoveBig,
    Recoiled,
    SetupSink,
    Sink,
    SetupDamaged,
    Damaged,
    SetupStunned,
    Stunned,
    StunDie,
    SetupDie,
    Die,
    StunRecover,
}

pub struct EnReeba {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anim: Option<Anim>,
    pub action: Action,
    pub big_leever_timer: i16,
    pub move_timer: i16,
    pub sfx_timer: i16,
    pub damaged_timer: i16,
    pub wait_timer: i16,
    pub ty: i16,
    pub stun_type: i16,
    /// Its place in its spawner's round (`En_Encount1` sets it).
    pub aim_type: i16,
    pub y_offset_target: f32,
    pub y_offset_step: f32,
    pub scale: f32,
    pub collider: ColliderCylinder,
}

/// `UPDBGCHECKINFO_FLAG_0 | _2 | _3 | _4`.
const BG_CHECK: u32 = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;

impl EnReeba {
    /// `EnReeba_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.navi_enemy_id = NAVI_ENEMY_LEEVER;
        actor.target_mode = ATTENTION_RANGE_3;
        actor.gravity = -3.5;
        actor.focus_pos = actor.world_pos;
        let assets = play.assets.clone();
        let skeleton = assets.as_ref().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Reeba: {e:#}")).ok());
        let anim = assets.as_ref().and_then(|a| a.animation(OBJECT, ANIM).map_err(|e| log::error!("En_Reeba: {e:#}")).ok());
        let skel = SkelAnimeStd::init_flex(17, anim.clone());
        actor.col_chk_info.mass = MASS_HEAVY;
        actor.col_chk_info.health = 4;
        let mut collider = ColliderCylinder::new(&CYLINDER_INIT);
        let ty = TYPE.get(actor.params);
        let mut scale = 0.04;
        if ty != LEEVER_TYPE_SMALL {
            scale *= 1.5;
            collider.dim.radius = 35;
            collider.dim.height = 45;
            log::debug!("Reeba boss appears {scale}");
            actor.col_chk_info.health = 20;
            collider.info.at_dmg_info.hit_special_effect = HIT_SPECIAL_EFFECT_KNOCKBACK;
            collider.info.at_dmg_info.damage = 16;
            // Actor_ChangeCategory.
            actor.category = ACTORCAT_ENEMY;
        }
        let y_offset_target = scale * -27500.0;
        actor.shape_init(y_offset_target, oot_game::shadow::ShadowDraw::Circle, 0.0);
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.update_bg_check_info(&play.col, 35.0, 60.0, 60.0, BG_CHECK);
        let mut this = EnReeba {
            actor,
            skel,
            skeleton,
            anim,
            action: Action::SetupSurface,
            big_leever_timer: 0,
            move_timer: 0,
            sfx_timer: 0,
            damaged_timer: 0,
            wait_timer: 0,
            ty,
            stun_type: LEEVER_STUN_NONE,
            aim_type: 0,
            y_offset_target,
            y_offset_step: 0.0,
            scale,
            collider,
        };
        if !this.on_sand(play) {
            this.actor.kill();
        }
        Box::new(this)
    }

    /// `SurfaceType_GetFloorType` of its floor: `FLOOR_TYPE_4` or `FLOOR_TYPE_7`.
    fn on_sand(&self, play: &PlayState) -> bool {
        matches!(self.actor.floor_poly.map(|p| play.col.floor_type(p)).unwrap_or(0), 4 | 7)
    }

    fn big(&self) -> bool {
        self.ty != LEEVER_TYPE_SMALL
    }

    /// `GET_PLAYER(play)`: its `speedXZ` and its `shape.rot.y`.
    fn player(play: &PlayState) -> (f32, i16) {
        play.player.and_then(|h| play.actors.get(h)).map(|p| (p.as_player().map(|l| l.speed_xz()).unwrap_or(0.0), p.base().shape_rot.y)).unwrap_or((0.0, 0))
    }

    /// The dust round it every fourth frame as it comes up and goes down.
    fn dust(&self, play: &mut PlayState) {
        if play.gameplay_frames.is_multiple_of(4) {
            actor_spawn_floor_dust_ring(play, &self.actor, self.actor.world_pos, self.actor.shape_shadow_scale, 1, 8.0, 500, 10, true);
        }
    }

    /// `EnReeba_SetupSurface`.
    fn setup_surface(&mut self, play: &mut PlayState) {
        if let Some(a) = self.anim.clone() {
            let frames = a.last_frame();
            self.skel.change(a, 2.0, 0.0, frames, ANIMMODE_LOOP, -10.0);
        }
        let abs_player_speed_xz = Self::player(play).0.abs() as i16;
        self.wait_timer = 20 - abs_player_speed_xz * 2;
        if self.wait_timer < 0 {
            self.wait_timer = 2;
        }
        if self.wait_timer > 20 {
            self.wait_timer = 20;
        }
        self.actor.flags &= !ACTOR_FLAG_LOCK_ON_DISABLED;
        self.actor.world_pos.y = self.actor.floor_height;
        audio_play_actor_sfx2(play, if self.big() { NA_SE_EN_RIVA_BIG_APPEAR } else { NA_SE_EN_RIVA_APPEAR });
        self.action = Action::Surface;
    }

    /// `EnReeba_Surface`.
    fn surface(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.dust(play);
        if self.wait_timer != 0 {
            return;
        }
        approach_f(&mut self.actor.shape_shadow_scale, 12.0, 1.0, 1.0);
        if self.actor.shape_y_offset < 0.0 {
            approach_zero_f(&mut self.actor.shape_y_offset, 1.0, self.y_offset_step);
            approach_f(&mut self.y_offset_step, 300.0, 1.0, 5.0);
            return;
        }
        self.y_offset_step = 0.0;
        self.actor.shape_y_offset = 0.0;
        let (player_speed_xz, player_yaw) = Self::player(play);
        let yaw = self.actor.yaw_towards_player;
        match self.aim_type {
            0 => self.actor.world_rot.y = yaw,
            1 => self.actor.world_rot.y = (yaw as f32 + (800.0 * player_speed_xz)) as i32 as i16,
            // The difference of two s16s in an int: not wrapped.
            2 | 3 => self.actor.world_rot.y = (yaw as f32 + (player_yaw as i32 - yaw as i32) as f32 * (player_speed_xz * 0.15)) as i32 as i16,
            4 => self.actor.world_rot.y = (yaw as f32 - (800.0 * player_speed_xz)) as i32 as i16,
            _ => {}
        }
        if self.big() {
            self.action = Action::SetupMoveBig;
        } else {
            self.move_timer = 130;
            self.actor.speed_xz = play.rand.zero_float(4.0) + 6.0;
            self.action = Action::Move;
        }
    }

    /// `EnReeba_Move`.
    fn move_small(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.actor.shape_shadow_scale < 12.0 {
            approach_f(&mut self.actor.shape_shadow_scale, 12.0, 3.0, 1.0);
        }
        if !self.on_sand(play) {
            self.actor.speed_xz = 0.0;
            self.action = Action::SetupSink;
        } else if self.move_timer == 0 || self.actor.xz_dist_to_player < 30.0 || self.actor.xz_dist_to_player > 400.0 || self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.action = Action::SetupSink;
        } else if self.sfx_timer == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIVA_MOVE);
            self.sfx_timer = 10;
        }
    }

    /// `EnReeba_SetupMoveBig`.
    fn setup_move_big(&mut self) {
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE;
        self.action = Action::MoveBig;
    }

    /// `EnReeba_MoveBig`.
    fn move_big(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.actor.shape_shadow_scale < 12.0 {
            approach_f(&mut self.actor.shape_shadow_scale, 12.0, 3.0, 1.0);
        }
        if !self.on_sand(play) || self.actor.xz_dist_to_player > 400.0 || self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.action = Action::SetupSink;
            return;
        }
        if self.actor.xz_dist_to_player < 70.0 && self.big_leever_timer == 0 {
            self.big_leever_timer = 30;
        }
        let accel = (self.actor.xz_dist_to_player - 20.0) / ((play.rand.zero_one() * 50.0) + 150.0);
        self.actor.speed_xz += accel * 1.8;
        if self.actor.speed_xz >= 3.0 {
            self.actor.speed_xz = 3.0;
        }
        if self.actor.speed_xz < -3.0 {
            self.actor.speed_xz = -3.0;
        }
        let yaw = self.actor.yaw_towards_player;
        let yaw_diff = (if self.big_leever_timer == 0 { yaw } else { yaw.wrapping_neg() }).wrapping_sub(self.actor.world_rot.y);
        let step = if yaw_diff > 0 { (yaw_diff as f32 / 31.0) + 10.0 } else { (yaw_diff as f32 / 31.0) - 10.0 } as i16;
        self.actor.world_rot.y = (self.actor.world_rot.y as f32 + step as f32 * 2.0) as i32 as i16;
        if self.sfx_timer == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_RIVA_MOVE);
            self.sfx_timer = 20;
        }
    }

    /// Back to it: the big one after Link again, a small one down.
    fn resume(&mut self) {
        self.action = if self.big() { Action::SetupMoveBig } else { Action::SetupSink };
    }

    /// `EnReeba_Recoiled`.
    fn recoiled(&mut self) {
        approach_zero_f(&mut self.actor.speed_xz, 1.0, 0.3);
        if self.move_timer == 0 {
            self.resume();
        }
    }

    /// `EnReeba_SetupSink`.
    fn setup_sink(&mut self, play: &mut PlayState) {
        self.stun_type = LEEVER_STUN_NONE;
        audio_play_actor_sfx2(play, NA_SE_EN_AKINDONUTS_HIDE);
        self.actor.flags |= ACTOR_FLAG_LOCK_ON_DISABLED;
        self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE);
        self.action = Action::Sink;
    }

    /// `EnReeba_Sink`.
    fn sink(&mut self, play: &mut PlayState) {
        approach_zero_f(&mut self.actor.shape_shadow_scale, 1.0, 0.3);
        approach_zero_f(&mut self.actor.speed_xz, 0.1, 0.3);
        self.skel.update();
        if self.y_offset_target + 10.0 <= self.actor.shape_y_offset {
            self.dust(play);
            approach_f(&mut self.actor.shape_y_offset, self.y_offset_target, 1.0, self.y_offset_step);
            approach_f(&mut self.y_offset_step, 300.0, 1.0, 5.0);
        } else {
            self.actor.kill();
        }
    }

    /// `EnReeba_SetupDamaged`.
    fn setup_damaged(&mut self) {
        self.damaged_timer = 14;
        self.actor.speed_xz = -8.0;
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
        self.action = Action::Damaged;
    }

    /// Knocked back: a unit slower a frame.
    fn slow_down(&mut self) {
        if self.actor.speed_xz < 0.0 {
            self.actor.speed_xz += 1.0;
        }
    }

    /// `EnReeba_Damaged`.
    fn damaged(&mut self) {
        self.skel.update();
        self.slow_down();
        if self.damaged_timer == 0 {
            if self.big() {
                self.big_leever_timer = 30;
            }
            self.resume();
        }
    }

    /// `EnReeba_SetupStunned`.
    fn setup_stunned(&mut self) {
        self.wait_timer = 14;
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        self.actor.speed_xz = -8.0;
        self.actor.flags |= ACTOR_FLAG_LOCK_ON_DISABLED;
        self.actor.flags &= !(ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE);
        self.action = Action::Stunned;
    }

    /// `EffectSsEnIce_SpawnFlyingVec3f`: a chunk of ice off it.
    fn ice(&self, play: &mut PlayState) {
        let mut pos = self.actor.world_pos;
        pos.x += play.rand.centered_float(20.0);
        pos.y += play.rand.centered_float(20.0);
        pos.z += play.rand.centered_float(20.0);
        let scale = if self.big() { 6.0 } else { 3.0 };
        let r = self.actor.shape_rot;
        let me = play.cur_actor.map(|h| oot_game::effect::SsActor { handle: h, world_pos: self.actor.world_pos, shape_rot: [r.x, r.y, r.z] });
        play.effect_ss_en_ice_spawn_flying_vec3f(me, pos, [150, 150, 150, 250], [235, 245, 255], scale);
    }

    /// `EnReeba_Stunned`.
    fn stunned(&mut self, play: &mut PlayState) {
        if self.wait_timer != 0 {
            self.slow_down();
            return;
        }
        self.actor.speed_xz = 0.0;
        if self.stun_type == LEEVER_STUN_OTHER || self.actor.col_chk_info.health != 0 {
            if self.stun_type == LEEVER_STUN_ICE {
                self.ice(play);
            }
            self.wait_timer = 66;
            self.action = Action::StunRecover;
            return;
        }
        self.wait_timer = 30;
        self.action = Action::StunDie;
    }

    /// `EnReeba_StunDie`.
    fn stun_die(&mut self, play: &mut PlayState) {
        if self.wait_timer != 0 {
            if self.stun_type == LEEVER_STUN_ICE && self.wait_timer & 0xF == 0 {
                self.ice(play);
            }
        } else {
            audio_play_actor_sfx2(play, NA_SE_EN_RIVA_DEAD);
            enemy_start_finishing_blow(play, &self.actor);
            self.action = Action::Die;
        }
    }

    /// `EnReeba_SetupDie`.
    fn setup_die(&mut self) {
        self.actor.speed_xz = -8.0;
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
        self.wait_timer = 14;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::Die;
    }

    /// `EnReeba_Die`.
    fn die(&mut self, play: &mut PlayState) {
        if self.wait_timer != 0 {
            self.slow_down();
            return;
        }
        self.actor.speed_xz = 0.0;
        approach_zero_f(&mut self.scale, 0.1, 0.01);
        if self.scale >= 0.01 {
            return;
        }
        let pos = self.actor.world_pos;
        play.with_ss(|s| s.dead_db_spawn(pos, Vec3::new(0.0, 4.0, 0.0), Vec3::ZERO, 120, 0, [255, 255, 255, 255], [255, 0, 0], 1, 9, 1));
        let table = if self.big() { DROP_TABLE_12 } else { DROP_TABLE_14 };
        crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, table);
        // @bug (game): one without a parent is never killed, and drops something every frame (none
        // is placed; En_Encount1's all have one).
        let Some(parent) = self.actor.parent else { return };
        let small = !self.big();
        if let Some(spawner) = play.actors.downcast_mut::<EnEncount1>(parent)
            && !spawner.actor.killed
            && small
        {
            if spawner.kill_count < 10 {
                spawner.kill_count += 1;
            }
            log::debug!("How many are DEAD? {}", spawner.kill_count);
        }
        self.actor.kill();
    }

    /// `EnReeba_StunRecover`.
    fn stun_recover(&mut self, play: &mut PlayState) {
        if self.wait_timer < 37 {
            self.actor.shape_rot.x = play.rand.centered_float(3000.0) as i16;
            self.actor.shape_rot.z = play.rand.centered_float(3000.0) as i16;
            if self.wait_timer == 0 {
                self.resume();
            }
        }
    }

    /// Blue for 80 frames, and stunned.
    fn stun(&mut self, stun_type: i16) {
        self.stun_type = stun_type;
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 255, COLORFILTER_BUFFLAG_OPA, 80);
        self.action = Action::SetupStunned;
    }

    /// `EnReeba_CheckDamage`. (Its `stunType != LEEVER_STUN_OTHER` tests are always true: it has
    /// just cleared `stunType`.)
    fn check_damage(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        if matches!(self.action, Action::Die | Action::Damaged) {
            return;
        }
        self.actor.shape_rot.x = 0;
        self.actor.shape_rot.z = 0;
        self.stun_type = LEEVER_STUN_NONE;
        let reaction = self.actor.col_chk_info.damage_reaction;
        let health = self.actor.col_chk_info.health;
        match reaction {
            LEEVER_DMG_REACT_UNUSED | LEEVER_DMG_REACT_BOOMERANG | LEEVER_DMG_REACT_HOOKSHOT | LEEVER_DMG_REACT_OTHER => {
                // The boomerang's case falls through to the hookshot's (more than 2 health), that to
                // the rest's.
                let stuns = match reaction {
                    LEEVER_DMG_REACT_OTHER => false,
                    LEEVER_DMG_REACT_HOOKSHOT => health > 2,
                    _ => health > 1,
                };
                if stuns {
                    audio_play_actor_sfx2(play, NA_SE_EN_GOMA_JR_FREEZE);
                    self.stun(LEEVER_STUN_OTHER);
                    return;
                }
                self.actor.apply_damage();
                if self.actor.col_chk_info.health == 0 {
                    audio_play_actor_sfx2(play, NA_SE_EN_RIVA_DEAD);
                    enemy_start_finishing_blow(play, &self.actor);
                    self.action = Action::SetupDie;
                } else {
                    audio_play_actor_sfx2(play, NA_SE_EN_RIVA_DAMAGE);
                    self.action = Action::SetupDamaged;
                }
            }
            LEEVER_DMG_REACT_ICE => {
                self.actor.apply_damage();
                self.stun(LEEVER_STUN_ICE);
            }
            LEEVER_DMG_REACT_UNK => self.stun(LEEVER_STUN_OTHER),
            _ => {}
        }
    }
}

impl ActorImpl for EnReeba {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnReeba_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.check_damage(play);
        match self.action {
            Action::SetupSurface => self.setup_surface(play),
            Action::Surface => self.surface(play),
            Action::Move => self.move_small(play),
            Action::SetupMoveBig => self.setup_move_big(),
            Action::MoveBig => self.move_big(play),
            Action::Recoiled => self.recoiled(),
            Action::SetupSink => self.setup_sink(play),
            Action::Sink => self.sink(play),
            Action::SetupDamaged => self.setup_damaged(),
            Action::Damaged => self.damaged(),
            Action::SetupStunned => self.setup_stunned(),
            Action::Stunned => self.stunned(play),
            Action::StunDie => self.stun_die(play),
            Action::SetupDie => self.setup_die(),
            Action::Die => self.die(play),
            Action::StunRecover => self.stun_recover(play),
        }
        self.actor.scale = Vec3::splat(self.scale);
        for t in [&mut self.big_leever_timer, &mut self.move_timer, &mut self.wait_timer, &mut self.sfx_timer, &mut self.damaged_timer] {
            if *t != 0 {
                *t -= 1;
            }
        }
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 35.0, 60.0, 60.0, BG_CHECK);

        if self.collider.base.at_flags & AT_BOUNCED != 0 {
            self.collider.base.at_flags &= !AT_BOUNCED;
            if matches!(self.action, Action::Move | Action::MoveBig) {
                self.actor.speed_xz = 8.0;
                self.actor.world_rot.y = (self.actor.world_rot.y as f32 * -1.0) as i32 as i16;
                self.move_timer = 14;
                self.action = Action::Recoiled;
                return;
            }
        }
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            if self.collider.base.at.is_some() && self.collider.base.at == play.player && !self.big() && self.action != Action::Sink {
                self.action = Action::SetupSink;
            }
        }

        self.actor.focus_pos = self.actor.world_pos;
        self.actor.focus_pos.y += if self.big() { 30.0 } else { 15.0 };
        self.collider.update(&self.actor);
        if self.actor.shape_y_offset >= -700.0 && self.actor.col_chk_info.health > 0 && self.action != Action::Sink {
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
            if self.actor.shape_y_offset >= 0.0 {
                play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
                if matches!(self.action, Action::Move | Action::MoveBig) {
                    play.collision_check_set_at(&self.actor, 0, &mut self.collider);
                }
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.switches = vec![self.big() as u32];
        rs
    }

    /// `EnReeba_Draw`: the skeleton, the big one's purple.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        let big = rs.switches.first().copied().unwrap_or(0) != 0;
        let mut sv = SegmentValues::default();
        sv.prim[SEG_COLOR as usize] = Some(if big { [155, 55, 255, 255] } else { [255, 255, 255, 255] });
        out.opa.push(DrawCmd {
            mesh: MeshKey::named(keys::bake(BAKE)),
            transform: actor_draw_matrix(rs),
            bones: skeleton.pose(joints),
            params: DrawParams { segments: Some(sv), ..Default::default() },
        });
    }

    /// `EnReeba_Destroy`: its spawner counted down; the big one gone, 600 frames till the next
    /// Leevers.
    fn destroy(&mut self, play: &mut PlayState) {
        if let Some(spawner) = self.actor.parent.and_then(|h| play.actors.downcast_mut::<EnEncount1>(h))
            && !spawner.actor.killed
        {
            if spawner.cur_num_spawn > 0 {
                spawner.cur_num_spawn -= 1;
            }
            if self.ty != LEEVER_TYPE_SMALL {
                spawner.big_leever = None;
                spawner.timer = 600;
            }
        }
    }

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
