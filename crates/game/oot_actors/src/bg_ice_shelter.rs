//! `Bg_Ice_Shelter` (`ovl_Bg_Ice_Shelter/z_bg_ice_shelter.c`): red ice, round a chest, a pot or a
//! doorway, and over King Zora: gone only by blue fire (`En_Ice_Hono`), which melts it away over 51
//! frames, steaming (`NA_SE_EV_ICE_MELT`), its switch flag then set.
//!
//! The blocks (types 0, 1 and 4) push Link out and turn his weapons with their colliders; the platform
//! and the wall are DynaPoly actors. King Zora's (type 4, spawned by `En_Kz` as its child) keeps its
//! parent's `freezeTimer` at 10000, or 50 once lit, and chimes (`NA_SE_SY_CORRECT_CHIME`) as it goes.
//!
//! The whole overlay is ported. Left out: its highlight (`func_8002ED80`), kept as data, as for
//! `Obj_Ice_Poly`.
//!
//! The original's: the Ice Cavern's rooms 0, 1, 3, 5, 6, 9 and 11, two doorways of them (type 3);
//! Zora's Domain as an adult, over the shop's way in (0x0304). Type 2 is Master Quest's.
//!
//! Params: `type` bits 8 to 10; `noSwitchFlag` bit 6; `switchFlag` bits 0 to 5.
//! Flags: reads and sets switch flag `switchFlag` (not with `noSwitchFlag`).

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::NA_SE_SY_CORRECT_CHIME;
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_ice::{GRAY, OBJECT, WHITE};
use crate::bg_mori::{actor_base, set_bg_actor};
use crate::en_ice_hono::ACTOR_EN_ICE_HONO;
use crate::obj_ice_poly::NA_SE_EV_ICE_MELT;

/// `ACTOR_BG_ICE_SHELTER` (`actor_table.h`: 0x00EF).
pub const ACTOR_BG_ICE_SHELTER: i16 = 0x00EF;

/// `Bg_Ice_Shelter_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_ICE_SHELTER, name: "Bg_Ice_Shelter", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `RedIceType`.
pub const RED_ICE_LARGE: i16 = 0;
pub const RED_ICE_SMALL: i16 = 1;
pub const RED_ICE_PLATFORM: i16 = 2;
pub const RED_ICE_WALL: i16 = 3;
pub const RED_ICE_KING_ZORA: i16 = 4;

/// `BGICESHELTER_GET_TYPE`, `BGICESHELTER_NO_SWITCH_FLAG`, `PARAMS_GET_U(params, 0, 6)`.
pub const TYPE: Field = Field::params(
    "type",
    8,
    3,
    Kind::Named(&[(0, "a large block"), (1, "a small block"), (2, "a platform to climb"), (3, "a wall across a corridor"), (4, "over King Zora")]),
    "its shape",
);
pub const NO_SWITCH_FLAG: Field = Field::params("noSwitchFlag", 6, 1, Kind::Named(&[(0, "its flag"), (1, "no flag")]), "whether it keeps a switch flag");
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set once it's melted; set at init, it's gone");

pub const UNUSED: Field = Field::params("unused", 7, 1, Kind::Unused, "set with no flag; read by nothing");

/// Bg_Ice_Shelter's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, NO_SWITCH_FLAG, UNUSED, SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set once melted; set at init, gone (not with noSwitchFlag)")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `sCylinderInit1`: what blue fire hits, and what pushes Link out.
pub const CYLINDER_INIT1: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_OTHER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 0, height: 0, y_shift: 0, pos: [0, 0, 0] },
};
/// `sCylinderInit2`: what weapons bounce off.
pub const CYLINDER_INIT2: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HARD, at_flags: AT_NONE, ac_flags: AC_ON | AC_HARD | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x4FC1_FFF6, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 0, height: 0, y_shift: 0, pos: [0, 0, 0] },
};
const COL1: u8 = 0;
const COL2: u8 = 1;

