//! `En_Fd_Fire` (`ovl_En_Fd_Fire/z_en_fd_fire.c`): the flames a Flare Dancer (`En_Fd`) throws as it
//! spins, eight at a time in a ring. Never placed: `EnFd_SpawnChildFire` makes them, its children.
//!
//! - **Thrown** (`func_80A0E70C`): up at 12 (gravity -0.6) and outwards at 5, to the ring's place:
//!   as far from the Dancer as Link was when it was made (`spawnRadius`), at its own yaw.
//! - **On the ground**, the orange ones (Link over 160 away) stay where they are for 300 frames
//!   (`EnFdFire_WaitToDie`); the blue ones (Link nearer) dance at him for 200
//!   (`EnFdFire_DanceTowardsPlayer`): hops of 5 slowing to nothing, each at its own place of twelve
//!   round him (120 off), the places changing every ten frames.
//! - **Going out** (`EnFdFire_Disappear`): shrinking, its shadow with it, when its time is up, when
//!   it's hit (`0x0D840008`: explosions, the Master Sword's or the Biggoron's Sword's spin and jump
//!   attacks, ice magic), or when the Dancer dies.
//!
//! It hurts Link (8, with fire) and is a circle shadow of 20. Drawn as `gEffFire1DL` turned to the
//! camera, leaning and squashed by its way across the screen, scrolling at its own rate
//! (`tile2Y`), yellow into red or white into blue.
//!
//! **@bug (game)**, kept: `EnFdFire_DanceTowardsPlayer`'s `angles` are degrees, given to `sinf` and
//! `cosf` as radians (as `En_Dodojr`'s); `ocFlags2`'s test (`OC2_HIT_PLAYER`) never holds, as the
//! flame never sets its collider as an OC one.
//!
//! The whole overlay is ported.
//!
//! Params: `params & 0x8000` the colour (set: blue); `params & 0x7FFF` its place in the ring (0-7).
//! Flags: none.

use eng_collision::math3d::{Cylinder16, vec3f_dist_xyz};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{binang_to_rad, cos_s, sin_s, smooth_step_to_f, smooth_step_to_s, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::scene_table::gfx_two_tex_scroll;

/// `ACTOR_EN_FD_FIRE` (`actor_table.h`: 0x00A3).
pub const ACTOR_EN_FD_FIRE: i16 = 0x00A3;
/// `OBJECT_GAMEPLAY_DANGEON_KEEP`.
pub const OBJECT: &str = "gameplay_dangeon_keep";

/// `En_Fd_Fire_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, always updating).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_FD_FIRE,
    name: "En_Fd_Fire",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `PARAMS_GET_S(params, 15, 1)`.
pub const COLOR: Field = Field::params("params & 0x8000", 15, 1, Kind::Named(&[(0, "orange: stays where it lands"), (1, "blue: dances at Link")]), "which flame (En_Fd's)");
/// `PARAMS_GET_S(params, 0, 15)`.
pub const INDEX: Field = Field::params("params & 0x7FFF", 0, 15, Kind::Range(0, 7), "its place in the ring of eight");

/// En_Fd_Fire's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[COLOR, INDEX], flags: &[], todo: false, objects: &[], texts: &[] };

/// `sCylinderInit`: burns Link for 8, hit by `0x0D840008`; 12 by 46.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_FIRE, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0D84_0008, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 12, height: 46, y_shift: 0, pos: [0, 0, 0] },
};

/// `sColChkInit`.
const COL_CHK_INIT: CollisionCheckInfoInit2 = CollisionCheckInfoInit2 { health: 1, cyl_radius: 0, cyl_height: 0, cyl_y_shift: 0, mass: MASS_IMMOVABLE };

/// `sDamageTable`: explosions 2, ice magic 4, no reactions.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: {
        let mut t = [dmg_entry(0, 0x0); 32];
        t[3] = dmg_entry(2, 0x0); // Explosive
        t[18] = dmg_entry(4, 0x0); // Ice magic
        t
    },
};

/// `EnFdFire_DanceTowardsPlayer`'s `angles`.
pub const DANCE_ANGLES: [f32; 12] = [0.0, 210.0, 60.0, 270.0, 120.0, 330.0, 180.0, 30.0, 240.0, 90.0, 300.0, 150.0];

