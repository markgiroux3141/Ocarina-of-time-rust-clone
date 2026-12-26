//! `En_Fz` (`ovl_En_Fz/z_en_fz.c`): the Freezard: a head of ice that breathes frost.
//!
//! The original places it in the Ice Cavern (10: room 1, one moving and three still; room 6, two
//! still; room 8, one still; room 9, one moving and two still) and in Ganon's Castle (room 2, the
//! water trial, two moving).
//!
//! - **The still one** (params 0 and up, `EnFz_BlowSmokeStationary`): it breathes for 64 frames of
//!   every 256, and turns to Link for the rest.
//! - **The moving one** (params below 0): nothing at its place till Link's within 400 (and 100 frames
//!   are over: `EnFz_Wait`), it grows out of the floor (`EnFz_Appear`), turns to him for 40 frames
//!   (`EnFz_AimForMove`), slides at him at 4 for 100, or to a wall or the floor's edge
//!   (`EnFz_MoveTowardsPlayer`), turns for 40 more (`EnFz_AimForFreeze`), breathes for 70
//!   (`EnFz_BlowSmoke`), and shrinks away (`EnFz_Disappear`), back to its place.
//! - **Its breath** (its own 40 effects, `EnFzEffect`): two puffs a frame, 20 a frame along its
//!   facing, up to the wall in its way (`EnFz_UpdateTargetPos`: 220 at the most); every eighth
//!   carries the collider that freezes Link (8 damage, `HIT_SPECIAL_EFFECT_ICE`), while it's still
//!   thick. It gives off mist besides, by its state.
//! - **Hit** (`EnFz_ApplyDamage`, `sDamageTable`, health 6): bombs, the hammer, the hookshot (which
//!   pulls Link to it) and the Master Sword's kind chip it (its horn at 4, its head at 2:
//!   `EnFz_Draw`); the rest do nothing, and what's in `sCylinderInit2` (arrows and the like) bounces
//!   off. Beaten it bursts into ice and drops from table 6 (`EnFz_SetupDespawn`); beaten by fire (a
//!   fire arrow, Din's Fire) it melts into the floor first (`EnFz_Melt`).
//!
//! The whole overlay is ported, but for its members nothing reads (`unusedTimer1`, `unusedCounter`,
//! `unusedFloat`, `unusedNum1`, `unusedNum2`; `unusedTimer2`, which is always 0). `func_8002ED80`'s
//! look-at is the renderer's texgen (it reads the view).
//!
//! **@bug (game)**, kept: `EnFz_ApplyDamage` would have the moving one vanish once it touches Link
//! (`collider1`'s `AT_HIT`), but `collider1` never attacks (no `CollisionCheck_SetAT`).
//!
//! Params: `params` whole: below 0 the moving one, else the still one.
//! Flags: none.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, binang_to_rad, smooth_step_to_f, smooth_step_to_s, step_to_f};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_PROP, ActorImpl, ActorProfile, actor_test_floor_in_direction, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::collision_check::*;
use oot_game::gbi::{Dl, ac, cc_ab, cc_c, cc_d};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
use crate::obj_roomtimer::actor_change_category;

/// `ACTOR_EN_FZ` (`actor_table.h`: 0x0121).
pub const ACTOR_EN_FZ: i16 = 0x0121;
/// `OBJECT_FZ` (`object_table.h`: 0x0114).
pub const OBJECT: &str = "object_fz";

/// `En_Fz_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, always updating, the
/// hookshot pulls Link to it).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_FZ,
    name: "En_Fz",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `this->actor.params`: below 0 the moving one.
pub const TYPE: Field = Field::whole("params", Kind::Named(&[(-1, "moving: out of the floor, at Link, and gone again"), (0, "still: breathes a quarter of the time")]), "which Freezard (its sign)");

/// En_Fz's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x063B).cond("C-Up while it's targeted").note("Navi: a Freezard: its freezing breath"),
    ],
};

