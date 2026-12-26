//! `En_Bw` (`ovl_En_Bw/z_en_bw.c`): the Torch Slug: a slug with a fire on its back.
//!
//! Placed in the Fire Temple: two in room 4, three in room 5, four in room 15.
//!
//! - **Crawling** (`func_809CEA24`): stretching and bunching along (`unk_240`), its colour with it;
//!   along the walls, turning off from what's in front (every fourth frame, by its `unk_264`,
//!   `unk_270`, `unk_27C`, `unk_288`: ahead, and to either side) and from the edge of the floor.
//!   With its fire it wanders (`unk_221` 3); Link within 200 in front of it, its eyes go up
//!   (`func_809CF72C`) and it's after him (0) for a while; its fire out (1) it runs from him,
//!   blue, till it catches again (600 frames).
//! - **At him** (`func_809CF8F0`, `func_809CF984`): within 90 it leaps at him; in lava it's gone.
//!   Its fire burns Link for 8 (`sCylinderInit1`, 30 by 65); off his shield (`AT_BOUNCED`) it's
//!   thrown back all the same, with no sound of a blow.
//! - **Hit** (`func_809D0584`, `sDamageTable`): the first blow puts its fire out and stuns it a
//!   moment (`func_809D01CC`); only with the fire out do blows count (health 6). A deku nut or the
//!   hookshot stuns it, blue, for 80 frames and puts its fire out too; ice freezes it; slingshot,
//!   boomerang, stick and Kokiri Sword do nothing. Its fire out and its health gone, it sinks and
//!   fades (`func_809D014C`), flat under the hammer or a ceiling coming down on it.
//! - **The hammer's shake** (`actorCtx.unk_02`, 400 round) turns it on its back
//!   (`func_809CFBA8`): blue, wobbling, its fire out, for 1000 frames, or till the next shake rights
//!   it.
//! - **Din's Fire** and Nayru's Love (reaction 6) put its fire out as a blow does, with no damage,
//!   and hold its update for the frame.
//!
//! Its two colliders: the fire (AT, while it burns) and its body (AC, OC).
//!
//! The whole overlay is ported.
//!
//! **@bug (game)**, kept: `EnBw_Init` never sets up `collider2` (`Collider_InitCylinder`), harmless
//! as its memory is zeroed; `func_809D01CC`'s `iceTimer` of 0x50 would read past `sIceOffsets`, but
//! ice (0xE) never gets there (`func_809D03CC` takes it).
//!
//! Params: `params` nothing placed (0xFFFF): init writes the slugs' order (0 to 3) over it, the
//! frame of four each looks round on.
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::bgcheck::PolyId;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{sin_s, smooth_step_to_f, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{
    ACTORCAT_ENEMY, ActorImpl, ActorProfile, actor_spawn_floor_dust_ring, actor_test_floor_in_direction, audio_play_actor_sfx2, math_cos_f, math_sin_f, player_play_sfx,
};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_EN_DODO_M_GND, NA_SE_EN_GOMA_JR_FREEZE, NA_SE_PL_BODY_HIT};
use oot_game::camera::f_atan2f;
use oot_game::collision_check::*;
use oot_game::gbi::Dl;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};
use oot_game::surface::SurfaceType;

use crate::en_eiyer::is_facing_player;
use crate::player::{Player, STATE1_13, STATE1_14, func_800355e4};

/// `ACTOR_EN_BW` (`actor_table.h`: 0x0038).
pub const ACTOR_EN_BW: i16 = 0x0038;
/// `OBJECT_BW` (`object_table.h`: 0x0025).
pub const OBJECT: &str = "object_bw";
const SKEL: &str = "gTorchSlugSkel";
/// `TORCH_SLUG_LIMB_MAX`'s 12 joints: the root's position and 11 limbs.
const LIMB_COUNT: usize = 11;
/// `TORCH_SLUG_LIMB_BODY`.
const TORCH_SLUG_LIMB_BODY: usize = 1;

/// `En_Bw_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, always updating).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_BW,
    name: "En_Bw",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The placed params: `EnBw_Init` writes `sSlugGroup` over them.
pub const UNREAD: Field = Field::whole("params (unread)", Kind::Unused, "nothing: the game's are 0xFFFF");

/// En_Bw's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNREAD],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0623).cond("C-Up while it's targeted").note("Navi: a Torch Slug: its fire out, it runs"),
    ],
};

/// `NAVI_ENEMY_TORCH_SLUG` (`actor.h`: 0x23).
pub const NAVI_ENEMY_TORCH_SLUG: u8 = 0x23;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_9, false)` (`z_en_item00.h`: the table ×
/// 16).
const DROP_TABLE_9: i16 = 9 * 16;
/// `FLOOR_TYPE_2`, `_3`, `_9` (`bgcheck.h`): lava and the void.
const DEADLY_FLOORS: [u32; 3] = [2, 3, 9];

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_STAL_JUMP` (0x386C).
pub const NA_SE_EN_STAL_JUMP: u16 = 0x386C;
/// `NA_SE_EN_BUBLEWALK_WALK` (0x3974).
pub const NA_SE_EN_BUBLEWALK_WALK: u16 = 0x3974;
/// `NA_SE_EN_BUBLEWALK_AIM` (0x3975).
pub const NA_SE_EN_BUBLEWALK_AIM: u16 = 0x3975;
/// `NA_SE_EN_BUBLEWALK_REVERSE` (0x3976).
pub const NA_SE_EN_BUBLEWALK_REVERSE: u16 = 0x3976;
/// `NA_SE_EN_BUBLEWALK_DAMAGE` (0x3977).
pub const NA_SE_EN_BUBLEWALK_DAMAGE: u16 = 0x3977;
/// `NA_SE_EN_BUBLEWALK_DEAD` (0x3978).
pub const NA_SE_EN_BUBLEWALK_DEAD: u16 = 0x3978;

/// `sCylinderInit1`: its fire, burning Link for 8; 30 by 65.
pub const CYLINDER_INIT_1: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_NONE, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_FIRE, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 30, height: 65, y_shift: 0, pos: [0, 0, 0] },
};

