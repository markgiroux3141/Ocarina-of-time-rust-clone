//! `Bg_Haka_Trap` (`ovl_Bg_Haka_Trap/z_bg_haka_trap.c`): the Shadow Temple's machines, of
//! `object_haka_objects`.
//!
//! - **0 and 5, a guillotine** (`gShadowTempleGuillotineDL`): it falls 185, cutting Link for 4 as it
//!   does, stays down to its twentieth frame and is drawn up in two pulls (40 frames; 5, the fast one:
//!   10).
//! - **1, a spiked crusher** (`gShadowTempleSpikedCrusherCol`): it falls 225, or to whatever's under it
//!   (the stone block Link pushes), and rises: 30 frames each. One after the other starts up or down.
//! - **2 and 3, the spiked walls** (`gShadowTempleSpikedWallEastCol`, `WestCol`): they close in 200, half
//!   a unit a frame, and once both are there crush him. Fire (Din's, an arrow's) on their wood
//!   (0x00020000) burns them away in 20 frames, the other waiting.
//! - **4, a fan** (`gShadowTempleFanBladeDL`): 40 frames still, up to speed, 100 at full, and down
//!   again, blowing Link along its way (70 to either side, 100 up or down, 500 before it), not in his
//!   Iron Boots.
//!
//! The whole overlay is ported. **@bug (game)**: `sSpikedWallFlags` is never put back but by the crush,
//! so a wall that's arrived, burnt, still counts while the overlay stays.
//!
//! The original's: the Shadow Temple: rooms 8 (0, 0), 9 (0, 0, 5, 5), 10 (1, 1), 13 (3, 2) and 18 (4, six
//! times).
//!
//! Params: `type` bits 0 to 7 (`BgHakaTrapType`).
//! Flags: none.

use eng_collision::dyna::{BG_ACTOR_MAX, DYNA_TRANSFORM_POS};
use eng_collision::math3d::Cylinder16;
use eng_math::{cos_s, scaled_step_to_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::{NA_SE_EV_BRIDGE_CLOSE, SFX_FLAG, SfxPos};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{model_matrix, target_element};
use crate::bg_mori::{actor_base, player_pos, set_bg_actor};
use crate::bg_ydan_maruta::NA_SE_EV_TRAP_OBJ_SLIDE;
use crate::en_honotrap::NA_SE_EV_BURN_OUT;
use crate::haka_objects::*;
use crate::player::{PLAYER_BOOTS_IRON, Player};

/// `ACTOR_BG_HAKA_TRAP` (`actor_table.h`: 0x00BC).
pub const ACTOR_BG_HAKA_TRAP: i16 = 0x00BC;

/// `Bg_Haka_Trap_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_HAKA_TRAP, name: "Bg_Haka_Trap", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `BgHakaTrapType`.
pub const GUILLOTINE: usize = 0;
pub const SPIKED_CRUSHER: usize = 1;
pub const SPIKED_WALL_EAST: usize = 2;
pub const SPIKED_WALL_WEST: usize = 3;
pub const FAN_BLADE: usize = 4;
pub const GUILLOTINE_FAST: usize = 5;

pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[(0, "a guillotine"), (1, "a spiked crusher"), (2, "the east spiked wall"), (3, "the west spiked wall"), (4, "a fan"), (5, "a fast guillotine")]),
    "which machine",
);

/// Bg_Haka_Trap's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sDLists`.
const DLS: [&str; 5] = ["gShadowTempleGuillotineDL", "gShadowTempleSpikedCrusherDL", "gShadowTempleSpikedWallEastDL", "gShadowTempleSpikedWallWestDL", "gShadowTempleFanBladeDL"];

/// `sCylinderInit`: the blade or the spikes.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_METAL,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_PLAYER,
        oc_flags2: OC2_TYPE_2,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 30, height: 90, y_shift: 0, pos: [0, 0, 0] },
};

/// `sSpikedWallTrisElementsInit`: a wall's wood, in model units, for fire.
pub const SPIKED_WALL_TRIS: [ColliderTrisElementInit; 2] = [
    ColliderTrisElementInit { info: target_element(0x0002_0000, ACELEM_ON), vtx: [Vec3::new(1800.0, 1200.0, 0.0), Vec3::new(-1800.0, 1200.0, 0.0), Vec3::new(-1800.0, 0.0, 0.0)] },
    ColliderTrisElementInit { info: target_element(0x0002_0000, ACELEM_ON), vtx: [Vec3::new(1800.0, 1200.0, 0.0), Vec3::new(-1800.0, 0.0, 0.0), Vec3::new(1800.0, 0.0, 0.0)] },
];
/// `sSpikedWallTrisInit`.
const SPIKED_WALL_TRIS_INIT: ColliderInit = ColliderInit { shape: COLSHAPE_TRIS, ..TARGET_BASE };