/// `NAVI_ENEMY_FREEZARD` (`actor.h`: 0x3B).
pub const NAVI_ENEMY_FREEZARD: u8 = 0x3B;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_6, false)` (`z_en_item00.h`: the table ×
/// 16).
const DROP_TABLE_6: i16 = 6 * 16;

// The sounds (`include/tables/sfx/enemybank_table.h`, `environmentbank_table.h`).
/// `NA_SE_EN_FREEZAD_BREATH` (0x39A4).
pub const NA_SE_EN_FREEZAD_BREATH: u16 = 0x39A4;
/// `NA_SE_EN_FREEZAD_DAMAGE` (0x39A5).
pub const NA_SE_EN_FREEZAD_DAMAGE: u16 = 0x39A5;
/// `NA_SE_EN_FREEZAD_DEAD` (0x39A6).
pub const NA_SE_EN_FREEZAD_DEAD: u16 = 0x39A6;
/// `NA_SE_EV_ICE_BROKEN` (0x28CB).
pub const NA_SE_EV_ICE_BROKEN: u16 = 0x28CB;

/// One of the three `ColliderCylinderInitType1`s (`Collider_SetCylinderType1`: `OC2_TYPE_1`).
const fn cylinder(base: ColliderInit, at: ColliderElementDamageInfoAT, ac_dmg_flags: u32, elem_flags: [u8; 3], dim: Cylinder16) -> ColliderCylinderInit {
    ColliderCylinderInit {
        base,
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK0,
            at_dmg_info: at,
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: ac_dmg_flags, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags: elem_flags[0],
            ac_elem_flags: elem_flags[1],
            oc_elem_flags: elem_flags[2],
        },
        dim,
    }
}

/// `sCylinderInit1`: its body, 30 by 80, which the hookshot holds.
pub const CYLINDER_INIT_1: ColliderCylinderInit = cylinder(
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
    0xFFCE_0FDB,
    [ATELEM_ON | ATELEM_SFX_NORMAL, ACELEM_ON | ACELEM_HOOKABLE, OCELEM_ON],
    Cylinder16 { radius: 30, height: 80, y_shift: 0, pos: [0, 0, 0] },
);

/// `sCylinderInit2`: what arrows and the like bounce off, 35 by 80.
pub const CYLINDER_INIT_2: ColliderCylinderInit = cylinder(
    ColliderInit { col_type: COL_MATERIAL_METAL, at_flags: AT_NONE, ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
    0x0001_F024,
    [ATELEM_NONE, ACELEM_ON, OCELEM_NONE],
    Cylinder16 { radius: 35, height: 80, y_shift: 0, pos: [0, 0, 0] },
);

/// `sCylinderInit3`: its breath, on a puff, 20 by 30: freezes Link, whatever his shield.
pub const CYLINDER_INIT_3: ColliderCylinderInit = cylinder(
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    ColliderElementDamageInfoAT { dmg_flags: 0x2000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_ICE, damage: 0x08 },
    0x0000_0000,
    [ATELEM_ON | ATELEM_SFX_NORMAL, ACELEM_NONE, OCELEM_NONE],
    Cylinder16 { radius: 20, height: 30, y_shift: -15, pos: [0, 0, 0] },
);

/// `sDamageTable`: 0xF a blow (some of no damage), 2 fire, 0 nothing.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0x0), // Deku nut
        dmg_entry(0, 0xF), // Deku stick
        dmg_entry(0, 0xF), // Slingshot
        dmg_entry(2, 0xF), // Explosive
        dmg_entry(0, 0xF), // Boomerang
        dmg_entry(0, 0xF), // Normal arrow
        dmg_entry(2, 0xF), // Hammer swing
        dmg_entry(2, 0xF), // Hookshot
        dmg_entry(0, 0xF), // Kokiri sword
        dmg_entry(2, 0xF), // Master sword
        dmg_entry(4, 0xF), // Giant's Knife
        dmg_entry(4, 0x2), // Fire arrow
        dmg_entry(0, 0xF), // Ice arrow
        dmg_entry(0, 0xF), // Light arrow
        dmg_entry(0, 0xF), // Unk arrow 1
        dmg_entry(0, 0xF), // Unk arrow 2
        dmg_entry(0, 0xF), // Unk arrow 3
        dmg_entry(4, 0x2), // Fire magic
        dmg_entry(0, 0x0), // Ice magic
        dmg_entry(0, 0x0), // Light magic
        dmg_entry(0, 0x0), // Shield
        dmg_entry(0, 0x0), // Mirror Ray
        dmg_entry(0, 0xF), // Kokiri spin
        dmg_entry(4, 0xF), // Giant spin
        dmg_entry(2, 0xF), // Master spin
        dmg_entry(0, 0xF), // Kokiri jump
        dmg_entry(8, 0xF), // Giant jump
        dmg_entry(4, 0xF), // Master jump
        dmg_entry(0, 0x0), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(0, 0x0), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `EN_FZ_EFFECT_COUNT`.
pub const EN_FZ_EFFECT_COUNT: usize = 40;

/// `EnFz_Draw`'s `displayLists`, with a bake each: whole (health 5 and 6), its top right horn gone (3
/// and 4), its head gone (1 and 2).
const DISPLAY_LISTS: [&str; 3] = ["gFreezardIntactDL", "gFreezardTopRightHornChippedDL", "gFreezardHeadChippedDL"];
pub const BAKES: [&str; 3] = ["En_Fz/intact", "En_Fz/horn_chipped", "En_Fz/head_chipped"];
/// A puff of its breath or its mist (`gFreezardSteamDL` after `gFreezardSteamStartDL`).
pub const BAKE_STEAM: &str = "En_Fz/steam";
const SEG_SCROLL: u8 = 0x08;
const SEG_SETUP: u8 = 0x0B;
const SEG_ENV: u8 = 0x0A;
const SEG_PRIM: u8 = 0x0D;

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 0, frames & 0x7F, 32, 32, 1, 0, (2 * frames) & 0x7F, 32,
/// 32)`.
fn body_scroll(frames: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, frames & 0x7F, 32, 32, 1, 0, frames.wrapping_mul(2) & 0x7F, 32, 32)
}

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 3 * n, 15 * n, 32, 64, 1, 0, 0, 32, 32)`, `n` the puff's
/// `timer + 3 * i`.
fn steam_scroll(n: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 3 * n, 15 * n, 32, 64, 1, 0, 0, 32, 32)
}

/// `EnFz_Draw`'s `gDPSetCombineLERP(TEXEL1, PRIMITIVE, PRIM_LOD_FRAC, TEXEL0, TEXEL1, TEXEL0,
/// PRIMITIVE, TEXEL0, PRIMITIVE, ENVIRONMENT, COMBINED, ENVIRONMENT, COMBINED, 0, ENVIRONMENT, 0)`
/// and `gDPSetPrimColor(0, 128, 155, 255, 255, 255)`.
fn body_setup() -> Vec<(u32, u32)> {
    let mut d = Dl::default();
    d.combine_lerp(
        [cc_ab::TEXEL1, cc_ab::PRIMITIVE, cc_c::PRIM_LOD_FRAC, cc_d::TEXEL0, ac::TEXEL1, ac::TEXEL0, ac::PRIMITIVE, ac::TEXEL0],
        [cc_ab::PRIMITIVE, cc_ab::ENVIRONMENT, cc_c::COMBINED, cc_d::ENVIRONMENT, ac::COMBINED, ac::ZERO, ac::ENVIRONMENT, ac::ZERO],
    );
    d.0.push((0xFA00_0080, 0x9BFF_FFFF));
    d.end();
    d.0
}

/// Its three looks, and a puff.
pub fn bakes() -> Vec<MeshBake> {
    let mut v: Vec<MeshBake> = BAKES
        .into_iter()
        .zip(DISPLAY_LISTS)
        .map(|(name, dl)| MeshBake {
            name: name.into(),
            object: OBJECT.into(),
            segments: vec![
                (SEG_SCROLL, BakeSegment::Dynamic(body_scroll(0))),
                (SEG_SETUP, BakeSegment::Commands(body_setup())),
                (SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false }),
            ],
            prelude: vec![SEG_SETUP, SEG_ENV],
            body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]),
        })
        .collect();
    v.push(MeshBake {
        name: BAKE_STEAM.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_SCROLL, BakeSegment::Dynamic(steam_scroll(0))), (SEG_PRIM, BakeSegment::DynamicColor { env: false, prim: true })],
        prelude: vec![SEG_PRIM],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gFreezardSteamStartDL".into()), (OBJECT.into(), "gFreezardSteamDL".into())]),
    });
    v
}

