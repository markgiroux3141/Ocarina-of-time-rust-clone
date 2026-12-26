//! `Demo_Gj` (`ovl_Demo_Gj/z_demo_gj.c`): the rubble of Ganon's Castle in the last fight's arena.
//!
//! - Type 4 (`DEMOGJ_TYPE_AROUNDARENA`): the ring of it round the arena, there for the whole fight. It
//!   smokes in three places until Ganondorf turns into Ganon.
//! - Types 8 to 14 (`DEMOGJ_TYPE_RUBBLE_PILE_1` to `_7`): the pile he bursts out of: thrown off as he
//!   rises (`Boss_Ganon2`'s `unk_314` 1), bouncing once and turning, gone as he floats (2).
//! - Types 16, 17 and 22 (`DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_1`, `_2`, `_TALL`): nothing until he floats,
//!   then three broken walls in the arena, four fifths as big. An explosion breaks one, or Ganon's swords
//!   (`killFlag`, and the way it flies, `unk_26C`), and it drops what its params say; as he falls for
//!   the last time (4) they go.
//!
//! `EffectSsKakera`'s list is the C's `&gGanonsCastleRubbleAroundArenaDL[28]` with `OBJECT_GEFF`:
//! 0xEA0 into `object_geff`, which is `gGanonRubbleDL`.
//!
//! **@bug (game)**: `DemoGj_FindGanon` returns nothing when it has him already; nobody looks.
//!
//! The whole overlay is ported; its `kREG`s, a debug feature, are 0.
//!
//! Placed in the last fight's arena (`ganon_demo`), one of type 4, the seven of the pile and six to
//! break.
//!
//! **Params**: bits 0 to 7 the type (`DEMOGJ_TYPE_*`), bits 8 to 10 how many it drops, bits 11 to 15
//! what (`ITEM00_*`). **Flags**: none.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile, actor_get_collided_explosive};
use oot_game::actor_schema::{ActorSchema, Field, Kind, ObjectNeed, Source};
use oot_game::collision_check::*;
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::sys_matrix::{MtxF, rad_to_binang};

use crate::bg_mori::{actor_base, player_pos, set_bg_actor, source};
use crate::bg_spot02_objects::NA_SE_EV_GRAVE_EXPLOSION;
use crate::boss_ganon2::{ACTOR_BOSS_GANON2, BossGanon2};
use crate::en_item00::item_drop_collectible;

/// `ACTOR_DEMO_GJ` (`actor_table.h`).
pub const ACTOR_DEMO_GJ: i16 = 0x01B1;
pub const OBJECT: &str = "object_gj";
/// The pieces' object, and its id (`OBJECT_GEFF`).
pub(crate) const RUBBLE_OBJECT: &str = "object_geff";
pub(crate) const OBJECT_GEFF: i16 = 0x0186;

/// `Demo_Gj_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_DEMO_GJ,
    name: "Demo_Gj",
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `DemoGjType`.
pub const DEMOGJ_TYPE_AROUNDARENA: i32 = 4;
pub const DEMOGJ_TYPE_RUBBLE_PILE_1: i32 = 8;
pub const DEMOGJ_TYPE_RUBBLE_PILE_7: i32 = 14;
pub const DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_1: i32 = 16;
pub const DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_2: i32 = 17;
pub const DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_TALL: i32 = 22;

