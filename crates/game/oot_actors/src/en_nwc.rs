//! `En_Nwc` (`ovl_En_Nwc/z_en_nwc.c`): sixteen cucco chicks dropped from 20 up, anywhere within 50 of
//! the actor. Unfinished: all they do is fall (0.1 a frame faster, up to 10) and push off the one
//! before them in the list when they're within 10 of each other. Link's hits land on them
//! (`AC_TYPE_PLAYER`) and do nothing, on spheres of radius 0: the C never sets `worldSphere.radius`.
//!
//! **@bug (game)**: `EnNwc_ChickBgCheck` looks for the floor from the chick's new place, already under
//! the floor it has just fallen into, and finds it only within 1 above; and a chick that lands keeps its
//! falling speed. So **they fall through the floor** and go on falling for good.
//!
//! **@bug (game)**: a chick's shadow is laid on the poly `BgCheck_EntitySphVsWall1` gave it, a wall's:
//! only a chick against a wall has one, at the floor's height and the wall's slope.
//!
//! Placed nowhere and spawned by nothing (`En_Niw`'s own chicks are another actor's). The whole overlay
//! is ported.
//!
//! **Params**: read by nothing.
//! **Flags**: none.

use eng_collision::bgcheck::{IGNORE_ENTITY, PolyId};
use eng_collision::math3d::Sphere16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::collision_check::*;
use oot_game::gbi::setup_dl;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::shadow::func_80038a28;

use crate::bg_mori::actor_base;

/// `ACTOR_EN_NWC` (`actor_table.h`: 0x0135).
pub const ACTOR_EN_NWC: i16 = 0x0135;
pub const OBJECT: &str = "object_nwc";

/// `En_Nwc_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_NWC,
    name: "En_Nwc",
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Nwc's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

/// `CHICK_BG_FLOOR`, `CHICK_BG_WALL`.
pub const CHICK_BG_FLOOR: u8 = 1 << 0;
pub const CHICK_BG_WALL: u8 = 1 << 1;
/// `this->count`: the chicks.
pub const CHICK_COUNT: usize = 16;

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_HIT3, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_JNTSPH };
/// `sJntSphElementInit`, a chick's.
const JNT_SPH_ELEMENT_INIT: ColliderJntSphElementInit = ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK1,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    limb: 0,
    model_sphere: Sphere16 { center: [0; 3], radius: 10 },
    scale: 100,
};

const BAKE_BODY: &str = "En_Nwc/body";
const BAKE_EYES: &str = "En_Nwc/eyes";
const BAKE_BEAK: &str = "En_Nwc/beak";
const BAKE_SHADOW: &str = "En_Nwc/shadow";

/// Segment 1, `play->billboardMtx`: the draw's own transform faces the camera.
const SEG_BILLBOARD: u8 = 0x01;
/// The draw's own commands (a free segment).
const SEG_SETUP: u8 = 0x0B;

/// `EnNwc_DrawChicks`' lists. Each part's setup comes once in the C, after the parts before it, so
/// each has theirs in front of its own.
pub fn bakes() -> Vec<MeshBake> {
    let lists = |l: &[&str]| BakeBody::DLists(l.iter().map(|s| (OBJECT.to_string(), s.to_string())).collect());
    // gDPSetEnvColor(0, 100, 255, 255).
    let env = vec![(0xFB00_0000, 0x0064_FFFF), (0xDF00_0000, 0)];
    let part = |name: &str, l: &[&str]| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_BILLBOARD, BakeSegment::Bytes(crate::en_item00::identity_mtx())), (SEG_SETUP, BakeSegment::Commands(env.clone()))],
        prelude: vec![SEG_SETUP],
        body: lists(l),
    };
    // Gfx_SetupDL_44Xlu, with the prim colour the eyes' setup left (white).
    let mut setup = setup_dl::setup_dl_44();
    setup.0.push((0xFA00_0000, 0xFFFF_FFFF));
    setup.end();
    vec![
        part(BAKE_BODY, &["gCuccoChickSetupBodyDL", "gCuccoChickBodyDL"]),
        part(BAKE_EYES, &["gCuccoChickSetupBodyDL", "gCuccoChickSetupEyeDL", "gCuccoChickEyesDL"]),
        part(BAKE_BEAK, &["gCuccoChickSetupBodyDL", "gCuccoChickSetupEyeDL", "gCuccoChickSetupBeakDL", "gCuccoChickBeakDL"]),
        MeshBake {
            name: BAKE_SHADOW.into(),
            object: OBJECT.into(),
            segments: vec![(SEG_SETUP, BakeSegment::Commands(setup.0))],
            prelude: vec![SEG_SETUP],
            body: lists(&["gCuccoChickSetupShadowDL", "gCuccoChickShadowDL"]),
        },
    ]
}

/// `EnNwcChick` (its `type` is always `CHICK_NORMAL`; its `rot` stays 0).
#[derive(Debug, Clone, Copy, Default)]
pub struct EnNwcChick {
    pub bg_flags: u8,
    pub floor_y: f32,
    pub pos: Vec3,
    pub last_pos: Vec3,
    pub vel_y: f32,
    pub height: u16,
    pub floor_poly: Option<PolyId>,
}

