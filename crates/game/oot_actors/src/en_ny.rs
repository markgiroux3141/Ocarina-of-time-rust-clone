//! `En_Ny` (`ovl_En_Ny/z_en_ny.c`): the Spike: a metal ball that puts out spikes and rolls at Link,
//! and turns to stone to rest.
//!
//! The original places it in the Water Temple alone (11: room 0, two; room 2, five; room 19, four).
//!
//! - **Metal, spiked** (`EnNy_Move`): it rolls at Link at 2.8 (0.7 of that in water), under water
//!   swimming up and down to him too (`func_80ABD3B8`: no weight once it's well under), for 180
//!   frames, or till it's cut him (8), been hit, or bounced off his shield (back at 4). Nothing hurts
//!   it; its spikes in, it falls (`EnNy_TurnToStone`).
//! - **Stone** (`func_80ABD11C`): landed, it turns from metal to stone and rests 60 frames, then
//!   waits for Link within 160 (`func_80ABCE50`), turns back to metal in 4 frames (`func_80ABCE90`),
//!   puts its spikes out (`func_80ABCEEC`) and rolls. Now it can be hurt (`EnNy_CollisionCheck`,
//!   `sDamageTable`, health 2: arrows, bombs, the hammer, the hookshot, any sword but the Kokiri
//!   Sword, fire); a hit of any kind wakes it.
//! - **Dead** (`EnNy_UpdateDeath`, `EnNy_DrawDeathEffect`): it bursts into eight rocks, with bubbles
//!   under water, and drops from table 10 (small arrows, killed by reaction 0xE: the wind arrow, never
//!   in the game).
//!
//! The whole overlay is ported, but for its members nothing reads (`unk_1CE`; `unk_1D1`). The
//! highlight of its metal (`func_8002EBCC`, `func_8002ED80`: segment 7) stays put: its move with the
//! view and the light isn't modelled, as in `en_zf`.
//!
//! Kept as the game has it: burned but alive, one flame comes of it (`EnNy_Draw` asks for the last
//! frame of four), dying two (`EnNy_DrawDeathEffect`, for the even ones).
//!
//! Params: `params` whole: 0 the Spike; anything else the "dummy" (`EnNy_UpdateUnused`: a stone that
//! does nothing, clanks and can't be moved), never placed.
//! Flags: none.

use eng_collision::math3d::Sphere16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, smooth_step_to_s, step_to_f};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorImpl, ActorProfile, audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_EN_DODO_M_GND, SFX_FLAG};
use oot_game::camera::f_atan2f;
use oot_game::collision_check::*;
use oot_game::gbi::Dl;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

/// `ACTOR_EN_NY` (`actor_table.h`: 0x00EC).
pub const ACTOR_EN_NY: i16 = 0x00EC;
/// `OBJECT_NY` (`object_table.h`: 0x00E5).
pub const OBJECT: &str = "object_ny";

/// `En_Ny_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile).
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_NY, name: "En_Ny", category: ACTORCAT_ENEMY, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE, object: OBJECT, schema: &SCHEMA };

/// `this->actor.params`: 0 the real one.
pub const TYPE: Field = Field::whole("params", Kind::Named(&[(0, "the Spike"), (1, "the dummy: a stone that does nothing (unused; any but 0)")]), "which Spike");

/// En_Ny's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0628).cond("C-Up while it's targeted").note("Navi: a Spike: when its spikes are in"),
    ],
};

/// `NAVI_ENEMY_SPIKE` (`actor.h`: 0x28).
pub const NAVI_ENEMY_SPIKE: u8 = 0x28;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_10, false)` (`z_en_item00.h`: the table ×
/// 16).
const DROP_TABLE_10: i16 = 10 * 16;

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_NYU_MOVE` (0x38E9).
pub const NA_SE_EN_NYU_MOVE: u16 = 0x38E9;
/// `NA_SE_EN_NYU_HIT_STOP` (0x38EA).
pub const NA_SE_EN_NYU_HIT_STOP: u16 = 0x38EA;
/// `NA_SE_EN_NYU_DEAD` (0x394B).
pub const NA_SE_EN_NYU_DEAD: u16 = 0x394B;

