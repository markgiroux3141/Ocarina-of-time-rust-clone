//! `En_Sb` (`ovl_En_Sb/z_en_sb.c`): the Shell Blade: a clam that opens at Link and leaps at him,
//! edge first.
//!
//! The original places it in the Water Temple (9: room 2, two; room 3, one; room 8, two; room 12,
//! one; room 18, three) and in Gerudo's Training Ground (room 9, four).
//!
//! - **Shut** (`EnSb_WaitClosed`): it turns to Link; with him from 40 to 160 off, it opens
//!   (`EnSb_Open`, `EnSb_WaitOpen`: 15 frames), and shuts again if he comes nearer or leaves.
//! - **At him** (`EnSb_TurnAround`): it turns its back to him, then jumps along his way
//!   (`EnSb_Lunge`, `EnSb_Bounce`), four hops in all: 5 along and 3 up under water, 6 and 2 out of
//!   it, where it falls faster (gravity -2, for -0.35) and lands with a thud. It cuts for 8, and is
//!   thrown back once it's hit him, 60 frames shut (`EnSb_Cooldown`).
//! - **Hit** (`EnSb_UpdateDamage`, `sDamageTable`, health 2): only its muscle can be hurt: while the
//!   shell's open enough (`EnSb_IsVulnerable`: some frames of each animation), from in front (45
//!   degrees), and between 10 and 30 up it. The rest clanks (metal sparks). Fire (a fire arrow, Din's
//!   Fire) hurts it anyhow. Dead, it breaks into its two shells (`BodyBreak`: of its 8 limbs' lists
//!   only those of the 4th and the 6th are within `EnSb_PostLimbDraw`'s 0 to 6), bubbling under water,
//!   and drops from table 8 (small arrows, killed by reaction 14: the wind arrow, never in the game).
//!
//! The whole overlay is ported. `func_8002EBCC`'s segment 7 isn't bound: none of its lists reads it.
//!
//! **@bug (game)**, kept: the flames round a burning one never come (`EnSb_Draw`: `fire` is set to 4
//! and never counted down, and 3 isn't even); all it does is hold the hit's colour on. And
//! `EnSb_WaitOpen`, Link out of reach, shuts it, then turns it all the same if its 15 frames are over
//! (the shell shut).
//!
//! Params: `params` not read (0xFFFF as placed); dying, it keeps its parts' kind there (4 under
//! water, 1 out of it).
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{smooth_step_to_s, step_to_f};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorImpl, ActorProfile, audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_EN_DODO_M_GND, NA_SE_IT_SHIELD_REFLECT_SW, SfxPos};
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};

use crate::en_part::{BODYBREAK_OBJECT_SLOT_DEFAULT, BodyBreak, DList, part_bake_name};

/// `ACTOR_EN_SB` (`actor_table.h`: 0x00C5).
pub const ACTOR_EN_SB: i16 = 0x00C5;
/// `OBJECT_SB` (`object_table.h`: 0x00B5).
pub const OBJECT: &str = "object_sb";
/// Its skeleton (`object_sb_Skel_002BF0`) and its 8 limbs.
pub const SKEL: &str = "object_sb_Skel_002BF0";
const LIMB_COUNT: usize = 8;

/// `object_sb_Anim_000194`: opening.
pub const OPEN_ANIM: &str = "object_sb_Anim_000194";
/// `object_sb_Anim_00004C`: shutting.
pub const CLOSE_ANIM: &str = "object_sb_Anim_00004C";
/// `object_sb_Anim_002C8C`: open.
pub const WAIT_OPEN_ANIM: &str = "object_sb_Anim_002C8C";
/// `object_sb_Anim_000124`: leaping.
pub const LUNGE_ANIM: &str = "object_sb_Anim_000124";
/// `object_sb_Anim_0000B4`: between two leaps.
pub const BOUNCE_ANIM: &str = "object_sb_Anim_0000B4";

/// The lists of its limbs 4 and 6, its shells, which it breaks into.
pub const PART_DLISTS: [&str; 2] = ["object_sb_DL_0025B0", "object_sb_DL_002858"];

