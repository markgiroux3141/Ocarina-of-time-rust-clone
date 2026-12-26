//! `En_Horse_Zelda` (`ovl_En_Horse_Zelda/z_en_horse_zelda.c`) and `En_Horse_Ganon`
//! (`ovl_En_Horse_Ganon/z_en_horse_ganon.c`): Zelda's and Ganondorf's horses as actors of their own.
//! No scene places them and nothing spawns them: the cutscenes' horses are `En_Viewer`'s. The two are
//! the same but for their skin, their way round Hyrule Field and Ganondorf's horse's three paces.
//!
//! Both gallop on the spot (action 0: `EnHorseZelda_Stop`, `func_80A68AF0`); nothing starts action 1,
//! which would take them round fourteen places of Hyrule Field (`sHorseFieldPositions`,
//! `D_80A69248`), 300 a frame at most in turning, faster with Link within 300. It's ported too.
//!
//! Every frame: `Actor_MoveXZGravity`, the floor and walls (20, 55, 100), the focus 70 up, the body's
//! cylinder. The draw tilts them to the ground 30 ahead, draws the skin (`func_800A6330`), then puts
//! the head's sphere on limb 13 for OC (`@bug (game)`, as `EnHorse_SkinCallback1`'s: from the draw,
//! after the frame's collision check).
//!
//! `@bug (game)`: `EnHorseZelda_Update` sets her horse's speed to 0 after its action, so even action 1
//! wouldn't move it.
//!
//! Both overlays are ported whole.
//!
//! Params: none read.
//! Flags: none.

use std::sync::Arc;

use eng_anim::anim::JointTable;
use eng_collision::math3d::{Cylinder16, Sphere16};
use eng_gfx::{DrawCmd, DrawParams, MeshKey};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2, UPDBGCHECKINFO_FLAG_3, UPDBGCHECKINFO_FLAG_4};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::{NA_SE_EV_HORSE_RUN, NA_SE_EV_HORSE_WALK};
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, SkelAnimeStd};
use oot_game::skin::{SkinPlace, SkinSkeleton, apply_anim_transformations, get_limb_pos, skin_draw};
use oot_game::target::yaw_to;

use crate::bg_mori::player_pos;
use crate::en_horse_ganon::{self, ACTOR_EN_HORSE_GANON, D_80A692B8, D_80A69248, S_ANIMATIONS, S_PLAY_SPEEDS};

/// `ACTOR_EN_HORSE_ZELDA` (`actor_table.h`: 0x005B).
pub const ACTOR_EN_HORSE_ZELDA: i16 = 0x005B;
pub const OBJECT: &str = "object_horse_zelda";

