//! `Item_Inbox` (`ovl_Item_Inbox/z_item_inbox.c`): an item's model (`GetItem_Draw`) standing where it's
//! placed, gone once its chest flag is set: what's in a chest, seen beside it. It can be targeted (a
//! blue Navi), and that's all: it isn't picked up.
//!
//! Placed nowhere and spawned by nothing. The whole overlay is ported. (`func_8002EBCC` and
//! `func_8002ED80`, the draw's highlights, are the item meshes' own here.)
//!
//! **Params**: `drawId` bits 0 to 7 (`GetItemDrawID`); `treasureFlag` bits 8 to 12.
//! **Flags**: reads chest flag `treasureFlag`: set, it's gone.

use glam::Vec3;
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, Actor};
use kit_world::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use kit_world::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::helpers::actor_base;

/// `ACTOR_ITEM_INBOX` (`actor_table.h`: 0x0137).
pub const ACTOR_ITEM_INBOX: i16 = 0x0137;

/// `Item_Inbox_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_ITEM_INBOX, name: "Item_Inbox", category: ACTORCAT_NPC, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY, object: "gameplay_keep", schema: &SCHEMA };

/// `PARAMS_GET_U(params, 0, 8)`: the model.
pub const DRAW_ID: Field = Field::params("drawId", 0, 8, Kind::Range(0, 0x74), "the item's model (GetItemDrawID); its object must be loaded");
/// `PARAMS_GET_U(params, 8, 5)`: the chest's flag.
pub const TREASURE_FLAG: Field = Field::params("treasureFlag", 8, 5, Kind::ChestFlag, "set, it's gone");

/// Item_Inbox's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[DRAW_ID, TREASURE_FLAG],
    flags: &[FlagUse::new(Flag::Chest("treasureFlag")).reads().note("its chest opened: gone")],
    todo: false,
    objects: &[],
    texts: &[],
};

pub struct ItemInbox {
    pub actor: Actor,
}

impl ItemInbox {
    /// `ItemInbox_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.2);
        Box::new(ItemInbox { actor })
    }
}

impl ActorImpl for ItemInbox {
    actor_base!();

    /// `ItemInbox_Update`: `ItemInbox_Wait`.
    fn update(&mut self, play: &mut PlayState) {
        if play.flags.get_treasure(TREASURE_FLAG.get(self.actor.params) as i32) {
            self.actor.kill();
        }
    }

    /// `ItemInbox_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let Some(a) = &play.assets else { return };
        kit_world::draw::get_item_draw(&a.items, DRAW_ID.get(self.actor.params), actor_draw_matrix(rs), play.gameplay_frames, view, out);
    }
}