/// `En_Sb_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile).
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_SB, name: "En_Sb", category: ACTORCAT_ENEMY, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE, object: OBJECT, schema: &SCHEMA };

/// The placed params: not read.
pub const UNREAD: Field = Field::whole("params (unread)", Kind::Unused, "nothing: the game's are 0xFFFF");

/// En_Sb's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNREAD],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0627).cond("C-Up while it's targeted").note("Navi: a Shell Blade: its internal muscle"),
    ],
};

/// `NAVI_ENEMY_SHELL_BLADE` (`actor.h`: 0x27).
pub const NAVI_ENEMY_SHELL_BLADE: u8 = 0x27;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_8, false)` (`z_en_item00.h`: the table ×
/// 16).
const DROP_TABLE_8: i16 = 8 * 16;

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_SHELL_MOUTH` (0x3849).
pub const NA_SE_EN_SHELL_MOUTH: u16 = 0x3849;
/// `NA_SE_EN_SHELL_DEAD` (0x384A).
pub const NA_SE_EN_SHELL_DEAD: u16 = 0x384A;

/// `sCylinderInit` (`Collider_SetCylinderType1`: `OC2_TYPE_1`): 30 by 40, cutting for 8.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_KNOCKBACK, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 30, height: 40, y_shift: 0, pos: [0, 0, 0] },
};

/// `sDamageTable`: 1 the hookshot, 2 fire, 0xD the swords, 0xE the wind arrow, 0xF the rest.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0x0), // Deku nut
        dmg_entry(0, 0x0), // Deku stick
        dmg_entry(0, 0x0), // Slingshot
        dmg_entry(2, 0xF), // Explosive
        dmg_entry(0, 0x0), // Boomerang
        dmg_entry(2, 0xF), // Normal arrow
        dmg_entry(2, 0xF), // Hammer swing
        dmg_entry(2, 0x1), // Hookshot
        dmg_entry(1, 0xD), // Kokiri sword
        dmg_entry(2, 0xD), // Master sword
        dmg_entry(4, 0xD), // Giant's Knife
        dmg_entry(4, 0x2), // Fire arrow
        dmg_entry(2, 0xF), // Ice arrow
        dmg_entry(2, 0xF), // Light arrow
        dmg_entry(4, 0xE), // Unk arrow 1
        dmg_entry(2, 0xF), // Unk arrow 2
        dmg_entry(2, 0xF), // Unk arrow 3
        dmg_entry(4, 0x2), // Fire magic
        dmg_entry(0, 0x0), // Ice magic
        dmg_entry(0, 0x0), // Light magic
        dmg_entry(0, 0x0), // Shield
        dmg_entry(0, 0x0), // Mirror Ray
        dmg_entry(1, 0xD), // Kokiri spin
        dmg_entry(4, 0xD), // Giant spin
        dmg_entry(2, 0xD), // Master spin
        dmg_entry(2, 0xD), // Kokiri jump
        dmg_entry(8, 0xD), // Giant jump
        dmg_entry(4, 0xD), // Master jump
        dmg_entry(0, 0x0), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(0, 0x0), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `sFlamePosOffsets`.
const FLAME_POS_OFFSETS: [Vec3; 4] = [Vec3::new(5.0, 0.0, 0.0), Vec3::new(-5.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -5.0)];

/// The lists it breaks into, as `En_Part` draws them (`part_bake_name`).
pub fn bakes() -> Vec<MeshBake> {
    PART_DLISTS
        .into_iter()
        .map(|dl| MeshBake {
            name: part_bake_name(OBJECT, dl),
            object: OBJECT.into(),
            segments: Vec::new(),
            prelude: Vec::new(),
            body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]),
        })
        .collect()
}

