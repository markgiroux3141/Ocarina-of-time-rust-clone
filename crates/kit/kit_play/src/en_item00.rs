//! `En_Item00` (`src/code/z_en_item00.c`): the collectibles: rupees, recovery hearts, heart
//! pieces and containers, ammo, magic, keys.
//!
//! A drop (`Item_DropCollectible`, `Item_DropCollectibleRandom`, from bushes and rocks) pops
//! up, falls and bounces (`func_8001E304`, `func_8001E1C8`), then spins where it lands
//! (`func_8001DFC8`) until Link walks within 30 of it or its 220 frames run out (blinking for
//! the last 40). Touched, it's given (`Item_Give`) and bounces over Link's head for 15 frames
//! (`EnItem00_Collected`).
//!
//! The items Player holds up (sticks, nuts, seeds, magic, keys, heart pieces and containers,
//! shields and tunics) are offered to Player instead (`Actor_OfferGetItemNearby`, docs/adr/0019); Player's
//! get-item interrupt takes one by becoming its `parent`, and the item goes (`Actor_HasParent`).
//!
//! Drawn as `EnItem00_Draw` does: `gRupeeDL` with the rupee's colour on segment 8, or
//! `gItemDropDL` with the item's picture after `Gfx_SetupDL_66` (docs/adr/0012-actor-bakes.md),
//! the heart piece's and container's lists, and `GetItem_Draw` (`kit_world::draw`) for the placed
//! recovery hearts (once `OBJECT_GI_HEART` is loaded), the shields and the tunics.
//!
//! The circle shadow (6, 0.6 for the shields and tunics; alpha 180) is the shape's
//! (`ActorShape_Init`'s, drawn by `Actor_Draw`).
//!
//! Params: bits 0 to 7 the item (`Item00Type`, `ITEM00_*`; the init leaves them alone in
//! `params`); `collectibleFlag` bits 8 to 13 (`PARAMS_GET_S(params, 8, 6)`: set once collected; set
//! at init, it's gone); bit 14 unused (the data sets it with a flag byte of 0xFF; the droppers'
//! own 0x4000 never reaches it); `spawnParam8000` bit 15 (`PARAMS_GET_NOSHIFT(params, 15, 1)`: 1
//! collected at once, as it spawns; the droppers pass their 0x8000 on). `shape.rot.z`: the roll it
//! lies at (the data rolls two; a drop's spin resets it). Mostly spawned by
//! `Item_DropCollectible`, `Item_DropCollectible2` and `Item_DropCollectibleRandom` (below), with
//! the dropper's collectible flag in bits 8 to 13.
//! Flags: reads collectible flag `collectibleFlag` at init (set: gone) and sets it once collected.

use std::sync::Arc;

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s, smooth_step_to_f, smooth_step_to_s};
use glam::Vec3;
use kit_project::{Fact, Kind as KitKind, Prefab, REMEMBERED, Setting};
use kit_world::actor::*;
use kit_world::actor_ctx::{ACTORCAT_MISC, ActorHandle, ActorImpl, ActorProfile};
use kit_world::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed, Source};
use kit_world::collision_check::*;
use kit_world::get_item::{actor_has_parent, offer_get_item, offer_get_item_range};
use kit_world::item::*;
use kit_world::pack::{BakeBody, BakeSegment, MeshBake, keys};
use kit_world::audio::sfx::NA_SE_EV_BUTTERFRY_TO_FAIRY;
use kit_world::effect::dead_sound::DEADSOUND_REPEAT_MODE_OFF;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::things::{Thing, ThingKind};

pub const ACTOR_EN_ITEM00: i16 = 0x0015;
/// `ACTOR_EN_ELF` and `FAIRY_HEAL_TIMED`.
const ACTOR_EN_ELF: i16 = 0x0018;
const FAIRY_HEAL_TIMED: i16 = 0x02;

/// `En_Item00_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_ITEM00, name: "En_Item00", category: ACTORCAT_MISC, flags: 0, object: "gameplay_keep", schema: &SCHEMA };

/// `this->actor.params &= 0xFF`: the item, left alone in `params`.
pub const TYPE: Field = Field::params("params", 0, 8, Kind::Named(kit_world::actor_schema::ITEM00_NAMES), "the collectible");
/// `PARAMS_GET_S(this->actor.params, 8, 6)`: the collectible flag.
pub const COLLECTIBLE_FLAG: Field = Field::params("collectibleFlag", 8, 6, Kind::CollectibleFlag, "set once collected; set at init, it's gone");
/// Bit 14: set in the data, read by nothing here.
pub const BIT_14: Field = Field::params("params bit 14", 14, 1, Kind::Unused, "set with a flag byte of 0xFF in the data; read by nothing");
/// `PARAMS_GET_NOSHIFT(this->actor.params, 15, 1)`: collected at once.
pub const SPAWN_PARAM_8000: Field =
    Field::params("spawnParam8000", 15, 1, Kind::Named(&[(0, "lies there until Link takes it"), (1, "collected at once, as it spawns")]), "whether it's given at once");
/// `shape.rot.z`: the roll it's drawn at.
pub const ROT_Z: Field = Field::rot("shape.rot.z", Source::RotZ, 0, 16, Kind::Rotation, "the roll it lies at (a drop's spin resets it)");

/// En_Item00's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, COLLECTIBLE_FLAG, BIT_14, SPAWN_PARAM_8000, ROT_Z],
    flags: &[FlagUse::new(Flag::Collectible("collectibleFlag")).reads().sets().note("set: gone; set once collected")],
    todo: false,
    // `EnItem00_Init`'s `Object_GetSlot` + `Actor_SetObjectDependency` for the shields and tunics
    // (killed without it), and `EnItem00_Draw`'s `OBJECT_GI_HEART` for a placed recovery heart
    // (drawn with `GetItem_Draw` once it's loaded, nothing until then)
    objects: &[
        ObjectNeed::new("object_gi_shield_1").when("params", &[0x15]).note("the Deku Shield"),
        ObjectNeed::new("object_gi_shield_2").when("params", &[0x16]).note("the Hylian Shield"),
        ObjectNeed::new("object_gi_clothes").when("params", &[0x17, 0x18]).note("the Zora and Goron Tunics"),
        ObjectNeed::new("object_gi_heart").when("params", &[0x03]).note("a placed recovery heart (not spawnParam8000): invisible without it"),
    ],
    texts: &[],
};

