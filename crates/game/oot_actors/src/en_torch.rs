//! `En_Torch` (`ovl_En_Torch/z_en_torch.c`): a grotto's chest. The grottos share their rooms, so what
//! they hold comes from the hole Link fell in: its data in the return point
//! (`respawn[RESPAWN_MODE_RETURN].data`, `Door_Ana`'s params), bits 0 to 4 the chest's flag and 5 to
//! 7 its contents (`sChestContents`). It spawns the `En_Box` where it stands and is gone.
//!
//! Params: none read.
//! Flags: none of its own (the chest's come from the return point's data).

use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, ObjectNeed};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::save::RESPAWN_MODE_RETURN;

use crate::bg_mori::actor_base;

/// `ACTOR_EN_TORCH` (`actor_table.h`: 0x0181).
pub const ACTOR_EN_TORCH: i16 = 0x0181;

/// `En_Torch_Profile`: only an init.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_TORCH, name: "En_Torch", category: ACTORCAT_ITEMACTION, flags: 0, object: "gameplay_keep", schema: &SCHEMA };

/// En_Torch's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[], flags: &[], todo: false, objects: &[ObjectNeed::new("object_box").note("the chest it spawns")], texts: &[] };

/// `sChestContents`: `GI_RUPEE_BLUE`, `GI_RUPEE_RED`, `GI_RUPEE_GOLD`, `GI_BOMBS_20`, `GI_BOMBS_1`.
pub const CHEST_CONTENTS: [i16; 8] = [0x4D, 0x4E, 0x56, 0x67, 0x65, 0x65, 0x65, 0x65];

/// The chest's params from the return point's data.
pub fn chest_params(return_data: i8) -> i16 {
    let data = return_data as i16;
    (CHEST_CONTENTS[(data >> 5 & 7) as usize] << 5) | 0x5000 | (data & 0x1F)
}

pub struct EnTorch {
    pub actor: Actor,
}

impl EnTorch {
    /// `EnTorch_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let params = chest_params(play.save.respawn[RESPAWN_MODE_RETURN].data);
        let _ = play.actor_spawn(crate::en_box::ACTOR_EN_BOX, actor.world_pos, [0, actor.shape_rot.y, 0], params);
        actor.kill();
        Box::new(EnTorch { actor })
    }
}

impl ActorImpl for EnTorch {
    actor_base!();
    fn update(&mut self, _play: &mut PlayState) {}
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
}
