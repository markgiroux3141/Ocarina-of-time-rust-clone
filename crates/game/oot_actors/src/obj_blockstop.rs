//! `Obj_Blockstop` (`ovl_Obj_Blockstop/z_obj_blockstop.c`): the invisible mark on the floor a pushed
//! block has to reach.
//!
//! Each frame it looks for a bg actor's underside between its home and 1 above it; if that is an
//! `Obj_Oshihiki`, its switch flag is set, with the chime `NA_SE_SY_CORRECT_CHIME` for a huge block,
//! `NA_SE_SY_TRE_BOX_APPEAR` for the others, and it's gone. With the flag set at init it isn't there.
//!
//! The whole overlay is ported.
//!
//! The original's: the Forest Temple's block tower (room 11): 0x0005 at (-2287, 603, -1020) and
//! 0x0007 at (-1607, 823, -1140).
//!
//! Params: `switchFlag` the whole params (set by the block).
//! Flags: reads and sets switch flag `switchFlag`.

use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile, dyna_poly_get_actor};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::NA_SE_SY_CORRECT_CHIME;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::bg_mori::actor_base;
use crate::obj_oshihiki::{ObjOshihiki, PUSHBLOCK_HUGE_START_OFF, PUSHBLOCK_HUGE_START_ON};

/// `ACTOR_OBJ_BLOCKSTOP` (`actor_table.h`: 0x0139).
pub const ACTOR_OBJ_BLOCKSTOP: i16 = 0x0139;
/// `NA_SE_SY_TRE_BOX_APPEAR` (`systembank_table.h`: 0x4807).
pub const NA_SE_SY_TRE_BOX_APPEAR: u16 = 0x4807;

/// `Obj_Blockstop_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_OBJ_BLOCKSTOP, name: "Obj_Blockstop", category: ACTORCAT_PROP, flags: 0, object: "gameplay_keep", schema: &SCHEMA };

/// `this->actor.params` whole.
pub const SWITCH_FLAG: Field = Field::whole("switchFlag", Kind::SwitchFlag, "set by a pushed block reaching it");

/// Obj_Blockstop's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set by the block; set at init, it's gone")],
    todo: false,
    objects: &[],
    texts: &[],
};

pub struct ObjBlockstop {
    pub actor: Actor,
}

impl ObjBlockstop {
    /// `ObjBlockstop_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        if play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
            actor.kill();
        } else {
            actor.world_pos.y += 1.0;
        }
        Box::new(ObjBlockstop { actor })
    }
}

impl ActorImpl for ObjBlockstop {
    actor_base!();

    /// `ObjBlockstop_Update`: `BgCheck_EntityLineTest2` for ceilings, front faces only.
    fn update(&mut self, play: &mut PlayState) {
        let Some((_, poly)) = play.col.entity_line_test(self.actor.home_pos, self.actor.world_pos, false, false, true, true) else { return };
        self.actor.floor_poly = Some(poly);
        let block = dyna_poly_get_actor(&play.actors, &play.col, poly.bg).and_then(|h| play.actors.downcast::<ObjOshihiki>(h));
        if let Some(block) = block {
            let huge = matches!(block.block_type(), PUSHBLOCK_HUGE_START_ON | PUSHBLOCK_HUGE_START_OFF);
            play.audio.play_sfx_centered(if huge { NA_SE_SY_CORRECT_CHIME } else { NA_SE_SY_TRE_BOX_APPEAR });
            play.flags.set_switch(SWITCH_FLAG.value(self.actor.params));
            self.actor.kill();
        }
    }

    /// No draw function.
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
}