const IS: Setting = Setting::new("is", KitKind::Drop, "what it is").needed();
const TAKEN: &str = "taken";

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab { name: "pickups/one", about: "a rupee, a heart or anything else that lies there to be picked up", settings: &[IS, REMEMBERED], facts: &[Fact::new(TAKEN, "Link has taken it")], acts: &[] },
    id: ACTOR_EN_ITEM00,
    category: ACTORCAT_MISC,
    flags: 0,
    object: "gameplay_keep",
    needs: &[OBJECT_GI_HEART],
    look: 0,
    init: EnItem00::placed,
}];

// `Item00Type` (actor.h).
pub const ITEM00_RUPEE_GREEN: i16 = 0x00;
pub const ITEM00_RUPEE_BLUE: i16 = 0x01;
pub const ITEM00_RUPEE_RED: i16 = 0x02;
pub const ITEM00_RECOVERY_HEART: i16 = 0x03;
pub const ITEM00_BOMBS_A: i16 = 0x04;
pub const ITEM00_ARROWS_SINGLE: i16 = 0x05;
pub const ITEM00_HEART_PIECE: i16 = 0x06;
pub const ITEM00_HEART_CONTAINER: i16 = 0x07;
pub const ITEM00_ARROWS_SMALL: i16 = 0x08;
pub const ITEM00_ARROWS_MEDIUM: i16 = 0x09;
pub const ITEM00_ARROWS_LARGE: i16 = 0x0A;
pub const ITEM00_BOMBS_B: i16 = 0x0B;
pub const ITEM00_NUTS: i16 = 0x0C;
pub const ITEM00_STICK: i16 = 0x0D;
pub const ITEM00_MAGIC_LARGE: i16 = 0x0E;
pub const ITEM00_MAGIC_SMALL: i16 = 0x0F;
pub const ITEM00_SEEDS: i16 = 0x10;
pub const ITEM00_SMALL_KEY: i16 = 0x11;
pub const ITEM00_FLEXIBLE: i16 = 0x12;
pub const ITEM00_RUPEE_ORANGE: i16 = 0x13;
pub const ITEM00_RUPEE_PURPLE: i16 = 0x14;
pub const ITEM00_SHIELD_DEKU: i16 = 0x15;
pub const ITEM00_SHIELD_HYLIAN: i16 = 0x16;
pub const ITEM00_TUNIC_ZORA: i16 = 0x17;
pub const ITEM00_TUNIC_GORON: i16 = 0x18;
pub const ITEM00_BOMBS_SPECIAL: i16 = 0x19;
pub const ITEM00_NONE: i16 = 0xFF;

/// The objects `GetItem_Draw` needs loaded (`object_table.h`'s `OBJECT_GI_HEART`,
/// `OBJECT_GI_SHIELD_1`, `OBJECT_GI_SHIELD_2`, `OBJECT_GI_CLOTHES`), by file.
const OBJECT_GI_HEART: &str = "object_gi_heart";
const OBJECT_GI_SHIELD_1: &str = "object_gi_shield_1";
const OBJECT_GI_SHIELD_2: &str = "object_gi_shield_2";
const OBJECT_GI_CLOTHES: &str = "object_gi_clothes";

/// `Object_GetSlot(&play->objectCtx, object)` for an object file.
fn object_bank(play: &PlayState, file: &str) -> Option<usize> {
    let id = play.assets.as_ref()?.scenes.objects.iter().position(|o| o == file)?;
    play.object_ctx.get_index(id as i16)
}

/// `sRupeeTex`.
const RUPEE_TEX: [&str; 5] = ["gRupeeGreenTex", "gRupeeBlueTex", "gRupeeRedTex", "gRupeePinkTex", "gRupeeOrangeTex"];
/// `sItemDropTex`.
const ITEM_DROP_TEX: [&str; 12] = [
    "gDropRecoveryHeartTex",
    "gDropBombTex",
    "gDropArrows1Tex",
    "gDropArrows2Tex",
    "gDropArrows3Tex",
    "gDropBombTex",
    "gDropDekuNutTex",
    "gDropDekuStickTex",
    "gDropMagicLargeTex",
    "gDropMagicSmallTex",
    "gDropDekuSeedsTex",
    "gDropKeySmallTex",
];

/// The segment the draws bind the texture to.
const SEG_TEX: u8 = 0x08;
/// `gItemDropDL` multiplies in segment 1's matrix, `play->billboardMtx`: the bake takes the
/// identity (an N64 `Mtx`), and the draw applies the billboard (`ViewInfo::billboard`).
const SEG_BILLBOARD: u8 = 0x01;

pub(crate) fn identity_mtx() -> Vec<u8> {
    let mut b = vec![0u8; 64];
    for i in [0, 5, 10, 15] {
        b[i * 2 + 1] = 1;
    }
    b
}
/// The segment holding `sSetupDL[SETUPDL_66]`.
const SEG_SETUP: u8 = 0x0D;

pub(crate) fn rupee_bake(i: usize) -> String {
    format!("En_Item00/rupee{i}")
}
fn drop_bake(i: usize) -> String {
    format!("En_Item00/drop{i}")
}