/// `En_Horse_Zelda_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_HORSE_ZELDA, name: "En_Horse_Zelda", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Horse_Zelda's configuration (docs/adr/0066-the-actor-schema.md): none.
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sHorseFieldPositions`, the speed 7 at each.
const S_HORSE_FIELD_POSITIONS: [[i16; 3]; 14] = [
    [-1682, -500, 12578],
    [-3288, -500, 13013],
    [-5142, -417, 11630],
    [-5794, -473, 9573],
    [-6765, -500, 8364],
    [-6619, -393, 6919],
    [-5193, 124, 5433],
    [-2970, 2, 4537],
    [-2949, -35, 4527],
    [-1907, -47, 2978],
    [2488, 294, 3628],
    [3089, 378, 4713],
    [1614, -261, 7596],
    [754, -187, 9295],
];
const SPEED_XZ: f32 = 7.0;

/// `sAnimationHeaders` (at 2/3).
const S_ANIMATION_HEADERS: [&str; 1] = ["gHorseZeldaGallopingAnim"];
/// `En_Horse_Zelda`'s `sCylinderInit` (`ColliderCylinderInitType1`: `ocFlags2` `OC2_TYPE_1`);
/// `En_Horse_Ganon`'s has `OC2_UNK1` too.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 40, height: 100, y_shift: 0, pos: [0; 3] },
};

/// `sJntSphElementsInit`: limb 13, centre 0, radius 20, scale 100.
const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 1] = [ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    limb: 13,
    model_sphere: Sphere16 { center: [0, 0, 0], radius: 20 },
    scale: 100,
}];

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1 | OC2_UNK1, shape: COLSHAPE_JNTSPH };

/// `sColChkInfoInit`.
const COL_CHECK_INFO_INIT: CollisionCheckInfoInit = CollisionCheckInfoInit { health: 10, cyl_radius: 35, cyl_height: 100, mass: MASS_HEAVY };

const BAKE_ZELDA: &str = "En_Horse_Zelda/skin";
const BAKE_GANON: &str = "En_Horse_Ganon/skin";

pub fn bakes() -> Vec<MeshBake> {
    [(BAKE_ZELDA, OBJECT, "gHorseZeldaSkel"), (BAKE_GANON, en_horse_ganon::OBJECT, "gHorseGanonSkel")]
        .map(|(name, object, skel)| MeshBake { name: name.into(), object: object.into(), segments: Vec::new(), prelude: Vec::new(), body: BakeBody::Skin { file: object.into(), symbol: skel.into(), limbs: Vec::new() } })
        .into()
}

/// `EnHorseZelda`, `EnHorseGanon`.
pub struct EnHorseCourse {
    pub actor: Actor,
    /// It's `En_Horse_Ganon`.
    pub ganon: bool,
    /// `action`: 0 on the spot, 1 round the field.
    pub action: i32,
    /// `animationIndex`, `currentAnimation`.
    pub animation_index: usize,
    /// `fieldPosIndex`, `unk_1EC`.
    pub field_pos_index: usize,
    /// `soundCount` (Ganondorf's).
    pub sound_count: usize,
    /// `skin.skelAnime`.
    pub skel: SkelAnimeStd,
    skeleton: Arc<SkinSkeleton>,
    anims: Vec<Anim>,
    body_collider: ColliderCylinder,
    head_collider: ColliderJntSph,
}

impl EnHorseCourse {
    /// `EnHorseZelda_Init`, `EnHorseGanon_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let ganon = actor.id == ACTOR_EN_HORSE_GANON;
        let (object, skel, names): (_, _, &[&str]) = if ganon { (en_horse_ganon::OBJECT, "gHorseGanonSkel", &S_ANIMATIONS) } else { (OBJECT, "gHorseZeldaSkel", &S_ANIMATION_HEADERS) };
        let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no assets")).and_then(|assets| {
            let skeleton = assets.pack.skin_skeleton(object, skel)?;
            Ok((skeleton, names.iter().map(|a| assets.animation(object, a)).collect::<anyhow::Result<Vec<_>>>()?))
        });
        let (skeleton, anims) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("{object}: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        // sInitChain: cullingVolumeScale 1200.
        actor.culling_volume_scale = 1200.0;
        actor.scale = Vec3::splat(0.0115);
        actor.gravity = -3.5;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Horse, 20.0);
        actor.speed_xz = 0.0;
        actor.focus_pos = actor.world_pos + Vec3::Y * 70.0;
        actor.col_chk_info.set_info(None, &COL_CHECK_INFO_INIT);
        // Skin_Init, then Animation_PlayOnce(anims[0]); EnHorseZelda_SetupStop the same again,
        // func_80A68AC4 the gallop, looped.
        let mut skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anims[0].clone()));
        skel.play_once(anims[0].clone());
        if ganon {
            let gallop = anims[4].clone();
            let last = gallop.last_frame();
            skel.change(gallop, 1.0, 0.0, last, ANIMMODE_LOOP, 0.0);
        }
        let mut cylinder = CYLINDER_INIT;
        if ganon {
            cylinder.base.oc_flags2 |= OC2_UNK1;
        }
        Box::new(EnHorseCourse {
            actor,
            ganon,
            action: 0,
            animation_index: 0,
            field_pos_index: 0,
            sound_count: 0,
            skel,
            skeleton: Arc::new(skeleton),
            anims,
            body_collider: ColliderCylinder::new(&cylinder),
            head_collider: ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS),
        })
    }

    /// `EnHorseZelda_GetFieldPosition`, `func_80A68660`.
    fn field_position(&self) -> Vec3 {
        let p = if self.ganon { D_80A69248 } else { S_HORSE_FIELD_POSITIONS }[self.field_pos_index];
        Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)
    }

    /// `EnHorseZelda_Move`, `func_80A686A8`.
    fn go(&mut self, play: &PlayState) {
        let mut field_pos = self.field_position();
        if field_pos.distance(self.actor.world_pos) <= 400.0 {
            self.field_pos_index += 1;
            // It turns to the place it reached till the next frame, but for the last one.
            if self.field_pos_index >= S_HORSE_FIELD_POSITIONS.len() {
                self.field_pos_index = 0;
                field_pos = self.field_position();
            }
        }
        let yaw_diff = yaw_to(self.actor.world_pos, field_pos).wrapping_sub(self.actor.world_rot.y);
        self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(yaw_diff.clamp(-300, 300));
        self.actor.shape_rot.y = self.actor.world_rot.y;
        let d = player_pos(play) - self.actor.world_pos;
        let speed = &mut self.actor.speed_xz;
        if (d.x * d.x + d.z * d.z).sqrt() <= 300.0 {
            *speed += if *speed < 12.0 { 1.0 } else { -1.0 };
        } else {
            *speed += if *speed < SPEED_XZ { 0.5 } else { -0.5 };
        }
    }

    /// `EnHorseZelda_Spur`, `func_80A68B20`: the next turn of the pace, by its speed.
    fn spur(&mut self, play: &mut PlayState) {
        self.action = 1;
        let speed = self.actor.speed_xz;
        let old = self.animation_index;
        let (index, speed_mod, play_speed) = if !self.ganon {
            (0, speed / 6.0, 2.0 / 3.0)
        } else if speed <= 3.0 {
            (2, speed / 3.0, S_PLAY_SPEEDS[2])
        } else if speed <= 6.0 {
            (3, speed / 5.0, S_PLAY_SPEEDS[3])
        } else {
            (4, speed / 7.0, S_PLAY_SPEEDS[4])
        };
        self.animation_index = index;
        if index != 2 {
            audio_play_actor_sfx2(play, NA_SE_EV_HORSE_RUN);
        }
        let a = self.anims[index].clone();
        let last = a.last_frame();
        let morph = if index != old { -3.0 } else { 0.0 };
        self.skel.change(a, play_speed * speed_mod * 1.5, 0.0, last, ANIMMODE_ONCE, morph);
    }

    /// `func_80A68870`: Ganondorf's horse's hooves, walking.
    fn func_80a68870(&mut self, play: &mut PlayState) {
        let cur = self.skel.cur_frame;
        if cur > D_80A692B8[self.sound_count] as f32 && (self.sound_count != 0 || cur <= D_80A692B8[1] as f32) {
            audio_play_actor_sfx2(play, NA_SE_EV_HORSE_WALK);
            self.sound_count = (self.sound_count + 1) % 2;
        }
    }

    /// What `Skin_ApplyAnimTransformations` reads of the actor now.
    fn place(&self) -> SkinPlace {
        SkinPlace { scale: self.actor.scale, rot: [self.actor.shape_rot.x, self.actor.shape_rot.y, self.actor.shape_rot.z], pos: self.actor.world_pos, y_offset: self.actor.shape_y_offset }
    }
}

