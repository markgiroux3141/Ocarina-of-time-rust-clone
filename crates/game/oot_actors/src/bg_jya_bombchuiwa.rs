//! `Bg_Jya_Bombchuiwa` (`ovl_Bg_Jya_Bombchuiwa/z_bg_jya_bombchuiwa.c`): the rock in the wall of the Spirit
//! Temple's room 4 that a bombchu breaks, letting the sun in: `object_jya_obj`'s `gBombchuiwaDL`,
//! `gBombchuiwa2DL`, and the light's `gBombchuiwaLight1DL`, `gBombchuiwaLight2DL`.
//!
//! An explosion at it starts one-point 3410; eleven frames later it breaks (20 pieces, dust) and the
//! light grows, and with it full `Mir_Ray` 0 is there, the beam the mirror shield turns and the sun
//! switch answers to. With its switch flag set at init (the sun switch sets it) the light is there at
//! once.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's room 4, 0x0023.
//!
//! Params: `switchFlag` bits 0 to 5.
//! Flags: reads switch flag `switchFlag` (the room's `Obj_Lightswitch` sets it).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::NA_SE_EV_WALL_BROKEN;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::effect::kakera::KAKERA_COLOR_NONE;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sys_matrix::MtxF;

use crate::bg_hidan::model_matrix;
use crate::bg_mori::actor_base;
use crate::jya_objects::*;
use crate::mir_ray::ACTOR_MIR_RAY;

/// `ACTOR_BG_JYA_BOMBCHUIWA` (`actor_table.h`: 0x0159).
pub const ACTOR_BG_JYA_BOMBCHUIWA: i16 = 0x0159;

/// `Bg_Jya_Bombchuiwa_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_JYA_BOMBCHUIWA, name: "Bg_Jya_Bombchuiwa", category: ACTORCAT_BG, flags: ACTOR_FLAG_ATTENTION_ENABLED, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set at init: broken, the light in");

/// Bg_Jya_Bombchuiwa's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("at init: it's broken and the light is in. The room's sun switch sets it")],
    todo: false,
    objects: &[ObjectNeed::new(crate::mir_ray::OBJECT)],
    texts: &[],
};

/// The light's two lists, their prim alpha the draw's.
const BAKES: [(&str, &str); 2] = [("Bg_Jya_Bombchuiwa/light1", "gBombchuiwaLight1DL"), ("Bg_Jya_Bombchuiwa/light2", "gBombchuiwaLight2DL")];

/// The light's bakes.
pub fn bakes() -> Vec<MeshBake> {
    BAKES.iter().map(|(name, dl)| prim_bake(name, OBJECT, dl)).collect()
}

/// `dl` of `object` after a `gDPSetPrimColor` the draw sets.
pub fn prim_bake(name: &str, object: &str, dl: &str) -> MeshBake {
    MeshBake {
        name: name.into(),
        object: object.into(),
        segments: vec![(SEG_PRIM, BakeSegment::DynamicColor { env: false, prim: true })],
        prelude: vec![SEG_PRIM],
        body: BakeBody::DLists(vec![(object.into(), dl.into())]),
    }
}
const SEG_PRIM: u8 = 0x0E;

/// A `prim_bake` drawn with `prim`.
pub fn prim_cmd(name: &str, transform: glam::Mat4, prim: [u8; 4]) -> DrawCmd {
    let mut sv = SegmentValues::default();
    sv.prim[SEG_PRIM as usize] = Some(prim);
    DrawCmd { mesh: MeshKey::named(keys::bake(name)), transform, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } }
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForExplosion,
    /// `func_808949B8`: the light growing.
    LightGrows,
}

pub struct BgJyaBombchuiwa {
    pub actor: Actor,
    pub collider: ColliderJntSph,
    pub action: Option<Action>,
    pub timer: i16,
    pub light_ray_intensity: f32,
    /// Bits 0 the rock, 1 its translucent part, 2 the light.
    pub draw_flags: u8,
}