/// `EnItem00_DrawRupee`'s and `EnItem00_DrawCollectible`'s meshes.
pub fn bakes() -> Vec<MeshBake> {
    let mut v = Vec::new();
    for (i, t) in RUPEE_TEX.iter().enumerate() {
        v.push(MeshBake {
            name: rupee_bake(i),
            object: "gameplay_keep".into(),
            segments: vec![(SEG_TEX, BakeSegment::Texture { file: "gameplay_keep".into(), symbol: (*t).into() })],
            prelude: Vec::new(),
            body: BakeBody::DLists(vec![("gameplay_keep".into(), "gRupeeDL".into())]),
        });
    }
    // SETUPDL_66: gsSPTexture(0xFFFF, 0xFFFF, 0, G_TX_RENDERTILE, G_ON),
    // gsDPSetCombineMode(G_CC_DECALRGBA, G_CC_DECALRGBA),
    // gsDPSetOtherMode(G_AD_NOTPATTERN | G_CD_MAGICSQ | G_CK_NONE | G_TC_FILT | G_TF_BILERP |
    //                  G_TT_NONE | G_TL_TILE | G_TD_CLAMP | G_TP_PERSP | G_CYC_1CYCLE | G_PM_NPRIMITIVE,
    //                  G_AC_THRESHOLD | G_ZS_PIXEL | Z_CMP | Z_UPD | CVG_DST_FULL | ZMODE_OPA |
    //                  CVG_X_ALPHA | ALPHA_CVG_SEL | G_RM_PASS | GBL_c2(G_BL_CLR_IN, G_BL_0, G_BL_CLR_IN, G_BL_1)),
    // gsSPLoadGeometryMode(G_ZBUFFER | G_SHADE | G_SHADING_SMOOTH).
    let mut setup = kit_world::gbi::Dl::default();
    setup.pipe_sync();
    setup.0.push((0xD700_0002, 0xFFFF_FFFF));
    use kit_world::gbi::{ac, cc_ab, cc_c, cc_d};
    let decal = [cc_ab::ZERO, cc_ab::ZERO, cc_c::ZERO, cc_d::TEXEL0, ac::ZERO, ac::ZERO, ac::ZERO, ac::TEXEL0];
    setup.combine_lerp(decal, decal);
    setup.0.push((0xEF08_2C10, 0x0F0A_3231));
    setup.0.push((0xD900_0000, 0x0020_0005));
    setup.end();
    for (i, t) in ITEM_DROP_TEX.iter().enumerate() {
        v.push(MeshBake {
            name: drop_bake(i),
            object: "gameplay_keep".into(),
            segments: vec![
                (SEG_TEX, BakeSegment::Texture { file: "gameplay_keep".into(), symbol: (*t).into() }),
                (SEG_SETUP, BakeSegment::Commands(setup.0.clone())),
                (SEG_BILLBOARD, BakeSegment::Bytes(identity_mtx())),
            ],
            prelude: vec![SEG_SETUP],
            body: BakeBody::DLists(vec![("gameplay_keep".into(), "gItemDropDL".into())]),
        });
    }
    v
}

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x10, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_NONE | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: eng_collision::math3d::Cylinder16 { radius: 10, height: 30, y_shift: 0, pos: [0; 3] },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_8001DFC8`: resting (spinning).
    Rest,
    /// `func_8001E1C8`: bouncing.
    Bounce,
    /// `func_8001E304`: popping up out of what dropped it.
    Pop,
    /// `EnItem00_Collected`: over Link's head.
    Collected,
}

pub struct EnItem00 {
    pub actor: Actor,
    pub action: Action,
    pub collectible_flag: i16,
    pub get_item_id: i16,
    /// `despawnTimer`: frames left (-1: placed, never despawns).
    pub despawn_timer: i16,
    pub scale: f32,
    /// `unk_154`: frames before it can be taken; `unk_156`, `unk_158`: the blink.
    pub unk_154: i16,
    pub unk_156: i16,
    pub unk_158: i16,
    pub collider: ColliderCylinder,
    /// The fact that says it was taken, for one that's there only once.
    pub taken: Option<String>,
}

impl EnItem00 {
    /// `Flags_SetCollectible`.
    fn mark_taken(&self, play: &mut PlayState) {
        play.flags.set_collectible(self.collectible_flag as i32);
        if let Some(f) = &self.taken {
            play.set_fact(f, 1);
        }
    }

    /// One that's placed: gone if it was taken.
    fn placed(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        actor.params = thing.dropped(IS.name).unwrap_or(ITEM00_RUPEE_GREEN);
        let mut a = EnItem00::init(actor, play);
        if play.thing_fact(&thing, TAKEN) {
            a.base_mut().kill();
        } else if let Some(i) = a.as_any_mut().downcast_mut::<EnItem00>() {
            i.taken = Some(thing.fact(TAKEN));
        }
        a
    }

    /// `EnItem00_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut y_offset = 980.0;
        let mut shadow_scale = 6.0;
        let spawn_param_8000 = SPAWN_PARAM_8000.get(actor.params) != 0;
        let collectible_flag = COLLECTIBLE_FLAG.get(actor.params);
        actor.params &= 0xFF;
        let mut e = EnItem00 {
            actor,
            action: Action::Rest,
            collectible_flag,
            get_item_id: GI_NONE,
            despawn_timer: 0,
            scale: 0.0,
            unk_154: 0,
            unk_156: 0,
            unk_158: 1,
            collider: ColliderCylinder::default(),
            taken: None,
        };
        if play.flags.get_collectible(collectible_flag as i32) {
            e.actor.kill();
            return Box::new(e);
        }
        // sInitChain: targetArrowOffset 2000.
        e.actor.target_arrow_offset = 2000.0;
        e.collider = ColliderCylinder::new(&CYLINDER_INIT);
        let set_scale = |e: &mut EnItem00, s: f32| {
            e.actor.scale = Vec3::splat(s);
            e.scale = s;
        };
        match TYPE.get(e.actor.params) {
            ITEM00_RUPEE_GREEN | ITEM00_RUPEE_BLUE | ITEM00_RUPEE_RED => {
                set_scale(&mut e, 0.015);
                y_offset = 750.0;
            }
            ITEM00_SMALL_KEY => {
                e.unk_158 = 0;
                set_scale(&mut e, 0.03);
                y_offset = 350.0;
            }
            ITEM00_HEART_PIECE => {
                e.unk_158 = 0;
                y_offset = 650.0;
                set_scale(&mut e, 0.02);
            }
            ITEM00_RECOVERY_HEART => {
                e.actor.home_rot.z = play.rand.centered_float(65535.0) as i32 as i16;
                y_offset = 430.0;
                set_scale(&mut e, 0.02);
            }
            ITEM00_HEART_CONTAINER => {
                y_offset = 430.0;
                e.unk_158 = 0;
                set_scale(&mut e, 0.02);
            }
            ITEM00_ARROWS_SINGLE => {
                y_offset = 400.0;
                set_scale(&mut e, 0.02);
            }
            ITEM00_ARROWS_SMALL | ITEM00_ARROWS_MEDIUM | ITEM00_ARROWS_LARGE => {
                set_scale(&mut e, 0.035);
                y_offset = 250.0;
            }
            ITEM00_BOMBS_A | ITEM00_BOMBS_B | ITEM00_NUTS | ITEM00_STICK | ITEM00_MAGIC_SMALL | ITEM00_SEEDS | ITEM00_BOMBS_SPECIAL => {
                set_scale(&mut e, 0.03);
                y_offset = 320.0;
            }
            ITEM00_MAGIC_LARGE => {
                set_scale(&mut e, (0.045 - 1e-10) as f32);
                y_offset = 320.0;
            }
            ITEM00_RUPEE_ORANGE => {
                set_scale(&mut e, (0.045 - 1e-10) as f32);
                y_offset = 750.0;
            }
            ITEM00_RUPEE_PURPLE => {
                set_scale(&mut e, 0.03);
                y_offset = 750.0;
            }
            ITEM00_FLEXIBLE => {
                y_offset = 500.0;
                set_scale(&mut e, 0.01);
            }
            ITEM00_SHIELD_DEKU | ITEM00_SHIELD_HYLIAN | ITEM00_TUNIC_ZORA | ITEM00_TUNIC_GORON => {
                // objBankIndex = Object_GetSlot(OBJECT_GI_SHIELD_1 / _2 / OBJECT_GI_CLOTHES),
                // Actor_SetObjectDependency. Without the object the index is -1 and
                // Actor_UpdateAll kills the item (here at once).
                let file = match TYPE.get(e.actor.params) {
                    ITEM00_SHIELD_DEKU => OBJECT_GI_SHIELD_1,
                    ITEM00_SHIELD_HYLIAN => OBJECT_GI_SHIELD_2,
                    _ => OBJECT_GI_CLOTHES,
                };
                match object_bank(play, file) {
                    Some(bank) => e.actor.obj_bank_index = Some(bank),
                    None => {
                        log::debug!("En_Item00: {file} isn't loaded");
                        e.actor.kill();
                    }
                }
                set_scale(&mut e, 0.5);
                y_offset = 0.0;
                shadow_scale = 0.6;
                e.actor.world_rot.x = 0x4000;
            }
            _ => {}
        }
        e.unk_156 = 0;
        e.actor.shape_init(y_offset, kit_world::shadow::ShadowDraw::Circle, shadow_scale);
        e.actor.shape_shadow_alpha = 180;
        e.actor.focus_pos = e.actor.world_pos;
        e.get_item_id = GI_NONE;
        if !spawn_param_8000 {
            e.action = Action::Rest;
            e.despawn_timer = -1;
            return Box::new(e);
        }
        e.despawn_timer = 15;
        e.unk_154 = 35;
        e.actor.speed_xz = 0.0;
        e.actor.velocity.y = 0.0;
        e.actor.gravity = 0.0;
        let mut get_item_id = GI_NONE;
        match TYPE.get(e.actor.params) {
            ITEM00_RUPEE_GREEN => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_RUPEE_GREEN);
            }
            ITEM00_RUPEE_BLUE => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_RUPEE_BLUE);
            }
            ITEM00_RUPEE_RED => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_RUPEE_RED);
            }
            ITEM00_RUPEE_PURPLE => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_RUPEE_PURPLE);
            }
            ITEM00_RUPEE_ORANGE => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_RUPEE_GOLD);
            }
            ITEM00_RECOVERY_HEART => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_RECOVERY_HEART);
            }
            ITEM00_FLEXIBLE => {
                health_change_by(&mut play.save, Some(&mut play.audio), 0x70);
            }
            ITEM00_BOMBS_A | ITEM00_BOMBS_B => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_BOMBS_5);
            }
            ITEM00_ARROWS_SINGLE => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_BOW);
            }
            ITEM00_ARROWS_SMALL => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_ARROWS_5);
            }
            ITEM00_ARROWS_MEDIUM => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_ARROWS_10);
            }
            ITEM00_ARROWS_LARGE => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_ARROWS_30);
            }
            ITEM00_SMALL_KEY => {
                item_give(&mut play.save, Some(&mut play.audio), ITEM_SMALL_KEY);
            }
            // @bug (game): the large magic jar's get-item is the small one's, and the other
            // way round.
            ITEM00_MAGIC_LARGE => get_item_id = GI_MAGIC_JAR_SMALL,
            ITEM00_MAGIC_SMALL => get_item_id = GI_MAGIC_JAR_LARGE,
            ITEM00_SEEDS => get_item_id = GI_DEKU_SEEDS_5,
            ITEM00_NUTS => get_item_id = GI_DEKU_NUTS_5,
            ITEM00_STICK => get_item_id = GI_DEKU_STICKS_1,
            _ => {}
        }
        if get_item_id != GI_NONE && !actor_has_parent(&e.actor) {
            // Actor_OfferGetItemNearby(&this->actor, play, getItemId), from inside whoever dropped it. The
            // item isn't in the actor context yet, so it can't be the offering actor here; when
            // Player dropped it (func_8083E4C4) the offer is wiped at the end of Player's update
            // anyway, so skipping it changes nothing.
            if play.cur_actor != play.player {
                log::debug!("En_Item00: an offer from a collected-at-once drop ({get_item_id:#x}) isn't made");
            }
        }
        e.action = Action::Collected;
        e.collected(play);
        Box::new(e)
    }

    /// `func_8001DFC8`: resting: rupees and hearts spin, and the despawn timer ends it.
    fn func_8001dfc8(&mut self) {
        let p = TYPE.get(self.actor.params);
        if p <= ITEM00_RUPEE_RED || (p == ITEM00_RECOVERY_HEART && self.despawn_timer < 0) || p == ITEM00_HEART_PIECE {
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(960);
        } else if p >= ITEM00_SHIELD_DEKU && p != ITEM00_BOMBS_SPECIAL {
            if self.despawn_timer == -1 {
                if smooth_step_to_s(&mut self.actor.shape_rot.x, self.actor.world_rot.x.wrapping_sub(0x4000), 2, 3000, 1500) == 0 {
                    self.despawn_timer = -2;
                }
            } else if smooth_step_to_s(&mut self.actor.shape_rot.x, self.actor.world_rot.x.wrapping_neg().wrapping_sub(0x4000), 2, 3000, 1500) == 0 {
                self.despawn_timer = -1;
            }
            smooth_step_to_s(&mut self.actor.world_rot.x, 0, 2, 2500, 500);
        }
        if p == ITEM00_HEART_PIECE {
            self.actor.shape_y_offset = sin_s(self.actor.shape_rot.y) * 150.0 + 850.0;
        }
        smooth_step_to_f(&mut self.actor.speed_xz, 0.0, 1.0, 0.5, 0.0);
        let keeps = p == ITEM00_SMALL_KEY || p == ITEM00_HEART_PIECE || p == ITEM00_HEART_CONTAINER;
        if self.unk_154 == 0 && !keeps {
            self.unk_154 = -1;
        }
        if self.despawn_timer == 0 && !keeps {
            self.actor.kill();
        }
        if self.actor.gravity != 0.0 && self.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0 {
            self.action = Action::Bounce;
        }
    }

    /// `func_8001E1C8`: bounce until the fall is slower than 2.
    fn func_8001e1c8(&mut self, play: &mut PlayState) {
        if TYPE.get(self.actor.params) <= ITEM00_RUPEE_RED {
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(960);
        }
        if play.gameplay_frames & 1 != 0 {
            let r = &mut play.rand;
            let pos = self.actor.world_pos + Vec3::new(r.centered_float(10.0), r.centered_float(10.0), r.centered_float(10.0));
            sparkle(play, pos);
        }
        if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0 {
            let original_velocity = self.actor.velocity.y;
            if original_velocity > -2.0 {
                self.action = Action::Rest;
                self.actor.velocity.y = 0.0;
            } else {
                self.actor.velocity.y = original_velocity * -0.8;
                self.actor.bg_check_flags &= !BGCHECKFLAG_GROUND;
            }
        }
    }

    /// `func_8001E304`: popping out and falling (a recovery heart floats down, swaying).
    fn func_8001e304(&mut self, play: &mut PlayState) {
        self.despawn_timer += 1;
        if TYPE.get(self.actor.params) == ITEM00_RECOVERY_HEART && self.actor.velocity.y < 0.0 {
            self.actor.speed_xz = 0.0;
            self.actor.gravity = -0.4;
            if self.actor.velocity.y < -1.5 {
                self.actor.velocity.y = -1.5;
            }
            self.actor.home_rot.z = self.actor.home_rot.z.wrapping_add(((self.actor.velocity.y + 3.0) * 1000.0) as i32 as i16);
            self.actor.world_pos.x += cos_s(self.actor.yaw_towards_player) * (-3.0 * cos_s(self.actor.home_rot.z));
            self.actor.world_pos.z += sin_s(self.actor.yaw_towards_player) * (-3.0 * cos_s(self.actor.home_rot.z));
        }
        if TYPE.get(self.actor.params) <= ITEM00_RUPEE_RED {
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(960);
        } else if TYPE.get(self.actor.params) >= ITEM00_SHIELD_DEKU && TYPE.get(self.actor.params) != ITEM00_BOMBS_SPECIAL {
            self.actor.world_rot.x = self.actor.world_rot.x.wrapping_sub(700);
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(400);
            self.actor.shape_rot.x = self.actor.world_rot.x.wrapping_sub(0x4000);
        }
        if self.actor.velocity.y <= 2.0 {
            let rot_offset = self.actor.shape_rot.z as u16 as i32 + 10000;
            if rot_offset < 65535 {
                self.actor.shape_rot.z = self.actor.shape_rot.z.wrapping_add(10000);
            } else {
                self.actor.shape_rot.z = -1;
            }
        }
        if play.gameplay_frames & 1 == 0 {
            let mut r = || (play.rand.zero_one() - 0.5) * 10.0;
            let pos = self.actor.world_pos + Vec3::new(r(), r(), r());
            sparkle(play, pos);
        }
        if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0 {
            self.action = Action::Rest;
            self.actor.shape_rot.z = 0;
            self.actor.velocity.y = 0.0;
            self.actor.speed_xz = 0.0;
        }
    }

    /// `EnItem00_Collected`: bouncing over Link's head until the timer runs out.
    fn collected(&mut self, play: &mut PlayState) {
        if self.get_item_id != GI_NONE {
            if !actor_has_parent(&self.actor) {
                let actor = self.actor.clone();
                offer_get_item_range(play, &actor, self.get_item_id, 50.0, 80.0);
                self.despawn_timer += 1;
            } else {
                self.get_item_id = GI_NONE;
            }
        }
        if self.despawn_timer == 0 {
            self.actor.kill();
            return;
        }
        let Some(p) = play.player.and_then(|h| play.actors.actor(h)) else { return };
        self.actor.world_pos = p.world_pos;
        if TYPE.get(self.actor.params) <= ITEM00_RUPEE_RED {
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(960);
        } else if TYPE.get(self.actor.params) == ITEM00_RECOVERY_HEART {
            self.actor.shape_rot.y = 0;
        }
        self.actor.world_pos.y += 40.0 + sin_s((self.despawn_timer as i32 * 15000) as i16) * (self.despawn_timer as f32 * 0.3);
        if play.save.adult {
            self.actor.world_pos.y += 20.0;
        }
    }

    /// Any DynaPoly actor moved this frame (`EnItem00_Update`'s `D_80157D94`).
    fn dyna_moved(play: &PlayState) -> bool {
        play.col.dyna.actors.iter().any(|b| b.cur.pos != b.prev.pos)
    }
}

