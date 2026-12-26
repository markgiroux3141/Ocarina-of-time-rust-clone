//! `Bg_Haka_Sgami` (`ovl_Bg_Haka_Sgami/z_bg_haka_sgami.c`): the spinning scythes: two blades on a
//! post, round and round.
//!
//! The original places it in the Shadow Temple (room 6, 0x0000; room 16, 0x0001: seen only through
//! the Lens of Truth) and in the Ice Cavern (room 3, 0x0100: the cavern's own, of ice).
//!
//! - It waits for its model's object (`BgHakaSgami_SetupSpin`), then turns (`BgHakaSgami_Spin`) at
//!   512 ± 256 binary degrees a frame, faster and slower over 32 frames, but not while Link talks, is
//!   dead or is in a cutscene (`BgHakaSgami_Update`).
//! - Its blades (two triangles each, `sTrisElementsInit`: the first pair the Shadow Temple's, the
//!   second the Ice Cavern's) cut Link for 4; its post (`scytheCenterCollider`) only stops him.
//! - Each blade leaves a trail (`EffectBlure1`), the invisible one's only with the Lens on
//!   (`actorCtx.lensActive`, `ActorContext::lens_active`: nothing turns it on till the Lens itself is
//!   ported, Phase 17).
//!
//! The whole overlay is ported. The invisible one is hidden here as `Actor_DrawAll` hides an actor
//! with `ACTOR_FLAG_REACT_TO_LENS`.
//!
//! **@bug (game)**: the C's names for the kinds (0 `SCYTHE_TRAP_SHADOW_TEMPLE`, 1
//! `SCYTHE_TRAP_SHADOW_TEMPLE_INVISIBLE`, 2 `SCYTHE_TRAP_ICE_CAVERN`) aren't what the params mean:
//! the Ice Cavern's is 1, and 2 or more would read past the trail's two rows (here: the last).
//!
//! Params: `params` bits 8 to 15, the kind (0 the Shadow Temple's, 1 the Ice Cavern's), which init
//! writes over the params; `unk_151` bits 0 to 7, not 0: seen only through the Lens.
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::*;
use oot_game::effect::EffectInit;
use oot_game::effect::blure::{EffectBlureInit, EffectBlureInit1};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::player::{STATE1_6, STATE1_7, STATE1_28, STATE1_29};

/// `ACTOR_BG_HAKA_SGAMI` (`actor_table.h`: 0x00B1).
pub const ACTOR_BG_HAKA_SGAMI: i16 = 0x00B1;

/// `Bg_Haka_Sgami_Profile`: `ACTORCAT_PROP`, `FLAGS` (attention-enabled, always updating till its
/// object's in).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_HAKA_SGAMI,
    name: "Bg_Haka_Sgami",
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: "gameplay_keep",
    schema: &SCHEMA,
};

/// `PARAMS_GET_U(params, 0, 8)`: seen only through the Lens.
pub const UNK_151: Field = Field::params("unk_151", 0, 8, Kind::Named(&[(0, "seen"), (1, "seen only through the Lens")]), "whether it takes the Lens of Truth to see it");
/// `PARAMS_GET_U(params, 8, 8)`: the kind.
pub const KIND: Field = Field::params("params", 8, 8, Kind::Named(&[(0, "the Shadow Temple's"), (1, "the Ice Cavern's")]), "which scythe: its model, its blades and its post");

/// Bg_Haka_Sgami's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNK_151, KIND],
    flags: &[],
    todo: false,
    // Without it the scythe is gone at once.
    objects: &[ObjectNeed::new("object_haka_objects").when("params", &[0]), ObjectNeed::new("object_ice_objects").when("params", &[1])],
    texts: &[],
};

/// `OBJECT_HAKA_OBJECTS`, `OBJECT_ICE_OBJECTS` (`object_table.h`: 0x0069, 0x006B).
const OBJECT_HAKA_OBJECTS: i16 = 0x0069;
const OBJECT_ICE_OBJECTS: i16 = 0x006B;
/// The Shadow Temple's scythe, and the Ice Cavern's.
pub const HAKA_DL: (&str, &str) = ("object_haka_objects", "object_haka_objects_DL_00BF20");
pub const ICE_DL: (&str, &str) = ("object_ice_objects", "object_ice_objects_DL_0021F0");

/// `NA_SE_EV_ROLLCUTTER_MOTOR` (`environmentbank_table.h`: 0x284C).
pub const NA_SE_EV_ROLLCUTTER_MOTOR: u16 = 0x284C;
/// `SCYTHE_SPIN_TIME`.
pub const SCYTHE_SPIN_TIME: i16 = 32;
/// `ATTENTION_RANGE_4` (`actor.h`).
const ATTENTION_RANGE_4: u8 = 4;
/// `LENS_MODE_SHOW_ACTORS` (`room.h`).
const LENS_MODE_SHOW_ACTORS: u8 = 0;