/// `EnFzEffect` (`z_en_fz.h`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EnFzEffect {
    /// 0 none, 1 mist, 2 its breath.
    pub type_: u8,
    pub timer: u8,
    pub pos: Vec3,
    pub velocity: Vec3,
    pub accel: Vec3,
    pub prim_alpha: i16,
    /// 0 thickening, 1 thinning, 2 thinning at the wall.
    pub prim_alpha_state: i16,
    pub xy_scale: f32,
    pub xy_scale_target: f32,
    /// It carries the collider that freezes.
    pub is_timer_mod8: bool,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `EnFz_BlowSmokeStationary`.
    BlowSmokeStationary,
    /// `EnFz_Wait`.
    Wait,
    /// `EnFz_Appear`.
    Appear,
    /// `EnFz_AimForMove`.
    AimForMove,
    /// `EnFz_MoveTowardsPlayer`.
    MoveTowardsPlayer,
    /// `EnFz_AimForFreeze`.
    AimForFreeze,
    /// `EnFz_BlowSmoke`.
    BlowSmoke,
    /// `EnFz_Disappear`.
    Disappear,
    /// `EnFz_Melt`.
    Melt,
    /// `EnFz_Despawn`.
    Despawn,
}

pub struct EnFz {
    pub actor: Actor,
    pub action: Action,
    /// `collider1`: its body.
    pub collider1: ColliderCylinder,
    /// `collider2`: its hard skin.
    pub collider2: ColliderCylinder,
    /// `collider3`: its breath.
    pub collider3: ColliderCylinder,
    /// Where it was placed.
    pub pos_origin: Vec3,
    /// Frames, all along.
    pub counter: i16,
    pub timer: i16,
    pub update_bg_info: bool,
    pub is_moving: bool,
    /// It's out (it breathes, and can be hit).
    pub is_freezing: bool,
    pub ice_smoke_freezing_spawn_height: f32,
    pub speed_xz: f32,
    pub env_alpha: u32,
    /// `iceSmokeSpawnFuncs`' index: 0 hidden, 1 out, 2 growing or shrinking, 3 melting.
    pub state: u8,
    /// It's drawn (till it's beaten).
    pub is_active: bool,
    pub is_despawning: bool,
    /// How far its breath goes, and that distance squared.
    pub wall_hit_pos: Vec3,
    pub dist_to_target_sq: f32,
    pub effects: Box<[EnFzEffect; EN_FZ_EFFECT_COUNT]>,
}