/// `sJntSphElementsInit`: one sphere of 15 (twice that with its spikes out), cutting for 8.
const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 1] = [ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_KNOCKBACK, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    limb: 0,
    model_sphere: Sphere16 { center: [0, 0, 0], radius: 15 },
    scale: 100,
}];

/// `sColliderJntSphInit`.
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_JNTSPH };

/// `sDamageTable`: 1 the hookshot, 2 fire, 0xE the wind arrow, 0xF the rest; the Kokiri Sword nothing.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0x0), // Deku nut
        dmg_entry(0, 0x0), // Deku stick
        dmg_entry(0, 0x0), // Slingshot
        dmg_entry(2, 0xF), // Explosive
        dmg_entry(0, 0x0), // Boomerang
        dmg_entry(2, 0xF), // Normal arrow
        dmg_entry(2, 0xF), // Hammer swing
        dmg_entry(2, 0x1), // Hookshot
        dmg_entry(0, 0x0), // Kokiri sword
        dmg_entry(2, 0xF), // Master sword
        dmg_entry(4, 0xF), // Giant's Knife
        dmg_entry(4, 0x2), // Fire arrow
        dmg_entry(2, 0xF), // Ice arrow
        dmg_entry(2, 0xF), // Light arrow
        dmg_entry(4, 0xE), // Unk arrow 1
        dmg_entry(0, 0x0), // Unk arrow 2
        dmg_entry(0, 0x0), // Unk arrow 3
        dmg_entry(4, 0x2), // Fire magic
        dmg_entry(0, 0x0), // Ice magic
        dmg_entry(0, 0x0), // Light magic
        dmg_entry(0, 0x0), // Shield
        dmg_entry(0, 0x0), // Mirror Ray
        dmg_entry(0, 0x0), // Kokiri spin
        dmg_entry(4, 0xF), // Giant spin
        dmg_entry(2, 0xF), // Master spin
        dmg_entry(0, 0x0), // Kokiri jump
        dmg_entry(8, 0xF), // Giant jump
        dmg_entry(4, 0xF), // Master jump
        dmg_entry(0, 0x0), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(0, 0x0), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `sFireOffsets`.
const FIRE_OFFSETS: [Vec3; 4] = [Vec3::new(5.0, 0.0, 0.0), Vec3::new(-5.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -5.0)];

/// `EnNy_Draw`'s metal ball (`gEnNyMetalBodyDL`), stone (`gEnNyRockBodyDL`) and spikes
/// (`gEnNySpikeDL`), and `EnNy_DrawDeathEffect`'s rock (the stone again, opaque).
pub const BAKE_METAL: &str = "En_Ny/metal";
pub const BAKE_ROCK: &str = "En_Ny/rock";
pub const BAKE_SPIKE: &str = "En_Ny/spike";
pub const BAKE_DEATH_ROCK: &str = "En_Ny/death_rock";
const SEG_HILITE: u8 = 0x07;
const SEG_SETUP: u8 = 0x08;
const SEG_ENV: u8 = 0x09;

/// `gDPSetRenderMode`'s two cycles as one word, as the lists' assembled commands have it (from bit 3
/// up).
/// `G_RM_PASS, G_RM_AA_ZB_XLU_SURF2`.
const RM_PASS_XLU: u32 = 0x0C18_49D8;
/// `G_RM_FOG_SHADE_A, G_RM_AA_ZB_XLU_SURF2`.
const RM_FOG_XLU: u32 = 0xC810_49D8;
/// `G_RM_FOG_SHADE_A, G_RM_AA_ZB_OPA_SURF2`.
const RM_FOG_OPA: u32 = 0xC811_2078;

/// The draw's own commands before a list.
fn setup(render_mode: u32) -> Vec<(u32, u32)> {
    let mut d = Dl::default();
    d.pipe_sync();
    d.render_mode(render_mode, 0);
    d.end();
    d.0
}