/// `sRedIceScales`, `sKingZoraRedIceScale`, `cylinderRadii`, `cylinderHeights`, by type.
pub const SCALES: [f32; 5] = [0.1, 0.06, 0.1, 0.1, 0.25];
pub const KING_ZORA_SCALE: Vec3 = Vec3::new(0.18, 0.27, 0.24);
pub const RADII: [i16; 5] = [47, 33, 44, 41, 100];
pub const HEIGHTS: [i16; 5] = [80, 54, 90, 60, 200];
/// `sMeltingRates`, `sSteamEffectScales`, by type.
pub const MELTING_RATES: [f32; 5] = [-0.0015, -0.0009, -0.0016, -0.0016, -0.00375];
pub const STEAM_SCALES: [f32; 5] = [1.0, 0.6, 1.2, 1.0, 1.8];
/// `sSteamCircleAngles`, `sSteamLinePositions`.
const STEAM_CIRCLE_ANGLES: [i16; 8] = [0x0000, 0x4000, 0x2000, 0x6000, 0x1000, 0x5000, 0x3000, 0x7000];
const STEAM_LINE_POSITIONS: [i16; 8] = [0x0000, 0x003C, 0x0018, 0x0054, 0x0030, 0x000C, 0x0048, 0x0024];

/// The three shapes' bakes: the env colour (255, 0, 0, alpha) the draw's, their scrolls on
/// segments 8 and 9.
const BLOCK_BAKE: &str = "Bg_Ice_Shelter/block";
const PLATFORM_BAKE: &str = "Bg_Ice_Shelter/platform";
const WALL_BAKE: &str = "Bg_Ice_Shelter/wall";
const SEG_SCROLL: u8 = 0x08;
const SEG_SCROLL2: u8 = 0x09;
const SEG_ENV: u8 = 0x0B;

/// The block's scroll at `gameplayFrames`; the platform's two.
fn block_scroll(f: u32) -> Vec<(u32, u32)> {
    let (n, p) = (f.wrapping_neg() & 0x7F, f & 0x7F);
    gfx_two_tex_scroll(0, n, n, 0x20, 0x20, 1, n, p, 0x20, 0x20)
}
fn platform_scroll(f: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, f & 0xFF, 0x40, 0x40, 1, 0, f.wrapping_neg() & 0xFF, 0x40, 0x40)
}
fn platform_scroll2(f: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, f.wrapping_neg() & 0xFF, f & 0xFF, 0x40, 0x40, 1, f & 0xFF, f & 0xFF, 0x40, 0x40)
}

/// The red ice's three meshes.
pub fn bakes() -> Vec<MeshBake> {
    let env = || (SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false });
    let bake = |name: &str, dl: &str, segments| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments,
        prelude: vec![SEG_ENV],
        body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]),
    };
    vec![
        bake(BLOCK_BAKE, "gRedIceBlockDL", vec![env(), (SEG_SCROLL, BakeSegment::Dynamic(block_scroll(0)))]),
        bake(PLATFORM_BAKE, "gRedIcePlatformDL", vec![env(), (SEG_SCROLL, BakeSegment::Dynamic(platform_scroll(0))), (SEG_SCROLL2, BakeSegment::Dynamic(platform_scroll2(0)))]),
        bake(WALL_BAKE, "gRedIceWallDL", vec![env()]),
    ]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Idle,
    Melt,
}

pub struct BgIceShelter {
    /// `dyna.actor`, `dyna.bgId` (the platform's and the wall's).
    pub actor: Actor,
    pub bg: Option<u16>,
    pub action: Action,
    pub alpha: i16,
    /// `cylinder1`: blue fire's target and the push; `cylinder2`: the blocks', hard to weapons.
    pub cylinder1: ColliderCylinder,
    pub cylinder2: ColliderCylinder,
}

impl BgIceShelter {
    /// `BGICESHELTER_GET_TYPE`: past 4 the C reads past its tables; 4 here.
    pub fn ty(&self) -> i16 {
        TYPE.get(self.actor.params).min(RED_ICE_KING_ZORA)
    }

    /// Whether it's one of the blocks (no DynaPoly, the second cylinder).
    fn is_block(&self) -> bool {
        matches!(self.ty(), RED_ICE_LARGE | RED_ICE_SMALL | RED_ICE_KING_ZORA)
    }

    fn switch_flag(&self) -> Option<i32> {
        (NO_SWITCH_FLAG.get(self.actor.params) == 0).then(|| SWITCH_FLAG.value(self.actor.params))
    }

