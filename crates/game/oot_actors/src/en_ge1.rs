//! `En_Ge1` (`ovl_En_Ge1/z_en_ge1.c`): the Gerudo in white: the gatekeepers of Gerudo's Fortress and
//! of the valley, the fortress's lookouts, the Training Ground's guard and the horseback archery's
//! host.
//!
//! - **`GE1_TYPE_GATE_GUARD`** (0, spiky hair): by the gate to the fortress, for a child: talked to,
//!   she waves him off (`gGerudoWhiteDismissiveAnim`): text 0x6069, or his mask's.
//! - **`GE1_TYPE_GATE_OPERATOR`** (1, straight hair): the desert gate's. Before the four carpenters
//!   are free she catches Link (below). After: text 0x6017 (which runs on into 0x6018 by itself), then
//!   she claps twice, sets the gate's switch (its `Bg_Spot12_Gate` opens) and waits 50 frames; with
//!   the gate open, 0x6018.
//! - **`GE1_TYPE_NORMAL`** (4, straight hair): a lookout. She sees Link within 400 in front of her
//!   (0x4300 either side), and within 50 anywhere; the carpenters free, she says 0x6001.
//! - **`GE1_TYPE_VALLEY_FLOOR`** (5, bob): at the valley's bottom, for a child only (killed for an
//!   adult): 0x6019, or his mask's text.
//! - **`GE1_TYPE_HORSEBACK_ARCHERY`** (0x45, bob): killed while Link has no bow. On foot 0x603F; riding
//!   0x6040 the first time, then 0x6043, 0x6042 once the piece of heart's won; then 0x6041, the
//!   choice, 20 rupees: the fortress again (`ENTR_GERUDOS_FORTRESS_0`, cutscene 0xFFF0, the ride)
//!   with `EVENTINF_HORSES_08` set. Back from it (`EnGe1_TalkAfterGame_Archery`) she talks at once:
//!   the best score kept, and under 1000 points 0x6045; 1000 a piece of heart (0x6046,
//!   `INFTABLE_190`); 1500 a bigger quiver (0x6044, `ITEMGETINF_0F`); else 0x6047.
//! - **`GE1_TYPE_TRAINING_GROUNDS_GUARD`** (0x46, straight hair): 0x6014, 10 rupees for a try; she
//!   claps and sets the Training Ground's switch; from then on 0x6001 (`EnGe1_SetNormalText`).
//!
//! **Caught** (`EnGe1_SpotPlayer`: seen, or hit by an enemy's attack; types 1, 0x45 and 0x46 see
//! within 100 in front): Link surrenders (`PLAYER_CSACTION_95`), `NA_SE_SY_FOUND`, text 0x6000, and 30
//! frames later (`EnGe1_KickPlayer`, here [`send_captured_player`]) he's thrown out: without the
//! hookshot to the valley (`ENTR_GERUDO_VALLEY_1`), with it to the cell (`ENTR_GERUDOS_FORTRESS_17`,
//! `_18` once he's been there: `EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL`). Epona goes back home.
//!
//! The whole overlay is ported. The archery's ride itself isn't hers: what she reads of it is
//! `gSaveContext.minigameScore` (`SaveContext::minigame_score`). `EnGe1_Draw` draws the skeleton after
//! `Gfx_SetupDL_37Opa`, the eyes on segment 8, the type's hair after the head's list.
//!
//! `@bug (game)`s kept: the guard's 0x6013 (no membership card) can't be reached, since she catches
//! Link until the carpenters are free and the last one's rescue gives the card
//! (`EnGe1_CheckForCard_GTGGuard`); the quiver offered with neither the first nor the second quiver
//! owned is an uninitialised local (here nothing is offered); `GE1_STATE_STOP_FIDGET` stops nothing,
//! as the first limb drawn takes it off (`EnGe1_OverrideLimbDraw`).
//!
//! Placed by the original in Gerudo Valley (`spot09`: a gate guard and a valley floor one, the
//! child's layers), Gerudo's Fortress (`spot12`: a gate guard in the child's layers; two lookouts,
//! the gate operator 0x0301, the Training Ground's guard 0x3A46 and the archery's host in the adult's).
//!
//! Params: `type` bits 0 to 7 (`EnGe1Type`: 0 gate guard, 1 gate operator, 4 lookout, 5 valley floor,
//! 0x45 archery, 0x46 Training Ground's guard); `switchFlag` bits 8 to 13 (types 1 and 0x46: the gate's
//! switch).
//! Flags: reads EVENTCHKINF_CARPENTER_0_RESCUED to _3_RESCUED (all four: the types that catch Link stop),
//! and, catching, EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL. Gate: reads and sets the switch. Archery: reads and
//! clears EVENTINF_HORSES_08 (back from the ride), sets it and EVENTCHKINF_68 (a ride paid for), reads
//! that for her text; reads and sets INFTABLE_190 (the piece of heart) and ITEMGETINF_0F (the quiver).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ACTORCAT_NPC, ActorImpl, ActorProfile, actor_find_nearby, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::collision_check::*;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::horse::{ACTOR_EN_HORSE, CS_INDEX_0, SCENE_GERUDO_VALLEY, horse_reset_horse_data};
use oot_game::item::{GI_HEART_PIECE, GI_QUIVER_40, ITEM_BOW, ITEM_HOOKSHOT, ITEM_LONGSHOT, ITEM_NONE, UPG_QUIVER, rupees_change_by};
use oot_game::message::{HS_HBA, TEXT_STATE_CHOICE, TEXT_STATE_CLOSING, TEXT_STATE_EVENT};
use oot_game::npc::{actor_track_player, offer_talk, process_talk_request, textbox_is_closing};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_ONCE, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};
use oot_game::transition::{TCA_STARBURST, TCC_BLACK, TCS_FAST, TRANS_TRIGGER_START, trans_type_circle};
use oot_game::{event_chk_inf, event_inf, inf_table, item_get_inf};

use crate::en_toryo::{EVENTCHKINF_CARPENTER_0_RESCUED, EVENTCHKINF_CARPENTER_1_RESCUED, EVENTCHKINF_CARPENTER_2_RESCUED, EVENTCHKINF_CARPENTER_3_RESCUED};
use crate::player::{Player, STATE1_23};

/// `ACTOR_EN_GE1` (`actor_table.h`: 0x0138).
pub const ACTOR_EN_GE1: i16 = 0x0138;
/// `OBJECT_GE1`.
pub const OBJECT: &str = "object_ge1";
const SKEL: &str = "gGerudoWhiteSkel";

/// `En_Ge1_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_GE1,
    name: "En_Ge1",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `PARAMS_GET_U(params, 0, 8)`: `EnGe1Type`.