impl ActorImpl for EnItem00 {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnItem00_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.despawn_timer > 0 {
            self.despawn_timer -= 1;
        }
        if self.despawn_timer > 0 && self.despawn_timer < 41 && self.unk_154 <= 0 {
            self.unk_156 = self.despawn_timer;
        }
        match self.action {
            Action::Rest => self.func_8001dfc8(),
            Action::Bounce => self.func_8001e1c8(play),
            Action::Pop => self.func_8001e304(play),
            Action::Collected => self.collected(play),
        }
        if self.actor.killed {
            return;
        }
        smooth_step_to_f(&mut self.actor.scale.x, self.scale, 0.1, self.scale * 0.1, 0.0);
        self.actor.scale.z = self.actor.scale.x;
        self.actor.scale.y = self.actor.scale.x;
        if self.actor.gravity != 0.0 {
            let mut sp3a = false;
            let mut moved = false;
            if self.actor.bg_check_flags & (BGCHECKFLAG_GROUND | BGCHECKFLAG_GROUND_TOUCH) != 0 {
                moved = Self::dyna_moved(play);
            } else {
                sp3a = true;
                self.actor.move_forward();
            }
            if sp3a || moved {
                self.actor.update_bg_check_info(&play.col, 10.0, 15.0, 15.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2 | UPDBGCHECKINFO_FLAG_3 | UPDBGCHECKINFO_FLAG_4);
                if self.actor.floor_height <= -10000.0 {
                    self.actor.kill();
                    return;
                }
            }
        }
        self.collider.update(&self.actor);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        let p = TYPE.get(self.actor.params);
        if matches!(p, ITEM00_SHIELD_DEKU | ITEM00_SHIELD_HYLIAN | ITEM00_TUNIC_ZORA | ITEM00_TUNIC_GORON) {
            self.actor.shape_y_offset = (cos_s(self.actor.shape_rot.x) * 37.0).abs();
        }
        if self.unk_154 > 0 {
            return;
        }
        if !(self.actor.xz_dist_to_player <= 30.0 && self.actor.y_dist_to_player >= -50.0 && self.actor.y_dist_to_player <= 50.0) && !actor_has_parent(&self.actor) {
            return;
        }
        // (No game over.)
        let (save, audio) = (&mut play.save, &mut play.audio);
        let get_item_id = match p {
            ITEM00_RUPEE_GREEN => {
                item_give(save, Some(&mut *audio), ITEM_RUPEE_GREEN);
                GI_NONE
            }
            ITEM00_RUPEE_BLUE => {
                item_give(save, Some(&mut *audio), ITEM_RUPEE_BLUE);
                GI_NONE
            }
            ITEM00_RUPEE_RED => {
                item_give(save, Some(&mut *audio), ITEM_RUPEE_RED);
                GI_NONE
            }
            ITEM00_RUPEE_PURPLE => {
                item_give(save, Some(&mut *audio), ITEM_RUPEE_PURPLE);
                GI_NONE
            }
            ITEM00_RUPEE_ORANGE => {
                item_give(save, Some(&mut *audio), ITEM_RUPEE_GOLD);
                GI_NONE
            }
            ITEM00_STICK => GI_DEKU_STICKS_1,
            ITEM00_NUTS => GI_DEKU_NUTS_5,
            ITEM00_RECOVERY_HEART => {
                item_give(save, Some(&mut *audio), ITEM_RECOVERY_HEART);
                GI_NONE
            }
            ITEM00_FLEXIBLE => {
                health_change_by(save, Some(&mut *audio), 0x70);
                GI_NONE
            }
            ITEM00_BOMBS_A | ITEM00_BOMBS_B => {
                item_give(save, Some(&mut *audio), ITEM_BOMBS_5);
                GI_NONE
            }
            ITEM00_ARROWS_SINGLE => {
                item_give(save, Some(&mut *audio), ITEM_BOW);
                GI_NONE
            }
            ITEM00_ARROWS_SMALL => {
                item_give(save, Some(&mut *audio), ITEM_ARROWS_5);
                GI_NONE
            }
            ITEM00_ARROWS_MEDIUM => {
                item_give(save, Some(&mut *audio), ITEM_ARROWS_10);
                GI_NONE
            }
            ITEM00_ARROWS_LARGE => {
                item_give(save, Some(&mut *audio), ITEM_ARROWS_30);
                GI_NONE
            }
            ITEM00_SEEDS => GI_DEKU_SEEDS_5,
            ITEM00_SMALL_KEY => GI_SMALL_KEY,
            ITEM00_HEART_PIECE => GI_HEART_PIECE,
            ITEM00_HEART_CONTAINER => GI_HEART_CONTAINER,
            ITEM00_MAGIC_LARGE => GI_MAGIC_JAR_LARGE,
            ITEM00_MAGIC_SMALL => GI_MAGIC_JAR_SMALL,
            ITEM00_SHIELD_DEKU => GI_SHIELD_DEKU,
            ITEM00_SHIELD_HYLIAN => GI_SHIELD_HYLIAN,
            ITEM00_TUNIC_ZORA => GI_TUNIC_ZORA,
            ITEM00_TUNIC_GORON => GI_TUNIC_GORON,
            _ => GI_NONE,
        };
        if get_item_id != GI_NONE && !actor_has_parent(&self.actor) {
            let actor = self.actor.clone();
            offer_get_item(play, &actor, get_item_id);
        }
        // What Player holds up goes once Player has it (its parent).
        if matches!(p, ITEM00_HEART_PIECE | ITEM00_HEART_CONTAINER | ITEM00_SMALL_KEY | ITEM00_SHIELD_DEKU | ITEM00_SHIELD_HYLIAN | ITEM00_TUNIC_ZORA | ITEM00_TUNIC_GORON) {
            if actor_has_parent(&self.actor) {
                self.mark_taken(play);
                self.actor.kill();
            }
            return;
        }
        if !(p <= ITEM00_RUPEE_RED || p == ITEM00_RUPEE_ORANGE) && get_item_id != GI_NONE {
            if actor_has_parent(&self.actor) {
                self.mark_taken(play);
                self.actor.kill();
            }
            return;
        }
        if p <= ITEM00_RUPEE_RED || p == ITEM00_RUPEE_ORANGE {
            play.audio.play_sfx_centered(kit_world::audio::sfx::NA_SE_SY_GET_RUPY);
        } else {
            play.audio.play_sfx_centered(kit_world::audio::sfx::NA_SE_SY_GET_ITEM);
        }
        self.mark_taken(play);
        self.despawn_timer = 15;
        self.unk_154 = 35;
        self.actor.shape_rot.z = 0;
        self.actor.speed_xz = 0.0;
        self.actor.velocity.y = 0.0;
        self.actor.gravity = 0.0;
        self.actor.scale = Vec3::splat(self.scale);
        self.get_item_id = GI_NONE;
        self.action = Action::Collected;
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }

    /// `EnItem00_Draw`'s state change: a placed recovery heart waits for `OBJECT_GI_HEART`
    /// (`despawnTimer` -1), then depends on it (-2) and is drawn with `GetItem_Draw`.
    fn draw_update(&mut self, play: &mut PlayState) {
        if TYPE.get(self.actor.params) == ITEM00_RECOVERY_HEART && self.despawn_timer == -1 && self.unk_156 & self.unk_158 == 0 {
            if let Some(bank) = object_bank(play, OBJECT_GI_HEART)
                && play.object_ctx.is_loaded(bank)
            {
                self.actor.obj_bank_index = Some(bank);
                self.despawn_timer = -2;
            }
        }
    }

    /// The blink (`unk_156 & unk_158`), whether a recovery heart is a placed one (and one ready
    /// for `GetItem_Draw`), and the game frame (the get-item models' scroll).
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![(self.unk_156 & self.unk_158 != 0) as u32, (self.despawn_timer < 0) as u32, (self.despawn_timer == -2) as u32];
        rs
    }

    /// `EnItem00_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        if rs.switches.first().copied().unwrap_or(0) != 0 {
            return;
        }
        let m = actor_draw_matrix(rs);
        let p = TYPE.get(self.actor.params);
        let placed = rs.switches.get(1).copied().unwrap_or(0) != 0;
        let heart_ready = rs.switches.get(2).copied().unwrap_or(0) != 0;
        let get_item_draw = |out: &mut DrawOut, draw_id: i16, m: glam::Mat4| {
            if let Some(a) = &play.assets {
                kit_world::draw::get_item_draw(&a.items, draw_id, m, play.gameplay_frames, view, out);
            }
        };
        match p {
            ITEM00_RUPEE_GREEN | ITEM00_RUPEE_BLUE | ITEM00_RUPEE_RED | ITEM00_RUPEE_ORANGE | ITEM00_RUPEE_PURPLE => {
                // EnItem00_DrawRupee (func_8002EBCC's highlight is the mesh's texgen).
                let i = if p <= ITEM00_RUPEE_RED { p } else { p - 0x10 } as usize;
                out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&rupee_bake(i))), m));
            }
            ITEM00_HEART_PIECE => out.xlu.push(DrawCmd::new(MeshKey::named(keys::mesh("gameplay_keep", "gHeartPieceInteriorDL")), m)),
            ITEM00_HEART_CONTAINER => {
                out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh("gameplay_keep", "gHeartPieceExteriorDL")), m));
                out.xlu.push(DrawCmd::new(MeshKey::named(keys::mesh("gameplay_keep", "gHeartContainerInteriorDL")), m));
            }
            // A placed recovery heart: GetItem_Draw(GID_RECOVERY_HEART) at 16 times the scale,
            // once its object is loaded.
            ITEM00_RECOVERY_HEART if placed => {
                if heart_ready {
                    get_item_draw(out, GID_RECOVERY_HEART, m * glam::Mat4::from_scale(Vec3::splat(16.0)));
                }
            }
            ITEM00_RECOVERY_HEART
            | ITEM00_BOMBS_A
            | ITEM00_BOMBS_B
            | ITEM00_BOMBS_SPECIAL
            | ITEM00_ARROWS_SINGLE
            | ITEM00_ARROWS_SMALL
            | ITEM00_ARROWS_MEDIUM
            | ITEM00_ARROWS_LARGE
            | ITEM00_NUTS
            | ITEM00_STICK
            | ITEM00_MAGIC_LARGE
            | ITEM00_MAGIC_SMALL
            | ITEM00_SEEDS
            | ITEM00_SMALL_KEY => {
                // EnItem00_DrawCollectible.
                let mut i = p - 3;
                if p == ITEM00_BOMBS_SPECIAL {
                    i = 1;
                } else if p >= ITEM00_ARROWS_SMALL {
                    i -= 3;
                }
                out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&drop_bake(i as usize))), m * view.billboard));
            }
            ITEM00_SHIELD_DEKU => get_item_draw(out, GID_SHIELD_DEKU, m),
            ITEM00_SHIELD_HYLIAN => get_item_draw(out, GID_SHIELD_HYLIAN, m),
            ITEM00_TUNIC_ZORA => get_item_draw(out, GID_TUNIC_ZORA, m),
            ITEM00_TUNIC_GORON => get_item_draw(out, GID_TUNIC_GORON, m),
            // ITEM00_FLEXIBLE: nothing.
            _ => {}
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// `func_8001F404`: what a drop becomes for Link's age, health and items, or -1 for nothing
/// (bombs, arrows, seeds and magic need the bombs, the bow, the slingshot and the meter; a
/// recovery heart at full health is a green rupee).
pub fn func_8001f404(play: &PlayState, mut drop_id: i16) -> i16 {
    if play.save.adult {
        if drop_id == ITEM00_SEEDS {
            drop_id = ITEM00_ARROWS_SMALL;
        } else if drop_id == ITEM00_STICK {
            drop_id = ITEM00_RUPEE_GREEN;
        }
    } else if matches!(drop_id, ITEM00_ARROWS_SMALL | ITEM00_ARROWS_MEDIUM | ITEM00_ARROWS_LARGE) {
        drop_id = ITEM00_SEEDS;
    }
    let s = &play.save;
    if (matches!(drop_id, ITEM00_BOMBS_A | ITEM00_BOMBS_SPECIAL | ITEM00_BOMBS_B) && s.inv_content(ITEM_BOMB) == ITEM_NONE)
        || (matches!(drop_id, ITEM00_ARROWS_SMALL | ITEM00_ARROWS_MEDIUM | ITEM00_ARROWS_LARGE) && s.inv_content(ITEM_BOW) == ITEM_NONE)
        || (matches!(drop_id, ITEM00_MAGIC_LARGE | ITEM00_MAGIC_SMALL) && s.magic_level == 0)
        || (drop_id == ITEM00_SEEDS && s.inv_content(ITEM_SLINGSHOT) == ITEM_NONE)
    {
        return -1;
    }
    if drop_id == ITEM00_RECOVERY_HEART && play.save.health_capacity == play.save.health {
        return ITEM00_RUPEE_GREEN;
    }
    drop_id
}

