//! `Bg_Haka_Zou` (`ovl_Bg_Haka_Zou/z_bg_haka_zou.c`): what a bomb breaks in the Shadow Temple
//! (`object_haka_objects`) and the Bottom of the Well (`object_hakach_objects`).
//!
//! - **0, the great bird statue** (`gShadowTempleBirdStatueCol`/`DL`): bombed (or a bomb flower's
//!   arrow), one-point 3400 shows it burst at its foot, shear off and topple across the river, a
//!   bridge; toppled at init if its switch flag's set.
//! - **1, a wall of skulls** (`gShadowTempleSkullWallCol`/`DL`): it breaks into nine pieces (type 3)
//!   that tumble for 20 frames.
//! - **2, rubble** (`gBotwBombableRubbleCol`/`DL`), in the Well.
//!
//! Only an explosion hits it (0x00000008); it sets its switch flag, and 1 and 2 aren't there with it set.
//!
//! The whole overlay is ported. **@bug (game)**: nothing looks for the floor under the pieces of the
//! wall, so they never bounce (`BGCHECKFLAG_GROUND_TOUCH`): they fall through it.
//!
//! The original's: the Shadow Temple: rooms 5 (0x1E01), 20 (0x1C02) and 21
//! (0x1000); the Bottom of the Well's room 0: 0x0702, 0x0802.
//!
//! Params: `type` bits 0 to 7 (`BgHakaZouType`); `switchFlag` bits 8 to 15.
//! Flags: reads and sets switch flag `switchFlag`.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_collision::math3d::Cylinder16;
use eng_math::{cos_s, scaled_step_to_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::{NA_SE_EV_EXPLOSION, NA_SE_EV_STONE_BOUND, NA_SE_EV_WALL_BROKEN, NA_SE_IT_BOMB_EXPLOSION};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::target_element;
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::haka_objects::*;

/// `ACTOR_BG_HAKA_ZOU` (`actor_table.h`: 0x00BE).
pub const ACTOR_BG_HAKA_ZOU: i16 = 0x00BE;
pub const ONEPOINT_STATUE: i16 = 3400;

/// `Bg_Haka_Zou_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_HAKA_ZOU, name: "Bg_Haka_Zou", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// `BgHakaZouType`.
pub const GIANT_BIRD_STATUE: i16 = 0;
pub const BOMBABLE_SKULL_WALL: i16 = 1;
pub const BOMBABLE_RUBBLE: i16 = 2;
pub const SKULL_WALL_RUBBLE: i16 = 3;

pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[(0, "the great bird statue"), (1, "a wall of skulls"), (2, "rubble (the Well's)"), (3, "a piece of the wall (spawned by it)")]),
    "what breaks",
);
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "set as it's bombed; set at init, it's already done");

/// Bg_Haka_Zou's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set by the blast; set at init, the statue lies across the river, the wall and the rubble are gone")],
    todo: false,
    objects: &[ObjectNeed::new(OBJECT).when("type", &[0, 1, 3]), ObjectNeed::new(OBJECT_WELL).when("type", &[2])],
    texts: &[],
};

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit =
    ColliderCylinderInit { base: TARGET_BASE, info: target_element(0x0000_0008, ACELEM_ON), dim: Cylinder16 { radius: 5, height: 60, y_shift: 0, pos: [0, 0, 0] } };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `BgHakaZou_WaitForObject`.
    WaitForObject,
    /// `BgHakaZou_CrumbleSkullWall`.
    CrumbleSkullWall,
    /// `BgHakaZou_WaitForHit`.
    WaitForHit,
    /// `BgHakaZou_IdleKill`.
    IdleKill,
    /// `BgHakaZou_BirdStatueAnim_Explode`, `_Shear`, `_Topple`, `_Settle`.
    Explode,
    Shear,
    Topple,
    Settle,
    /// `BgHakaZou_DoNothing`.
    DoNothing,
}