/// `EnFdFire_Draw`'s `primColors` and `envColors` (orange, blue).
const PRIM_COLORS: [[u8; 4]; 2] = [[255, 255, 0, 255], [255, 255, 255, 255]];
const ENV_COLORS: [[u8; 4]; 2] = [[255, 10, 0, 255], [0, 10, 255, 255]];

/// `gEffFire1DL` (`Gfx_SetupDL_25Xlu`) with its scroll and colours.
pub const BAKE: &str = "En_Fd_Fire/flame";
const SEG_SCROLL: u8 = 0x08;
const SEG_COLORS: u8 = 0x0C;

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 0, 0, 0x20, 0x40, 1, 0, frames * tile2Y, 0x20, 0x80)`.
fn scroll(frames: u32, tile2_y: i16) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, 0, 0x20, 0x40, 1, 0, frames.wrapping_mul(tile2_y as i32 as u32), 0x20, 0x80)
}

/// `gDPSetPrimColor(128, 128, ..)`, `gDPSetEnvColor`.
fn colors(blue: usize) -> Vec<(u32, u32)> {
    vec![(0xFA00_8080, u32::from_be_bytes(PRIM_COLORS[blue])), (0xFB00_0000, u32::from_be_bytes(ENV_COLORS[blue])), (0xDF00_0000, 0)]
}

/// The flame.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: "gameplay_keep".into(),
        segments: vec![(SEG_COLORS, BakeSegment::Dynamic(colors(0))), (SEG_SCROLL, BakeSegment::Dynamic(scroll(0, 0)))],
        prelude: vec![SEG_COLORS],
        body: BakeBody::DLists(vec![("gameplay_keep".into(), "gEffFire1DL".into())]),
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80A0E70C`: thrown.
    Thrown,
    /// `EnFdFire_WaitToDie`.
    WaitToDie,
    /// `EnFdFire_DanceTowardsPlayer`.
    DanceTowardsPlayer,
    /// `EnFdFire_Disappear`.
    Disappear,
}

pub struct EnFdFire {
    pub actor: Actor,
    pub action: Action,
    pub collider: ColliderCylinder,
    pub spawn_radius: f32,
    pub scale: f32,
    pub death_timer: i16,
    pub tile2_y: i16,
}

