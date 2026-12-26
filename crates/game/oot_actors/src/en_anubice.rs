//! En_Anubice (`ovl_En_Anubice`): an Anubis, the Spirit Temple's floating guard, which its
//! `En_Anubice_Tag` keeps opposite Link.
//!
//! It waits sunk in the floor (`shape.yOffset` -4230) until the tag has it mirror Link, then rises,
//! turns to him and hovers 10 over his height, bobbing. When Link swings his sword (`meleeWeaponState`)
//! it throws an `En_Anubice_Fire` at him from its head at its attack's frame 12. Out of range it flies
//! home (8 a frame) and sinks.
//!
//! Only fire kills it: a fire arrow or Din's Fire, or its being led into one of the room's flame circles
//! (`Bg_Hidan_Curtain`, the first five, found once) while it burns. Any other hit spins it back for 10
//! frames. Dying it falls (turned away if something's within 70 of its head), burns, sinks and drops from
//! table 12.
//!
//! **@bug (game)**: near a wall it turns to `shape.rot.x - 0x7F00`, which is always the same way, not
//! away from the wall (the decomp's note); `headPitch` is never anything but 0.
//!
//! Params: not read (0; its tag spawns it).
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{approach_f, approach_zero_f, cos_s, sin_s, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::NA_SE_EN_NUTS_CUTBODY;
use oot_game::collision_check::*;
use oot_game::pack::keys;
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};

use crate::PlayExt;
use crate::bg_hidan_curtain::{ACTOR_BG_HIDAN_CURTAIN, BgHidanCurtain};
use crate::bg_mori::actor_base;
use crate::en_anubice_fire::ACTOR_EN_ANUBICE_FIRE;
use crate::obj_roomtimer::actor_change_category;

/// `ACTOR_EN_ANUBICE` (`actor_table.h`: 0x00E0).
pub const ACTOR_EN_ANUBICE: i16 = 0x00E0;
/// `OBJECT_ANUBICE`.
pub const OBJECT: &str = "object_anubice";
pub const SKEL: &str = "gAnubiceSkel";
const LIMB_COUNT: usize = 15;
/// `ANUBICE_LIMB_HEAD`.
const LIMB_HEAD: usize = 13;
pub const IDLE_ANIM: &str = "gAnubiceIdleAnim";
pub const ATTACKING_ANIM: &str = "gAnubiceAttackingAnim";
pub const FALL_DOWN_ANIM: &str = "gAnubiceFallDownAnim";
const EYES_DL: &str = "gAnubiceEyesDL";

/// `NAVI_ENEMY_ANUBIS` (`actor.h`: 0x3A).
const NAVI_ENEMY_ANUBIS: u8 = 0x3A;
/// `enemybank_table.h`.
pub const NA_SE_EN_ANUBIS_DEAD: u16 = 0x399F;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_12, false)`.
const DROP_TABLE_12: i16 = 12 * 16;
/// How far it's sunk in the floor.
pub const SUNK: f32 = -4230.0;

/// `En_Anubice_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_ANUBICE,
    name: "En_Anubice",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

pub const UNREAD: Field = Field::whole("params", Kind::Unused, "nothing: En_Anubice_Tag spawns it with 0");

/// En_Anubice's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNREAD],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x063A).cond("C-Up while it's targeted").note("Navi: an Anubis: fire"),
    ],
};

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 29, height: 103, y_shift: 0, pos: [0, 0, 0] },
};

/// `AnubiceDamageReaction`: 0xF does as 0.
const NONE: u8 = 0;
const FIRE: u8 = 2;
const HIT: u8 = 0xF;

