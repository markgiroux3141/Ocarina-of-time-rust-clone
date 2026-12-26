//! What the Forest Temple's set pieces (`ovl_Bg_Mori_*`) share: `object_mori_objects`, whose
//! display lists read their textures through segment 8 (`object_mori_tex`, which each actor looks
//! up at init and waits for before it draws), and the way they hand their collision to DynaPoly.

use eng_collision::dyna::{BG_ACTOR_MAX, BgActorSource};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, actor_draw_matrix};

/// `OBJECT_MORI_OBJECTS` (`object_table.h`: 0x0072).
pub const OBJECT: &str = "object_mori_objects";
/// `OBJECT_MORI_TEX` (`object_table.h`: 0x0073).
pub const OBJECT_MORI_TEX: i16 = 0x0073;
pub const TEX_OBJECT: &str = "object_mori_tex";

/// The object's bake `name` of `dl`, with `object_mori_tex` on segment 8 and `extra`.
pub fn bake(name: &str, object: &str, dls: &[&str], extra: Vec<(u8, BakeSegment)>) -> MeshBake {
    let mut segments = vec![(0x08, BakeSegment::File(TEX_OBJECT.into()))];
    segments.extend(extra);
    MeshBake { name: name.into(), object: object.into(), segments, prelude: vec![], body: BakeBody::DLists(dls.iter().map(|d| (object.to_string(), d.to_string())).collect()) }
}

/// `this->moriTexObjectSlot = Object_GetSlot(&play->objectCtx, OBJECT_MORI_TEX)`: `None` where the
/// C's is negative (the actor is killed).
pub fn mori_tex_slot(play: &PlayState) -> Option<usize> {
    play.object_ctx.get_index(OBJECT_MORI_TEX)
}

/// The actor as DynaPoly reads it.
pub fn source(a: &Actor) -> BgActorSource {
    let r = a.shape_rot;
    BgActorSource { pos: a.world_pos, shape_rot: [r.x, r.y, r.z], scale: a.scale, shape_y_offset: a.shape_y_offset }
}

/// `Bg*_InitDynapoly`: `DynaPoly_SetBgActor` of `object`'s `collision`, with `DynaPolyActor_Init`'s
/// `transform_flags`.
pub fn set_bg_actor(play: &mut PlayState, actor: &Actor, object: &str, collision: &str, transform_flags: u32) -> u16 {
    match crate::obj_kibako2::load_collision(play, object, collision) {
        Some(h) => play.col.dyna.set_bg_actor(h, source(actor), transform_flags),
        None => BG_ACTOR_MAX,
    }
}

/// `GET_PLAYER(play)->actor.world.pos`.
pub fn player_pos(play: &PlayState) -> Vec3 {
    play.player.and_then(|h| play.actors.actor(h)).map_or(Vec3::ZERO, |a| a.world_pos)
}

/// `Gfx_SetupDL_25Opa` and the bake at `Actor_Draw`'s matrix.
pub fn draw_opa(out: &mut DrawOut, bake: &str, rs: &RenderState) {
    out.opa.push(eng_gfx::DrawCmd::new(eng_gfx::MeshKey::named(keys::bake(bake)), actor_draw_matrix(rs)));
}

/// `ActorImpl`'s accessors for a struct with `actor`, its module's `PROFILE` its name.
macro_rules! actor_base {
    () => {
        fn name(&self) -> &'static str {
            PROFILE.name
        }
        fn base(&self) -> &Actor {
            &self.actor
        }
        fn base_mut(&mut self) -> &mut Actor {
            &mut self.actor
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    };
}
pub(crate) use actor_base;
