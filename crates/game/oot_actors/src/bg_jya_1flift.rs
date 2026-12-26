//! `Bg_Jya_1flift` (`ovl_Bg_Jya_1flift/z_bg_jya_1flift.c`): the round lift between the Spirit Temple's
//! first room and the one above it: `object_jya_obj`'s `g1fliftCol`, `g1fliftDL`.
//!
//! It waits at 443, in the upper room, for its switch flag; then it goes down to -50 and up again,
//! 21 frames still at either end, for good. With the flag set at init it goes at once for an adult and
//! stays up for a child. While it moves with Link on it the camera is `CAM_SET_ELEVATOR_PLATFORM`.
//!
//! Both rooms place it; the first to load is the one there is (`sIsSpawned`), in no room (`room` -1),
//! and it goes in any room but 0 and 6. Its cylinder, under it, keeps Link out.
//!
//! The whole overlay is ported. It moves only from its second update on in a new room.
//!
//! The original's: the Spirit Temple's rooms 0 and 6, 0x000B.
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads switch flag `switchFlag`.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_collision::math3d::Cylinder16;
use eng_math::{smooth_step_to_f, step_to_f};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_DUNGEON0, CAM_SET_ELEVATOR_PLATFORM};
use oot_game::collision_check::*;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_hidan::{NA_SE_EV_BLOCK_BOUND, NA_SE_EV_ELEVATOR_MOVE3, player_on_top};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::jya_objects::*;

/// `ACTOR_BG_JYA_1FLIFT` (`actor_table.h`: 0x018E).
pub const ACTOR_BG_JYA_1FLIFT: i16 = 0x018E;

/// `Bg_Jya_1flift_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_JYA_1FLIFT, name: "Bg_Jya_1flift", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set: it goes up and down");

/// Bg_Jya_1flift's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("it goes up and down; set at init, it stays up for a child")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// The overlay's static: `sIsSpawned`.
#[derive(Debug, Default)]
pub struct Statics {
    pub is_spawned: bool,
}

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0000, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 70, height: 80, y_shift: -82, pos: [0, 0, 0] },
};

/// `sFinalPositions`: up, down.
pub const FINAL_POSITIONS: [f32; 2] = [443.0, -50.0];

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForSwitch,
    DoNothing,
    Move,
    DelayMove,
}

pub struct BgJya1flift {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub collider: ColliderCylinder,
    pub is_moving_down: bool,
    pub move_delay: u8,
    pub is_link_riding: bool,
    /// It's the one, not a second.
    pub has_initialized: bool,
}

impl BgJya1flift {
    /// `BgJya1flift_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = BgJya1flift {
            actor,
            bg: BG_ACTOR_MAX,
            action: Action::DoNothing,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            is_moving_down: false,
            move_delay: 0,
            is_link_riding: false,
            has_initialized: false,
        };
        if play.overlay_static::<Statics>(ACTOR_BG_JYA_1FLIFT).is_spawned {
            this.actor.kill();
            return Box::new(this);
        }
        this.bg = set_bg_actor(play, &this.actor, OBJECT, "g1fliftCol", 0);
        // sInitChain.
        this.actor.scale = Vec3::splat(0.1);
        this.actor.culling_volume_distance = 1200.0;
        this.actor.culling_volume_scale = 400.0;
        this.actor.culling_volume_downward = 1200.0;
        this.actor.col_chk_info.mass = MASS_IMMOVABLE;
        if !play.flags.get_switch(SWITCH_FLAG.value(this.actor.params)) {
            this.action = Action::WaitForSwitch;
            this.actor.world_pos.y = FINAL_POSITIONS[0];
        } else if play.save.adult {
            this.change_direction();
        } else {
            this.actor.world_pos.y = FINAL_POSITIONS[0];
        }
        this.actor.room = -1;
        play.overlay_static::<Statics>(ACTOR_BG_JYA_1FLIFT).is_spawned = true;
        this.has_initialized = true;
        Box::new(this)
    }

    /// `BgJya1flift_ChangeDirection`.
    fn change_direction(&mut self) {
        self.action = Action::Move;
        self.is_moving_down ^= true;
        self.actor.velocity.y = 0.0;
    }

    /// `BgJya1flift_Move`.
    fn moving(&mut self, play: &mut PlayState) {
        step_to_f(&mut self.actor.velocity.y, 6.0, 0.4);
        let velocity = self.actor.velocity.y.max(1.0);
        let target = FINAL_POSITIONS[self.is_moving_down as usize];
        if smooth_step_to_f(&mut self.actor.world_pos.y, target, 0.5, velocity, 1.0).abs() < 0.001 {
            self.actor.world_pos.y = target;
            // BgJya1flift_ResetMoveDelay.
            self.action = Action::DelayMove;
            self.move_delay = 0;
            audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
        } else {
            self.actor.play_sfx_flagged(NA_SE_EV_ELEVATOR_MOVE3 - SFX_FLAG);
        }
    }
}

impl ActorImpl for BgJya1flift {
    actor_base!();

    /// `BgJya1flift_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.has_initialized {
            play.overlay_static::<Statics>(ACTOR_BG_JYA_1FLIFT).is_spawned = false;
            play.col.dyna.delete_bg_actor(self.bg);
        }
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `BgJya1flift_Update`.
    fn update(&mut self, play: &mut PlayState) {
        // Room 0 is the first room and 6 the one the lift starts in.
        if play.room_ctx.cur.num != 6 && play.room_ctx.cur.num != 0 {
            self.actor.kill();
            return;
        }
        match self.action {
            Action::WaitForSwitch => {
                if play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) {
                    self.change_direction();
                }
            }
            Action::DoNothing => {}
            Action::Move => self.moving(play),
            Action::DelayMove => {
                self.move_delay += 1;
                if self.move_delay >= 21 {
                    self.change_direction();
                }
            }
        }
        let riding = player_on_top(play, self.bg);
        if matches!(self.action, Action::Move | Action::DelayMove) {
            if riding {
                play.camera_change_setting(CAM_ID_MAIN, CAM_SET_ELEVATOR_PLATFORM);
            } else if self.is_link_riding {
                play.camera_change_setting(CAM_ID_MAIN, CAM_SET_DUNGEON0);
            }
        }
        self.is_link_riding = riding;
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    /// `BgJya1flift_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        draw_opa(out, "g1fliftDL", rs);
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
