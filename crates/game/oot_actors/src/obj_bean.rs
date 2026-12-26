//! `Obj_Bean` (`ovl_Obj_Bean/z_obj_bean.c`): the soft soil a magic bean is planted in, the plant a
//! child waters, and the beanstalk lift an adult rides from it.
//!
//! - A child with no bean planted: the patch of soil, its talk offered within 40 for the magic bean
//!   (text 0x2F). Given one, it sets its switch flag, and 60 frames later the seedling grows
//!   (`func_80B8FEAC`) and settles.
//! - A child with one planted: the seedling, its leaves still (40 to 52 frames) and shaken (30 to 34)
//!   by turns. In the Song of Storms' rain (the cutscene flag 5) with Link within 50, it shoots up 80
//!   on its stalk (one-point 2210), lets three fairies out (`ITEM00_FLEXIBLE`; once while it's loaded)
//!   and sinks back.
//! - An adult with it planted: the lift, swaying (`ObjBean_UpdatePosition`). Link on it, it flies its
//!   path, a point at a time, slowed by each turn; at the end it goes back to the first point and
//!   waits for him to step off. The camera is `CAM_SET_BEAN_GENERIC` (`CAM_SET_BEAN_LOST_WOODS` there)
//!   while he's on it. A horse within 100 tramples it: 36 pieces, and it's back 100 frames after the
//!   horse and Link have gone.
//!
//! The whole overlay is ported (GAME-20); left out: the debug register that shows it planted
//! (`mREG(1)`).
//!
//! `@bug (game)`: a trampled lift's collision is turned back on while it regrows whether or not the
//! horse is still there: both branches of `func_80B90A34` enable it.
//!
//! Params: `switchFlag` bits 0 to 5 (set once a bean is planted: a child's plant waits for water,
//! an adult's lift is there; clear, an adult's is gone); `path` bits 8 to 12 (the adult's lift's
//! path; 0x1F: none, killed; under 3 points: killed). `home.rot.z & 3`: the lift's speed
//! (`sBeanSpeeds`: 0 and 3 slow, 1 fast, 2 fastest); rot.z is zeroed at init.
//! Flags: reads switch flag `switchFlag`, and sets it as a bean is planted; reads the cutscene's flag 5
//! (`CutsceneFlags_Get`: the rain).

use eng_collision::dyna::{BG_ACTOR_MAX, DPM_ROTATE, DYNA_TRANSFORM_POS};
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, scaled_step_to_s, sin_s, step_to_f, step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_IGNORE_POINT_LIGHTS, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source, TextLine};
use oot_game::audio::sfx::{NA_SE_EV_BUTTERFRY_TO_FAIRY, NA_SE_PL_PLANT_GROW_UP, NA_SE_PL_PLANT_MOVE, NA_SE_PL_PLANT_TALLER, NA_SE_SY_TRE_BOX_APPEAR, SFX_FLAG};
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_BEAN_GENERIC, CAM_SET_BEAN_LOST_WOODS, CAM_SET_NORMAL0};
use oot_game::collision_check::*;
use oot_game::effect::kakera::{KAKERA_COLOR_NONE, OBJECT_GAMEPLAY_KEEP};
use oot_game::horse::ACTOR_EN_HORSE;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::shadow::ShadowDraw;
use oot_game::sys_matrix::binang_to_rad;

use crate::bg_hidan::{player_above, player_on_top};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::en_item00::{ITEM00_FLEXIBLE, item_drop_collectible};

/// `ACTOR_OBJ_BEAN` (`actor_table.h`: 0x0126).
pub const ACTOR_OBJ_BEAN: i16 = 0x0126;
pub const OBJECT: &str = "object_mamenoki";

/// `Obj_Bean_Profile`: `ACTORCAT_BG`, `ACTOR_FLAG_IGNORE_POINT_LIGHTS`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_OBJ_BEAN, name: "Obj_Bean", category: ACTORCAT_BG, flags: ACTOR_FLAG_IGNORE_POINT_LIGHTS, object: OBJECT, schema: &SCHEMA };

/// `PARAMS_GET_U(params, 0, 6)`: the switch flag.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set once a bean is planted (an adult's lift there only then)");
/// `PARAMS_GET_U(params, 8, 5)`: the adult's lift's path.
pub const PATH: Field = Field::params("path", 8, 5, Kind::PathIndex, "the adult's beanstalk lift's path (0x1F: none, killed; under 3 points: killed)");
/// `home.rot.z & 3` (`unk_1F6`): an index into `sBeanSpeeds`.
pub const SPEED: Field = Field::rot(
    "home.rot.z & 3",
    Source::RotZ,
    0,
    2,
    Kind::Named(&[(0, "slow (3, 0.3)"), (1, "fast (10, 0.5)"), (2, "fastest (30, 0.5)"), (3, "slow (3, 0.3)")]),
    "the adult's lift's speed and acceleration (`sBeanSpeeds`)",
);

/// Obj_Bean's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, PATH, SPEED],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as a bean is planted"), FlagUse::new(Flag::Other("CutsceneFlags_Get(play, 5)")).reads().note("the Song of Storms' rain: with Link within 50, the plant grows")],
    todo: false,
    objects: &[],
    texts: &[TextLine::new(0x002F).cond("no bean planted yet").note("the soft soil")],
};

