//! `Bg_Menkuri_Eye` (`ovl_Bg_Menkuri_Eye/z_bg_menkuri_eye.c`): an eye of the four-faced statue in the
//! Gerudo Training Ground's lava room: `object_menkuri_objects`'s `gGTGEyeStatueEyeDL`, red once it's
//! shot.
//!
//! An arrow (or the hookshot: 0x0001F820) that comes at it from in front counts it (`sNumEyesShot`,
//! at most 4) for 416 frames; four counted at once set its switch flag, and it stays red.
//!
//! The whole overlay is ported.
//!
//! The original's: room 4, four, 0x0015.
//!
//! Params: `switchFlag` (all of `params`).
//! Flags: reads and sets switch flag `switchFlag`.

use eng_collision::math3d::Sphere16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source};
use oot_game::audio::sfx::NA_SE_SY_CORRECT_CHIME;
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sys_matrix::MtxF;

use crate::bg_mori::actor_base;
use crate::en_am::NA_SE_EN_AMOS_DAMAGE;

/// `ACTOR_BG_MENKURI_EYE` (`actor_table.h`: 0x0062).
pub const ACTOR_BG_MENKURI_EYE: i16 = 0x0062;
/// `OBJECT_MENKURI_OBJECTS` (0x004D).
pub const OBJECT: &str = "object_menkuri_objects";

/// `Bg_Menkuri_Eye_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_MENKURI_EYE, name: "Bg_Menkuri_Eye", category: ACTORCAT_BG, flags: ACTOR_FLAG_DRAW_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::whole("switchFlag", Kind::SwitchFlag, "set with four eyes shot at once");

/// `world.rot.x`: the way it looks (its draw turns it by `world.rot` whole).
pub const ROT_X: Field = Field::rot("rot.x", Source::RotX, 0, 16, Kind::Rotation, "its tilt, up or down");

/// Bg_Menkuri_Eye's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, ROT_X],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as the fourth eye is shot within 416 frames; the eyes stay red")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `sJntSphInit`, `sJntSphElementsInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_JNTSPH };
const ELEMENT: ColliderJntSphElementInit = ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK4,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0001_F820, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    limb: 1,
    model_sphere: Sphere16 { center: [0, 0, 0], radius: 14 },
    scale: 100,
};

/// The overlay's static: `sNumEyesShot`.
#[derive(Debug, Default)]
pub struct Statics {
    pub num_eyes_shot: i32,
}

const BAKE: &str = "Bg_Menkuri_Eye/eye";
const SEG_ENV: u8 = 0x0E;

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false })],
        prelude: vec![SEG_ENV],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gGTGEyeStatueEyeDL".into())]),
    }]
}

pub struct BgMenkuriEye {
    pub actor: Actor,
    pub collider: ColliderJntSph,
    pub frames_until_disable: i32,
}

impl BgMenkuriEye {
    /// `BgMenkuriEye_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        let mut collider = ColliderJntSph::new(&JNT_SPH_INIT, &[ELEMENT]);
        let p = actor.world_pos;
        let dim = &mut collider.elements[0].dim;
        dim.world_sphere.center = [p.x as i16, p.y as i16, p.z as i16];
        dim.world_sphere.radius = dim.model_sphere.radius;
        if !play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
            play.overlay_static::<Statics>(ACTOR_BG_MENKURI_EYE).num_eyes_shot = 0;
        }
        Box::new(BgMenkuriEye { actor, collider, frames_until_disable: -1 })
    }
}

impl ActorImpl for BgMenkuriEye {
    actor_base!();

    /// `BgMenkuriEye_Update`.
    fn update(&mut self, play: &mut PlayState) {
        let flag = SWITCH_FLAG.value(self.actor.params);
        if !play.flags.get_switch(flag) && self.frames_until_disable != -1 {
            if self.frames_until_disable != 0 {
                self.frames_until_disable -= 1;
            }
            if self.frames_until_disable == 0 {
                self.frames_until_disable = -1;
                play.overlay_static::<Statics>(ACTOR_BG_MENKURI_EYE).num_eyes_shot -= 1;
            }
        }
        let from_in_front = self.collider.base.ac.and_then(|h| play.actors.actor(h)).is_some_and(|a| (a.world_rot.y.wrapping_sub(self.actor.shape_rot.y) as i32).abs() > 0x5000);
        if self.collider.base.ac_flags & AC_HIT != 0 && from_in_front {
            self.collider.base.ac_flags &= !AC_HIT;
            if self.frames_until_disable == -1 {
                audio_play_actor_sfx2(play, NA_SE_EN_AMOS_DAMAGE);
                let n = &mut play.overlay_static::<Statics>(ACTOR_BG_MENKURI_EYE).num_eyes_shot;
                *n = (*n + 1).min(4);
            }
            self.frames_until_disable = 416;
            if play.overlay_static::<Statics>(ACTOR_BG_MENKURI_EYE).num_eyes_shot == 4 {
                play.flags.set_switch(flag);
                play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            }
        }
        if self.frames_until_disable == -1 {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        self.actor.set_focus(0.0);
    }

    /// `BgMenkuriEye_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let lit = play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) || self.frames_until_disable != -1;
        let r = self.actor.world_rot;
        let mut m = MtxF::set_translate(rs.pos.x, rs.pos.y, rs.pos.z);
        m.rotate_zyx(r.x, r.y, r.z);
        m.scale(rs.scale.x, rs.scale.y, rs.scale.z);
        let mut sv = SegmentValues::default();
        sv.env[SEG_ENV as usize] = Some([200, 0, 0, if lit { 255 } else { 0 }]);
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: m.to_mat4(), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