/// `sDamageTable`.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, NONE), // Deku nut
        dmg_entry(0, HIT),  // Deku stick
        dmg_entry(0, HIT),  // Slingshot
        dmg_entry(0, HIT),  // Explosive
        dmg_entry(0, HIT),  // Boomerang
        dmg_entry(0, HIT),  // Normal arrow
        dmg_entry(1, HIT),  // Hammer swing
        dmg_entry(2, HIT),  // Hookshot
        dmg_entry(0, HIT),  // Kokiri sword
        dmg_entry(2, HIT),  // Master sword
        dmg_entry(6, HIT),  // Giant's Knife
        dmg_entry(2, FIRE), // Fire arrow
        dmg_entry(0, HIT),  // Ice arrow
        dmg_entry(0, HIT),  // Light arrow
        dmg_entry(0, HIT),  // Unk arrow 1
        dmg_entry(0, HIT),  // Unk arrow 2
        dmg_entry(0, HIT),  // Unk arrow 3
        dmg_entry(3, FIRE), // Fire magic
        dmg_entry(0, NONE), // Ice magic
        dmg_entry(0, NONE), // Light magic
        dmg_entry(0, NONE), // Shield
        dmg_entry(0, NONE), // Mirror Ray
        dmg_entry(0, HIT),  // Kokiri spin
        dmg_entry(6, HIT),  // Giant spin
        dmg_entry(2, HIT),  // Master spin
        dmg_entry(0, HIT),  // Kokiri jump
        dmg_entry(12, HIT), // Giant jump
        dmg_entry(4, HIT),  // Master jump
        dmg_entry(0, NONE), // Unknown 1
        dmg_entry(0, NONE), // Unblockable
        dmg_entry(0, NONE), // Hammer jump
        dmg_entry(0, NONE), // Unknown 2
    ],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnAnubice_FindFlameCircles`: sunk, until its tag has it mirror Link.
    FindFlameCircles,
    SetupIdle,
    Idle,
    GoToHome,
    SetupShootFireball,
    ShootFireball,
    SetupDie,
    Die,
}

pub struct EnAnubice {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    pub action: Action,
    pub collider: ColliderCylinder,
    pub is_near_wall: bool,
    pub fall_target_yaw: i16,
    pub death_timer: i16,
    pub knockback_timer: i16,
    pub is_mirroring_player: bool,
    pub is_player_out_of_range: bool,
    pub is_knockedback: bool,
    pub has_searched_for_flame_circles: bool,
    /// A binary angle.
    pub hover_velocity_timer: f32,
    pub anim_last_frame: f32,
    pub target_height: f32,
    pub player_height_offset: f32,
    pub head_pitch: f32,
    pub focus_height_offset: f32,
    pub head_pos: Vec3,
    /// `fireballRot`: x and y.
    pub fireball_rot: [i16; 2],
    pub home: Vec3,
    pub knockback_recovery_velocity: Vec3,
    pub flame_circles: [Option<ActorHandle>; 5],
}

impl EnAnubice {
    fn anim(play: &PlayState, name: &str) -> Option<Anim> {
        play.assets.as_ref()?.animation(OBJECT, name).map_err(|e| log::error!("En_Anubice: {e:#}")).ok()
    }

    /// `EnAnubice_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, ShadowDraw::Circle, 20.0);
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Anubice: {e:#}")).ok());
        let skel = SkelAnimeStd::init_flex(LIMB_COUNT, Self::anim(play, IDLE_ANIM));
        actor.navi_enemy_id = NAVI_ENEMY_ANUBIS;
        actor.scale = Vec3::splat(0.015);
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.shape_y_offset = SUNK;
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        actor.target_mode = 3; // ATTENTION_RANGE_3
        let home = actor.world_pos;
        Box::new(EnAnubice {
            actor,
            skel,
            skeleton,
            action: Action::FindFlameCircles,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            is_near_wall: false,
            fall_target_yaw: 0,
            death_timer: 0,
            knockback_timer: 0,
            is_mirroring_player: false,
            is_player_out_of_range: false,
            is_knockedback: false,
            has_searched_for_flame_circles: false,
            hover_velocity_timer: 0.0,
            anim_last_frame: 0.0,
            target_height: 0.0,
            player_height_offset: 0.0,
            head_pitch: 0.0,
            focus_height_offset: 0.0,
            head_pos: Vec3::ZERO,
            fireball_rot: [0; 2],
            home,
            knockback_recovery_velocity: Vec3::ZERO,
            flame_circles: [None; 5],
        })
    }

    /// `Animation_Change` from its start to `end`.
    fn change(&mut self, play: &PlayState, name: &str, truncate: bool, mode: u8, morph: f32) -> f32 {
        let Some(a) = Self::anim(play, name) else { return 0.0 };
        let last = a.last_frame();
        self.skel.change(a, 1.0, 0.0, if truncate { last as i16 as f32 } else { last }, mode, morph);
        last
    }

    /// `EnAnubice_Hover`.
    fn hover(&mut self, player: Vec3) {
        self.hover_velocity_timer += 1500.0;
        self.target_height = player.y + self.player_height_offset;
        approach_f(&mut self.actor.world_pos.y, self.target_height, 0.1, 10.0);
        approach_f(&mut self.player_height_offset, 10.0, 0.1, 0.5);
        self.actor.velocity.y = sin_s(self.hover_velocity_timer as i32 as i16);
    }

    /// `EnAnubice_AimFireball`.
    fn aim_fireball(&mut self, player: Vec3) {
        let x = player.x - self.head_pos.x;
        let y = player.y + 10.0 - self.head_pos.y;
        let z = player.z - self.head_pos.z;
        let xz_dist = (x * x + z * z).sqrt();
        self.fireball_rot = [rad_to_binang_trunc(y.atan2(xz_dist)).wrapping_neg(), rad_to_binang_trunc(x.atan2(z))];
    }

    /// It turns to Link, unless it's spinning.
    fn face_player(&mut self) {
        if !self.is_knockedback {
            smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 3000, 0);
        }
    }

    /// `EnAnubice_FindFlameCircles`.
    fn find_flame_circles(&mut self, play: &PlayState) {
        if !self.is_mirroring_player {
            return;
        }
        if !self.has_searched_for_flame_circles {
            let mut found = 0;
            for &h in play.actors.category(ACTORCAT_PROP) {
                if play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BG_HIDAN_CURTAIN) {
                    // A sixth takes the fifth's place, and so on.
                    self.flame_circles[found] = Some(h);
                    if found < self.flame_circles.len() - 1 {
                        found += 1;
                    }
                }
            }
            self.has_searched_for_flame_circles = true;
        }
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::SetupIdle;
    }

    /// `EnAnubice_SetupIdle`.
    fn setup_idle(&mut self, play: &PlayState) {
        self.change(play, IDLE_ANIM, true, ANIMMODE_LOOP, -10.0);
        self.action = Action::Idle;
        self.actor.velocity.x = 0.0;
        self.actor.velocity.z = 0.0;
        self.actor.gravity = 0.0;
    }

    /// `EnAnubice_Idle`: up out of the floor, then waiting on Link's sword.
    fn idle(&mut self, play: &PlayState) {
        self.skel.update();
        approach_zero_f(&mut self.actor.shape_y_offset, 0.5, 300.0);
        approach_f(&mut self.focus_height_offset, 70.0, 0.5, 5.0);
        self.face_player();
        if self.actor.shape_y_offset > -2.0 {
            self.actor.shape_y_offset = 0.0;
            if play.player().melee_weapon_state != 0 {
                self.action = Action::SetupShootFireball;
            } else if self.is_player_out_of_range {
                self.actor.velocity.y = 0.0;
                self.actor.gravity = -1.0;
                self.action = Action::GoToHome;
            }
        }
    }

    /// `EnAnubice_GoToHome`.
    fn go_to_home(&mut self) {
        self.skel.update();
        approach_f(&mut self.actor.shape_y_offset, SUNK, 0.5, 300.0);
        approach_zero_f(&mut self.focus_height_offset, 0.5, 5.0);
        self.face_player();
        let (x, z) = (self.home.x - self.actor.world_pos.x, self.home.z - self.actor.world_pos.z);
        // @bug (game): within 3 on either axis it stops, however far it is on the other.
        if x.abs() > 3.0 && z.abs() > 3.0 {
            let xz_dist = (x * x + z * z).sqrt();
            self.actor.world_pos.x += x / xz_dist * 8.0;
            self.actor.world_pos.z += z / xz_dist * 8.0;
        } else if self.actor.shape_y_offset < -4220.0 {
            self.actor.shape_y_offset = SUNK;
            self.is_mirroring_player = false;
            self.is_player_out_of_range = false;
            self.action = Action::FindFlameCircles;
            self.actor.gravity = 0.0;
        }
    }

    /// `EnAnubice_SetupShootFireball`.
    fn setup_shoot_fireball(&mut self, play: &PlayState) {
        self.anim_last_frame = self.change(play, ATTACKING_ANIM, false, ANIMMODE_ONCE, -10.0);
        self.action = Action::ShootFireball;
        self.actor.velocity.x = 0.0;
        self.actor.velocity.z = 0.0;
    }

    /// `EnAnubice_ShootFireball`.
    fn shoot_fireball(&mut self, play: &mut PlayState) {
        let cur_frame = self.skel.cur_frame;
        self.skel.update();
        self.face_player();
        self.aim_fireball(play.player().actor.world_pos);
        if cur_frame == 12.0 {
            let at = Vec3::new(self.head_pos.x, self.head_pos.y + 15.0, self.head_pos.z);
            let _ = play.actor_spawn(ACTOR_EN_ANUBICE_FIRE, at, [self.fireball_rot[0], self.fireball_rot[1], 0], 0);
        }
        if self.anim_last_frame <= cur_frame {
            self.action = Action::SetupIdle;
        }
    }

    /// `EnAnubice_SetupDie`.
    fn setup_die(&mut self, play: &PlayState) {
        self.anim_last_frame = self.change(play, FALL_DOWN_ANIM, false, ANIMMODE_ONCE, -20.0);
        self.is_near_wall = false;
        self.fall_target_yaw = 0;
        self.death_timer = 20;
        self.actor.velocity.x = 0.0;
        self.actor.velocity.z = 0.0;
        self.actor.gravity = -1.0;
        if play.col.sph_vs_first_poly(self.head_pos, 70.0) {
            self.is_near_wall = true;
            // @bug (game): from its x turn, which is 0.
            self.fall_target_yaw = self.actor.shape_rot.x.wrapping_sub(0x7F00);
        }
        self.action = Action::Die;
    }

    /// `EnAnubice_Die`.
    fn die(&mut self, play: &mut PlayState) {
        self.skel.update();
        approach_zero_f(&mut self.actor.shape_shadow_scale, 0.4, 0.25);
        if self.is_near_wall {
            smooth_step_to_s(&mut self.actor.shape_rot.y, self.fall_target_yaw, 1, 10000, 0);
            if ((self.actor.shape_rot.y as i32 - self.fall_target_yaw as i32) as f32).abs() < 100.0 {
                self.is_near_wall = false;
            }
        }
        let cur_frame = self.skel.cur_frame;
        // The flames go down with its body.
        let rot_x = (cur_frame * -3000.0).max(-11000.0);
        let m = Mat4::from_rotation_y(binang_to_rad(self.actor.shape_rot.y as f32)) * Mat4::from_rotation_x(binang_to_rad(rot_x));
        let base = Vec3::new(0.0, play.rand.centered_float(10.0) + 30.0, 0.0);
        let mut at = m.transform_point3(base);
        at.x += self.actor.world_pos.x + play.rand.centered_float(40.0);
        at.y += self.actor.world_pos.y + play.rand.centered_float(40.0);
        at.z += self.actor.world_pos.z + play.rand.centered_float(30.0);
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 128, COLORFILTER_BUFFLAG_OPA, 8);
        let r = self.actor.shape_rot;
        let me = play.cur_actor.map(|h| oot_game::effect::SsActor { handle: h, world_pos: self.actor.world_pos, shape_rot: [r.x, r.y, r.z] });
        play.effect_ss_en_fire_spawn_vec3f(me, at, 100, 0, 0, -1);
        if self.anim_last_frame <= cur_frame && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            approach_f(&mut self.actor.shape_y_offset, SUNK, 0.5, 300.0);
            if self.actor.shape_y_offset < -2000.0 {
                let pos = self.actor.world_pos;
                crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_12);
                self.actor.kill();
            }
        }
    }

    /// Killed by fire: no longer an enemy.
    fn burn(&mut self, play: &mut PlayState) {
        actor_change_category(play, &mut self.actor, ACTORCAT_PROP);
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        enemy_start_finishing_blow(play, &self.actor);
        audio_play_actor_sfx2(play, NA_SE_EN_ANUBIS_DEAD);
        self.action = Action::SetupDie;
    }

    /// In one of the flame circles, burning (within 60 on both axes).
    fn in_flame_circle(&self, play: &PlayState) -> bool {
        self.flame_circles.iter().flatten().filter_map(|&h| play.actors.downcast::<BgHidanCurtain>(h)).any(|c| {
            let d = c.actor.world_pos - self.actor.world_pos;
            d.x.abs() < 60.0 && d.z.abs() < 60.0 && c.timer != 0
        })
    }

    /// Dying.
    fn dying(&self) -> bool {
        matches!(self.action, Action::SetupDie | Action::Die)
    }

    /// `SkelAnime_DrawOpa`'s limbs (`EnAnubice_OverrideLimbDraw`), and its head's matrix
    /// (`EnAnubice_PostLimbDraw`).
    fn pose(&self, skeleton: &Skeleton, joints: &[[i16; 3]]) -> (Vec<Mat4>, Mat4) {
        let mut head = Mat4::IDENTITY;
        let bones = draw_opa_pose(
            skeleton,
            joints,
            |limb, _, rot| {
                if limb == LIMB_HEAD {
                    rot[2] = (rot[2] as f32 + self.head_pitch) as i32 as i16;
                }
                LimbDraw::Default(Mat4::IDENTITY)
            },
            |limb, m| {
                if limb == LIMB_HEAD {
                    head = m;
                }
            },
        );
        (bones, head)
    }
}

