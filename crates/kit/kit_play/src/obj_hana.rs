//! A flower, and a small rock and a bush that only stand there: `Obj_Hana` (`ovl_Obj_Hana/z_obj_hana.c`).
//! The rock and the bush have a body that Link bumps into (`MASS_IMMOVABLE`).

use std::sync::Arc;

use eng_collision::math3d::Cylinder16;
use kit_project::Prefab;
use kit_world::actor::Actor;
use kit_world::actor_ctx::{ACTORCAT_PROP, ActorImpl};
use kit_world::collision_check::*;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::things::{Thing, ThingKind};

pub const ACTOR_OBJ_HANA: i16 = 0x014F;

const fn kind(name: &'static str, about: &'static str, look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings: &[], facts: &[], acts: &[] },
        id: ACTOR_OBJ_HANA,
        category: ACTORCAT_PROP,
        flags: 0,
        object: "gameplay_field_keep",
        needs: &[],
        look,
        init: ObjHana::init,
    }
}

pub static KINDS: [ThingKind; 3] =
    [kind("plants/flower", "a flower", 0), kind("rocks/still", "a small rock that only lies there", 1), kind("plants/still_bush", "a bush that only stands there", 2)];

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 8, height: 10, y_shift: 0, pos: [0; 3] },
};

/// `sColChkInfoInit`.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit = CollisionCheckInfoInit { health: 0, cyl_radius: 12, cyl_height: 60, mass: MASS_IMMOVABLE };

/// `HanaParams`.
struct HanaParams {
    dlist: &'static str,
    scale: f32,
    y_offset: f32,
    radius: i16,
    height: i16,
}

/// `sHanaParams`: a flower (`gHanaDL`, no body), a small rock (`gFieldKakeraDL`), a bush
/// (`gFieldBushDL`).
const HANA_PARAMS: [HanaParams; 3] = [
    HanaParams { dlist: "gHanaDL", scale: 0.01, y_offset: 0.0, radius: -1, height: 0 },
    HanaParams { dlist: "gFieldKakeraDL", scale: 0.1, y_offset: 58.0, radius: 10, height: 18 },
    HanaParams { dlist: "gFieldBushDL", scale: 0.4, y_offset: 0.0, radius: 12, height: 44 },
];

pub struct ObjHana {
    pub actor: Actor,
    pub collider: ColliderCylinder,
    thing: Arc<Thing>,
}

impl ObjHana {
    fn params(&self) -> &'static HanaParams {
        &HANA_PARAMS[self.thing.kind.look]
    }

    /// `ObjHana_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let p = &HANA_PARAMS[thing.kind.look];
        // sInitChain: scale 0.01 (overwritten); cullingVolumeDistance 900, cullingVolumeScale 60,
        // cullingVolumeDownward 800.
        actor.culling_volume_distance = 900.0;
        actor.culling_volume_scale = 60.0;
        actor.culling_volume_downward = 800.0;
        actor.scale = glam::Vec3::splat(p.scale);
        actor.shape_y_offset = p.y_offset;
        let mut collider = ColliderCylinder::default();
        if p.radius >= 0 {
            collider = ColliderCylinder::new(&CYLINDER_INIT);
            collider.update(&actor);
            collider.dim.radius = p.radius;
            collider.dim.height = p.height;
            actor.col_chk_info.set_info(None, &COL_CHK_INFO_INIT);
        }
        Box::new(ObjHana { actor, collider, thing })
    }
}

impl ActorImpl for ObjHana {
    fn name(&self) -> &'static str {
        "Obj_Hana"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `ObjHana_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.params().radius >= 0 && self.actor.xz_dist_to_player < 400.0 {
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
    }
    /// `ObjHana_Draw`: `Gfx_DrawDListOpa`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::helpers::gfx_draw_dlist_opa(out, "gameplay_field_keep", self.params().dlist, rs);
    }
    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0 && self.params().radius >= 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