/// The spawned drop's start: popping up at `vy`, 2 across, a random direction, from scale 0,
/// 220 frames; it belongs to no room (keys and hearts aside).
fn setup_pop(play: &mut PlayState, h: ActorHandle, vy: f32, yaw: i16) {
    if let Some(e) = play.actors.downcast_mut::<EnItem00>(h) {
        e.actor.velocity.y = vy;
        e.actor.speed_xz = 2.0;
        e.actor.gravity = -0.9;
        e.actor.world_rot.y = yaw;
        e.actor.scale = Vec3::ZERO;
        e.action = Action::Pop;
        e.despawn_timer = 220;
        if !matches!(TYPE.get(e.actor.params), ITEM00_SMALL_KEY | ITEM00_HEART_PIECE | ITEM00_HEART_CONTAINER) {
            e.actor.room = -1;
        }
        e.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
    }
}

/// `EffectSsKiraKira_SpawnSmall` with `sEffectVelocity`, `sEffectAccel`, `sEffectPrimColor` and
/// `sEffectEnvColor`: a sparkle off a falling item.
fn sparkle(play: &mut PlayState, pos: Vec3) {
    play.with_ss(|ss| ss.kirakira_spawn_small(pos, Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.0, 0.01, 0.0), [255, 255, 127, 0], [255, 255, 255, 0]));
}