// shared: func_8002EBCC's list (z_actor.c), as en_zf.rs's.
/// `func_8002EBCC`'s and `func_8002ED80`'s list: `gDPSetHilite1Tile(1, hilite, 16, 16)`,
/// `gsSPEndDisplayList()`, with the highlight at (0, 0).
fn hilite_dl() -> Vec<(u32, u32)> {
    let mut d = Dl::default();
    d.set_tile_size(1, 0, 0, (16 - 1) * 4, (16 - 1) * 4);
    d.end();
    d.0
}

/// The ball of metal, of stone, its spikes, and a rock of its death.
pub fn bakes() -> Vec<MeshBake> {
    let env = || (SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false });
    let body = |name: &str, dl: &str, segments: Vec<(u8, BakeSegment)>, prelude: Vec<u8>| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments,
        prelude,
        body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]),
    };
    vec![
        body(
            BAKE_METAL,
            "gEnNyMetalBodyDL",
            vec![(SEG_HILITE, BakeSegment::Commands(hilite_dl())), (SEG_SETUP, BakeSegment::Commands(setup(RM_PASS_XLU))), env()],
            vec![SEG_SETUP, SEG_ENV],
        ),
        body(BAKE_ROCK, "gEnNyRockBodyDL", vec![(SEG_SETUP, BakeSegment::Commands(setup(RM_FOG_XLU))), env()], vec![SEG_SETUP, SEG_ENV]),
        body(BAKE_SPIKE, "gEnNySpikeDL", vec![(SEG_HILITE, BakeSegment::Commands(hilite_dl()))], Vec::new()),
        body(BAKE_DEATH_ROCK, "gEnNyRockBodyDL", vec![(SEG_SETUP, BakeSegment::Commands(setup(RM_FOG_OPA))), env()], vec![SEG_SETUP, SEG_ENV]),
    ]
}

/// `actionFunc` (none for the dummy: `EnNy_UpdateUnused` runs none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80ABCE50`: stone, waiting for Link.
    Func80ABCE50,
    /// `func_80ABCE90`: from stone to metal.
    Func80ABCE90,
    /// `func_80ABCEEC`: its spikes come out.
    Func80ABCEEC,
    /// `EnNy_Move`.
    Move,
    /// `EnNy_TurnToStone`: its spikes in, falling.
    TurnToStone,
    /// `func_80ABD11C`: from metal to stone, and resting.
    Func80ABD11C,
    /// `EnNy_SetupDie`.
    SetupDie,
    /// `EnNy_Die`.
    Die,
}

/// `actor.update` (and `actor.draw`: `EnNy_DrawDeathEffect` with `Death`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Update {
    /// `EnNy_Update`.
    Update,
    /// `EnNy_UpdateDeath`.
    Death,
    /// `EnNy_UpdateUnused`.
    Unused,
}

pub struct EnNy {
    pub actor: Actor,
    pub action: Action,
    pub update: Update,
    pub collider: ColliderJntSph,
    pub timer: i16,
    /// Frames of burning left.
    pub unk_1ca: i16,
    pub hit_player: bool,
    /// Killed by the wind arrow.
    pub unk_1d0: bool,
    /// The stone's alpha, and the metal's.
    pub unk_1d4: i32,
    pub unk_1d8: i32,
    /// `stoneTimer`: till it changes.
    pub stone_timer: i32,
    /// How far its spikes are out, 0.25 to 1.
    pub unk_1e0: f32,
    /// `unk_1E8` caught up with (nothing reads it).
    pub unk_1e4: f32,
    /// Its speed.
    pub unk_1e8: f32,
    /// Its speed up, under water.
    pub unk_1ec: f32,
    /// Its middle's height off the floor.
    pub unk_1f0: f32,
    /// How fast it turns.
    pub unk_1f4: f32,
    /// Its eight rocks' places, then their velocities.
    pub unk_1f8: [Vec3; 16],
}