pub const TYPE: Field = Field::params(
    "type",
    0,
    8,
    Kind::Named(&[
        (0x00, "GE1_TYPE_GATE_GUARD"),
        (0x01, "GE1_TYPE_GATE_OPERATOR"),
        (0x04, "GE1_TYPE_NORMAL (a lookout)"),
        (0x05, "GE1_TYPE_VALLEY_FLOOR"),
        (0x45, "GE1_TYPE_HORSEBACK_ARCHERY"),
        (0x46, "GE1_TYPE_TRAINING_GROUNDS_GUARD"),
    ]),
    "which Gerudo: her hair, what she watches or does, her texts",
);
/// `PARAMS_GET_U(params, 8, 6)`.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 6, Kind::SwitchFlag, "the gate she opens (set after her clapping)").when("type", &[0x01, 0x46]);

const RESCUED_NOTE: &str = "all four: she no longer catches Link";

/// En_Ge1's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG],
    flags: &[
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_0_RESCUED)).reads().note(RESCUED_NOTE),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_1_RESCUED)).reads().note(RESCUED_NOTE),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_2_RESCUED)).reads().note(RESCUED_NOTE),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_3_RESCUED)).reads().note(RESCUED_NOTE),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL)).reads().note("catching him: been in the cell before"),
        FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("the gate (types 1 and 0x46)"),
        FlagUse::new(event_inf!(EVENTINF_HORSES_08)).reads().sets().clears().note("type 0x45: the ride paid for, then over"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_68)).reads().sets().note("type 0x45: he's ridden before"),
        FlagUse::new(inf_table!(INFTABLE_190)).reads().sets().note("type 0x45: the piece of heart's won"),
        FlagUse::new(item_get_inf!(ITEMGETINF_0F)).reads().sets().note("type 0x45: the quiver's won"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x6069).when("type", &[0x00]).note("a kid like you has no business there"),
        TextLine::new(0x6000).when("type", &[0x01, 0x04, 0x45, 0x46]).cond("catching Link (the carpenters not all free)").note("halt! stay where you are!"),
        TextLine::new(0x6017).when("type", &[0x01]).cond("the carpenters free, the gate shut").note("the two trials (it runs on into 0x6018); she opens the gate"),
        TextLine::new(0x6018).when("type", &[0x01]).cond("the carpenters free, the gate open").note("the River of Sand, the Phantom Guide"),
        TextLine::new(0x6001).when("type", &[0x04, 0x46]).cond("the carpenters free (0x46: her gate open)").note("hey, newcomer!"),
        TextLine::new(0x6019).when("type", &[0x05]).cond("Link a child").note("why did you come all the way down here?"),
        TextLine::new(0x719D).when("type", &[0x00, 0x05]).cond("the Keaton Mask, the Bunny Hood or the Goron Mask on").note("do you think you're in disguise?"),
        TextLine::new(0x719C).when("type", &[0x00, 0x05]).cond("the Skull Mask or the Zora Mask on").note("quit pestering me!"),
        TextLine::new(0x719E).when("type", &[0x00, 0x05]).cond("the Spooky Mask or the Mask of Truth on").note("get out of here!"),
        TextLine::new(0x719F).when("type", &[0x00, 0x05]).cond("the Gerudo Mask on").note("you've got guts coming around here wearing that!"),
        TextLine::new(0x603F).when("type", &[0x45]).cond("Link on foot").note("come back when you can ride"),
        TextLine::new(0x6040).when("type", &[0x45]).cond("Link riding, the first time").note("the horseback archery"),
        TextLine::new(0x6043).when("type", &[0x45]).cond("Link riding, before the piece of heart").note("do you want to try again?"),
        TextLine::new(0x6042).when("type", &[0x45]).cond("Link riding, the piece of heart won").note("a new goal of 1,500 points"),
        TextLine::new(0x6041).when("type", &[0x45]).cond("after any of those").note("try for 20 rupees? (a choice)"),
        TextLine::new(0x0085).when("type", &[0x45]).cond("Yes with under 20 rupees").note("not enough rupees"),
        TextLine::new(0x6045).when("type", &[0x45]).cond("back with under 1000 points").note("room for improvement"),
        TextLine::new(0x6046).when("type", &[0x45]).cond("back with 1000 points, the first time").note("the piece of heart"),
        TextLine::new(0x6044).when("type", &[0x45]).cond("back with 1500 points, the first time").note("the quiver"),
        TextLine::new(0x6047).when("type", &[0x45]).cond("back with 1000 points, nothing left to win (at that score)").note("quite impressive!"),
        TextLine::new(0x6014).when("type", &[0x46]).cond("the carpenters free").note("one try for 10 rupees (a choice)"),
        TextLine::new(0x6015).when("type", &[0x46]).cond("Try").note("give it your best shot!"),
        TextLine::new(0x6016).when("type", &[0x46]).cond("Try with under 10 rupees").note("you don't have enough money!"),
        TextLine::new(0x6013).when("type", &[0x46]).cond("without the membership card (never reached)").note("nobody enters without a membership card"),
    ],
};

/// `EnGe1Type` (`z_en_ge1.h`).
pub const GE1_TYPE_GATE_GUARD: i16 = 0x00;
pub const GE1_TYPE_GATE_OPERATOR: i16 = 0x01;
pub const GE1_TYPE_NORMAL: i16 = 0x04;
pub const GE1_TYPE_VALLEY_FLOOR: i16 = 0x05;
pub const GE1_TYPE_HORSEBACK_ARCHERY: i16 = 0x45;
pub const GE1_TYPE_TRAINING_GROUNDS_GUARD: i16 = 0x46;

/// `GE1_STATE_*`.
pub const GE1_STATE_TALKING: u16 = 1 << 0;
pub const GE1_STATE_GIVE_QUIVER: u16 = 1 << 1;
pub const GE1_STATE_IDLE_ANIM: u16 = 1 << 2;
pub const GE1_STATE_STOP_FIDGET: u16 = 1 << 3;

/// `EnGe1Hairstyle`.
pub const GE1_HAIR_BOB: u8 = 0;
pub const GE1_HAIR_STRAIGHT: u8 = 1;
pub const GE1_HAIR_SPIKY: u8 = 2;

// Flags (`save.h`).
/// `EVENTCHKINF_68`: the horseback archery tried.
pub const EVENTCHKINF_68: u16 = 0x68;
/// `EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL`: caught by the Gerudo before (later the tower's fall).
pub const EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL: u16 = 0xC7;
/// `EVENTINF_HORSES_08`.
pub const EVENTINF_HORSES_08: u16 = 0x08;
/// `INFTABLE_190`: the archery's piece of heart.
pub const INFTABLE_190: u16 = 0x190;
/// `ITEMGETINF_0F`: the archery's quiver.
pub const ITEMGETINF_0F: u16 = 0x0F;