/// `BEAN_STATE_*`.
pub const BEAN_STATE_DRAW_LEAVES: u8 = 1 << 0;
pub const BEAN_STATE_DRAW_SOIL: u8 = 1 << 1;
pub const BEAN_STATE_DRAW_PLANT: u8 = 1 << 2;
pub const BEAN_STATE_DRAW_STALK: u8 = 1 << 3;
pub const BEAN_STATE_COLLIDER_SET: u8 = 1 << 4;
pub const BEAN_STATE_DYNAPOLY_SET: u8 = 1 << 5;
pub const BEAN_STATE_BEEN_WATERED: u8 = 1 << 6;
pub const BEAN_STATE_PLAYER_ON_TOP: u8 = 1 << 7;

/// `EXCH_ITEM_MAGIC_BEAN` (`item.h`: 4).
pub const EXCH_ITEM_MAGIC_BEAN: u8 = 0x04;
/// The soft soil's text (`dyna.actor.textId`).
pub const TEXT_SOFT_SOIL: u16 = 0x2F;

/// `SCENE_LOST_WOODS` (`scene_table.h`).
const SCENE_LOST_WOODS: u16 = 0x5B;

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 64, height: 30, y_shift: -31, pos: [0, 0, 0] },
};

/// `sBeanSpeeds`: the velocity and the acceleration.
pub const BEAN_SPEEDS: [(f32, f32); 4] = [(3.0, 0.3), (10.0, 0.5), (30.0, 0.5), (3.0, 0.3)];

/// The overlay's static: `D_80B90E30`, the plant the rain is growing.
#[derive(Debug, Default)]
pub struct Statics {
    pub growing: Option<ActorHandle>,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `ObjBean_WaitForBean`.
    WaitForBean,
    /// `func_80B8FE3C`: Link looks at the soft soil.
    Planted,
    /// `func_80B8FEAC`: the leaves grow.
    LeavesGrow,
    /// `func_80B8FF8C`, `func_80B90050`: they flatten out, and settle.
    LeavesFlatten,
    LeavesSettle,
    /// `ObjBean_WaitForWater`, `ObjBean_GrowWaterPhase1` to `5`.
    WaitForWater,
    GrowWaterPhase1,
    GrowWaterPhase2,
    GrowWaterPhase3,
    GrowWaterPhase4,
    GrowWaterPhase5,
    /// `ObjBean_WaitForPlayer`, `ObjBean_Fly`, `ObjBean_WaitForStepOff`.
    WaitForPlayer,
    Fly,
    WaitForStepOff,
    /// `func_80B90918`, `func_80B909B0`, `func_80B90A34`: trampled; gone; growing back.
    Trampled,
    Gone,
    GrowBack,
}

/// `transformFunc`: what the leaves do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaves {
    /// NULL.
    None,
    Still,
    Shake,
    ShakeFast,
    Grow,
    Flatten,
    Grown,
}

pub struct ObjBean {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub collider: ColliderCylinder,
    pub timer: i16,
    /// `unk_1B6`: the lift's three swaying angles; the planting's leaves' angle and swing.
    pub unk_1b6: [i16; 3],
    pub transform_func: Leaves,
    /// `unk_1C0`: the leaves' timer.
    pub unk_1c0: i16,
    /// `unk_1C2` to `unk_1C6`: the leaves' swing, its target and its step.
    pub unk_1c2: i16,
    pub unk_1c4: i16,
    pub unk_1c6: i16,
    /// `unk_1C8` to `unk_1CC`: their angle's speed, its target and its step; `unk_1CE` the angle.
    pub unk_1c8: i16,
    pub unk_1ca: i16,
    pub unk_1cc: i16,
    pub unk_1ce: i16,
    pub leaf_rot_factor: i16,
    pub stalk_size_multiplier: f32,
    /// Where the lift is on its path.
    pub path_points: Vec3,
    /// `unk_1E4`: how far it sways.
    pub unk_1e4: f32,
    pub pos_offset_x: f32,
    pub pos_offset_z: f32,
    pub path_count: i16,
    pub current_point_index: i16,
    pub next_point_index: i16,
    /// `unk_1F6`: its speed, an index into `BEAN_SPEEDS`.
    pub unk_1f6: u8,
    pub state_flags: u8,
}