impl EnFz {
    /// `EnFz_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.navi_enemy_id = NAVI_ENEMY_FREEZARD;
        actor.target_mode = 2; // ATTENTION_RANGE_2
        actor.target_arrow_offset = 30.0;
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.col_chk_info.health = 6;
        actor.scale = Vec3::splat(0.008);
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        actor.speed_xz = 0.0;
        actor.gravity = 0.0;
        actor.velocity.y = 0.0;
        let pos_origin = actor.world_pos;
        let mut b = Box::new(EnFz {
            actor,
            action: Action::Wait,
            collider1: ColliderCylinder::new(&CYLINDER_INIT_1),
            collider2: ColliderCylinder::new(&CYLINDER_INIT_2),
            collider3: ColliderCylinder::new(&CYLINDER_INIT_3),
            pos_origin,
            counter: 0,
            timer: 0,
            update_bg_info: true,
            is_moving: false,
            is_freezing: false,
            ice_smoke_freezing_spawn_height: pos_origin.y,
            speed_xz: 0.0,
            env_alpha: 0,
            state: 0,
            is_active: true,
            is_despawning: false,
            wall_hit_pos: Vec3::ZERO,
            dist_to_target_sq: 0.0,
            effects: Box::new([EnFzEffect::default(); EN_FZ_EFFECT_COUNT]),
        });
        if b.moves() {
            b.env_alpha = 0;
            b.actor.scale.y = 0.0;
            b.setup_wait();
        } else {
            b.env_alpha = 255;
            b.setup_blow_smoke_stationary();
        }
        b.update_target_pos(play);
        b
    }

    /// `this->actor.params < 0`.
    fn moves(&self) -> bool {
        TYPE.get(self.actor.params) < 0
    }

    /// `EnFz_UpdateTargetPos`: 220 ahead, or the wall before it.
    fn update_target_pos(&mut self, play: &PlayState) {
        let pos = self.actor.world_pos + Vec3::Y * 20.0;
        let r = self.actor.shape_rot;
        // Matrix_Translate, Matrix_RotateZYX.
        let m = Mat4::from_translation(pos) * Mat4::from_rotation_z(binang_to_rad(r.z)) * Mat4::from_rotation_y(binang_to_rad(r.y)) * Mat4::from_rotation_x(binang_to_rad(r.x));
        self.wall_hit_pos = m.transform_point3(Vec3::new(0.0, 0.0, 220.0));
        if let Some((hit_pos, _)) = play.col.entity_line_test(pos, self.wall_hit_pos, true, false, false, true) {
            self.wall_hit_pos = hit_pos;
        }
        self.dist_to_target_sq = self.xz_dist_sq(self.wall_hit_pos);
    }

    /// How far `v` is from it across, squared.
    fn xz_dist_sq(&self, v: Vec3) -> f32 {
        let (x, z) = (self.actor.world_pos.x - v.x, self.actor.world_pos.z - v.z);
        x * x + z * z
    }

    /// `EnFz_Damaged`: `num_effects` bits of ice from round `vec`, and sparks.
    fn damaged(&self, play: &mut PlayState, vec: Vec3, num_effects: i32, unk_float: f32) {
        let accel = Vec3::new(0.0, -1.0, 0.0);
        play.with_ss(|ss| {
            for _ in 0..num_effects {
                let scale = ss.rand.centered_float(0.3) + 0.6;
                let life = ss.rand.centered_float(5.0) as i32 + 12;
                let x = ss.rand.centered_float(unk_float) + vec.x;
                let y = ss.rand.zero_float(unk_float) + vec.y;
                let z = ss.rand.centered_float(unk_float) + vec.z;
                let vx = ss.rand.centered_float(10.0);
                let vy = ss.rand.zero_float(10.0) + 2.0;
                let vz = ss.rand.centered_float(10.0);
                // (envColor's alpha isn't set in the C: stack garbage, 0 here.)
                ss.en_ice_spawn(Vec3::new(x, y, z), scale, Vec3::new(vx, vy, vz), accel, [155, 255, 255, 255], [200, 200, 200, 0], life);
            }
        });
        // CollisionCheck_SpawnShieldParticles.
        play.collision_check_hit_fx(vec![HitFx::ShieldParticlesMetal(vec)]);
    }

    /// `EnFz_SpawnIceSmokeGrowingState` (`EnFz_SpawnIceSmokeHiddenState` and
    /// `EnFz_SpawnIceSmokeActiveState` besides: `iceSmokeSpawnFuncs`): its mist, by its state.
    fn spawn_ice_smoke_by_state(&mut self, play: &mut PlayState) {
        // Out: every 16 frames, over all of it; growing, shrinking or melting: every 4, at its feet.
        let (every, whole) = match self.state {
            1 => (16, true),
            2 | 3 => (4, false),
            _ => return,
        };
        if self.counter % every != 0 {
            return;
        }
        let p = self.actor.world_pos;
        let x = play.rand.centered_float(40.0) + p.x;
        let y = if whole { play.rand.centered_float(40.0) + p.y + 30.0 } else { self.ice_smoke_freezing_spawn_height };
        let z = play.rand.centered_float(40.0) + p.z;
        let xy_scale = play.rand.zero_float(7.5) + 15.0;
        self.spawn_ice_smoke_no_freeze(Vec3::new(x, y, z), Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), xy_scale);
    }

    /// `EnFz_ApplyDamage`.
    fn apply_damage(&mut self, play: &mut PlayState) {
        if self.is_moving {
            let yaw = self.actor.world_rot.y;
            if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 || actor_test_floor_in_direction(&mut self.actor, play, 60.0, yaw) == 0 {
                self.actor.bg_check_flags &= !BGCHECKFLAG_WALL;
                self.is_moving = false;
                self.speed_xz = 0.0;
                self.actor.speed_xz = 0.0;
            }
        }
        if !self.is_freezing {
            return;
        }
        // @bug (game): collider1 is never an attacker, so it never has AT_HIT.
        if self.moves() && self.collider1.base.at_flags & AT_HIT != 0 {
            self.is_moving = false;
            self.collider1.base.ac_flags &= !AC_HIT;
            self.speed_xz = 0.0;
            self.actor.speed_xz = 0.0;
            self.timer = 10;
            self.setup_disappear();
        } else if self.collider2.base.ac_flags & AC_BOUNCED != 0 {
            self.collider2.base.ac_flags &= !AC_BOUNCED;
            self.collider1.base.ac_flags &= !AC_HIT;
        } else if self.collider1.base.ac_flags & AC_HIT != 0 {
            self.collider1.base.ac_flags &= !AC_HIT;
            let vec = self.actor.world_pos;
            match self.actor.col_chk_info.damage_reaction {
                0xF => {
                    let health = self.actor.apply_damage();
                    self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_XLU, 8);
                    if health != 0 {
                        audio_play_actor_sfx2(play, NA_SE_EN_FREEZAD_DAMAGE);
                        self.damaged(play, vec, 10, 0.0);
                    } else {
                        audio_play_actor_sfx2(play, NA_SE_EN_FREEZAD_DEAD);
                        audio_play_actor_sfx2(play, NA_SE_EV_ICE_BROKEN);
                        self.damaged(play, vec, 30, 10.0);
                        self.setup_despawn(play);
                    }
                }
                2 => {
                    let health = self.actor.apply_damage();
                    self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_XLU, 8);
                    if health == 0 {
                        audio_play_actor_sfx2(play, NA_SE_EN_FREEZAD_DEAD);
                        self.setup_melt();
                    } else {
                        audio_play_actor_sfx2(play, NA_SE_EN_FREEZAD_DAMAGE);
                    }
                }
                _ => {}
            }
        }
    }

    /// `EnFz_SetYawTowardsPlayer`.
    fn set_yaw_towards_player(&mut self) {
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 10, 2000, 0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
    }

    /// `EnFz_SetupDisappear`.
    fn setup_disappear(&mut self) {
        self.state = 2;
        self.is_freezing = false;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::Disappear;
    }

    /// `envAlpha -= step`, a `u32` below 0 (over 255) taken as 0.
    fn fade(&mut self, step: u32) {
        self.env_alpha = self.env_alpha.wrapping_sub(step);
        if self.env_alpha > 255 {
            self.env_alpha = 0;
        }
    }

    /// `EnFz_Disappear`.
    fn disappear(&mut self) {
        self.fade(16);
        if smooth_step_to_f(&mut self.actor.scale.y, 0.0, 1.0, 0.0005, 0.0) == 0.0 {
            self.setup_wait();
        }
    }

    /// `EnFz_SetupWait`.
    fn setup_wait(&mut self) {
        self.state = 0;
        self.timer = 100;
        self.action = Action::Wait;
        self.actor.world_pos = self.pos_origin;
    }

    /// `EnFz_Wait`.
    fn wait(&mut self) {
        if self.timer == 0 && self.actor.xz_dist_to_player < 400.0 {
            // EnFz_SetupAppear.
            self.state = 2;
            self.timer = 20;
            self.action = Action::Appear;
        }
    }

    /// `EnFz_Appear`.
    fn appear(&mut self) {
        if self.timer == 0 {
            self.env_alpha = (self.env_alpha + 8).min(255);
            if smooth_step_to_f(&mut self.actor.scale.y, 0.008, 1.0, 0.0005, 0.0) == 0.0 {
                self.setup_out(Action::AimForMove);
            }
        }
    }

    /// `EnFz_SetupAimForMove`, `EnFz_SetupBlowSmokeStationary`: out, and there to be hit.
    fn setup_out(&mut self, action: Action) {
        self.state = 1;
        self.timer = 40;
        self.update_bg_info = true;
        self.is_freezing = true;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = action;
        self.actor.gravity = -1.0;
    }

    /// `EnFz_AimForMove`.
    fn aim_for_move(&mut self) {
        self.set_yaw_towards_player();
        if self.timer == 0 {
            // EnFz_SetupMoveTowardsPlayer.
            self.state = 1;
            self.is_moving = true;
            self.timer = 100;
            self.action = Action::MoveTowardsPlayer;
            self.speed_xz = 4.0;
        }
    }

    /// `EnFz_MoveTowardsPlayer` (`EnFz_ApplyDamage` clears `isMoving` at a wall or an edge).
    fn move_towards_player(&mut self) {
        if self.timer == 0 || !self.is_moving {
            // EnFz_SetupAimForFreeze.
            self.state = 1;
            self.speed_xz = 0.0;
            self.actor.speed_xz = 0.0;
            self.timer = 40;
            self.action = Action::AimForFreeze;
        }
    }

    /// `EnFz_AimForFreeze`.
    fn aim_for_freeze(&mut self, play: &PlayState) {
        self.set_yaw_towards_player();
        if self.timer == 0 {
            // EnFz_SetupBlowSmoke.
            self.state = 1;
            self.timer = 80;
            self.action = Action::BlowSmoke;
            self.update_target_pos(play);
        }
    }

    /// `EnFz_BlowSmoke`.
    fn blow_smoke(&mut self) {
        if self.timer == 0 {
            self.setup_disappear();
        } else if self.timer >= 11 {
            // (Thinner over its last 15 frames.)
            let prim_alpha = if (self.timer - 10) < 16 { (self.timer * 10) - 100 } else { 150 };
            self.breathe(prim_alpha, self.timer % 8 == 0);
        }
    }

    /// `EnFz_BlowSmoke`'s and `EnFz_BlowSmokeStationary`'s two puffs, half a frame apart, 20 a frame
    /// along its facing.
    fn breathe(&mut self, prim_alpha: i16, is_timer_mod8: bool) {
        self.actor.play_sfx_flagged(NA_SE_EN_FREEZAD_BREATH - SFX_FLAG);
        let accel = Vec3::new(0.0, 0.6, 0.0);
        let mut pos = self.actor.world_pos + Vec3::Y * 20.0;
        let velocity = Mat4::from_rotation_y(binang_to_rad(self.actor.shape_rot.y)).transform_vector3(Vec3::new(0.0, -2.0, 20.0));
        self.spawn_ice_smoke_freeze(pos, velocity, accel, 2.0, 25.0, prim_alpha, is_timer_mod8);
        pos += velocity * 0.5;
        self.spawn_ice_smoke_freeze(pos, velocity, accel, 2.0, 25.0, prim_alpha, false);
    }

    /// `EnFz_SetupDespawn`.
    fn setup_despawn(&mut self, play: &mut PlayState) {
        self.state = 0;
        self.speed_xz = 0.0;
        self.actor.gravity = 0.0;
        self.actor.velocity.y = 0.0;
        self.actor.speed_xz = 0.0;
        self.update_bg_info = true;
        self.is_freezing = false;
        self.is_despawning = true;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.is_active = false;
        self.timer = 60;
        actor_change_category(play, &mut self.actor, ACTORCAT_PROP);
        crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), self.actor.world_pos, DROP_TABLE_6);
        self.action = Action::Despawn;
    }

    /// `EnFz_Despawn`: gone once its last effects are.
    fn despawn(&mut self) {
        if self.timer == 0 {
            self.actor.kill();
        }
    }

    /// `EnFz_SetupMelt`.
    fn setup_melt(&mut self) {
        self.state = 3;
        self.is_freezing = false;
        self.is_despawning = true;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.speed_xz = 0.0;
        self.speed_xz = 0.0;
        self.action = Action::Melt;
    }

    /// `EnFz_Melt`: down, wider, and fading.
    fn melt(&mut self, play: &mut PlayState) {
        step_to_f(&mut self.actor.scale.y, 0.0006, 0.0002);
        if self.actor.scale.y < 0.006 {
            self.actor.scale.x += 0.0004;
            self.actor.scale.z += 0.0004;
        }
        if self.actor.scale.y < 0.004 {
            self.fade(8);
        }
        if self.env_alpha == 0 {
            self.setup_despawn(play);
        }
    }

    /// `EnFz_SetupBlowSmokeStationary`.
    fn setup_blow_smoke_stationary(&mut self) {
        self.setup_out(Action::BlowSmokeStationary);
    }

    /// `EnFz_BlowSmokeStationary`.
    fn blow_smoke_stationary(&mut self, play: &PlayState) {
        if self.counter & 0xC0 != 0 {
            self.set_yaw_towards_player();
            self.update_target_pos(play);
        } else {
            let n = self.counter & 0x3F;
            let prim_alpha = if n >= 48 { 630 - n * 10 } else { 150 };
            self.breathe(prim_alpha, self.counter % 8 == 0);
        }
    }

    /// The first free slot, if there's one.
    fn spawn_effect(&mut self, effect: EnFzEffect) {
        if let Some(e) = self.effects.iter_mut().find(|e| e.type_ == 0) {
            *e = effect;
        }
    }

    /// `EnFz_SpawnIceSmokeNoFreeze`.
    fn spawn_ice_smoke_no_freeze(&mut self, pos: Vec3, velocity: Vec3, accel: Vec3, xy_scale: f32) {
        self.spawn_effect(EnFzEffect { type_: 1, pos, velocity, accel, xy_scale: xy_scale / 1000.0, ..Default::default() });
    }

    /// `EnFz_SpawnIceSmokeFreeze`.
    #[allow(clippy::too_many_arguments)]
    fn spawn_ice_smoke_freeze(&mut self, pos: Vec3, velocity: Vec3, accel: Vec3, xy_scale: f32, xy_scale_target: f32, prim_alpha: i16, is_timer_mod8: bool) {
        self.spawn_effect(EnFzEffect {
            type_: 2,
            timer: 0,
            pos,
            velocity,
            accel,
            prim_alpha,
            prim_alpha_state: 0,
            xy_scale: xy_scale / 1000.0,
            xy_scale_target: xy_scale_target / 1000.0,
            is_timer_mod8,
        });
    }

    /// `EnFz_UpdateIceSmoke`.
    fn update_ice_smoke(&mut self, play: &mut PlayState) {
        for i in 0..EN_FZ_EFFECT_COUNT {
            let mut e = self.effects[i];
            if e.type_ == 0 {
                continue;
            }
            e.pos += e.velocity;
            e.timer = e.timer.wrapping_add(1);
            e.velocity += e.accel;
            if e.type_ == 1 {
                if e.prim_alpha_state == 0 {
                    e.prim_alpha += 10;
                    if e.prim_alpha >= 100 {
                        e.prim_alpha_state += 1;
                    }
                } else {
                    e.prim_alpha -= 3;
                    if e.prim_alpha <= 0 {
                        e.prim_alpha = 0;
                        e.type_ = 0;
                    }
                }
            } else if e.type_ == 2 {
                approach_f(&mut e.xy_scale, e.xy_scale_target, 0.1, e.xy_scale_target / 10.0);
                if e.prim_alpha_state == 0 {
                    if e.timer >= 7 {
                        e.prim_alpha_state += 1;
                    }
                } else {
                    e.accel.y = 2.0;
                    e.prim_alpha -= 17;
                    e.velocity.x *= 0.75;
                    e.velocity.z *= 0.75;
                    if e.prim_alpha <= 0 {
                        e.prim_alpha = 0;
                        e.type_ = 0;
                    }
                }
                // (unusedTimer2 == 0, always.)
                if e.prim_alpha >= 101 && e.is_timer_mod8 {
                    self.collider3.dim.pos = [e.pos.x as i16, e.pos.y as i16, e.pos.z as i16];
                    play.collision_check_set_at(&self.actor, 2, &mut self.collider3);
                }
                // EnFz_ReachedTarget (from 10 above: only x and z count).
                if e.prim_alpha_state != 2 && self.dist_to_target_sq <= self.xz_dist_sq(e.pos) {
                    e.prim_alpha_state = 2;
                    e.velocity.x = 0.0;
                    e.velocity.z = 0.0;
                }
            }
            self.effects[i] = e;
        }
    }

    /// `EnFz_Draw`'s list by its health.
    pub fn look(&self) -> usize {
        match self.actor.col_chk_info.health {
            0 => 2,
            h => ((6 - h as i32) >> 1) as usize,
        }
    }
}