/// A healing fairy (`En_Elf`) 40 over `pos`, with its chime (`EffectSsDeadSound_SpawnStationary`).
fn healing_fairy(play: &mut PlayState, pos: Vec3) -> Option<ActorHandle> {
    let h = play.actor_spawn(ACTOR_EN_ELF, pos + Vec3::Y * 40.0, [0; 3], FAIRY_HEAL_TIMED).ok();
    play.with_ss(|ss| ss.dead_sound_spawn_stationary(pos, NA_SE_EV_BUTTERFRY_TO_FAIRY, 1, DEADSOUND_REPEAT_MODE_OFF, 40));
    h
}

/// `Item_DropCollectible`: drop `params`'s item (`0x4000`: falling instead of popping up;
/// `0x8000`: taken at once).
pub fn item_drop_collectible(play: &mut PlayState, spawn_pos: Vec3, params: i16) -> Option<ActorHandle> {
    let param4000 = params & 0x4000 != 0;
    let param8000 = params as u16 & 0x8000 != 0;
    let param3f00 = params & 0x3F00;
    let mut params = params & 0x3FFF;
    if params & 0xFF == ITEM00_FLEXIBLE && !param4000 {
        return healing_fairy(play, spawn_pos);
    }
    if !param8000 {
        params = func_8001f404(play, params & 0xFF);
    }
    if params == -1 {
        return None;
    }
    let h = play.actor_spawn(ACTOR_EN_ITEM00, spawn_pos, [0; 3], params | if param8000 { i16::MIN } else { 0 } | param3f00).ok()?;
    if !param8000 {
        let yaw = play.rand.centered_float(65536.0) as i32 as i16;
        setup_pop(play, h, if !param4000 { 8.0 } else { -2.0 }, yaw);
    }
    Some(h)
}

