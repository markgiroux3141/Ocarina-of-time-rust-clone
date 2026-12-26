//! `En_Go` (`ovl_En_Go/z_en_go.c`): the Gorons as they were before `En_Go2` took their places (type, the
//! params' second digit): Link the Goron, the Fire Temple's, the trail's, the city's and Biggoron.
//! Each only appears in his own scene and at his own age (`EnGo_IsActorSpawned`), but Biggoron, who
//! appears anywhere.
//!
//! - **Curled up** (`EnGo_CurledUp`, drawn as `gGoronDL_00BD80`) until Link is within 100 (Biggoron:
//!   further) and in front, then up in two moves with a wait between (`EnGo_WakeUp`,
//!   `func_80A405CC`) along `gGoronAnim_004930`, and he talks (`EnGo_BiggoronActionFunc`, everyone's
//!   action once awake). When Link leaves, back down the same way (`func_80A408D8`, `func_80A40494`),
//!   with a ring of dust as he shuts.
//! - **Rolling** (drawn as `gGoronDL_00C140`, spun by `play->state.frames`): the trail's
//!   (`EnGo_StopRolling`) once Link is within 1200, along his path; he hurts Link (4), and at the
//!   path's end drops a bomb that blows at once. Link the Goron (`EnGo_GoronLinkRolling`) goes round
//!   the first `waypointEnd` points of his, until the switch flag is set: then on to the end, where he
//!   stops (INFTABLE_109).
//! - **The bomb-flower Goron** walks his path once 0x300B closes (INFTABLE_EB), at a speed that
//!   swings with his steps (`func_80A40A54`).
//! - **Biggoron**: the broken sword, the eye drops and the claim check, as `En_Go2`'s, more simply: one
//!   animation for the drops (`gGoronAnim_0029A8`) for 100 frames under one-point 4190.
//! - **The Fire Temple's** sits and talks, before his switch flag (0x3051) and after (0x3052).
//!
//! The dust, the poses and the curled and rolling lists are `En_Go2`'s, whose code is made from this one's.
//! His face doesn't move: the eyes open and the mouth shut (the blink of `func_80A3F0E4` is counted and
//! never drawn).
//!
//! **@bug (game)**: `func_80A3F060` tracks Link with an unset local as the mode while a Goron is awake
//! (the C only sets it for the others); here 0, the mode `Npc_TrackPoint` picks for itself.
//! **@bug (game)**: `EnGo_GetItem` offers an unset item for Biggoron without the broken sword, the drops
//! or the claim check (an empty trade slot reads as past them all); here he offers nothing, and waits.
//! **@bug (game)**: the dust is drawn twice while the skeleton is (before and after it).
//! **@bug (game)**: a missing path is read past the scene's list; here it's as no path.
//!
//! Placed nowhere and spawned by nothing: `En_Go2` has all their places. The whole overlay is ported.
//!
//! **Params**: `path` bits 0 to 3 (15 none); `GoronType` bits 4 to 7; `switchFlag` bits 8 to 15 (signed:
//! Link the Goron's, the Fire Temple's). `shape.rot.z` (`waypointEnd`): the waypoints Link the Goron goes
//! round.
//! **Flags**: reads the switch flag `switchFlag`; reads EVENTCHKINF_23 (the cavern's boulder blown) and
//! INFTABLE_10A; reads and sets INFTABLE_E0, _EB, _F0, _F4, _F8 (told once), _109, _10B, _10D, _10E, _10F (Link
//! the Goron), _B4 (Biggoron shown the broken sword) and `bgsFlag`.

use eng_anim::anim::JointTable;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{binang_to_rad, cos_s, sin_s, smooth_step_to_f, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile, actor_set_player_knockback_large_no_damage, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, Source, TextLine};
use oot_game::audio::sfx::NA_SE_EN_DODO_M_GND;
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_NORMAL0, f_atan2f};
use oot_game::collision_check::*;
use oot_game::gbi::setup_dl;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::item::{EQUIP_INV_TUNIC_GORON, EQUIP_TYPE_TUNIC, GI_TUNIC_GORON, ITEM_CLAIM_CHECK, QUEST_GORON_RUBY, UPG_STRENGTH};
use oot_game::message::*;
use oot_game::npc::{NpcTrack, actor_update_fidget_tables, get_player_exchange_item_id, offer_talk, process_talk_request, talk_update, track_point};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::save::SUBTIMER_STATE_OFF;
use oot_game::skelanime_std::*;
use oot_game::{event_chk_inf, inf_table};

use crate::bg_mori::actor_base;
use crate::en_bom::{ACTOR_EN_BOM, EnBom};
use crate::en_go2::*;
use crate::npc_util::{ATTENTION_RANGE_6, IMMOVABLE, Model, set_player_text};

/// `ACTOR_EN_GO` (`actor_table.h`: 0x0152).
pub const ACTOR_EN_GO: i16 = 0x0152;

/// `En_Go_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_GO,
    name: "En_Go",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: crate::en_go2::OBJECT,
    schema: &SCHEMA,
};

// The types (`z_en_go.h`'s notes), as `PARAMS_GET_U(params, 4, 4)`: the C compares `params & 0xF0`.
pub const GORON1_CITY_LINK: i16 = 0x0;
pub const GORON1_FIRE_GENERIC: i16 = 0x1;
pub const GORON1_DMT_DC_ENTRANCE: i16 = 0x2;
pub const GORON1_DMT_ROLLING_SMALL: i16 = 0x3;
pub const GORON1_DMT_BOMB_FLOWER: i16 = 0x4;
pub const GORON1_CITY_ENTRANCE: i16 = 0x5;
pub const GORON1_CITY_ISLAND: i16 = 0x6;
pub const GORON1_CITY_LOST_WOODS: i16 = 0x7;
pub const GORON1_DMT_BIGGORON: i16 = 0x9;

/// `PARAMS_GET_U(params, 0, 4)`: the path; 15 none.
pub const PATH: Field = Field::params("path", 0, 4, Kind::PathIndex, "the scene path he rolls or walks (types 0, 3, 4); 0xF none");
/// `PARAMS_GET_NOSHIFT(params, 4, 4)`, shifted: which Goron.
pub const GORON_TYPE: Field = Field::params(
    "GoronType",
    4,
    4,
    Kind::Named(&[
        (0x0, "GORON1_CITY_LINK: Link the Goron, rolling (Goron City, an adult's)"),
        (0x1, "GORON1_FIRE_GENERIC: the Fire Temple's (an adult's, its switch flag clear)"),
        (0x2, "GORON1_DMT_DC_ENTRANCE: the Goron by Dodongo's Cavern (the trail, a child's)"),
        (0x3, "GORON1_DMT_ROLLING_SMALL: the trail's rolling Goron (a child's)"),
        (0x4, "GORON1_DMT_BOMB_FLOWER: the trail's Goron by the bomb flower (a child's)"),
        (0x5, "GORON1_CITY_ENTRANCE: the Goron at Goron City's entrance (a child's)"),
        (0x6, "GORON1_CITY_ISLAND: the Goron on the city's island (a child's)"),
        (0x7, "GORON1_CITY_LOST_WOODS: the city's third (a child's)"),
        (0x9, "GORON1_DMT_BIGGORON: Biggoron (any scene, any age)"),
    ]),
    "which Goron; gone in any other scene or at the other age",
);
/// `PARAMS_GET_NOMASK(params, 8)`: the switch flag.
pub const SWITCH_FLAG: Field =
    Field::params("switchFlag", 8, 8, Kind::SwitchFlag, "Link the Goron's: set, he rolls on to his path's end; the Fire Temple's: set, he isn't there, or says 0x3052").signed();