impl EnFdFire {
    /// `EnFdFire_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 20.0);
        let collider = ColliderCylinder::new(&CYLINDER_INIT);
        actor.col_chk_info.set_info2(Some(&S_DAMAGE_TABLE), &COL_CHK_INIT);
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        actor.gravity = -0.6;
        actor.speed_xz = 5.0;
        actor.velocity.y = 12.0;
        let player_pos = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos).unwrap_or(actor.world_pos);
        let spawn_radius = vec3f_dist_xyz(actor.world_pos, player_pos);
        let tile2_y = (play.rand.zero_float(5.0) as i32 as i16) - 25;
        Box::new(EnFdFire { actor, action: Action::Thrown, collider, spawn_radius, scale: 3.0, death_timer: 0, tile2_y })
    }

    /// Its colour: 1 blue, 0 orange.
    pub fn blue(&self) -> usize {
        COLOR.value(self.actor.params) as usize
    }

    /// `EnFdFire_UpdatePos`: its velocity towards `target` (0 across once a step away) and down.
    fn update_pos(&mut self, target: Vec3) {
        let d = target - self.actor.world_pos;
        let dist = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
        if dist.abs() > self.actor.speed_xz.abs() {
            self.actor.velocity.x = (d.x / dist) * self.actor.speed_xz;
            self.actor.velocity.z = (d.z / dist) * self.actor.speed_xz;
        } else {
            self.actor.velocity.x = 0.0;
            self.actor.velocity.z = 0.0;
        }
        self.actor.velocity.y += self.actor.gravity;
        if !(self.actor.min_velocity_y <= self.actor.velocity.y) {
            self.actor.velocity.y = self.actor.min_velocity_y;
        }
    }

    /// `EnFdFire_CheckCollider` (its caller asks only while it isn't going out).
    fn check_collider(&mut self) -> bool {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            return true;
        }
        if self.collider.base.oc_flags2 & OC2_HIT_PLAYER != 0 {
            self.collider.base.oc_flags2 &= !OC2_HIT_PLAYER;
            return true;
        }
        false
    }

    /// `func_80A0E70C`.
    fn thrown(&mut self, play: &mut PlayState) {
        let mut target = self.actor.parent.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos).unwrap_or(self.actor.world_pos);
        target.x += self.spawn_radius * sin_s(self.actor.world_rot.y);
        target.z += self.spawn_radius * cos_s(self.actor.world_rot.y);
        self.update_pos(target);
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 && !(self.actor.velocity.y > 0.0) {
            self.actor.velocity = Vec3::ZERO;
            self.actor.speed_xz = 0.0;
            self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
            if self.blue() != 0 {
                self.death_timer = 200;
                self.action = Action::DanceTowardsPlayer;
            } else {
                self.death_timer = 300;
                self.action = Action::WaitToDie;
            }
        }
    }

    /// `DECR(this->deathTimer) == 0`.
    fn time_up(&mut self) -> bool {
        if self.death_timer != 0 {
            self.death_timer -= 1;
        }
        self.death_timer == 0
    }

    /// `EnFdFire_WaitToDie`.
    fn wait_to_die(&mut self) {
        if self.time_up() {
            self.action = Action::Disappear;
        }
    }

    /// `EnFdFire_DanceTowardsPlayer`.
    fn dance_towards_player(&mut self, play: &mut PlayState) {
        let idx = (play.state_frames / 10).wrapping_add(INDEX.value(self.actor.params) as u32) % DANCE_ANGLES.len() as u32;
        // @bug (game): degrees taken as radians.
        let angle = DANCE_ANGLES[idx as usize];
        let mut pos = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos).unwrap_or(self.actor.world_pos);
        pos.x += 120.0 * angle.sin();
        pos.z += 120.0 * angle.cos();
        if self.time_up() {
            self.action = Action::Disappear;
        } else {
            smooth_step_to_s(&mut self.actor.world_rot.y, vec3f_yaw(self.actor.world_pos, pos), 8, 0xFA0, 1);
            smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 0.4, 1.0, 0.0);
            if self.actor.speed_xz < 0.1 {
                self.actor.speed_xz = 5.0;
            }
            self.actor.update_velocity();
        }
    }

    /// `EnFdFire_Disappear`.
    fn disappear(&mut self) {
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 0.6, 9.0, 0.0);
        self.actor.update_velocity();
        smooth_step_to_f(&mut self.scale, 0.0, 0.3, 0.1, 0.0);
        self.actor.shape_shadow_scale = 20.0;
        self.actor.shape_shadow_scale *= self.scale / 3.0;
        if !(self.scale > 0.01) {
            self.actor.kill();
        }
    }
}

impl ActorImpl for EnFdFire {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnFdFire_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.action != Action::Disappear {
            // actor.parent->update == NULL: the Dancer killed (or, here, already deleted).
            let parent_gone = self.actor.parent.and_then(|h| play.actors.actor(h)).is_none_or(|p| p.killed);
            if parent_gone || self.check_collider() {
                self.action = Action::Disappear;
            }
        }
        self.actor.update_pos();
        match self.action {
            Action::Thrown => self.thrown(play),
            Action::WaitToDie => self.wait_to_die(),
            Action::DanceTowardsPlayer => self.dance_towards_player(play),
            Action::Disappear => self.disappear(),
        }
        self.actor.update_bg_check_info(&play.col, 12.0, 10.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        if self.action != Action::Disappear {
            self.collider.update(&self.actor);
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.values = vec![self.scale];
        rs
    }

    /// `EnFdFire_Draw`: at its place whatever the actor's own matrix, facing the camera; leaning
    /// (z) by its velocity across the view and flattened by its velocity along it.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let [flame_scale] = rs.values.as_slice() else { return };
        let v = self.actor.velocity;
        let cam_yaw = play.cam_dir_yaw();
        let yaw = vec3f_yaw(Vec3::ZERO, v).wrapping_sub(cam_yaw);
        let along = cos_s(yaw).abs();
        let across = sin_s(yaw);
        let speed = (v.x * v.x + v.z * v.z).sqrt() / 1.5;
        let squash = (speed * ((0.01 * -15.0) * along) + 1.0).max(0.1);
        let m = Mat4::from_translation(rs.pos)
            * Mat4::from_rotation_y(binang_to_rad(cam_yaw.wrapping_add(i16::MIN)))
            * Mat4::from_rotation_z(((across * -10.0) * speed).to_radians())
            * Mat4::from_scale(Vec3::splat(flame_scale * 0.001))
            * Mat4::from_scale(Vec3::new(1.0, squash, 1.0 / squash));
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &scroll(play.state_frames, self.tile2_y));
        sv.read(SEG_COLORS, &colors(self.blue()));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