/// `sCylinderInit2`: its body, hit by anything but the shield and the mirror's ray; 30 by 35.
pub const CYLINDER_INIT_2: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 30, height: 35, y_shift: 0, pos: [0, 0, 0] },
};

/// `sDamageTable`: 1 a stun, 0xE ice, 6 magic it shrugs off, 0xF a blow, 0 nothing.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0x1), // Deku nut
        dmg_entry(0, 0x0), // Deku stick
        dmg_entry(0, 0x0), // Slingshot
        dmg_entry(2, 0xF), // Explosive
        dmg_entry(0, 0x0), // Boomerang
        dmg_entry(2, 0xF), // Normal arrow
        dmg_entry(2, 0xF), // Hammer swing
        dmg_entry(0, 0x1), // Hookshot
        dmg_entry(0, 0x0), // Kokiri sword
        dmg_entry(2, 0xF), // Master sword
        dmg_entry(4, 0xF), // Giant's Knife
        dmg_entry(2, 0xF), // Fire arrow
        dmg_entry(4, 0xE), // Ice arrow
        dmg_entry(2, 0xF), // Light arrow
        dmg_entry(2, 0xF), // Unk arrow 1
        dmg_entry(2, 0xF), // Unk arrow 2
        dmg_entry(2, 0xF), // Unk arrow 3
        dmg_entry(0, 0x6), // Fire magic
        dmg_entry(3, 0xE), // Ice magic
        dmg_entry(0, 0x6), // Light magic
        dmg_entry(0, 0x0), // Shield
        dmg_entry(0, 0x0), // Mirror Ray
        dmg_entry(1, 0xF), // Kokiri spin
        dmg_entry(4, 0xF), // Giant spin
        dmg_entry(2, 0xF), // Master spin
        dmg_entry(2, 0xF), // Kokiri jump
        dmg_entry(8, 0xF), // Giant jump
        dmg_entry(4, 0xF), // Master jump
        dmg_entry(0, 0x0), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(4, 0xF), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `sIceOffsets`.
const ICE_OFFSETS: [Vec3; 8] = [
    Vec3::new(20.0, 10.0, 0.0),
    Vec3::new(-20.0, 10.0, 0.0),
    Vec3::new(0.0, 10.0, -25.0),
    Vec3::new(10.0, 0.0, 15.0),
    Vec3::new(10.0, 0.0, -15.0),
    Vec3::new(0.0, 10.0, 25.0),
    Vec3::new(-10.0, 0.0, 15.0),
    Vec3::new(-10.0, 0.0, -15.0),
];

/// The slug, solid and (dying) fading.
pub const BAKE_OPA: &str = "En_Bw/slug";
pub const BAKE_XLU: &str = "En_Bw/slug_xlu";
/// Its fire: `gEffFire1DL` (`Gfx_SetupDL_25Xlu`), yellow into red.
pub const BAKE_FLAME: &str = "En_Bw/flame";
const SEG_SETUP: u8 = 0x08;
const SEG_BODY_SCROLL: u8 = 0x09;
const SEG_COLORS: u8 = 0x0C;
const SEG_FLAME_SCROLL: u8 = 0x08;

/// `gActorSetupXluDL` (`z_actor.c`): `gsDPSetRenderMode(G_RM_FOG_SHADE_A, G_RM_AA_ZB_XLU_SURF2 |
/// Z_UPD)`, `gsDPSetAlphaCompare(G_AC_THRESHOLD)`.
fn actor_setup_xlu_dl() -> Vec<(u32, u32)> {
    let mut d = Dl::default();
    d.0.push((0xE200_001C, 0xC810_49F8));
    d.othermode_l(0, 2, 1);
    d.end();
    d.0
}

/// `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, 0, 0, 0x20, 0x20, 1, 0, unk_23A, 0x20, 0x20)`.
fn body_scroll(unk_23a: u8) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, 0, 0x20, 0x20, 1, 0, unk_23a as u32, 0x20, 0x20)
}

/// `gDPSetEnvColor(color1)`; fading, `gDPSetPrimColor(0x80, 0x80, 0, 0, 0, color1.a)` before it.
fn colors(color1: [u8; 4], xlu: bool) -> Vec<(u32, u32)> {
    let mut v = Vec::new();
    if xlu {
        v.push((0xFA00_8080, color1[3] as u32));
    }
    v.extend([(0xFB00_0000, u32::from_be_bytes(color1)), (0xDF00_0000, 0)]);
    v
}

/// `gDPSetEnvColor(255, 0, 0, 0)`, `gDPSetPrimColor(0x80, 0x80, 255, 255, 0, 255)`.
fn flame_colors() -> Vec<(u32, u32)> {
    vec![(0xFB00_0000, 0xFF00_0000), (0xFA00_8080, 0xFFFF_00FF), (0xDF00_0000, 0)]
}

/// `Gfx_TwoTexScroll(.., 0, 0, 0x20, 0x40, 1, 0, (gameplayFrames * -20) % 0x200, 0x20, 0x80)`.
fn flame_scroll(gameplay_frames: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 0, 0, 0x20, 0x40, 1, 0, gameplay_frames.wrapping_mul(-20i32 as u32) % 0x200, 0x20, 0x80)
}

/// The slug both ways, and its fire.
pub fn bakes() -> Vec<MeshBake> {
    let slug = |name: &str, xlu: bool| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments: vec![
            (SEG_COLORS, BakeSegment::Dynamic(colors([255, 0, 0, 255], xlu))),
            // ACTOR_SETUP_OPA_DL: just the end.
            (SEG_SETUP, BakeSegment::Commands(if xlu { actor_setup_xlu_dl() } else { vec![(0xDF00_0000, 0)] })),
            (SEG_BODY_SCROLL, BakeSegment::Dynamic(body_scroll(0))),
        ],
        prelude: vec![SEG_COLORS],
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
    };
    vec![
        slug(BAKE_OPA, false),
        slug(BAKE_XLU, true),
        MeshBake {
            name: BAKE_FLAME.into(),
            object: "gameplay_keep".into(),
            segments: vec![(SEG_COLORS, BakeSegment::Commands(flame_colors())), (SEG_FLAME_SCROLL, BakeSegment::Dynamic(flame_scroll(0)))],
            prelude: vec![SEG_COLORS],
            body: BakeBody::DLists(vec![("gameplay_keep".into(), "gEffFire1DL".into())]),
        },
    ]
}

