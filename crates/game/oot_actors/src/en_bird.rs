//! `En_Bird` (`ovl_En_Bird/z_en_bird.c`): a brown bird flapping in place, 55 above where it's put
//! (`shape.yOffset` 5500).
//!
//! It goes between two actions, `EnBird_Idle` (5 to 39 frames) and `EnBird_Move` (20 to 64), but
//! **in the game** it never leaves its spot: its speed goes up and down and nothing moves it
//! (`Actor_MoveXZGravity` isn't called). The bob, the wander and the wings' pace with its speed are
//! all there and all 0 (`posYMag`, `rotYMag`, `posYPhaseStep`, `scaleAnimSpeed`). All that's seen is
//! its last 4 frames of each move, when it turns "home": from its home, that's yaw 0.
//!
//! Placed nowhere and spawned by nothing. The whole overlay is ported.
//!
//! **Params**: handed to `EnBird_SetupIdle` and `EnBird_SetupMove`, which don't read them.
//! **Flags**: none.

use eng_anim::anim::JointTable;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{smooth_step_to_f, step_to_angle_s, vec3f_yaw};
use glam::{Vec2, Vec3, Vec3Swizzles};
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::*;

use crate::bg_mori::actor_base;
use crate::npc_util::Model;

/// `ACTOR_EN_BIRD` (`actor_table.h`: 0x0072).
pub const ACTOR_EN_BIRD: i16 = 0x0072;
pub const OBJECT: &str = "object_bird";
const SKEL: &str = "gBirdSkel";
const FLY: &str = "gBirdFlyAnim";

/// `En_Bird_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_BIRD, name: "En_Bird", category: ACTORCAT_PROP, flags: 0, object: OBJECT, schema: &SCHEMA };

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "handed to its setups, read by neither");

/// En_Bird's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

/// The bird's mesh.
pub const BAKE: &str = "En_Bird/bird";

/// `EnBird_Draw`'s skeleton.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: Vec::new(),
        prelude: Vec::new(),
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    Move,
}

pub struct EnBird {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    model: Model,
    pub action: Action,
    /// `scaleAnimSpeed`: never set.
    pub scale_anim_speed: bool,
    pub timer: i32,
    pub speed_target: f32,
    pub speed_step: f32,
    pub pos_y_mag: f32,
    pub rot_y_mag: f32,
    pub pos_y_phase: f32,
    pub pos_y_phase_step: f32,
    pub flight_distance: f32,
    pub rot_y_step: i16,
}

impl EnBird {
    /// `EnBird_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let Some(model) = Model::load(play, PROFILE.name, (OBJECT, SKEL), &[(OBJECT, FLY)]) else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        // sInitChain.
        actor.target_arrow_offset = 5600.0;
        actor.scale = Vec3::splat(0.01);
        actor.shape_init(5500.0, ShadowDraw::Circle, 4.0);
        actor.col_chk_info.mass = 0;
        let mut this = EnBird {
            actor,
            skel: SkelAnimeStd::init_flex(model.skeleton.limbs.len(), Some(model.anim(FLY))),
            model,
            action: Action::Idle,
            scale_anim_speed: false,
            timer: 0,
            speed_target: 1.5,
            speed_step: 0.5,
            pos_y_mag: 0.0,
            rot_y_mag: 0.0,
            pos_y_phase: 0.0,
            pos_y_phase_step: 0.0,
            flight_distance: 40.0,
            rot_y_step: 2500,
        };
        this.setup_idle(play);
        Box::new(this)
    }

    /// `EnBird_SetupIdle`.
    fn setup_idle(&mut self, play: &mut PlayState) {
        let anim = self.model.anim(FLY);
        let last = anim.last_frame();
        let speed = if self.scale_anim_speed { 0.0 } else { 1.0 };
        self.timer = play.rand.s16_offset(5, 35) as i32;
        self.skel.change(anim, speed, 0.0, last, ANIMMODE_LOOP, 0.0);
        self.action = Action::Idle;
    }

    /// `EnBird_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        self.actor.shape_y_offset += self.pos_y_phase.sin() * self.pos_y_mag;
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 0.1, 0.5, 0.0);
        if self.scale_anim_speed {
            self.skel.play_speed = self.actor.speed_xz * 2.0;
        }
        self.skel.update();
        self.timer -= 1;
        if self.timer <= 0 {
            // EnBird_SetupMove.
            self.timer = play.rand.s16_offset(20, 45) as i32;
            self.action = Action::Move;
        }
    }

    /// `EnBird_Move`.
    fn move_(&mut self, play: &mut PlayState) {
        self.actor.shape_y_offset += self.pos_y_phase.sin() * self.pos_y_mag;
        smooth_step_to_f(&mut self.actor.speed_xz, self.speed_target, 0.1, self.speed_step, 0.0);
        let (at, home) = (self.actor.world_pos, self.actor.home_pos);
        if self.flight_distance < Vec2::distance(at.xz(), home.xz()) || self.timer < 4 {
            step_to_angle_s(&mut self.actor.world_rot.y, vec3f_yaw(at, home), self.rot_y_step);
        } else {
            let turn = (self.pos_y_phase.sin() * self.rot_y_mag) as i32 as i16;
            self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(turn);
        }
        self.actor.shape_rot.y = self.actor.world_rot.y;
        self.skel.update();
        self.timer -= 1;
        if self.timer < 0 {
            self.setup_idle(play);
        }
    }
}

impl ActorImpl for EnBird {
    actor_base!();

    /// `EnBird_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.pos_y_phase += self.pos_y_phase_step;
        match self.action {
            Action::Idle => self.idle(play),
            Action::Move => self.move_(play),
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs
    }

    /// `EnBird_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let bones = self.model.skeleton.pose(joints);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }
}
