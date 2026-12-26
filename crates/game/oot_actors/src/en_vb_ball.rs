//! `En_Vb_Ball` (`ovl_En_Vb_Ball/z_en_vb_ball.c`): what falls in Volvagia's room, by params:
//!
//! - **A rock** (100, `gVolvagiaRockDL`), which `Boss_Fd` knocks off the ceiling, `world.rot.z` /
//!   10000 big: on the floor it breaks into two of half the size (101), with a quake, debris and
//!   dust; those break up in turn. Its cylinder hurts Link (0x20) all the way; its shadow is a
//!   circle at the floor.
//! - **A bone** (200 and up, `gVolvagiaRibsDL`): `Boss_Fd`'s segment `params` - 200 at his death.
//!   It bounces out from the middle until it's in the lava (under 50).
//!
//! The debris and dust are `Boss_Fd`'s particles, through `parent` (the rocks' halves get it
//! too).
//!
//! **@bug (game)**: `En_Vb_Ball_Profile`'s id is 0 (`ACTOR_PLAYER`), so a rock's `actor.id` says
//! it's Link; nothing here asks. The number of halves is 2 either way of its test on params.
//!
//! Placed nowhere: spawned by `Boss_Fd` and by itself.
//!
//! **Params**: what it is, above. `world.rot.z`: a rock's size.
//! **Flags**: none.

use eng_collision::math3d::Cylinder16;
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorImpl, ActorProfile, cur_sfx_pos};
use oot_game::actor_schema::{ActorSchema, Field, Kind, Source};
use oot_game::audio::sfx::*;
use oot_game::camera::f_atan2f;
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, MeshBake};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::shadow;
use oot_game::sys_matrix::MtxF;

use crate::bg_mori::{actor_base, draw_opa};
use crate::boss_fd::{BAKE_RIBS, OBJECT, centered, spawn_debris, spawn_dust, upward, with_effects};
use crate::boss_fd2::{NA_SE_EN_VALVAISA_LAND, player_body_hit};
use crate::en_fhg_fire::fatan2_binang;

/// `ACTOR_EN_VB_BALL` (`actor_table.h`).
pub const ACTOR_EN_VB_BALL: i16 = 0x00AD;
/// Its params.
pub const ROCK: i16 = 100;
pub const HALF_ROCK: i16 = 101;
pub const BONES: i16 = 200;

/// `En_Vb_Ball_Profile`: @bug (game), its id is 0, not `ACTOR_EN_VB_BALL`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: 0,
    name: "En_Vb_Ball",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The whole params.
pub const KIND: Field = Field::whole(
    "params",
    Kind::Named(&[(ROCK as i32, "a rock"), (HALF_ROCK as i32, "half a rock"), (BONES as i32, "a bone (to 217: which segment's; an odd one sounds)")]),
    "what falls",
);
/// `world.rot.z`.
pub const SIZE: Field = Field::rot("size", Source::RotZ, 0, 16, Kind::Range(0, 0x7FFF), "its scale, times 10000 (Boss_Fd's: 130 to 179)").when("params", &[ROCK as i32, HALF_ROCK as i32]);

/// En_Vb_Ball's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[KIND, SIZE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sCylinderInit`.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit {
        col_type: COL_MATERIAL_NONE,
        at_flags: AT_ON | AT_TYPE_ENEMY,
        ac_flags: AC_ON | AC_TYPE_PLAYER,
        oc_flags1: OC1_ON | OC1_TYPE_ALL,
        oc_flags2: OC2_TYPE_1,
        shape: COLSHAPE_CYLINDER,
    },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK6,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0010_0700, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x20 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0010_0700, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 30, y_shift: 10, pos: [0; 3] },
};

pub struct EnVbBall {
    pub actor: Actor,
    /// (`unkTimer1`, `unkTimer2` only count.)
    pub x_rot_vel: f32,
    pub y_rot_vel: f32,
    pub shadow_size: f32,
    pub shadow_opacity: f32,
    pub collider: ColliderCylinder,
}