/// One of `sTrisElementsInit`'s: cutting Link for 4 (`DMG_UNBLOCKABLE`: his shield's no help).
const fn blade(vtx: [Vec3; 3]) -> ColliderTrisElementInit {
    ColliderTrisElementInit {
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK2,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x2000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x04 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
            ac_elem_flags: ACELEM_NONE,
            oc_elem_flags: OCELEM_NONE,
        },
        vtx,
    }
}

/// `sTrisElementsInit`: a blade of the Shadow Temple's (two), and of the Ice Cavern's.
pub const TRIS_ELEMENTS: [ColliderTrisElementInit; 4] = [
    blade([Vec3::new(365.0, 45.0, 27.0), Vec3::new(130.0, 45.0, 150.0), Vec3::new(290.0, 45.0, 145.0)]),
    blade([Vec3::new(250.0, 45.0, 90.0), Vec3::new(50.0, 45.0, 80.0), Vec3::new(160.0, 45.0, 160.0)]),
    blade([Vec3::new(-305.0, 33.0, -7.0), Vec3::new(-220.0, 33.0, 40.0), Vec3::new(-130.0, 33.0, -5.0)]),
    blade([Vec3::new(-190.0, 33.0, 40.0), Vec3::new(-30.0, 33.0, 15.0), Vec3::new(-70.0, 33.0, -30.0)]),
];

/// `sTrisInit`.
const TRIS_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_TRIS };

/// `sCylinderInit`: its post, 80 by 130 (the Ice Cavern's 30 by 70).
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 80, height: 130, y_shift: 0, pos: [0, 0, 0] },
};

/// `sColChkInfoInit`.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit = CollisionCheckInfoInit { health: 0, cyl_radius: 80, cyl_height: 130, mass: MASS_IMMOVABLE };

/// `BgHakaSgami_Spin`'s `blureEffectVertices1` and `blureEffectVertices2`, by kind: a blade's tip and
/// the inner end of its edge.
const BLURE_EFFECT_VERTICES_1: [Vec3; 2] = [Vec3::new(380.0, 50.0, 50.0), Vec3::new(310.0, 33.0, 0.0)];
const BLURE_EFFECT_VERTICES_2: [Vec3; 2] = [Vec3::new(-20.0, 50.0, 130.0), Vec3::new(-50.0, 33.0, 20.0)];

/// `BgHakaSgami_Init`'s `blureInit`.
const BLURE_INIT: EffectBlureInit1 = EffectBlureInit1 {
    p1_start_color: [250, 250, 250, 200],
    p2_start_color: [200, 200, 200, 130],
    p1_end_color: [200, 200, 200, 60],
    p2_end_color: [150, 150, 150, 20],
    elem_duration: 10,
    unk_flag: 0,
    calc_mode: 2,
};

const COL_SCYTHE: u8 = 0;
const COL_CENTER: u8 = 1;

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `BgHakaSgami_SetupSpin`.
    SetupSpin,
    /// `BgHakaSgami_Spin`.
    Spin,
}

pub struct BgHakaSgami {
    /// `actor.params` is the kind.
    pub actor: Actor,
    pub action: Action,
    pub required_object_slot: Option<usize>,
    /// Seen only through the Lens when not 0.
    pub unk_151: i8,
    pub timer: i16,
    pub blure_effect_index: [usize; 2],
    pub scythe_center_collider: ColliderCylinder,
    pub scythe_collider: ColliderTris,
    /// `actor.draw`: set once its object's in.
    pub drawn: bool,
}

/// `v` turned by the yaw whose sine and cosine these are, about `at`.
fn turned(at: Vec3, v: Vec3, sin: f32, cos: f32) -> Vec3 {
    Vec3::new(at.x + v.z * sin + v.x * cos, at.y + v.y, at.z + v.z * cos - v.x * sin)
}

/// `v` on the other side of the post at `at` (its height its own).
fn opposite(at: Vec3, v: Vec3) -> Vec3 {
    Vec3::new((2.0 * at.x) - v.x, v.y, (2.0 * at.z) - v.z)
}