/// `ShellbladeBehavior`: which animation it's at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Behavior {
    /// `SHELLBLADE_OPEN`.
    Open,
    /// `SHELLBLADE_WAIT_CLOSED`.
    WaitClosed,
    /// `SHELLBLADE_WAIT_OPEN`.
    WaitOpen,
    /// `SHELLBLADE_LUNGE`.
    Lunge,
    /// `SHELLBLADE_BOUNCE`.
    Bounce,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnSb_WaitClosed`.
    WaitClosed,
    /// `EnSb_Open`.
    Open,
    /// `EnSb_WaitOpen`.
    WaitOpen,
    /// `EnSb_TurnAround`.
    TurnAround,
    /// `EnSb_Lunge`.
    Lunge,
    /// `EnSb_Bounce`.
    Bounce,
    /// `EnSb_Cooldown`.
    Cooldown,
}

fn anim(play: &PlayState, name: &str) -> Option<Anim> {
    play.assets.clone()?.animation(OBJECT, name).map_err(|e| log::error!("En_Sb: {e:#}")).ok()
}

pub struct EnSb {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    pub action: Action,
    pub collider: ColliderCylinder,
    pub body_break: BodyBreak,
    /// 4 once burned.
    pub fire: i16,
    pub behavior: Behavior,
    pub is_dead: bool,
    pub timer: i16,
    pub attack_yaw: i16,
    /// The leaps left after this one.
    pub bounces_left: i16,
    pub hit_by_wind_arrow: bool,
}

impl EnSb {
    /// `EnSb_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.navi_enemy_id = NAVI_ENEMY_SHELL_BLADE;
        actor.target_mode = 2; // ATTENTION_RANGE_2
        actor.target_arrow_offset = 30.0;
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.col_chk_info.health = 2;
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Sb: {e:#}")).ok());
        let skel = SkelAnimeStd::init_flex(LIMB_COUNT, anim(play, OPEN_ANIM));
        actor.col_chk_info.mass = 0;
        actor.scale = Vec3::splat(0.006);
        actor.shape_rot.y = 0;
        actor.speed_xz = 0.0;
        actor.gravity = -0.35;
        actor.velocity.y = -1.0;
        let mut b = Box::new(EnSb {
            actor,
            skel,
            skeleton,
            action: Action::WaitClosed,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            body_break: BodyBreak::default(),
            fire: 0,
            behavior: Behavior::WaitClosed,
            is_dead: false,
            timer: 0,
            attack_yaw: 0,
            bounces_left: 0,
            hit_by_wind_arrow: false,
        });
        b.setup_wait_closed(play);
        b
    }

    /// `this->actor.depthInWater > 0.0f`.
    fn in_water(&self) -> bool {
        self.actor.y_dist_to_water > 0.0
    }

    /// `Animation_Change(.., speed, 0, Animation_GetLastFrame(..), mode, 0.0f)`.
    fn change_anim(&mut self, play: &PlayState, name: &str, speed: f32, mode: u8) {
        if let Some(a) = anim(play, name) {
            let last = a.last_frame();
            self.skel.change(a, speed, 0.0, last, mode, 0.0);
        }
    }

    /// `EnSb_SpawnBubbles`.
    fn spawn_bubbles(&self, play: &mut PlayState) {
        if self.in_water() {
            let pos = self.actor.world_pos;
            play.with_ss(|ss| {
                for _ in 0..10 {
                    ss.bubble_spawn(pos, 10.0, 10.0, 30.0, 0.25);
                }
            });
        }
    }

    /// `EnSb_SetupWaitClosed`.
    fn setup_wait_closed(&mut self, play: &PlayState) {
        self.change_anim(play, CLOSE_ANIM, 1.0, ANIMMODE_ONCE);
        self.behavior = Behavior::WaitClosed;
        self.action = Action::WaitClosed;
    }

    /// `EnSb_SetupOpen`.
    fn setup_open(&mut self, play: &mut PlayState) {
        self.change_anim(play, OPEN_ANIM, 1.0, ANIMMODE_ONCE);
        self.behavior = Behavior::Open;
        self.action = Action::Open;
        audio_play_actor_sfx2(play, NA_SE_EN_SHELL_MOUTH);
    }

    /// `EnSb_SetupWaitOpen`.
    fn setup_wait_open(&mut self, play: &PlayState) {
        self.change_anim(play, WAIT_OPEN_ANIM, 1.0, ANIMMODE_LOOP);
        self.behavior = Behavior::WaitOpen;
        self.action = Action::WaitOpen;
    }

    /// `EnSb_SetupLunge` (out of water its animation stands still).
    fn setup_lunge(&mut self, play: &mut PlayState) {
        let playback_speed = if self.in_water() { 1.0 } else { 0.0 };
        self.change_anim(play, LUNGE_ANIM, playback_speed, ANIMMODE_ONCE);
        self.behavior = Behavior::Lunge;
        self.action = Action::Lunge;
        audio_play_actor_sfx2(play, NA_SE_EN_SHELL_MOUTH);
    }

    /// `EnSb_SetupBounce`.
    fn setup_bounce(&mut self, play: &PlayState) {
        self.change_anim(play, BOUNCE_ANIM, 1.0, ANIMMODE_ONCE);
        self.behavior = Behavior::Bounce;
        self.action = Action::Bounce;
    }

    /// `EnSb_SetupCooldown`: shut for 60 frames, thrown back with `change_speed`.
    fn setup_cooldown(&mut self, play: &PlayState, change_speed: bool) {
        if self.behavior != Behavior::WaitClosed {
            self.change_anim(play, CLOSE_ANIM, 1.0, ANIMMODE_ONCE);
        }
        self.behavior = Behavior::WaitClosed;
        if change_speed {
            let (speed, up) = if self.in_water() { (-5.0, 2.1) } else { (-6.0, 1.4) };
            self.actor.speed_xz = speed;
            if self.actor.velocity.y < 0.0 {
                self.actor.velocity.y = up;
            }
        }
        self.timer = 60;
        self.action = Action::Cooldown;
    }

    /// It turns to Link.
    fn face_player(&mut self) {
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 0xA, 0x7D0, 0x0);
    }

    /// Link's from 40 to 160 off.
    fn player_in_reach(&self) -> bool {
        self.actor.xz_dist_to_player <= 160.0 && self.actor.xz_dist_to_player > 40.0
    }

    /// `EnSb_WaitClosed`.
    fn wait_closed(&mut self, play: &mut PlayState) {
        self.face_player();
        if self.player_in_reach() {
            self.setup_open(play);
        }
    }

    /// `EnSb_Open`.
    fn open(&mut self, play: &PlayState) {
        if anim(play, OPEN_ANIM).is_some_and(|a| a.last_frame() <= self.skel.cur_frame) {
            self.timer = 15;
            self.setup_wait_open(play);
        } else {
            self.face_player();
            if !self.player_in_reach() {
                self.setup_wait_closed(play);
            }
        }
    }

    /// `EnSb_WaitOpen`.
    fn wait_open(&mut self, play: &PlayState) {
        let timer = self.timer;
        self.face_player();
        if !self.player_in_reach() {
            self.setup_wait_closed(play);
        }
        // @bug (game): shut or not, its time over it turns to leap.
        if timer != 0 {
            self.timer = timer - 1;
        } else {
            self.timer = 0;
            self.attack_yaw = self.actor.yaw_towards_player;
            self.action = Action::TurnAround;
        }
    }

    /// A leap's start: up and along, faster and falling faster out of water.
    fn leap(&mut self) {
        let (up, speed, gravity) = if self.in_water() { (3.0, 5.0, -0.35) } else { (2.0, 6.0, -2.0) };
        self.actor.velocity.y = up;
        self.actor.speed_xz = speed;
        self.actor.gravity = gravity;
    }

    /// `EnSb_TurnAround`.
    fn turn_around(&mut self, play: &mut PlayState) {
        let inverted_yaw = self.attack_yaw.wrapping_add(i16::MIN);
        smooth_step_to_s(&mut self.actor.shape_rot.y, inverted_yaw, 0x1, 0x1F40, 0xA);
        if self.actor.shape_rot.y == inverted_yaw {
            self.actor.world_rot.y = self.attack_yaw;
            self.leap();
            self.spawn_bubbles(play);
            self.bounces_left = 3;
            self.setup_lunge(play);
        }
    }

    /// `EnSb_Lunge`: till it's coming down.
    fn lunge(&mut self, play: &mut PlayState) {
        step_to_f(&mut self.actor.speed_xz, 0.0, 0.2);
        if self.actor.velocity.y <= -0.1 || self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            if !self.in_water() {
                audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
            }
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND_TOUCH;
            self.setup_bounce(play);
        }
    }

    /// `EnSb_Bounce`: its animation over, it leaps again, or shuts once it's down.
    fn bounce(&mut self, play: &mut PlayState) {
        let current_frame = self.skel.cur_frame;
        step_to_f(&mut self.actor.speed_xz, 0.0, 0.2);
        if anim(play, BOUNCE_ANIM).is_some_and(|a| current_frame == a.last_frame()) {
            if self.bounces_left != 0 {
                self.bounces_left -= 1;
                self.timer = 1;
                self.leap();
                self.spawn_bubbles(play);
                self.setup_lunge(play);
            } else if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND_TOUCH;
                self.actor.speed_xz = 0.0;
                self.timer = 1;
                self.setup_wait_closed(play);
            }
        }
    }

    /// `EnSb_Cooldown`.
    fn cooldown(&mut self) {
        let over = self.timer == 0;
        if !over {
            self.timer -= 1;
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
            if over {
                self.action = Action::WaitClosed;
            }
            self.actor.speed_xz = 0.0;
        }
    }

    /// `EnSb_IsVulnerable`: its shell open enough.
    pub fn is_vulnerable(&self) -> bool {
        let f = self.skel.cur_frame;
        match self.behavior {
            Behavior::Open => (2.0..=5.0).contains(&f),
            Behavior::WaitClosed => (0.0..=1.0).contains(&f),
            Behavior::WaitOpen => (0.0..=19.0).contains(&f),
            Behavior::Lunge => f == 0.0,
            Behavior::Bounce => (3.0..=5.0).contains(&f),
        }
    }

    /// The blow's on its muscle: open, between 10 and 30 up it, Link in front.
    fn muscle_hit(&self) -> bool {
        let hit_y = self.collider.info.ac_dmg_info.hit_pos[1] as f32 - self.actor.world_pos.y;
        let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        self.is_vulnerable() && hit_y < 30.0 && hit_y > 10.0 && (-0x1FFF..0x2000).contains(&yaw_diff)
    }

    /// The hit's damage, red for 80 frames.
    fn hurt(&mut self) {
        self.actor.apply_damage();
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_XLU, 80);
    }

    /// `EnSb_UpdateDamage` (its result isn't read).
    fn update_damage(&mut self, play: &mut PlayState) {
        // Its edge has hit something: back.
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.setup_cooldown(play, true);
            return;
        }
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        let damage_reaction = self.actor.col_chk_info.damage_reaction;
        let took_damage = match damage_reaction {
            // The wind arrow; explosions, the hammer, arrows.
            14 | 15 if self.muscle_hit() => {
                self.hurt();
                true
            }
            // Fire arrows, Din's Fire.
            2 => {
                self.fire = 4;
                self.hurt();
                true
            }
            // The hookshot; the swords.
            1 | 13 if self.muscle_hit() => {
                self.hurt();
                self.setup_cooldown(play, false);
                true
            }
            _ => false,
        };
        if self.actor.col_chk_info.health == 0 {
            self.hit_by_wind_arrow = damage_reaction == 14;
            self.body_break.alloc(8);
            self.is_dead = true;
            enemy_start_finishing_blow(play, &self.actor);
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, NA_SE_EN_SHELL_DEAD);
            return;
        }
        if !took_damage {
            let p = self.collider.info.ac_dmg_info.hit_pos;
            let hit_point = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
            // shared: CollisionCheck_SpawnShieldParticlesMetal2 (z_collision_check.c), as en_rr.rs's.
            play.collision_check_hit_fx(vec![HitFx::ShieldParticlesMetal(hit_point), HitFx::Sfx(NA_SE_IT_SHIELD_REFLECT_SW, SfxPos::Default)]);
        }
    }

    /// The limbs' lists (1-based), from the skeleton's table (`object_sb_DL_*` by address), of those
    /// the body break takes.
    fn limb_dlist(skeleton: &Skeleton, limb: usize) -> Option<DList> {
        let addr = *skeleton.limbs.get(limb.checked_sub(1)?)?.dlists.first()?;
        if addr == 0 {
            return None;
        }
        let name = format!("object_sb_DL_{:06X}", addr & 0x00FF_FFFF);
        PART_DLISTS.iter().find(|&&s| s == name).map(|&s| (OBJECT, s))
    }
}