    /// `BgIceShelter_InitColliders`.
    fn init_colliders(&mut self) {
        let ty = self.ty() as usize;
        for c in [&mut self.cylinder1, &mut self.cylinder2] {
            c.update(&self.actor);
            c.dim.radius = RADII[ty];
            c.dim.height = HEIGHTS[ty];
            if ty as i16 == RED_ICE_KING_ZORA {
                c.dim.pos[2] += 30;
            }
        }
    }

    /// `BgIceShelter_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_distance = 1200.0;
        actor.culling_volume_scale = 500.0;
        actor.culling_volume_downward = 1000.0;
        let mut this = BgIceShelter { actor, bg: None, action: Action::Idle, alpha: 255, cylinder1: ColliderCylinder::new(&CYLINDER_INIT1), cylinder2: ColliderCylinder::new(&CYLINDER_INIT2) };
        let ty = this.ty();
        if ty == RED_ICE_KING_ZORA {
            this.actor.world_rot.x = this.actor.world_rot.x.wrapping_add(0xBB8);
            this.actor.world_pos.y -= 45.0;
            this.actor.shape_rot.x = this.actor.world_rot.x;
            this.actor.world_pos.z -= 38.0;
            this.actor.scale = KING_ZORA_SCALE;
        } else {
            this.actor.scale = Vec3::splat(SCALES[ty as usize]);
        }
        match ty {
            RED_ICE_PLATFORM => this.bg = Some(set_bg_actor(play, &this.actor, OBJECT, "gRedIcePlatformCol", 0)),
            RED_ICE_WALL => this.bg = Some(set_bg_actor(play, &this.actor, OBJECT, "gRedIceWallCol", 0)),
            _ => {}
        }
        this.init_colliders();
        this.actor.col_chk_info.mass = MASS_IMMOVABLE;
        if this.switch_flag().is_some_and(|f| play.flags.get_switch(f)) {
            this.actor.kill();
        }
        Box::new(this)
    }

    /// `BgIceShelter_RotateY`.
    fn rotate_y(src: Vec3, angle: i16) -> Vec3 {
        let (sin, cos) = (sin_s(angle), cos_s(angle));
        Vec3::new((src.z * sin) + (src.x * cos), src.y, (src.z * cos) - (src.x * sin))
    }

    /// `BgIceShelter_SpawnSteamAround`: two chances a frame, at opposite sides of the ice.
    fn spawn_steam_around(&self, play: &mut PlayState, chance: f32, scale: f32) {
        let frame = (play.gameplay_frames & 7) as usize;
        for i in 0..2 {
            if chance < play.rand.zero_one() {
                continue;
            }
            let distance = 42.0 * scale;
            let p = self.actor.world_pos;
            let angle = STEAM_CIRCLE_ANGLES[frame].wrapping_add(if i == 1 { i16::MIN } else { 0 });
            let (sin, cos) = (sin_s(angle), cos_s(angle));
            let pos = Vec3::new((distance * sin) + p.x, (16.0 * scale) + p.y, (distance * cos) + p.z);
            let vx = ((play.rand.zero_one() * 3.0) - 1.0) * sin;
            let vz = ((play.rand.zero_one() * 3.0) - 1.0) * cos;
            let accel = Vec3::new(0.07 * sin, 0.8, 0.07 * cos);
            let life = ((play.rand.zero_one() * 40.0) + 40.0) as i16 as f32 * scale;
            play.with_ss(|ss| ss.func_8002829c(pos, Vec3::new(vx, 0.0, vz), accel, WHITE, GRAY, (450.0 * scale) as i16, life as i16));
        }
    }

    /// `BgIceShelter_SpawnSteamAlong`: the wall's, along it.
    fn spawn_steam_along(&self, play: &mut PlayState, chance: f32) {
        let frame = (play.gameplay_frames & 7) as usize;
        for sign in [-1.0, 1.0] {
            if chance < play.rand.zero_one() {
                continue;
            }
            let x = (STEAM_LINE_POSITIONS[frame] as f32 + ((play.rand.zero_one() * 12.0) - 6.0)) * sign;
            let z = ((84.0 - x) * 0.2) + (play.rand.zero_one() * 20.0);
            let pos = Self::rotate_y(Vec3::new(x, 15.0, z), self.actor.world_rot.y) + self.actor.world_pos;
            let vx = (play.rand.zero_one() * 3.0) - 1.5;
            let vz = (play.rand.zero_one() * 3.0) - 1.5;
            let ax = (play.rand.zero_one() * 0.14) - 0.07;
            let az = (play.rand.zero_one() * 0.14) - 0.07;
            let life = (play.rand.zero_one() * 40.0) + 40.0;
            play.with_ss(|ss| ss.func_8002829c(pos, Vec3::new(vx, 0.0, vz), Vec3::new(ax, 0.8, az), WHITE, GRAY, 450, life as i16));
        }
    }

    /// `this->dyna.actor.parent->freezeTimer = timer` (King Zora's), with a parent.
    fn freeze_king_zora(&self, play: &mut PlayState, timer: u16) {
        if self.ty() == RED_ICE_KING_ZORA
            && let Some(p) = self.actor.parent.and_then(|h| play.actors.actor_mut(h))
        {
            p.freeze_timer = timer;
        }
    }

    /// The blocks' push and their hardness, each frame they stand.
    fn set_block_colliders(&mut self, play: &mut PlayState) {
        if self.is_block() {
            play.collision_check_set_oc(&self.actor, COL1, &mut self.cylinder1);
            play.collision_check_set_ac(&self.actor, COL2, &mut self.cylinder2);
        }
    }

    /// `BgIceShelter_Idle`.
    fn idle(&mut self, play: &mut PlayState) {
        self.freeze_king_zora(play, 10000);
        if self.cylinder1.base.ac_flags & AC_HIT != 0 {
            self.cylinder1.base.ac_flags &= !AC_HIT;
            if self.cylinder1.base.ac.and_then(|h| play.actors.actor(h)).is_some_and(|a| a.id == ACTOR_EN_ICE_HONO) {
                self.freeze_king_zora(play, 50);
                // BgIceShelter_SetupMelt.
                self.action = Action::Melt;
                self.alpha = 255;
                audio_play_actor_sfx2(play, NA_SE_EV_ICE_MELT);
            }
        }
        self.set_block_colliders(play);
        play.collision_check_set_ac(&self.actor, COL1, &mut self.cylinder1);
    }

    /// `BgIceShelter_Melt`.
    fn melt(&mut self, play: &mut PlayState) {
        let ty = self.ty() as usize;
        self.alpha = (self.alpha - 5).clamp(0, 255);
        self.actor.scale.y = (self.actor.scale.y + MELTING_RATES[ty]).max(0.0001);
        if self.alpha > 80 {
            self.set_block_colliders(play);
        }
        let chance = if self.alpha > 180 {
            1.0
        } else if self.alpha > 60 {
            0.5
        } else {
            0.0
        };
        // sSteamSpawnFuncs.
        if ty as i16 == RED_ICE_WALL { self.spawn_steam_along(play, chance) } else { self.spawn_steam_around(play, chance, STEAM_SCALES[ty]) }
        if self.alpha <= 0 {
            if let Some(f) = self.switch_flag() {
                play.flags.set_switch(f);
            }
            if ty as i16 == RED_ICE_KING_ZORA {
                play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            }
            self.actor.kill();
        }
    }
}