/// `QUEST_GERUDOS_CARD` (`item.h`: 0x16).
pub const QUEST_GERUDOS_CARD: u32 = 0x16;
/// `GI_QUIVER_50` (`item.h`: 0x31).
pub const GI_QUIVER_50: i16 = 0x31;

// Entrances (`entrance_table.h`).
pub const ENTR_GERUDOS_FORTRESS_0: u16 = 0x129;
pub const ENTR_GERUDO_VALLEY_1: u16 = 0x1A5;
pub const ENTR_GERUDOS_FORTRESS_17: u16 = 0x3B4;
pub const ENTR_GERUDOS_FORTRESS_18: u16 = 0x5F8;

/// `NA_SE_IT_HAND_CLAP` (`itembank_table.h`: 0x184D).
pub const NA_SE_IT_HAND_CLAP: u16 = 0x184D;
/// `NA_SE_SY_FOUND` (`systembank_table.h`: 0x482C).
pub const NA_SE_SY_FOUND: u16 = 0x482C;

/// `PLAYER_CSACTION_1` (stands), `PLAYER_CSACTION_95` (`gPlayerAnim_link_demo_kousan`: gives up).
pub const PLAYER_CSACTION_1: u8 = 1;
pub const PLAYER_CSACTION_95: u8 = 95;

/// `MASK_REACTION_SET_GERUDO_WHITE`'s row of `sMaskReactionSetTextIds` (`z_face_reaction.c`), by
/// `Player_GetMask`.
pub const MASK_REACTION_GERUDO_WHITE: [u16; 9] = [0x0000, 0x719D, 0x719C, 0x719E, 0x719D, 0x719D, 0x719C, 0x719F, 0x719E];

/// `ATTENTION_RANGE_3`, `ATTENTION_RANGE_6`.
const ATTENTION_RANGE_3: u8 = 3;
const ATTENTION_RANGE_6: u8 = 6;

/// `GerudoWhiteLimb` (`object_ge1.xml`, 1-based).
pub const GERUDO_WHITE_LIMB_TORSO: usize = 8;
pub const GERUDO_WHITE_LIMB_L_FOREARM: usize = 10;
pub const GERUDO_WHITE_LIMB_R_FOREARM: usize = 13;
pub const GERUDO_WHITE_LIMB_HEAD: usize = 15;
pub const GERUDO_WHITE_LIMB_MAX: usize = 16;

/// `FIDGET_FREQ_Y`, `FIDGET_FREQ_Z`, `FIDGET_FREQ_LIMB`, `FIDGET_AMPLITUDE` (`actor.h`).
pub const FIDGET_FREQ_Y: u32 = 0x814;
pub const FIDGET_FREQ_Z: u32 = 0x940;
pub const FIDGET_FREQ_LIMB: u32 = 0x32;
pub const FIDGET_AMPLITUDE: f32 = 200.0;

/// `D_80A327A8`: the focus on the head's limb.
const D_80A327A8: Vec3 = Vec3::new(600.0, 700.0, 0.0);

/// `sCylinderInit`: hit by enemies' attacks (`AC_TYPE_ENEMY`: 0x702); 20 by 40.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_ENEMY, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0702, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 40, y_shift: 0, pos: [0, 0, 0] },
};

/// `sHairstyleDLists`.
const HAIRSTYLE_DLISTS: [&str; 3] = ["gGerudoWhiteHairstyleBobDL", "gGerudoWhiteHairstyleStraightFringeDL", "gGerudoWhiteHairstyleSpikyDL"];
/// `sEyeTextures`.
const EYE_TEXTURES: [&str; 3] = ["gGerudoWhiteEyeOpenTex", "gGerudoWhiteEyeHalfTex", "gGerudoWhiteEyeClosedTex"];
const SEG_EYES: u8 = 0x08;
const SEG_SETUP: u8 = 0x0C;

/// The skeleton with eye `eye` on segment 8, after `Gfx_SetupDL_37Opa`.
pub fn bake_name(eye: usize) -> String {
    format!("En_Ge1/eye{eye}")
}

/// Hairstyle `hair`'s list.
pub fn hair_bake_name(hair: usize) -> String {
    format!("En_Ge1/hair{hair}")
}

/// The meshes `EnGe1_Draw` draws: `gGerudoWhiteSkel` with each eye, and each hairstyle.
pub fn bakes() -> Vec<MeshBake> {
    let setup = || (SEG_SETUP, BakeSegment::Commands(crate::en_owl::setup_dl_37()));
    let mut v: Vec<MeshBake> = (0..EYE_TEXTURES.len())
        .map(|eye| MeshBake {
            name: bake_name(eye),
            object: OBJECT.into(),
            segments: vec![(SEG_EYES, BakeSegment::Texture { file: OBJECT.into(), symbol: EYE_TEXTURES[eye].into() }), setup()],
            prelude: vec![SEG_SETUP],
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
        })
        .collect();
    v.extend((0..HAIRSTYLE_DLISTS.len()).map(|hair| MeshBake {
        name: hair_bake_name(hair),
        object: OBJECT.into(),
        segments: vec![setup()],
        prelude: vec![SEG_SETUP],
        body: BakeBody::DLists(vec![(OBJECT.into(), HAIRSTYLE_DLISTS[hair].into())]),
    }));
    v
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Action {
    WatchForPlayerFrontOnly,
    KickPlayer,
    ChooseActionFromTextId,
    SetNormalText,
    WatchForAndSensePlayer,
    GetReaction_ValleyFloor,
    WaitTillOpened_GTGGuard,
    Open_GTGGuard,
    SetupOpen_GTGGuard,
    RefuseEntryTooPoor_GTGGuard,
    OfferOpen_GTGGuard,
    RefuseOpenNoCard_GTGGuard,
    CheckForCard_GTGGuard,
    WaitGateOpen_GateOp,
    WaitUntilGateOpened_GateOp,
    OpenGate_GateOp,
    SetupOpenGate_GateOp,
    CheckGate_GateOp,
    Talk_GateGuard,
    GetReaction_GateGuard,
    SetupWait_Archery,
    WaitTillItemGiven_Archery,
    BeginGiveItem_Archery,
    TalkWinPrize_Archery,
    TalkTooPoor_Archery,
    WaitDoNothing,
    BeginGame_Archery,
    TalkOfferPlay_Archery,
    TalkNoPrize_Archery,
    TalkAfterGame_Archery,
    TalkNoHorse_Archery,
    Wait_Archery,
}

/// `animFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimFunc {
    CueUpAnimation,
    StopFidget,
}