/// `Item_DropCollectible2`: `params`'s item (`0x8000`: taken at once) at `spawn_pos`, not moving
/// (`0x4000`: no gravity, else -0.9), facing anywhere; `ITEM00_FLEXIBLE` without `0x4000` is a
/// healing fairy 40 up.
pub fn item_drop_collectible2(play: &mut PlayState, spawn_pos: Vec3, params: i16) -> Option<ActorHandle> {
    let param4000 = params & 0x4000;
    let param8000 = (params as u16 & 0x8000) as i16;
    let param3f00 = params & 0x3F00;
    let mut params = params & 0x3FFF;
    if params & 0x00FF == ITEM00_FLEXIBLE && param4000 == 0 {
        return healing_fairy(play, spawn_pos);
    }
    params = func_8001f404(play, params & 0x00FF);
    if params == -1 {
        return None;
    }
    let h = play.actor_spawn(ACTOR_EN_ITEM00, spawn_pos, [0; 3], params | param8000 | param3f00).ok()?;
    if param8000 == 0 {
        let yaw = play.rand.centered_float(65536.0) as i32 as i16;
        if let Some(a) = play.actors.actor_mut(h) {
            a.velocity.y = 0.0;
            a.speed_xz = 0.0;
            a.gravity = if param4000 != 0 { 0.0 } else { -0.9 };
            a.world_rot.y = yaw;
            a.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        }
    }
    Some(h)
}