/// `shape.rot.z`: where Link the Goron turns back to his first waypoint.
pub const WAYPOINT_END: Field = Field::rot("waypointEnd", Source::RotZ, 0, 16, Kind::Range(0, 0x7FFF), "the waypoints he goes round before his switch flag is set").when("GoronType", &[0]);

/// `INFTABLE_10D` (`save.h`): Link the Goron's tunic given (only this actor's).
pub const INFTABLE_10D: u16 = 0x10D;

/// En_Go's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PATH, GORON_TYPE, SWITCH_FLAG, WAYPOINT_END],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().note("Link the Goron: on to his path's end; the Fire Temple's: gone at init, 0x3052 after"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_23)).reads().note("the cavern's boulder blown: the trail's texts (0x3021, 0x3026)"),
        FlagUse::new(inf_table!(INFTABLE_B4)).reads().sets().note("Biggoron asked about the eye drops: 0x3055 for 0x3054"),
        FlagUse::new(inf_table!(INFTABLE_E0)).reads().sets().note("the cavern Goron's 0x3008 closed: 0x302A next"),
        FlagUse::new(inf_table!(INFTABLE_EB)).reads().sets().note("the bomb-flower Goron's 0x300B closed: he walks, and is at his path's end from then on"),
        FlagUse::new(inf_table!(INFTABLE_F0)).reads().sets().note("the entrance Goron's 0x3014 closed: 0x3015 next"),
        FlagUse::new(inf_table!(INFTABLE_F4)).reads().sets().note("the island Goron's 0x3016 closed: 0x3017 next"),
        FlagUse::new(inf_table!(INFTABLE_F8)).reads().sets().note("the city's third Goron's 0x3018 closed: 0x3019 next"),
        FlagUse::new(inf_table!(INFTABLE_109)).reads().sets().note("Link the Goron stopped at his path's end"),
        FlagUse::new(inf_table!(INFTABLE_10A)).reads().note("Link the Goron: 0x3033 for 0x3032 (set by nothing)"),
        FlagUse::new(inf_table!(INFTABLE_10B)).reads().sets().note("Link the Goron told about Volvagia (0x3035)"),
        FlagUse::new(inf_table!(INFTABLE_10D)).reads().sets().note("Link the Goron's tunic given (0x3036 closed)"),
        FlagUse::new(inf_table!(INFTABLE_10E)).reads().sets().note("Link the Goron's 0x3037 closed: 0x3038 next"),
        FlagUse::new(inf_table!(INFTABLE_10F)).reads().sets().note("Link the Goron's 0x3041 closed: 0x3042 next"),
        FlagUse::new(Flag::Other("gSaveContext.save.info.playerData.bgsFlag")).reads().sets().note("Biggoron's Sword given"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x3030).when("GoronType", &[0]).cond("rolling").note("you won't get me"),
        TextLine::new(0x3032).when("GoronType", &[0]).cond("stopped, before INFTABLE_10A").note("you're the legendary hero"),
        TextLine::new(0x3033).when("GoronType", &[0]).cond("stopped, with INFTABLE_10A; or asked again").note("crying"),
        TextLine::new(0x3034).when("GoronType", &[0]).cond("after each of the others").note("ask about the dragon or the Gorons?"),
        TextLine::new(0x3035).when("GoronType", &[0]).cond("asked about the dragon the first time").note("Volvagia and the hammer"),
        TextLine::new(0x3036).when("GoronType", &[0]).cond("asked about the Gorons once the dragon's told").note("all taken to the Fire Temple; the Goron Tunic"),
        TextLine::new(0x3037).when("GoronType", &[0]).cond("with the Goron Tunic, the first time").note("only you can save them"),
        TextLine::new(0x3038).when("GoronType", &[0]).cond("with the Goron Tunic, after that").note("move the statue in Dad's room"),
        TextLine::new(0x3041).when("GoronType", &[0]).cond("with the Fire Medallion, the first time").note("everybody has come back"),
        TextLine::new(0x3042).when("GoronType", &[0]).cond("with the Fire Medallion, after that").note("he'll be a strong man like you"),
        TextLine::new(0x3051).when("GoronType", &[1]).cond("before his switch flag").note("don't eat me"),
        TextLine::new(0x3052).when("GoronType", &[1]).cond("after his switch flag").note("please help Darunia"),
        TextLine::new(0x3027).when("GoronType", &[2, 3, 4, 5, 6, 7]).cond("after the Goron's Ruby").note("Big Brother, destroyer of Dodongos"),
        TextLine::new(0x3021).when("GoronType", &[2]).cond("once the cavern's boulder is blown up").note("now we can enter the cavern"),
        TextLine::new(0x302A).when("GoronType", &[2]).cond("once he's been talked to").note("head up to Goron City"),
        TextLine::new(0x3008).when("GoronType", &[2]).cond("the first time").note("the Gorons and the blocked cavern"),
        TextLine::new(0x3026).when("GoronType", &[3, 4]).cond("once the cavern's boulder is blown up").note("we should have thrown the bomb from the cliff"),
        TextLine::new(0x3009).when("GoronType", &[3]).cond("before the boulder is blown up").note("rolling down with a Bomb Flower"),
        TextLine::new(0x300A).when("GoronType", &[4]).cond("before the boulder is blown up").note("shading the Bomb Flowers: a question?"),
        TextLine::new(0x300B).when("GoronType", &[4]).cond("answered the Bomb Flowers, with the Goron's Bracelet").note("about the Bomb Flowers; he moves aside"),
        TextLine::new(0x300C).when("GoronType", &[4]).cond("answered the Bomb Flowers, without the Goron's Bracelet").note("you need the bracelet"),
        TextLine::new(0x300D).when("GoronType", &[4]).cond("answered Dodongo's Cavern").note("about Dodongo's Cavern"),
        TextLine::new(0x3015).when("GoronType", &[5]).cond("once he's been talked to").note("he wants the cavern's rocks"),
        TextLine::new(0x3014).when("GoronType", &[5]).cond("the first time").note("so hungry: the food shortage"),
        TextLine::new(0x3017).when("GoronType", &[6]).cond("once he's been talked to").note("Big Brother shut in his room"),
        TextLine::new(0x3016).when("GoronType", &[6]).cond("the first time").note("dangerous for a little kid"),
        TextLine::new(0x3019).when("GoronType", &[7]).cond("once he's been talked to").note("Big Brother's music"),
        TextLine::new(0x3018).when("GoronType", &[7]).cond("the first time").note("so hungry: ask Big Brother"),
        TextLine::new(0x3053).when("GoronType", &[9]).cond("before the broken sword").note("his brother's shop, and his own skill"),
        TextLine::new(0x3054).when("GoronType", &[9]).cond("shown the broken sword").note("his eyes hurt: fetch the eye drops?"),
        TextLine::new(0x3055).when("GoronType", &[9]).cond("shown the broken sword again").note("the eye drops, please?"),
        TextLine::new(0x3056).when("GoronType", &[9]).cond("answered no").note("his itchy eyes"),
        TextLine::new(0x3058).when("GoronType", &[9]).cond("with the prescription, or the drops not shown").note("waiting with tears in his eyes"),
        TextLine::new(0x3059).when("GoronType", &[9]).cond("shown the eye drops").note("he'll use them right now"),
        TextLine::new(0x305A).when("GoronType", &[9]).cond("the eye drops in").note("it works; the claim check"),
        TextLine::new(0x305C).when("GoronType", &[9]).cond("the claim check given").note("come back in a few days"),
        TextLine::new(0x305D).when("GoronType", &[9]).cond("with the claim check, before three days are up").note("not yet"),
        TextLine::new(0x305E).when("GoronType", &[9]).cond("three days on, or once he's given the sword").note("his finest work"),
    ],
};