pub struct BgHakaZou {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `actor.params` past the init.
    pub ty: i16,
    pub switch_flag: i32,
    pub timer: i16,
    pub required_object_slot: Option<usize>,
    pub collider: ColliderCylinder,
    /// `actor.draw`.
    pub drawn: bool,
}

/// Half the time 1, half -1.
fn either_way(play: &mut PlayState) -> i16 {
    if play.rand.zero_one() < 0.5 { -1 } else { 1 }
}

impl BgHakaZou {
    /// `BgHakaZou_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.gravity = -1.0;
        actor.scale = Vec3::splat(0.1);
        let ty = TYPE.get(actor.params);
        let switch_flag = SWITCH_FLAG.value(actor.params);
        let mut collider = ColliderCylinder::new(&CYLINDER_INIT);
        let mut timer = 0;
        if ty == SKULL_WALL_RUBBLE {
            actor.scale = Vec3::splat((play.rand.zero_one() * 0.005) + 0.025);
            actor.speed_xz = play.rand.zero_one();
            let yaw = actor.shape_rot.y.wrapping_mul(either_way(play)) as f32;
            actor.world_rot.y = (yaw + play.rand.centered_float(0x1000 as f32)) as i32 as i16;
            timer = 20;
            actor.world_rot.x = play.rand.s16_offset(0x100, 0x300) * either_way(play);
            actor.world_rot.z = play.rand.s16_offset(0x400, 0x800) * either_way(play);
        } else {
            collider.update(&actor);
            if ty == GIANT_BIRD_STATUE {
                actor.culling_volume_distance = 2000.0;
                actor.culling_volume_scale = 3000.0;
                actor.culling_volume_downward = 3000.0;
            }
        }
        let required_object_slot = play.object_ctx.get_index(if ty == BOMBABLE_RUBBLE { OBJECT_HAKACH_OBJECTS } else { OBJECT_HAKA_OBJECTS });
        if required_object_slot.is_none() {
            actor.kill();
        } else if ty != SKULL_WALL_RUBBLE && play.flags.get_switch(switch_flag) {
            if ty != GIANT_BIRD_STATUE {
                actor.kill();
            } else {
                actor.shape_rot.x = -0x4000;
                actor.world_pos.z -= 80.0;
                actor.world_pos.y -= 40.0 + 14.0;
            }
        }
        Box::new(BgHakaZou { actor, bg: BG_ACTOR_MAX, action: Action::WaitForObject, ty, switch_flag, timer, required_object_slot, collider, drawn: false })
    }

    /// `DECR(timer)`.
    fn decr(&mut self) -> i16 {
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.timer
    }

    /// `func_800286CC` at `pos`, still.
    fn dust(play: &mut PlayState, pos: Vec3, scale: i16, scale_step: i16) {
        play.with_ss(|s| s.func_800286cc(pos, Vec3::ZERO, Vec3::ZERO, scale, scale_step));
    }

    /// `func_808828F4`: dust from the statue's foot.
    fn func_808828f4(&self, play: &mut PlayState) {
        let at = self.actor.world_pos;
        for i in 0..2 {
            let spread = play.rand.centered_float(10.0);
            let x = if i == 0 { at.x - (spread + 112.0) } else { spread + at.x };
            let rand = play.rand.zero_one();
            let pos = Vec3::new(x, at.y + (60.0 * rand), at.z + (112.0 * rand));
            let scale = ((play.rand.zero_one() * 200.0) + 1000.0) as i16;
            play.with_ss(|s| s.func_800286cc(pos, Vec3::new(0.0, 1.0, 2.0), Vec3::ZERO, scale, 100));
        }
    }

    /// `BgHakaZou_WaitForObject`.
    fn wait_for_object(&mut self, play: &mut PlayState) {
        if !self.required_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
            return;
        }
        self.actor.obj_bank_index = self.required_object_slot;
        self.drawn = true;
        if self.ty == SKULL_WALL_RUBBLE {
            self.action = Action::CrumbleSkullWall;
            return;
        }
        let dim = &mut self.collider.dim;
        let (object, col) = match self.ty {
            GIANT_BIRD_STATUE => {
                dim.radius = 80;
                dim.height = 100;
                dim.y_shift = -30;
                dim.pos[0] -= 56;
                dim.pos[2] += 56;
                self.actor.culling_volume_scale = 1500.0;
                (OBJECT, "gShadowTempleBirdStatueCol")
            }
            BOMBABLE_SKULL_WALL => {
                dim.y_shift = -50;
                (OBJECT, "gShadowTempleSkullWallCol")
            }
            _ => {
                dim.radius = 55;
                dim.height = 20;
                (OBJECT_WELL, "gBotwBombableRubbleCol")
            }
        };
        self.bg = set_bg_actor(play, &self.actor, object, col, 0);
        self.action = if self.ty == GIANT_BIRD_STATUE && play.flags.get_switch(self.switch_flag) { Action::DoNothing } else { Action::WaitForHit };
    }

    /// `BgHakaZou_CrumbleSkullWall`.
    fn crumble_skull_wall(&mut self) {
        let left = self.decr();
        let a = &mut self.actor;
        a.shape_rot.x = a.shape_rot.x.wrapping_add(a.world_rot.x);
        a.shape_rot.z = a.shape_rot.z.wrapping_add(a.world_rot.z);
        if a.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
            if a.velocity.y < -8.0 {
                a.velocity.y = (a.velocity.y * -0.6).min(10.0);
                a.bg_check_flags &= !(BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH);
                a.speed_xz = 2.0;
            } else {
                a.kill();
            }
        }
        if left == 0 {
            a.kill();
        }
    }

    /// `BgHakaZou_SpawnSkullWallRubble`: nine pieces, three by three.
    fn spawn_skull_wall_rubble(&self, play: &mut PlayState) {
        let yaw = self.actor.shape_rot.y;
        let across = yaw.wrapping_sub(0x4000);
        let (sin, cos) = (sin_s(across) * 40.0, cos_s(across) * 40.0);
        for i in -1..2 {
            for j in -1..2 {
                let pos = self.actor.world_pos + Vec3::new(j as f32 * sin, (i * 55) as f32, j as f32 * cos);
                let _ = play.actor_spawn(ACTOR_BG_HAKA_ZOU, pos, [0, yaw, 0], self.ty + 2);
                Self::dust(play, pos, 1000, 50);
            }
        }
    }

    /// `BgHakaZou_SpawnRubbleParticles`.
    fn spawn_rubble_particles(&self, play: &mut PlayState) {
        let c = self.collider.dim.pos.map(|v| v as f32);
        let burst = |play: &mut PlayState, pos: Vec3| {
            play.with_ss(|s| s.hahen_spawn_burst(pos, 10.0, 0, 10, 10, 4, OBJECT_HAKACH_OBJECTS, 40, Some((OBJECT_WELL, "gBotwBombableRubbleDL"))));
        };
        burst(play, Vec3::from(c));
        for z in [-25.0, 25.0] {
            for x in [-25.0, 25.0] {
                let pos = Vec3::new(c[0] + x, c[1], c[2] + z);
                burst(play, pos);
                Self::dust(play, pos, 1000, 50);
            }
        }
    }

    /// `BgHakaZou_WaitForHit`.
    fn wait_for_hit(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            return;
        }
        play.flags.set_switch(self.switch_flag);
        match self.ty {
            GIANT_BIRD_STATUE => {
                self.timer = 20;
                self.action = Action::Explode;
                let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
                play.onepoint_cutscene_init(ONEPOINT_STATUE, 999, me, CAM_ID_MAIN);
            }
            BOMBABLE_RUBBLE => {
                self.spawn_rubble_particles(play);
                self.drawn = false;
                self.timer = 1;
                audio_play_actor_sfx2(play, NA_SE_EV_EXPLOSION);
                self.action = Action::IdleKill;
            }
            _ => {
                self.spawn_skull_wall_rubble(play);
                self.timer = 1;
                audio_play_actor_sfx2(play, NA_SE_EV_WALL_BROKEN);
                self.action = Action::IdleKill;
            }
        }
    }

    /// `BgHakaZou_BirdStatueAnim_Explode`.
    fn explode(&mut self, play: &mut PlayState) {
        let left = self.decr();
        if left % 4 == 0 {
            let at = self.actor.world_pos;
            let x = play.rand.centered_float(200.0) + (at.x - 56.0);
            let y = (play.rand.zero_one() * 80.0) + at.y;
            let z = play.rand.centered_float(200.0) + (at.z + 56.0);
            play.with_ss(|s| s.bomb2_spawn_layered(Vec3::new(x, y, z), Vec3::ZERO, Vec3::ZERO, 150, 70));
            audio_play_actor_sfx2(play, NA_SE_IT_BOMB_EXPLOSION);
        }
        if left == 0 {
            self.timer = 20;
            self.action = Action::Shear;
        }
    }

    /// `BgHakaZou_BirdStatueAnim_Shear`.
    fn shear(&mut self, play: &mut PlayState) {
        let move_dist = (play.rand.zero_one() * 0.5) + 0.5;
        step_to_f(&mut self.actor.world_pos.z, self.actor.home_pos.z - 80.0, 2.0 * move_dist);
        if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y - 40.0, move_dist) {
            if self.decr() == 0 {
                self.timer = 60;
                self.actor.world_rot.x = 8;
                self.action = Action::Topple;
            }
        } else {
            self.func_808828f4(play);
        }
    }

    /// `BgHakaZou_BirdStatueAnim_Topple`.
    fn topple(&mut self, play: &mut PlayState) {
        let r = self.actor.world_rot.x as f32;
        self.actor.world_rot.x = (r + r / 8.0) as i32 as i16;
        if scaled_step_to_s(&mut self.actor.shape_rot.x, -0x4000, self.actor.world_rot.x) {
            let mut pos = self.actor.world_pos;
            for _ in 0..2 {
                pos.z = self.actor.world_pos.z;
                for i in 0..4 {
                    pos.z -= if i == 2 { 550.0 } else { 50.0 };
                    let scale = ((play.rand.zero_one() * 200.0) + 1000.0) as i16;
                    Self::dust(play, pos, scale, 200);
                }
                pos.x -= 112.0;
            }
            audio_play_actor_sfx2(play, NA_SE_EV_STONE_BOUND);
            self.timer = 25;
            self.action = Action::Settle;
        }
    }

    /// `BgHakaZou_BirdStatueAnim_Settle`: up and down, less and less, and 14.4 down in all (25 is odd).
    fn settle(&mut self) {
        let left = self.decr();
        let move_dist = if left % 2 != 0 { 15.0 } else { -15.0 };
        self.actor.world_pos.y += (left & 0xFE) as f32 * (1.0 / 25.0) * move_dist;
        if left == 0 {
            self.action = Action::DoNothing;
        }
    }
}

impl ActorImpl for BgHakaZou {
    actor_base!();

    /// `BgHakaZou_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `BgHakaZou_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitForObject => self.wait_for_object(play),
            Action::CrumbleSkullWall => self.crumble_skull_wall(),
            Action::WaitForHit => self.wait_for_hit(play),
            Action::IdleKill => {
                if self.decr() == 0 {
                    self.actor.kill();
                }
            }
            Action::Explode => self.explode(play),
            Action::Shear => self.shear(play),
            Action::Topple => self.topple(play),
            Action::Settle => self.settle(),
            Action::DoNothing => {}
        }
        if self.ty == SKULL_WALL_RUBBLE {
            self.actor.move_forward();
        }
    }

    /// `BgHakaZou_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if !self.drawn {
            return;
        }
        match self.ty {
            GIANT_BIRD_STATUE => draw_opa(out, OBJECT, "gShadowTempleBirdStatueDL", rs),
            BOMBABLE_RUBBLE => draw_opa(out, OBJECT_WELL, "gBotwBombableRubbleDL", rs),
            _ => draw_opa(out, OBJECT, "gShadowTempleSkullWallDL", rs),
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