/// The overlay's statics: `sSlugGroup`, the next slug's `params`.
#[derive(Debug, Clone, Copy, Default)]
struct Statics {
    slug_group: i32,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_809CE884`: settling after a leap or a turn over.
    Func809CE884,
    /// `func_809CEA24`: crawling.
    Func809CEA24,
    /// `func_809CF7AC`: its eyes going up at Link.
    Func809CF7AC,
    /// `func_809CF984`: leaping at him.
    Func809CF984,
    /// `func_809CFC4C`: on its back.
    Func809CFC4C,
    /// `func_809CFF98`: turning up again.
    Func809CFF98,
    /// `func_809D014C`: dying.
    Func809D014C,
    /// `func_809D0268`: stunned by a blow.
    Func809D0268,
    /// `func_809D0424`: stunned or frozen, blue.
    Func809D0424,
}

/// The animations of `object_bw`.
pub const WAVE_ANIM: &str = "gTorchSlugEyestalkWaveAnim";
pub const RAISE_ANIM: &str = "gTorchSlugEyestalkRaiseAnim";
pub const FLAIL_ANIM: &str = "gTorchSlugEyestalkFlailAnim";

fn anim(play: &PlayState, name: &str) -> Option<Anim> {
    play.assets.clone()?.animation(OBJECT, name).map_err(|e| log::error!("En_Bw: {e:#}")).ok()
}

pub struct EnBw {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    pub action: Action,
    /// What it's doing: 0 dying, 1 stunned by a blow, 2 crawling, 3 its eyes going up, 4 leaping,
    /// 5 on its back, 6 turning up.
    pub unk_220: u8,
    /// Its mood: 0 after Link, 1 running from him with its fire out, 3 wandering, 4 on its back.
    pub unk_221: u8,
    /// The action's timer.
    pub unk_222: i16,
    /// The mood's timer.
    pub unk_224: i16,
    pub color1: [u8; 4],
    /// Sinking as it dies (not flattened already).
    pub unk_230: u8,
    pub damage_reaction: u8,
    /// Which half of its stretch it's in.
    pub unk_232: u8,
    /// There's floor 50 ahead.
    pub unk_234: i16,
    /// The way off the wall it follows, and what it turns from it (a quarter turn either way).
    pub unk_236: i16,
    pub unk_238: i16,
    /// Its body's scroll.
    pub unk_23a: u8,
    pub ice_timer: u8,
    /// Stunned blue: the colour's frames.
    pub unk_23c: u8,
    /// The stretch's phase, its step, its size, and what its mood adds to the step.
    pub unk_240: f32,
    pub unk_244: f32,
    pub unk_24c: f32,
    pub unk_250: f32,
    /// Its fire's size (0.6 full, 0 out).
    pub unk_248: f32,
    /// The wobble (stunned, on its back): its phase, step and size.
    pub unk_258: f32,
    pub unk_25c: f32,
    pub unk_260: f32,
    /// Ahead of it, near ahead, and near ahead to either side.
    pub unk_264: Vec3,
    pub unk_270: Vec3,
    pub unk_27c: Vec3,
    pub unk_288: Vec3,
    /// `collider1`: its fire.
    pub collider1: ColliderCylinder,
    /// `collider2`: its body.
    pub collider2: ColliderCylinder,
}

impl EnBw {
    /// `EnBw_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.scale = Vec3::splat(0.012999999);
        actor.navi_enemy_id = NAVI_ENEMY_TORCH_SLUG;
        actor.gravity = -2.0;
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Bw: {e:#}")).ok());
        let skel = SkelAnimeStd::init_flex(LIMB_COUNT, anim(play, WAVE_ANIM));
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 40.0);
        actor.col_chk_info.damage_table = Some(&S_DAMAGE_TABLE);
        actor.col_chk_info.health = 6;
        // (PAL 1.0 and later.)
        actor.col_chk_info.mass = MASS_HEAVY;
        actor.focus_pos = actor.world_pos;
        let unk_236 = actor.world_rot.y;
        let mut b = Box::new(EnBw {
            actor,
            skel,
            skeleton,
            action: Action::Func809CEA24,
            unk_220: 0,
            unk_221: 3,
            unk_222: 0,
            unk_224: 0,
            color1: [255, 0, 0, 255],
            unk_230: 0,
            damage_reaction: 0,
            unk_232: 0,
            unk_234: 0,
            unk_236,
            unk_238: 0,
            unk_23a: 0,
            ice_timer: 0,
            unk_23c: 0,
            unk_240: 0.0,
            unk_244: 0.0,
            unk_24c: 0.0,
            unk_250: 0.0,
            unk_248: 0.6,
            unk_258: 0.0,
            unk_25c: 0.0,
            unk_260: 0.0,
            unk_264: Vec3::ZERO,
            unk_270: Vec3::ZERO,
            unk_27c: Vec3::ZERO,
            unk_288: Vec3::ZERO,
            collider1: ColliderCylinder::new(&CYLINDER_INIT_1),
            collider2: ColliderCylinder::new(&CYLINDER_INIT_2),
        });
        b.func_809ce9a8(play);
        let group = &mut play.overlay_static::<Statics>(ACTOR_EN_BW).slug_group;
        b.actor.params = *group as i16; // schema: the slugs' order, over the placed params.
        *group = (*group + 1) & 3;
        b
    }

    /// `(u32)this->actor.params`: its frame of four.
    fn group(&self) -> u32 {
        UNREAD.get(self.actor.params) as i32 as u32
    }

    /// `Animation_MorphToLoop`.
    fn morph_to_loop(&mut self, play: &PlayState, name: &str, morph_frames: f32) {
        if let Some(a) = anim(play, name) {
            let last = a.last_frame();
            self.skel.change(a, 1.0, 0.0, last, ANIMMODE_LOOP, morph_frames);
        }
    }

    /// `Animation_MorphToPlayOnce`.
    fn morph_to_play_once(&mut self, play: &PlayState, name: &str, morph_frames: f32) {
        if let Some(a) = anim(play, name) {
            let last = a.last_frame();
            self.skel.change(a, 1.0, 0.0, last, ANIMMODE_ONCE, morph_frames);
        }
    }

    /// Its scale off 0.013: `across` on x and z and `up` on y, each times `Math_SinF(timer * 0.001)`.
    fn stretch(&mut self, timer: i16, across: f32, up: f32) {
        let s = math_sin_f(timer as f32 * 0.001);
        self.actor.scale = Vec3::new(0.013 + s * across, 0.013 + s * up, 0.013 + s * across);
    }

    /// `Actor_SpawnFloorDustRing(.., 30.0f, 11, 4.0f, 0, 0, false)`.
    fn dust_ring(&self, play: &mut PlayState) {
        actor_spawn_floor_dust_ring(play, &self.actor, self.actor.world_pos, 30.0, 11, 4.0, 0, 0, false);
    }

    fn on_ground(&self) -> bool {
        self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0
    }

    /// `func_809CE884`.
    fn func_809ce884(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0);
        self.unk_222 -= 250;
        self.stretch(self.unk_222, 0.0069999998, -0.0069999998);
        if self.unk_222 == 0 {
            self.actor.world_rot.y = self.actor.shape_rot.y;
            self.func_809ce9a8(play);
        }
    }

    /// `func_809CE9A8`: to crawling.
    fn func_809ce9a8(&mut self, play: &mut PlayState) {
        self.morph_to_loop(play, WAVE_ANIM, -2.0);
        self.unk_220 = 2;
        self.unk_222 = (play.rand.zero_one() * 200.0 + 200.0) as i32 as i16;
        self.unk_232 = 0;
        self.actor.speed_xz = 0.0;
        self.action = Action::Func809CEA24;
    }

    /// `BgCheck_AnyLineTest2(.., true, false, false, true)`.
    fn line_test(play: &PlayState, a: Vec3, b: Vec3) -> Option<PolyId> {
        play.col.any_line_test3(a, b, true, false, false, true).map(|(_, poly)| poly)
    }

    /// `RAD_TO_BINANG(Math_FAtan2F(poly->normal.x, poly->normal.z))`.
    fn poly_yaw(play: &PlayState, poly: PolyId) -> i16 {
        let n = play.col.poly_normal(poly);
        rad_to_binang_trunc(f_atan2f(n.x, n.z))
    }

    /// `unk_238`: a quarter turn one way or the other.
    fn quarter(positive: bool) -> i16 {
        if positive { 0x4000 } else { -0x4000 }
    }

    /// `Math_SmoothStepToS(&world.rot.y, target, 1, speed * 1000.0f, 0)`.
    fn turn_to(&mut self, target: i16) {
        let step = (self.actor.speed_xz * 1000.0) as i32 as i16;
        smooth_step_to_s(&mut self.actor.world_rot.y, target, 1, step, 0);
    }

    /// `func_809CEA24`: crawling.
    fn func_809cea24(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.unk_244 = self.unk_250 + 0.1;
        let before = math_cos_f(self.unk_240);
        self.unk_240 += self.unk_244;
        if self.unk_24c < 0.8 {
            self.unk_24c += 0.1;
        }
        let bunch = math_sin_f(self.unk_240) * (self.unk_24c * 0.004);
        self.actor.scale = Vec3::new(0.013 - bunch, 0.013 - bunch, 0.013 + bunch);
        let mut now = math_cos_f(self.unk_240);
        if self.unk_232 == 0 {
            if before.abs() < now.abs() {
                self.unk_232 += 1;
            }
        } else if before.abs() > now.abs() {
            audio_play_actor_sfx2(play, NA_SE_EN_BUBLEWALK_WALK);
            self.unk_232 = 0;
        }
        now *= self.unk_24c * (10.0 * self.unk_244);
        self.actor.speed_xz = now.abs();
        if self.unk_221 != 1 {
            self.color1[1] = (math_sin_f(self.unk_240).abs() * 85.0) as i32 as u8;
        }

        // What's round it: 1 ahead, 2 and 4 to either side.
        let mut sp64 = 0u32;
        let mut poly = None;
        if play.gameplay_frames % 4 == self.group() && self.actor.speed_xz != 0.0 {
            poly = Self::line_test(play, self.actor.world_pos, self.unk_264);
            sp64 = poly.is_some() as u32;
        }
        if sp64 != 0 || self.unk_222 == 0 {
            let sp62 = match poly {
                Some(p) => Self::poly_yaw(play, p),
                None => self.actor.world_rot.y.wrapping_add(i16::MIN),
            };
            if self.unk_236 != sp62 || sp64 == 0 {
                if Self::line_test(play, self.unk_270, self.unk_288).is_some() {
                    sp64 |= 2;
                }
                if Self::line_test(play, self.unk_270, self.unk_27c).is_some() {
                    sp64 |= 4;
                }
                // (0, 2 and 4 add unk_238 to unk_236 first, written over below.)
                match sp64 {
                    0 | 1 => {
                        self.unk_238 = if self.unk_221 == 3 {
                            Self::quarter(play.gameplay_frames & 2 != 0)
                        } else {
                            let q = Self::quarter(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y) >= 0);
                            if self.unk_221 == 1 { -q } else { q }
                        };
                    }
                    2 | 3 => self.unk_238 = 0x4000,
                    4 | 5 => self.unk_238 = -0x4000,
                    7 => self.unk_238 = 0,
                    _ => {}
                }
                if sp64 != 6 {
                    self.unk_236 = sp62;
                }
                self.unk_222 = (play.rand.zero_one() * 200.0 + 200.0) as i32 as i16;
            }
        } else if self.actor.speed_xz != 0.0 && self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            if self.unk_236 != self.actor.wall_yaw {
                sp64 = 1;
                self.unk_236 = self.actor.wall_yaw;
                if self.unk_221 == 3 {
                    self.unk_238 = Self::quarter(play.gameplay_frames & 0x20 != 0);
                    self.actor.bg_check_flags &= !BGCHECKFLAG_WALL;
                    self.unk_222 = (play.rand.zero_one() * 20.0 + 160.0) as i32 as i16;
                } else {
                    let q = Self::quarter(self.actor.yaw_towards_player.wrapping_sub(self.unk_236) >= 0);
                    self.unk_238 = if self.unk_221 == 1 { -q } else { q };
                }
            } else if self.unk_221 == 0
                && let Some(p) = Self::line_test(play, self.actor.world_pos, crate::en_eiyer::player_pos(play))
            {
                sp64 = 1;
                let yaw = Self::poly_yaw(play, p);
                if self.unk_236 != yaw {
                    self.unk_238 = Self::quarter(self.actor.yaw_towards_player.wrapping_sub(yaw) >= 0);
                    self.unk_236 = yaw;
                }
            }
        }
        self.unk_222 -= 1;
        if self.unk_224 != 0 {
            self.unk_224 -= 1;
        }
        // No floor that way: the other.
        if self.unk_234 == 0 && actor_test_floor_in_direction(&mut self.actor, play, 50.0, self.unk_236.wrapping_add(self.unk_238)) == 0 {
            self.unk_238 = Self::quarter(self.unk_238 != 0x4000);
        }
        let along = self.unk_236.wrapping_add(self.unk_238);
        match self.unk_221 {
            3 => {
                smooth_step_to_f(&mut self.unk_248, 0.6, 1.0, 0.05, 0.0);
                if self.unk_224 == 0 && self.actor.xz_dist_to_player < 200.0 && self.actor.y_dist_to_player.abs() < 50.0 && is_facing_player(&self.actor, 0x1C70) {
                    self.func_809cf72c(play);
                } else {
                    self.turn_to(along);
                }
            }
            0 => {
                smooth_step_to_f(&mut self.unk_248, 0.6, 1.0, 0.05, 0.0);
                if sp64 == 0 {
                    self.turn_to(self.actor.yaw_towards_player);
                    let yaw = self.actor.yaw_towards_player;
                    if self.actor.xz_dist_to_player < 90.0
                        && self.actor.y_dist_to_player < 50.0
                        && is_facing_player(&self.actor, 0x1554)
                        && actor_test_floor_in_direction(&mut self.actor, play, 71.24802, yaw) != 0
                    {
                        self.func_809cf8f0(play);
                    }
                } else {
                    self.turn_to(along);
                }
                let climbing = play.player.and_then(|h| play.actors.downcast::<Player>(h)).is_some_and(|p| p.state1 & (STATE1_13 | STATE1_14) != 0);
                if self.unk_224 == 0 || self.actor.y_dist_to_player.abs() > 60.0 || climbing {
                    self.unk_221 = 3;
                    self.unk_224 = 150;
                    self.unk_250 = 0.0;
                }
            }
            1 => {
                let facing = is_facing_player(&self.actor, 0x1C70);
                if (sp64 == 0 && self.actor.bg_check_flags & BGCHECKFLAG_WALL == 0) || facing {
                    if facing {
                        self.unk_238 = -self.unk_238;
                    }
                    self.turn_to(self.actor.yaw_towards_player.wrapping_add(i16::MIN));
                } else {
                    self.turn_to(along);
                }
                if self.unk_224 <= 200 {
                    // Flickering back to red: a faster and faster swing.
                    let t = self.unk_224 as i32;
                    let swing = |k: f32| ((sin_s((t * (0x960 - t)) as i16) * k) as i32 as i16 as i32).abs();
                    self.color1[0] = (255 - swing(55.0)) as u8;
                    self.color1[1] = (swing(115.0) + 85) as u8;
                    self.color1[2] = ((sin_s((0x960 - t) as i16) * 255.0) as i32 as i16 as i32).abs() as u8;
                    if self.unk_224 == 0 {
                        self.unk_221 = 3;
                        self.unk_250 = 0.0;
                    }
                }
            }
            _ => {}
        }
        self.actor.shape_rot.y = self.actor.world_rot.y;
    }

    /// `func_809CF72C`: it's seen Link.
    fn func_809cf72c(&mut self, play: &mut PlayState) {
        self.morph_to_play_once(play, RAISE_ANIM, -2.0);
        self.unk_220 = 3;
        self.unk_221 = 0;
        self.unk_250 = 0.6;
        self.unk_222 = 20;
        self.unk_224 = 0xBB8;
        self.actor.speed_xz = 0.0;
        audio_play_actor_sfx2(play, NA_SE_EN_BUBLEWALK_AIM);
        self.action = Action::Func809CF7AC;
    }

    /// `func_809CF7AC`.
    fn func_809cf7ac(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            if self.unk_222 > 0 {
                self.unk_222 -= 1;
            } else {
                self.unk_222 = 100;
            }
        }
        if self.unk_222 >= 20 {
            self.unk_224 -= 250;
        }
        self.stretch(self.unk_224, -0.0034999999, 0.0245);
        if self.unk_224 == 0 {
            self.func_809ce9a8(play);
            self.unk_224 = 200;
        }
    }

    /// `func_809CF8F0`: a leap at him.
    fn func_809cf8f0(&mut self, play: &mut PlayState) {
        self.morph_to_play_once(play, FLAIL_ANIM, -1.0);
        self.actor.speed_xz = 7.0;
        self.actor.shape_rot.y = self.actor.yaw_towards_player;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.unk_220 = 4;
        self.unk_222 = 1000;
        self.actor.velocity.y = 11.0;
        audio_play_actor_sfx2(play, NA_SE_EN_STAL_JUMP);
        self.actor.flags |= ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
        self.action = Action::Func809CF984;
    }

    /// `func_809CF984`.
    fn func_809cf984(&mut self, play: &mut PlayState) {
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0);
        self.unk_222 += 250;
        self.stretch(self.unk_222, -0.0034999999, 0.0245);
        if self.collider1.base.at_flags & AT_HIT != 0 {
            self.collider1.base.at_flags &= !AT_HIT;
            self.actor.speed_xz = -6.0;
            self.actor.world_rot.y = self.actor.yaw_towards_player;
            if let Some(h) = play.player
                && self.collider1.base.at == Some(h)
                && self.collider1.base.at_flags & AT_BOUNCED == 0
            {
                player_play_sfx(play, h, NA_SE_PL_BODY_HIT);
            }
        }
        self.skel.update();
        if self.on_ground() {
            if self.actor.floor_poly.is_some_and(|p| DEADLY_FLOORS.contains(&play.col.floor_type(p))) {
                self.actor.kill();
                return;
            }
            self.dust_ring(play);
            self.unk_222 = 3000;
            self.actor.flags &= !ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
            self.actor.speed_xz = 0.0;
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
            self.action = Action::Func809CE884;
        }
    }

    /// `func_809CFBA8`: over on its back.
    fn func_809cfba8(&mut self, play: &mut PlayState) {
        self.morph_to_loop(play, FLAIL_ANIM, -1.0);
        self.unk_220 = 5;
        self.unk_222 = 1000;
        self.unk_260 = 0.0;
        self.actor.speed_xz = 0.0;
        self.actor.velocity.y = 11.0;
        self.unk_25c = play.rand.zero_one() * 0.25 + 1.0;
        self.unk_224 = 0xBB8;
        audio_play_actor_sfx2(play, NA_SE_EN_BUBLEWALK_REVERSE);
        self.action = Action::Func809CFC4C;
    }

    /// `func_809CFC4C`.
    fn func_809cfc4c(&mut self, play: &mut PlayState) {
        smooth_step_to_s(&mut self.actor.shape_rot.z, 0x7FFF, 1, 0xFA0, 0);
        smooth_step_to_f(&mut self.unk_248, 0.0, 1.0, 0.05, 0.0);
        self.skel.update();
        if self.on_ground() {
            if play.gameplay_frames.is_multiple_of(0x80) {
                self.unk_25c = play.rand.zero_one() * 0.25 + 0.7;
            }
            self.unk_221 = 4;
            self.unk_258 += self.unk_25c;
            smooth_step_to_f(&mut self.unk_260, 0.075, 1.0, 0.005, 0.0);
            if self.actor.bg_check_flags & BGCHECKFLAG_GROUND_TOUCH != 0 {
                self.dust_ring(play);
                audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
            }
            if self.unk_224 != 0 {
                self.unk_224 -= 250;
                self.stretch(self.unk_224, 0.0069999998, -0.0069999998);
            }
            self.unk_222 -= 1;
            if self.unk_222 == 0 {
                self.func_809cff10(play);
            }
        } else {
            let [r, g, b, _] = &mut self.color1;
            *r = r.wrapping_sub(8).max(200);
            *g = g.wrapping_add(32).min(200);
            *b = if *b > 235 { 255 } else { b.wrapping_add(40) };
            if self.actor.shape_y_offset < 1000.0 {
                self.actor.shape_y_offset += 200.0;
            }
        }
    }

    /// `func_809CFF10`: up again.
    fn func_809cff10(&mut self, play: &mut PlayState) {
        self.morph_to_loop(play, FLAIL_ANIM, -1.0);
        self.unk_220 = 6;
        self.unk_222 = 1000;
        self.unk_221 = 3;
        self.actor.speed_xz = 0.0;
        self.actor.velocity.y = 11.0;
        audio_play_actor_sfx2(play, NA_SE_EN_BUBLEWALK_REVERSE);
        self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
        self.action = Action::Func809CFF98;
    }

    /// `func_809CFF98`.
    fn func_809cff98(&mut self, play: &mut PlayState) {
        smooth_step_to_s(&mut self.actor.shape_rot.z, 0, 1, 0xFA0, 0);
        smooth_step_to_f(&mut self.unk_248, 0.6, 1.0, 0.05, 0.0);
        self.skel.update();
        if self.on_ground() {
            self.dust_ring(play);
            self.unk_222 = 0xBB8;
            self.unk_250 = 0.0;
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
            self.action = Action::Func809CE884;
        }
        let [r, g, b, _] = &mut self.color1;
        *r = if *r < 247 { *r + 8 } else { 255 };
        *g = g.saturating_sub(32);
        *b = b.saturating_sub(40);
        if self.actor.shape_y_offset > 0.0 {
            self.actor.shape_y_offset -= 200.0;
        }
    }

    /// `func_809D00F4`: to dying.
    fn func_809d00f4(&mut self, play: &mut PlayState) {
        self.unk_220 = 0;
        self.unk_222 = 40;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.actor.speed_xz = 0.0;
        audio_play_actor_sfx2(play, NA_SE_EN_BUBLEWALK_DEAD);
        self.action = Action::Func809D014C;
    }

    /// `func_809D014C`.
    fn func_809d014c(&mut self) {
        if self.unk_230 != 0 {
            self.actor.scale += Vec3::new(0.0002, -0.0002, 0.0002);
        }
        self.color1[3] = self.color1[3].wrapping_sub(6);
        self.actor.shape_shadow_alpha = self.color1[3];
        self.unk_222 -= 1;
        if self.unk_222 <= 0 {
            self.actor.kill();
        }
    }

    /// `func_809D01CC`: a blow puts its fire out.
    fn func_809d01cc(&mut self, play: &mut PlayState) {
        self.unk_220 = 1;
        self.actor.speed_xz = 0.0;
        self.unk_25c = play.rand.zero_one() * 0.25 + 1.0;
        self.unk_260 = 0.0;
        if self.damage_reaction == 0xE {
            self.ice_timer = 0x50;
        }
        self.unk_222 = if self.actor.color_filter_params & COLORFILTER_COLORFLAG_RED != 0 { 25 } else { 80 };
        self.action = Action::Func809D0268;
    }

    /// Off again with its fire out: blue, running from Link for 600 frames.
    fn run_off(&mut self, play: &mut PlayState) {
        self.func_809ce9a8(play);
        self.color1[0] = 200;
        self.color1[1] = 200;
        self.color1[2] = 255;
        self.unk_224 = 0x258;
        self.unk_221 = 1;
        self.unk_250 = 0.7;
        self.unk_236 = self.unk_236.wrapping_add(1);
    }

    /// `func_809D0268`.
    fn func_809d0268(&mut self, play: &mut PlayState) {
        let [r, g, b, _] = &mut self.color1;
        *r = r.wrapping_sub(1).max(200);
        *g = g.wrapping_add(4).min(200);
        *b = b.wrapping_add(5).min(230);
        if self.actor.color_filter_params & COLORFILTER_COLORFLAG_RED != 0 {
            if play.gameplay_frames.is_multiple_of(0x80) {
                self.unk_25c = 0.5 + play.rand.zero_one() * 0.25;
            }
            self.unk_258 += self.unk_25c;
            smooth_step_to_f(&mut self.unk_260, 0.075, 1.0, 0.005, 0.0);
        }
        self.unk_222 -= 1;
        if self.unk_222 == 0 {
            self.run_off(play);
        }
    }

    /// `func_809D03CC`: stunned or frozen.
    fn func_809d03cc(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = 0.0;
        if self.damage_reaction == 0xE {
            self.ice_timer = 32;
        }
        self.unk_23c = self.actor.color_filter_timer;
        audio_play_actor_sfx2(play, NA_SE_EN_GOMA_JR_FREEZE);
        self.action = Action::Func809D0424;
    }

    /// `func_809D0424`: until the colour's gone.
    fn func_809d0424(&mut self, play: &mut PlayState) {
        if self.actor.color_filter_timer != 0 {
            return;
        }
        self.unk_23c = 0;
        if self.actor.col_chk_info.health != 0 {
            match self.unk_220 {
                5 => self.func_809cff10(play),
                6 => self.action = Action::Func809CFF98,
                _ => self.run_off(play),
            }
        } else {
            self.beaten(play);
        }
    }

    /// Out of health: flattened by the hammer or sinking, something dropped, dying.
    fn beaten(&mut self, play: &mut PlayState) {
        if func_800355e4(play, &self.collider2.base) {
            self.flatten(play);
        } else {
            self.unk_230 = 1;
        }
        crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), self.actor.world_pos, DROP_TABLE_9);
        self.func_809d00f4(play);
    }

    fn flatten(&mut self, play: &mut PlayState) {
        self.unk_230 = 0;
        self.actor.scale.y -= 0.009;
        self.dust_ring(play);
    }

    /// `func_809D0584`: crushed, hit, or shaken by the hammer.
    fn func_809d0584(&mut self, play: &mut PlayState) {
        let crushed = BGCHECKFLAG_CEILING | BGCHECKFLAG_GROUND;
        if self.actor.bg_check_flags & crushed == crushed {
            self.flatten(play);
            self.func_809d00f4(play);
            return;
        }
        if self.collider2.base.ac_flags & AC_HIT != 0 {
            self.collider2.base.ac_flags &= !AC_HIT;
            if self.actor.col_chk_info.damage_reaction == 0 || self.unk_220 == 6 {
                return;
            }
            self.damage_reaction = self.actor.col_chk_info.damage_reaction;
            let elem = self.collider2.info;
            self.actor.set_drop_flag(&elem, false);
            if self.damage_reaction == 1 || self.damage_reaction == 0xE {
                if self.unk_23c == 0 {
                    self.actor.apply_damage();
                    self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 120, COLORFILTER_BUFFLAG_OPA, 80);
                    self.func_809d03cc(play);
                    self.unk_248 = 0.0;
                }
                return;
            }
            if self.unk_248 == 0.0 {
                self.actor.apply_damage();
            }
            if matches!(self.unk_221, 1 | 4) && self.actor.col_chk_info.health == 0 {
                if self.unk_220 != 0 {
                    self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
                    self.beaten(play);
                }
            } else if self.unk_220 != 1 && self.unk_220 != 6 {
                audio_play_actor_sfx2(play, NA_SE_EN_BUBLEWALK_DAMAGE);
                self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
                if self.unk_220 != 5 {
                    self.func_809d01cc(play);
                }
                self.unk_248 = 0.0;
            }
        }
        if play.actors.unk_02 != 0 && self.actor.xz_dist_to_player <= 400.0 && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            if self.unk_220 == 5 {
                self.unk_23c = 0;
                self.func_809cff10(play);
            } else if self.unk_220 != 0 {
                self.unk_23c = 0;
                self.func_809cfba8(play);
            }
        }
    }

    /// `EnBw_Update`'s sparks (every frame its mood's bits are clear) and, its fire out, smoke.
    fn fire_effects(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        if play.gameplay_frames & self.unk_221 as u32 == 0 {
            let x = play.rand.centered_float(self.unk_248 * 24.0);
            let z = play.rand.centered_float(self.unk_248 * 24.0);
            let velocity = Vec3::new(x, self.unk_248 * 30.0, z);
            let accel = Vec3::new(x * -0.075, -3.0, z * -0.075);
            play.with_ss(|s| s.func_8002836c(pos, velocity, accel, [255, 200, 0, 255], [255, 80, 0, 255], 0x3C, 0, 0x14));
        }
        if self.unk_248 <= 0.4 {
            self.collider1.info.at_dmg_info.hit_special_effect = HIT_SPECIAL_EFFECT_NONE;
            if play.gameplay_frames & 1 == 0 && self.unk_220 < 5 && self.unk_23c == 0 {
                let x = play.rand.centered_float(4.0);
                let y = play.rand.centered_float(2.0) + 6.0;
                let z = play.rand.centered_float(4.0);
                // (Two more drawn and dropped.)
                play.rand.centered_float(4.0);
                play.rand.centered_float(4.0);
                let alpha = self.color1[3];
                let life = (20.0 - self.unk_248 * 40.0) as i32 as i16;
                let accel = Vec3::new(x * -0.1, -0.1, z * -0.1);
                play.with_ss(|s| s.func_8002836c(pos, Vec3::new(x, y, z), accel, [0, 0, 0, alpha], [0, 0, 0, alpha.saturating_sub(30)], 0xB4, 0x28, life));
            }
        } else {
            self.collider1.info.at_dmg_info.hit_special_effect = HIT_SPECIAL_EFFECT_FIRE;
        }
    }

    /// `EnBw_OverrideLimbDraw`'s wobble of the body (stunned or on its back): squashed along an axis
    /// that turns.
    fn wobble(unk_258: f32, unk_260: f32) -> Mat4 {
        let (x, y, z) = (unk_258 * 0.115, unk_258 * 0.13, unk_258 * 0.1);
        Mat4::from_rotation_x(x)
            * Mat4::from_rotation_y(y)
            * Mat4::from_rotation_z(z)
            * Mat4::from_scale(Vec3::new(1.0 - unk_260, 1.0 + unk_260, 1.0 - unk_260))
            * Mat4::from_rotation_z(-z)
            * Mat4::from_rotation_y(-y)
            * Mat4::from_rotation_x(-x)
    }
}