impl EnNy {
    /// `EnNy_Init`.
    pub fn init(mut actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.navi_enemy_id = NAVI_ENEMY_SPIKE;
        actor.target_mode = 2; // ATTENTION_RANGE_2
        actor.target_arrow_offset = 30.0;
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.col_chk_info.health = 2;
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 20.0);
        actor.scale = Vec3::splat(0.01);
        actor.speed_xz = 0.0;
        actor.shape_rot.y = 0;
        actor.gravity = -0.4;
        actor.velocity.y = 0.0;
        let real = TYPE.get(actor.params) == 0;
        let mut b = Box::new(EnNy {
            actor,
            action: Action::Move,
            update: Update::Update,
            collider: ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS),
            timer: 0,
            unk_1ca: 0,
            hit_player: false,
            unk_1d0: false,
            unk_1d4: 0xFF,
            unk_1d8: 0,
            stone_timer: 0,
            unk_1e0: 0.25,
            unk_1e4: 0.0,
            unk_1e8: 0.0,
            unk_1ec: 0.0,
            unk_1f0: 0.0,
            unk_1f4: 0.0,
            unk_1f8: [Vec3::ZERO; 16],
        });
        if real {
            b.actor.col_chk_info.mass = 0;
            b.unk_1d4 = 0;
            b.unk_1d8 = 0xFF;
            b.unk_1e0 = 1.0;
            b.func_80abcdbc();
        } else {
            b.actor.col_chk_info.mass = MASS_IMMOVABLE;
            b.update = Update::Unused;
            b.collider.base.col_type = COL_MATERIAL_METAL;
        }
        b
    }

    /// `this->actor.depthInWater > 0.0f`.
    fn in_water(&self) -> bool {
        self.actor.y_dist_to_water > 0.0
    }

    /// `this->unk_1F0 < this->actor.depthInWater`: its middle is under water.
    fn submerged(&self) -> bool {
        self.unk_1f0 < self.actor.y_dist_to_water
    }

    /// `func_80ABCD40`: its speed, slower in water.
    fn func_80abcd40(&mut self) {
        self.unk_1e8 = 2.8 * if self.in_water() { 0.7 } else { 1.0 };
    }

    /// `func_80ABCDBC`: rolling, for 180 frames.
    fn func_80abcdbc(&mut self) {
        self.unk_1f4 = 0.0;
        self.func_80abcd40();
        self.stone_timer = 180;
        self.action = Action::Move;
    }

    /// `EnNy_SetupTurnToStone`.
    fn setup_turn_to_stone(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EN_NYU_HIT_STOP);
        self.action = Action::TurnToStone;
        self.unk_1e8 = 0.0;
    }

    /// `func_80ABCE50`.
    fn func_80abce50(&mut self) {
        if self.actor.xyz_dist_to_player_sq <= 160.0 * 160.0 {
            // func_80ABCD94.
            self.stone_timer = 0x14;
            self.action = Action::Func80ABCE90;
        }
    }

    /// `func_80ABCE90`.
    fn func_80abce90(&mut self) {
        let (mut rock, mut metal) = (self.unk_1d4 - 0x40, self.unk_1d8 + 0x40);
        if metal >= 0xFF {
            (rock, metal) = (0, 0xFF);
            // func_80ABCDAC.
            self.action = Action::Func80ABCEEC;
        }
        self.unk_1d4 = rock;
        self.unk_1d8 = metal;
    }

    /// `func_80ABCEEC` (by 2 a frame: at once).
    fn func_80abceec(&mut self) {
        let mut out = self.unk_1e0 + 2.0;
        if out >= 1.0 {
            out = 1.0;
            self.func_80abcdbc();
        }
        self.unk_1e0 = out;
    }

    /// `EnNy_Move`.
    fn roll(&mut self, play: &mut PlayState) {
        if !self.submerged() {
            self.actor.play_sfx_flagged(NA_SE_EN_NYU_MOVE - SFX_FLAG);
        }
        self.func_80abcd40();
        let stone_timer = self.stone_timer;
        self.stone_timer -= 1;
        if stone_timer <= 0 || self.hit_player {
            self.setup_turn_to_stone(play);
            return;
        }
        smooth_step_to_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 0xA, self.unk_1f4 as i16, 0);
        approach_f(&mut self.unk_1f4, 2000.0, 1.0, 100.0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        // (`yawDiff`: Link's pitch from it.)
        let yaw_diff = f_atan2f(self.actor.y_dist_to_player, self.actor.xz_dist_to_player);
        self.actor.speed_xz = (yaw_diff.cos() * self.unk_1e8).abs();
        if self.submerged() {
            self.unk_1ec = yaw_diff.sin() * self.unk_1e8;
        }
    }

    /// `EnNy_TurnToStone` (its spikes in at once, by 2 a frame): till it lands.
    fn turn_to_stone(&mut self, play: &mut PlayState) {
        let mut out = self.unk_1e0 - 2.0;
        if out <= 0.25 {
            out = 0.25;
            if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
                if !self.submerged() {
                    audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
                }
                self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND_TOUCH;
                self.actor.speed_xz = 0.0;
                self.actor.world_rot.y = self.actor.shape_rot.y;
                // func_80ABCE38.
                self.stone_timer = 0x3C;
                self.action = Action::Func80ABD11C;
            }
        }
        self.unk_1e0 = out;
    }

    /// `func_80ABD11C`.
    fn func_80abd11c(&mut self) {
        let (mut rock, mut metal) = (self.unk_1d4 + 0x40, self.unk_1d8 - 0x40);
        if rock >= 0xFF {
            (rock, metal) = (0xFF, 0);
            if self.stone_timer != 0 {
                self.stone_timer -= 1;
            } else {
                // func_80ABCD84.
                self.action = Action::Func80ABCE50;
            }
        }
        self.unk_1d4 = rock;
        self.unk_1d8 = metal;
    }

    /// `EnNy_CollisionCheck`: true when it dies.
    fn collision_check(&mut self, play: &mut PlayState) -> bool {
        self.hit_player = false;
        if self.collider.base.at_flags & AT_BOUNCED != 0 {
            self.collider.base.at_flags &= !AT_BOUNCED;
            self.hit_player = true;
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            self.actor.speed_xz = -4.0;
            return false;
        }
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            self.hit_player = true;
            return false;
        }
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return false;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        let p = self.collider.elements[0].info.ac_dmg_info.hit_pos;
        let effect_pos = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
        let mut wind_arrow = false;
        // Stone, all of it.
        if self.unk_1e0 == 0.25 && self.unk_1d4 == 0xFF {
            let reaction = self.actor.col_chk_info.damage_reaction;
            if matches!(reaction, 0xE | 0xF | 1 | 2) {
                wind_arrow = reaction == 0xE;
                if reaction == 2 {
                    self.unk_1ca = 4;
                }
                self.actor.apply_damage();
                self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_XLU, 80);
            }
        }
        self.stone_timer = 0;
        if self.actor.col_chk_info.health == 0 {
            self.actor.shape_shadow_alpha = 0;
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            self.unk_1d0 = wind_arrow;
            enemy_start_finishing_blow(play, &self.actor);
            return true;
        }
        play.with_ss(|ss| ss.hit_mark_spawn_fixed_scale(0, effect_pos));
        false
    }

    /// `func_80ABD3B8`: its weight, or, `arg2` under water and moving, its own way up or down.
    fn func_80abd3b8(&mut self, arg1: f32, arg2: f32) {
        let depth = self.actor.y_dist_to_water;
        if self.unk_1e8 == 0.0 || depth <= arg1 {
            self.actor.gravity = -0.4;
        } else if arg2 < depth {
            self.actor.gravity = 0.0;
            step_to_f(&mut self.actor.velocity.y, self.unk_1ec, 0.4);
        }
    }

    /// `EnNy_Update`.
    fn update_spike(&mut self, play: &mut PlayState) {
        self.timer = self.timer.wrapping_add(1);
        let spikes = self.unk_1e0 - 0.25;
        if self.unk_1ca != 0 {
            self.unk_1ca -= 1;
        }
        self.actor.set_focus(0.0);
        self.actor.scale = Vec3::splat(0.01);
        self.collider.elements[0].dim.scale = 1.33 * spikes + 1.0;
        let radius = 24.0 * spikes + 12.0;
        self.actor.shape_rot.x = self.actor.shape_rot.x.wrapping_add((self.unk_1e8 * 1000.0) as i16);
        self.func_80abd3b8(radius + 10.0, radius - 10.0);
        // Actor_MoveXZGravity.
        self.actor.move_forward();
        step_to_f(&mut self.unk_1e4, self.unk_1e8, 0.1);
        self.run_action(play);
        self.check_bg(play, radius);
        if self.collision_check(play) {
            for i in 0..8 {
                self.unk_1f8[i] = Self::around(play, self.actor.world_pos, 20.0);
            }
            self.timer = 0;
            self.update = Update::Death;
            self.action = Action::SetupDie;
            return;
        }
        if self.unk_1e0 > 0.25 {
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    /// `Actor_UpdateBgCheckInfo` from its foot, `radius` under its middle.
    fn check_bg(&mut self, play: &PlayState, radius: f32) {
        self.actor.prev_pos.y -= radius;
        self.actor.world_pos.y -= radius;
        self.actor.update_bg_check_info(&play.col, 20.0, 20.0, 60.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_1 | UPDBGCHECKINFO_FLAG_2);
        self.unk_1f0 = radius;
        self.actor.world_pos.y += radius;
    }

    /// `Rand_CenteredFloat(range)` round `pos`, x, y, z.
    fn around(play: &mut PlayState, pos: Vec3, range: f32) -> Vec3 {
        let x = play.rand.centered_float(range) + pos.x;
        let y = play.rand.centered_float(range) + pos.y;
        let z = play.rand.centered_float(range) + pos.z;
        Vec3::new(x, y, z)
    }

    /// `EnNy_SetupDie`: two frames on, the bubbles, its rocks' throw, its drop.
    fn setup_die(&mut self, play: &mut PlayState) {
        if self.timer < 2 {
            return;
        }
        let pos = self.actor.world_pos;
        if self.in_water() {
            for _ in 0..10 {
                let effect_pos = Self::around(play, pos, 30.0);
                let effect_scale = play.rand.s16_offset(0x50, 0x64);
                play.with_ss(|ss| ss.dt_bubble_spawn_color_profile(effect_pos, Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), effect_scale, 25, 0, 1));
            }
            for _ in 0..0x14 {
                let effect_pos = Self::around(play, pos, 30.0);
                play.with_ss(|ss| ss.bubble_spawn(effect_pos, 10.0, 10.0, 30.0, 0.25));
            }
        }
        for v in &mut self.unk_1f8[8..] {
            v.x = play.rand.centered_float(10.0);
            v.z = play.rand.centered_float(10.0);
            v.y = play.rand.zero_float(4.0) + 4.0;
        }
        self.timer = 0;
        if !self.unk_1d0 {
            crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_10);
        } else {
            crate::en_item00::item_drop_collectible(play, pos, crate::en_item00::ITEM00_ARROWS_SMALL);
        }
        audio_play_actor_sfx2(play, NA_SE_EN_NYU_DEAD);
        self.action = Action::Die;
    }

    /// `EnNy_Die`: its rocks fly, 31 frames under water and 16 out of it.
    fn die(&mut self) {
        let (across, down, frames) = if self.in_water() { (0.1, 0.4, 0x1F) } else { (0.15, 0.6, 0x10) };
        let (places, velocities) = self.unk_1f8.split_at_mut(8);
        for (p, v) in places.iter_mut().zip(velocities) {
            *p += *v;
            step_to_f(&mut v.x, 0.0, across);
            step_to_f(&mut v.y, -1.0, down);
            step_to_f(&mut v.z, 0.0, across);
        }
        if self.timer >= frames {
            self.actor.kill();
        }
    }

    /// `EnNy_UpdateDeath`.
    fn update_death(&mut self, play: &mut PlayState) {
        self.timer = self.timer.wrapping_add(1);
        if self.unk_1ca != 0 {
            self.unk_1ca -= 1;
        }
        self.run_action(play);
    }

    /// `EnNy_UpdateUnused`.
    fn update_unused(&mut self, play: &mut PlayState) {
        let spikes = self.unk_1e0 - 0.25;
        self.timer = self.timer.wrapping_add(1);
        self.actor.set_focus(0.0);
        self.actor.scale = Vec3::splat(0.01);
        self.check_bg(play, 24.0 * spikes + 12.0);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.actor.move_forward();
        step_to_f(&mut self.unk_1e4, self.unk_1e8, 0.1);
    }

    /// `this->actionFunc(this, play)`.
    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Func80ABCE50 => self.func_80abce50(),
            Action::Func80ABCE90 => self.func_80abce90(),
            Action::Func80ABCEEC => self.func_80abceec(),
            Action::Move => self.roll(play),
            Action::TurnToStone => self.turn_to_stone(play),
            Action::Func80ABD11C => self.func_80abd11c(),
            Action::SetupDie => self.setup_die(play),
            Action::Die => self.die(),
        }
    }
}