/// `NPC_TALK_STATE_ITEM_GIVEN` (`actor.h`).
pub const NPC_TALK_STATE_ITEM_GIVEN: i16 = 3;
/// `ATTENTION_RANGE_5` (`actor.h`).
const ATTENTION_RANGE_5: u8 = 5;
/// `NPC_TRACKING_PLAYER_AUTO_TURN` (`actor.h`): the mode picked by where Link is.
const NPC_TRACKING_PLAYER_AUTO_TURN: i16 = 0;
// `SCENE_*` (`scene_table.h`).
const SCENE_FIRE_TEMPLE: u16 = 0x04;
const SCENE_DEATH_MOUNTAIN_TRAIL: u16 = 0x60;
const SCENE_GORON_CITY: u16 = 0x62;

/// `EN_GO_EFFECT_COUNT`.
pub const EN_GO_EFFECT_COUNT: usize = 20;

/// `sCylinderInit`: it only pushes.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 46, y_shift: 0, pos: [0; 3] },
};

const ANIM_0029A8: &str = "gGoronAnim_0029A8";
const ANIM_010590: &str = "gGoronAnim_010590";

// `EnGoAnimation`.
const ENGO_ANIM_0: usize = 0;
const ENGO_ANIM_1: usize = 1;
const ENGO_ANIM_2: usize = 2;
const ENGO_ANIM_3: usize = 3;
/// `sAnimationInfo`: animation, speed, morph frames (all `ANIMMODE_LOOP_INTERP`).
const ANIMATION_INFO: [(&str, f32, f32); 4] = [(ANIM_004930, 0.0, 0.0), (ANIM_004930, 0.0, -10.0), (ANIM_0029A8, 1.0, -10.0), (ANIM_010590, 1.0, -10.0)];

/// The awake Goron's mesh.
pub const BAKE: &str = "En_Go/goron";
/// The draw's own setup (a free segment).
const SEG_SETUP: u8 = 0x0A;

