//! `En_Zl3` (`ovl_En_Zl3/z_en_zl3.c`): Zelda, grown up, in Ganon's Tower, by params' `kind`.
//!
//! - **0, over Ganondorf's room** (`func_80B54FB4`, "inFinal"; `Boss_Ganon` spawns it, 0x2000): in the
//!   purple crystal (`Door_Warp1` `WARP_PURPLE_CRYSTAL`, her child, kept 26 below her), doing what the
//!   boss writes in `unk_3c8` (`func_80B55444`): 0 as she starts, 1 a cry, 2 gone, 3 let down, 4
//!   looking round, 5 the tower shaking (`NA_BGM_ESCAPE`), 6 turning to Link, 7 the escape begun
//!   (`func_80B59AD0`), 8 the crystal fading out over 20 frames.
//! - **1, the last fight** (`func_80B55780`, "inFinal2"; `Boss_Ganon2`): the escape's timer stopped,
//!   `unk_3c8` 0 to 14 (`func_80B564A8`): her poses behind the ring of fire, calling him (0x70D5, 0x7059),
//!   the light arrows and Ganon's end; 14 gone.
//! - **3, the escape** (`func_80B59828`): one stands at each stage of the way down, there only for the
//!   spawn Link came in by (`func_80B57890`) and with her switch unset. She leads him along `path`: on to
//!   the next point when he's within 50, or ahead of her on her way (`func_80B57564`), stopping while
//!   he's hurt or falling; talked to she hurries him on (0x71A8 inside the tower, 0x71A9 outside, 0x71AB
//!   the castle). One point from its end, with him within 50, she opens the bars (one-point 4000;
//!   `Oceff_Wipe4`, then `switchFlag` 50 frames in) and runs through them, fading out. The first
//!   (0x20) with the time up starts it all again: 180 seconds, the bars shut, hearts and magic filled.
//!   The one with switch 0x26 is caught in fire on her way (switch `unk_3C4`, the `Bg_Hidan_Curtain`)
//!   with two Stalfos on Link (`En_Test`, one-point 4010); both dead, 4011, 0x71AC and five hearts.
//!
//! The hair's seven pieces are matrices the draw makes (segment 0xC), swinging after her head by
//! `func_80B53980`, `func_80B54360` and `func_80B53B64` as she's drawn (`draw_update`). Her model, bakes and
//! that swing are shared with `En_Zl2` (`zelda2`); hers here is how it's held (`HairHeld`).
//!
//! `Boss_Ganon` and `Boss_Ganon2` write `unk_3c8` and her place, and read `unk_31c` (her right hand): `find`
//! is where they get her. She reads `Boss_Ganon2`'s `unk_324` (`boss_ganon2_unk_324`). The whole overlay is
//! ported but its rumble, prints and the rigid hair no one picks (`func_80B5944C`, `unk_308` always 0).
//!
//! Params: `kind` (0x000F: as above; any other is killed), `path` (0x00F0: the escape's), `switchFlag`
//! (0xFF00: the bars'). `unk_3C4` (`rot.z`): the Stalfos fight's fire's switch.
//! Flags: reads and sets switch `switchFlag`; kind 0 sets 0x36 (the escape's begun: `En_Eg`) and clears
//! `EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL`; kind 3 reads 0x37 (the tower's falling: `Boss_Ganon`), unsets
//! 0x20 to 0x2A starting over, and sets and unsets `unk_3C4`.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_math::{cos_s, sin_s, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, BGCHECKFLAG_GROUND, BGCHECKFLAG_WALL, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_BOSS, ACTORCAT_ENEMY, ACTORCAT_NPC, ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile, actor_find_nearby};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed, Source, TextLine};
use oot_game::audio::bgm::start_seq;
use oot_game::audio::sfx::{NA_SE_EV_ZELDA_POWER, NA_SE_OC_REVENGE, NA_SE_PL_WALK_GROUND, NA_SE_VO_Z1_CRY_0, NA_SE_VO_Z1_CRY_1, NA_SE_VO_Z1_OPENDOOR, NA_SE_VO_Z1_PAIN, SfxPos};
use oot_game::audio::{NA_BGM_ESCAPE, SEQ_PLAYER_BGM_MAIN};
use oot_game::camera::{CAM_ID_MAIN, f_atan2f};
use oot_game::collision_check::*;
use oot_game::event_chk_inf;
use oot_game::magic::MAGIC_STATE_IDLE;
use oot_game::message::TEXT_STATE_CLOSING;
use oot_game::npc::{NpcTrack, offer_talk_default, process_talk_request, track_point};
use oot_game::pack::ForeignAnim;
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::save::SUBTIMER_STATE_OFF;
use oot_game::scene_table::{SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR, SCENE_GANONS_TOWER_COLLAPSE_INTERIOR, SCENE_INSIDE_GANONS_CASTLE_COLLAPSE, is_collapse_scene};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, LimbDraw, SkelAnimeStd, draw_opa_pose};
use oot_game::surface::SurfaceType;
use oot_game::sys_matrix::MtxF;

use crate::bg_mori::{actor_base, player_pos};
use crate::bg_mori_bigst::ACTOR_EN_TEST;
use crate::bg_zg::ACTOR_BG_ZG;
use crate::boss_ganon2::{ACTOR_BOSS_GANON2, BossGanon2};
use crate::boss_goma::ACTOR_DOOR_WARP1;
use crate::door_warp1::{DoorWarp1, WARP_PURPLE_CRYSTAL};
use crate::en_eg::ACTOR_EN_EG;
use crate::en_encount2::{ACTOR_EN_ENCOUNT2, EnEncount2};
use crate::en_ge1::EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL;
use crate::en_item00::{ITEM00_RECOVERY_HEART, item_drop_collectible};
use crate::en_river_sound::{ACTOR_EN_RIVER_SOUND, RS_RUMBLING};
use crate::oceff_wipe4::ACTOR_OCEFF_WIPE4;
use crate::player::Player;
use crate::zelda2::{self, HAIR_COUNT, Hair, HairRules, OBJECT, SKEL};
pub use crate::zelda2::hair_at_rest;

/// `ACTOR_EN_ZL3` (`actor_table.h`: 0x0179).
pub const ACTOR_EN_ZL3: i16 = 0x0179;
/// Her animations' object, and its id (`OBJECT_ZL2_ANIME2`, `object_table.h`: 0x014F).
const ANIM_OBJECT: &str = "object_zl2_anime2";
const OBJECT_ZL2_ANIME2: i16 = 0x014F;

/// `En_Zl3_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_ZL3, name: "En_Zl3", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `func_80B54DD4`.
pub const KIND: Field = Field::params(
    "kind",
    0,
    4,
    Kind::Named(&[(0, "over Ganondorf's room, in the crystal (Boss_Ganon's)"), (1, "the last fight (Boss_Ganon2's)"), (3, "the escape from the falling tower")]),
    "which part she plays",
);
/// `func_80B54DC4`.
pub const PATH: Field = Field::params("path", 4, 4, Kind::PathIndex, "the way she leads Link");
/// `func_80B54DB4`.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "set as she opens the bars (Bg_Zg); by it too, which entrance she's at");
/// `unk_3C4`.
pub const FIRE_SWITCH: Field = Field::rot("unk_3C4", Source::RotZ, 0, 16, Kind::SwitchFlag, "the fire round her in the Stalfos fight (switchFlag 0x26's)");
/// The placement's yaw, which kind 3 replaces with her path's.
pub const ROT_Y: Field = Field::rot("rot.y", Source::RotY, 0, 16, Kind::Unused, "replaced by her path's direction");

/// En_Zl3's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[KIND, PATH, SWITCH_FLAG, FIRE_SWITCH, ROT_Y],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("kind 3: the bars open (set already: she isn't there)"),
        FlagUse::new(Flag::Switch("0x20")).clears().note("and to 0x2A; kind 3, switchFlag 0x20 with the time up: all the bars shut again"),
        FlagUse::new(Flag::Switch("unk_3C4")).sets().clears().note("kind 3: the Stalfos fight's fire, unset when they're dead"),
        FlagUse::new(Flag::Switch("0x36")).sets().note("kind 0: the escape has begun"),
        FlagUse::new(Flag::Switch("0x37")).reads().note("kind 3: the tower's falling (Boss_Ganon)"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL)).clears().note("kind 0: as the escape begins"),
        FlagUse::new(Flag::Other("gSaveContext.subTimerSeconds")).reads().sets().note("the escape's 180 seconds"),
    ],
    todo: false,
    objects: &[ObjectNeed::new(ANIM_OBJECT).note("her animations: she waits for it")],
    texts: &[
        TextLine::new(0x70D5).cond("kind 1, unk_3C8 4").note("behind the fire"),
        TextLine::new(0x7059).cond("kind 1, unk_3C8 7 and 10, Ganon nearly beaten"),
        TextLine::new(0x71A8).cond("kind 3, the tower's rooms"),
        TextLine::new(0x71A9).cond("kind 3, the tower's outside"),
        TextLine::new(0x71AB).cond("kind 3, elsewhere (the castle)"),
        TextLine::new(0x71AC).cond("kind 3, switchFlag 0x26").note("the Stalfos dead"),
    ],
};