/// `sColChkInfoInit`.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit = CollisionCheckInfoInit { health: 0, cyl_radius: 80, cyl_height: 100, mass: MASS_IMMOVABLE };

const COL_BODY: u8 = 0;
const COL_SPIKES: u8 = 1;

/// `BGHAKATRAP_SPIKEDWALL_*`.
const HITEAST: u32 = 1 << 0;
const HITWEST: u32 = 1 << 1;
const CRUSH_PLAYER: u32 = 4;

/// The fan's full speed.
pub const FAN_SPEED: i16 = 0x3A00;

/// The overlay's statics.
#[derive(Default)]
pub struct Statics {
    /// `sIsSpikeWallBurning`.
    pub is_spike_wall_burning: bool,
    /// `sSpikedCrusherFlip`.
    pub spiked_crusher_flip: bool,
    /// `sSpikedWallFlags`.
    pub spiked_wall_flags: u32,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `BgHakaTrap_Guillotine_Fall`, `_Lift`.
    GuillotineFall,
    GuillotineLift,
    /// `BgHakaTrap_SpikedCrusher_Fall`, `_Lift`.
    CrusherFall,
    CrusherLift,
    /// `BgHakaTrap_SpikedWall_CloseIn`, `_Burn`.
    WallCloseIn,
    WallBurn,
    /// `BgHakaTrap_FanBlade_Idle`, `_ToggleFanGust`, `_FullGust`.
    FanIdle,
    FanToggleGust,
    FanFullGust,
}

pub struct BgHakaTrap {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `actor.params` past the init (a fast guillotine's 0).
    pub ty: usize,
    /// `timer`: frames; the fan's gust, 1 winding down, 0 up.
    pub timer: i16,
    pub is_guillotine_fast: bool,
    pub is_spiked_crusher_stationary: bool,
    pub spiked_crusher_step_y: f32,
    pub chain_lift_sfx_pos: Vec3,
    pub collider_cylinder: ColliderCylinder,
    pub spikes_collider: ColliderTris,
}

/// How fast a fan at `angular_velocity` blows Link `z` before it.
pub fn gust_speed(z: f32, angular_velocity: i16) -> f32 {
    ((500.0 - z) * 0.06 + 5.0) * angular_velocity as f32 * (1.0 / 0x3A00 as f32) * (2.0 / 3.0)
}

impl BgHakaTrap {
    fn statics(play: &mut PlayState) -> &mut Statics {
        play.overlay_static::<Statics>(ACTOR_BG_HAKA_TRAP)
    }

    /// `BgHakaTrap_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.col_chk_info.set_info(None, &COL_CHK_INFO_INIT);
        let ty = TYPE.get(actor.params) as usize;
        let mut this = BgHakaTrap {
            actor,
            bg: BG_ACTOR_MAX,
            action: Action::FanIdle,
            ty: if ty == GUILLOTINE_FAST { GUILLOTINE } else { ty },
            timer: 40,
            is_guillotine_fast: ty == GUILLOTINE_FAST,
            is_spiked_crusher_stationary: false,
            spiked_crusher_step_y: 0.0,
            chain_lift_sfx_pos: Vec3::ZERO,
            collider_cylinder: ColliderCylinder::new(&CYLINDER_INIT),
            spikes_collider: ColliderTris::new(&SPIKED_WALL_TRIS_INIT, &SPIKED_WALL_TRIS),
        };
        let (a, dim) = (&mut this.actor, &mut this.collider_cylinder.dim);
        let col = match this.ty {
            FAN_BLADE => {
                a.culling_volume_scale = 500.0;
                None
            }
            GUILLOTINE => {
                this.timer = 20;
                dim.y_shift = 10;
                a.velocity.y = 0.1;
                this.action = Action::GuillotineFall;
                None
            }
            SPIKED_CRUSHER => {
                a.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                this.timer = 30;
                let s = Self::statics(play);
                this.action = if s.spiked_crusher_flip {
                    Action::CrusherLift
                } else {
                    a.velocity.y = 0.5;
                    Action::CrusherFall
                };
                s.spiked_crusher_flip = !s.spiked_crusher_flip;
                // Its lowest: its spikes 25 into the floor.
                a.floor_height = a.home_pos.y - (200.0 + 25.0);
                this.spiked_crusher_step_y = (a.floor_height + 50.0) - 25.0;
                dim.radius = 10;
                dim.height = 40;
                Some("gShadowTempleSpikedCrusherCol")
            }
            _ => {
                a.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                let east = this.ty == SPIKED_WALL_EAST;
                a.home_pos.x += if east { -200.0 } else { 200.0 };
                dim.radius = 18;
                dim.height = 115;
                let e = &mut this.collider_cylinder.info;
                e.at_elem_flags &= !ATELEM_SFX_NORMAL;
                e.at_elem_flags |= ATELEM_SFX_WOOD;
                this.action = Action::WallCloseIn;
                Some(if east { "gShadowTempleSpikedWallEastCol" } else { "gShadowTempleSpikedWallWestCol" })
            }
        };
        if let Some(col) = col {
            this.bg = set_bg_actor(play, &this.actor, OBJECT, col, DYNA_TRANSFORM_POS);
        }
        Box::new(this)
    }