/// `animation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ge1Anim {
    /// `gGerudoWhiteIdleAnim`.
    Idle,
    /// `gGerudoWhiteClapAnim`.
    Clap,
    /// `gGerudoWhiteDismissiveAnim`.
    Dismissive,
}

impl Ge1Anim {
    pub const ALL: [(Ge1Anim, &'static str); 3] = [(Ge1Anim::Idle, "gGerudoWhiteIdleAnim"), (Ge1Anim::Clap, "gGerudoWhiteClapAnim"), (Ge1Anim::Dismissive, "gGerudoWhiteDismissiveAnim")];
}

/// `ABS` of an s16 in an expression (an `int`: -0x8000 is 0x8000).
fn abs_i(v: i16) -> i32 {
    (v as i32).abs()
}

fn player(play: &PlayState) -> Option<&Player> {
    play.player.and_then(|h| play.actors.downcast::<Player>(h))
}

// shared: Message_CloseTextbox
/// `Message_CloseTextbox` (`z_message.c`), as the other modules write it inline.
fn message_close_textbox(play: &mut PlayState) {
    play.with_msg(|m, f| m.close_textbox(f.audio));
}

// shared: MaskReaction_GetTextId
/// `MaskReaction_GetTextId(play, MASK_REACTION_SET_GERUDO_WHITE)` (`z_face_reaction.c`).
fn mask_reaction_get_text_id(play: &PlayState) -> u16 {
    let mask = player(play).map_or(0, |p| p.current_mask) as usize;
    MASK_REACTION_GERUDO_WHITE.get(mask).copied().unwrap_or(0)
}

/// `EnGe1_CheckAllCarpentersRescued` (`GET_EVENTCHKINF_CARPENTERS_ALL_RESCUED`).
pub fn carpenters_all_rescued(play: &PlayState) -> bool {
    let s = &play.save;
    s.get_event_chk_inf(EVENTCHKINF_CARPENTER_0_RESCUED)
        && s.get_event_chk_inf(EVENTCHKINF_CARPENTER_1_RESCUED)
        && s.get_event_chk_inf(EVENTCHKINF_CARPENTER_2_RESCUED)
        && s.get_event_chk_inf(EVENTCHKINF_CARPENTER_3_RESCUED)
}

/// What a Gerudo who has caught Link does with him (`EnGe1_KickPlayer`, `EnGe2_CaptureClose`,
/// `EnGe2_CaptureCharge`: the same code in each): Epona back home, then the valley without the
/// hookshot, the fortress's cell with it (17, or 18 when he's been caught before).
pub fn send_captured_player(play: &mut PlayState) {
    horse_reset_horse_data(play);
    throw_player_out(play);
}

/// [`send_captured_player`] without Epona's return: what a beaten Link gets (`EnGeldB_Draw`).
pub fn throw_player_out(play: &mut PlayState) {
    // (ITEM_HOOKSHOT and ITEM_LONGSHOT share a slot: INV_CONTENT reads the same byte twice.)
    let entrance = if play.save.inv_content(ITEM_HOOKSHOT) == ITEM_NONE || play.save.inv_content(ITEM_LONGSHOT) == ITEM_NONE {
        ENTR_GERUDO_VALLEY_1
    } else if play.save.get_event_chk_inf(EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL) {
        ENTR_GERUDOS_FORTRESS_18
    } else {
        ENTR_GERUDOS_FORTRESS_17
    };
    play.transition.next_entrance_index = entrance;
    play.transition.ty = trans_type_circle(TCA_STARBURST, TCC_BLACK, TCS_FAST);
    play.transition.trigger = TRANS_TRIGGER_START;
}

/// `EnGe1_TurnToFacePlayer` (and `EnGe2_`, `EnGe3_TurnToFacePlayer`, the same): with Link in front of her
/// (0x4000 either side) the body and the head to him; else the head as far as it goes to his side, the
/// body slower.
pub fn turn_to_face_player(play: &PlayState, actor: &mut Actor, head_rot: &mut [i16; 3], torso_rot: &mut [i16; 3]) {
    let angle_diff = actor.yaw_towards_player.wrapping_sub(actor.shape_rot.y);
    let yaw = actor.yaw_towards_player;
    if abs_i(angle_diff) <= 0x4000 {
        smooth_step_to_s(&mut actor.shape_rot.y, yaw, 6, 4000, 100);
        actor.world_rot.y = actor.shape_rot.y;
        let focus = actor.focus_pos;
        actor_track_player(play, actor, head_rot, torso_rot, focus);
    } else {
        smooth_step_to_s(&mut head_rot[1], if angle_diff < 0 { -0x2000 } else { 0x2000 }, 6, 6200, 0x100);
        smooth_step_to_s(&mut actor.shape_rot.y, yaw, 12, 1000, 100);
        actor.world_rot.y = actor.shape_rot.y;
    }
}

/// The blink the Gerudos share: `blinkTimer` down, 60 to 119 frames again at 0, its last three values
/// the eye.
pub fn blink(play: &mut PlayState, blink_timer: &mut i16, eye_index: &mut i16) {
    // DECR(blinkTimer) == 0.
    if *blink_timer != 0 {
        *blink_timer -= 1;
    }
    if *blink_timer == 0 {
        *blink_timer = play.rand.s16_offset(60, 60);
    }
    *eye_index = if *blink_timer >= 3 { 0 } else { *blink_timer };
}

pub struct EnGe1 {
    pub actor: Actor,
    pub collider: ColliderCylinder,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    anims: Vec<Anim>,
    pub head_rot: [i16; 3],
    /// `unk_2A2`: the torso's turn, set and zeroed each frame (never drawn).
    pub unk_2a2: [i16; 3],
    pub eye_index: i16,
    pub blink_timer: i16,
    pub state_flags: u16,
    pub hairstyle: u8,
    pub cutscene_timer: u8,
    pub animation: Ge1Anim,
    pub action: Action,
    pub anim_func: AnimFunc,
}

impl EnGe1 {
    pub fn ty(&self) -> i16 {
        TYPE.get(self.actor.params)
    }

    fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `Animation_Change(&skelAnime, anim, speed, start, end, ANIMMODE_ONCE, morph)`, from its first
    /// frame to its last (backwards at a negative speed).
    fn change_once(&mut self, anim: Ge1Anim, speed: f32, morph: f32) {
        let a = self.anims[anim as usize].clone();
        let last = a.last_frame();
        let (start, end) = if speed < 0.0 { (last, 0.0) } else { (0.0, last) };
        self.skel.change(a, speed, start, end, ANIMMODE_ONCE, morph);
    }

    /// `EnGe1_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().and_then(|a| {
            (|| -> anyhow::Result<_> { Ok((a.skeleton(OBJECT, SKEL)?, Ge1Anim::ALL.iter().map(|(_, n)| a.animation(OBJECT, n)).collect::<anyhow::Result<Vec<_>>>()?)) })()
                .map_err(|e| log::error!("En_Ge1: {e:#}"))
                .ok()
        });
        let Some((skeleton, anims)) = loaded else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        actor.shape_init(0.0, ShadowDraw::Circle, 30.0);
        let mut skel = SkelAnimeStd::init_flex(GERUDO_WHITE_LIMB_MAX - 1, Some(anims[Ge1Anim::Idle as usize].clone()));
        skel.play_once(anims[Ge1Anim::Idle as usize].clone());
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.target_mode = ATTENTION_RANGE_6;
        actor.scale = Vec3::splat(0.01);
        actor.culling_volume_distance = if play.scene_id == SCENE_GERUDO_VALLEY { 1000.0 } else { 1200.0 };
        let mut this = EnGe1 {
            actor,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            skel,
            skeleton,
            anims,
            head_rot: [0; 3],
            unk_2a2: [0; 3],
            eye_index: 0,
            blink_timer: 0,
            state_flags: 0,
            hairstyle: GE1_HAIR_BOB,
            cutscene_timer: 0,
            animation: Ge1Anim::Idle,
            action: Action::WaitDoNothing,
            anim_func: AnimFunc::CueUpAnimation,
        };
        let rescued = carpenters_all_rescued(play);
        match this.ty() {
            GE1_TYPE_GATE_GUARD => {
                this.hairstyle = GE1_HAIR_SPIKY;
                this.action = Action::GetReaction_GateGuard;
            }
            GE1_TYPE_GATE_OPERATOR => {
                this.hairstyle = GE1_HAIR_STRAIGHT;
                this.action = if rescued { Action::CheckGate_GateOp } else { Action::WatchForPlayerFrontOnly };
            }
            GE1_TYPE_NORMAL => {
                this.hairstyle = GE1_HAIR_STRAIGHT;
                this.action = if rescued { Action::SetNormalText } else { Action::WatchForAndSensePlayer };
            }
            GE1_TYPE_VALLEY_FLOOR => {
                if play.save.adult {
                    this.actor.kill();
                    return Box::new(this);
                }
                this.action = Action::GetReaction_ValleyFloor;
            }
            GE1_TYPE_HORSEBACK_ARCHERY => {
                if play.save.inv_content(ITEM_BOW) == ITEM_NONE {
                    this.actor.kill();
                    return Box::new(this);
                }
                this.actor.target_mode = ATTENTION_RANGE_3;
                this.action = if play.save.get_event_inf(EVENTINF_HORSES_08) {
                    Action::TalkAfterGame_Archery
                } else if rescued {
                    Action::Wait_Archery
                } else {
                    Action::WatchForPlayerFrontOnly
                };
            }
            GE1_TYPE_TRAINING_GROUNDS_GUARD => {
                this.hairstyle = GE1_HAIR_STRAIGHT;
                this.action = if rescued { Action::CheckForCard_GTGGuard } else { Action::WatchForPlayerFrontOnly };
            }
            // (Any other type has no actionFunc: the game would crash.)
            other => log::error!("En_Ge1: type {other:#x}"),
        }
        Box::new(this)
    }

    /// `EnGe1_SetTalkAction`: `text_id` offered within `range`; talked to, `action` and the idle
    /// animation once more, without her fidgeting's restart. Whether he talked.
    fn set_talk_action(&mut self, play: &mut PlayState, text_id: u16, range: f32, action: Action) -> bool {
        if process_talk_request(&mut self.actor) {
            self.action = action;
            self.anim_func = AnimFunc::StopFidget;
            self.state_flags &= !GE1_STATE_IDLE_ANIM;
            self.animation = Ge1Anim::Idle;
            self.change_once(Ge1Anim::Idle, 1.0, -8.0);
            return true;
        }
        self.actor.text_id = text_id;
        if self.actor.xz_dist_to_player < range {
            let a = self.actor.clone();
            offer_talk(play, &a, range);
        }
        false
    }

    /// `EnGe1_SetAnimationIdle`: the idle animation backwards.
    fn set_animation_idle(&mut self) {
        self.change_once(Ge1Anim::Idle, -1.0, 8.0);
        self.animation = Ge1Anim::Idle;
        self.anim_func = AnimFunc::CueUpAnimation;
    }

    /// Clapping (`EnGe1_SetupOpen_GTGGuard`, `EnGe1_SetupOpenGate_GateOp`).
    fn clap(&mut self, action: Action) {
        self.action = action;
        self.change_once(Ge1Anim::Clap, 1.0, -3.0);
        self.animation = Ge1Anim::Clap;
        self.anim_func = AnimFunc::StopFidget;
        self.state_flags &= !GE1_STATE_IDLE_ANIM;
    }

    /// The text read to its end (`TEXT_STATE_EVENT`) and A pressed.
    fn event_advanced(play: &mut PlayState) -> bool {
        play.message_state() == TEXT_STATE_EVENT && play.message_should_advance()
    }

    /// `EnGe1_KickPlayer`: 30 frames on, Link thrown out.
    fn kick_player(&mut self, play: &mut PlayState) {
        self.state_flags |= GE1_STATE_TALKING;
        if self.cutscene_timer > 0 {
            self.cutscene_timer -= 1;
        } else {
            send_captured_player(play);
        }
    }

    /// `EnGe1_SpotPlayer`: caught.
    fn spot_player(&mut self, play: &mut PlayState) {
        self.cutscene_timer = 30;
        self.action = Action::KickPlayer;
        play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_95);
        play.audio.play_sfx_centered(NA_SE_SY_FOUND);
        play.start_textbox(0x6000, play.cur_actor);
    }

    /// Hit: caught too. Then hittable (`EnGe1_WatchForPlayerFrontOnly`'s and
    /// `EnGe1_WatchForAndSensePlayer`'s end).
    fn watch_for_hits(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            self.spot_player(play);
        }
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
    }

    fn angle_to_player(&self) -> i32 {
        abs_i(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y))
    }

    /// `EnGe1_WatchForPlayerFrontOnly`.
    fn watch_for_player_front_only(&mut self, play: &mut PlayState) {
        if self.angle_to_player() <= 0x4300 && self.actor.xz_dist_to_player < 100.0 {
            self.spot_player(play);
        }
        self.watch_for_hits(play);
    }

    /// `EnGe1_WatchForAndSensePlayer`.
    fn watch_for_and_sense_player(&mut self, play: &mut PlayState) {
        if self.actor.xz_dist_to_player < 50.0 || (self.angle_to_player() <= 0x4300 && self.actor.xz_dist_to_player < 400.0) {
            self.spot_player(play);
        }
        self.watch_for_hits(play);
    }

    /// `EnGe1_ChooseActionFromTextId`.
    fn choose_action_from_text_id(&mut self, play: &mut PlayState) {
        self.state_flags |= GE1_STATE_TALKING;
        if textbox_is_closing(play) {
            self.action = match self.actor.text_id {
                0x6001 => Action::SetNormalText,
                0x6018 => Action::CheckGate_GateOp,
                // (0x6019, 0x601A, and the default.)
                _ => Action::GetReaction_ValleyFloor,
            };
        }
    }

    /// `EnGe1_GetReaction_ValleyFloor`.
    fn get_reaction_valley_floor(&mut self, play: &mut PlayState) {
        let text_id = match mask_reaction_get_text_id(play) {
            0 => 0x6019,
            t => t,
        };
        self.set_talk_action(play, text_id, 100.0, Action::ChooseActionFromTextId);
    }

    /// `EnGe1_WaitTillOpened_GTGGuard`, `EnGe1_WaitUntilGateOpened_GateOp`: 50 frames after the switch,
    /// then `next`.
    fn wait_till_opened(&mut self, next: Action) {
        if self.cutscene_timer > 0 {
            self.cutscene_timer -= 1;
        } else {
            self.set_animation_idle();
            self.action = next;
        }
        self.state_flags |= GE1_STATE_STOP_FIDGET;
    }

    /// `EnGe1_Open_GTGGuard`, `EnGe1_OpenGate_GateOp`: two claps, then the switch.
    fn open(&mut self, play: &mut PlayState, next: Action) {
        if self.state_flags & GE1_STATE_IDLE_ANIM != 0 {
            self.action = next;
            play.flags.set_switch(self.switch_flag());
            self.cutscene_timer = 50;
            message_close_textbox(play);
        } else if self.skel.cur_frame == 15.0 || self.skel.cur_frame == 19.0 {
            audio_play_actor_sfx2(play, NA_SE_IT_HAND_CLAP);
        }
    }

    /// `EnGe1_RefuseEntryTooPoor_GTGGuard`.
    fn refuse_entry_too_poor(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_CLOSING {
            self.action = Action::CheckForCard_GTGGuard;
            self.set_animation_idle();
        }
    }

    /// `EnGe1_OfferOpen_GTGGuard`: 10 rupees a try.
    fn offer_open(&mut self, play: &mut PlayState) {
        self.state_flags |= GE1_STATE_TALKING;
        if play.message_state() == TEXT_STATE_CHOICE && play.message_should_advance() {
            message_close_textbox(play);
            match play.msg_ctx.choice_index {
                0 if play.save.rupees < 10 => {
                    play.continue_textbox(0x6016);
                    self.action = Action::RefuseEntryTooPoor_GTGGuard;
                }
                0 => {
                    rupees_change_by(&mut play.save, -10);
                    play.continue_textbox(0x6015);
                    self.action = Action::SetupOpen_GTGGuard;
                }
                1 => {
                    self.action = Action::CheckForCard_GTGGuard;
                    self.set_animation_idle();
                }
                _ => {}
            }
        }
    }

    /// The text closed: `next`, idle (`EnGe1_RefuseOpenNoCard_GTGGuard`, `EnGe1_Talk_GateGuard`,
    /// `EnGe1_TalkNoHorse_Archery`; without the turn to him, `EnGe1_SetupWait_Archery`).
    fn idle_when_closed(&mut self, play: &PlayState, next: Action) {
        if textbox_is_closing(play) {
            self.action = next;
            self.set_animation_idle();
        }
    }

    /// `EnGe1_CheckForCard_GTGGuard`.
    fn check_for_card(&mut self, play: &mut PlayState) {
        if play.save.check_quest_item(QUEST_GERUDOS_CARD) {
            self.set_talk_action(play, 0x6014, 100.0, Action::OfferOpen_GTGGuard);
        } else {
            // @bug (game): not reached: the last carpenter's rescue, without which she catches him, gives
            // the card.
            self.set_talk_action(play, 0x6013, 100.0, Action::RefuseOpenNoCard_GTGGuard);
        }
    }

    /// `EnGe1_CheckGate_GateOp`.
    fn check_gate(&mut self, play: &mut PlayState) {
        if play.flags.get_switch(self.switch_flag()) {
            self.set_talk_action(play, 0x6018, 100.0, Action::WaitGateOpen_GateOp);
        } else {
            self.set_talk_action(play, 0x6017, 100.0, Action::SetupOpenGate_GateOp);
        }
    }

    /// `EnGe1_GetReaction_GateGuard`.
    fn get_reaction_gate_guard(&mut self, play: &mut PlayState) {
        let text_id = match mask_reaction_get_text_id(play) {
            0 => 0x6069,
            t => t,
        };
        if self.set_talk_action(play, text_id, 100.0, Action::Talk_GateGuard) {
            self.anim_func = AnimFunc::CueUpAnimation;
            self.animation = Ge1Anim::Dismissive;
            self.change_once(Ge1Anim::Dismissive, 1.0, -8.0);
        }
    }

    /// The archery's prize: the next quiver, or a piece of heart.
    fn offer_prize(&self, play: &mut PlayState) {
        let get_item_id = if self.state_flags & GE1_STATE_GIVE_QUIVER != 0 {
            match play.save.cur_upg_value(UPG_QUIVER) {
                1 => GI_QUIVER_40,
                2 => GI_QUIVER_50,
                // @bug (game): `getItemId` isn't set: what the stack held is offered. Here nothing.
                n => {
                    log::warn!("En_Ge1: a quiver won with quiver {n}: the C offers an uninitialised item");
                    return;
                }
            }
        } else {
            GI_HEART_PIECE
        };
        offer_get_item_range(play, &self.actor, get_item_id, 10000.0, 50.0);
    }

    /// `EnGe1_WaitTillItemGiven_Archery`.
    fn wait_till_item_given(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.action = Action::SetupWait_Archery;
            if self.state_flags & GE1_STATE_GIVE_QUIVER != 0 {
                play.save.set_item_get_inf(ITEMGETINF_0F);
            } else {
                play.save.set_inf_table(INFTABLE_190);
            }
        } else {
            self.offer_prize(play);
        }
    }

    /// `EnGe1_BeginGiveItem_Archery`.
    fn begin_give_item(&mut self, play: &mut PlayState) {
        if textbox_is_closing(play) {
            self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
            self.action = Action::WaitTillItemGiven_Archery;
        }
        self.offer_prize(play);
    }

    /// `EnGe1_TalkWinPrize_Archery`.
    fn talk_win_prize(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.action = Action::BeginGiveItem_Archery;
            self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
        } else {
            let a = self.actor.clone();
            offer_talk(play, &a, 200.0);
        }
    }

    /// `EnGe1_TalkTooPoor_Archery`, `EnGe1_WaitGateOpen_GateOp`: closed at the text's end, `next`.
    fn close_at_end(&mut self, play: &mut PlayState, next: Action) {
        if Self::event_advanced(play) {
            message_close_textbox(play);
            self.action = next;
            self.set_animation_idle();
        }
    }

    /// `EnGe1_BeginGame_Archery`: 20 rupees, and the fortress's cutscene layer for the ride.
    fn begin_game(&mut self, play: &mut PlayState) {
        if !(play.message_state() == TEXT_STATE_CHOICE && play.message_should_advance()) {
            return;
        }
        self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
        match play.msg_ctx.choice_index {
            0 if play.save.rupees < 20 => {
                play.continue_textbox(0x85);
                self.action = Action::TalkTooPoor_Archery;
            }
            0 => {
                rupees_change_by(&mut play.save, -20);
                play.transition.next_entrance_index = ENTR_GERUDOS_FORTRESS_0;
                play.save.next_cutscene_index = CS_INDEX_0;
                play.transition.ty = trans_type_circle(TCA_STARBURST, TCC_BLACK, TCS_FAST);
                play.transition.trigger = TRANS_TRIGGER_START;
                play.save.set_event_inf(EVENTINF_HORSES_08);
                play.save.set_event_chk_inf(EVENTCHKINF_68);
                if player(play).is_none_or(|p| p.state1 & STATE1_23 == 0) {
                    play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_1);
                } else if let Some(h) = play.player {
                    let horse = play.actors.actor(h).cloned().and_then(|a| actor_find_nearby(play, &a, Some(h), ACTOR_EN_HORSE, ACTORCAT_BG, 1200.0));
                    for h in [Some(h), horse].into_iter().flatten() {
                        if let Some(a) = play.actors.actor_mut(h) {
                            a.freeze_timer = 1200;
                        }
                    }
                }
                self.action = Action::WaitDoNothing;
            }
            1 => {
                self.action = Action::Wait_Archery;
                message_close_textbox(play);
            }
            _ => {}
        }
    }

    /// `EnGe1_TalkOfferPlay_Archery`.
    fn talk_offer_play(&mut self, play: &mut PlayState) {
        if Self::event_advanced(play) {
            play.continue_textbox(0x6041);
            self.action = Action::BeginGame_Archery;
        }
    }

    /// `EnGe1_TalkNoPrize_Archery`.
    fn talk_no_prize(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.action = Action::TalkOfferPlay_Archery;
        } else {
            let a = self.actor.clone();
            offer_talk(play, &a, 300.0);
        }
    }

    /// `EnGe1_TalkAfterGame_Archery`: the ride over: its score kept and judged.
    fn talk_after_game(&mut self, play: &mut PlayState) {
        play.save.clear_event_inf(EVENTINF_HORSES_08);
        self.actor.flags |= ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
        let score = play.save.minigame_score as i32;
        let high = &mut play.save.high_scores[HS_HBA as usize];
        *high = (*high).max(score);
        (self.actor.text_id, self.action) = if score < 1000 {
            (0x6045, Action::TalkNoPrize_Archery)
        } else if !play.save.get_inf_table(INFTABLE_190) {
            self.state_flags &= !GE1_STATE_GIVE_QUIVER;
            (0x6046, Action::TalkWinPrize_Archery)
        } else if score < 1500 || play.save.get_item_get_inf(ITEMGETINF_0F) {
            (0x6047, Action::TalkNoPrize_Archery)
        } else {
            self.state_flags |= GE1_STATE_GIVE_QUIVER;
            (0x6044, Action::TalkWinPrize_Archery)
        };
    }

    /// `EnGe1_Wait_Archery`.
    fn wait_archery(&mut self, play: &mut PlayState) {
        if player(play).is_none_or(|p| p.state1 & STATE1_23 == 0) {
            self.set_talk_action(play, 0x603F, 100.0, Action::TalkNoHorse_Archery);
        } else {
            let text_id = if play.save.get_event_chk_inf(EVENTCHKINF_68) {
                if play.save.get_inf_table(INFTABLE_190) { 0x6042 } else { 0x6043 }
            } else {
                0x6040
            };
            self.set_talk_action(play, text_id, 200.0, Action::TalkOfferPlay_Archery);
        }
    }

    /// `EnGe1_LookAtPlayer`.
    fn look_at_player(&mut self, play: &PlayState) {
        if self.angle_to_player() <= 0x4300 && self.actor.xz_dist_to_player < 100.0 {
            let focus = self.actor.focus_pos;
            actor_track_player(play, &mut self.actor, &mut self.head_rot, &mut self.unk_2a2, focus);
        } else {
            smooth_step_to_s(&mut self.head_rot[0], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.head_rot[1], 0, 6, 6200, 100);
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WatchForPlayerFrontOnly => self.watch_for_player_front_only(play),
            Action::KickPlayer => self.kick_player(play),
            Action::ChooseActionFromTextId => self.choose_action_from_text_id(play),
            Action::SetNormalText => {
                self.set_talk_action(play, 0x6001, 100.0, Action::ChooseActionFromTextId);
            }
            Action::WatchForAndSensePlayer => self.watch_for_and_sense_player(play),
            Action::GetReaction_ValleyFloor => self.get_reaction_valley_floor(play),
            Action::WaitTillOpened_GTGGuard => self.wait_till_opened(Action::SetNormalText),
            Action::Open_GTGGuard => self.open(play, Action::WaitTillOpened_GTGGuard),
            Action::SetupOpen_GTGGuard => {
                if Self::event_advanced(play) {
                    self.clap(Action::Open_GTGGuard);
                }
            }
            Action::RefuseEntryTooPoor_GTGGuard => self.refuse_entry_too_poor(play),
            Action::OfferOpen_GTGGuard => self.offer_open(play),
            Action::RefuseOpenNoCard_GTGGuard => {
                self.state_flags |= GE1_STATE_TALKING;
                self.idle_when_closed(play, Action::CheckForCard_GTGGuard);
            }
            Action::CheckForCard_GTGGuard => self.check_for_card(play),
            Action::WaitGateOpen_GateOp => {
                self.state_flags |= GE1_STATE_TALKING;
                self.close_at_end(play, Action::CheckGate_GateOp);
            }
            Action::WaitUntilGateOpened_GateOp => self.wait_till_opened(Action::CheckGate_GateOp),
            Action::OpenGate_GateOp => self.open(play, Action::WaitUntilGateOpened_GateOp),
            Action::SetupOpenGate_GateOp => {
                self.state_flags |= GE1_STATE_TALKING;
                if Self::event_advanced(play) {
                    self.clap(Action::OpenGate_GateOp);
                }
            }
            Action::CheckGate_GateOp => self.check_gate(play),
            Action::Talk_GateGuard => {
                self.state_flags |= GE1_STATE_TALKING;
                self.idle_when_closed(play, Action::GetReaction_GateGuard);
            }
            Action::GetReaction_GateGuard => self.get_reaction_gate_guard(play),
            Action::SetupWait_Archery => self.idle_when_closed(play, Action::Wait_Archery),
            Action::WaitTillItemGiven_Archery => self.wait_till_item_given(play),
            Action::BeginGiveItem_Archery => self.begin_give_item(play),
            Action::TalkWinPrize_Archery => self.talk_win_prize(play),
            Action::TalkTooPoor_Archery => self.close_at_end(play, Action::Wait_Archery),
            Action::WaitDoNothing => {}
            Action::BeginGame_Archery => self.begin_game(play),
            Action::TalkOfferPlay_Archery => self.talk_offer_play(play),
            Action::TalkNoPrize_Archery => self.talk_no_prize(play),
            Action::TalkAfterGame_Archery => self.talk_after_game(play),
            Action::TalkNoHorse_Archery => {
                self.state_flags |= GE1_STATE_TALKING;
                self.idle_when_closed(play, Action::Wait_Archery);
            }
            Action::Wait_Archery => self.wait_archery(play),
        }
    }

    /// `EnGe1_OverrideLimbDraw`'s turns, at frame `frames` (`play->state.frames`, which here is
    /// `gameplayFrames`). @bug (game): `GE1_STATE_STOP_FIDGET` skips only the first limb drawn, which
    /// takes it off: the torso and the forearms always sway.
    fn override_limb(limb: usize, rot: &mut [i16; 3], head_rot: [i16; 3], frames: u32) {
        if limb == GERUDO_WHITE_LIMB_HEAD {
            rot[0] = rot[0].wrapping_add(head_rot[1]);
            rot[2] = rot[2].wrapping_add(head_rot[0]);
        }
        if matches!(limb, GERUDO_WHITE_LIMB_TORSO | GERUDO_WHITE_LIMB_L_FOREARM | GERUDO_WHITE_LIMB_R_FOREARM) {
            fidget(limb as u32, rot, frames);
        }
    }
}