/// The limbs `func_80B5458C` and `EnZl3_PostLimbDraw` test (1-based): her torso, a hand, her head.
const LIMB_TORSO: usize = 7;
const LIMB_13: usize = 13;
const LIMB_HEAD: usize = 14;
/// `sCylinderInit` (`ColliderCylinderInitType1`).
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_PLAYER, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 25, height: 80, y_shift: 0, pos: [0, 0, 0] },
};

/// The overlay's statics.
#[derive(Debug)]
struct Statics {
    /// `D_80B5A468`: turning to Link.
    d_80b5a468: bool,
    /// `D_80B5A484`: how far her eyes have opened.
    d_80b5a484: f32,
    /// `D_80B5A494`: frames to command 8 (-1: none).
    d_80b5a494: i32,
    /// `D_80B5A4BC`: crying out as Link's hurt in the Stalfos fight.
    d_80b5a4bc: bool,
}

impl Default for Statics {
    fn default() -> Self {
        Statics { d_80b5a468: false, d_80b5a484: 0.0, d_80b5a494: -1, d_80b5a4bc: false }
    }
}

fn statics(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_EN_ZL3)
}

/// The animations she plays from `object_zl2_anime2`, by offset.
const ANIMS: [&str; 34] = [
    "0001D8", "0004F4", "001110", "0014DC", "001D8C", "00210C", "002348", "002710", "002E54", "0038C0", "003D20", "003FF8", "004408", "00499C", "005248", "0054E0", "005A0C", "0061C4", "006508",
    "006AB0", "006F04", "007664", "007A78", "007C84", "008050", "0082F8", "008684", "008AD0", "0091D8", "0099A0", "009BE4", "009FBC", "00A334", "00A598",
];
/// And the last.
const ANIM_00AACC: &str = "00AACC";

fn anim_symbol(offset: &str) -> String {
    format!("gZelda2Anime2Anim_{offset}")
}

pub fn foreign_anims() -> Vec<ForeignAnim> {
    ANIMS.iter().chain([&ANIM_00AACC]).map(|a| ForeignAnim { anim_file: ANIM_OBJECT.into(), anim: anim_symbol(a), skel_file: OBJECT.into(), skel: SKEL.into() }).collect()
}

/// The first `En_Zl3` in the scene (`Boss_Ganon`'s `sZelda`, `Boss_Ganon2`'s `sZelda`, which each keep
/// the handle their spawn gives them).
pub fn find(play: &PlayState) -> Option<ActorHandle> {
    play.actors.category(ACTORCAT_NPC).iter().copied().find(|&h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_ZL3 && !a.killed))
}

pub struct EnZl3 {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    pub eye_tex_index: i16,
    pub blink_timer: i16,
    pub mouth_tex_index: i16,
    /// `sActionFuncs`' index.
    pub action: i32,
    /// `sDrawFuncs`' index: 0 nothing, 1 opaque, 2 translucent.
    pub draw_config: i32,
    pub alpha: i32,
    /// The hair's speeds, its angles (three a piece), and her head's last.
    pub unk_25c: [i16; 24],
    pub unk_28c: [i16; 24],
    pub unk_2bc: [i16; 24],
    /// A count of frames: the crystal's fading, the gate's opening.
    pub unk_2ec: f32,
    /// The last of `unk_3c8` done.
    pub unk_2f0: i32,
    /// The crystal's spawned.
    pub unk_2f8: i32,
    /// The hair has been drawn once.
    pub unk_2fc: i32,
    /// Her path in the scene's list, and its points (`unk_310`).
    pub unk_30c: Option<usize>,
    pub unk_310: i32,
    /// The path's point she's at.
    pub unk_314: i32,
    /// Limb 13's place, from the last draw: `Boss_Ganon`'s Triforce.
    pub unk_31c: Vec3,
    /// The crystal goes.
    pub unk_328: i32,
    /// Moved by the animation 0x5248: from, to.
    pub unk_32c: Vec3,
    pub unk_338: Vec3,
    /// Running to a point: the frame, how many, from, to, and what's added to her height (always 0).
    pub unk_344: u16,
    pub unk_346: u16,
    pub unk_348: Vec3,
    pub unk_354: Vec3,
    pub unk_360: f32,
    /// Opening the bars: her arms up, the switch set, her arms down.
    pub unk_36c: i32,
    pub unk_370: i32,
    pub unk_374: i32,
    pub collider: ColliderCylinder,
    /// The Stalfos fight's fire's switch.
    pub unk_3c4: i32,
    /// What the boss has her do.
    pub unk_3c8: u8,
    pub unk_3cc: f32,
    /// Her turn's speed.
    pub unk_3d0: i16,
    /// `Boss_Ganon2` (`func_80B53488`).
    pub ganon: Option<ActorHandle>,
    /// The Stalfos have come.
    pub unk_3d8: i32,
    /// The last frames of 0x91D8, 0xA598, 0xA334, 0x1D8C, 0x2348, 0x2E54, 0x1110.
    pub unk_3dc: f32,
    pub unk_3e0: f32,
    pub unk_3e4: f32,
    pub unk_3e8: f32,
    pub unk_3ec: f32,
    pub unk_3f0: f32,
    pub unk_3f4: f32,
    pub interact_info: NpcTrack,
}

/// `Sfx_PlaySfxAtPos(&this->actor.projectedPos, id)`.
fn play_sfx(play: &mut PlayState, id: u16) {
    let pos = play.cur_actor.map(SfxPos::Actor).unwrap_or(SfxPos::Default);
    play.audio.play_sfx_at_pos(pos, id);
}

/// `Actor_Spawn`.
fn spawn(play: &mut PlayState, id: i16, pos: Vec3, rot_y: i16, params: i16) {
    if let Err(e) = play.actor_spawn(id, pos, [0, rot_y, 0], params) {
        log::debug!("En_Zl3's {id:#x} ({params:#x}): {e:?}");
    }
}

/// `RAD_TO_BINANG(Math_FAtan2F(x, z))`.
fn yaw_of(x: f32, z: f32) -> i16 {
    rad_to_binang_trunc(f_atan2f(x, z))
}

/// Player's `invincibilityTimer` and `fallDistance`.
fn player_hurt(play: &PlayState) -> (i8, i16) {
    play.player.and_then(|h| play.actors.downcast::<Player>(h)).map_or((0, 0), |p| (p.invincibility_timer, p.fall_distance))
}

/// `Flags_GetSwitch(play, 0x37)` in one of the collapse's scenes: the tower's falling.
fn is_collapsing(play: &PlayState) -> bool {
    play.flags.get_switch(0x37) && is_collapse_scene(play.scene_id)
}

/// What holds the hair by what she's doing (`func_80B53980`, `func_80B53B64`, `func_80B5458C`).
struct HairHeld {
    action: i32,
    /// `skelAnime.mode == ANIMMODE_ONCE`: her pose still coming in.
    once: bool,
    cur_frame: f32,
    unk_3dc: f32,
    unk_3e0: f32,
    unk_3e4: f32,
    unk_3e8: f32,
    unk_3ec: f32,
    unk_3f0: f32,
    unk_3f4: f32,
}

impl HairRules for HairHeld {
    /// The second and third pieces turn about one axis each: the C updates no other angle of theirs.
    fn axes(&self, piece: usize) -> [bool; 3] {
        match piece {
            1 => [false, true, false],
            2 => [true, false, false],
            _ => [true; 3],
        }
    }

    fn y_swings(&self, idx: usize) -> bool {
        idx != 0 || self.action != 4
    }

    fn hold_y(&self, idx: usize, y: i32, angle: &mut i32, speed: &mut i32) {
        if idx == 0 && self.action == 3 {
            let y_temp = if self.once { ((self.cur_frame / self.unk_3dc) * -11000.0) as i32 + y } else { y - 11000 };
            if *angle >= y_temp {
                *angle = y_temp;
                if *speed > 0 {
                    *speed /= -2;
                }
            }
        }
    }

    fn z_swings_back(&self, idx: usize) -> bool {
        idx == 2 && (self.action == 5 || self.action == 24 || (matches!(self.action, 20..=22) && self.once))
    }

