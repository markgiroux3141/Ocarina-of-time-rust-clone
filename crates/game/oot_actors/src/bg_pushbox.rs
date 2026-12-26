//! `Bg_Pushbox` (`ovl_Bg_Pushbox/z_bg_pushbox.c`): the first push block, broken in the game.
//!
//! **@bug (game)**: its profile's object is `gameplay_dangeon_keep`, but its collision and its list
//! (`gBlockSmallCol`, `gBlockSmallDL`) are `object_pu_box`'s, so the game reads the dungeon keep at
//! their offsets, 0x350 and 0, which hold two textures. As a collision header the first
//! says 37,572 polygons: the game crashes when it builds that collision, on its first frame there (the
//! debug ROM on `DynaPoly_ExpandSRT`'s assert). In a scene without the dungeon keep it doesn't spawn.
//!
//! The crash isn't reproduced: here its collision isn't made and nothing is drawn, with an error in the
//! log. Its update is ported: a block that falls, and that nothing can push, as Player pushes a
//! collision's walls. It isn't made to work: `En_Pu_box` is the block that does.
//!
//! Placed nowhere and spawned by nothing.
//!
//! **Params**: read by nothing.
//! **Flags**: none.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_math::step_to_f;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::play::PlayState;
use oot_game::shadow::ShadowDraw;

use crate::bg_mori::actor_base;

/// `ACTOR_BG_PUSHBOX` (`actor_table.h`: 0x002C).
pub const ACTOR_BG_PUSHBOX: i16 = 0x002C;

/// `Bg_Pushbox_Profile`: @bug (game), the object isn't its model's.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_PUSHBOX, name: "Bg_Pushbox", category: ACTORCAT_BG, flags: 0, object: "gameplay_dangeon_keep", schema: &SCHEMA };

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing (the actor crashes the game)");

/// Bg_Pushbox's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

pub struct BgPushbox {
    /// `dyna.actor`, `dyna.bgId` (none here).
    pub actor: Actor,
    pub bg: u16,
}

impl BgPushbox {
    /// `BgPushbox_Init`, without the collision that crashes the game.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.gravity = -2.0;
        log::error!("Bg_Pushbox: the game crashes here (its collision is read from gameplay_dangeon_keep, not object_pu_box); left without one");
        actor.shape_init(0.0, ShadowDraw::None, 0.0);
        Box::new(BgPushbox { actor, bg: BG_ACTOR_MAX })
    }
}

impl ActorImpl for BgPushbox {
    actor_base!();

    /// `BgPushbox_Update`: `BgPushbox_UpdateImpl`, then `func_8002DF90`.
    fn update(&mut self, play: &mut PlayState) {
        self.actor.speed_xz += play.col.dyna.unk_150(self.bg) * 0.2;
        self.actor.speed_xz = self.actor.speed_xz.clamp(-1.0, 1.0);
        step_to_f(&mut self.actor.speed_xz, 0.0, 0.2);
        self.actor.world_rot.y = play.col.dyna.unk_158(self.bg);
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 20.0, 40.0, 40.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
        play.col.dyna.func_8002DF90(self.bg);
    }
}
