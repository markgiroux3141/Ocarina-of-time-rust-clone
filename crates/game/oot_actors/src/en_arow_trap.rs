//! `En_Arow_Trap` (`ovl_En_Arow_Trap/z_en_arow_trap.c`): an unseen trap that shoots an arrow
//! (`En_Arrow`, `ARROW_NORMAL_SILENT`) the way it faces every 80 frames Link spends within 400 of it.
//! The count only runs while he's that near, and isn't put back when he leaves.
//!
//! **@bug (game)**: its arrows vanish. `EnArrow_Shoot` kills an arrow with no parent unless Link let one
//! go in the last frames (`player->unk_A73`, 4 from his shot), so the trap's flies only if its count
//! happens to run out just then; it's then an enemy's (`AT_TYPE_ENEMY`) and hurts him.
//!
//! Placed nowhere and spawned by nothing. The whole overlay is ported.
//!
//! **Params**: read by nothing. The placement's rotation is the shot's.
//! **Flags**: none.

use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::PlayState;

use crate::bg_mori::actor_base;
use crate::en_arrow::{ACTOR_EN_ARROW, ARROW_NORMAL_SILENT};

/// `ACTOR_EN_AROW_TRAP` (`actor_table.h`: 0x0081).
pub const ACTOR_EN_AROW_TRAP: i16 = 0x0081;

/// `En_Arow_Trap_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_AROW_TRAP, name: "En_Arow_Trap", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Arow_Trap's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

/// The frames between two arrows.
pub const ATTACK_TIME: u32 = 80;

pub struct EnArowTrap {
    pub actor: Actor,
    pub attack_timer: u32,
}

impl EnArowTrap {
    /// `EnArowTrap_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.01);
        actor.focus_pos = actor.world_pos;
        Box::new(EnArowTrap { actor, attack_timer: ATTACK_TIME })
    }
}

impl ActorImpl for EnArowTrap {
    actor_base!();

    /// `EnArowTrap_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.actor.xz_dist_to_player <= 400.0 {
            self.attack_timer -= 1;
            if self.attack_timer == 0 {
                let r = self.actor.shape_rot;
                if let Err(e) = play.actor_spawn(ACTOR_EN_ARROW, self.actor.world_pos, [r.x, r.y, r.z], ARROW_NORMAL_SILENT) {
                    log::warn!("En_Arow_Trap: its arrow didn't spawn: {e:?}");
                }
                self.attack_timer = ATTACK_TIME;
            }
        }
    }

    /// Its profile's draw is NULL.
    fn has_draw(&self) -> bool {
        false
    }
}
