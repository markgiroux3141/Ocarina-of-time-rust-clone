//! `Item_B_Heart` (`ovl_Item_B_Heart/z_item_b_heart.c`): the heart container a boss leaves.
//!
//! It grows in to 0.4, bobs 20 to 25 above where it was spawned and spins; within 30 across and
//! 40 up or down Link can take it (`GI_HEART_CONTAINER_2`), which its boss remembers (`taken`; the
//! room's collectible flag 0x1F in the original), so it isn't left again. Drawn opaque, or translucent while a `Door_Warp1` is
//! further from the camera than it (the warp's rays seen through it).

use std::sync::Arc;

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{approach_f, sin_s};
use glam::Vec3;
use kit_project::Prefab;
use kit_world::actor::*;
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ACTORCAT_MISC, ActorImpl};
use kit_world::get_item::{actor_has_parent, offer_get_item_range};
use kit_world::item::GI_HEART_CONTAINER_2;
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::things::{Thing, ThingKind};

use crate::helpers::{ACTOR_DOOR_WARP1, ACTOR_ITEM_B_HEART};
use crate::loot::TAKEN;

/// One of its own, or a boss's: a member of her thing's.
pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab { name: "bosses/heart_container", about: "the heart container a boss leaves. `bosses/gohma` leaves one of her own: this is one for a boss of yours, \"when\" it's beaten", settings: &[], facts: &[TAKEN], acts: &[] },
    id: ACTOR_ITEM_B_HEART,
    category: ACTORCAT_MISC,
    flags: 0,
    object: "object_gi_hearts",
    needs: &[],
    look: 0,
    init: ItemBHeart::init,
}];

/// `GID_HEART_CONTAINER` (`item.h`): its get-item draw, `GetItem_DrawXlu01`'s
/// `gGiHeartBorderDL` and `gGiHeartContainerDL`, the lists `ItemBHeart_Draw` draws.
const GID_HEART_CONTAINER: usize = 0x12;

pub struct ItemBHeart {
    pub actor: Actor,
    thing: Arc<Thing>,
    pub unk_158: f32,
    pub unk_164: i16,
}

impl ItemBHeart {
    /// `ItemBHeart_Init`: gone if its flag is set; else at scale 0 (`sInitChain`).
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        if play.thing_fact(&thing, TAKEN.name) {
            actor.kill();
        } else {
            // sInitChain: scale 0; cullingVolumeDistance 4000, cullingVolumeScale 800,
            // cullingVolumeDownward 800.
            actor.scale = Vec3::ZERO;
            actor.culling_volume_distance = 4000.0;
            actor.culling_volume_scale = 800.0;
            actor.culling_volume_downward = 800.0;
            actor.shape_init(0.0, kit_world::shadow::ShadowDraw::None, 0.8);
        }
        Box::new(ItemBHeart { actor, thing, unk_158: 0.0, unk_164: 0 })
    }

    /// `func_80B85264`: the bob (`sin(unk_164 × 0x60C) × 5 + 20` above home, approached at up to
    /// `unk_158`, which grows to 2), the spin, the growth to 0.4.
    fn func_80b85264(&mut self) {
        self.unk_164 = self.unk_164.wrapping_add(1);
        let y_offset = sin_s(self.unk_164.wrapping_mul(0x60C)) * 5.0 + 20.0;
        approach_f(&mut self.actor.world_pos.y, self.actor.home_pos.y + y_offset, 0.1, self.unk_158);
        approach_f(&mut self.unk_158, 2.0, 1.0, 0.1);
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(0x400);
        approach_f(&mut self.actor.scale.x, 0.4, 0.1, 0.01);
        self.actor.scale.y = self.actor.scale.x;
        self.actor.scale.z = self.actor.scale.x;
    }
}

impl ActorImpl for ItemBHeart {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `ItemBHeart_Update`: taken, its flag is set and it's gone; else it's offered.
    fn update(&mut self, play: &mut PlayState) {
        self.func_80b85264();
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
        if actor_has_parent(&self.actor) {
            play.set_thing_fact(&self.thing, TAKEN.name, true);
            self.actor.kill();
        } else {
            let a = self.actor.clone();
            offer_get_item_range(play, &a, GI_HEART_CONTAINER_2, 30.0, 40.0);
        }
    }

    /// `ItemBHeart_Draw`: `gGiHeartBorderDL` and `gGiHeartContainerDL` at `Actor_Draw`'s matrix,
    /// in the translucent list when a `Door_Warp1` (an `ACTORCAT_ITEMACTION`) is further from the
    /// camera (`projectedPos.z`), else the opaque one.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let behind_warp = play.actors.category(ACTORCAT_ITEMACTION).iter().filter_map(|&h| play.actors.actor(h)).any(|a| a.id == ACTOR_DOOR_WARP1 && a.projected_pos.z > self.actor.projected_pos.z);
        let cmd = DrawCmd::new(MeshKey::named(keys::bake(&kit_world::draw::bake_name(GID_HEART_CONTAINER, 0))), kit_world::play::actor_draw_matrix(rs));
        if behind_warp {
            out.xlu.push(cmd);
        } else {
            out.opa.push(cmd);
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