/// A limb's sway (`FIDGET_*`), as the draws write it out.
pub fn fidget(limb: u32, rot: &mut [i16; 3], frames: u32) {
    let angle = |freq: u32| frames.wrapping_mul(limb * FIDGET_FREQ_LIMB + freq) as i16;
    rot[1] = (rot[1] as f32 + sin_s(angle(FIDGET_FREQ_Y)) * FIDGET_AMPLITUDE) as i32 as i16;
    rot[2] = (rot[2] as f32 + cos_s(angle(FIDGET_FREQ_Z)) * FIDGET_AMPLITUDE) as i32 as i16;
}

impl ActorImpl for EnGe1 {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnGe1_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 40.0, 25.0, 40.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        match self.anim_func {
            AnimFunc::CueUpAnimation => {
                if self.skel.update() {
                    let a = self.anims[self.animation as usize].clone();
                    self.skel.play_once(a);
                }
            }
            AnimFunc::StopFidget => {
                if self.state_flags & GE1_STATE_IDLE_ANIM == 0 {
                    if self.skel.update() {
                        self.state_flags |= GE1_STATE_IDLE_ANIM;
                    }
                    self.state_flags |= GE1_STATE_STOP_FIDGET;
                }
            }
        }
        self.run_action(play);
        if self.state_flags & GE1_STATE_TALKING != 0 {
            turn_to_face_player(play, &mut self.actor, &mut self.head_rot, &mut self.unk_2a2);
            self.state_flags &= !GE1_STATE_TALKING;
        } else {
            self.look_at_player(play);
        }
        self.unk_2a2 = [0; 3];
        blink(play, &mut self.blink_timer, &mut self.eye_index);
    }

    /// `EnGe1_Draw`'s changes to the actor: the focus on her head, `GE1_STATE_STOP_FIDGET` taken off.
    fn draw_update(&mut self, play: &mut PlayState) {
        self.state_flags &= !GE1_STATE_STOP_FIDGET;
        let m = actor_draw_matrix(&RenderState::of(&self.actor));
        let (head_rot, frames) = (self.head_rot, play.gameplay_frames);
        let bones = draw_opa_pose(
            &self.skeleton,
            &self.skel.joint_table,
            |limb, _, rot| {
                Self::override_limb(limb, rot, head_rot, frames);
                LimbDraw::Default(Mat4::IDENTITY)
            },
            |_, _| {},
        );
        if let Some(head) = bones.get(GERUDO_WHITE_LIMB_HEAD - 1) {
            self.actor.focus_pos = (m * *head).transform_point3(D_80A327A8);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = self.head_rot.to_vec();
        rs.switches = vec![self.eye_index as u32, self.hairstyle as u32];
        rs
    }

    /// `EnGe1_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let (&[x, y, z], &[eye, hair]) = (rs.angles.as_slice(), rs.switches.as_slice()) else { return };
        let frames = play.gameplay_frames;
        let bones = self.skeleton.pose_override(&joints.rot, |limb, _, rot| {
            Self::override_limb(limb, rot, [x, y, z], frames);
            Mat4::IDENTITY
        });
        let m = actor_draw_matrix(rs);
        let head = bones.get(GERUDO_WHITE_LIMB_HEAD - 1).copied();
        let eye = (eye as usize).min(EYE_TEXTURES.len() - 1);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(eye))), transform: m, bones, params: Default::default() });
        // EnGe1_PostLimbDraw: the hair on the head.
        if let Some(head) = head {
            out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&hair_bake_name(hair as usize))), m * head));
        }
    }

    /// `EnGe1_Destroy`: `Collider_DestroyCylinder`.
    fn destroy(&mut self, _play: &mut PlayState) {}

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