/// `EnGo_Draw`'s skeleton: `Gfx_SetupDL_37Opa`, `gGoronCsEyeOpenTex` on 8, `gGoronCsMouthNeutralTex` on 9.
/// (The dust and the curled and rolling lists are `En_Go2`'s.)
pub fn bakes() -> Vec<MeshBake> {
    let mut setup = setup_dl::setup_dl_37();
    setup.end();
    let tex = |symbol: &str| BakeSegment::Texture { file: OBJECT.into(), symbol: symbol.into() };
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_SETUP, BakeSegment::Commands(setup.0)), (0x08, tex("gGoronCsEyeOpenTex")), (0x09, tex("gGoronCsMouthNeutralTex"))],
        prelude: vec![SEG_SETUP],
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: "gGoronSkel".into(), limbs: Vec::new() },
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80A3FEB4`: the trail's rolling Goron waiting for Link.
    Func80A3FEB4,
    /// `EnGo_StopRolling`: he rolls.
    StopRolling,
    /// `func_80A4008C`: bouncing to a stop.
    Func80A4008C,
    /// `EnGo_GoronLinkRolling`.
    GoronLinkRolling,
    /// `EnGo_FireGenericActionFunc`: nothing.
    FireGenericActionFunc,
    /// `EnGo_CurledUp`.
    CurledUp,
    /// `EnGo_WakeUp`: half up.
    WakeUp,
    /// `func_80A40494`: down from half up.
    Func80A40494,
    /// `func_80A405CC`: all the way up.
    Func80A405CC,
    /// `EnGo_BiggoronActionFunc`: awake.
    BiggoronActionFunc,
    /// `func_80A408D8`: down to half up.
    Func80A408D8,
    /// `func_80A40A54`: the bomb-flower Goron's walk.
    Func80A40A54,
    /// `func_80A40B1C`: the bomb-flower Goron awake.
    Func80A40B1C,
    /// `EnGo_GetItem`.
    GetItem,
    /// `func_80A40C78`: the item's text.
    Func80A40C78,
    /// `EnGo_Eyedrops`.
    Eyedrops,
    /// `func_80A40DCC`: 0x305A read.
    Func80A40DCC,
}

/// `EnGo_GetTextID`: the text, and what Link can show him (`player->exchangeItemId`), if it's set.
fn get_text_id(play: &PlayState, actor: &Actor) -> (u16, Option<u8>) {
    let s = &play.save;
    let quest = |q: u32| s.check_quest_item(q);
    let once = |first: bool, again: u16, text: u16| if first { again } else { text };
    let text = match GORON_TYPE.get(actor.params) {
        GORON1_DMT_BIGGORON => {
            let trade = s.inv_content(ITEM_TRADE_ADULT);
            if s.bgs_flag {
                0x305E
            } else if trade >= ITEM_CLAIM_CHECK {
                once(s.bgs_day_count >= 3, 0x305E, 0x305D)
            } else if trade >= ITEM_EYE_DROPS {
                return (0x3059, Some(EXCH_ITEM_EYE_DROPS));
            } else if trade >= ITEM_PRESCRIPTION {
                0x3058
            } else {
                return (0x3053, Some(EXCH_ITEM_BROKEN_GORONS_SWORD));
            }
        }
        GORON1_CITY_LINK => {
            if quest(QUEST_MEDALLION_FIRE) {
                once(s.get_inf_table(INFTABLE_10F), 0x3042, 0x3041)
            } else if s.check_owned_equip(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_GORON) || s.get_inf_table(INFTABLE_10D) {
                once(s.get_inf_table(INFTABLE_10E), 0x3038, 0x3037)
            } else if s.get_inf_table(INFTABLE_109) {
                once(s.get_inf_table(INFTABLE_10A), 0x3033, 0x3032)
            } else {
                0x3030
            }
        }
        GORON1_FIRE_GENERIC => once(play.flags.get_switch(SWITCH_FLAG.value(actor.params)), 0x3052, 0x3051),
        GORON1_DMT_DC_ENTRANCE..=GORON1_CITY_LOST_WOODS if quest(QUEST_GORON_RUBY) => 0x3027,
        GORON1_DMT_DC_ENTRANCE if s.get_event_chk_inf(EVENTCHKINF_23) => 0x3021,
        GORON1_DMT_DC_ENTRANCE => once(s.get_inf_table(INFTABLE_E0), 0x302A, 0x3008),
        GORON1_DMT_ROLLING_SMALL => once(s.get_event_chk_inf(EVENTCHKINF_23), 0x3026, 0x3009),
        GORON1_DMT_BOMB_FLOWER => once(s.get_event_chk_inf(EVENTCHKINF_23), 0x3026, 0x300A),
        GORON1_CITY_ENTRANCE => once(s.get_inf_table(INFTABLE_F0), 0x3015, 0x3014),
        GORON1_CITY_ISLAND => once(s.get_inf_table(INFTABLE_F4), 0x3017, 0x3016),
        GORON1_CITY_LOST_WOODS => once(s.get_inf_table(INFTABLE_F8), 0x3019, 0x3018),
        _ => 0,
    };
    (text, None)
}

/// `EnGo_UpdateTalkState`.
fn update_talk_state(play: &mut PlayState, actor: &mut Actor) -> i16 {
    match play.message_state() {
        TEXT_STATE_CLOSING => {
            match actor.text_id {
                0x3008 => play.save.set_inf_table(INFTABLE_E0),
                0x300B => play.save.set_inf_table(INFTABLE_EB),
                0x3014 => play.save.set_inf_table(INFTABLE_F0),
                0x3016 => play.save.set_inf_table(INFTABLE_F4),
                0x3018 => play.save.set_inf_table(INFTABLE_F8),
                0x3036 => {
                    offer_get_item_range(play, actor, GI_TUNIC_GORON, actor.xz_dist_to_player + 1.0, actor.y_dist_to_player.abs() + 1.0);
                    play.save.set_inf_table(INFTABLE_10D);
                    return NPC_TALK_STATE_ACTION;
                }
                0x3037 => play.save.set_inf_table(INFTABLE_10E),
                0x3041 => play.save.set_inf_table(INFTABLE_10F),
                0x3052 | 0x3054 | 0x3055 | 0x3059 | 0x305A | 0x305E => return NPC_TALK_STATE_ACTION,
                _ => {}
            }
            NPC_TALK_STATE_IDLE
        }
        TEXT_STATE_CHOICE if play.message_should_advance() => {
            let first = play.msg_ctx.choice_index == 0;
            match actor.text_id {
                0x300A => {
                    actor.text_id = if !first {
                        0x300D
                    } else if play.save.cur_upg_value(UPG_STRENGTH) != 0 || play.save.get_inf_table(INFTABLE_EB) {
                        0x300B
                    } else {
                        0x300C
                    };
                    play.continue_textbox(actor.text_id);
                }
                0x3034 => {
                    actor.text_id = match (first, play.save.get_inf_table(INFTABLE_10B)) {
                        (true, false) => 0x3035,
                        (false, true) => 0x3036,
                        _ => 0x3033,
                    };
                    play.continue_textbox(actor.text_id);
                }
                0x3054 | 0x3055 => {
                    play.save.set_inf_table(INFTABLE_B4);
                    if first {
                        return NPC_TALK_STATE_ACTION;
                    }
                    actor.text_id = 0x3056;
                    play.continue_textbox(actor.text_id);
                }
                _ => {}
            }
            NPC_TALK_STATE_TALKING
        }
        TEXT_STATE_EVENT if play.message_should_advance() => match actor.text_id {
            0x3032 | 0x3033 | 0x3035 => {
                if actor.text_id == 0x3035 {
                    play.save.set_inf_table(INFTABLE_10B);
                }
                actor.text_id = 0x3034;
                play.continue_textbox(actor.text_id);
                NPC_TALK_STATE_TALKING
            }
            _ => NPC_TALK_STATE_ACTION,
        },
        TEXT_STATE_DONE if play.message_should_advance() => NPC_TALK_STATE_ITEM_GIVEN,
        _ => NPC_TALK_STATE_TALKING,
    }
}

pub struct EnGo {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    model: Model,
    pub action: Action,
    pub collider: ColliderCylinder,
    pub interact_info: NpcTrack,
    /// `unk_20C`: the item offered is his sword.
    pub unk_20c: bool,
    /// `unk_20E`: the frames before he can hurt Link again.
    pub unk_20e: i16,
    /// `unk_210`: the frames he stays shut.
    pub unk_210: i16,
    /// `unk_212`: the frames he waits, half up or awake.
    pub unk_212: i16,
    /// `unk_214`, `unk_216`: a blink's timer and step, which nothing reads.
    pub unk_214: i16,
    pub unk_216: i16,
    /// `unk_218`: his waypoint.
    pub unk_218: i16,
    /// `unk_21A`, `unk_21C`: the bounces left, and the frames he rolls flat.
    pub unk_21a: i16,
    pub unk_21c: i16,
    /// `unk_21E`: the eye drops' frames.
    pub unk_21e: i16,
    pub fidget_table_y: [i16; GORON_LIMB_MAX],
    pub fidget_table_z: [i16; GORON_LIMB_MAX],
    pub effects: [EnGoEffect; EN_GO_EFFECT_COUNT],
    /// `EnGo_DrawRolling`'s spin, at the last draw.
    pub roll_angle: i16,
}

/// `EnGo_IsActorSpawned`.
fn is_actor_spawned(play: &PlayState, actor: &Actor) -> bool {
    let adult = play.save.adult;
    match GORON_TYPE.get(actor.params) {
        GORON1_DMT_BIGGORON => true,
        GORON1_FIRE_GENERIC => play.scene_id == SCENE_FIRE_TEMPLE && !play.flags.get_switch(SWITCH_FLAG.value(actor.params)) && adult,
        GORON1_CITY_LINK => play.scene_id == SCENE_GORON_CITY && adult,
        GORON1_DMT_DC_ENTRANCE | GORON1_DMT_ROLLING_SMALL | GORON1_DMT_BOMB_FLOWER => play.scene_id == SCENE_DEATH_MOUNTAIN_TRAIL && !adult,
        GORON1_CITY_ENTRANCE | GORON1_CITY_ISLAND | GORON1_CITY_LOST_WOODS => play.scene_id == SCENE_GORON_CITY && !adult,
        _ => false,
    }
}

impl EnGo {
    /// `EnGo_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 30.0);
        let Some(model) = Model::load(play, PROFILE.name, (OBJECT, "gGoronSkel"), &[ANIM_004930, ANIM_0029A8, ANIM_010590].map(|a| (OBJECT, a))) else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        actor.col_chk_info.set_info2(None, &IMMOVABLE);
        let mut this = EnGo {
            actor,
            skel: SkelAnimeStd::init_flex(model.skeleton.limbs.len(), None),
            model,
            action: Action::CurledUp,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            interact_info: NpcTrack::default(),
            unk_20c: false,
            unk_20e: 0,
            unk_210: 0,
            unk_212: 0,
            unk_214: 0,
            unk_216: 0,
            unk_218: 0,
            unk_21a: 0,
            unk_21c: 0,
            unk_21e: 0,
            fidget_table_y: [0; GORON_LIMB_MAX],
            fidget_table_z: [0; GORON_LIMB_MAX],
            effects: [EnGoEffect::default(); EN_GO_EFFECT_COUNT],
            roll_angle: 0,
        };
        if !is_actor_spawned(play, &this.actor) {
            this.actor.kill();
            return Box::new(this);
        }
        let ty = this.ty();
        if ty != GORON1_CITY_LINK && ty != GORON1_DMT_BIGGORON {
            this.actor.flags &= !(ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED);
        }
        this.change_anim(ENGO_ANIM_0);
        this.actor.target_mode = ATTENTION_RANGE_6;
        this.actor.gravity = -1.0;
        let (scale, action) = match ty {
            GORON1_CITY_LINK => {
                if play.save.check_owned_equip(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_GORON) {
                    this.set_moved_pos(play);
                    (0.008, Action::CurledUp)
                } else {
                    this.actor.shape_y_offset = 1400.0;
                    this.actor.speed_xz = 3.0;
                    (0.008, Action::GoronLinkRolling)
                }
            }
            GORON1_FIRE_GENERIC => {
                this.skel.cur_frame = this.last_frame(ANIM_004930);
                (0.01, Action::FireGenericActionFunc)
            }
            GORON1_DMT_BOMB_FLOWER => {
                if play.save.get_inf_table(INFTABLE_EB) {
                    this.set_moved_pos(play);
                }
                (0.015, Action::CurledUp)
            }
            GORON1_DMT_ROLLING_SMALL => {
                this.actor.shape_y_offset = 1400.0;
                (0.01, Action::Func80A3FEB4)
            }
            GORON1_DMT_BIGGORON => {
                this.actor.target_mode = ATTENTION_RANGE_5;
                (0.16, Action::CurledUp)
            }
            _ => (0.01, Action::CurledUp),
        };
        this.actor.scale = Vec3::splat(scale);
        this.action = action;
        Box::new(this)
    }

    /// `PARAMS_GET_NOSHIFT(params, 4, 4)`, shifted.
    fn ty(&self) -> i16 {
        GORON_TYPE.get(self.actor.params)
    }

    /// `(params & 0xF0) == 0x90 ? 0.5f : 1.0f`: Biggoron moves at half the pace.
    fn pace(&self) -> f32 {
        if self.ty() == GORON1_DMT_BIGGORON { 0.5 } else { 1.0 }
    }

    /// `Animation_GetLastFrame`.
    fn last_frame(&self, anim: &str) -> f32 {
        self.model.anim(anim).last_frame()
    }

    /// `EnGo_ChangeAnim`.
    fn change_anim(&mut self, index: usize) {
        let (name, speed, morph) = ANIMATION_INFO[index];
        let anim = self.model.anim(name);
        let last = anim.last_frame();
        self.skel.change(anim, speed * self.pace(), 0.0, last, ANIMMODE_LOOP_INTERP, morph);
    }

    /// `EnGo_GetPlayerTrackingYOffset`.
    fn get_player_tracking_y_offset(&self) -> f32 {
        match self.ty() {
            GORON1_CITY_LINK => 10.0,
            GORON1_DMT_BOMB_FLOWER => 60.0,
            _ => 20.0,
        }
    }

    /// `func_80A3F060`: the head and chest to Link while awake.
    fn func_80a3f060(&mut self, play: &mut PlayState) {
        // @bug (game): unset for these three; 0 here.
        let tracking_mode = if matches!(self.action, Action::BiggoronActionFunc | Action::FireGenericActionFunc | Action::Func80A40B1C) {
            NPC_TRACKING_PLAYER_AUTO_TURN
        } else {
            NPC_TRACKING_NONE as i16
        };
        self.interact_info.target = crate::bg_mori::player_pos(play);
        self.interact_info.eye_height = self.get_player_tracking_y_offset();
        track_point(play, &mut self.actor, &mut self.interact_info, 4, tracking_mode);
    }

    /// `func_80A3F0E4`: a blink nothing draws.
    fn func_80a3f0e4(&mut self, play: &mut PlayState) {
        if decr(&mut self.unk_214) == 0 {
            self.unk_216 += 1;
            if self.unk_216 >= 3 {
                self.unk_214 = play.rand.s16_offset(30, 30);
                self.unk_216 = 0;
            }
        }
    }

    /// `EnGo_IsCameraModified`: Link in front of him (60 degrees either side) and near; Biggoron takes the
    /// camera's setting while Link is in front, and gives it back when he's far.
    fn is_camera_modified(&self, play: &mut PlayState) -> bool {
        let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        if (yaw_diff as f32).abs() > 10920.0 {
            return false;
        }
        let mut xyz_dist_sq = (self.actor.scale.x / 0.01) * (100.0 * 100.0);
        if self.ty() == GORON1_DMT_BIGGORON {
            play.camera_change_setting(CAM_ID_MAIN, CAM_SET_DIRECTED_YAW);
            xyz_dist_sq *= 4.8;
        }
        if self.actor.xyz_dist_to_player_sq.abs() > xyz_dist_sq {
            if play.game_camera.setting == CAM_SET_DIRECTED_YAW {
                play.camera_change_setting(CAM_ID_MAIN, CAM_SET_NORMAL0);
            }
            false
        } else {
            true
        }
    }

    /// `EnGo_ReverseAnimation`.
    fn reverse_animation(&mut self) {
        std::mem::swap(&mut self.skel.start_frame, &mut self.skel.end_frame);
    }

    /// `EnGo_UpdateShadow`: none while he's shut.
    fn update_shadow(&mut self) {
        let target = if !self.skel.is(ANIM_004930) || self.skel.cur_frame > 32.0 { 255 } else { 0 };
        let mut alpha = self.actor.shape_shadow_alpha as i16;
        smooth_step_to_s(&mut alpha, target, 10, 60, 1);
        self.actor.shape_shadow_alpha = alpha as u8;
    }

    /// `EnGo_FollowPath`: turning to his waypoint; true as he reaches it (within about 24) and takes the
    /// next.
    fn follow_path(&mut self, play: &PlayState) -> bool {
        let index = PATH.get(self.actor.params);
        if index == 15 {
            return false;
        }
        let Some(path) = play.setup_path_list().get(index as usize).filter(|p| (self.unk_218 as usize) < p.count()) else { return false };
        let point = path.point(self.unk_218 as usize);
        let (x_dist, z_dist) = (point.x - self.actor.world_pos.x, point.z - self.actor.world_pos.z);
        smooth_step_to_s(&mut self.actor.world_rot.y, rad_to_binang_trunc(f_atan2f(x_dist, z_dist)), 10, 1000, 1);
        if x_dist * x_dist + z_dist * z_dist >= 600.0 {
            return false;
        }
        self.unk_218 += 1;
        if self.unk_218 as usize >= path.count() {
            self.unk_218 = 0;
        }
        if self.ty() == GORON1_CITY_LINK && !play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) && self.unk_218 >= WAYPOINT_END.get(self.actor.shape_rot.z) {
            self.unk_218 = 0;
        }
        true
    }

    /// `EnGo_SetMovedPos`: at his path's end from the start.
    fn set_moved_pos(&mut self, play: &PlayState) {
        let index = PATH.get(self.actor.params);
        if index == 0xF {
            return;
        }
        let Some(path) = play.setup_path_list().get(index as usize).filter(|p| p.count() > 0) else { return };
        self.actor.world_pos = path.point(path.count() - 1);
        self.actor.home_pos = self.actor.world_pos;
    }

    /// `EnGo_SpawnDust`: `num_dust_effects + 1` puffs round him.
    #[allow(clippy::too_many_arguments)]
    fn spawn_dust(&mut self, play: &mut PlayState, initial_timer: u8, scale: f32, scale_step: f32, num_dust_effects: i32, radius: f32, xz_accel: f32) {
        let mut pos = self.actor.world_pos;
        pos.y = self.actor.floor_height;
        let mut accel = Vec3::new(0.0, 0.3, 0.0);
        let mut angle = ((play.rand.zero_one() - 0.5) * 65536.0) as i32 as i16;
        for _ in 0..=num_dust_effects {
            accel.x = (play.rand.zero_one() - 0.5) * xz_accel;
            accel.z = (play.rand.zero_one() - 0.5) * xz_accel;
            pos.x = (sin_s(angle) * radius) + self.actor.world_pos.x;
            pos.z = (cos_s(angle) * radius) + self.actor.world_pos.z;
            spawn_effect_dust(&mut self.effects, pos, Vec3::ZERO, accel, initial_timer, scale, scale_step);
            angle = angle.wrapping_add((0x10000 / num_dust_effects) as i16);
        }
    }

    /// `EnGo_IsRollingOnGround`: on the ground: `arg1` bounces, the first `arg2` high, then rolling flat for
    /// 60 to 89 frames, shaking.
    fn is_rolling_on_ground(&mut self, play: &mut PlayState, arg1: i16, arg2: f32) -> bool {
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND == 0 || self.actor.velocity.y > 0.0 {
            return false;
        }
        if self.interact_info.talk_state != NPC_TALK_STATE_IDLE {
            return true;
        }
        if decr(&mut self.unk_21c) != 0 {
            self.actor.world_pos.y += if self.unk_21c & 1 != 0 { 1.5 } else { -1.5 };
            return true;
        }
        self.unk_21a -= 1;
        if self.unk_21a <= 0 {
            if self.unk_21a == 0 {
                self.unk_21c = play.rand.s16_offset(60, 30);
                self.unk_21a = 0;
                self.actor.velocity.y = 0.0;
                return true;
            }
            self.unk_21a = arg1;
        }
        self.actor.velocity.y = (self.unk_21a as f32 / arg1 as f32) * arg2;
        true
    }

    /// `EnGo_UpdateTalking`: Biggoron's `Npc_UpdateTalking`, wherever he is on the screen.
    fn update_talking(&mut self, play: &mut PlayState, interact_range: f32) -> bool {
        if self.interact_info.talk_state != NPC_TALK_STATE_IDLE {
            self.interact_info.talk_state = update_talk_state(play, &mut self.actor);
        } else if process_talk_request(&mut self.actor) {
            self.interact_info.talk_state = NPC_TALK_STATE_TALKING;
            return true;
        } else if offer_talk(play, &self.actor, interact_range) {
            let (text, exchange) = get_text_id(play, &self.actor);
            self.actor.text_id = text;
            if let Some(item) = exchange
                && let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut())
            {
                p.set_exchange_item_id(item);
            }
        }
        false
    }

    /// `func_80A3F908`: the talk.
    fn func_80a3f908(&mut self, play: &mut PlayState) {
        if !matches!(
            self.action,
            Action::BiggoronActionFunc
                | Action::GoronLinkRolling
                | Action::FireGenericActionFunc
                | Action::Eyedrops
                | Action::Func80A40DCC
                | Action::GetItem
                | Action::Func80A40C78
                | Action::Func80A40B1C
        ) {
            return;
        }
        let mut interact_range = self.collider.dim.radius as f32 + 30.0;
        interact_range *= self.actor.scale.x / 0.01;
        if self.ty() != GORON1_DMT_BIGGORON {
            talk_update(play, &mut self.actor, &mut self.interact_info.talk_state, interact_range, |play, a| get_text_id(play, a).0, update_talk_state);
            return;
        }
        interact_range *= 4.8;
        if !self.update_talking(play, interact_range) {
            return;
        }
        let trade = play.save.inv_content(ITEM_TRADE_ADULT);
        let shown = get_player_exchange_item_id(play);
        if trade == ITEM_BROKEN_GORONS_SWORD {
            self.actor.text_id = if shown != EXCH_ITEM_BROKEN_GORONS_SWORD {
                0x3053
            } else if play.save.get_inf_table(INFTABLE_B4) {
                0x3055
            } else {
                0x3054
            };
            set_player_text(play, self.actor.text_id);
        }
        if trade == ITEM_EYE_DROPS {
            self.actor.text_id = if shown == EXCH_ITEM_EYE_DROPS { 0x3059 } else { 0x3058 };
            set_player_text(play, self.actor.text_id);
        }
    }

    /// `EnGo_StopRolling`: the trail's Goron rolls.
    fn stop_rolling(&mut self, play: &mut PlayState) {
        if decr(&mut self.unk_20e) == 0 && self.collider.base.oc_flags2 & OC2_HIT_PLAYER != 0 {
            self.collider.base.oc_flags2 &= !OC2_HIT_PLAYER;
            // play->damagePlayer(play, -4).
            crate::player::play_damage_player(play, -4);
            actor_set_player_knockback_large_no_damage(play, 4.0, self.actor.yaw_towards_player, 6.0);
            self.unk_20e = 0x10;
        }
        self.actor.speed_xz = 3.0;
        if self.follow_path(play) && self.unk_218 == 0 {
            match play.actor_spawn(ACTOR_EN_BOM, self.actor.world_pos, [0, 0, 0], 0) {
                Ok(h) => {
                    if let Some(bomb) = play.actors.downcast_mut::<EnBom>(h) {
                        bomb.timer = 0;
                    }
                }
                Err(e) => log::debug!("En_Go's bomb: {e:?}"),
            }
            self.actor.speed_xz = 0.0;
            self.action = Action::Func80A4008C;
        }
        self.actor.shape_rot = self.actor.world_rot;
        if self.is_rolling_on_ground(play, 3, 6.0) {
            self.spawn_dust(play, 12, 0.16, 0.1, 1, 10.0, 20.0);
        }
    }

    /// `func_80A4008C`.
    fn func_80a4008c(&mut self, play: &mut PlayState) {
        if self.is_rolling_on_ground(play, 3, 6.0) {
            if self.unk_21a == 0 {
                self.actor.shape_y_offset = 0.0;
                self.action = Action::CurledUp;
            } else {
                self.spawn_dust(play, 12, 0.16, 0.1, 1, 10.0, 20.0);
            }
        }
    }

    /// `EnGo_GoronLinkRolling`.
    fn goron_link_rolling(&mut self, play: &mut PlayState) {
        if self.follow_path(play) && play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) && self.unk_218 == 0 {
            self.actor.speed_xz = 0.0;
            self.action = Action::Func80A4008C;
            play.save.set_inf_table(INFTABLE_109);
        }
        self.actor.shape_rot = self.actor.world_rot;
        if self.is_rolling_on_ground(play, 3, 6.0) {
            self.spawn_dust(play, 12, 0.18, 0.2, 2, 13.0, 20.0);
        }
    }

    /// `OnePointCutscene_Init(play, csId, -99, &this->actor, CAM_ID_MAIN)`.
    fn one_point(&self, play: &mut PlayState, cs_id: i16) {
        let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
        play.onepoint_cutscene_init(cs_id, -99, me, CAM_ID_MAIN);
    }

    /// `EnGo_CurledUp`.
    fn curled_up(&mut self, play: &mut PlayState) {
        if decr(&mut self.unk_210) == 0 && self.is_camera_modified(play) {
            audio_play_actor_sfx2(play, NA_SE_EN_GOLON_WAKE_UP);
            self.skel.play_speed = 0.1 * self.pace();
            self.action = Action::WakeUp;
            if self.ty() == GORON1_DMT_BIGGORON {
                self.one_point(play, 4200);
            }
        }
    }

    /// The pace eased to `target`, and the frame it'll take him to.
    fn ease(&mut self, target: f32) -> f32 {
        smooth_step_to_f(&mut self.skel.play_speed, target, 0.1, 1000.0, 0.1);
        self.skel.cur_frame + self.skel.play_speed
    }

    /// `EnGo_WakeUp`.
    fn wake_up(&mut self, play: &mut PlayState) {
        if self.skel.play_speed != 0.0 {
            if self.ease(self.pace() * 0.5) <= 12.0 {
                return;
            }
            self.skel.cur_frame = 12.0;
            self.skel.play_speed = 0.0;
            if self.ty() != GORON1_DMT_BIGGORON {
                self.unk_212 = 30;
                return;
            }
        }
        if decr(&mut self.unk_212) == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_GOLON_SIT_DOWN);
            self.action = Action::Func80A405CC;
        } else if !self.is_camera_modified(play) {
            self.reverse_animation();
            self.skel.play_speed = 0.0;
            self.action = Action::Func80A40494;
        }
    }

    /// `func_80A40494`.
    fn func_80a40494(&mut self, play: &mut PlayState) {
        if self.ease(self.pace() * -0.5) < 0.0 {
            audio_play_actor_sfx2(play, NA_SE_EN_DODO_M_GND);
            self.spawn_dust(play, 10, 0.4, 0.1, 16, 26.0, 2.0);
            self.reverse_animation();
            self.skel.play_speed = 0.0;
            self.skel.cur_frame = 0.0;
            self.unk_210 = play.rand.s16_offset(30, 30);
            self.action = Action::CurledUp;
        }
    }

    /// `func_80A405CC`.
    fn func_80a405cc(&mut self, play: &mut PlayState) {
        let last_frame = self.last_frame(ANIM_004930);
        if self.ease(self.pace()) >= last_frame {
            self.skel.cur_frame = last_frame;
            self.skel.play_speed = 0.0;
            self.unk_212 = play.rand.s16_offset(30, 30);
            self.action = if self.ty() == GORON1_DMT_BOMB_FLOWER && !play.save.get_inf_table(INFTABLE_EB) { Action::Func80A40B1C } else { Action::BiggoronActionFunc };
        }
    }

    /// `EnGo_BiggoronActionFunc`: awake: the talk's actions, or down again once Link's gone.
    fn biggoron_action_func(&mut self, play: &mut PlayState) {
        let acting = self.interact_info.talk_state == NPC_TALK_STATE_ACTION;
        if self.ty() == GORON1_DMT_BIGGORON && acting {
            self.interact_info.talk_state = NPC_TALK_STATE_IDLE;
            if play.save.bgs_flag {
                return;
            }
            if play.save.inv_content(ITEM_TRADE_ADULT) == ITEM_EYE_DROPS {
                self.change_anim(ENGO_ANIM_2);
                self.unk_21e = 100;
                self.action = Action::Eyedrops;
                play.msg_ctx.msg_mode = MSGMODE_PAUSED;
                play.save.sub_timer_state = SUBTIMER_STATE_OFF;
                self.one_point(play, 4190);
            } else {
                self.action = Action::GetItem;
                close_textbox(play);
                self.get_item(play);
            }
        } else if self.ty() == GORON1_CITY_LINK && acting {
            self.action = Action::GetItem;
            play.msg_ctx.state_timer = 4;
            play.msg_ctx.msg_mode = MSGMODE_TEXT_CLOSING;
        } else if decr(&mut self.unk_212) == 0 && !self.is_camera_modified(play) {
            self.reverse_animation();
            self.skel.play_speed = -0.1 * self.pace();
            self.action = Action::Func80A408D8;
        }
    }

    /// `func_80A408D8`.
    fn func_80a408d8(&mut self, play: &mut PlayState) {
        if self.skel.play_speed != 0.0 {
            if self.ease(-self.pace()) >= 12.0 {
                return;
            }
            self.skel.cur_frame = 12.0;
            self.skel.play_speed = 0.0;
            if self.ty() != GORON1_DMT_BIGGORON {
                self.unk_212 = 30;
                return;
            }
        }
        if decr(&mut self.unk_212) == 0 {
            self.action = Action::Func80A40494;
        } else if self.is_camera_modified(play) {
            self.reverse_animation();
            audio_play_actor_sfx2(play, NA_SE_EN_GOLON_SIT_DOWN);
            self.skel.play_speed = 0.0;
            self.action = Action::Func80A405CC;
        }
    }

    /// `func_80A40A54`: a step a turn of the sine, along the path to its end.
    fn func_80a40a54(&mut self, play: &mut PlayState) {
        let float1 = 32768.0 / self.last_frame(ANIM_010590);
        let float2 = self.skel.cur_frame * float1;
        self.actor.speed_xz = sin_s(float2 as i32 as i16);
        if self.follow_path(play) && self.unk_218 == 0 {
            self.change_anim(ENGO_ANIM_1);
            self.skel.cur_frame = self.last_frame(ANIM_004930);
            self.actor.speed_xz = 0.0;
            self.action = Action::BiggoronActionFunc;
        }
    }

    /// `func_80A40B1C`.
    fn func_80a40b1c(&mut self, play: &mut PlayState) {
        if play.save.get_inf_table(INFTABLE_EB) {
            self.change_anim(ENGO_ANIM_3);
            self.action = Action::Func80A40A54;
        } else {
            self.biggoron_action_func(play);
        }
    }

    /// `EnGo_GetItem`.
    fn get_item(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.interact_info.talk_state = NPC_TALK_STATE_ACTION;
            self.actor.parent = None;
            self.action = Action::Func80A40C78;
            return;
        }
        self.unk_20c = false;
        let get_item_id = match self.ty() {
            GORON1_DMT_BIGGORON => match play.save.inv_content(ITEM_TRADE_ADULT) {
                ITEM_CLAIM_CHECK => {
                    self.unk_20c = true;
                    Some(GI_SWORD_BIGGORON)
                }
                ITEM_EYE_DROPS => Some(GI_CLAIM_CHECK),
                ITEM_BROKEN_GORONS_SWORD => Some(GI_PRESCRIPTION),
                _ => None,
            },
            GORON1_CITY_LINK => Some(GI_TUNIC_GORON),
            _ => None,
        };
        // @bug (game): with none, getItemId is unset.
        if let Some(gi) = get_item_id {
            offer_get_item_range(play, &self.actor, gi, self.actor.xz_dist_to_player + 1.0, self.actor.y_dist_to_player.abs() + 1.0);
        }
    }

    /// `func_80A40C78`.
    fn func_80a40c78(&mut self, play: &mut PlayState) {
        if self.interact_info.talk_state != NPC_TALK_STATE_ITEM_GIVEN {
            return;
        }
        self.action = Action::BiggoronActionFunc;
        if self.ty() != GORON1_DMT_BIGGORON {
            self.interact_info.talk_state = NPC_TALK_STATE_IDLE;
        } else if self.unk_20c {
            self.interact_info.talk_state = NPC_TALK_STATE_IDLE;
            play.save.bgs_flag = true;
        } else {
            match play.save.inv_content(ITEM_TRADE_ADULT) {
                ITEM_PRESCRIPTION => self.say(play, 0x3058),
                ITEM_CLAIM_CHECK => {
                    self.say(play, 0x305C);
                    // Environment_ClearBgsDayCount.
                    play.save.bgs_day_count = 0;
                }
                _ => {}
            }
        }
    }

    /// `Message_ContinueTextbox(play, textId)`, and talking again.
    fn say(&mut self, play: &mut PlayState, text_id: u16) {
        self.actor.text_id = text_id;
        play.continue_textbox(text_id);
        self.interact_info.talk_state = NPC_TALK_STATE_TALKING;
    }

    /// `func_80A40DCC`.
    fn func_80a40dcc(&mut self, play: &mut PlayState) {
        if self.interact_info.talk_state == NPC_TALK_STATE_ACTION {
            self.change_anim(ENGO_ANIM_1);
            self.skel.cur_frame = self.last_frame(ANIM_004930);
            close_textbox(play);
            self.action = Action::GetItem;
            self.get_item(play);
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Func80A3FEB4 => {
                if self.actor.xyz_dist_to_player_sq <= 1200.0 * 1200.0 {
                    self.action = Action::StopRolling;
                }
            }
            Action::StopRolling => self.stop_rolling(play),
            Action::Func80A4008C => self.func_80a4008c(play),
            Action::GoronLinkRolling => self.goron_link_rolling(play),
            Action::FireGenericActionFunc => {}
            Action::CurledUp => self.curled_up(play),
            Action::WakeUp => self.wake_up(play),
            Action::Func80A40494 => self.func_80a40494(play),
            Action::Func80A405CC => self.func_80a405cc(play),
            Action::BiggoronActionFunc => self.biggoron_action_func(play),
            Action::Func80A408D8 => self.func_80a408d8(play),
            Action::Func80A40A54 => self.func_80a40a54(play),
            Action::Func80A40B1C => self.func_80a40b1c(play),
            Action::GetItem => self.get_item(play),
            Action::Func80A40C78 => self.func_80a40c78(play),
            Action::Eyedrops => {
                if decr(&mut self.unk_21e) == 0 {
                    self.say(play, 0x305A);
                    self.action = Action::Func80A40DCC;
                }
            }
            Action::Func80A40DCC => self.func_80a40dcc(play),
        }
    }

    /// Which of `EnGo_Draw`'s draws.
    pub fn draw_mode(&self) -> DrawMode {
        match self.action {
            Action::CurledUp => DrawMode::Curled,
            Action::GoronLinkRolling | Action::Func80A3FEB4 | Action::StopRolling => DrawMode::Rolling,
            _ => DrawMode::Skeleton,
        }
    }
}