    /// The hair down her back (2) and at her sides (11, 17) kept off her.
    fn hold_z(&self, idx: usize, rest: i32, angle: &mut i32, speed: &mut i32) {
        let cur_frame = self.cur_frame;
        // The limit, off where it hangs, by the pose (its animation in, then its loop).
        if idx == 2 {
            let limit = match (self.action, self.once) {
                (4, true) => Some((((self.unk_3e0 - cur_frame) / self.unk_3e0) * -2000.0) as i32),
                (5, true) => Some(((cur_frame / self.unk_3e4) * -2000.0) as i32),
                (5, false) => Some(-2000),
                (20 | 21, true) if cur_frame <= 42.0 => Some(-2000),
                (20 | 21, true) => Some((((cur_frame - 42.0) * 6200.0) / (self.unk_3f4 - 42.0) + -2000.0) as i32),
                (20 | 21, false) => Some(4200),
                (22, true) => Some(((cur_frame / self.unk_3ec) * -5200.0 + 4200.0) as i32),
                (22, false) => Some(-2000),
                (23, true) => Some(((cur_frame / self.unk_3f0) * -7600.0 + -2000.0) as i32),
                (23, false) => Some(-9600),
                (24, true) => Some(((cur_frame / self.unk_3e8) * 21000.0 + -9600.0) as i32),
                (24, false) => Some(11400),
                _ => None,
            };
            if let Some(limit) = limit.map(|l| l + rest).filter(|&l| l >= *angle) {
                *angle = limit;
                if *speed < 0 {
                    *speed /= -2;
                }
            }
        } else if idx == 11 || idx == 17 {
            let limit = match (self.action, self.once) {
                (4, true) => Some(((cur_frame / self.unk_3e0) * -7000.0) as i32),
                (4, false) => Some(-7000),
                (5, true) => Some((((self.unk_3e4 - cur_frame) / self.unk_3e4) * -7000.0) as i32),
                _ => None,
            };
            if let Some(limit) = limit.map(|l| l + rest).filter(|&l| *angle >= l) {
                *angle = limit;
                if *speed > 0 {
                    *speed /= -2;
                }
            }
        }
    }
}

impl EnZl3 {
    /// `EnZl3_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, ShadowDraw::Circle, 30.0);
        actor.shape_shadow_alpha = 0;
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Zl3: {e:#}")).ok());
        let limbs = skeleton.as_ref().map_or(0, |s| s.limbs.len());
        let this = Box::new(EnZl3 {
            actor,
            skel: SkelAnimeStd::init_flex(limbs, None),
            skeleton,
            eye_tex_index: 0,
            blink_timer: 0,
            mouth_tex_index: 0,
            action: 0,
            draw_config: 0,
            alpha: 0,
            unk_25c: [0; 24],
            unk_28c: [0; 24],
            unk_2bc: [0; 24],
            unk_2ec: 0.0,
            unk_2f0: 0,
            unk_2f8: 0,
            unk_2fc: 0,
            unk_30c: None,
            unk_310: 0,
            unk_314: 0,
            unk_31c: Vec3::ZERO,
            unk_328: 0,
            unk_32c: Vec3::ZERO,
            unk_338: Vec3::ZERO,
            unk_344: 0,
            unk_346: 0,
            unk_348: Vec3::ZERO,
            unk_354: Vec3::ZERO,
            unk_360: 0.0,
            unk_36c: 0,
            unk_370: 0,
            unk_374: 0,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            unk_3c4: 0,
            unk_3c8: 0,
            unk_3cc: 0.0,
            unk_3d0: 0,
            ganon: None,
            unk_3d8: 0,
            unk_3dc: 0.0,
            unk_3e0: 0.0,
            unk_3e4: 0.0,
            unk_3e8: 0.0,
            unk_3ec: 0.0,
            unk_3f0: 0.0,
            unk_3f4: 0.0,
            interact_info: NpcTrack::default(),
        });
        match KIND.get(this.actor.params) {
            1 => play.save.sub_timer_state = SUBTIMER_STATE_OFF,
            // func_80B59A80.
            3 if this.func_80b59768(play) => play.audio.play_sfx_centered(NA_SE_OC_REVENGE),
            _ => {}
        }
        this
    }

