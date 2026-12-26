//! `En_Wall_Tubo` (`ovl_En_Wall_Tubo/z_en_wall_tubo.c`): the target on a wall of the Bombchu Bowling
//! Alley (`Bg_Bowl_Wall` spawns it as its child, and paints it itself: this one isn't drawn).
//!
//! With a game paid for and the lane's camera on (`CAM_SET_CHU_BOWLING`), a Bombchu within 40 of it
//! along each axis blows in two frames: the wall counts as hit (`EnBomBowlMan.wallsState`), a big
//! cloud at the wall's middle (`effCenterPos`, the wall's to set) and a quake; then a smaller cloud
//! with debris every other frame for 60 (`EnWallTubo_Explode`), and the wall is told to come down
//! (`targetHit`) and it's gone.
//!
//! The debug registers (`BREG(0)`, `BREG(2)`) are 0. The whole overlay is ported.
//!
//! **@bug (game)**: without an `En_Bom_Bowl_Man` the C reads NULL each frame. Here nothing happens.
//!
//! Params: `params` whole (the wall's type: its place in `wallsState`, 0 or 1).
//! Flags: none.

use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::{NA_SE_IT_BOMB_EXPLOSION, NA_SE_SY_TRE_BOX_APPEAR};
use oot_game::camera::CAM_SET_CHU_BOWLING;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::quake::QUAKE_TYPE_1;

use crate::bg_bowl_wall::BgBowlWall;
use crate::en_bom_bowl_man::{EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE, EN_BOM_BOWL_MAN_WALL_STATE_HIT, EnBomBowlMan, find_bowling_girl};
use crate::en_bom_bowl_pit::bombchu_near;
use crate::en_bom_chu::EnBomChu;

/// `ACTOR_EN_WALL_TUBO` (`actor_table.h`: 0x01BE).
pub const ACTOR_EN_WALL_TUBO: i16 = 0x01BE;

/// `En_Wall_Tubo_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_WALL_TUBO, name: "En_Wall_Tubo", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// The whole params: the wall's.
pub const WALL: Field = Field::whole("params", Kind::Named(&[(0, "the first wall's target"), (1, "the second wall's target")]), "whose target (Bg_Bowl_Wall's params)");

/// En_Wall_Tubo's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[WALL], flags: &[], todo: false, objects: &[], texts: &[] };

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    InitImpl,
    WaitTargetHit,
    Explode,
}

pub struct EnWallTubo {
    pub actor: Actor,
    pub action: Action,
    pub timer: i16,
    /// `effCenterPos`: the wall's to set.
    pub eff_center_pos: Vec3,
    pub bowling_girl: Option<ActorHandle>,
}

impl EnWallTubo {
    /// `EnWallTubo_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        Box::new(EnWallTubo { actor, action: Action::InitImpl, timer: 0, eff_center_pos: Vec3::ZERO, bowling_girl: None })
    }

    /// `EnWallTubo_WaitTargetHit`.
    fn wait_target_hit(&mut self, play: &mut PlayState) {
        let Some(girl) = self.bowling_girl.and_then(|h| play.actors.downcast::<EnBomBowlMan>(h)) else { return };
        if girl.game_start_status == EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE || play.game_camera.setting != CAM_SET_CHU_BOWLING {
            return;
        }
        let Some(h) = bombchu_near(play, self.actor.world_pos) else { return };
        if let Some(state) = self.bowling_girl.and_then(|h| play.actors.downcast_mut::<EnBomBowlMan>(h)).and_then(|g| g.walls_state.get_mut(WALL.get(self.actor.params) as usize)) {
            *state = EN_BOM_BOWL_MAN_WALL_STATE_HIT;
        }
        if let Some(bombchu) = play.actors.downcast_mut::<EnBomChu>(h) {
            bombchu.timer = 2;
        }
        play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
        self.timer = 60;
        let pos = self.eff_center_pos;
        play.with_ss(|s| s.bomb2_spawn_layered(pos, Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), 200, 40));
        let quake = play.quake_request(play.active_cam_id, QUAKE_TYPE_1);
        play.quake_set_speed(quake, 0x7FFF);
        play.quake_set_perturbations(quake, 100, 0, 0, 0);
        play.quake_set_duration(quake, 100);
        self.action = Action::Explode;
    }

    /// `EnWallTubo_Explode`.
    fn explode(&mut self, play: &mut PlayState) {
        if play.gameplay_frames & 1 == 0 {
            let x = play.rand.centered_float(300.0) + self.eff_center_pos.x;
            let y = play.rand.centered_float(300.0) + self.eff_center_pos.y;
            let pos = Vec3::new(x, y, self.eff_center_pos.z);
            play.with_ss(|s| {
                s.bomb2_spawn_layered(pos, Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), 100, 30);
                s.hahen_spawn_burst(pos, 10.0, 0, 50, 15, 3, -1, 10, None);
            });
            audio_play_actor_sfx2(play, NA_SE_IT_BOMB_EXPLOSION);
        }
        if self.timer == 0 {
            if let Some(wall) = self.actor.parent.and_then(|h| play.actors.downcast_mut::<BgBowlWall>(h))
                && !wall.actor.killed
            {
                wall.target_hit = true;
            }
            self.actor.kill();
        }
    }
}

impl ActorImpl for EnWallTubo {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnWallTubo_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        match self.action {
            // EnWallTubo_InitImpl.
            Action::InitImpl => {
                self.bowling_girl = find_bowling_girl(play);
                self.action = Action::WaitTargetHit;
            }
            Action::WaitTargetHit => self.wait_target_hit(play),
            Action::Explode => self.explode(play),
        }
    }

    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }
    /// No draw (NULL in the profile).
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