impl ActorImpl for EnFz {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnFz_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.counter = self.counter.wrapping_add(1);
        if self.timer != 0 {
            self.timer -= 1;
        }
        self.actor.set_focus(50.0);
        self.apply_damage(play);
        match self.action {
            Action::BlowSmokeStationary => self.blow_smoke_stationary(play),
            Action::Wait => self.wait(),
            Action::Appear => self.appear(),
            Action::AimForMove => self.aim_for_move(),
            Action::MoveTowardsPlayer => self.move_towards_player(),
            Action::AimForFreeze => self.aim_for_freeze(play),
            Action::BlowSmoke => self.blow_smoke(),
            Action::Disappear => self.disappear(),
            Action::Melt => self.melt(play),
            Action::Despawn => self.despawn(),
        }
        if !self.is_despawning {
            self.collider1.update(&self.actor);
            self.collider2.update(&self.actor);
            if self.is_freezing {
                if self.actor.color_filter_timer == 0 {
                    play.collision_check_set_ac(&self.actor, 0, &mut self.collider1);
                    play.collision_check_set_ac(&self.actor, 1, &mut self.collider2);
                }
                play.collision_check_set_oc(&self.actor, 0, &mut self.collider1);
            }
        }
        step_to_f(&mut self.actor.speed_xz, self.speed_xz, 0.2);
        // Actor_MoveXZGravity.
        self.actor.move_forward();
        if self.update_bg_info {
            self.actor.update_bg_check_info(&play.col, 20.0, 20.0, 20.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        }
        self.spawn_ice_smoke_by_state(play);
        self.update_ice_smoke(play);
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.is_active as u32, self.look() as u32, self.env_alpha];
        rs
    }

    /// `EnFz_Draw`, then `EnFz_DrawEffects`: each puff facing the camera.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let [active, look, env_alpha] = rs.switches.as_slice() else { return };
        if *active != 0 {
            let mut sv = SegmentValues::default();
            sv.read(SEG_SCROLL, &body_scroll(play.state_frames));
            sv.env[SEG_ENV as usize] = Some([200, 200, 200, *env_alpha as u8]);
            out.xlu.push(DrawCmd {
                mesh: MeshKey::named(keys::bake(BAKES[*look as usize])),
                transform: actor_draw_matrix(rs),
                bones: Vec::new(),
                params: DrawParams { segments: Some(sv), ..Default::default() },
            });
        }
        for (i, e) in self.effects.iter().enumerate().filter(|(_, e)| e.type_ > 0) {
            let mut sv = SegmentValues::default();
            sv.read(SEG_SCROLL, &steam_scroll(e.timer as u32 + 3 * i as u32));
            sv.prim[SEG_PRIM as usize] = Some([195, 225, 235, e.prim_alpha as u8]);
            let m = oot_game::draw::replace_rotation(Mat4::from_translation(e.pos), view.billboard) * Mat4::from_scale(Vec3::new(e.xy_scale, e.xy_scale, 1.0));
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_STEAM)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            0 => Some(ColliderMut::Cylinder(&mut self.collider1)),
            1 => Some(ColliderMut::Cylinder(&mut self.collider2)),
            2 => Some(ColliderMut::Cylinder(&mut self.collider3)),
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
