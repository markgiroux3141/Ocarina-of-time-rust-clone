//! `En_Tana` (`ovl_En_Tana/z_en_tana.c`): a shop's shelves, which a shopkeeper brings (`en_ossan`).
//! They stand in Link's way (`POSTS`). `counter` is which: wooden, or stone with one of `object_shop_dungen`'s two textures.

use std::sync::Arc;

use eng_gfx::{DrawCmd, MeshKey};
use glam::Vec3;
use kit_project::{Kind, Prefab};
use kit_world::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, Actor};
use kit_world::actor_ctx::{ACTORCAT_PROP, ActorImpl};
use kit_world::collision_check::{ColliderCylinder, ColliderMut, MASS_IMMOVABLE};
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::things::{Thing, ThingKind};

use crate::helpers::bump;

/// `ACTOR_EN_TANA` (`actor_table.h`).
pub const ACTOR_EN_TANA: i16 = 0x00C2;

/// The shelves there are, by `params`. Each shopkeeper's own come first in their setting.
const KINDS: [&str; 3] = ["wooden", "mossy_stone", "grey_stone"];
pub const WOODEN: &[&str] = &KINDS;
pub const FIRST_STONE: &[&str] = &[KINDS[1], KINDS[2], KINDS[0]];
pub const SECOND_STONE: &[&str] = &[KINDS[2], KINDS[1], KINDS[0]];

/// The shelves, by `KINDS`.
static SHELVES: [ThingKind; 3] = [shelves(0), shelves(1), shelves(2)];

const fn shelves(kind: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name: "people/shelves", about: "a shop's shelves", settings: &[], facts: &[], acts: &[] },
        id: ACTOR_EN_TANA,
        category: ACTORCAT_PROP,
        flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY,
        object: "object_shop_dungen",
        needs: &[],
        look: kind,
        init: EnTana::init,
    }
}

/// The shelves the shopkeeper `thing` has.
pub fn chosen(thing: &Thing) -> &'static ThingKind {
    let all = thing.kind.prefab.settings.iter().find(|s| s.name == "counter").map(|s| s.kind);
    let kind = if let Some(Kind::Choice(all)) = all { KINDS.iter().position(|k| *k == all[thing.settings.choice("counter")]) } else { None };
    &SHELVES[kind.unwrap_or_default()]
}

/// What Link bumps into: along each side from the inner post to the outer.
/// Behind where the counters of the original's shops keep him.
const POSTS: [[f32; 2]; 6] = [[-36.0, -26.0], [-62.0, -17.0], [-90.0, -14.0], [36.0, -26.0], [62.0, -17.0], [90.0, -14.0]];

pub struct EnTana {
    pub actor: Actor,
    posts: [ColliderCylinder; POSTS.len()],
    kind: usize,
}

impl EnTana {
    /// `EnTana_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(1.0);
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        Box::new(EnTana { actor, posts: POSTS.map(|_| ColliderCylinder::new(&bump(14, 100))), kind: thing.kind.look })
    }
}

impl ActorImpl for EnTana {
    fn name(&self) -> &'static str {
        SHELVES[0].prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        self.posts.get_mut(id as usize).map(ColliderMut::Cylinder)
    }
    /// (`EnTana_Update` does nothing.)
    fn update(&mut self, play: &mut PlayState) {
        let (s, c) = (self.actor.shape_rot.y as f32 * (std::f32::consts::PI / 0x8000 as f32)).sin_cos();
        for (i, (post, [x, z])) in self.posts.iter_mut().zip(POSTS).enumerate() {
            let at = self.actor.world_pos + Vec3::new(x * c + z * s, 0.0, z * c - x * s);
            post.dim.pos = at.to_array().map(|c| c as i16);
            play.collision_check_set_oc(&self.actor, i as u8, post);
        }
    }
    /// `EnTana_DrawWoodenShelves` / `EnTana_DrawStoneShelves` (`sDrawFuncs[params]`).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.kind == 0 {
            crate::helpers::gfx_draw_dlist_opa(out, "object_shop_dungen", "gShopDungenWoodenShelvesDL", rs);
        } else {
            out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&format!("En_Tana/stone{}", self.kind))), actor_draw_matrix(rs)));
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
