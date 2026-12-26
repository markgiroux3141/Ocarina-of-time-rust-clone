//! En_Anubice_Tag (`ovl_En_Anubice_Tag`): the middle an Anubis keeps Link across.
//!
//! It spawns its `En_Anubice` where it is, then, while Link's within 200 (and 40 for each of its params),
//! moves it to the point opposite him, as far off (`Math_ApproachF` 0.3, 10 a frame). Once he's further it
//! sends it home. It goes when the Anubis dies.
//!
//! Params: `params` whole, the extra range in 40s (below -1: 0).
//! Flags: none.

use eng_math::{approach_f, cos_s, sin_s};
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_SWITCH, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::actor_base;
use crate::en_anubice::{ACTOR_EN_ANUBICE, EnAnubice};

/// `ACTOR_EN_ANUBICE_TAG` (`actor_table.h`: 0x00F6).
pub const ACTOR_EN_ANUBICE_TAG: i16 = 0x00F6;

/// `En_Anubice_Tag_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_ANUBICE_TAG, name: "En_Anubice_Tag", category: ACTORCAT_SWITCH, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

pub const EXTRA_RANGE: Field = Field::whole("params", Kind::Range(0, 0x7FFF), "how much further than 200 it mirrors Link in, in 40s");

/// En_Anubice_Tag's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[EXTRA_RANGE], flags: &[], todo: false, objects: &[], texts: &[] };

pub struct EnAnubiceTag {
    pub actor: Actor,
    pub anubis: Option<ActorHandle>,
    pub extra_trigger_range: f32,
}

impl EnAnubiceTag {
    /// `EnAnubiceTag_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut n = EXTRA_RANGE.get(actor.params) as i16;
        if n < -1 {
            n = 0;
            actor.params = 0; // schema: as the game writes it back.
        }
        Box::new(EnAnubiceTag { actor, anubis: None, extra_trigger_range: n as f32 * 40.0 })
    }

    /// `EnAnubiceTag_SpawnAnubis`.
    fn spawn_anubis(&mut self, play: &mut PlayState) {
        let (pos, yaw) = (self.actor.world_pos, self.actor.yaw_towards_player);
        self.anubis = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_ANUBICE, pos, [0, yaw, 0], 0).ok();
    }

    /// `EnAnubiceTag_ManageAnubis`.
    fn manage_anubis(&mut self, play: &mut PlayState, h: ActorHandle) {
        let Some(anubis) = play.actors.downcast_mut::<EnAnubice>(h) else {
            // Not there yet (its object still coming in), or gone.
            if !play.actors.exists(h) {
                self.actor.kill();
            }
            return;
        };
        if anubis.actor.killed {
            return;
        }
        if anubis.death_timer != 0 {
            self.actor.kill();
            return;
        }
        let dist = self.actor.xz_dist_to_player;
        if dist < 200.0 + self.extra_trigger_range {
            if !anubis.is_player_out_of_range && !anubis.is_knockedback {
                anubis.is_mirroring_player = true;
                let yaw = self.actor.yaw_towards_player;
                approach_f(&mut anubis.actor.world_pos.x, self.actor.world_pos.x + -sin_s(yaw) * dist, 0.3, 10.0);
                approach_f(&mut anubis.actor.world_pos.z, self.actor.world_pos.z + -cos_s(yaw) * dist, 0.3, 10.0);
            }
        } else if anubis.is_mirroring_player {
            anubis.is_player_out_of_range = true;
        }
    }
}

impl ActorImpl for EnAnubiceTag {
    actor_base!();

    /// `EnAnubiceTag_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.anubis {
            None => self.spawn_anubis(play),
            Some(h) => self.manage_anubis(play, h),
        }
    }

    /// `EnAnubiceTag_Draw`: a debug marker only.
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
}