    /// `DECR(timer)`.
    fn decr(&mut self) -> i16 {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.timer
    }

    /// `BgHakaTrap_UpdateBodyColliderPos`: the cylinder along the blade or the wall to Link.
    fn update_body_collider_pos(&mut self, play: &PlayState) {
        let mut off = self.actor.world_to_actor_coords(player_pos(play));
        let z_sign = if off.z >= 0.0 { 1.0 } else { -1.0 };
        if self.ty == GUILLOTINE {
            off.x = off.x.clamp(-50.0, 50.0);
            off.z = z_sign * -15.0;
        } else {
            off.x = -off.x.clamp(-162.0, 162.0);
            off.z = z_sign * 15.0;
        }
        let (sin, cos) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let (at, pos) = (self.actor.world_pos, &mut self.collider_cylinder.dim.pos);
        pos[0] = (at.x + off.x * cos + off.z * sin) as i16;
        pos[2] = (at.z + off.x * sin + off.z * cos) as i16;
    }

    /// `BgHakaTrap_SpikedWall_CloseIn`.
    fn wall_close_in(&mut self, play: &mut PlayState) {
        if !Self::statics(play).is_spike_wall_burning && !play.player_in_cs_mode() {
            if !step_to_f(&mut self.actor.world_pos.x, self.actor.home_pos.x, 0.5) {
                self.actor.play_sfx_flagged(NA_SE_EV_TRAP_OBJ_SLIDE - SFX_FLAG);
            } else {
                Self::statics(play).spiked_wall_flags |= if self.ty == SPIKED_WALL_EAST { HITEAST } else { HITWEST };
            }
        }
        self.update_body_collider_pos(play);
        if self.spikes_collider.base.ac_flags & AC_HIT != 0 {
            self.timer = 20;
            Self::statics(play).is_spike_wall_burning = true;
            self.action = Action::WallBurn;
        } else if Self::statics(play).spiked_wall_flags == (HITEAST | HITWEST) {
            Self::statics(play).spiked_wall_flags = CRUSH_PLAYER;
            if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                p.bg_check_flags |= BGCHECKFLAG_CRUSHED;
            }
        }
    }

    /// `BgHakaTrap_SpikedWall_Burn`.
    fn wall_burn(&mut self, play: &mut PlayState) {
        let left = self.decr();
        self.actor.play_sfx_flagged(NA_SE_EV_BURN_OUT - SFX_FLAG);
        let at = self.actor.world_pos;
        for _ in 0..2 {
            let x = (if self.ty == SPIKED_WALL_EAST { -30.0 } else { 30.0 }) * play.rand.zero_one() + at.x;
            let y = play.rand.zero_one() * 10.0 + at.y + 30.0;
            let z = play.rand.centered_float(320.0) + at.z;
            play.with_ss(|s| s.dead_db_spawn(Vec3::new(x, y, z), Vec3::ZERO, Vec3::ZERO, 130, 20, [255, 255, 150, 170], [255, 0, 0], 1, 9, 0));
        }
        if left == 0 {
            Self::statics(play).is_spike_wall_burning = false;
            self.actor.kill();
        }
    }

    /// `BgHakaTrap_Guillotine_Fall`.
    fn guillotine_fall(&mut self, play: &mut PlayState) {
        let fast = self.is_guillotine_fast;
        self.actor.velocity.y *= if fast { 3.0 } else { 2.0 };
        let timer = self.decr();
        let is_done_falling = step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y - 185.0, self.actor.velocity.y);
        if timer == if fast { 13 } else { 10 } {
            audio_play_actor_sfx2(play, NA_SE_EV_GUILLOTINE_BOUND);
        }
        if timer == 0 {
            self.actor.velocity.y = 0.0;
            self.timer = if fast { 10 } else { 40 };
            audio_play_actor_sfx2(play, NA_SE_EV_GUILLOTINE_UP);
            self.action = Action::GuillotineLift;
        }
        self.update_body_collider_pos(play);
        if !is_done_falling {
            play.collision_check_set_at(&self.actor, COL_BODY, &mut self.collider_cylinder);
        }
    }

    /// `BgHakaTrap_Guillotine_Lift`.
    fn guillotine_lift(&mut self, play: &mut PlayState) {
        let timer = self.decr();
        let home = self.actor.home_pos.y;
        let y = &mut self.actor.world_pos.y;
        if self.is_guillotine_fast {
            step_to_f(y, home, 27.0);
        } else {
            if timer > 20 {
                step_to_f(y, home - 90.0, 9.0);
            } else {
                step_to_f(y, home, 4.5);
            }
            if timer == 20 {
                audio_play_actor_sfx2(play, NA_SE_EV_GUILLOTINE_UP);
            }
        }
        if timer == 0 {
            self.timer = 20;
            self.actor.world_pos.y = home;
            self.actor.velocity.y = 0.1;
            self.action = Action::GuillotineFall;
        }
        self.update_body_collider_pos(play);
    }

    /// `BgHakaTrap_SpikedCrusher_Fall`: to the floor or what's under its middle or its edges.
    fn crusher_fall(&mut self, play: &mut PlayState) {
        self.actor.velocity.y *= 1.6;
        let left = self.decr();
        let mut floor_height = self.actor.floor_height;
        for x in [90.0, 0.0, -90.0] {
            let y = play.col.entity_raycast_down_actor(self.actor.world_pos + Vec3::new(x, 1.0 + 25.0, 0.0), self.bg).0 - 25.0;
            floor_height = floor_height.max(y);
        }
        if step_to_f(&mut self.actor.world_pos.y, floor_height, self.actor.velocity.y) {
            if self.actor.velocity.y > 0.01 {
                audio_play_actor_sfx2(play, NA_SE_EV_TRAP_BOUND);
            }
            self.actor.velocity.y = 0.0;
        }
        if self.actor.velocity.y >= 0.01 {
            self.actor.play_sfx_flagged(NA_SE_EV_CHINETRAP_DOWN - SFX_FLAG);
        }
        if left == 0 {
            self.actor.velocity.y = 0.0;
            self.timer = 30;
            self.spiked_crusher_step_y = ((self.actor.world_pos.y as i32 as i16) as f32 + 50.0).min(self.actor.home_pos.y);
            self.action = Action::CrusherLift;
        }
    }

    /// `BgHakaTrap_SpikedCrusher_Lift`.
    fn crusher_lift(&mut self) {
        let (to, step) = if self.decr() > 20 { (self.spiked_crusher_step_y, 15.0) } else { (self.actor.home_pos.y, 20.0) };
        self.is_spiked_crusher_stationary = step_to_f(&mut self.actor.world_pos.y, to, step);
        if self.timer == 0 {
            self.timer = 30;
            self.actor.world_pos.y = self.actor.home_pos.y;
            self.actor.velocity.y = 0.5;
            self.action = Action::CrusherFall;
        }
    }

    /// `BgHakaTrap_PushPlayer`.
    fn push_player(&self, play: &mut PlayState) {
        let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) else { return };
        let off = self.actor.world_to_actor_coords(p.actor.world_pos);
        if off.x.abs() < 70.0 && off.y.abs() < 100.0 && off.z < 500.0 && p.current_boots != PLAYER_BOOTS_IRON {
            p.pushed_speed = gust_speed(off.z, self.actor.world_rot.z);
            p.pushed_yaw = self.actor.shape_rot.y;
        }
    }

    /// `BgHakaTrap_FanBlade_ToggleFanGust`: `world.rot.z` its speed.
    fn fan_toggle_gust(&mut self, play: &mut PlayState) {
        let r = &mut self.actor.world_rot.z;
        let step = (*r as f32 * 0.03 + 5.0) as i16;
        if self.timer != 0 {
            if scaled_step_to_s(r, 0, step) {
                self.timer = 40;
                self.action = Action::FanIdle;
            }
        } else if scaled_step_to_s(r, FAN_SPEED, step) {
            self.timer = 100;
            self.action = Action::FanFullGust;
        }
        self.actor.shape_rot.z = self.actor.shape_rot.z.wrapping_add(self.actor.world_rot.z);
        if self.actor.world_rot.z > 0x1800 {
            self.actor.play_sfx_flagged(NA_SE_EV_WIND_TRAP - SFX_FLAG);
        }
        self.push_player(play);
    }

    /// `BgHakaTrap_FanBlade_FullGust`.
    fn fan_full_gust(&mut self, play: &mut PlayState) {
        let left = self.decr();
        self.actor.play_sfx_flagged(NA_SE_EV_WIND_TRAP - SFX_FLAG);
        if left == 0 {
            // Winding down.
            self.timer = 1;
            self.action = Action::FanToggleGust;
        }
        self.actor.shape_rot.z = self.actor.shape_rot.z.wrapping_add(self.actor.world_rot.z);
        self.push_player(play);
    }
}