impl ActorImpl for EnSb {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnSb_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.is_dead {
            let part_type = if self.in_water() { 4 } else { 1 };
            self.actor.params = part_type; // schema: its parts' kind, over the placed params.
            if self.body_break.spawn_parts(&mut self.actor, play, part_type) {
                let pos = self.actor.world_pos;
                if !self.hit_by_wind_arrow {
                    crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_8);
                } else {
                    crate::en_item00::item_drop_collectible(play, pos, crate::en_item00::ITEM00_ARROWS_SMALL);
                }
                self.actor.kill();
            }
            return;
        }
        self.actor.set_focus(20.0);
        self.actor.scale = Vec3::splat(0.006);
        // Actor_MoveXZGravity.
        self.actor.move_forward();
        match self.action {
            Action::WaitClosed => self.wait_closed(play),
            Action::Open => self.open(play),
            Action::WaitOpen => self.wait_open(play),
            Action::TurnAround => self.turn_around(play),
            Action::Lunge => self.lunge(play),
            Action::Bounce => self.bounce(play),
            Action::Cooldown => self.cooldown(),
        }
        self.actor.update_bg_check_info(&play.col, 20.0, 20.0, 20.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        self.update_damage(play);
        self.collider.update(&self.actor);
        play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.skel.update();
    }

    /// `EnSb_Draw`'s changes: each limb's list to the body break (`EnSb_PostLimbDraw`), and, burned,
    /// the hit's colour held on.
    fn draw_update(&mut self, play: &mut PlayState) {
        if let Some(skeleton) = self.skeleton.clone() {
            let model = actor_draw_matrix(&RenderState::of(&self.actor));
            let freeze = play.actors.freeze_flash_timer;
            let mut posts = Vec::new();
            draw_opa_pose(&skeleton, &self.skel.joint_table, |_, _, _| LimbDraw::Default(Mat4::IDENTITY), |limb, m| posts.push((limb, m)));
            for (limb, m) in posts {
                self.body_break.set_info(freeze, limb as i32, 0, 6, 8, Self::limb_dlist(&skeleton, limb), BODYBREAK_OBJECT_SLOT_DEFAULT, model * m);
            }
        }
        if self.fire != 0 {
            self.actor.color_filter_timer = self.actor.color_filter_timer.wrapping_add(1);
            let fire_decr = self.fire - 1;
            // @bug (game): fire is only ever 4 and isn't counted down: no flames.
            if fire_decr & 1 == 0 {
                let at = self.actor.world_pos + FLAME_POS_OFFSETS[(fire_decr & 3) as usize];
                let flame_pos = Vec3::new(play.rand.centered_float(5.0) + at.x, play.rand.centered_float(5.0) + at.y, play.rand.centered_float(5.0) + at.z);
                let r = self.actor.shape_rot;
                let me = play.cur_actor.map(|h| oot_game::effect::SsActor { handle: h, world_pos: self.actor.world_pos, shape_rot: [r.x, r.y, r.z] });
                play.effect_ss_en_fire_spawn_vec3f(me, flame_pos, 100, 0, 0, -1);
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs
    }

    /// `EnSb_Draw`: the skeleton.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::mesh(OBJECT, SKEL)), transform: actor_draw_matrix(rs), bones: skeleton.pose(joints), params: Default::default() });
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