/// `Item_DropCollectibleRandom`: a drop from table `params >> 4` (`sItemDropIds`, a random one
/// of its 16), as many as `sDropQuantities` says. `ITEM00_FLEXIBLE` gives what Link needs most.
/// A `from_actor` hit by an arrow or magic (its `dropFlag`) drops a fixed entry instead (the
/// light arrow's a purple rupee).
pub fn item_drop_collectible_random(play: &mut PlayState, from_actor: Option<&Actor>, spawn_pos: Vec3, params: i16) {
    let Some(assets) = play.assets.clone() else { return };
    let tables = &assets.item_drops;
    let mut drop_table_index = (play.rand.zero_one() * 16.0) as i16;
    let param8000 = params as u16 & 0x8000 != 0;
    let mut params = params & 0x7FFF;
    let id_at = |params: i16, i: i16| tables.ids.get((params + i) as usize).copied().unwrap_or(ITEM00_NONE as u8);
    let drop_flag = from_actor.map(|a| a.drop_flag).unwrap_or(0);
    if from_actor.is_some() && drop_flag != 0 {
        let fixed = [(0x01, 1, 11), (0x02, 1, 6), (0x04, 6, 9), (0x08, 3, 11), (0x10, 6, 12), (0x20, 0, 0), (0x40, 0, 1)];
        if let Some(&(_, table, index)) = fixed.iter().find(|(f, _, _)| drop_flag & f != 0) {
            params = table * 0x10;
            drop_table_index = index;
        }
    }
    let mut drop_id = if from_actor.is_some() && drop_flag & 0x20 != 0 { ITEM00_RUPEE_PURPLE } else { id_at(params, drop_table_index) as i16 };
    if drop_id == ITEM00_FLEXIBLE {
        let s = &play.save;
        if s.health <= 0x10 {
            // One heart or less: a healing fairy.
            healing_fairy(play, spawn_pos);
            return;
        } else if s.health <= 0x30 {
            params = 0xB * 0x10;
            drop_table_index = 0;
            drop_id = ITEM00_RECOVERY_HEART;
        } else if s.health <= 0x50 {
            params = 0xA * 0x10;
            drop_table_index = 0;
            drop_id = ITEM00_RECOVERY_HEART;
        } else if s.magic_level != 0 && s.magic == 0 {
            params = 0xA * 0x10;
            drop_table_index = 0;
            drop_id = ITEM00_MAGIC_LARGE;
        } else if s.magic_level != 0 && s.magic <= (s.magic_level >> 1) {
            params = 0xA * 0x10;
            drop_table_index = 0;
            drop_id = ITEM00_MAGIC_SMALL;
        } else if !s.adult && s.ammo(ITEM_SLINGSHOT) < 6 {
            params = 0xA * 0x10;
            drop_table_index = 0;
            drop_id = ITEM00_SEEDS;
        } else if s.adult && s.ammo(ITEM_BOW) < 6 {
            params = 0xA * 0x10;
            drop_table_index = 0;
            drop_id = ITEM00_ARROWS_MEDIUM;
        } else if s.ammo(ITEM_BOMB) < 6 {
            params = 0xD * 0x10;
            drop_table_index = 0;
            drop_id = ITEM00_BOMBS_A;
        } else if s.rupees < 11 {
            params = 0xA * 0x10;
            drop_table_index = 0;
            drop_id = ITEM00_RUPEE_RED;
        } else {
            return;
        }
    }
    if drop_id == ITEM00_NONE {
        return;
    }
    let mut drop_quantity = tables.quantities.get((params + drop_table_index) as usize).copied().unwrap_or(0) as i16;
    while drop_quantity > 0 {
        if !param8000 {
            // dropId is a u8: func_8001F404's -1 is ITEM00_NONE.
            drop_id = func_8001f404(play, drop_id) as u8 as i16;
            if drop_id != ITEM00_NONE
                && let Ok(h) = play.actor_spawn(ACTOR_EN_ITEM00, spawn_pos, [0; 3], drop_id)
            {
                let yaw = (play.rand.zero_one() * 40000.0) as i32 as i16;
                setup_pop(play, h, 8.0, yaw);
            }
        } else {
            item_drop_collectible(play, spawn_pos, params | i16::MIN);
        }
        drop_quantity -= 1;
    }
}