impl ActorImpl for EnHorseCourse {
    fn name(&self) -> &'static str {
        if self.ganon { en_horse_ganon::PROFILE.name } else { PROFILE.name }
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

    /// `EnHorseZelda_Update`, `EnHorseGanon_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.action == 0 {
            // EnHorseZelda_Stop, func_80A68AF0.
            self.actor.speed_xz = 0.0;
            if self.skel.update() && !self.ganon {
                self.skel.play_once(self.anims[0].clone());
            }
        } else {
            // EnHorseZelda_Gallop, func_80A68DB0.
            if self.ganon && self.animation_index == 2 {
                self.func_80a68870(play);
            }
            self.go(play);
            if self.skel.update() {
                self.spur(play);
            }
        }
        if !self.ganon {
            self.actor.speed_xz = 0.0;
        }
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 20.0, 55.0, 100.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
        self.actor.focus_pos = self.actor.world_pos + Vec3::Y * 70.0;
        self.body_collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.body_collider);
    }

    /// The draws' `EnHorseZelda_SetRotate`, `func_80A68E14` (the slope 30 ahead), and
    /// `EnHorseZelda_PostDraw`, `EnHorseGanon_PostDraw` (the head's sphere on its limb).
    fn draw_update(&mut self, play: &mut PlayState) {
        let yaw = self.actor.shape_rot.y;
        let ahead = self.actor.world_pos + Vec3::new(eng_math::sin_s(yaw) * 30.0, 60.0, eng_math::cos_s(yaw) * 30.0);
        let floor_y = play.col.entity_raycast_down(ahead).0;
        self.actor.shape_rot.x = crate::en_horse::atan2_binang(self.actor.world_pos.y - floor_y, 30.0);
        let (mats, skin_mtx) = apply_anim_transformations(&self.skeleton, &self.skel.joint_table, &self.place(), true);
        for e in &mut self.head_collider.elements {
            let c = e.dim.model_sphere.center;
            let dst = get_limb_pos(&skin_mtx, &mats, e.dim.limb as usize, Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32));
            e.dim.world_sphere.center = [dst.x as i16, dst.y as i16, dst.z as i16];
            e.dim.world_sphere.radius = (e.dim.model_sphere.radius as f32 * e.dim.scale) as i16;
        }
        play.collision_check_set_oc(&self.actor, 1, &mut self.head_collider);
    }

    fn render_state(&self) -> RenderState {
        RenderState { joints: Some(JointTable { rot: self.skel.joint_table.clone(), face: 0 }), ..RenderState::of(&self.actor) }
    }

    /// `EnHorseZelda_Draw`, `EnHorseGanon_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let place = SkinPlace { scale: rs.scale, rot: rs.rot, pos: rs.pos, y_offset: rs.y_offset };
        let (transform, bones) = skin_draw(&self.skeleton, &joints.rot, &place, true);
        let bake = if self.ganon { BAKE_GANON } else { BAKE_ZELDA };
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones, params: DrawParams::default() });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            0 => Some(ColliderMut::Cylinder(&mut self.body_collider)),
            1 => Some(ColliderMut::JntSph(&mut self.head_collider)),
            _ => None,
        }
    }
}