impl BgHakaSgami {
    /// `BgHakaSgami_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_scale = 1000.0;
        actor.target_mode = ATTENTION_RANGE_4;
        actor.scale = Vec3::splat(0.1);
        let unk_151 = UNK_151.get(actor.params) as i8;
        let kind = KIND.get(actor.params);
        actor.params = kind; // schema: the kind, written over the params.
        if unk_151 != 0 {
            actor.flags |= ACTOR_FLAG_REACT_TO_LENS;
        }
        let mut scythe_center_collider = ColliderCylinder::new(&CYLINDER_INIT);
        let p = actor.world_pos;
        scythe_center_collider.dim.pos = [p.x as i16, p.y as i16, p.z as i16];
        actor.col_chk_info.set_info(None, &COL_CHK_INFO_INIT);
        let blure_effect_index = [(); 2].map(|_| play.effect_add(EffectInit::Blure(EffectBlureInit::One(BLURE_INIT))));
        let required_object_slot = if kind == 0 {
            actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            play.object_ctx.get_index(OBJECT_HAKA_OBJECTS)
        } else {
            scythe_center_collider.dim.radius = 30;
            scythe_center_collider.dim.height = 70;
            actor.set_focus(40.0);
            play.object_ctx.get_index(OBJECT_ICE_OBJECTS)
        };
        if required_object_slot.is_none() {
            actor.kill();
        }
        Box::new(BgHakaSgami {
            actor,
            action: Action::SetupSpin,
            required_object_slot,
            unk_151,
            timer: 0,
            blure_effect_index,
            scythe_center_collider,
            scythe_collider: ColliderTris::new(&TRIS_INIT, &TRIS_ELEMENTS),
            drawn: false,
        })
    }

    /// `actor.params` as init leaves them: the kind.
    pub fn kind(&self) -> i16 {
        // schema: `params`' own bits, written over them at init.
        self.actor.params
    }

    /// `BgHakaSgami_SetupSpin`.
    fn setup_spin(&mut self, play: &PlayState) {
        if self.required_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
            self.actor.obj_bank_index = self.required_object_slot;
            self.drawn = true;
            self.timer = SCYTHE_SPIN_TIME;
            self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
            self.action = Action::Spin;
        }
    }

    /// `BgHakaSgami_Spin`.
    fn spin(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            self.timer -= 1;
        }
        let turn = ((512.0 * (self.timer as f32 * (std::f32::consts::PI / 16.0)).sin()) as i32 as i16 as i32 + 0x400) >> 1;
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(turn as i16);
        if self.timer == 0 {
            self.timer = SCYTHE_SPIN_TIME;
        }
        let (sin, cos) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let at = self.actor.world_pos;

        let iterate_count = if self.kind() != 0 { 4 } else { 2 };
        for i in iterate_count - 2..iterate_count {
            let [a, b, c] = TRIS_ELEMENTS[i].vtx.map(|v| turned(at, v, sin, cos));
            self.scythe_collider.set_vertices(i, a, b, c);
            let [a, b, c] = [a, b, c].map(|v| opposite(at, v));
            self.scythe_collider.set_vertices((i + 2) % 4, a, b, c);
        }

        if self.unk_151 == 0 || play.actors.lens_active {
            // @bug (game): a kind over 1 reads past these.
            let row = (self.kind() as usize).min(BLURE_EFFECT_VERTICES_1.len() - 1);
            let v1 = turned(at, BLURE_EFFECT_VERTICES_1[row], sin, cos);
            let v2 = turned(at, BLURE_EFFECT_VERTICES_2[row], sin, cos);
            let edges = [(v1, v2), (opposite(at, v1), opposite(at, v2))];
            for (index, (p1, p2)) in self.blure_effect_index.into_iter().zip(edges) {
                if let Some(b) = play.effect_blure_mut(index) {
                    b.add_vertex(p1, p2);
                }
            }
        }

        play.collision_check_set_at(&self.actor, COL_SCYTHE, &mut self.scythe_collider);
        play.collision_check_set_oc(&self.actor, COL_CENTER, &mut self.scythe_center_collider);
        self.actor.play_sfx_flagged(NA_SE_EV_ROLLCUTTER_MOTOR - SFX_FLAG);
    }

    /// `Actor_DrawAll`'s test for `ACTOR_FLAG_REACT_TO_LENS` with the Lens off.
    // shared: Actor_DrawAll's lens check (z_actor.c), as `en_floormas.rs` has it.
    pub fn lens_hidden(&self, play: &PlayState) -> bool {
        self.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0 && !play.actors.lens_active && (play.room_ctx.cur.lens_mode == LENS_MODE_SHOW_ACTORS || self.actor.room != play.room_ctx.cur.num)
    }
}

impl ActorImpl for BgHakaSgami {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `BgHakaSgami_Update`: still while Link talks, is dead, or is held by a cutscene.
    fn update(&mut self, play: &mut PlayState) {
        // PLAYER_STATE1_TALKING, _DEAD, _28, _29.
        let held = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|p| p.state_flags1() & (STATE1_6 | STATE1_7 | STATE1_28 | STATE1_29) != 0);
        match self.action {
            Action::SetupSpin => self.setup_spin(play),
            Action::Spin if !held => self.spin(play),
            Action::Spin => {}
        }
    }

    /// `BgHakaSgami_Destroy`: its trails.
    fn destroy(&mut self, play: &mut PlayState) {
        for index in self.blure_effect_index {
            play.effect_delete(index);
        }
    }

    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }

    /// `BgHakaSgami_Draw`: the Shadow Temple's (the invisible one in the translucent list:
    /// `Gfx_DrawDListXlu`) or the Ice Cavern's.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if !self.drawn || self.lens_hidden(play) {
            return;
        }
        let cmd = |(file, symbol): (&str, &str)| DrawCmd::new(MeshKey::named(keys::mesh(file, symbol)), actor_draw_matrix(rs));
        if self.unk_151 != 0 {
            out.xlu.push(cmd(HAKA_DL));
        } else if self.kind() == 0 {
            out.opa.push(cmd(HAKA_DL));
        } else {
            out.opa.push(cmd(ICE_DL));
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL_SCYTHE => Some(ColliderMut::Tris(&mut self.scythe_collider)),
            COL_CENTER => Some(ColliderMut::Cylinder(&mut self.scythe_center_collider)),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