/// `BINANG_TO_RAD_ALT`.
pub fn binang_to_rad(a: f32) -> f32 {
    a / 0x8000 as f32 * std::f32::consts::PI
}

impl ActorImpl for EnAnubice {
    actor_base!();

    /// `EnAnubice_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if !self.dying() && self.actor.shape_y_offset == 0.0 {
            self.hover(play.player().actor.world_pos);
            if self.in_flame_circle(play) {
                self.burn(play);
                return;
            }
            if self.collider.base.ac_flags & AC_HIT != 0 {
                self.collider.base.ac_flags &= !AC_HIT;
                if self.actor.col_chk_info.damage_reaction == FIRE {
                    self.burn(play);
                    return;
                }
                if !self.is_knockedback {
                    self.knockback_timer = 10;
                    self.is_knockedback = true;
                    // (0, 0, -10) turned its way.
                    let yaw = self.actor.shape_rot.y;
                    let (x, z) = (sin_s(yaw) * -10.0, cos_s(yaw) * -10.0);
                    self.actor.velocity.x = x;
                    self.actor.velocity.z = z;
                    self.knockback_recovery_velocity.x = -x;
                    self.knockback_recovery_velocity.z = -z;
                    audio_play_actor_sfx2(play, NA_SE_EN_NUTS_CUTBODY);
                }
            }
            if self.is_knockedback {
                self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(6500);
                approach_f(&mut self.actor.velocity.x, self.knockback_recovery_velocity.x, 0.3, 1.0);
                approach_f(&mut self.actor.velocity.z, self.knockback_recovery_velocity.z, 0.3, 1.0);
                if self.knockback_timer == 0 {
                    self.actor.velocity.x = 0.0;
                    self.actor.velocity.z = 0.0;
                    self.knockback_recovery_velocity.x = 0.0;
                    self.knockback_recovery_velocity.z = 0.0;
                    self.is_knockedback = false;
                }
            }
        }
        if self.knockback_timer != 0 {
            self.knockback_timer -= 1;
        }
        if self.death_timer != 0 {
            self.death_timer -= 1;
        }
        match self.action {
            Action::FindFlameCircles => self.find_flame_circles(play),
            Action::SetupIdle => self.setup_idle(play),
            Action::Idle => self.idle(play),
            Action::GoToHome => self.go_to_home(),
            Action::SetupShootFireball => self.setup_shoot_fireball(play),
            Action::ShootFireball => self.shoot_fireball(play),
            Action::SetupDie => self.setup_die(play),
            Action::Die => self.die(play),
        }
        self.actor.velocity.y += self.actor.gravity;
        self.actor.update_pos();
        // Flying home it goes through walls.
        let walls = if self.is_player_out_of_range { 0 } else { UPDBGCHECKINFO_FLAG_0 };
        self.actor.update_bg_check_info(&play.col, 5.0, 5.0, 10.0, walls | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
        if !self.dying() {
            self.actor.set_focus(self.focus_height_offset);
            self.collider.update(&self.actor);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
            if !self.is_knockedback && self.actor.shape_y_offset == 0.0 {
                play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            }
        }
    }

    /// `EnAnubice_PostLimbDraw`'s write: where its head is.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let Some(skeleton) = self.skeleton.clone() else { return };
        let (_, head) = self.pose(&skeleton, &self.skel.joint_table);
        self.head_pos = (actor_draw_matrix(&RenderState::of(&self.actor)) * head).w_axis.truncate();
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs
    }

    /// `EnAnubice_Draw`: its body, and its eyes on the translucent list.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        let (bones, head) = self.pose(skeleton, &joints.rot);
        let model = actor_draw_matrix(rs);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::mesh(OBJECT, SKEL)), transform: model, bones, params: Default::default() });
        out.xlu.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, EYES_DL)), model * head));
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