/// `DemoGj_GetType`.
pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[
        (DEMOGJ_TYPE_AROUNDARENA, "round the arena"),
        (DEMOGJ_TYPE_RUBBLE_PILE_1, "the pile, piece 1"),
        (9, "the pile, piece 2"),
        (10, "the pile, piece 3"),
        (11, "the pile, piece 4"),
        (12, "the pile, piece 5"),
        (13, "the pile, piece 6"),
        (DEMOGJ_TYPE_RUBBLE_PILE_7, "the pile, the tall piece"),
        (DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_1, "to break, long"),
        (DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_2, "to break, wide"),
        (18, "gone at init (set in layer 4)"),
        (19, "gone at init (set in layer 4)"),
        (20, "gone at init (set in layer 4)"),
        (21, "gone at init (set in layer 4)"),
        (DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_TALL, "to break, tall"),
    ]),
    "which piece; any other is gone",
);
/// `DemoGj_GetCollectibleAmount`.
pub const AMOUNT: Field = Field::params("collectibleAmount", 8, 3, Kind::Range(0, 7), "how many collectibles it drops, broken (types 16, 17 and 22)");
/// `DemoGj_GetCollectibleType`.
pub const COLLECTIBLE: Field = Field::params("collectibleType", 11, 5, Kind::Drop, "what it drops, broken (types 16, 17 and 22; 31 on the others, unread)");
/// `shape.rot.x`.
pub const ROT_X: Field = Field::rot("shape.rot.x", Source::RotX, 0, 16, Kind::Rotation, "its pitch (only layer 4's have one)");

/// Demo_Gj's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema =
    ActorSchema { fields: &[TYPE, AMOUNT, COLLECTIBLE, ROT_X], flags: &[], todo: false, objects: &[ObjectNeed::new(RUBBLE_OBJECT).when("type", &[16, 17, 22]).note("its pieces")], texts: &[] };

/// `sCylinderInit1`, `sCylinderInit2`, `sCylinderInit3`: only explosives (`DMG_EXPLOSIVE`) reach them.
const fn cylinder(radius: i16, height: i16) -> ColliderCylinderInit {
    ColliderCylinderInit {
        base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK0,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0008, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
            at_elem_flags: ATELEM_NONE,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags: OCELEM_NONE,
        },
        dim: Cylinder16 { radius, height, y_shift: 0, pos: [0; 3] },
    }
}

/// The lists and collisions: 0 round the arena, 1 to 6 `gGanonsCastleRubble2` to `7`, 7 the tall.
fn model(i: usize) -> String {
    match i {
        0 => "gGanonsCastleRubbleAroundArena".into(),
        7 => "gGanonsCastleRubbleTall".into(),
        i => format!("gGanonsCastleRubble{}", i + 1),
    }
}

pub struct DemoGj {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    /// The index of its function in `sUpdateFuncs` and `sDrawFuncs`.
    pub update_mode: i32,
    pub draw_config: i32,
    /// `rotationVec`.
    pub rotation_vec: [i16; 3],
    /// `ganon`.
    pub ganon: Option<ActorHandle>,
    pub is_transformed_into_ganon: bool,
    pub is_rotated: bool,
    pub colliders: Vec<ColliderCylinder>,
    /// `killFlag`, `unk_26C`: `Boss_Ganon2` breaks it, and the way it flies.
    pub kill_flag: bool,
    pub unk_26c: Vec3,
}

impl DemoGj {
    /// `DemoGj_GetType`.
    pub fn ty(&self) -> i32 {
        TYPE.value(self.actor.params)
    }

