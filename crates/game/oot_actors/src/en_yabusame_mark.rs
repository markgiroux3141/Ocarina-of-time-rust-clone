//! `En_Yabusame_Mark` (`ovl_En_Yabusame_Mark/z_en_yabusame_mark.c`): the horseback archery's targets: no
//! model of its own (the scene has them), only the face an arrow hits and what it's worth.
//!
//! An arrow in it marks the place and scores by the ring it's in, from its middle (`sTargetPos`): 100
//! (`Effect_Ss_Extra` 2, the fanfare), 60 (1) or 30 (0); outside the third, nothing. The score's counted
//! by the effect (`Effect_Ss_Extra`'s, into `horsebackArcheryScore`).
//!
//! The whole overlay is ported. @bug (game): the rings are square and flat to the axes, and the sloping
//! targets' is measured on z too, where they're 300 across.
//!
//! Only in the game's own layer (`sceneLayer` 4): in any other it goes at init.
//!
//! The original's: the Gerudo Fortress: 0 at each end, 1 either side of the 2.
//!
//! Params: `type` (all of `params`).
//! Flags: none.

use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::NA_BGM_ITEM_GET;
use oot_game::audio::sfx::{NA_SE_SY_DECIDE, NA_SE_SY_TRE_BOX_APPEAR};
use oot_game::collision_check::*;
use oot_game::play::PlayState;

use crate::bg_mori::actor_base;

/// `ACTOR_EN_YABUSAME_MARK` (`actor_table.h`: 0x012F).
pub const ACTOR_EN_YABUSAME_MARK: i16 = 0x012F;

/// `En_Yabusame_Mark_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_YABUSAME_MARK, name: "En_Yabusame_Mark", category: ACTORCAT_PROP, flags: 0, object: "gameplay_keep", schema: &SCHEMA };

pub const TYPE: Field = Field::whole("type", Kind::Named(&[(0, "small, at an end"), (1, "medium, either side"), (2, "large, the middle one")]), "its size, and with its place which one it is");

/// En_Yabusame_Mark's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sQuadInit`.
const QUAD_INIT: ColliderQuadInit = ColliderQuadInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_QUAD },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0001_F824, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    quad: [Vec3::ZERO; 4],
};

/// `sCollisionVertices`, by type.
const COLLISION_VERTICES: [[Vec3; 4]; 3] = [
    [Vec3::new(70.0, 70.0, 0.0), Vec3::new(70.0, -70.0, 0.0), Vec3::new(-70.0, 70.0, 0.0), Vec3::new(-70.0, -70.0, 0.0)],
    [Vec3::new(90.0, 130.0, -120.0), Vec3::new(-25.0, -80.0, -130.0), Vec3::new(90.0, 130.0, 120.0), Vec3::new(-25.0, -80.0, 130.0)],
    [Vec3::new(115.0, 160.0, -150.0), Vec3::new(-50.0, -140.0, -160.0), Vec3::new(115.0, 160.0, 150.0), Vec3::new(-50.0, -140.0, 160.0)],
];
/// `sTargetPos`, by subtype.
pub const TARGET_POS: [Vec3; 5] = [
    Vec3::new(3382.0, 1734.0, -4946.0),
    Vec3::new(3360.0, 1734.0, 495.0),
    Vec3::new(4517.0, 1682.0, -1779.0),
    Vec3::new(4517.0, 1682.0, -2813.0),
    Vec3::new(4522.0, 1727.0, -2296.0),
];
/// `sRingDistance`, by type: the first ring, the second, the outside edge.
const RING_DISTANCE: [[f32; 3]; 3] = [[20.0, 40.0, 60.0], [40.0, 80.0, 120.0], [40.0, 120.0, 160.0]];

pub struct EnYabusameMark {
    pub actor: Actor,
    pub collider: ColliderQuad,
    pub type_index: usize,
    pub sub_type_index: usize,
}

impl EnYabusameMark {
    /// `EnYabusameMark_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        // ATTENTION_RANGE_5.
        actor.target_mode = 5;
        let ty = TYPE.value(actor.params) as usize;
        let z = actor.world_pos.z;
        let sub_type_index = match ty {
            0 => (z > 0.0) as usize,
            1 => 2 + (z < -2000.0) as usize,
            _ => 4,
        };
        actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        if play.save.scene_layer != 4 {
            actor.kill();
        }
        Box::new(EnYabusameMark { actor, collider: ColliderQuad::new(&QUAD_INIT), type_index: ty.min(2), sub_type_index })
    }

    /// Which score a hit at `at` makes: 2, 1 or 0, or none.
    pub fn score(&self, at: Vec3) -> Option<i16> {
        let d = (TARGET_POS[self.sub_type_index] - at).abs().max_element();
        let [first, second, edge] = RING_DISTANCE[self.type_index];
        match d {
            d if d <= first => Some(2),
            d if d > edge => None,
            d if d > second => Some(0),
            _ => Some(1),
        }
    }

    /// `func_80B42F74`.
    fn func_80b42f74(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        let at = Vec3::from_array(self.collider.info.ac_dmg_info.hit_pos.map(|v| v as f32));
        play.with_ss(|ss| ss.hit_mark_spawn_custom_scale(0, 700, at));
        let Some(score) = self.score(at) else { return };
        match score {
            2 => play.audio.play_fanfare(NA_BGM_ITEM_GET | 0x900),
            1 => {
                play.audio.stop_sfx_by_id(NA_SE_SY_TRE_BOX_APPEAR);
                play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
            }
            _ => play.audio.play_sfx_centered(NA_SE_SY_DECIDE),
        }
        play.with_ss(|ss| ss.extra_spawn(at, Vec3::Y * 15.0, Vec3::ZERO, 5, score));
    }
}

impl ActorImpl for EnYabusameMark {
    actor_base!();

    /// `EnYabusameMark_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.func_80b42f74(play);
        let [a, b, c, d] = COLLISION_VERTICES[self.type_index].map(|v| v + self.actor.world_pos);
        self.collider.set_vertices(a, b, c, d);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
    }

    fn has_draw(&self) -> bool {
        false
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Quad(&mut self.collider))
    }
}