impl ActorImpl for EnBw {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnBw_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.func_809d0584(play);
        if self.actor.col_chk_info.damage_reaction != 6 {
            match self.action {
                Action::Func809CE884 => self.func_809ce884(play),
                Action::Func809CEA24 => self.func_809cea24(play),
                Action::Func809CF7AC => self.func_809cf7ac(play),
                Action::Func809CF984 => self.func_809cf984(play),
                Action::Func809CFC4C => self.func_809cfc4c(play),
                Action::Func809CFF98 => self.func_809cff98(play),
                Action::Func809D014C => self.func_809d014c(),
                Action::Func809D0268 => self.func_809d0268(play),
                Action::Func809D0424 => self.func_809d0424(play),
            }
            if self.unk_23c == 0 {
                self.unk_23a = self.unk_23a.wrapping_add(4) & 0x7F;
            }
            self.fire_effects(play);
            let yaw = self.actor.world_rot.y;
            self.unk_234 = actor_test_floor_in_direction(&mut self.actor, play, 50.0, yaw) as i16;
            if matches!(self.unk_220, 4 | 6 | 5 | 1) || self.unk_234 != 0 {
                // Actor_MoveXZGravity.
                self.actor.move_forward();
            }
            let flags = UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_1 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4;
            self.actor.update_bg_check_info(&play.col, 20.0, 30.0, 21.0, flags);
        }
        self.collider2.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 1, &mut self.collider2);
        if self.unk_220 != 0 && (self.actor.color_filter_timer == 0 || self.actor.color_filter_params & COLORFILTER_COLORFLAG_RED == 0) {
            play.collision_check_set_ac(&self.actor, 1, &mut self.collider2);
        }
        if self.unk_221 != 1 && self.unk_220 < 5 && self.unk_248 > 0.4 {
            self.collider1.update(&self.actor);
            play.collision_check_set_at(&self.actor, 0, &mut self.collider1);
        }
        self.actor.focus_pos = self.actor.world_pos;
        self.actor.focus_pos.y += 5.0;
    }

    /// `EnBw_Draw`'s changes to the actor: the points it'll look to next frame, and the ice's
    /// chunks, its colour held on.
    fn draw_update(&mut self, play: &mut PlayState) {
        if play.gameplay_frames.wrapping_add(1) % 4 == self.group() {
            let model = actor_draw_matrix(&RenderState::of(&self.actor));
            let scale = self.actor.scale;
            self.unk_264 = model.transform_point3(Vec3::new(0.0, 0.0, scale.z * 375000.0));
            let z = scale.z * 150000.0;
            let x = scale.x * 550000.0;
            self.unk_270 = model.transform_point3(Vec3::new(0.0, 0.0, z));
            self.unk_288 = model.transform_point3(Vec3::new(x, 0.0, z));
            self.unk_27c = model.transform_point3(Vec3::new(-x, 0.0, z));
        }
        if self.ice_timer != 0 {
            self.actor.color_filter_timer = self.actor.color_filter_timer.wrapping_add(1);
            self.ice_timer -= 1;
            if self.ice_timer & 3 == 0
                && let Some(offset) = ICE_OFFSETS.get((self.ice_timer >> 2) as usize)
            {
                let r = self.actor.shape_rot;
                let me = play.cur_actor.map(|h| oot_game::effect::SsActor { handle: h, world_pos: self.actor.world_pos, shape_rot: [r.x, r.y, r.z] });
                play.effect_ss_en_ice_spawn_flying_vec3f(me, self.actor.world_pos + *offset, [150, 150, 150, 250], [235, 245, 255], 1.3);
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.values = vec![self.unk_248, self.unk_258, self.unk_260];
        rs.switches = vec![u32::from_be_bytes(self.color1), matches!(self.unk_220, 1 | 5) as u32, self.unk_23a as u32];
        rs
    }

    /// `EnBw_Draw`: the slug in its colour, its body wobbling, and its fire facing the camera.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let ([fire, unk_258, unk_260], [color1, wobbling, scroll]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        let color1 = color1.to_be_bytes();
        let opaque = color1[3] == 0xFF;
        if let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) {
            let body = Self::wobble(*unk_258, *unk_260);
            let bones = draw_opa_pose(
                skeleton,
                &joints.rot,
                // (Its own list, so its children hang from the actor's matrix, not the body's.)
                |limb, _, _| if limb == TORCH_SLUG_LIMB_BODY && *wobbling != 0 { LimbDraw::Drawn(body) } else { LimbDraw::Default(Mat4::IDENTITY) },
                |_, _| {},
            );
            let mut sv = SegmentValues::default();
            sv.read(SEG_COLORS, &colors(color1, !opaque));
            sv.read(SEG_BODY_SCROLL, &body_scroll(*scroll as u8));
            let bake = if opaque { BAKE_OPA } else { BAKE_XLU };
            let cmd = DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: actor_draw_matrix(rs), bones, params: DrawParams { segments: Some(sv), ..Default::default() } };
            if opaque { out.opa.push(cmd) } else { out.xlu.push(cmd) }
        }
        let at = rs.pos + Vec3::Y * ((rs.scale.y - 0.013) * 1000.0);
        let m = oot_game::draw::replace_rotation(Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(fire * 0.01)), view.billboard);
        let mut sv = SegmentValues::default();
        sv.read(SEG_FLAME_SCROLL, &flame_scroll(play.gameplay_frames));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_FLAME)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            0 => Some(ColliderMut::Cylinder(&mut self.collider1)),
            1 => Some(ColliderMut::Cylinder(&mut self.collider2)),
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