const BAKE_ROCK: &str = "En_Vb_Ball/rock";

/// The rock (the bones are `Boss_Fd`'s).
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake { name: BAKE_ROCK.into(), object: OBJECT.into(), segments: vec![], prelude: vec![], body: BakeBody::DLists(vec![(OBJECT.into(), "gVolvagiaRockDL".into())]) }]
}

impl EnVbBall {
    /// `EnVbBall_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = EnVbBall { actor, x_rot_vel: 0.0, y_rot_vel: 0.0, shadow_size: 0.0, shadow_opacity: 0.0, collider: ColliderCylinder::new(&CYLINDER_INIT) };
        if this.is_bone() {
            this.y_rot_vel = play.rand.centered_float(0x300 as f32);
            this.x_rot_vel = play.rand.centered_float(0x300 as f32);
            let up = play.rand.zero_float(3.0);
            this.thrown_out(2.0);
            this.actor.velocity.y = up;
            this.actor.gravity = -0.8;
        } else {
            let scale = SIZE.get(this.actor.world_rot.z) as f32 / 10000.0;
            this.actor.scale = Vec3::splat(scale);
            this.collider.dim.radius = (scale * 3000.0) as i16;
            this.collider.dim.height = (scale * 5000.0) as i16;
            this.collider.dim.y_shift = (scale * -2500.0) as i16;
            this.x_rot_vel = play.rand.centered_float(0x2000 as f32);
            this.y_rot_vel = play.rand.centered_float(0x2000 as f32);
            this.shadow_size = scale * 68.0;
        }
        Box::new(this)
    }

    fn is_bone(&self) -> bool {
        KIND.get(self.actor.params) >= BONES
    }

    /// Its x and z velocity `speed` away from the room's middle.
    fn thrown_out(&mut self, speed: f32) {
        let angle = f_atan2f(self.actor.world_pos.x, self.actor.world_pos.z);
        self.actor.velocity.x = angle.sin() * speed;
        self.actor.velocity.z = angle.cos() * speed;
    }

    fn landed(&mut self, play: &PlayState) -> bool {
        self.actor.update_bg_check_info(&play.col, 50.0, 50.0, 100.0, UPDBGCHECKINFO_FLAG_2);
        self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && self.actor.velocity.y <= 0.0
    }

    /// `EnVbBall_UpdateBones`.
    fn update_bones(&mut self, play: &mut PlayState) {
        if self.landed(play) {
            self.x_rot_vel = play.rand.centered_float(0x4000 as f32);
            self.y_rot_vel = play.rand.centered_float(0x4000 as f32);
            self.thrown_out(10.0);
            self.actor.velocity.y *= -0.5;
            if KIND.get(self.actor.params) & 1 != 0 {
                let me = cur_sfx_pos(play);
                play.audio.play_sfx_at_pos(me, NA_SE_EN_VALVAISA_LAND);
            }
            let floor = Vec3::new(self.actor.world_pos.x, self.actor.floor_height + 10.0, self.actor.world_pos.z);
            with_effects(play, self.actor.parent, |fx, rand| {
                for _ in 0..10 {
                    let vel = upward(rand, 8.0, 1.0, 0.0);
                    let x = rand.centered_float(20.0);
                    let pos = floor + Vec3::new(x, 0.0, rand.centered_float(20.0));
                    spawn_dust(fx, pos, vel, Vec3::Y * 0.3, rand.zero_float(80.0) + 200.0);
                }
            });
        }
        if self.actor.world_pos.y < 50.0 {
            self.actor.kill();
        }
    }

    /// A rock on the floor: into two halves (`params` 100 or 101), or the last debris.
    fn shatter(&mut self, play: &mut PlayState) {
        let (pos, parent, params) = (self.actor.world_pos, self.actor.parent, KIND.get(self.actor.params));
        self.actor.kill();
        if params != ROCK && params != HALF_ROCK {
            with_effects(play, parent, |fx, rand| {
                for _ in 0..5 {
                    let vel = upward(rand, 10.0, 3.0, 3.0);
                    let at = centered(rand, 5.0, 5.0, 5.0) + pos;
                    let scale = (rand.zero_float(12.0) as i16 + 15) as f32;
                    spawn_debris(fx, rand, at, vel, -Vec3::Y, scale);
                }
            });
            return;
        }
        if params == ROCK {
            play.actor_request_quake_and_rumble(self.actor.xyz_dist_to_player_sq, 5, 10);
        }
        let size = (SIZE.get(self.actor.world_rot.z) as f32 * 0.5) as i16;
        for i in 0..2 {
            let offset = if params == ROCK { upward(&mut play.rand, 13.0, 5.0, 6.0) } else { upward(&mut play.rand, 10.0, 3.0, 4.0) };
            match play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_VB_BALL, pos + offset, [0, 0, size], params + 1) {
                Ok(h) => {
                    if i == 0 && params == ROCK {
                        play.audio.play_sfx_at_pos(SfxPos::Actor(h), NA_SE_EN_VALVAISA_ROCK);
                    }
                    if let Some(half) = play.actors.downcast_mut::<EnVbBall>(h) {
                        half.actor.parent = parent;
                        half.actor.velocity = offset;
                        half.y_rot_vel = 0.0;
                        half.x_rot_vel = 0x1000 as f32 / 10.0 * (offset.x * offset.x + offset.z * offset.z).sqrt();
                        half.actor.shape_rot.y = fatan2_binang(offset.x, offset.z);
                        half.shadow_opacity = 200.0;
                    }
                }
                Err(e) => log::warn!("En_Vb_Ball: half a rock not spawned: {e:?}"),
            }
        }
        with_effects(play, parent, |fx, rand| {
            for _ in 0..15 {
                let vel = upward(rand, 25.0, 5.0, 8.0);
                let at = centered(rand, 10.0, 10.0, 10.0) + pos;
                let scale = (rand.zero_float(12.0) as i16 + 15) as f32;
                spawn_debris(fx, rand, at, vel, -Vec3::Y, scale);
            }
            for _ in 0..10 {
                let vel = upward(rand, 8.0, 1.0, 0.0);
                let at = centered(rand, 30.0, 30.0, 30.0) + pos;
                spawn_dust(fx, at, vel, Vec3::Y * 0.5, rand.zero_float(100.0) + 350.0);
            }
        });
    }
}