impl BgJyaBombchuiwa {
    /// `BgJyaBombchuiwa_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.target_mode = 3;
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 1000.0;
        actor.culling_volume_downward = 1000.0;
        let collider = ColliderJntSph::new(&target_base(OC1_ON | OC1_TYPE_2, OC2_TYPE_2), &[target_sphere(0x0000_0008, OCELEM_ON, [-300, 0, 0], 40)]);
        // BgJyaBombchuiwa_SetupWaitForExplosion.
        let mut this = BgJyaBombchuiwa { actor, collider, action: Some(Action::WaitForExplosion), timer: 0, light_ray_intensity: 0.0, draw_flags: 3 };
        if play.flags.get_switch(SWITCH_FLAG.value(this.actor.params)) {
            this.spawn_light_ray(play);
        }
        this.actor.set_focus(0.0);
        Box::new(this)
    }

    /// `BgJyaBombchuiwa_Break`.
    fn break_(&self, play: &mut PlayState) {
        let wp = self.actor.world_pos;
        play.with_ss(|ss| {
            for _ in 0..20 {
                let pos = Vec3::new(ss.rand.zero_one() * 10.0 + wp.x - 10.0, ss.rand.zero_one() * 40.0 + wp.y - 20.0, ss.rand.zero_one() * 50.0 + wp.z - 25.0);
                let velocity = Vec3::new(ss.rand.zero_one() * 3.0 - 0.3, ss.rand.zero_one() * 18.0, (ss.rand.zero_one() - 0.5) * 15.0);
                let scale = (ss.rand.zero_one() * 20.0) as i16 + 1;
                let mut arg5 = if scale > 10 { 5 } else { 1 };
                let (mut arg6, mut arg7) = (0xC, 8);
                if ss.rand.zero_one() < 0.4 {
                    arg5 |= 0x40;
                } else {
                    arg5 |= 0x20;
                    if scale < 8 {
                        (arg6, arg7) = (0x46, 0x28);
                    }
                }
                ss.kakera_spawn(pos, velocity, pos, -300, arg5, arg6, arg7, 0, scale, 1, 15, 80, KAKERA_COLOR_NONE, OBJECT_JYA_OBJ, Some((OBJECT, "gBombiwaEffectDL")));
            }
        });
        func_80033480(play, wp, 100.0, 8, 100, 160, 0);
    }

    /// `BgJyaBombchuiwa_WaitForExplosion`.
    fn wait_for_explosion(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 || self.timer > 0 {
            if self.timer == 0 {
                let me = me(play, &self.actor);
                play.onepoint_cutscene_init(3410, -99, me, CAM_ID_MAIN);
            }
            self.timer += 1;
            if self.timer > 10 {
                self.break_(play);
                // BgJyaBombchuiwa_CleanUpAfterExplosion.
                self.action = Some(Action::LightGrows);
                self.draw_flags = 4;
                self.light_ray_intensity = 0.3;
                self.timer = 0;
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 40, NA_SE_EV_WALL_BROKEN);
            }
        } else {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
    }

    /// `BgJyaBombchuiwa_SpawnLightRay`.
    fn spawn_light_ray(&mut self, play: &mut PlayState) {
        self.action = None;
        self.light_ray_intensity = 153.0;
        self.draw_flags = 4;
        if let Err(e) = play.actor_spawn(ACTOR_MIR_RAY, self.actor.world_pos, [0, 0, 0], 0) {
            log::warn!("Bg_Jya_Bombchuiwa: Mir_Ray failed to spawn: {e:?}");
        }
    }
}

impl ActorImpl for BgJyaBombchuiwa {
    actor_base!();

    /// `BgJyaBombchuiwa_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Some(Action::WaitForExplosion) => self.wait_for_explosion(play),
            Some(Action::LightGrows) => {
                self.timer += 1;
                if self.timer & 4 != 0 {
                    func_80033480(play, self.actor.world_pos, 60.0, 3, 100, 100, 0);
                }
                if step_to_f(&mut self.light_ray_intensity, 1.0, 0.028) {
                    self.spawn_light_ray(play);
                }
            }
            None => {}
        }
    }

    /// `BgJyaBombchuiwa_Draw`'s `Collider_UpdateSpheres`.
    fn draw_update(&mut self, _play: &mut PlayState) {
        if self.draw_flags & 1 != 0 {
            self.collider.update_spheres(0, &model_matrix(&self.actor));
        }
    }

    /// `BgJyaBombchuiwa_Draw`, `_DrawRock`, `_DrawLight`: the light at a place of its own.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.draw_flags & 1 != 0 {
            draw_opa(out, "gBombchuiwaDL", rs);
        }
        if self.draw_flags & 2 != 0 {
            draw_xlu(out, "gBombchuiwa2DL", rs);
        }
        if self.draw_flags & 4 != 0 {
            // D_80894F88, D_80894F94.
            let mut m = MtxF::set_translate_rotate_yxz(-920.0, 480.0, -889.0, [0, 0, 0]);
            m.scale(rs.scale.x, rs.scale.y, rs.scale.z);
            for ((bake, _), full) in BAKES.iter().zip([153u32, 255]) {
                let alpha = ((self.light_ray_intensity * full as f32) as u32).min(full);
                out.xlu.push(prim_cmd(bake, m.to_mat4(), [255, 255, 255, alpha as u8]));
            }
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