impl ObjBean {
    /// The switch flag: `PARAMS_GET_U(params, 0, 6)`.
    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.get(self.actor.params) as i32
    }

    /// `ObjBean_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain: ICHAIN_VEC3F_DIV1000(scale, 100); cullingVolumeDistance 2000,
        // cullingVolumeScale 200, cullingVolumeDownward 1600.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 2000.0;
        actor.culling_volume_scale = 200.0;
        actor.culling_volume_downward = 1600.0;
        let mut this = Box::new(ObjBean {
            actor,
            bg: BG_ACTOR_MAX,
            action: Action::WaitForBean,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            timer: 0,
            unk_1b6: [0; 3],
            transform_func: Leaves::None,
            unk_1c0: 0,
            unk_1c2: 0,
            unk_1c4: 0,
            unk_1c6: 0,
            unk_1c8: 0,
            unk_1ca: 0,
            unk_1cc: 0,
            unk_1ce: 0,
            leaf_rot_factor: 0,
            stalk_size_multiplier: 0.0,
            path_points: Vec3::ZERO,
            unk_1e4: 0.0,
            pos_offset_x: 0.0,
            pos_offset_z: 0.0,
            path_count: 0,
            current_point_index: 0,
            next_point_index: 0,
            unk_1f6: 0,
            state_flags: 0,
        });
        let planted = play.flags.get_switch(this.switch_flag());
        if play.save.adult {
            if !planted {
                this.actor.kill();
                return this;
            }
            let path = PATH.get(this.actor.params);
            if path == 0x1F {
                log::error!("No path data? (arg_data {:x}H)", this.actor.params); // schema: printed
                this.actor.kill();
                return this;
            }
            if play.setup_path_list().get(path as usize).map_or(0, |p| p.count()) < 3 {
                log::error!("Path data count is invalid (arg_data {:x}H)", this.actor.params); // schema: printed
                this.actor.kill();
                return this;
            }
            this.setup_path_count(play);
            this.setup_path(play);
            this.move_();
            this.setup_wait_for_player();
            // ObjBean_InitDynaPoly.
            this.bg = set_bg_actor(play, &this.actor, OBJECT, "gMagicBeanPlatformCol", DYNA_TRANSFORM_POS | DPM_ROTATE);
            this.state_flags |= BEAN_STATE_DYNAPOLY_SET;
            // ObjBean_InitCollider.
            this.collider.update(&this.actor);
            this.state_flags |= BEAN_STATE_COLLIDER_SET;
            this.actor.shape_init(0.0, ShadowDraw::Circle, 8.8);
            this.find_floor(play);
            this.unk_1f6 = SPEED.get(this.actor.home_rot.z) as u8;
        } else if planted {
            this.setup_wait_for_water(play);
        } else {
            this.setup_wait_for_bean();
        }
        this.actor.world_rot.z = 0;
        this.actor.home_rot.z = 0;
        this.actor.shape_rot.z = 0;
        log::debug!("(Magic beanstalk lift)(arg_data {:#06x})", this.actor.params); // schema: printed
        this
    }

    /// `ObjBean_FindFloor`.
    fn find_floor(&mut self, play: &PlayState) {
        let mut check_pos = self.actor.world_pos;
        check_pos.y += 29.999998;
        (self.actor.floor_height, self.actor.floor_poly) = play.col.entity_raycast_down_actor(check_pos, self.bg);
    }

    /// `func_80B8EBC8`.
    fn func_80b8ebc8(&mut self) {
        self.unk_1b6 = [0; 3];
        self.unk_1e4 = 0.0;
    }

    /// `ObjBean_UpdatePosition`: the lift's sway.
    fn update_position(&mut self) {
        let u = &mut self.unk_1b6;
        u[0] = u[0].wrapping_add(0xB6);
        u[1] = u[1].wrapping_add(0xFB);
        u[2] = u[2].wrapping_add(0x64);
        let u = *u;
        step_to_f(&mut self.unk_1e4, 2.0, 0.1);
        self.pos_offset_x = (sin_s(u[1].wrapping_mul(3)) + sin_s(u[0].wrapping_mul(3))) * self.unk_1e4;
        self.pos_offset_z = (cos_s(u[1].wrapping_mul(4)) + cos_s(u[0].wrapping_mul(4))) * self.unk_1e4;
        let xz = ((sin_s(u[1].wrapping_mul(8)) * 0.01) + (sin_s(u[2].wrapping_mul(5)) * 0.06) + 1.07) * 0.1;
        self.actor.scale = Vec3::new(xz, ((cos_s(u[2].wrapping_mul(10)) * 0.2) + 1.0) * 0.1, xz);
        self.actor.shape_rot.y = ((sin_s(u[2].wrapping_mul(2)) * 2100.0) + (self.actor.home_rot.y as f32 + (sin_s(u[0].wrapping_mul(3)) * 1000.0))) as i32 as i16;
    }

    /// `func_80B8EDF4`.
    fn func_80b8edf4(&mut self) {
        self.unk_1b6 = [0; 3];
        self.actor.scale = Vec3::ZERO;
    }

    /// `func_80B8EE24`: a trampled lift grows back.
    fn func_80b8ee24(&mut self) {
        self.unk_1b6[0] = self.unk_1b6[0].wrapping_add(0x384).min(0x5FFF);
        self.unk_1b6[1] = self.unk_1b6[1].wrapping_add(0x258).min(0x4000);
        let xz = sin_s(self.unk_1b6[1]) * 0.107_000_01;
        self.actor.scale = Vec3::new(xz, sin_s(self.unk_1b6[0]) * 0.169_705_63, xz);
        step_to_f(&mut self.pos_offset_x, 0.0, 0.1);
        step_to_f(&mut self.pos_offset_z, 0.0, 0.1);
        scaled_step_to_s(&mut self.actor.shape_rot.y, self.actor.home_rot.y, 0x64);
    }

    /// `ObjBean_Move`.
    fn move_(&mut self) {
        self.actor.world_pos = self.path_points + Vec3::new(self.pos_offset_x, 0.0, self.pos_offset_z);
    }

    /// `ObjBean_SetDrawMode`.
    fn set_draw_mode(&mut self, draw_flag: u8) {
        self.state_flags &= !(BEAN_STATE_DRAW_LEAVES | BEAN_STATE_DRAW_PLANT | BEAN_STATE_DRAW_STALK | BEAN_STATE_DRAW_SOIL);
        self.state_flags |= draw_flag;
    }

    /// `ObjBean_SetupPathCount`.
    fn setup_path_count(&mut self, play: &PlayState) {
        self.path_count = play.setup_path_list()[PATH.get(self.actor.params) as usize].count() as i16 - 1;
        self.current_point_index = 0;
        self.next_point_index = 1;
    }

    /// `ObjBean_SetupPath`.
    fn setup_path(&mut self, play: &PlayState) {
        self.path_points = play.setup_path_list()[PATH.get(self.actor.params) as usize].point(0);
    }

    /// `ObjBean_FollowPath`: along the path, a point at a time, its speed cut by each turn's angle
    /// (stopped by a turn back, or by two points in one place).
    fn follow_path(&mut self, play: &PlayState) {
        let (velocity, accel) = BEAN_SPEEDS[self.unk_1f6 as usize];
        step_to_f(&mut self.actor.speed_xz, velocity, accel);
        let path = &play.setup_path_list()[PATH.get(self.actor.params) as usize];
        let next = path.point(self.next_point_index as usize);
        let accel = next - self.path_points;
        let mag = accel.length();
        if self.actor.speed_xz.max(0.5) > mag {
            let current = path.point(self.current_point_index as usize);
            self.path_points = next;
            self.current_point_index = self.next_point_index;
            if self.path_count <= self.current_point_index {
                self.next_point_index = 0;
            } else {
                self.next_point_index += 1;
            }
            let after = path.point(self.next_point_index as usize);
            match cos_out(next - current, after - next) {
                None => self.actor.speed_xz = 0.0,
                Some(cos) => self.actor.speed_xz *= (cos + 1.0) * 0.5,
            }
        } else {
            self.path_points += accel * (self.actor.speed_xz / mag);
        }
    }

    /// `ObjBean_CheckForHorseTrample`: a horse within 100.
    fn check_for_horse_trample(&self, play: &PlayState) -> bool {
        play.actors
            .category(ACTORCAT_BG)
            .iter()
            .filter_map(|&h| play.actors.actor(h))
            .any(|a| a.id == ACTOR_EN_HORSE && a.world_pos.distance_squared(self.actor.world_pos) < 100.0 * 100.0)
    }

    /// `ObjBean_Break`: 36 pieces of a cut shrub's stalk and tip by turns.
    fn break_(&self, play: &mut PlayState) {
        let (wp, moved) = (self.actor.world_pos, self.actor.world_pos - self.actor.prev_pos);
        play.with_ss(|ss| {
            let mut angle = 0_i16;
            for i in 0..36 {
                angle = angle.wrapping_add(0x4E20);
                let dist = ss.rand.zero_one() * 60.0;
                let pos = Vec3::new((sin_s(angle) * dist) + wp.x, wp.y, (cos_s(angle) * dist) + wp.z);
                let velocity = Vec3::new(sin_s(angle) * 3.5, ss.rand.zero_one() * 13.0, cos_s(angle) * 3.5) + moved;
                let scale = (ss.rand.zero_one() * 180.0) as i32 + 30;
                let (gravity, arg5) = if scale < 90 { (-80, if ss.rand.zero_one() < 0.1 { 96 } else { 64 }) } else { (-100, 64) };
                let dl = ["gCuttableShrubStalkDL", "gCuttableShrubTipDL"][i & 1];
                ss.kakera_spawn(pos, velocity, pos, gravity, arg5, 40, 3, 0, scale as i16, 0, 0, (scale >> 3) + 40, KAKERA_COLOR_NONE, OBJECT_GAMEPLAY_KEEP, Some(("gameplay_keep", dl)));
            }
        });
    }

    /// The leaves' scale from an angle: tall and thin to flat and wide.
    fn leaves_scale(&mut self, angle: i16) {
        let xz = cos_s(angle) * 0.122_077_46;
        self.actor.scale = Vec3::new(xz, sin_s(angle) * 0.174_344_67, xz);
    }

    /// `ObjBean_UpdateLeaves`.
    fn update_leaves(&mut self) {
        step_to_s(&mut self.unk_1c2, self.unk_1c4, self.unk_1c6);
        step_to_s(&mut self.unk_1c8, self.unk_1ca, self.unk_1cc);
        self.unk_1ce = self.unk_1ce.wrapping_add(self.unk_1c8);
        self.leaf_rot_factor = (6372.0 - sin_s(self.unk_1ce) * self.unk_1c2 as f32) as i32 as i16;
        self.leaves_scale(self.leaf_rot_factor);
    }

    /// `ObjBean_SetupLeavesStill`.
    fn setup_leaves_still(&mut self, play: &mut PlayState) {
        self.transform_func = Leaves::Still;
        self.unk_1c0 = play.rand.s16_offset(12, 40);
        self.unk_1c4 = play.rand.s16_offset(0xC8, 0x190);
        self.unk_1c6 = 0x14;
        self.unk_1ca = play.rand.s16_offset(0x64, 0x320);
        self.unk_1cc = 0x14;
    }

    /// `ObjBean_SetupShakeLeaves`.
    fn setup_shake_leaves(&mut self, play: &mut PlayState) {
        self.transform_func = Leaves::Shake;
        self.unk_1c0 = play.rand.s16_offset(30, 4);
        self.unk_1c4 = play.rand.s16_offset(0x7D0, 0x3E8);
        self.unk_1c6 = 0xC8;
        self.unk_1ca = play.rand.s16_offset(0x36B0, 0x1770);
        self.unk_1cc = 0xFA0;
        self.leaf_rot_factor = 0x18E4;
    }

    /// `ObjBean_SetupShakeLeavesFast`.
    fn setup_shake_leaves_fast(&mut self) {
        self.transform_func = Leaves::ShakeFast;
        self.unk_1c0 = 0x28;
        self.unk_1c4 = 0xBB8;
        self.unk_1c6 = 0x12C;
        self.unk_1ca = 0x3A98;
        self.unk_1cc = 0xFA0;
        self.leaf_rot_factor = 0x18E4;
    }

    /// `transformFunc`: `ObjBean_LeavesStill`, `_ShakeLeaves`, `_ShakeLeavesFast`, `_Grow`,
    /// `_FlattenLeaves`, `_Grown`.
    fn transform(&mut self, play: &mut PlayState) {
        match self.transform_func {
            Leaves::None => {}
            Leaves::Still => {
                self.unk_1c0 -= 1;
                self.update_leaves();
                if self.unk_1c0 < 0 {
                    self.setup_shake_leaves(play);
                }
            }
            Leaves::Shake => {
                self.unk_1c0 -= 1;
                if self.unk_1c0 == 14 {
                    self.unk_1c4 = play.rand.s16_offset(0xC8, 0x190);
                    self.unk_1ca = play.rand.s16_offset(0x64, 0x1F4);
                    self.unk_1cc = 0x7D0;
                }
                self.update_leaves();
                if self.unk_1c0 < 0 {
                    self.setup_leaves_still(play);
                }
            }
            Leaves::ShakeFast => {
                self.unk_1c0 -= 1;
                if play.rand.zero_one() < 0.1 {
                    self.unk_1c4 = play.rand.s16_offset(0x898, 0x3E8);
                    self.unk_1ca = play.rand.s16_offset(0x2EE0, 0x1F40);
                }
                self.update_leaves();
                if self.unk_1c0 < 0 {
                    // ObjBean_SetupGrow.
                    self.transform_func = Leaves::Grow;
                }
            }
            Leaves::Grow => {
                step_to_s(&mut self.leaf_rot_factor, 0x33E9, 0x168);
                self.leaves_scale(self.leaf_rot_factor);
            }
            Leaves::Flatten => {
                self.leaf_rot_factor -= 0x960;
                self.leaves_scale(self.leaf_rot_factor);
                if self.leaf_rot_factor < 0x18E4 {
                    // ObjBean_SetupGrown.
                    self.transform_func = Leaves::Grown;
                    self.unk_1c2 = 0xBB8;
                    self.unk_1c4 = 0;
                    self.unk_1c6 = 0xC8;
                    self.unk_1c8 = 0x3E80;
                    self.unk_1ca = 0x1F4;
                    self.unk_1cc = 0;
                    self.unk_1c0 = 0x10;
                }
            }
            Leaves::Grown => {
                self.unk_1c0 -= 1;
                if self.unk_1c0 == 6 {
                    self.unk_1cc = 0x7D0;
                }
                self.update_leaves();
                if self.unk_1c2 <= 0 {
                    self.setup_leaves_still(play);
                }
            }
        }
    }

    /// `ObjBean_SetupWaitForBean`: the patch, text 0x2F.
    fn setup_wait_for_bean(&mut self) {
        self.action = Action::WaitForBean;
        self.set_draw_mode(BEAN_STATE_DRAW_LEAVES);
        self.actor.text_id = TEXT_SOFT_SOIL;
    }

    /// `ObjBean_WaitForBean`: its talk offered within 40 for the magic bean; given one, it's planted
    /// (`func_80B8FE00`).
    fn wait_for_bean(&mut self, play: &mut PlayState) {
        if oot_game::npc::process_talk_request(&mut self.actor) {
            if oot_game::npc::get_player_exchange_item_id(play) == EXCH_ITEM_MAGIC_BEAN {
                self.action = Action::Planted;
                self.set_draw_mode(BEAN_STATE_DRAW_LEAVES);
                self.timer = 60;
                play.flags.set_switch(self.switch_flag());
            }
        } else {
            let a = self.actor.clone();
            oot_game::npc::offer_talk_exchange(play, &a, 40.0, EXCH_ITEM_MAGIC_BEAN);
        }
    }

    /// `func_80B8FEAC`: the leaves come up out of the soil.
    fn leaves_grow(&mut self) {
        let s = &mut self.actor.scale;
        let grown = step_to_f(&mut s.y, 0.166_726_63, 0.01) & step_to_f(&mut s.x, 0.035_691_99, 0.00113);
        s.z = s.x;
        if grown {
            if self.timer <= 0 {
                self.func_80b8ff50();
            }
        } else {
            self.timer = 1;
        }
        self.actor.play_sfx_flagged(NA_SE_PL_PLANT_GROW_UP - SFX_FLAG);
    }

    /// `func_80B8FF50`.
    fn func_80b8ff50(&mut self) {
        self.action = Action::LeavesFlatten;
        self.set_draw_mode(BEAN_STATE_DRAW_LEAVES | BEAN_STATE_DRAW_SOIL);
        self.unk_1b6[0] = 0x33E9;
    }

    /// `func_80B8FF8C`, `func_80B90010`.
    fn leaves_flatten(&mut self) {
        self.unk_1b6[0] -= 0x960;
        self.leaves_scale(self.unk_1b6[0]);
        if self.unk_1b6[0] < 0x18E4 {
            self.action = Action::LeavesSettle;
            self.set_draw_mode(BEAN_STATE_DRAW_LEAVES | BEAN_STATE_DRAW_SOIL);
            self.unk_1b6[0] = 0;
            self.unk_1b6[1] = 0xBB8;
        }
    }

    /// `func_80B90050`.
    fn leaves_settle(&mut self, play: &mut PlayState) {
        self.unk_1b6[0] = self.unk_1b6[0].wrapping_add(0x3E80);
        self.unk_1b6[1] -= 0xC8;
        let angle = (6372.0 - sin_s(self.unk_1b6[0]) * self.unk_1b6[1] as f32) as i32 as i16;
        self.leaves_scale(angle);
        if self.unk_1b6[1] < 0 {
            self.setup_wait_for_water(play);
        }
    }

    /// `ObjBean_SetupWaitForWater`.
    fn setup_wait_for_water(&mut self, play: &mut PlayState) {
        self.action = Action::WaitForWater;
        self.set_draw_mode(BEAN_STATE_DRAW_LEAVES | BEAN_STATE_DRAW_SOIL);
        self.actor.scale = Vec3::splat(0.1);
        self.setup_leaves_still(play);
    }

    /// `ObjBean_WaitForWater`: the rain with Link within 50, it grows, with its cutscene.
    fn wait_for_water(&mut self, play: &mut PlayState) {
        self.transform(play);
        let rain = play.flags_get_env(5);
        let growing = play.overlay_static::<Statics>(ACTOR_OBJ_BEAN).growing;
        if self.state_flags & BEAN_STATE_BEEN_WATERED == 0 && rain && growing.is_none() && self.actor.xz_dist_to_player < 50.0 {
            // ObjBean_SetupGrowWaterPhase1.
            self.action = Action::GrowWaterPhase1;
            self.set_draw_mode(BEAN_STATE_DRAW_LEAVES | BEAN_STATE_DRAW_SOIL);
            self.setup_shake_leaves_fast();
            self.timer = 50;
            play.overlay_static::<Statics>(ACTOR_OBJ_BEAN).growing = play.cur_actor;
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(2210, -99, me, CAM_ID_MAIN);
            self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            return;
        }
        if growing.is_some() && growing == play.cur_actor && !rain {
            play.overlay_static::<Statics>(ACTOR_OBJ_BEAN).growing = None;
        }
    }

    /// The stalk's height: how it's turned and how high it stands.
    fn stand_on_stalk(&mut self) {
        self.actor.shape_rot.y = self.actor.home_rot.y.wrapping_add((self.stalk_size_multiplier * 700_000.0) as i32 as i16);
        self.actor.world_pos.y = self.actor.home_pos.y + (self.stalk_size_multiplier * 800.0);
    }

    /// `ObjBean_GrowWaterPhase1` to `5`: shaken fast; up on its stalk for 100 frames; the leaves
    /// flat and the fairies out; down again; settled.
    fn grow_water(&mut self, play: &mut PlayState) {
        self.transform(play);
        let stalk = BEAN_STATE_DRAW_SOIL | BEAN_STATE_DRAW_LEAVES | BEAN_STATE_DRAW_STALK;
        match self.action {
            Action::GrowWaterPhase1 => {
                if self.timer <= 0 {
                    self.action = Action::GrowWaterPhase2;
                    self.set_draw_mode(stalk);
                    self.stalk_size_multiplier = 0.0;
                }
            }
            Action::GrowWaterPhase2 => {
                self.stalk_size_multiplier += 0.001;
                self.stand_on_stalk();
                if self.stalk_size_multiplier >= 0.1 {
                    self.action = Action::GrowWaterPhase3;
                    self.set_draw_mode(stalk);
                    self.timer = 60;
                }
                self.actor.play_sfx_flagged(NA_SE_PL_PLANT_TALLER - SFX_FLAG);
            }
            Action::GrowWaterPhase3 => {
                if self.timer == 40 {
                    // ObjBean_SetupFlattenLeaves.
                    self.transform_func = Leaves::Flatten;
                    self.leaf_rot_factor = 0x33E9;
                } else if self.timer == 30 {
                    if self.state_flags & BEAN_STATE_BEEN_WATERED == 0 {
                        let at = self.actor.world_pos - Vec3::Y * 25.0;
                        for _ in 0..3 {
                            item_drop_collectible(play, at, ITEM00_FLEXIBLE);
                        }
                        self.state_flags |= BEAN_STATE_BEEN_WATERED;
                        audio_play_actor_sfx2(play, NA_SE_EV_BUTTERFRY_TO_FAIRY);
                        play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
                    }
                } else if self.timer <= 0 {
                    self.action = Action::GrowWaterPhase4;
                    self.set_draw_mode(stalk);
                    // ObjBean_SetupGrow.
                    self.transform_func = Leaves::Grow;
                }
            }
            Action::GrowWaterPhase4 => {
                self.stalk_size_multiplier -= 0.001;
                self.stand_on_stalk();
                if self.stalk_size_multiplier <= 0.0 {
                    self.stalk_size_multiplier = 0.0;
                    self.actor.shape_rot.y = self.actor.home_rot.y;
                    self.action = Action::GrowWaterPhase5;
                    self.set_draw_mode(BEAN_STATE_DRAW_LEAVES | BEAN_STATE_DRAW_SOIL);
                    self.timer = 30;
                }
            }
            _ => {
                if self.timer <= 0 {
                    self.func_80b8ff50();
                    self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                }
            }
        }
    }

    /// The ride's camera: `CAM_SET_BEAN_LOST_WOODS` there, else `CAM_SET_BEAN_GENERIC`.
    fn ride_camera(play: &mut PlayState) {
        let setting = if play.scene_id == SCENE_LOST_WOODS { CAM_SET_BEAN_LOST_WOODS } else { CAM_SET_BEAN_GENERIC };
        play.camera_change_setting(CAM_ID_MAIN, setting);
    }

    /// And back to `CAM_SET_NORMAL0` from it.
    fn leave_camera(play: &mut PlayState) {
        if play.camera_mut(CAM_ID_MAIN).is_some_and(|c| c.setting == CAM_SET_BEAN_LOST_WOODS || c.setting == CAM_SET_BEAN_GENERIC) {
            play.camera_change_setting(CAM_ID_MAIN, CAM_SET_NORMAL0);
        }
    }

    /// `ObjBean_SetupWaitForPlayer`.
    fn setup_wait_for_player(&mut self) {
        self.action = Action::WaitForPlayer;
        self.set_draw_mode(BEAN_STATE_DRAW_PLANT);
    }

    /// `ObjBean_WaitForPlayer`.
    fn wait_for_player(&mut self, play: &mut PlayState) {
        if player_on_top(play, self.bg) {
            // ObjBean_SetupFly.
            self.action = Action::Fly;
            self.set_draw_mode(BEAN_STATE_DRAW_PLANT);
            self.actor.speed_xz = 0.0;
            self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            Self::ride_camera(play);
        }
        self.update_position();
    }

    /// `ObjBean_Fly`: at the path's end it's back at the first point, Link left where it was.
    fn fly(&mut self, play: &mut PlayState) {
        self.follow_path(play);
        if self.current_point_index == self.path_count {
            self.setup_path_count(play);
            self.setup_path(play);
            // ObjBean_SetupWaitForStepOff.
            self.action = Action::WaitForStepOff;
            self.set_draw_mode(BEAN_STATE_DRAW_PLANT);
            self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            Self::leave_camera(play);
        } else if player_on_top(play, self.bg) {
            self.actor.play_sfx_flagged(NA_SE_PL_PLANT_MOVE - SFX_FLAG);
            Self::ride_camera(play);
        } else if self.state_flags & BEAN_STATE_PLAYER_ON_TOP != 0 {
            Self::leave_camera(play);
        }
        self.update_position();
    }

    /// `func_80B90918`, `func_80B90970`: once Link's off it, back to the path's start, gone.
    fn trampled(&mut self, play: &mut PlayState) {
        if !player_on_top(play, self.bg) {
            self.setup_path_count(play);
            self.setup_path(play);
            self.move_();
            self.action = Action::Gone;
            self.set_draw_mode(0);
            self.timer = 100;
            self.func_80b8edf4();
        }
    }

    /// `func_80B90A34`.
    fn grow_back(&mut self, play: &mut PlayState) {
        let trampled = self.check_for_horse_trample(play);
        self.func_80b8ee24();
        // @bug (game): the C enables it in both branches of `if (trampled)`.
        play.col.dyna.set_collision_disabled(self.bg, false);
        if self.timer <= 0 && !trampled {
            self.func_80b8ebc8();
            self.setup_wait_for_player();
        }
    }
}