impl ActorImpl for EnNy {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    fn update(&mut self, play: &mut PlayState) {
        match self.update {
            Update::Update => self.update_spike(play),
            Update::Death => self.update_death(play),
            Update::Unused => self.update_unused(play),
        }
    }

    /// `EnNy_Draw`'s changes (its sphere on the actor's matrix) and `EnNy_DrawDeathEffect`'s; in
    /// both, burned, the hit's colour held on and the flames.
    fn draw_update(&mut self, play: &mut PlayState) {
        let dying = self.update == Update::Death;
        if !dying {
            self.collider.update_spheres(0, &actor_draw_matrix(&RenderState::of(&self.actor)));
        }
        if self.unk_1ca != 0 {
            let i = self.unk_1ca - 1;
            self.actor.color_filter_timer = self.actor.color_filter_timer.wrapping_add(1);
            let flame = if dying { i & 1 == 0 } else { i == 0 };
            if flame {
                let fire_pos = Self::around(play, self.actor.world_pos + FIRE_OFFSETS[(i & 3) as usize], 5.0);
                let r = self.actor.shape_rot;
                let me = play.cur_actor.map(|h| oot_game::effect::SsActor { handle: h, world_pos: self.actor.world_pos, shape_rot: [r.x, r.y, r.z] });
                play.effect_ss_en_fire_spawn_vec3f(me, fire_pos, 100, 0, 0, -1);
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if self.update == Update::Death {
            rs.values = self.unk_1f8[..8].iter().flat_map(|p| p.to_array()).collect();
            rs.switches = vec![self.timer as u32];
        } else {
            rs.values = vec![self.unk_1e0];
            rs.switches = vec![self.unk_1d4 as u32 & 0xFF, self.unk_1d8 as u32 & 0xFF];
        }
        rs
    }

    /// `EnNy_Draw`: the metal and the stone, one through the other, and its spikes while they're out;
    /// `EnNy_DrawDeathEffect`: its rocks.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let cmd = |bake: &str, transform: Mat4, env_alpha: Option<u8>| {
            let segments = env_alpha.map(|a| {
                let mut sv = SegmentValues::default();
                sv.env[SEG_ENV as usize] = Some([0, 0, 0, a]);
                sv
            });
            DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params: DrawParams { segments, ..Default::default() } }
        };
        match rs.switches.as_slice() {
            [rock, metal] => {
                let m = actor_draw_matrix(rs);
                out.xlu.push(cmd(BAKE_METAL, m, Some(*metal as u8)));
                out.xlu.push(cmd(BAKE_ROCK, m, Some(*rock as u8)));
                if let Some(&spikes) = rs.values.first().filter(|&&s| s > 0.25) {
                    out.opa.push(cmd(BAKE_SPIKE, m * Mat4::from_scale(Vec3::splat(spikes)), None));
                }
            }
            [timer] => {
                for (i, p) in rs.values.chunks_exact(3).enumerate().filter(|&(i, _)| (*timer as i32) < i as i32 + 22) {
                    let scale = rs.scale.x * 0.4 * (1.0 + i as f32 * 0.04);
                    let m = Mat4::from_translation(Vec3::from_slice(p)) * Mat4::from_scale(Vec3::splat(scale));
                    out.opa.push(cmd(BAKE_DEATH_ROCK, m, Some(255)));
                }
            }
            _ => {}
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