impl ActorImpl for BgIceShelter {
    actor_base!();

    /// `BgIceShelter_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        if let Some(bg) = self.bg {
            play.col.dyna.delete_bg_actor(bg);
        }
    }

    /// `BgIceShelter_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Idle => self.idle(play),
            Action::Melt => self.melt(play),
        }
        if let Some(bg) = self.bg {
            play.col.dyna.set_source(bg, crate::bg_mori::source(&self.actor));
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COL1 => Some(ColliderMut::Cylinder(&mut self.cylinder1)),
            COL2 => Some(ColliderMut::Cylinder(&mut self.cylinder2)),
            _ => None,
        }
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        self.bg.filter(|&b| b != eng_collision::dyna::BG_ACTOR_MAX)
    }

    /// `BgIceShelter_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let f = play.gameplay_frames;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ENV as usize] = Some([255, 0, 0, self.alpha as u8]);
        let bake = match self.ty() {
            RED_ICE_PLATFORM => {
                sv.read(SEG_SCROLL, &platform_scroll(f));
                sv.read(SEG_SCROLL2, &platform_scroll2(f));
                PLATFORM_BAKE
            }
            RED_ICE_WALL => WALL_BAKE,
            _ => {
                sv.read(SEG_SCROLL, &block_scroll(f));
                BLOCK_BAKE
            }
        };
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