    /// `DemoGj_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = DemoGj {
            actor,
            bg: BG_ACTOR_MAX,
            update_mode: 0,
            draw_config: 0,
            rotation_vec: [0; 3],
            ganon: None,
            is_transformed_into_ganon: false,
            is_rotated: false,
            colliders: Vec::new(),
            kill_flag: false,
            unk_26c: Vec3::ZERO,
        };
        let ty = this.ty();
        match ty {
            // DemoGj_InitRubbleAroundArena.
            DEMOGJ_TYPE_AROUNDARENA => this.init_set_indices(play, 0, 1, Some(0)),
            // DemoGj_InitRubblePile1 to 7.
            DEMOGJ_TYPE_RUBBLE_PILE_1..=DEMOGJ_TYPE_RUBBLE_PILE_7 => {
                let piece = ty - DEMOGJ_TYPE_RUBBLE_PILE_1 + 1;
                this.init_set_indices(play, piece, piece + 1, Some(piece as usize));
            }
            // DemoGj_InitDestructableRubble1, DemoGj_InitDestructableRubble2.
            DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_1 => {
                this.init_set_indices(play, 15, 0, None);
                this.colliders = vec![ColliderCylinder::new(&cylinder(30, 100)); 3];
            }
            DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_2 => {
                this.init_set_indices(play, 16, 0, None);
                this.colliders = vec![ColliderCylinder::new(&cylinder(25, 110)); 3];
            }
            // DemoGj_InitDestructableRubbleTall.
            DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_TALL => {
                this.init_set_indices(play, 17, 0, None);
                this.colliders = vec![ColliderCylinder::new(&cylinder(25, 200))];
            }
            _ => this.actor.kill(),
        }
        Box::new(this)
    }

    /// `DemoGj_InitCommon`: the size and the collision.
    fn init_common(&mut self, play: &mut PlayState, m: usize) {
        self.actor.scale = Vec3::splat(100.0 / 1000.0);
        self.bg = set_bg_actor(play, &self.actor, OBJECT, &format!("{}Col", model(m)), 0);
    }

    /// `DemoGj_InitSetIndices`: gone in a cutscene's layer.
    fn init_set_indices(&mut self, play: &mut PlayState, update_mode: i32, draw_config: i32, m: Option<usize>) {
        if play.is_cutscene_layer() {
            self.actor.kill();
            return;
        }
        self.update_mode = update_mode;
        self.draw_config = draw_config;
        if let Some(m) = m {
            self.init_common(play, m);
        }
    }

    /// `DemoGj_FindGanon`.
    fn find_ganon(&mut self, play: &PlayState) {
        if self.ganon.is_none() {
            self.ganon = play.actors.category(ACTORCAT_BOSS).iter().copied().find(|&h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BOSS_GANON2));
        }
    }

    /// `func_809797E4`: Ganon's `unk_314` is `arg1`.
    fn func_809797e4(&self, play: &PlayState, arg1: u8) -> bool {
        self.ganon.and_then(|h| play.actors.downcast::<BossGanon2>(h)).is_some_and(|g| g.unk_314 == arg1)
    }

    /// `DemoGj_SpawnSmoke`.
    fn spawn_smoke(play: &mut PlayState, pos: Vec3, arg2: f32) {
        let temp = arg2 * 0.2;
        play.with_ss(|ss| {
            let scale = (temp * ss.rand.zero_one() + arg2) as i32 as i16;
            ss.func_800283d4(pos, Vec3::Y * 6.0, Vec3::ZERO, [0; 4], [0; 4], scale, 15, 90);
        });
    }

    /// `DemoGj_DropCollectible`.
    fn drop_collectible(&self, play: &mut PlayState) {
        for _ in 0..AMOUNT.value(self.actor.params) {
            item_drop_collectible(play, self.actor.world_pos, COLLECTIBLE.value(self.actor.params) as i16);
        }
    }

    /// `DemoGj_Explode`: six pieces round `initial_pos`, thrown along `direction`, and the sound
    /// (`DemoGj_PlayExplosionSfx`).
    fn explode(&self, play: &mut PlayState, initial_pos: Vec3, direction: Vec3) {
        play.with_ss(|ss| {
            let mut theta = 0i16;
            for _ in 0..6 {
                let x = sin_s(theta) * 16.0;
                let y = (ss.rand.zero_one() * 5.0) + 2.0;
                let z = cos_s(theta) * 16.0;
                let vy = (ss.rand.zero_one() * 36.0) + 6.0;
                let velocity = Vec3::new((x * 0.6) + (12.0 * direction.x), vy, (z * 0.6) + (12.0 * direction.z));
                let aux = ss.rand.zero_one();
                let arg5 = if aux < 0.1 {
                    0x61
                } else if aux < 0.7 {
                    0x41
                } else {
                    0x21
                };
                let scale = (ss.rand.zero_one() * 20.0 + 20.0) as i32 as i16;
                let life = (ss.rand.zero_one() * 30.0) as i32 + 30;
                ss.kakera_spawn(initial_pos + Vec3::new(x, y, z), velocity, initial_pos, -200, arg5, 10, 10, 0, scale, 20, 300, life, -1, OBJECT_GEFF, Some((RUBBLE_OBJECT, "gGanonRubbleDL")));
                theta = theta.wrapping_add(0x2AAA);
            }
        });
        play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 50, NA_SE_EV_GRAVE_EXPLOSION);
    }

    /// `DemoGj_SetupRotation`, landing: 1086 up, he bounces once. The tall one's looked at 190 lower.
    fn setup_rotation(&mut self) {
        let vertical_translation = if self.ty() == DEMOGJ_TYPE_RUBBLE_PILE_7 { -190.0 } else { 0.0 };
        let y = self.actor.world_pos.y + vertical_translation;
        if y <= 1086.0 && self.actor.velocity.y < 0.0 && !self.is_rotated {
            self.actor.velocity.y *= -1.0;
            if self.actor.velocity.y <= -self.actor.gravity {
                self.actor.velocity.y = 0.0;
                self.actor.speed_xz = 0.0;
            }
            self.is_rotated = true;
        }
    }

    /// `DemoGj_SetupMovement`: thrown up and away from Ganondorf; from under him, towards Link.
    fn setup_movement(&mut self, play: &PlayState) {
        let Some(g) = self.ganon.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos) else { return };
        let a = &mut self.actor;
        let mut d = a.world_pos - g;
        a.speed_xz = 10.0;
        a.velocity.y = if TYPE.value(a.params) == DEMOGJ_TYPE_RUBBLE_PILE_7 { 70.0 } else { 40.0 };
        a.min_velocity_y = -29.0;
        a.gravity = -5.0;
        if d.x == 0.0 && d.z == 0.0 {
            d = player_pos(play) - a.world_pos;
        }
        if d.x != 0.0 || d.z != 0.0 {
            a.world_rot.y = rad_to_binang(d.x.atan2(d.z));
        }
    }

    /// `DemoGj_SpawnSmokePreBattle1`, `2` and `3`: the smoke every third frame till he's Ganon.
    fn spawn_smoke_pre_battle(&mut self, play: &mut PlayState) {
        const AT: [Vec3; 3] = [Vec3::new(-371.0, 1188.0, -303.0), Vec3::new(-119.0, 1056.0, -147.0), Vec3::new(-6.0, 1053.0, -473.0)];
        for (i, pos) in AT.into_iter().enumerate() {
            if !self.is_transformed_into_ganon {
                if play.gameplay_frames as usize % 3 == i {
                    Self::spawn_smoke(play, pos, 300.0);
                }
                // DemoGj_CheckIfTransformedIntoGanon.
                if self.func_809797e4(play, 3) {
                    self.is_transformed_into_ganon = true;
                }
            }
        }
    }

    /// `func_8097A000` and the other six pieces' like it: flying, turning, landing.
    fn fly(&mut self) {
        self.actor.move_forward();
        self.rotation_vec[1] = self.rotation_vec[1].wrapping_add(1000);
        self.rotation_vec[2] = self.rotation_vec[2].wrapping_add(3000);
        self.setup_rotation();
    }

    /// `func_8097B128`, `func_8097B6C4`, `func_8097B9BC`: he's floating: here, four fifths as big.
    fn appear(&mut self, play: &mut PlayState, m: usize, update_mode: i32, draw_config: i32) {
        if self.func_809797e4(play, 2) {
            self.init_common(play, m);
            self.update_mode = update_mode;
            self.draw_config = draw_config;
            self.actor.scale *= 0.8;
            play.col.dyna.set_source(self.bg, source(&self.actor));
        }
    }

    /// `func_8097AEE8`, `func_8097B450`, `Collider_UpdateCylinder`: its cylinders along it.
    fn place_cylinders(&mut self) {
        let pos = self.actor.world_pos;
        let (sin, cos) = (sin_s(self.actor.world_rot.y), cos_s(self.actor.world_rot.y));
        // How far along its z and its x.
        let at: &[(f32, f32)] = match self.ty() {
            DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_1 => &[(20.0, -20.0), (-20.0, 20.0), (-60.0, 60.0)],
            DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_2 => &[(0.0, 35.0), (0.0, -10.0), (0.0, -55.0)],
            _ => {
                self.colliders[0].update(&self.actor);
                return;
            }
        };
        for (c, &(z, x)) in self.colliders.iter_mut().zip(at) {
            c.dim.pos = [(pos.x + z * sin + x * cos) as i32 as i16, pos.y as i32 as i16, (pos.z + z * cos - x * sin) as i32 as i16];
        }
    }

    /// `DemoGj_DirectedExplosion`, `2`, `DemoGj_DirectedDoubleExplosion`: once, the tall one again 100
    /// up.
    fn directed_explosion(&self, play: &mut PlayState, direction: Vec3) {
        self.explode(play, self.actor.world_pos, direction);
        if self.ty() == DEMOGJ_TYPE_DESTRUCTABLE_RUBBLE_TALL {
            self.explode(play, self.actor.world_pos + Vec3::Y * 100.0, direction);
        }
    }

    /// `func_8097B22C`, `func_8097B750`, `func_8097BA48`: gone with Ganon, broken by an explosion or
    /// by him.
    fn wait_to_break(&mut self, play: &mut PlayState) {
        if self.func_809797e4(play, 4) {
            self.actor.kill();
        } else {
            // DemoGj_HasCylinderAnyExploded, DemoGj_HitByExplosion.
            let exploded = self.colliders.iter_mut().any(|c| actor_get_collided_explosive(play, &mut c.base).is_some());
            if exploded || self.kill_flag {
                let direction = if exploded { Vec3::ZERO } else { Vec3::new(self.unk_26c.x, 0.0, self.unk_26c.z) };
                self.drop_collectible(play);
                self.directed_explosion(play, direction);
                self.actor.kill();
            }
        }
        self.place_cylinders();
        // DemoGj_SetCylindersAsAC.
        for (i, c) in self.colliders.iter_mut().enumerate() {
            play.collision_check_set_ac(&self.actor, i as u8, c);
        }
    }
}