impl ActorImpl for EnVbBall {
    actor_base!();

    /// `EnVbBall_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_add(self.x_rot_vel as i32 as i16);
        self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(self.y_rot_vel as i32 as i16);
        self.actor.velocity.y += -1.0;
        self.actor.gravity = -1.0;
        self.actor.update_pos();
        if self.is_bone() {
            self.update_bones(play);
            return;
        }
        eng_math::approach_f(&mut self.shadow_opacity, 175.0, 1.0, 40.0);
        let radius = self.actor.scale.y * 1700.0;
        self.actor.world_pos.y -= radius;
        let landed = self.landed(play);
        self.actor.world_pos.y += radius;
        if landed {
            self.shatter(play);
        }
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            player_body_hit(play);
        }
        self.collider.update(&self.actor);
        play.collision_check_set_at(&self.actor, 0, &mut self.collider);
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        r.values = vec![self.shadow_opacity];
        r
    }

    /// `EnVbBall_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.is_bone() {
            draw_opa(out, BAKE_RIBS, rs);
            return;
        }
        draw_opa(out, BAKE_ROCK, rs);
        let mut m = MtxF::set_translate(rs.pos.x, 100.0, rs.pos.z);
        m.scale(self.shadow_size, 1.0, self.shadow_size);
        let alpha = rs.values.first().map_or(0, |&v| v as i32 as u8);
        out.xlu.push(shadow::shadow_cmd(shadow::BAKE_CIRCLE, m.to_mat4(), [0, 0, 0], alpha));
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0 && !self.is_bone()).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
