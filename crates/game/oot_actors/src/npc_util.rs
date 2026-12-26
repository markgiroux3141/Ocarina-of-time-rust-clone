//! What small character actors share: their skeleton and animations looked up at init, the cylinder
//! that only pushes, and Player seen through the actor that talks to him.

use std::collections::HashMap;
use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use oot_game::collision_check::*;
use oot_game::play::PlayState;
use oot_game::skelanime_std::Anim;

use crate::player::Player;

/// `ATTENTION_RANGE_2`, `ATTENTION_RANGE_6` (`actor.h`).
pub const ATTENTION_RANGE_2: u8 = 2;
pub const ATTENTION_RANGE_6: u8 = 6;

/// A `ColliderCylinderInit` that only pushes (`OC1_ON | OC1_TYPE_ALL`, no damage either way).
/// `Collider_SetCylinderType1`'s have `OC2_TYPE_1`.
pub const fn push_cylinder(radius: i16, height: i16, oc_flags2: u8) -> ColliderCylinderInit {
    ColliderCylinderInit {
        base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2, shape: COLSHAPE_CYLINDER },
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK0,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: 0, defense: 0 },
            at_elem_flags: ATELEM_NONE,
            ac_elem_flags: ACELEM_NONE,
            oc_elem_flags: OCELEM_ON,
        },
        dim: Cylinder16 { radius, height, y_shift: 0, pos: [0; 3] },
    }
}

/// `CollisionCheck_SetInfo2` with no health: immovable.
pub const IMMOVABLE: CollisionCheckInfoInit2 = CollisionCheckInfoInit2 { health: 0, cyl_radius: 0, cyl_height: 0, cyl_y_shift: 0, mass: MASS_IMMOVABLE };

/// The skeleton and the animations an actor names, from `(object, symbol)`.
pub struct Model {
    pub skeleton: Arc<Skeleton>,
    pub anims: HashMap<&'static str, Anim>,
}

impl Model {
    /// `None` (logged) without the pack or one of its records.
    pub fn load(play: &PlayState, name: &str, skel: (&str, &str), anims: &[(&str, &'static str)]) -> Option<Model> {
        let assets = play.assets.clone()?;
        let load = || -> anyhow::Result<Model> {
            let mut loaded = HashMap::new();
            for &(object, symbol) in anims {
                loaded.insert(symbol, assets.animation(object, symbol)?);
            }
            Ok(Model { skeleton: assets.skeleton(skel.0, skel.1)?, anims: loaded })
        };
        load().map_err(|e| log::error!("{name}: {e:#}")).ok()
    }

    /// The animation, one of those loaded.
    pub fn anim(&self, symbol: &str) -> Anim {
        self.anims[symbol].clone()
    }
}

/// `GET_PLAYER(play)`.
pub fn player_mut(play: &mut PlayState) -> Option<&mut Player> {
    let h = play.player?;
    play.actors.downcast_mut::<Player>(h)
}

/// `player->actor.textId = text_id`.
pub fn set_player_text(play: &mut PlayState, text_id: u16) {
    if let Some(p) = player_mut(play) {
        p.actor.text_id = text_id;
    }
}

/// `player->actor.textId`.
pub fn player_text(play: &PlayState) -> u16 {
    play.player.and_then(|h| play.actors.actor(h)).map_or(0, |a| a.text_id)
}