impl ActorImpl for BgHakaTrap {
    actor_base!();

    /// `BgHakaTrap_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
        if let Some(h) = play.cur_actor {
            play.audio.stop_sfx_by_pos(SfxPos::ActorVec(h, 0));
        }
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `BgHakaTrap_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::GuillotineFall => self.guillotine_fall(play),
            Action::GuillotineLift => self.guillotine_lift(play),
            Action::CrusherFall => self.crusher_fall(play),
            Action::CrusherLift => self.crusher_lift(),
            Action::WallCloseIn => self.wall_close_in(play),
            Action::WallBurn => self.wall_burn(play),
            Action::FanIdle => {
                // At 0 the timer tells the fan to speed up.
                if self.decr() == 0 {
                    self.action = Action::FanToggleGust;
                }
            }
            Action::FanToggleGust => self.fan_toggle_gust(play),
            Action::FanFullGust => self.fan_full_gust(play),
        }
        // @bug (game): the crusher's cylinder is set for nothing: only what's under it is hurt, by its
        // collision.
        if self.ty == FAN_BLADE || self.ty == SPIKED_CRUSHER {
            return;
        }
        self.collider_cylinder.dim.pos[1] = self.actor.world_pos.y as i16;
        if self.ty == GUILLOTINE {
            play.collision_check_set_ac(&self.actor, COL_BODY, &mut self.collider_cylinder);
            play.collision_check_set_oc(&self.actor, COL_BODY, &mut self.collider_cylinder);
        } else {
            if self.action == Action::WallCloseIn {
                play.collision_check_set_ac(&self.actor, COL_SPIKES, &mut self.spikes_collider);
            }
            play.collision_check_set_at(&self.actor, COL_BODY, &mut self.collider_cylinder);
        }
    }

    /// `BgHakaTrap_SpikedWall_UpdateCollider`, in its draw.
    fn draw_update(&mut self, _play: &mut PlayState) {
        if self.action == Action::WallCloseIn {
            let m = model_matrix(&self.actor);
            let v = |e: usize, i: usize| m.transform_point3(SPIKED_WALL_TRIS[e].vtx[i]);
            self.spikes_collider.set_vertices(0, v(0, 0), v(0, 1), v(0, 2));
            self.spikes_collider.set_vertices(1, v(0, 0), v(0, 2), v(1, 2));
        }
    }

    /// `BgHakaTrap_Draw`'s chain, as the crusher's drawn up.
    fn draw_sfx(&mut self, play: &mut PlayState) {
        if self.action == Action::CrusherLift
            && !self.is_spiked_crusher_stationary
            && let Some(h) = play.cur_actor
        {
            self.chain_lift_sfx_pos = oot_game::target::project_pos(play.view_proj, self.actor.world_pos + Vec3::Y * 110.0).0;
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, 0), NA_SE_EV_BRIDGE_CLOSE - SFX_FLAG);
        }
    }
    fn sfx_pos(&self, _i: u8) -> Vec3 {
        self.chain_lift_sfx_pos
    }

    /// `BgHakaTrap_Draw`: a burning wall in black fog.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        draw_opa(out, OBJECT, DLS[self.ty.min(4)], rs);
        if self.action == Action::WallBurn
            && let Some(c) = out.opa.last_mut()
        {
            c.params.fog = Some(black_fog(self.timer + 20));
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_BODY => Some(ColliderMut::Cylinder(&mut self.collider_cylinder)),
            COL_SPIKES => Some(ColliderMut::Tris(&mut self.spikes_collider)),
            _ => None,
        }
    }
}