/// `Math3D_CosOut`: the cosine between `a` and `b`; `None` (its true) when either has no length.
fn cos_out(a: Vec3, b: Vec3) -> Option<f32> {
    let mag = a.length() * b.length();
    if mag.abs() < 0.008 {
        return None;
    }
    Some(((a.x * b.x) + (a.y * b.y) + (a.z * b.z)) / mag)
}

impl ActorImpl for ObjBean {
    actor_base!();

    /// `ObjBean_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.state_flags & BEAN_STATE_DYNAPOLY_SET != 0 {
            play.col.dyna.delete_bg_actor(self.bg);
        }
        let me = play.cur_actor;
        let s = play.overlay_static::<Statics>(ACTOR_OBJ_BEAN);
        if s.growing.is_some() && s.growing == me {
            s.growing = None;
        }
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `ObjBean_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.timer > 0 {
            self.timer -= 1;
        }
        match self.action {
            Action::WaitForBean => self.wait_for_bean(play),
            Action::Planted => {
                if self.timer <= 0 {
                    // func_80B8FE6C.
                    self.action = Action::LeavesGrow;
                    self.set_draw_mode(BEAN_STATE_DRAW_LEAVES | BEAN_STATE_DRAW_SOIL);
                    self.actor.scale = Vec3::splat(0.01);
                }
            }
            Action::LeavesGrow => self.leaves_grow(),
            Action::LeavesFlatten => self.leaves_flatten(),
            Action::LeavesSettle => self.leaves_settle(play),
            Action::WaitForWater => self.wait_for_water(play),
            Action::GrowWaterPhase1 | Action::GrowWaterPhase2 | Action::GrowWaterPhase3 | Action::GrowWaterPhase4 | Action::GrowWaterPhase5 => self.grow_water(play),
            Action::WaitForPlayer => self.wait_for_player(play),
            Action::Fly => self.fly(play),
            Action::WaitForStepOff => {
                if !player_above(play, self.bg) {
                    self.setup_wait_for_player();
                }
                self.update_position();
            }
            Action::Trampled => self.trampled(play),
            Action::Gone => {
                if self.check_for_horse_trample(play) {
                    self.timer = 100;
                } else if self.timer <= 0 {
                    // func_80B909F8.
                    self.action = Action::GrowBack;
                    self.set_draw_mode(BEAN_STATE_DRAW_PLANT);
                    self.timer = 30;
                }
            }
            Action::GrowBack => self.grow_back(play),
        }
        if self.state_flags & BEAN_STATE_DRAW_PLANT != 0 {
            self.move_();
            if self.actor.xz_dist_to_player < 150.0 {
                self.collider.dim.radius = (self.actor.scale.x * 640.0 + 0.5) as i16;
                self.collider.update(&self.actor);
                play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
            }
            self.find_floor(play);
            self.actor.shape_shadow_draw = ShadowDraw::Circle;
            self.actor.shape_shadow_scale = self.actor.scale.x * 88.0;
            if self.check_for_horse_trample(play) {
                log::debug!("Horse and beanstalk lift collide!!!");
                self.break_(play);
                play.col.dyna.set_collision_disabled(self.bg, true);
                // func_80B908EC.
                self.action = Action::Trampled;
                self.set_draw_mode(0);
            }
        } else {
            self.actor.shape_shadow_draw = ShadowDraw::None;
        }
        self.actor.set_focus(6.0);
        if self.state_flags & BEAN_STATE_DYNAPOLY_SET != 0 {
            if player_on_top(play, self.bg) {
                self.state_flags |= BEAN_STATE_PLAYER_ON_TOP;
            } else {
                self.state_flags &= !BEAN_STATE_PLAYER_ON_TOP;
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.state_flags as u32];
        rs.values = vec![self.stalk_size_multiplier];
        rs
    }

    /// `ObjBean_Draw`: the seedling or the lift at the actor's matrix; the soft soil
    /// (`ObjBean_DrawSoftSoilSpot`) at its home, by its home's yaw; the stalk
    /// (`ObjBean_DrawBeanstalk`) under it, as tall as it's grown.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let flags = rs.switches.first().copied().unwrap_or(0) as u8;
        if flags & BEAN_STATE_DRAW_SOIL != 0 {
            crate::gfx_draw_dlist_opa(out, OBJECT, "gMagicBeanSeedlingDL", rs);
        }
        if flags & BEAN_STATE_DRAW_PLANT != 0 {
            crate::gfx_draw_dlist_opa(out, OBJECT, "gMagicBeanPlatformDL", rs);
        }
        let mut at = |dl: &str, pos: Vec3, yaw: i16, scale: Vec3| {
            let m = Mat4::from_translation(pos) * Mat4::from_rotation_y(binang_to_rad(yaw)) * Mat4::from_scale(scale);
            out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, dl)), m));
        };
        if flags & BEAN_STATE_DRAW_LEAVES != 0 {
            at("gMagicBeanSoftSoilDL", self.actor.home_pos, self.actor.home_rot.y, Vec3::splat(0.1));
        }
        if flags & BEAN_STATE_DRAW_STALK != 0 {
            at("gMagicBeanStemDL", rs.pos, rs.rot[1], Vec3::new(0.1, rs.values.first().copied().unwrap_or(0.0), 0.1));
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