    /// `func_80B533FC`.
    fn update_collider(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    /// `func_80B53468`.
    fn play_escape_bgm(play: &mut PlayState) {
        play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_ESCAPE));
    }

    /// `func_80B53488`, and its `unk_324` (how much of Ganon's health is left to the light arrows);
    /// `None` without him.
    fn boss_ganon2_unk_324(&mut self, play: &PlayState) -> Option<f32> {
        if self.ganon.is_none() {
            self.ganon = play.actors.category(ACTORCAT_BOSS).iter().copied().find(|&h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BOSS_GANON2));
        }
        play.actors.downcast::<BossGanon2>(self.ganon?).map(|g| g.unk_324)
    }

    /// `EnZl3_UpdateEyes`: a blink every 60 to 119 frames.
    fn update_eyes(&mut self, play: &mut PlayState) {
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
        }
        if self.blink_timer == 0 {
            self.blink_timer = play.rand.s16_offset(60, 60);
        }
        self.eye_tex_index = if self.blink_timer >= 3 { 0 } else { self.blink_timer };
    }

    /// `func_80B5357C`: a heart near her.
    fn drop_heart(&self, play: &mut PlayState) {
        let p = self.actor.world_pos;
        let x = p.x + (play.rand.zero_one() - 0.5) * 10.0;
        let z = p.z + (play.rand.zero_one() - 0.5) * 10.0;
        item_drop_collectible(play, Vec3::new(x, p.y, z), ITEM00_RECOVERY_HEART);
    }

    /// `func_80B53614`: the rumbling.
    fn spawn_rumbling(play: &mut PlayState) {
        spawn(play, ACTOR_EN_RIVER_SOUND, Vec3::new(-442.0, 4102.0, -371.0), 0, RS_RUMBLING);
    }

    /// `func_80B5366C`: the floor.
    fn check_floor(&mut self, play: &PlayState) {
        self.actor.update_bg_check_info(&play.col, 75.0, 30.0, 30.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
    }

    /// `func_80B536C4`: she looks ahead again.
    fn look_ahead(&mut self) {
        let t = &mut self.interact_info;
        for i in 0..2 {
            smooth_step_to_s(&mut t.head[i], 0, 20, 6200, 100);
            smooth_step_to_s(&mut t.torso[i], 0, 20, 6200, 100);
        }
    }

    /// `func_80B53764`: at Link (`NPC_TRACKING_HEAD_AND_TORSO`, 2).
    fn track_player(&mut self, play: &mut PlayState) {
        self.interact_info.target = player_pos(play);
        // kREG(16) - 16, kREG(17) + 0xC.
        self.interact_info.eye_height = -16.0;
        track_point(play, &mut self.actor, &mut self.interact_info, 0xC, 2);
    }

    /// `func_80B537E8`: turning to Link; what's left.
    fn turn_to_player(&mut self) -> i16 {
        let yaw = self.actor.yaw_towards_player;
        let off = yaw.wrapping_sub(self.actor.world_rot.y).wrapping_abs();
        smooth_step_to_s(&mut self.unk_3d0, off, 5, 6200, 100);
        let left = smooth_step_to_s(&mut self.actor.world_rot.y, yaw, 5, self.unk_3d0, 100);
        self.actor.shape_rot.y = self.actor.world_rot.y;
        left
    }

    /// `func_80B538B0`: so, once he's more than 30 degrees off.
    fn turn_to_player_if_off(&mut self, play: &mut PlayState) {
        if (self.actor.yaw_towards_player.wrapping_sub(self.actor.world_rot.y) as i32).abs() >= 0x1556 {
            statics(play).d_80b5a468 = true;
        }
        if statics(play).d_80b5a468 {
            if self.turn_to_player() == 0 {
                statics(play).d_80b5a468 = false;
            }
        } else {
            self.unk_3d0 = 0;
        }
    }

    /// `func_80B5458C`'s hair, from where her head, in the world, has it (`zelda2::Hair`).
    fn update_hair(&mut self, head: MtxF) {
        let held = HairHeld {
            action: self.action,
            once: self.skel.mode == ANIMMODE_ONCE,
            cur_frame: self.skel.cur_frame,
            unk_3dc: self.unk_3dc,
            unk_3e0: self.unk_3e0,
            unk_3e4: self.unk_3e4,
            unk_3e8: self.unk_3e8,
            unk_3ec: self.unk_3ec,
            unk_3f0: self.unk_3f0,
            unk_3f4: self.unk_3f4,
        };
        Hair { speed: &mut self.unk_25c, angle: &mut self.unk_28c, last: &mut self.unk_2bc, drawn: self.unk_2fc != 0 }.update(head, &held);
        self.unk_2fc = 1;
    }

    /// `SkelAnime_DrawFlex`'s limbs (`func_80B5458C`'s turns), and the matrices of limbs 13 and 14.
    fn pose(&self, skeleton: &Skeleton, joints: &[[i16; 3]]) -> (Vec<Mat4>, Mat4, Mat4) {
        let t = &self.interact_info;
        let (mut limb_13, mut head) = (Mat4::IDENTITY, Mat4::IDENTITY);
        let bones = draw_opa_pose(
            skeleton,
            joints,
            |limb, _, rot| {
                if limb == LIMB_HEAD {
                    rot[0] = rot[0].wrapping_add(t.head[1]);
                    rot[2] = rot[2].wrapping_add(t.head[0]);
                } else if limb == LIMB_TORSO {
                    rot[0] = rot[0].wrapping_add(t.torso[1]);
                    rot[1] = rot[1].wrapping_sub(t.torso[0]);
                }
                LimbDraw::Default(Mat4::IDENTITY)
            },
            |limb, m| match limb {
                LIMB_13 => limb_13 = m,
                LIMB_HEAD => head = m,
                _ => {}
            },
        );
        (bones, limb_13, head)
    }

    /// `func_80B54E14`: animation `offset` in `mode`, backwards with `reverse`.
    fn change(&mut self, play: &PlayState, offset: &str, mode: u8, morph_frames: f32, reverse: bool) {
        match play.assets.as_ref().map(|a| a.animation(ANIM_OBJECT, &anim_symbol(offset))) {
            Some(Ok(a)) => {
                let last = a.last_frame();
                let (speed, start, end) = if reverse { (-1.0, last, 0.0) } else { (1.0, 0.0, last) };
                self.skel.change(a, speed, start, end, mode, morph_frames);
            }
            Some(Err(e)) => log::error!("En_Zl3: {e:#}"),
            None => {}
        }
    }

    /// `Animation_GetLastFrame(&gZelda2Anime2Anim_<offset>)`.
    fn last_frame(play: &PlayState, offset: &str) -> f32 {
        play.assets.as_ref().and_then(|a| a.animation(ANIM_OBJECT, &anim_symbol(offset)).ok()).map_or(0.0, |a| a.last_frame())
    }

    /// A pose: `offset` once from the last, then `action`.
    fn pose_once(&mut self, play: &PlayState, offset: &str, action: i32) {
        self.change(play, offset, ANIMMODE_ONCE, -8.0, false);
        self.action = action;
    }

    /// `func_80B552A8` and the others like it: `offset` over and over once the one before has ended.
    fn then_loop(&mut self, play: &PlayState, finished: bool, offset: &str) {
        if finished {
            self.change(play, offset, ANIMMODE_LOOP, 0.0, false);
        }
    }

    /// `func_80B54EA4`.
    fn spawn_eg(&self, play: &mut PlayState) {
        spawn(play, ACTOR_EN_EG, self.actor.world_pos, 0, 0);
    }

    /// The floor, her eyes and her animation, as most do: whether the animation's over.
    fn stand(&mut self, play: &mut PlayState) -> bool {
        self.check_floor(play);
        self.update_eyes(play);
        self.skel.update()
    }

    /// She can be talked to.
    fn set_attention(&mut self, on: bool) {
        let flags = ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY;
        if on {
            self.actor.flags |= flags;
        } else {
            self.actor.flags &= !flags;
        }
    }

    /// Link before her: `ABS((s16)(yawTowardsPlayer - shape.rot.y)) <= 0x4300`.
    fn is_facing_player(&self) -> bool {
        (self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y) as i32).abs() <= 0x4300
    }

    /// She offers `text_id`.
    fn offer_talk(&mut self, play: &mut PlayState, text_id: u16) {
        self.set_attention(true);
        self.actor.text_id = text_id;
        offer_talk_default(play, &self.actor);
    }

    // Over Ganondorf's room (z_en_zl3_inFinal.c).

    /// `func_80B54F18`: the crystal round her.
    fn spawn_crystal(&mut self, play: &mut PlayState) {
        if self.unk_2f8 == 0 {
            let pos = self.actor.world_pos + Vec3::new(0.0, -26.0, 0.0);
            if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_DOOR_WARP1, pos, [0, 0x4000, 0], WARP_PURPLE_CRYSTAL) {
                log::debug!("En_Zl3's crystal: {e:?}");
            }
            self.unk_2f8 = 1;
        }
    }

    /// `func_80B54FB4`.
    fn init_in_final(&mut self, play: &mut PlayState) {
        self.change(play, "008AD0", ANIMMODE_LOOP, 0.0, false);
        self.eye_tex_index = 4;
        self.mouth_tex_index = 2;
        self.action = 1;
        self.draw_config = 1;
        self.spawn_crystal(play);
        self.take_rot_z();
    }

    /// `unk_3C4` from `rot.z`, which goes back to 0.
    fn take_rot_z(&mut self) {
        self.actor.shape_rot.z = 0;
        self.unk_3c4 = FIRE_SWITCH.get(self.actor.world_rot.z) as i32;
        self.actor.world_rot.z = 0;
    }

    /// `func_80B55054`: the crystal fading out, then gone.
    fn fade_crystal(&mut self, play: &mut PlayState) {
        if self.unk_328 == 0 {
            return;
        }
        let Some(child) = self.actor.child else { return };
        if self.unk_2ec < 19.0 {
            if let Some(warp) = play.actors.downcast_mut::<DoorWarp1>(child) {
                warp.crystal_alpha = (20.0 - self.unk_2ec) * 12.75;
            }
            self.unk_2ec += 1.0;
        } else {
            if let Some(a) = play.actors.actor_mut(child) {
                a.kill();
            }
            self.actor.child = None;
        }
    }

    /// `func_80B550F0`: the crystal kept round her.
    fn move_crystal(&mut self, play: &mut PlayState) {
        if let Some(a) = self.actor.child.and_then(|c| play.actors.actor_mut(c)) {
            a.world_pos = self.actor.world_pos + Vec3::new(0.0, -26.0, 0.0);
        }
    }

    /// `func_80B55144`: her eyes opening.
    fn open_eyes(&mut self, play: &mut PlayState) {
        let d = &mut statics(play).d_80b5a484;
        if *d < 2.0 {
            *d += 1.0;
            self.eye_tex_index = 2;
        } else if *d < 4.0 {
            *d += 1.0;
            self.eye_tex_index = 1;
        } else {
            self.update_eyes(play);
        }
    }

    /// `func_80B55444`: what `Boss_Ganon` has written in `unk_3c8`.
    fn check_in_final(&mut self, play: &mut PlayState) {
        // func_80B5396C (a u8, never negative).
        let next = self.unk_3c8 as i32;
        if next == self.unk_2f0 {
            return;
        }
        match next {
            0 => {
                // func_80B551E0.
                self.change(play, "008AD0", ANIMMODE_LOOP, 0.0, false);
                self.action = 1;
            }
            1 => {
                self.eye_tex_index = 3;
                // func_80B54EF4.
                play_sfx(play, NA_SE_VO_Z1_PAIN);
            }
            3 => {
                // func_80B55220.
                self.change(play, "0091D8", ANIMMODE_ONCE, 0.0, false);
                self.action = 2;
                self.mouth_tex_index = 0;
            }
            4 => {
                // func_80B55268.
                self.change(play, "0091D8", ANIMMODE_ONCE, 0.0, false);
                self.action = 3;
            }
            5 => {
                // func_80B552DC.
                self.pose_once(play, "00A598", 4);
                play_sfx(play, NA_SE_VO_Z1_PAIN);
                self.mouth_tex_index = 2;
                Self::play_escape_bgm(play);
            }
            6 => {
                // func_80B55368.
                self.pose_once(play, "00A334", 5);
                self.mouth_tex_index = 0;
            }
            7 => self.func_80b59ad0(play),
            2 => {
                // func_80B55408.
                if let Some(a) = self.actor.child.and_then(|c| play.actors.actor_mut(c)) {
                    a.kill();
                }
                self.actor.kill();
            }
            _ => {
                if next == 8 {
                    self.unk_328 = 1;
                }
                // (8 falls through to this in the C.)
                log::debug!("En_Zl3_inFinal_Check_DemoMode: There is no such action!!!!!!!!");
            }
        }
        self.unk_2f0 = next;
    }

    // The last fight (z_en_zl3_inFinal2.c).

    /// `func_80B55780`.
    fn init_in_final_2(&mut self, play: &PlayState) {
        self.change(play, "005A0C", ANIMMODE_LOOP, 0.0, false);
        self.action = 7;
        self.draw_config = 1;
        self.mouth_tex_index = 1;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
    }

    /// `func_80B558A8`: where animation 0x5248 takes her.
    fn set_move(&mut self) {
        let yaw = self.actor.world_rot.y;
        self.unk_32c = self.actor.world_pos;
        self.unk_338 = self.unk_32c;
        self.unk_338.z += (-1.6074 * cos_s(yaw)) - (3.1620007 * sin_s(yaw));
        self.unk_338.x += (-1.6074 * sin_s(yaw)) + (3.1620007 * cos_s(yaw));
        self.unk_338.y += -0.012199402;
    }

    /// `func_80B559C4`.
    fn follow_move(&mut self, play: &PlayState) {
        let end = Self::last_frame(play, "005248") as u16;
        let t = oot_game::env::lerp_weight_accel_decel(end, 0, self.skel.cur_frame as i32 as u16, 3, 3);
        self.actor.world_pos.x = self.unk_32c.x + t * (self.unk_338.x - self.unk_32c.x);
        self.actor.world_pos.z = self.unk_32c.z + t * (self.unk_338.z - self.unk_32c.z);
    }

    /// `func_80B55D00`.
    fn offer_behind_fire(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.action = 13;
        } else if self.is_facing_player() {
            self.offer_talk(play, 0x70D5);
        } else {
            self.set_attention(false);
        }
    }

    /// `func_80B55F6C` (then `action` 18) and `func_80B56214` (21): with Ganon nearly beaten.
    fn offer_nearly_beaten(&mut self, play: &mut PlayState, action: i32) {
        if process_talk_request(&mut self.actor) {
            self.action = action;
        } else if self.is_facing_player() {
            if self.boss_ganon2_unk_324(play).is_some_and(|v| v <= 10.0 / 81.0) {
                self.offer_talk(play, 0x7059);
            }
        } else {
            self.set_attention(false);
        }
    }

    /// `func_80B55DB0` (back to `action` 12), `func_80B56108` (16), `func_80B562F4` (20): the text's over.
    fn talk_over(&mut self, play: &PlayState, action: i32) {
        if play.message_state() == TEXT_STATE_CLOSING {
            self.set_attention(false);
            self.action = action;
        }
    }

    /// `func_80B5604C`.
    fn cry_out(&mut self, play: &mut PlayState) {
        self.pose_once(play, "007664", 17);
        // func_80B5582C, at D_80B5A488: (0, 0, 0), as gSfxDefaultPos.
        play.audio.play_sfx_random(SfxPos::Default, NA_SE_VO_Z1_CRY_0, (NA_SE_VO_Z1_CRY_1 - NA_SE_VO_Z1_CRY_0 + 1) as u8);
    }

    /// `func_80B564A8`: what `Boss_Ganon2` has written in `unk_3c8`.
    fn check_in_final_2(&mut self, play: &mut PlayState) {
        let next = self.unk_3c8 as i32;
        let d = &mut statics(play).d_80b5a494;
        if *d >= 0 {
            let now = *d == 0;
            *d -= 1;
            if now && next == 8 {
                self.cry_out(play);
            }
        }
        if next == self.unk_2f0 {
            return;
        }
        match next {
            0 => {
                // func_80B55A84.
                self.change(play, "005A0C", ANIMMODE_LOOP, 0.0, false);
                self.action = 7;
            }
            // func_80B55AC4, func_80B55B38.
            1 => self.pose_once(play, "00499C", 8),
            2 => self.pose_once(play, "006508", 9),
            3 => {
                // func_80B55BAC.
                self.pose_once(play, "005248", 10);
                self.set_move();
                play_sfx(play, NA_SE_VO_Z1_PAIN);
                self.mouth_tex_index = 2;
            }
            4 => {
                // func_80B55C70.
                self.pose_once(play, "008684", 12);
                self.set_attention(false);
            }
            // func_80B55E08, func_80B55E7C.
            5 => self.pose_once(play, "006AB0", 14),
            6 => self.pose_once(play, "007A78", 15),
            7 => {
                // func_80B55EF0.
                self.pose_once(play, "0082F8", 16);
                self.mouth_tex_index = 0;
            }
            8 => statics(play).d_80b5a494 = 10,
            9 => {
                // func_80B56160.
                self.change(play, "0001D8", ANIMMODE_LOOP, 0.0, false);
                self.action = 19;
            }
            // func_80B561A0, func_80B5634C, func_80B563C0, func_80B56434.
            10 => self.pose_once(play, "001110", 20),
            11 => self.pose_once(play, "002348", 22),
            12 => self.pose_once(play, "002E54", 23),
            13 => self.pose_once(play, "001D8C", 24),
            14 => self.actor.kill(),
            _ => log::debug!("En_Zl3_inFinal2_Check_DemoMode: There is no such action!!!!!!!!"),
        }
        self.unk_2f0 = next;
    }

    // The escape (z_en_zl3_inEscape.c).

    /// `func_80B56DC8`.
    fn play_pain(play: &mut PlayState) {
        play_sfx(play, NA_SE_VO_Z1_PAIN);
    }

    /// `func_80B56E38`: her steps.
    fn step_sfx(&self, play: &mut PlayState) {
        if (self.skel.on_frame(6.0) || self.skel.on_frame(0.0)) && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            let offset = play.audio.tables.surface_sfx_id(self.actor.floor_poly.map(|p| play.col.sfx_type(p)).unwrap_or(0));
            play_sfx(play, NA_SE_PL_WALK_GROUND.wrapping_add(offset));
        }
    }

    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `func_80B56F10`: her path (the C takes it past the list's end too).
    fn get_path_info(&mut self, play: &PlayState) {
        let i = PATH.get(self.actor.params) as usize;
        match play.setup_path_list().get(i) {
            Some(path) => {
                self.unk_30c = Some(i);
                self.unk_310 = path.count() as i32;
            }
            None => log::debug!("En_Zl3_Get_path_info No rail data!!!!!!!!!!!!!!!!!!!!"),
        }
    }

    /// `func_80B56F8C`.
    fn has_point(&self, i: i32) -> bool {
        self.unk_310 > i
    }

    /// `func_80B56FAC`.
    fn point(&self, play: &PlayState, i: i32) -> Option<Vec3> {
        if !self.has_point(i) {
            return None;
        }
        let p = play.setup_path_list().get(self.unk_30c?)?.points.get(usize::try_from(i).ok()?)?;
        Some(Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32))
    }

    /// `func_80B57034`: the way from point `a` to `b`.
    fn yaw_between(&self, play: &PlayState, a: i32, b: i32) -> i16 {
        match (self.point(play, a), self.point(play, b)) {
            (Some(a), Some(b)) if a.x != b.x || a.z != b.z => yaw_of(b.x - a.x, b.z - a.z),
            _ => 0,
        }
    }

    /// `func_80B57104`: the way to point `i`.
    fn yaw_to_point(&self, play: &PlayState, i: i32) -> i16 {
        let Some(p) = self.point(play, i) else { return 0 };
        let (x, z) = (p.x - self.actor.world_pos.x, p.z - self.actor.world_pos.z);
        if x != 0.0 || z != 0.0 { yaw_of(x, z) } else { 0 }
    }

    /// `func_80B571A8`: the way on from her point.
    fn yaw_onward(&self, play: &PlayState) -> i16 {
        if !self.has_point(self.unk_314 + 1) { self.actor.shape_rot.y } else { self.yaw_between(play, self.unk_314, self.unk_314 + 1) }
    }

    /// `func_80B571FC`, `func_80B57240` (`func_80B57D60`): turning to the point she runs to.
    fn turn_to_point(&mut self, play: &PlayState) {
        let yaw = if !self.has_point(self.unk_314) { self.actor.shape_rot.y } else { self.yaw_to_point(play, self.unk_314) };
        self.turn_to(yaw);
    }

    /// `func_80B57298`: turning onward.
    fn turn_onward(&mut self, play: &PlayState) {
        let yaw = self.yaw_onward(play);
        self.turn_to(yaw);
    }

    fn turn_to(&mut self, yaw: i16) {
        smooth_step_to_s(&mut self.actor.world_rot.y, yaw, 2, 6400, 1000);
        self.actor.shape_rot.y = self.actor.world_rot.y;
    }

    /// `func_80B572F0`: what she says to be talked to.
    fn hurry_text_id(play: &PlayState) -> u16 {
        match play.scene_id {
            SCENE_GANONS_TOWER_COLLAPSE_INTERIOR => 0x71A8,
            SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR => 0x71A9,
            _ => 0x71AB,
        }
    }

    /// `func_80B57350`.
    fn offer_hurry(&mut self, play: &mut PlayState) {
        if self.is_facing_player() {
            let id = Self::hurry_text_id(play);
            self.offer_talk(play, id);
        }
    }

    /// `func_80B573FC`: Link within `r`, across the ground.
    fn is_player_within(&self, play: &PlayState, r: f32) -> bool {
        let d = player_pos(play) - self.actor.world_pos;
        d.x * d.x + d.z * d.z < r * r
    }

    /// `func_80B57458`: Link ahead of her on her way.
    ///
    /// @bug (game): the angle isn't taken absolute, so anywhere on one whole side of her counts.
    fn is_player_ahead(&self, play: &PlayState) -> bool {
        let onward = self.yaw_onward(play);
        let d = player_pos(play) - self.actor.world_pos;
        if d.x == 0.0 && d.z == 0.0 {
            return true;
        }
        let off = onward.wrapping_sub(yaw_of(d.x, d.z));
        off < 0x1555 || (off < 0x4000 && self.is_player_within(play, 150.0))
    }

    /// `func_80B57564`.
    fn should_go_on(&self, play: &PlayState) -> bool {
        self.is_player_within(play, 50.0) || self.is_player_ahead(play)
    }

    /// `func_80B575F0`: at the Stalfos fight's place.
    fn is_at_stalfos(&self, play: &PlayState) -> bool {
        play.scene_id == SCENE_GANONS_TOWER_COLLAPSE_INTERIOR && self.switch_flag() == 0x26 && self.unk_314 == 1
    }

    /// `func_80B576C8`: and they haven't come yet.
    fn stalfos_to_come(&self, play: &PlayState) -> bool {
        self.is_at_stalfos(play) && self.unk_3d8 == 0
    }

    /// `OnePointCutscene_Init(play, csId, timer, &this->actor, CAM_ID_MAIN)`.
    fn onepoint(&self, play: &mut PlayState, cs_id: i16, timer: i16) {
        let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
        play.onepoint_cutscene_init(cs_id, timer, me, CAM_ID_MAIN);
    }

    /// `func_80B5764C`: on her way to them the camera's held.
    fn hold_camera_to_stalfos(&self, play: &mut PlayState) {
        if play.scene_id == SCENE_GANONS_TOWER_COLLAPSE_INTERIOR && self.switch_flag() == 0x26 && self.unk_314 + 1 == 1 && !play.play_in_cs_mode() {
            self.onepoint(play, 1000, 40);
        }
    }

    /// `func_80B57754`: her power.
    fn cast(&self, play: &mut PlayState) {
        if play.save.magic_state == MAGIC_STATE_IDLE {
            spawn(play, ACTOR_OCEFF_WIPE4, self.actor.world_pos, 0, 1);
            // func_80B56DA4.
            play.audio.play_sfx_centered2(NA_SE_EV_ZELDA_POWER);
        }
    }

    /// `func_80B57858` (`func_80B577BC`, at `D_80B5A498` and `D_80B5A4A4`): the two Stalfos.
    fn spawn_stalfos(play: &mut PlayState) {
        for pos in [Vec3::new(148.0, 260.0, -87.0), Vec3::new(-12.0, 260.0, -147.0)] {
            let d = player_pos(play) - pos;
            spawn(play, ACTOR_EN_TEST, pos, yaw_of(d.x, d.z), 5);
        }
    }

    /// `func_80B57890`: whether she's the one by the entrance Link came in by.
    fn is_at_spawn(&self, play: &PlayState) -> bool {
        let (flag, spawn) = (self.switch_flag(), play.cur_spawn);
        match play.scene_id {
            SCENE_GANONS_TOWER_COLLAPSE_INTERIOR => matches!((flag, spawn), (0x24, 0) | (0x25, 2) | (0x26, 4) | (0x27, 6) | (0x28, 6)),
            SCENE_GANONS_TOWER_COLLAPSE_EXTERIOR => (flag == 0x20 && spawn == 0 && is_collapsing(play)) || matches!((flag, spawn), (0x21, 2) | (0x22, 4) | (0x23, 6)),
            SCENE_INSIDE_GANONS_CASTLE_COLLAPSE => matches!((flag, spawn), (0x29, 0) | (0x2A, 0)),
            _ => false,
        }
    }

    /// `func_80B57A74`: the falling rocks stopped.
    ///
    /// @bug (game): looks for `En_Encount2` in `ACTORCAT_PROP`, but it's in `ACTORCAT_ENEMY`: never found.
    fn stop_rocks(play: &mut PlayState) {
        for h in play.actors.category(ACTORCAT_PROP).to_vec() {
            if play.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_ENCOUNT2)
                && let Some(e) = play.actors.downcast_mut::<EnEncount2>(h)
            {
                e.collapse_spawner_inactive = true;
            }
        }
    }

    /// `func_80B57AE0`: off to the next point (past the last, 200 ahead), 8 a frame.
    fn run_to_next(&mut self, play: &PlayState) {
        let yaw = self.actor.shape_rot.y;
        self.unk_344 = 0;
        self.unk_314 += 1;
        self.unk_360 = 0.0;
        self.unk_348 = self.actor.world_pos;
        self.unk_354 = self.point(play, self.unk_314).unwrap_or(self.unk_348 + Vec3::new(sin_s(yaw) * 200.0, 0.0, cos_s(yaw) * 200.0));
        let (x, z) = (self.unk_354.x - self.unk_348.x, self.unk_354.z - self.unk_348.z);
        self.unk_346 = ((x * x + z * z).sqrt() / 8.0) as i32 as u16;
    }

    /// `func_80B57C8C`: only one point's left.
    fn is_at_gate(&self) -> bool {
        !self.has_point(self.unk_314 + 2)
    }

    /// Her place `t` of the way between her points.
    fn place_between(&mut self, t: f32) {
        let (a, b) = (self.unk_348, self.unk_354);
        self.actor.world_pos = Vec3::new(a.x + t * (b.x - a.x), (a.y + t * (b.y - a.y)) + self.unk_360, a.z + t * (b.z - a.z));
    }

    /// `func_80B57CB4`.
    fn run_on(&mut self) {
        self.unk_344 = self.unk_344.wrapping_add(1);
        self.place_between(oot_game::env::lerp_weight_accel_decel(self.unk_346, 0, self.unk_344, 3, 3));
    }

    /// `func_80B57D80`: turning, head first, to her point (`NPC_TRACKING_FULL_BODY`, 4); what's left.
    fn track_point_ahead(&mut self, play: &mut PlayState) -> i16 {
        let yaw = self.yaw_to_point(play, self.unk_314);
        let dist = self.actor.xz_dist_to_player;
        let y = player_pos(play).y;
        self.interact_info.target = Vec3::new(sin_s(yaw) * dist + self.actor.world_pos.x, y, cos_s(yaw) * dist + self.actor.world_pos.z);
        self.interact_info.eye_height = -16.0;
        track_point(play, &mut self.actor, &mut self.interact_info, 0xC, 4);
        // An s16 of the ints' difference: past 180 degrees it goes negative, and she snaps round.
        let mut left = (yaw as i32 - self.actor.shape_rot.y as i32).abs() as i16;
        if left <= 0x320 {
            self.actor.shape_rot.y = yaw;
            left = 0;
        }
        self.actor.world_rot.y = self.actor.shape_rot.y;
        left
    }

    /// `func_80B57F1C`: turned, she's off.
    fn start_running(&mut self, play: &mut PlayState) {
        if self.track_point_ahead(play) == 0 {
            self.change(play, "009BE4", ANIMMODE_LOOP, -8.0, false);
            self.action = 34;
            self.unk_314 -= 1;
            self.run_to_next(play);
        }
    }

    /// `func_80B57F84`: at the bars with Link.
    fn start_opening(&mut self, play: &mut PlayState) -> bool {
        if self.is_player_within(play, 50.0) && !play.play_in_cs_mode() {
            self.change(play, "009FBC", ANIMMODE_LOOP, -8.0, false);
            self.action = 36;
            self.unk_2ec = 0.0;
            Self::stop_rocks(play);
            return true;
        }
        false
    }

    /// `func_80B58014`: standing at a point.
    fn wait_for_player(&mut self, play: &mut PlayState) {
        let (invincible, fall) = player_hurt(play);
        if process_talk_request(&mut self.actor) {
            self.change(play, "003FF8", ANIMMODE_LOOP, -11.0, false);
            self.action = 29;
            self.turn_to_player_if_off(play);
        } else if self.is_at_gate() && self.start_opening(play) {
            self.onepoint(play, 4000, -99);
            self.unk_3d0 = 0;
        } else if self.stalfos_to_come(play) && self.is_player_within(play, 150.0) && !play.play_in_cs_mode() {
            self.action = 31;
            self.unk_3cc = 0.0;
            self.turn_to_player();
            self.unk_3d8 = 1;
            self.onepoint(play, 4010, -99);
        } else if !self.is_at_gate() && !self.stalfos_to_come(play) && self.should_go_on(play) {
            self.change(play, "009BE4", ANIMMODE_LOOP, -8.0, false);
            self.hold_camera_to_stalfos(play);
            self.action = 34;
            self.unk_3d0 = 0;
            self.run_to_next(play);
        } else if invincible > 0 || fall >= 51 {
            self.change(play, "007664", ANIMMODE_LOOP, -11.0, false);
            self.action = 30;
            self.turn_to_player();
            Self::play_pain(play);
        } else {
            self.offer_hurry(play);
            self.turn_to_player_if_off(play);
        }
    }

    /// `func_80B58214`, `func_80B58268`: back to waiting.
    fn wait_again(&mut self, play: &PlayState) {
        self.change(play, "009FBC", ANIMMODE_LOOP, -11.0, false);
        self.action = 28;
        self.unk_3d0 = 0;
    }

    /// `func_80B582C8`: the fire round her at 10, a cry at 20, the Stalfos at 30, the camera back at 40.
    fn stalfos_come(&mut self, play: &mut PlayState) {
        let t = self.unk_3cc;
        self.unk_3cc += 1.0;
        if t == 10.0 {
            self.change(play, "008050", ANIMMODE_LOOP, -12.0, false);
            // func_80B57704.
            play.flags.set_switch(self.unk_3c4);
        } else if t == 20.0 {
            Self::play_pain(play);
            self.change(play, "003FF8", ANIMMODE_LOOP, -12.0, false);
        } else if t == 30.0 {
            Self::spawn_stalfos(play);
        } else if t == 40.0 {
            play.camera_set_finished_flag(play.active_cam_id);
        } else if t >= 41.0 {
            self.action = 32;
            self.unk_3cc = 0.0;
        }
    }

    /// `func_80B584B4`: until they're both dead, crying out as Link's hurt.
    fn watch_stalfos(&mut self, play: &mut PlayState) {
        let (invincible, _) = player_hurt(play);
        let over = actor_find_nearby(play, &self.actor, play.cur_actor, ACTOR_EN_TEST, ACTORCAT_ENEMY, 8000.0).is_none() && !play.play_in_cs_mode();
        let crying = statics(play).d_80b5a4bc;
        if over {
            if crying {
                self.change(play, "007664", ANIMMODE_LOOP, -12.0, false);
                statics(play).d_80b5a4bc = false;
            }
            self.action = 33;
            self.onepoint(play, 4011, -99);
        } else if !crying && invincible > 0 {
            self.change(play, "003FF8", ANIMMODE_LOOP, -12.0, false);
            statics(play).d_80b5a4bc = true;
            Self::play_pain(play);
        } else if crying && invincible <= 0 {
            self.change(play, "007664", ANIMMODE_LOOP, -12.0, false);
            statics(play).d_80b5a4bc = false;
        }
    }

    /// `func_80B58624`: the fire out at 10, 0x71AC at 20, then the hearts, and on 9 after.
    fn stalfos_beaten(&mut self, play: &mut PlayState) {
        let t = self.unk_3cc;
        if t == 10.0 {
            self.unk_3cc += 1.0;
            self.change(play, "008050", ANIMMODE_LOOP, -12.0, false);
            // func_80B5772C.
            play.flags.unset_switch(self.unk_3c4);
        } else if t == 20.0 {
            self.unk_3cc += 1.0;
            self.actor.text_id = 0x71AC;
            play.start_textbox(0x71AC, None);
            self.change(play, "003FF8", ANIMMODE_LOOP, -12.0, false);
        } else if t == 21.0 {
            if play.message_state() == TEXT_STATE_CLOSING {
                self.unk_3cc += 1.0;
                for _ in 0..5 {
                    self.drop_heart(play);
                }
            }
        } else if t >= 30.0 {
            self.action = 28;
            play.camera_set_finished_flag(play.active_cam_id);
            self.change(play, "009FBC", ANIMMODE_LOOP, -12.0, false);
            self.unk_3cc = 0.0;
        } else {
            self.unk_3cc += 1.0;
        }
    }

    /// `func_80B58A1C`: there (`func_80B58938`), or stopped by Link hurt or falling (`func_80B5899C`).
    fn end_run(&mut self, play: &mut PlayState) {
        // func_80B57C54.
        if self.unk_344 >= self.unk_346 {
            self.change(play, "009FBC", ANIMMODE_LOOP, -8.0, false);
            self.action = 28;
            self.unk_3d0 = 0;
        } else if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            let (invincible, fall) = player_hurt(play);
            if invincible > 0 || fall >= 51 {
                self.change(play, "007664", ANIMMODE_ONCE, -11.0, false);
                self.action = 35;
                Self::play_pain(play);
            }
        }
    }

    /// `func_80B58AAC`: opening the bars: her arms up at 24, the switch at 50, down at 56, off at 82.
    fn open_gate(&mut self, play: &mut PlayState) {
        self.unk_2ec += 1.0;
        let t = self.unk_2ec;
        if t >= 24.0 && self.unk_36c == 0 {
            self.cast(play);
            // func_80B5884C.
            self.pose_once(play, "0038C0", 37);
            self.unk_36c = 1;
        } else if t >= 50.0 && self.unk_370 == 0 {
            // func_80B56EB8.
            play.flags.set_switch(self.switch_flag());
            self.unk_370 = 1;
        } else if t >= 56.0 && self.unk_374 == 0 {
            // func_80B58898.
            self.change(play, "0038C0", ANIMMODE_ONCE, -8.0, true);
            self.action = 38;
            self.unk_374 = 1;
        } else if t >= 82.0 {
            // func_80B588E8.
            self.change(play, "009BE4", ANIMMODE_LOOP, -8.0, false);
            self.run_to_next(play);
            self.action = 39;
        }
    }

    /// `func_80B58C08`: through the gate, faded out over the last two frames.
    fn run_off(&mut self) {
        self.unk_344 = self.unk_344.wrapping_add(1);
        let (t, end) = (self.unk_344 as i32, self.unk_346 as i32);
        self.place_between(oot_game::env::lerp_weight_accel_decel(self.unk_346, 0, self.unk_344, 3, 0));
        // kREG(11) + 2.
        if t - (end - 2) >= 0 {
            self.alpha = (((end - t) as f32 / 2.0) * 255.0) as i32;
            self.draw_config = 2;
        }
        if end - t <= 0 {
            self.actor.kill();
        }
    }

    /// `func_80B59768`: the first of them, falling, with no time left: the escape starts over.
    fn func_80b59768(&self, play: &PlayState) -> bool {
        is_collapsing(play) && self.switch_flag() == 0x20 && play.cur_spawn == 0 && play.save.sub_timer_seconds <= 0
    }

    /// `func_80B59698`: so, or with the timer off.
    fn func_80b59698(&self, play: &PlayState) -> bool {
        is_collapsing(play) && self.switch_flag() == 0x20 && play.cur_spawn == 0 && (play.save.sub_timer_seconds <= 0 || play.save.sub_timer_state == SUBTIMER_STATE_OFF)
    }

    /// `func_80B59828`.
    fn init_in_escape(&mut self, play: &mut PlayState) {
        if self.func_80b59698(play) || (!play.flags.get_switch(self.switch_flag()) && self.is_at_spawn(play)) {
            self.change(play, "009FBC", ANIMMODE_LOOP, 0.0, false);
            self.set_attention(true);
            self.get_path_info(play);
            let yaw = self.yaw_onward(play);
            self.actor.shape_rot.y = yaw;
            self.actor.world_rot.y = yaw;
            self.take_rot_z();
            self.action = 28;
            self.draw_config = 1;
        } else {
            self.actor.kill();
        }
        if self.func_80b59698(play) {
            play.interface_set_sub_timer(180);
            Self::play_escape_bgm(play);
            play.save.health_accumulator = 320;
            play.magic_fill();
            if play.flags.get_switch(0x20) {
                play.flags.unset_switch(0x20);
                spawn(play, ACTOR_BG_ZG, Vec3::new(-144.0, 3544.0, -43.0), 0x2000, 0x2000);
            }
            for flag in 0x21..=0x2A {
                play.flags.unset_switch(flag);
            }
        }
        if self.switch_flag() == 0x20 {
            self.spawn_eg(play);
            if is_collapsing(play) {
                Self::spawn_rumbling(play);
            }
        }
    }

    /// `func_80B59AD0`: the escape begins, over Ganondorf's room.
    fn func_80b59ad0(&mut self, play: &mut PlayState) {
        play.flags.set_switch(0x36);
        play.interface_set_sub_timer(180);
        self.spawn_eg(play);
        Self::spawn_rumbling(play);
        play.save.clear_event_chk_inf(EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL);
        self.get_path_info(play);
        play.save.health_accumulator = 320;
        play.magic_fill();
        self.action = 27;
        self.draw_config = 1;
    }

    /// `func_80B59DB8`: her animations loaded, `func_80B59B6C`.
    fn wait_for_anims(&mut self, play: &mut PlayState) {
        let Some(slot) = play.object_ctx.get_index(OBJECT_ZL2_ANIME2) else {
            log::debug!("En_Zl3_main_bank Can't read animation bank!!!!!!!!!!!!");
            return;
        };
        if !play.object_ctx.is_loaded(slot) {
            return;
        }
        self.unk_3dc = Self::last_frame(play, "0091D8");
        self.unk_3e0 = Self::last_frame(play, "00A598");
        self.unk_3e4 = Self::last_frame(play, "00A334");
        self.unk_3f4 = Self::last_frame(play, "001110");
        self.unk_3ec = Self::last_frame(play, "002348");
        self.unk_3f0 = Self::last_frame(play, "002E54");
        self.unk_3e8 = Self::last_frame(play, "001D8C");
        match KIND.get(self.actor.params) {
            0 => self.init_in_final(play),
            1 => self.init_in_final_2(play),
            3 => self.init_in_escape(play),
            _ => {
                log::debug!(" En_Oa3 arg_data is wrong!!!!!!!!!!!!!!!!!!!!!!!!!");
                self.actor.kill();
            }
        }
    }

    /// Standing in the escape: her collider, the floor, her eyes, her animation.
    fn stand_solid(&mut self, play: &mut PlayState) -> bool {
        self.update_collider(play);
        self.stand(play)
    }
}