impl EnNwcChick {
    /// `EnNwc_ChickBgCheck`.
    fn bg_check(&mut self, play: &PlayState) {
        self.bg_flags &= !CHICK_BG_WALL & !CHICK_BG_FLOOR;
        // BgCheck_EntitySphVsWall1.
        let (hit, out_pos, poly) = play.col.check_wall(IGNORE_ENTITY, self.pos, self.last_pos, 10.0, 20.0, 0);
        self.floor_poly = poly;
        if hit {
            self.bg_flags |= CHICK_BG_WALL;
        }
        // @bug (game): from out_pos, with nothing added to its height, the floor it fell into is
        // over the ray.
        self.floor_y = play.col.entity_raycast_down(out_pos).0;
        let dy = self.floor_y - self.pos.y;
        if (0.0..40.0).contains(&dy) {
            self.pos.y = self.floor_y;
            self.bg_flags |= CHICK_BG_FLOOR;
        }
    }

    /// `EnNwc_ChickFall`.
    fn fall(&mut self, play: &PlayState) {
        self.vel_y -= 0.1;
        if self.vel_y < -10.0 {
            self.vel_y = -10.0;
        }
        self.pos.y += self.vel_y;
        self.bg_check(play);
    }
}

pub struct EnNwc {
    pub actor: Actor,
    pub collider: ColliderJntSph,
    pub chicks: [EnNwcChick; CHICK_COUNT],
}

impl EnNwc {
    /// `EnNwc_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let collider = ColliderJntSph::new(&JNT_SPH_INIT, &[JNT_SPH_ELEMENT_INIT; CHICK_COUNT]);
        let mut chicks = [EnNwcChick::default(); CHICK_COUNT];
        for c in &mut chicks {
            c.pos.x = actor.world_pos.x + (play.rand.zero_one() * 100.0 - 50.0);
            c.pos.y = actor.world_pos.y + 20.0;
            c.pos.z = actor.world_pos.z + (play.rand.zero_one() * 100.0 - 50.0);
            c.height = 5;
        }
        Box::new(EnNwc { actor, collider, chicks })
    }

    /// `EnNwc_UpdateChicks`.
    fn update_chicks(&mut self, play: &PlayState) {
        // (The first's x and z aren't set in the C: its height keeps them from being read.)
        let mut prev = Vec3::new(0.0, 99999.9, 0.0);
        for (chick, element) in self.chicks.iter_mut().zip(&mut self.collider.elements) {
            chick.last_pos = chick.pos;
            chick.fall(play);
            element.dim.world_sphere.center = [chick.pos.x, chick.pos.y, chick.pos.z].map(|v| v as i32 as i16);
            if (chick.pos.y - prev.y).abs() < 10.0 {
                let (dx, dz) = (chick.pos.x - prev.x, chick.pos.z - prev.z);
                let d = dx * dx + dz * dz;
                if d < 10.0 * 10.0 {
                    if d != 0.0 {
                        chick.pos.x += dx / d.sqrt();
                        chick.pos.z += dz / d.sqrt();
                    } else {
                        chick.pos.x += 1.0;
                        chick.pos.z += 1.0;
                    }
                }
            }
            prev = chick.pos;
        }
    }
}

impl ActorImpl for EnNwc {
    actor_base!();

    /// `EnNwc_Update`: `EnNwc_Idle`.
    fn update(&mut self, play: &mut PlayState) {
        self.update_chicks(play);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
    }

    /// The chicks' places and floors.
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.values = self.chicks.iter().flat_map(|c| [c.pos.x, c.pos.y, c.pos.z, c.floor_y]).collect();
        rs
    }

    /// `EnNwc_DrawChicks`: every body, every pair of eyes, every beak, then the shadows.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let chicks: Vec<(Vec3, f32, &EnNwcChick)> = rs.values.chunks_exact(4).zip(&self.chicks).map(|(v, c)| (Vec3::new(v[0], v[1], v[2]), v[3], c)).collect();
        let cmd = |bake: &str, transform: Mat4| DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params: DrawParams::default() };
        for bake in [BAKE_BODY, BAKE_EYES, BAKE_BEAK] {
            for (pos, _, c) in &chicks {
                let m = Mat4::from_translation(*pos + Vec3::Y * c.height as f32) * Mat4::from_scale(Vec3::splat(0.01));
                // gCuccoChickBodyDL's gSPMatrix of segment 1.
                out.xlu.push(cmd(bake, if bake == BAKE_BODY { m * view.billboard } else { m }));
            }
        }
        for (pos, floor_y, c) in &chicks {
            if let Some(p) = c.floor_poly {
                out.xlu.push(cmd(BAKE_SHADOW, func_80038a28(play.col.poly(p).normal, Vec3::new(pos.x, *floor_y, pos.z))));
            }
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