/// `EnGo_DrawCurledUp`, `EnGo_DrawRolling`, or the skeleton.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawMode {
    Skeleton = 0,
    Curled = 1,
    Rolling = 2,
}

impl ActorImpl for EnGo {
    actor_base!();

    /// `EnGo_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.skel.update();
        if matches!(self.action, Action::BiggoronActionFunc | Action::FireGenericActionFunc | Action::Func80A40B1C) {
            actor_update_fidget_tables(play, &mut self.fidget_table_y, &mut self.fidget_table_z, GORON_LIMB_MAX);
        }
        self.update_shadow();
        if self.interact_info.talk_state == NPC_TALK_STATE_IDLE {
            self.actor.move_forward();
        }
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
        self.func_80a3f0e4(play);
        self.func_80a3f908(play);
        self.run_action(play);
        self.func_80a3f060(play);
    }

    /// What `EnGo_Draw` changes: the dust, the focus, the roll's spin.
    fn draw_update(&mut self, play: &mut PlayState) {
        update_effects(&mut self.effects, play);
        self.roll_angle = play.state_frames.wrapping_mul(((self.actor.speed_xz as i32 as i16 as i32) * 1400) as u32) as i16;
        let m = actor_draw_matrix(&RenderState::of(&self.actor));
        self.actor.focus_pos = if self.draw_mode() == DrawMode::Skeleton {
            // EnGo_PostLimbDraw.
            let t = &self.interact_info;
            let sway = EnGo2::sway_of(&self.fidget_table_y, &self.fidget_table_z);
            let bones = EnGo2::pose(&self.model.skeleton, &self.skel.joint_table, [t.head[0], t.head[1]], [t.torso[0], t.torso[1]], &sway);
            (m * bones[LIMB_HEAD - 1]).transform_point3(Vec3::new(600.0, 0.0, 0.0))
        } else {
            m.transform_point3(Vec3::ZERO)
        };
    }

    /// `angles`: head x, y; torso x, y; the roll; the sway of limbs 10, 11 and 14 (y, z).
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        let t = &self.interact_info;
        rs.angles = vec![t.head[0], t.head[1], t.torso[0], t.torso[1], self.roll_angle];
        rs.angles.extend(EnGo2::sway_of(&self.fidget_table_y, &self.fidget_table_z).iter().flat_map(|s| [s.1, s.2]));
        rs.switches = vec![self.draw_mode() as u32];
        rs
    }

    /// `EnGo_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        draw_effects(&self.effects, view, out);
        let (Some(joints), &[hx, hy, tx, ty, roll, y10, z10, y11, z11, y14, z14], Some(&mode)) = (&rs.joints, rs.angles.as_slice(), rs.switches.first()) else { return };
        let m = actor_draw_matrix(rs);
        if mode == DrawMode::Curled as u32 {
            out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, CURLED_DL)), m));
        } else if mode == DrawMode::Rolling as u32 {
            // Matrix_RotateZYX(frames * ((s16)speed * 1400), 0, shape.rot.z, MTXMODE_APPLY).
            let spin = Mat4::from_rotation_z(binang_to_rad(rs.rot[2])) * Mat4::from_rotation_x(binang_to_rad(roll));
            out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, ROLLING_DL)), m * spin));
        } else {
            let sway = [(SWAY_LIMBS[0], y10, z10), (SWAY_LIMBS[1], y11, z11), (SWAY_LIMBS[2], y14, z14)];
            let bones = EnGo2::pose(&self.model.skeleton, &joints.rot, [hx, hy], [tx, ty], &sway);
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: m, bones, params: Default::default() });
            // @bug (game): the dust again.
            draw_effects(&self.effects, view, out);
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