impl ActorImpl for EnZl3 {
    actor_base!();

    /// `EnZl3_Update`: `sActionFuncs[action]` (each after `func_80B54DE0`, her animations' segment).
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            0 => self.wait_for_anims(play),
            // Over Ganondorf's room.
            1 => {
                // func_80B55550.
                self.check_floor(play);
                self.skel.update();
                self.move_crystal(play);
                self.check_in_final(play);
            }
            2 => {
                // func_80B555A4: let down, limp (the animation held at its start).
                self.check_floor(play);
                self.eye_tex_index = 2;
                self.move_crystal(play);
                self.fade_crystal(play);
                self.check_in_final(play);
            }
            3 => {
                // func_80B55604.
                self.check_floor(play);
                self.open_eyes(play);
                let finished = self.skel.update();
                self.then_loop(play, finished, "0099A0");
                self.fade_crystal(play);
                self.check_in_final(play);
            }
            // func_80B5566C, func_80B556CC, func_80B5572C.
            4..=6 => {
                let finished = self.stand(play);
                match self.action {
                    4 => self.then_loop(play, finished, ANIM_00AACC),
                    5 => self.then_loop(play, finished, "009FBC"),
                    _ => {}
                }
                self.check_in_final(play);
            }
            // The last fight. func_80B56658, func_80B566AC, func_80B5670C.
            7..=9 => {
                let finished = self.stand(play);
                match self.action {
                    8 => self.then_loop(play, finished, "004408"),
                    9 => self.then_loop(play, finished, "0061C4"),
                    _ => {}
                }
                self.check_in_final_2(play);
            }
            10 => {
                // func_80B5676C.
                let finished = self.stand(play);
                self.follow_move(play);
                // func_80B55C4C, func_80B55C0C.
                if finished {
                    self.change(play, "0054E0", ANIMMODE_LOOP, 0.0, false);
                    self.action = 11;
                }
            }
            11 => {
                // func_80B567CC.
                self.stand_solid(play);
                self.check_in_final_2(play);
            }
            12 => {
                // func_80B5682C; func_80B55A58: no turning during a one-point cutscene.
                if play.active_cam_id == CAM_ID_MAIN {
                    self.turn_to_player();
                }
                let finished = self.stand_solid(play);
                self.then_loop(play, finished, "006F04");
                self.check_in_final_2(play);
                self.offer_behind_fire(play);
            }
            13 => {
                // func_80B568B4.
                self.turn_to_player();
                self.stand_solid(play);
                self.talk_over(play, 12);
            }
            14 => {
                // func_80B5691C.
                let finished = self.stand(play);
                self.then_loop(play, finished, "008050");
                self.check_in_final_2(play);
            }
            15 => {
                // func_80B5697C.
                let finished = self.stand(play);
                self.then_loop(play, finished, "007C84");
                // func_80B5585C.
                if self.skel.mode == ANIMMODE_ONCE && self.skel.on_frame(4.0) {
                    play_sfx(play, NA_SE_VO_Z1_PAIN);
                }
                self.check_in_final_2(play);
            }
            16 => {
                // func_80B569E4.
                self.update_collider(play);
                self.turn_to_player();
                let finished = self.stand(play);
                self.then_loop(play, finished, "003FF8");
                self.check_in_final_2(play);
                self.offer_nearly_beaten(play, 18);
            }
            17 => {
                // func_80B56A68.
                self.update_collider(play);
                self.turn_to_player();
                let finished = self.stand(play);
                self.check_in_final_2(play);
                // func_80B56090: her cry over, she stands again, with no new command.
                if self.unk_3c8 as i32 == self.unk_2f0 && finished {
                    self.change(play, "003FF8", ANIMMODE_LOOP, 0.0, false);
                    self.action = 16;
                    self.unk_3c8 = 7;
                    self.unk_2f0 = 7;
                }
            }
            18 => {
                // func_80B56AE0.
                self.update_collider(play);
                self.turn_to_player();
                let finished = self.stand(play);
                self.then_loop(play, finished, "003FF8");
                self.talk_over(play, 16);
            }
            19 => {
                // func_80B56B54.
                self.stand(play);
                self.check_in_final_2(play);
            }
            20 => {
                // func_80B56BA8.
                let finished = self.stand_solid(play);
                self.then_loop(play, finished, "0004F4");
                self.check_in_final_2(play);
                self.offer_nearly_beaten(play, 21);
            }
            21 => {
                // func_80B56C24.
                self.stand_solid(play);
                self.talk_over(play, 20);
            }
            // func_80B56C84, func_80B56CE4, func_80B56D44.
            22..=24 => {
                let finished = self.stand(play);
                let next = ["00210C", "002710", "0014DC"][(self.action - 22) as usize];
                self.then_loop(play, finished, next);
                self.check_in_final_2(play);
            }
            // The escape.
            25 => {
                // func_80B58D50 (func_80B57EAC): nothing sets it.
                self.stand_solid(play);
                if process_talk_request(&mut self.actor) {
                    self.action = 26;
                } else {
                    self.offer_hurry(play);
                }
            }
            26 => {
                // func_80B58DB0 (func_80B57EEC).
                self.stand_solid(play);
                if play.message_state() == TEXT_STATE_CLOSING {
                    self.action = 27;
                }
            }
            27 => {
                // func_80B58E10.
                self.actor.set_focus(60.0);
                self.stand_solid(play);
                self.start_running(play);
            }
            28 => {
                // func_80B58E7C.
                self.track_player(play);
                self.stand_solid(play);
                self.wait_for_player(play);
                // func_80B536B4.
                self.actor.bg_check_flags &= !(BGCHECKFLAG_GROUND | BGCHECKFLAG_WALL);
            }
            29 => {
                // func_80B58EF4 (func_80B58214).
                self.turn_to_player_if_off(play);
                self.track_player(play);
                self.stand_solid(play);
                if play.message_state() == TEXT_STATE_CLOSING {
                    self.wait_again(play);
                }
            }
            30..=33 => {
                self.turn_to_player();
                self.look_ahead();
                self.stand_solid(play);
                match self.action {
                    30 => {
                        // func_80B58F6C (func_80B58268).
                        let (invincible, fall) = player_hurt(play);
                        if invincible <= 0 && fall <= 50 {
                            self.wait_again(play);
                        }
                    }
                    // func_80B58FDC, func_80B5904C, func_80B590BC.
                    31 => self.stalfos_come(play),
                    32 => self.watch_stalfos(play),
                    _ => self.stalfos_beaten(play),
                }
            }
            34 => {
                // func_80B5912C.
                self.look_ahead();
                self.update_collider(play);
                self.check_floor(play);
                self.step_sfx(play);
                self.update_eyes(play);
                self.skel.update();
                self.run_on();
                self.turn_to_point(play);
                self.end_run(play);
            }
            35 => {
                // func_80B591BC.
                self.look_ahead();
                self.turn_to_player_if_off(play);
                self.stand_solid(play);
                // func_80B58A50: on again.
                let (invincible, fall) = player_hurt(play);
                if invincible <= 0 && fall <= 50 {
                    self.change(play, "009BE4", ANIMMODE_LOOP, -11.0, false);
                    self.action = 34;
                }
            }
            // func_80B5922C, func_80B592A8, func_80B59340.
            36..=38 => {
                self.look_ahead();
                self.turn_onward(play);
                self.actor.set_focus(60.0);
                let finished = self.stand_solid(play);
                // func_80B57AAC.
                if finished && self.action != 36 {
                    let next = if self.action == 37 { "003D20" } else { "009FBC" };
                    self.change(play, next, ANIMMODE_LOOP, -8.0, false);
                }
                // func_80B56DEC.
                if self.action == 37 && self.skel.mode == ANIMMODE_ONCE && self.skel.on_frame(9.0) {
                    play_sfx(play, NA_SE_VO_Z1_OPENDOOR);
                }
                self.open_gate(play);
            }
            39 => {
                // func_80B593D0.
                self.look_ahead();
                self.turn_onward(play);
                self.check_floor(play);
                self.step_sfx(play);
                self.actor.set_focus(60.0);
                self.update_eyes(play);
                self.skel.update();
                self.run_off();
            }
            _ => log::debug!("The main mode is wrong!!!!!!!!!!!!!!!!!!!!!!!!!"),
        }
    }

    /// The draw's own: the hair (`func_80B5458C`), then opaque `EnZl3_PostLimbDraw`'s place for the
    /// Triforce and her focus.
    fn draw_update(&mut self, _play: &mut PlayState) {
        if self.draw_config == 0 {
            return;
        }
        let Some(skeleton) = self.skeleton.clone() else { return };
        let (_, limb_13, head) = self.pose(&skeleton, &self.skel.joint_table);
        let world = actor_draw_matrix(&RenderState::of(&self.actor));
        self.update_hair(MtxF::from_mat4(world * head));
        if self.draw_config == 1 {
            self.unk_31c = (world * limb_13).transform_point3(Vec3::ZERO);
            self.actor.focus_pos = (world * head).transform_point3(Vec3::new(0.0, 10.0, 0.0));
            self.actor.focus_rot = self.actor.world_rot;
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.values = vec![self.alpha as f32];
        rs.angles = self.unk_28c[..HAIR_COUNT * 3].to_vec();
        rs
    }

    /// `EnZl3_Draw` (`sDrawFuncs`): `func_80B59FF4`, `func_80B5A1D0`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton), [alpha]) = (&rs.joints, &self.skeleton, rs.values.as_slice()) else { return };
        if self.draw_config == 0 || rs.angles.len() < HAIR_COUNT * 3 {
            return;
        }
        let xlu = self.draw_config == 2;
        let (bones, _, head) = self.pose(skeleton, &joints.rot);
        let cmd = zelda2::draw_cmd(rs, bones, head, &rs.angles, xlu, self.eye_tex_index, self.mouth_tex_index, *alpha as i32);
        if xlu { out.xlu.push(cmd) } else { out.opa.push(cmd) }
    }
}