impl ActorImpl for DemoGj {
    actor_base!();

    /// `DemoGj_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `DemoGj_Update`: `sUpdateFuncs[updateMode]`.
    fn update(&mut self, play: &mut PlayState) {
        match self.update_mode {
            // DemoGj_UpdateRubbleAroundArena.
            0 => {
                self.find_ganon(play);
                self.spawn_smoke_pre_battle(play);
            }
            // DemoGj_Update01 to 07: he's rising.
            1..=7 => {
                self.find_ganon(play);
                if self.func_809797e4(play, 1) {
                    self.setup_movement(play);
                    self.update_mode += 7;
                    self.draw_config += 7;
                }
            }
            // DemoGj_Update08 to 14.
            8..=14 => {
                self.fly();
                if self.func_809797e4(play, 2) {
                    self.actor.kill();
                }
            }
            // DemoGj_Update15, 16 and 17.
            15..=17 => {
                self.find_ganon(play);
                let i = self.update_mode - 15;
                self.appear(play, [1, 2, 7][i as usize], 18 + i, 16 + i);
            }
            // DemoGj_Update18, 19 and 20.
            _ => self.wait_to_break(play),
        }
    }

    fn render_state(&self) -> RenderState {
        RenderState { angles: self.rotation_vec.to_vec(), switches: vec![self.draw_config as u32], ..RenderState::of(&self.actor) }
    }

    /// `DemoGj_Draw`: `sDrawFuncs[drawConfig]`: `DemoGj_DrawCommon`, or `DemoGj_DrawRotated` for the
    /// flying ones.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let config = rs.switches[0] as usize;
        let m = match config {
            // DemoGj_DrawNothing.
            0 => return,
            1..=8 => config - 1,
            9..=15 => config - 8,
            16 => 1,
            17 => 2,
            _ => 7,
        };
        let mut transform = actor_draw_matrix(rs);
        if (9..=15).contains(&config) {
            let mut r = MtxF::IDENTITY;
            r.rotate_zyx(rs.angles[0], rs.angles[1], rs.angles[2]);
            transform *= r.to_mat4();
        }
        out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, &format!("{}DL", model(m)))), transform));
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        self.colliders.get_mut(id as usize).map(ColliderMut::Cylinder)
    }
}
