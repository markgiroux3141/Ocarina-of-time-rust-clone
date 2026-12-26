//! `En_Ko` (`ovl_En_Ko/z_en_ko.c`): the Kokiri children, and Fado.
//!
//! A child waits for its objects (the skeleton of `object_km1` for a boy or `object_kw1` for a
//! girl, Fado's head in `object_fa`, and the animations in `object_os_anime`), then stands and
//! plays the animation its type and the story's progress pick (`sOsAnimeLookup`), turns its
//! head and torso to Link (`Npc_TrackPoint`), blinks, and offers to talk. In Kokiri Forest and
//! the Lost Woods it fades out beyond `appearDist` of Link (`func_80A98DB4`), and then can't be
//! targeted. Child 3 guards the way to the Lost Woods until Link has the Kokiri Emerald
//! (`func_80A995CC`).
//!
//! Drawn as `EnKo_Draw` does: the skeleton with the tunic and boots colours on segments 8 and 9,
//! the eyes on 0x0A, opaque at full alpha (`func_80034BA0`) and translucent while fading
//! (`func_80034CC4`), from meshes baked per head, eye and pass (docs/adr/0012-actor-bakes.md).
//!
//! Talking (`Npc_UpdateTalking`): the child's text for the story's progress (`EnKo_GetTextId`), and
//! the conversation's state each frame (`EnKo_UpdateTalkState`): the flag a text sets once it's been
//! read, and the answers to its questions.
//!
//! Child 3, with the emerald, stands at its path's last point (`Path_CopyLastPoint`, GAME-06
//! milestone 2). Each child has a fairy (`En_Elf`, `FAIRY_KOKIRI`).
//!
//! Fado in the Lost Woods, for adult Link with the Odd Potion (GAME-20, BACKLOG #96): shown it she
//! asks for it (0x10B7, 0x10B8 once asked), and for a yes gives the Poacher's Saw
//! (`func_80A99504`), laughing over her last line (0x10B9, `func_80A99438`).
//!
//! Params: `ENKO_TYPE` bits 0 to 7 (the child: `ENKO_TYPE_CHILD_0` to `_11`, 5 the shop's awning
//! one, `ENKO_TYPE_CHILD_FADO` 12; 13 and up killed; with the scene it also says where the child
//! is at each point of the story, `EnKo_CanSpawn`); `ENKO_PATH` bits 8 to 15 (`Path_GetByIndex`,
//! 0xFF none: child 3's path, at whose last point it stands once Link has the Kokiri Emerald; the
//! others' unused). `shape.rot.z` (child 7): 1 there only for adult Link before the Forest
//! Medallion, 0 only otherwise (others killed).
//! Flags: reads EVENTCHKINF_OBTAINED_ZELDAS_LETTER (the story's progress); reads INFTABLE_1E,
//! INFTABLE_22, INFTABLE_24, INFTABLE_26, INFTABLE_28, INFTABLE_41, INFTABLE_47, INFTABLE_51,
//! INFTABLE_59, INFTABLE_61 and INFTABLE_B7 (a child's first text read: the second one) and sets
//! each once its text is read; Fado's saw trade reads and sets INFTABLE_BC (asked for
//! the potion) and sets ITEMGETINF_31 (the saw given).

use std::sync::Arc;

use crate::npc_util::set_player_text;
use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey, SegmentValues};
use eng_math::{binang_to_rad, cos_s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, ObjectNeed, Source, TextLine};
use oot_game::{event_chk_inf, inf_table, item_get_inf};
use oot_game::collision_check::*;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::item::ITEM_POCKET_EGG;
use oot_game::npc::{NpcTrack, actor_update_fidget_tables, get_player_exchange_item_id, track_point};
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::save::{EVENTCHKINF_OBTAINED_ZELDAS_LETTER, QUEST_KOKIRI_EMERALD, QUEST_MEDALLION_FOREST};
use oot_game::skelanime_std::*;

pub const ACTOR_EN_KO: i16 = 0x0163;
/// `ACTOR_EN_ELF`: the child's fairy (params 3).
const ACTOR_EN_ELF: i16 = 0x0018;

/// `En_Ko_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_KO, name: "En_Ko", category: ACTORCAT_NPC, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: "gameplay_keep", schema: &SCHEMA };

/// `ENKO_TYPE`: `PARAMS_GET_S(this->actor.params, 0, 8)`.
pub const TYPE: Field = Field::params(
    "ENKO_TYPE",
    0,
    8,
    Kind::Named(&[
        (0, "ENKO_TYPE_CHILD_0"),
        (1, "ENKO_TYPE_CHILD_1"),
        (2, "ENKO_TYPE_CHILD_2"),
        (3, "ENKO_TYPE_CHILD_3"),
        (4, "ENKO_TYPE_CHILD_4"),
        (5, "ENKO_TYPE_CHILD_5"),
        (6, "ENKO_TYPE_CHILD_6"),
        (7, "ENKO_TYPE_CHILD_7"),
        (8, "ENKO_TYPE_CHILD_8"),
        (9, "ENKO_TYPE_CHILD_9"),
        (10, "ENKO_TYPE_CHILD_10"),
        (11, "ENKO_TYPE_CHILD_11"),
        (12, "ENKO_TYPE_CHILD_FADO"),
    ]),
    "which Kokiri: their look, texts and where they are in the story",
);
/// `ENKO_PATH`: `PARAMS_GET_S(this->actor.params, 8, 8)`, child 3's.
pub const PATH: Field =
    Field::params("ENKO_PATH", 8, 8, Kind::PathIndex, "child 3's path: with the Kokiri Emerald it stands at its last point (0xFF: none)").when("ENKO_TYPE", &[3]);
/// `ENKO_PATH` for the others: read (`Path_GetByIndex`), never used.
pub const PATH_UNUSED: Field = Field::params("ENKO_PATH (not child 3)", 8, 8, Kind::Unused, "read as the path, used by child 3 only; 0xFF in the data (0xD3 once)")
    .when("ENKO_TYPE", &[0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
/// `this->actor.shape.rot.z`, child 7's: when it's there.
pub const ROT_Z: Field = Field::rot(
    "shape.rot.z",
    Source::RotZ,
    0,
    16,
    Kind::Named(&[(0, "child Link, or adult Link with the Forest Medallion"), (1, "adult Link before the Forest Medallion"), (2, "never (killed)")]),
    "child 7: when it's there",
)
.when("ENKO_TYPE", &[7]);

/// En_Ko's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, PATH, PATH_UNUSED, ROT_Z],
    flags: &[
        FlagUse::new(event_chk_inf!(EVENTCHKINF_OBTAINED_ZELDAS_LETTER)).reads().note("the story's progress: the texts, the animations"),
        FlagUse::new(inf_table!(INFTABLE_1E)).reads().sets().note("child 1's first text read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_22)).reads().sets().note("child 3's first text read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_24)).reads().sets().note("child 4's first text read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_26)).reads().sets().note("child 5's first text read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_28)).reads().sets().note("child 6's first text read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_41)).reads().sets().note("child 0's first text to adult Link read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_47)).reads().sets().note("child 2's first text to adult Link read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_51)).reads().sets().note("child 6's first text to adult Link read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_59)).reads().sets().note("child 8's first text to adult Link read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_61)).reads().sets().note("child 11's first text to adult Link read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_B7)).reads().sets().note("Fado's first text read").indirect("set from EnKo_UpdateTalkState's text table"),
        FlagUse::new(inf_table!(INFTABLE_BC)).reads().sets().note("Fado's saw trade: the Odd Potion shown and answered for"),
        FlagUse::new(item_get_inf!(ITEMGETINF_31)).sets().note("Fado's saw given"),
    ],
    todo: false,
    // `EnKo_IsOsAnimeAvailable` and `EnKo_AreObjectsAvailable`: `OBJECT_OS_ANIME`, then
    // `sSkeleton[]` (legs, body) and `sHead[]` by `sModelInfo[ENKO_TYPE]`; without any of them
    // `EnKo_Init` kills the child
    objects: &[
        ObjectNeed::new("object_os_anime").note("its animations"),
        ObjectNeed::new("object_km1").when("ENKO_TYPE", &[0, 2, 3, 4, 7, 8, 11]).note("a boy's skeleton and head"),
        ObjectNeed::new("object_kw1").when("ENKO_TYPE", &[1, 5, 6, 9, 10, 12]).note("a girl's skeleton (and head, but Fado's)"),
        ObjectNeed::new("object_fa").when("ENKO_TYPE", &[12]).note("Fado's head"),
    ],
    // `EnKo_GetTextIdChild`, then `EnKo_GetTextIdAdult`, by type; the questions' answers
    // (`EnKo_UpdateTalkState`) after them. A mask's text (`MASK_REACTION_SET_KOKIRI_1`,
    // `_2`, `_FADO`) comes first.
    texts: &[
        TextLine::new(0x10DA).when("ENKO_TYPE", &[12]).cond("Link a child, after Zelda's Letter").note("equip the right gear for the Lost Woods"),
        TextLine::new(0x10D9).when("ENKO_TYPE", &[12]).cond("Link a child, with the Kokiri Emerald").note("what did you do to the Deku Tree?"),
        TextLine::new(0x10D8).when("ENKO_TYPE", &[12]).cond("Link a child, once she's been talked to").note("look around with C-Up"),
        TextLine::new(0x10D7).when("ENKO_TYPE", &[12]).cond("Link a child, the first time").note("you came all the way up here"),
        TextLine::new(0x1025).when("ENKO_TYPE", &[0]).cond("Link a child, after Zelda's Letter").note("aiming the Slingshot"),
        TextLine::new(0x1042).when("ENKO_TYPE", &[0]).cond("Link a child, with the Kokiri Emerald").note("Mido is very upset"),
        TextLine::new(0x1004).when("ENKO_TYPE", &[0]).cond("Link a child").note("pick up the stones with A"),
        TextLine::new(0x1023).when("ENKO_TYPE", &[1]).cond("Link a child, after Zelda's Letter").note("Saria waits at the usual spot"),
        TextLine::new(0x1043).when("ENKO_TYPE", &[1]).cond("Link a child, with the Kokiri Emerald").note("where are you going?"),
        TextLine::new(0x1006).when("ENKO_TYPE", &[1]).cond("Link a child, once she's been talked to").note("the Deku Tree gave life to the forest"),
        TextLine::new(0x1005).when("ENKO_TYPE", &[1]).cond("Link a child, the first time").note("you have a fairy now"),
        TextLine::new(0x1022).when("ENKO_TYPE", &[2]).cond("Link a child, after Zelda's Letter").note("rolling as you land"),
        TextLine::new(0x1007).when("ENKO_TYPE", &[2]).cond("Link a child").note("jumping sideways and backflips"),
        TextLine::new(0x1021).when("ENKO_TYPE", &[3]).cond("Link a child, after Zelda's Letter").note("you didn't leave the forest?"),
        TextLine::new(0x1044).when("ENKO_TYPE", &[3]).cond("Link a child, with the Kokiri Emerald").note("Kokiri die if they leave the forest"),
        TextLine::new(0x1009).when("ENKO_TYPE", &[3]).cond("Link a child, once he's been talked to").note("a Kokiri who leaves the woods dies"),
        TextLine::new(0x1008).when("ENKO_TYPE", &[3]).cond("Link a child, the first time").note("you're not allowed to leave"),
        TextLine::new(0x1097).when("ENKO_TYPE", &[4]).cond("Link a child, after Zelda's Letter").note("can you do a backflip?"),
        TextLine::new(0x1042).when("ENKO_TYPE", &[4]).cond("Link a child, with the Kokiri Emerald").note("Mido is very upset"),
        TextLine::new(0x100B).when("ENKO_TYPE", &[4]).cond("Link a child, once he's been talked to").note("help me cut the grass"),
        TextLine::new(0x100A).when("ENKO_TYPE", &[4]).cond("Link a child, the first time").note("Mido made me cut Saria's grass"),
        TextLine::new(0x10B0).when("ENKO_TYPE", &[5]).cond("Link a child, after Zelda's Letter").note("Mido might know where Saria is"),
        TextLine::new(0x1043).when("ENKO_TYPE", &[5]).cond("Link a child, with the Kokiri Emerald").note("where are you going?"),
        TextLine::new(0x100D).when("ENKO_TYPE", &[5]).cond("Link a child, once she's been talked to").note("looking and Z Targeting"),
        TextLine::new(0x100C).when("ENKO_TYPE", &[5]).cond("Link a child, the first time").note("that's how you use a fairy"),
        TextLine::new(0x10B5).when("ENKO_TYPE", &[6]).cond("Link a child, after Zelda's Letter").note("did Saria find you?"),
        TextLine::new(0x1043).when("ENKO_TYPE", &[6]).cond("Link a child, with the Kokiri Emerald").note("where are you going?"),
        TextLine::new(0x1019).when("ENKO_TYPE", &[6]).cond("Link a child, once she's been talked to").note("the Forest Training Center"),
        TextLine::new(0x100E).when("ENKO_TYPE", &[6]).cond("Link a child, the first time").note("a fairy finally came to you"),
        TextLine::new(0x1035).when("ENKO_TYPE", &[7]).cond("Link a child").note("the icons: yellow or blue?"),
        TextLine::new(0x1036).when("ENKO_TYPE", &[7]).cond("answered the yellow icons").note("the C icons"),
        TextLine::new(0x1037).when("ENKO_TYPE", &[7]).cond("answered the blue icon").note("the Action Icon"),
        TextLine::new(0x1038).when("ENKO_TYPE", &[8]).cond("Link a child").note("the map, items, or don't ask?"),
        TextLine::new(0x1039).when("ENKO_TYPE", &[8]).cond("answered the map").note("the map"),
        TextLine::new(0x103A).when("ENKO_TYPE", &[8]).cond("answered items").note("the three kinds of items"),
        TextLine::new(0x103B).when("ENKO_TYPE", &[8]).cond("answered don't ask").note("how to save"),
        TextLine::new(0x104B).when("ENKO_TYPE", &[9]).cond("Link a child, with the Kokiri Emerald").note("are you going away?"),
        TextLine::new(0x103C).when("ENKO_TYPE", &[9]).cond("Link a child").note("my sister went shopping"),
        TextLine::new(0x104C).when("ENKO_TYPE", &[10]).cond("Link a child, with the Kokiri Emerald").note("will you come back?"),
        TextLine::new(0x103D).when("ENKO_TYPE", &[10]).cond("Link a child").note("this shop sells what's free in the forest"),
        TextLine::new(0x103E).when("ENKO_TYPE", &[11]).cond("Link a child").note("how to use C-Up?"),
        TextLine::new(0x103F).when("ENKO_TYPE", &[11]).cond("answered Yes").note("C-Up changes the view"),
        TextLine::new(0x1040).when("ENKO_TYPE", &[11]).cond("answered No").note("you'll figure it out"),
        TextLine::new(0x10B9).when("ENKO_TYPE", &[12]).cond("Link an adult").note("are you going to be... too?"),
        TextLine::new(0x10B7).when("ENKO_TYPE", &[12]).cond("in the Lost Woods, shown the Odd Potion the first time").note("that guy isn't here any more; give the medicine back?"),
        TextLine::new(0x10B8).when("ENKO_TYPE", &[12]).cond("in the Lost Woods, shown the Odd Potion again").note("that medicine is made of forest mushrooms: give it back?"),
        TextLine::new(0x10BA).when("ENKO_TYPE", &[12]).cond("answered Yes, before the Poacher's Saw").note("we sell shields, but not swords"),
        TextLine::new(0x10DF).when("ENKO_TYPE", &[12]).cond("in the Lost Woods, with nothing shown").note("that guy isn't here any more"),
        TextLine::new(0x1072).when("ENKO_TYPE", &[0]).cond("Link an adult, with the Forest Medallion").note("teach me some fancy fencing"),
        TextLine::new(0x1056).when("ENKO_TYPE", &[0]).cond("Link an adult, once he's been talked to").note("bored to death in here"),
        TextLine::new(0x1055).when("ENKO_TYPE", &[0]).cond("Link an adult, the first time").note("did the meanies bother you?"),
        TextLine::new(0x1073).when("ENKO_TYPE", &[1]).cond("Link an adult, with the Forest Medallion").note("you look like somebody I've seen"),
        TextLine::new(0x105A).when("ENKO_TYPE", &[1]).cond("Link an adult").note("haven't I seen you before?"),
        TextLine::new(0x1074).when("ENKO_TYPE", &[2]).cond("Link an adult, with the Forest Medallion").note("I want to be like you"),
        TextLine::new(0x105E).when("ENKO_TYPE", &[2]).cond("Link an adult, once he's been talked to").note("we Kokiri won't get bigger"),
        TextLine::new(0x105D).when("ENKO_TYPE", &[2]).cond("Link an adult, the first time").note("it would be awesome to be big"),
        TextLine::new(0x1075).when("ENKO_TYPE", &[3]).cond("Link an adult, with the Forest Medallion").note("will he come back?"),
        TextLine::new(0x105B).when("ENKO_TYPE", &[3]).cond("Link an adult").note("do you know a boy named Link?"),
        TextLine::new(0x1076).when("ENKO_TYPE", &[4]).cond("Link an adult, with the Forest Medallion").note("I feel I've known you a long time"),
        TextLine::new(0x105F).when("ENKO_TYPE", &[4]).cond("Link an adult").note("why is that fairy following you?"),
        TextLine::new(0x1057).when("ENKO_TYPE", &[5]).cond("Link an adult").note("arrows only with a bow"),
        TextLine::new(0x1077).when("ENKO_TYPE", &[6]).cond("Link an adult, with the Forest Medallion").note("the Deku Tree's sprout is growing"),
        TextLine::new(0x1059).when("ENKO_TYPE", &[6]).cond("Link an adult, once she's been talked to").note("maybe we misunderstood"),
        TextLine::new(0x1058).when("ENKO_TYPE", &[6]).cond("Link an adult, the first time").note("have you met a boy named Link?"),
        TextLine::new(0x1079).when("ENKO_TYPE", &[7]).cond("Link an adult, with the Forest Medallion").note("a fair wind has begun to blow"),
        TextLine::new(0x104E).when("ENKO_TYPE", &[7]).cond("Link an adult").note("more meanies since the Deku Tree withered"),
        TextLine::new(0x107A).when("ENKO_TYPE", &[8]).cond("Link an adult, with the Forest Medallion").note("Link will come back"),
        TextLine::new(0x1050).when("ENKO_TYPE", &[8]).cond("Link an adult, once he's been talked to").note("where the Forest Temple is"),
        TextLine::new(0x104F).when("ENKO_TYPE", &[8]).cond("Link an adult, the first time").note("an evil wind from the Forest Temple"),
        TextLine::new(0x107B).when("ENKO_TYPE", &[9]).cond("Link an adult, with the Forest Medallion").note("will Saria come back?"),
        TextLine::new(0x1051).when("ENKO_TYPE", &[9]).cond("Link an adult").note("Saria hasn't come back"),
        TextLine::new(0x107C).when("ENKO_TYPE", &[10]).cond("Link an adult, with the Forest Medallion").note("Link will return someday"),
        TextLine::new(0x1052).when("ENKO_TYPE", &[10]).cond("Link an adult").note("you can't use a Deku Shield"),
        TextLine::new(0x107C).when("ENKO_TYPE", &[11]).cond("Link an adult, with the Forest Medallion").note("Link will return someday"),
        TextLine::new(0x1054).when("ENKO_TYPE", &[11]).cond("Link an adult, once he's been talked to").note("where has Mido gone?"),
        TextLine::new(0x1053).when("ENKO_TYPE", &[11]).cond("Link an adult, the first time").note("do you know Saria?"),
    ],
};

// `OBJECT_*` (`object_table.h`).
const OBJECT_OS_ANIME: i16 = 0x00C5;
const OBJECT_KM1: i16 = 0x00FC;
const OBJECT_KW1: i16 = 0x00FD;
const OBJECT_FA: i16 = 0x013D;

// `SCENE_*`.
const SCENE_KNOW_IT_ALL_BROS_HOUSE: u16 = 0x26;
const SCENE_TWINS_HOUSE: u16 = 0x27;
const SCENE_MIDOS_HOUSE: u16 = 0x28;
const SCENE_SARIAS_HOUSE: u16 = 0x29;
const SCENE_KOKIRI_SHOP: u16 = 0x2D;
const SCENE_KOKIRI_FOREST: u16 = 0x55;
const SCENE_LOST_WOODS: u16 = 0x5B;

// `KokiriChildren`.
pub const ENKO_TYPE_CHILD_0: u8 = 0;
pub const ENKO_TYPE_CHILD_1: u8 = 1;
pub const ENKO_TYPE_CHILD_2: u8 = 2;
pub const ENKO_TYPE_CHILD_3: u8 = 3;
pub const ENKO_TYPE_CHILD_4: u8 = 4;
pub const ENKO_TYPE_CHILD_5: u8 = 5;
pub const ENKO_TYPE_CHILD_6: u8 = 6;
pub const ENKO_TYPE_CHILD_7: u8 = 7;
pub const ENKO_TYPE_CHILD_8: u8 = 8;
pub const ENKO_TYPE_CHILD_9: u8 = 9;
pub const ENKO_TYPE_CHILD_10: u8 = 10;
pub const ENKO_TYPE_CHILD_11: u8 = 11;
pub const ENKO_TYPE_CHILD_FADO: u8 = 12;
const ENKO_TYPE_CHILD_MAX: u8 = 13;

// `KokiriForestQuestState`.
pub const ENKO_FQS_CHILD_START: usize = 0;
pub const ENKO_FQS_CHILD_STONE: usize = 1;
pub const ENKO_FQS_CHILD_SARIA: usize = 2;
pub const ENKO_FQS_ADULT_ENEMY: usize = 3;
pub const ENKO_FQS_ADULT_SAVED: usize = 4;

// `KokiriGender`: the index into `sHead` / `sSkeleton`.
const KO_BOY: usize = 0;
const KO_GIRL: usize = 1;
const KO_FADO: usize = 2;

// `INFTABLE_*`.
const INFTABLE_1E: u16 = 0x1E;
const INFTABLE_22: u16 = 0x22;
const INFTABLE_24: u16 = 0x24;
const INFTABLE_26: u16 = 0x26;
const INFTABLE_28: u16 = 0x28;
const INFTABLE_41: u16 = 0x41;
const INFTABLE_47: u16 = 0x47;
const INFTABLE_51: u16 = 0x51;
const INFTABLE_59: u16 = 0x59;
const INFTABLE_61: u16 = 0x61;
const INFTABLE_B7: u16 = 0xB7;
const INFTABLE_BC: u16 = 0xBC;
// `NPC_TALK_STATE_*`.
const NPC_TALK_STATE_IDLE: i16 = 0;
const NPC_TALK_STATE_TALKING: i16 = 1;
const NPC_TALK_STATE_ACTION: i16 = 2;
const NPC_TALK_STATE_ITEM_GIVEN: i16 = 3;

/// `ITEM_ODD_POTION`, `EXCH_ITEM_ODD_POTION` and `GI_POACHERS_SAW` (`item.h`).
pub const ITEM_ODD_POTION: u8 = 0x31;
pub const EXCH_ITEM_ODD_POTION: u8 = 0x09;
pub const GI_POACHERS_SAW: i16 = 0x21;
/// `ITEMGETINF_31` (`save.h`): Fado's saw given.
const ITEMGETINF_31: u16 = 0x31;

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 46, y_shift: 0, pos: [0; 3] },
};

/// `sColChkInfoInit`.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit2 = CollisionCheckInfoInit2 { health: 0, cyl_radius: 0, cyl_height: 0, cyl_y_shift: 0, mass: MASS_IMMOVABLE };

/// `sHead`: the head's object, list and eye textures (`NULL` for the boys).
const HEAD_OBJECTS: [i16; 3] = [OBJECT_KM1, OBJECT_KW1, OBJECT_FA];
const HEAD_EYES: [Option<[&str; 3]>; 3] = [None, Some(["gKw1EyeOpenTex", "gKw1EyeHalfTex", "gKw1EyeClosedTex"]), Some(["gFaEyeOpenTex", "gFaEyeHalfTex", "gFaEyeClosedTex"])];
/// `sSkeleton`: the object and the skeleton, for a boy and a girl.
const SKELETONS: [(i16, &str, &str); 2] = [(OBJECT_KM1, "object_km1", "gKm1Skel"), (OBJECT_KW1, "object_kw1", "gKw1Skel")];

/// `EnKoModelInfo`: head, body, tunic colour, legs, boots colour.
struct ModelInfo {
    head: usize,
    body: usize,
    tunic: [u8; 4],
    legs: usize,
    boots: [u8; 4],
}

const BOY: ModelInfo = ModelInfo { head: KO_BOY, body: KO_BOY, tunic: [0, 130, 70, 255], legs: KO_BOY, boots: [110, 170, 20, 255] };
const GIRL: ModelInfo = ModelInfo { head: KO_GIRL, body: KO_GIRL, tunic: [70, 190, 60, 255], legs: KO_GIRL, boots: [100, 30, 0, 255] };
/// `sModelInfo` by type.
const MODEL_INFO: [ModelInfo; 13] = [
    BOY,
    GIRL,
    BOY,
    BOY,
    BOY,
    GIRL,
    GIRL,
    BOY,
    BOY,
    GIRL,
    GIRL,
    BOY,
    ModelInfo { head: KO_FADO, body: KO_GIRL, tunic: [70, 190, 60, 255], legs: KO_GIRL, boots: [100, 30, 0, 255] },
];

/// `sInteractInfo`: target mode, look distance (plus the collider's radius), appear distance.
const INTERACT_INFO: [(u8, f32, f32); 13] = [
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
    (1, 30.0, 240.0),
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
    (6, 30.0, 180.0),
];

/// `sAnimationInfo`: animation (`object_os_anime`), speed, start, end, mode, morph frames.
const ANIMATION_INFO: [(&str, f32, f32, f32, u8, f32); 34] = [
    ("gKokiriBlockingAnim", 1.0, 2.0, 14.0, ANIMMODE_LOOP_PARTIAL, 0.0),
    ("gKokiriBlockingAnim", 0.0, 1.0, 1.0, ANIMMODE_LOOP_PARTIAL, 0.0),
    ("gKokiriStandUpAnim", 0.0, 0.0, 0.0, ANIMMODE_ONCE, 0.0),
    ("gKokiriStandUpAnim", 0.0, 1.0, 1.0, ANIMMODE_ONCE, 0.0),
    ("gKokiriStandUpAnim", 0.0, 2.0, 2.0, ANIMMODE_ONCE, 0.0),
    ("gKokiriIdleAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriIdleAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -10.0),
    ("gKokiriLaughingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -10.0),
    ("gKokiriLiftingRockAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriRecliningStandingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriRecliningSittingUpAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriPunchingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingHandOnChestAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingHandsOnHipsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingCrossedArmsLegsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingApprehensiveAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriLeaningOnArmsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriRecliningLeaningBackAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriCuttingGrassAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriBackflipAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriLeaningForwardAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingRightArmUpAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingArmsBehindBackAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriStandingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingCrossedLegsAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingArmsUpAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingHeadOnHandAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriSittingDiggingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, 0.0),
    ("gKokiriBlockingAnim", 0.0, 1.0, 1.0, ANIMMODE_LOOP_PARTIAL, -8.0),
    ("gKokiriCuttingGrassAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -8.0),
    ("gKokiriPunchingAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -8.0),
    ("gKokiriWipingForeheadAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -8.0),
    ("gKokiriLiftingRockAnim", 1.0, 0.0, -1.0, ANIMMODE_LOOP, -8.0),
];

// `EnKoAnimation` indices used by name.
const ENKO_ANIM_IDLE: usize = 6;
const ENKO_ANIM_LAUGHING: usize = 7;
const ENKO_ANIM_BLOCKING_STATIC: usize = 29;
const ENKO_ANIM_CUTTING_GRASS: usize = 30;
const ENKO_ANIM_PUNCHING: usize = 31;
const ENKO_ANIM_WIPING_FOREHEAD: usize = 32;
const ENKO_ANIM_LIFTING_ROCK: usize = 33;

/// `sOsAnimeLookup[type][forestQuestState]`.
const OS_ANIME_LOOKUP: [[u8; 5]; 13] = [
    [8, 9, 9, 14, 11],
    [2, 12, 2, 13, 13],
    [11, 11, 11, 15, 9],
    [0, 16, 16, 17, 18],
    [19, 19, 20, 10, 9],
    [3, 3, 3, 3, 3],
    [4, 22, 22, 4, 23],
    [24, 16, 16, 25, 16],
    [26, 15, 15, 26, 15],
    [3, 3, 3, 27, 27],
    [2, 2, 2, 2, 22],
    [14, 14, 14, 14, 14],
    [5, 5, 5, 5, 5],
];

/// `D_80A9A62C` (`func_80A97BC0`): the height offset the head tracking looks from.
const EYE_HEIGHTS: [[f32; 5]; 13] = [
    [0.0, 0.0, 0.0, -30.0, -20.0],
    [0.0, 0.0, 0.0, -20.0, -10.0],
    [0.0, 0.0, 0.0, -30.0, -20.0],
    [-10.0, 10.0, 10.0, -10.0, -30.0],
    [0.0, 0.0, 0.0, -10.0, -20.0],
    [0.0, 0.0, 0.0, -20.0, -20.0],
    [0.0, 0.0, 0.0, -10.0, -20.0],
    [10.0, 10.0, 10.0, -60.0, -20.0],
    [-10.0, -10.0, -20.0, -30.0, -30.0],
    [-10.0, -10.0, -10.0, -40.0, -40.0],
    [0.0, 0.0, 0.0, -10.0, -20.0],
    [-10.0, -10.0, -20.0, -30.0, -30.0],
    [0.0, 0.0, 0.0, -20.0, -20.0],
];

/// `D_80A9A730` (`func_80A97C7C`): whether the child falls to the floor.
const FALLS: [[u8; 5]; 13] = [
    [1, 1, 1, 0, 1],
    [1, 1, 1, 1, 1],
    [1, 1, 1, 0, 1],
    [1, 1, 1, 0, 1],
    [1, 1, 1, 0, 1],
    [0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [1, 1, 1, 0, 1],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1],
];

/// The segments `EnKo_Draw` binds: 8 the tunic's env colour, 9 the boots', 0x0E the
/// `gDPSetEnvColor(0, 0, 0, alpha)` of `func_80034BA0` / `func_80034CC4`.
const SEG_TUNIC: u8 = 0x08;
const SEG_BOOTS: u8 = 0x09;
const SEG_ALPHA: u8 = 0x0E;
/// The eyes (`gSPSegment(0x0A, eyeTexture)`) and the render mode (`gSPSegment(0x0C, ...)`).
const SEG_EYES: u8 = 0x0A;
const SEG_RENDER_MODE: u8 = 0x0C;

/// `func_80034B54`: `gDPSetRenderMode(G_RM_FOG_SHADE_A, AA_EN | Z_CMP | Z_UPD | IM_RD |
/// CLR_ON_CVG | CVG_DST_WRAP | ZMODE_XLU | FORCE_BL | GBL_c2(G_BL_CLR_IN, G_BL_A_IN,
/// G_BL_CLR_MEM, G_BL_1MA))`: `G_SETOTHERMODE_L`, shift 3, length 29.
const XLU_RENDER_MODE: (u32, u32) = (0xE200_001C, 0xC810_49F8);

/// The bake of a head (`KO_*`), an eye (0..2) and a pass.
fn bake_name(head: usize, eye: usize, xlu: bool) -> String {
    let pass = if xlu { "xlu" } else { "opa" };
    match head {
        KO_BOY => format!("En_Ko/km1_{pass}"),
        KO_GIRL => format!("En_Ko/kw1_{pass}_eye{eye}"),
        _ => format!("En_Ko/fa_{pass}_eye{eye}"),
    }
}

/// The meshes `EnKo_Draw` draws: each head with each eye (the boys have none), opaque and
/// translucent.
pub fn bakes() -> Vec<MeshBake> {
    let mut v = Vec::new();
    for head in [KO_BOY, KO_GIRL, KO_FADO] {
        let eyes = if head == KO_BOY { 1 } else { 3 };
        for eye in 0..eyes {
            for xlu in [false, true] {
                // The legs' (and body's) skeleton: a boy's for the boys, a girl's for the girls and Fado.
                let (object, skel) = if head == KO_BOY { ("object_km1", "gKm1Skel") } else { ("object_kw1", "gKw1Skel") };
                let mut segments = vec![
                    (SEG_TUNIC, BakeSegment::DynamicColor { env: true, prim: false }),
                    (SEG_BOOTS, BakeSegment::DynamicColor { env: true, prim: false }),
                    (SEG_ALPHA, BakeSegment::DynamicColor { env: true, prim: false }),
                    (SEG_RENDER_MODE, BakeSegment::Commands(if xlu { vec![XLU_RENDER_MODE] } else { Vec::new() })),
                ];
                if let Some(e) = HEAD_EYES[head] {
                    let file = if head == KO_FADO { "object_fa" } else { "object_kw1" };
                    segments.push((SEG_EYES, BakeSegment::Texture { file: file.into(), symbol: e[eye].into() }));
                }
                // EnKo_OverrideLimbDraw, limb 15: the head's list (a boy's and a girl's are their
                // skeleton's own; Fado's is from object_fa, drawn with it on segment 6).
                let limbs = if head == KO_FADO { vec![LimbOverride { limb: 14, file: "object_fa".into(), symbol: "gFaDL".into() }] } else { Vec::new() };
                v.push(MeshBake {
                    name: bake_name(head, eye, xlu),
                    object: object.into(),
                    segments,
                    prelude: vec![SEG_ALPHA],
                    body: BakeBody::Skeleton { file: object.into(), symbol: skel.into(), limbs },
                });
            }
        }
    }
    v
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80A99048`: waiting for the objects.
    WaitObjects,
    /// `func_80A99384`: standing; Fado's trade starts from here.
    Idle,
    /// `func_80A99438`: Fado laughing over 0x10B9.
    FadoLaughing,
    /// `func_80A99504`: Fado handing the saw over.
    FadoGiving,
    /// `func_80A99560`: once Link has it.
    FadoGiven,
    /// `func_80A995CC`: child 3 guarding the Lost Woods.
    Guard,
}

pub struct EnKo {
    pub actor: Actor,
    pub skel: Option<SkelAnimeStd>,
    pub skeleton: Option<Arc<Skeleton>>,
    pub action: Action,
    pub head_bank: Option<usize>,
    pub body_bank: Option<usize>,
    pub legs_bank: Option<usize>,
    pub os_anime_bank: Option<usize>,
    pub collider: ColliderCylinder,
    /// `interactInfo`.
    pub interact_info: NpcTrack,
    pub forest_quest_state: usize,
    pub blink_timer: i16,
    pub eye_texture_index: i16,
    pub appear_dist: f32,
    pub look_dist: f32,
    pub model_alpha: f32,
    pub fidget_table_y: [i16; 16],
    pub fidget_table_z: [i16; 16],
    /// `unk_210`: Fado's trade sound played.
    pub unk_210: i16,
    animations: Vec<AnimationInfo>,
}

impl EnKo {
    fn ty(&self) -> u8 {
        TYPE.get(self.actor.params) as u8
    }

    fn model(&self) -> &'static ModelInfo {
        &MODEL_INFO[self.ty() as usize]
    }

    /// `EnKo_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut k = EnKo {
            actor,
            skel: None,
            skeleton: None,
            action: Action::WaitObjects,
            head_bank: None,
            body_bank: None,
            legs_bank: None,
            os_anime_bank: None,
            collider: ColliderCylinder::default(),
            interact_info: NpcTrack::default(),
            forest_quest_state: 0,
            blink_timer: 0,
            eye_texture_index: 0,
            unk_210: 0,
            appear_dist: 0.0,
            look_dist: 0.0,
            model_alpha: 0.0,
            fidget_table_y: [0; 16],
            fidget_table_z: [0; 16],
            animations: Vec::new(),
        };
        if k.ty() >= ENKO_TYPE_CHILD_MAX || !k.is_os_anime_available(play) || !k.are_objects_available(play) {
            k.actor.kill();
            return Box::new(k);
        }
        if !k.can_spawn(play) {
            k.actor.kill();
        }
        k.action = Action::WaitObjects;
        Box::new(k)
    }

    /// `EnKo_AreObjectsAvailable`.
    fn are_objects_available(&mut self, play: &PlayState) -> bool {
        let m = self.model();
        self.legs_bank = play.object_ctx.get_index(SKELETONS[m.legs].0);
        self.body_bank = play.object_ctx.get_index(SKELETONS[m.body].0);
        self.head_bank = play.object_ctx.get_index(HEAD_OBJECTS[m.head]);
        self.legs_bank.is_some() && self.body_bank.is_some() && self.head_bank.is_some()
    }

    /// `EnKo_AreObjectsLoaded`.
    fn are_objects_loaded(&self, play: &PlayState) -> bool {
        [self.legs_bank, self.body_bank, self.head_bank].iter().all(|b| b.is_some_and(|b| play.object_ctx.is_loaded(b)))
    }

    /// `EnKo_IsOsAnimeAvailable`, `EnKo_IsOsAnimeLoaded`.
    fn is_os_anime_available(&mut self, play: &PlayState) -> bool {
        self.os_anime_bank = play.object_ctx.get_index(OBJECT_OS_ANIME);
        self.os_anime_bank.is_some()
    }
    fn is_os_anime_loaded(&self, play: &PlayState) -> bool {
        self.os_anime_bank.is_some_and(|b| play.object_ctx.is_loaded(b))
    }

    /// `EnKo_CanSpawn`: whether this child is in this scene at this point of the story.
    fn can_spawn(&self, play: &PlayState) -> bool {
        let ty = self.ty();
        let s = &play.save;
        let adult = s.adult;
        let medallion = s.check_quest_item(QUEST_MEDALLION_FOREST);
        match play.scene_id {
            SCENE_KOKIRI_FOREST => !(ty >= ENKO_TYPE_CHILD_7 && ty != ENKO_TYPE_CHILD_FADO) && !(!medallion && adult),
            SCENE_KNOW_IT_ALL_BROS_HOUSE => matches!(ty, ENKO_TYPE_CHILD_7 | ENKO_TYPE_CHILD_8 | ENKO_TYPE_CHILD_11),
            SCENE_TWINS_HOUSE => {
                if adult && !medallion {
                    matches!(ty, ENKO_TYPE_CHILD_1 | ENKO_TYPE_CHILD_9)
                } else {
                    ty == ENKO_TYPE_CHILD_9
                }
            }
            SCENE_MIDOS_HOUSE => adult && !medallion && matches!(ty, ENKO_TYPE_CHILD_0 | ENKO_TYPE_CHILD_4),
            SCENE_SARIAS_HOUSE => adult && !medallion && ty == ENKO_TYPE_CHILD_6,
            SCENE_KOKIRI_SHOP => {
                if adult && !medallion {
                    matches!(ty, ENKO_TYPE_CHILD_5 | ENKO_TYPE_CHILD_10)
                } else {
                    ty == ENKO_TYPE_CHILD_10
                }
            }
            // INV_CONTENT(ITEM_TRADE_ADULT) == ITEM_ODD_POTION.
            SCENE_LOST_WOODS => s.inv_content(ITEM_POCKET_EGG) == ITEM_ODD_POTION,
            _ => false,
        }
    }

    /// `EnKo_GetForestQuestState`.
    fn forest_quest_state(play: &PlayState) -> usize {
        let s = &play.save;
        if !s.adult {
            if s.get_event_chk_inf(EVENTCHKINF_OBTAINED_ZELDAS_LETTER) {
                return ENKO_FQS_CHILD_SARIA;
            }
            if s.check_quest_item(QUEST_KOKIRI_EMERALD) {
                return ENKO_FQS_CHILD_STONE;
            }
            return ENKO_FQS_CHILD_START;
        }
        if s.check_quest_item(QUEST_MEDALLION_FOREST) { ENKO_FQS_ADULT_SAVED } else { ENKO_FQS_ADULT_ENEMY }
    }

    /// `EnKo_GetForestQuestState2` (the stone and Saria's letter checked the other way round).
    fn forest_quest_state2(play: &PlayState) -> usize {
        let s = &play.save;
        if s.adult {
            return if s.check_quest_item(QUEST_MEDALLION_FOREST) { ENKO_FQS_ADULT_SAVED } else { ENKO_FQS_ADULT_ENEMY };
        }
        if s.check_quest_item(QUEST_KOKIRI_EMERALD) {
            return if s.get_event_chk_inf(EVENTCHKINF_OBTAINED_ZELDAS_LETTER) { ENKO_FQS_CHILD_SARIA } else { ENKO_FQS_CHILD_STONE };
        }
        ENKO_FQS_CHILD_START
    }

    /// `Animation_ChangeByInfo(&skelAnime, sAnimationInfo, i)`.
    fn change_anim(&mut self, i: usize) {
        if let (Some(s), Some(info)) = (&mut self.skel, self.animations.get(i)) {
            s.change_by_info(info);
        }
    }

    fn anim_is(&self, name: &str) -> bool {
        self.skel.as_ref().is_some_and(|s| s.is(name))
    }

    /// `func_80A99048`: once the objects are in, the skeleton, the collider, the animation, the
    /// fairy, and the first action.
    fn wait_objects(&mut self, play: &mut PlayState) {
        if !(self.is_os_anime_loaded(play) && self.are_objects_loaded(play)) {
            return;
        }
        let Some(assets) = play.assets.clone() else { return };
        self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        self.actor.obj_bank_index = self.legs_bank;
        let (_, file, sym) = SKELETONS[self.model().legs];
        let skeleton = match assets.skeleton(file, sym) {
            Ok(s) => s,
            Err(e) => {
                log::error!("En_Ko: {e:#}");
                self.actor.kill();
                return;
            }
        };
        // SkelAnime_InitFlex(..., 16): the skeleton's 15 limbs and the root.
        self.skel = Some(SkelAnimeStd::init_flex(skeleton.limbs.len(), None));
        self.skeleton = Some(skeleton);
        self.animations = ANIMATION_INFO
            .iter()
            .filter_map(|&(name, play_speed, start_frame, frame_count, mode, morph_frames)| {
                let animation = assets.animation("object_os_anime", name).map_err(|e| log::error!("En_Ko: {e:#}")).ok()?;
                Some(AnimationInfo { animation, play_speed, start_frame, frame_count, mode, morph_frames })
            })
            .collect();
        if self.animations.len() != ANIMATION_INFO.len() {
            self.actor.kill();
            return;
        }
        self.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 18.0);
        self.collider = ColliderCylinder::new(&CYLINDER_INIT);
        self.actor.col_chk_info.set_info2(None, &COL_CHK_INFO_INIT);
        let ty = self.ty();
        if ty == ENKO_TYPE_CHILD_7 {
            let medallion = play.save.check_quest_item(QUEST_MEDALLION_FOREST);
            let want = if play.save.adult && !medallion { 1 } else { 0 };
            if ROT_Z.get(self.actor.shape_rot.z) != want {
                self.actor.kill();
                return;
            }
        }
        if ty == ENKO_TYPE_CHILD_5 {
            self.collider.base.oc_flags1 |= 0x40;
        }
        self.forest_quest_state = Self::forest_quest_state2(play);
        self.change_anim(OS_ANIME_LOOKUP[ty as usize][self.forest_quest_state] as usize);
        self.actor.scale = Vec3::splat(0.01);
        // func_80A98CD8.
        let (target_mode, look, appear) = INTERACT_INFO[ty as usize];
        self.actor.target_mode = target_mode;
        self.look_dist = look + self.collider.dim.radius as f32;
        self.appear_dist = appear;
        self.model_alpha = 0.0;
        // Path_GetByIndex(play, ENKO_PATH, 0xFF): ENKO_PATH (params' high byte) 0xFF is none.
        let path_index = PATH.get(self.actor.params);
        let path = (path_index != 0xFF).then(|| play.setup_path_list().get(path_index as usize).cloned()).flatten();
        let pos = self.actor.world_pos;
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_ELF, pos, [0; 3], 3) {
            log::debug!("En_Ko's fairy: {e:?}");
        }
        if ty == ENKO_TYPE_CHILD_3 {
            if !play.save.check_quest_item(QUEST_KOKIRI_EMERALD) {
                self.collider.dim.height += 200;
                self.action = Action::Guard;
                return;
            }
            // Path_CopyLastPoint(this->path, &world.pos).
            if let Some(p) = path.filter(|p| p.count() > 0) {
                self.actor.world_pos = p.point(p.count() - 1);
            }
        }
        self.action = Action::Idle;
    }

    /// The saw's hand over begins: the text box closed over 4 frames.
    fn fado_gives(&mut self, play: &mut PlayState) {
        self.action = Action::FadoGiving;
        play.msg_ctx.state_timer = 4;
        play.msg_ctx.msg_mode = oot_game::message::MSGMODE_TEXT_CLOSING;
    }

    /// `func_80A99384`.
    fn func_80a99384(&mut self, play: &mut PlayState) {
        if self.ty() != ENKO_TYPE_CHILD_FADO {
            return;
        }
        if self.interact_info.talk_state != NPC_TALK_STATE_IDLE && self.actor.text_id == 0x10B9 {
            self.change_anim(ENKO_ANIM_LAUGHING);
            self.action = Action::FadoLaughing;
        } else if self.interact_info.talk_state == NPC_TALK_STATE_ACTION {
            self.fado_gives(play);
        }
    }

    /// `func_80A99438`.
    fn func_80a99438(&mut self, play: &mut PlayState) {
        if self.interact_info.talk_state == NPC_TALK_STATE_ACTION {
            self.change_anim(ENKO_ANIM_IDLE);
            self.fado_gives(play);
        } else if self.interact_info.talk_state == NPC_TALK_STATE_IDLE || self.actor.text_id != 0x10B9 {
            self.change_anim(ENKO_ANIM_IDLE);
            self.action = Action::Idle;
        }
    }

    /// `func_80A99504`.
    fn func_80a99504(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.actor.parent = None;
            self.action = Action::FadoGiven;
        } else {
            offer_get_item_range(play, &self.actor, GI_POACHERS_SAW, 120.0, 10.0);
        }
    }

    /// `func_80A99560`.
    fn func_80a99560(&mut self, play: &mut PlayState) {
        if self.interact_info.talk_state == NPC_TALK_STATE_ITEM_GIVEN {
            self.actor.text_id = 0x10B9;
            play.continue_textbox(0x10B9);
            self.interact_info.talk_state = NPC_TALK_STATE_TALKING;
            play.save.set_item_get_inf(ITEMGETINF_31);
            self.action = Action::Idle;
        }
    }

    /// `func_80A995CC`: child 3 stays between Link and the way it guards, 80 from home.
    fn guard(&mut self, play: &PlayState) {
        let Some(pp) = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos) else { return };
        let home_yaw = oot_game::target::yaw_to(self.actor.home_pos, pp);
        self.actor.world_pos.x = self.actor.home_pos.x + 80.0 * sin_s(home_yaw);
        self.actor.world_pos.z = self.actor.home_pos.z + 80.0 * cos_s(home_yaw);
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        self.actor.shape_rot.y = self.actor.yaw_towards_player;
        let Some(skel) = &mut self.skel else { return };
        if self.interact_info.talk_state == 0 || !self.actor.is_targeted {
            let t = (self.actor.yaw_towards_player as f32 - home_yaw as f32).abs() * 0.001 * 3.0;
            skel.play_speed = if t < 1.0 { 1.0 } else { t.min(3.0) };
        } else {
            skel.play_speed = 1.0;
        }
    }

    /// `EnKo_IsWithinTalkAngle`.
    fn is_within_talk_angle(&self) -> bool {
        let d = (self.actor.yaw_towards_player as f32 - self.actor.shape_rot.y as f32) as i32 as i16;
        (d as i32).abs() < 0x3FFC
    }

    fn track(&mut self, play: &mut PlayState, preset: usize, forced: i16) {
        let mut t = self.interact_info;
        track_point(play, &mut self.actor, &mut t, preset, forced);
        self.interact_info = t;
    }

    fn sway(&mut self, play: &PlayState) {
        actor_update_fidget_tables(play, &mut self.fidget_table_y, &mut self.fidget_table_z, 16);
    }

    /// `func_80A97D68`.
    fn func_80a97d68(&mut self, play: &mut PlayState) -> bool {
        let forced = if self.interact_info.talk_state != 0 {
            if !self.anim_is("gKokiriWipingForeheadAnim") {
                self.change_anim(ENKO_ANIM_WIPING_FOREHEAD);
            }
            2
        } else {
            if !self.anim_is("gKokiriLiftingRockAnim") {
                self.change_anim(ENKO_ANIM_LIFTING_ROCK);
            }
            1
        };
        self.track(play, 2, forced);
        self.is_within_talk_angle()
    }

    /// `func_80A97E18`.
    fn func_80a97e18(&mut self, play: &mut PlayState) -> bool {
        self.sway(play);
        let mut forced = if self.is_within_talk_angle() { 2 } else { 1 };
        if self.interact_info.talk_state != 0 {
            forced = 4;
        } else if self.look_dist < self.actor.xz_dist_to_player {
            forced = 1;
        }
        self.track(play, 2, forced);
        true
    }

    /// `func_80A97EB0`.
    fn func_80a97eb0(&mut self, play: &mut PlayState) -> bool {
        self.sway(play);
        let r = self.is_within_talk_angle();
        self.track(play, 2, if r { 2 } else { 1 });
        r
    }

    /// `func_80A97F20` (and its copy `func_80A98124`).
    fn func_80a97f20(&mut self, play: &mut PlayState) -> bool {
        self.sway(play);
        self.track(play, 2, 4);
        true
    }

    /// `func_80A97F70`.
    fn func_80a97f70(&mut self, play: &mut PlayState) -> bool {
        let forced = if self.interact_info.talk_state != 0 {
            if !self.anim_is("gKokiriBlockingAnim") {
                self.change_anim(ENKO_ANIM_BLOCKING_STATIC);
            }
            self.sway(play);
            2
        } else {
            if !self.anim_is("gKokiriCuttingGrassAnim") {
                self.change_anim(ENKO_ANIM_CUTTING_GRASS);
            }
            1
        };
        self.track(play, 5, forced);
        self.is_within_talk_angle()
    }

    /// `func_80A98034`.
    fn func_80a98034(&mut self, play: &mut PlayState) -> bool {
        let (forced, r) = if self.interact_info.talk_state != 0 {
            if !self.anim_is("gKokiriBlockingAnim") {
                self.change_anim(ENKO_ANIM_BLOCKING_STATIC);
            }
            self.sway(play);
            let r = self.is_within_talk_angle();
            (if r { 2 } else { 1 }, r)
        } else {
            if !self.anim_is("gKokiriPunchingAnim") {
                self.change_anim(ENKO_ANIM_PUNCHING);
            }
            (1, self.is_within_talk_angle())
        };
        self.track(play, 5, forced);
        r
    }

    /// `func_80A98174`.
    fn func_80a98174(&mut self, play: &mut PlayState) -> bool {
        if let Some(s) = &mut self.skel {
            if self.interact_info.talk_state != 0 {
                if s.on_frame(18.0) {
                    s.play_speed = 0.0;
                }
            } else if s.play_speed != 1.0 {
                s.play_speed = 1.0;
            }
        }
        let stopped = self.skel.as_ref().is_some_and(|s| s.play_speed == 0.0);
        if stopped {
            self.sway(play);
        }
        self.track(play, 2, if stopped { 2 } else { 1 });
        self.is_within_talk_angle()
    }

    /// `func_80A98ECC`: this frame's tracking by type and the story's progress
    /// (`EnKo_ChildStart` ... `EnKo_AdultSaved`).
    fn func_80a98ecc(&mut self, play: &mut PlayState) -> bool {
        if play.scene_id == SCENE_LOST_WOODS && self.ty() == ENKO_TYPE_CHILD_FADO {
            return self.func_80a97e18(play);
        }
        type F = fn(&mut EnKo, &mut PlayState) -> bool;
        let (d68, e18, eb0, f20, f70, k034, k174): (F, F, F, F, F, F, F) =
            (EnKo::func_80a97d68, EnKo::func_80a97e18, EnKo::func_80a97eb0, EnKo::func_80a97f20, EnKo::func_80a97f70, EnKo::func_80a98034, EnKo::func_80a98174);
        // By type (0..12), per quest state.
        let table: [[F; 13]; 5] = [
            // EnKo_ChildStart
            [d68, e18, k034, e18, f70, eb0, f20, eb0, eb0, eb0, e18, eb0, e18],
            // EnKo_ChildStone
            [f20, f20, k034, eb0, f70, eb0, f20, eb0, eb0, eb0, e18, eb0, e18],
            // EnKo_ChildSaria
            [f20, f20, k034, eb0, k174, eb0, f20, eb0, eb0, eb0, e18, eb0, e18],
            // EnKo_AdultEnemy
            [eb0, f20, eb0, eb0, eb0, eb0, f20, eb0, eb0, eb0, e18, eb0, e18],
            // EnKo_AdultSaved
            [k034, e18, e18, eb0, e18, eb0, f20, eb0, eb0, eb0, e18, eb0, e18],
        ];
        let f = table[Self::forest_quest_state(play)][self.ty() as usize];
        f(self, play)
    }

    /// `EnKo_GetTextIdChild`: what a child says, as a child.
    fn child_text(&self, play: &PlayState) -> u16 {
        let s = &play.save;
        let letter = s.get_event_chk_inf(EVENTCHKINF_OBTAINED_ZELDAS_LETTER);
        let stone = s.check_quest_item(QUEST_KOKIRI_EMERALD);
        match self.ty() {
            ENKO_TYPE_CHILD_FADO => {
                if letter {
                    0x10DA
                } else if stone {
                    0x10D9
                } else if s.get_inf_table(INFTABLE_B7) {
                    0x10D8
                } else {
                    0x10D7
                }
            }
            ENKO_TYPE_CHILD_0 => if letter { 0x1025 } else if stone { 0x1042 } else { 0x1004 },
            ENKO_TYPE_CHILD_1 => if letter { 0x1023 } else if stone { 0x1043 } else if s.get_inf_table(INFTABLE_1E) { 0x1006 } else { 0x1005 },
            ENKO_TYPE_CHILD_2 => if letter { 0x1022 } else { 0x1007 },
            ENKO_TYPE_CHILD_3 => if letter { 0x1021 } else if stone { 0x1044 } else if s.get_inf_table(INFTABLE_22) { 0x1009 } else { 0x1008 },
            ENKO_TYPE_CHILD_4 => if letter { 0x1097 } else if stone { 0x1042 } else if s.get_inf_table(INFTABLE_24) { 0x100B } else { 0x100A },
            ENKO_TYPE_CHILD_5 => if letter { 0x10B0 } else if stone { 0x1043 } else if s.get_inf_table(INFTABLE_26) { 0x100D } else { 0x100C },
            ENKO_TYPE_CHILD_6 => if letter { 0x10B5 } else if stone { 0x1043 } else if s.get_inf_table(INFTABLE_28) { 0x1019 } else { 0x100E },
            ENKO_TYPE_CHILD_7 => 0x1035,
            ENKO_TYPE_CHILD_8 => 0x1038,
            ENKO_TYPE_CHILD_9 => if stone { 0x104B } else { 0x103C },
            ENKO_TYPE_CHILD_10 => if stone { 0x104C } else { 0x103D },
            ENKO_TYPE_CHILD_11 => 0x103E,
            _ => 0,
        }
    }

    /// `EnKo_GetTextIdAdult`: what a child says to adult Link (Fado's exchange item aside).
    fn adult_text(&self, play: &PlayState) -> u16 {
        let s = &play.save;
        let medallion = s.check_quest_item(QUEST_MEDALLION_FOREST);
        match self.ty() {
            ENKO_TYPE_CHILD_FADO => 0x10B9,
            ENKO_TYPE_CHILD_0 => if medallion { 0x1072 } else if s.get_inf_table(INFTABLE_41) { 0x1056 } else { 0x1055 },
            ENKO_TYPE_CHILD_1 => if medallion { 0x1073 } else { 0x105A },
            ENKO_TYPE_CHILD_2 => if medallion { 0x1074 } else if s.get_inf_table(INFTABLE_47) { 0x105E } else { 0x105D },
            ENKO_TYPE_CHILD_3 => if medallion { 0x1075 } else { 0x105B },
            ENKO_TYPE_CHILD_4 => if medallion { 0x1076 } else { 0x105F },
            ENKO_TYPE_CHILD_5 => 0x1057,
            ENKO_TYPE_CHILD_6 => if medallion { 0x1077 } else if s.get_inf_table(INFTABLE_51) { 0x1059 } else { 0x1058 },
            ENKO_TYPE_CHILD_7 => if medallion { 0x1079 } else { 0x104E },
            ENKO_TYPE_CHILD_8 => if medallion { 0x107A } else if s.get_inf_table(INFTABLE_59) { 0x1050 } else { 0x104F },
            ENKO_TYPE_CHILD_9 => if medallion { 0x107B } else { 0x1051 },
            ENKO_TYPE_CHILD_10 => if medallion { 0x107C } else { 0x1052 },
            ENKO_TYPE_CHILD_11 => if medallion { 0x107C } else if s.get_inf_table(INFTABLE_61) { 0x1054 } else { 0x1053 },
            _ => 0,
        }
    }

    /// `EnKo_GetTextId`: a mask's text by type, else the child's or the adult's.
    fn text(&self, play: &PlayState) -> u16 {
        use oot_game::face_reaction::*;
        let set = match self.ty() {
            ENKO_TYPE_CHILD_1 | ENKO_TYPE_CHILD_5 | ENKO_TYPE_CHILD_6 | ENKO_TYPE_CHILD_9 | ENKO_TYPE_CHILD_10 => MASK_REACTION_SET_KOKIRI_2,
            ENKO_TYPE_CHILD_FADO => MASK_REACTION_SET_FADO,
            _ => MASK_REACTION_SET_KOKIRI_1,
        };
        let text_id = mask_reaction_get_text_id(play, set);
        if text_id != 0 {
            return text_id;
        }
        if play.save.adult { self.adult_text(play) } else { self.child_text(play) }
    }

    /// `func_80A9877C`: track Link (in a cutscene, the view's eye), and talk.
    fn func_80a9877c(&mut self, play: &mut PlayState) {
        if play.cs_ctx.state != oot_game::cutscene::CS_STATE_IDLE {
            // The view's eye, 40 up; all but type 0 turn their whole head to it (the debug
            // camera isn't ported).
            self.interact_info.target = play.view.eye;
            self.interact_info.eye_height = 40.0;
            if self.ty() != ENKO_TYPE_CHILD_0 {
                let mut t = self.interact_info;
                oot_game::npc::track_point(play, &mut self.actor, &mut t, 2, 2);
                self.interact_info = t;
            }
        } else {
            self.interact_info.target = play.player.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos).unwrap_or(self.actor.world_pos);
            let fqs = Self::forest_quest_state(play);
            self.interact_info.eye_height = if play.save.adult && self.ty() == ENKO_TYPE_CHILD_FADO { -20.0 } else { EYE_HEIGHTS[self.ty() as usize][fqs] };
            if !self.func_80a98ecc(play) && self.interact_info.talk_state == 0 {
                return;
            }
        }
        let text = self.text(play);
        let mut talk_state = self.interact_info.talk_state;
        let unk_210 = &mut self.unk_210;
        let mut offered = false;
        let started = oot_game::npc::talk_update(
            play,
            &mut self.actor,
            &mut talk_state,
            self.look_dist,
            |_, _| {
                offered = true;
                text
            },
            |play, actor| update_talk_state(play, actor, unk_210),
        );
        self.interact_info.talk_state = talk_state;
        // EnKo_GetTextIdAdult, which this frame's offer called: Fado takes the Odd Potion
        // (`player->exchangeItemId`).
        if offered
            && self.ty() == ENKO_TYPE_CHILD_FADO
            && play.save.adult
            && text == 0x10B9
            && let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut())
        {
            p.set_exchange_item_id(EXCH_ITEM_ODD_POTION);
        }
        if started && self.ty() == ENKO_TYPE_CHILD_FADO && play.scene_id == SCENE_LOST_WOODS {
            self.actor.text_id = if play.save.inv_content(ITEM_POCKET_EGG) > ITEM_ODD_POTION { 0x10B9 } else { 0x10DF };
            if get_player_exchange_item_id(play) == EXCH_ITEM_ODD_POTION {
                self.actor.text_id = if play.save.get_inf_table(INFTABLE_BC) { 0x10B8 } else { 0x10B7 };
                self.unk_210 = 0;
            }
            set_player_text(play, self.actor.text_id);
        }
    }

    /// `func_80A98DB4`: fading in and out by Link's distance in Kokiri Forest and the Lost Woods,
    /// or in a cutscene by a quarter of the distance to the view's eye (the debug camera isn't
    /// ported).
    fn func_80a98db4(&mut self, play: &PlayState) {
        if play.scene_id != SCENE_LOST_WOODS && play.scene_id != SCENE_KOKIRI_FOREST {
            self.model_alpha = 255.0;
            return;
        }
        let dist = if play.cs_ctx.state != oot_game::cutscene::CS_STATE_IDLE {
            // Math_Vec3f_DistXYZ(&this->actor.world.pos, &play->view.eye) * 0.25f.
            self.actor.world_pos.distance(play.view.eye) * 0.25
        } else {
            self.actor.xz_dist_to_player
        };
        let target = if self.appear_dist < dist { 0.0 } else { 255.0 };
        eng_math::smooth_step_to_f(&mut self.model_alpha, target, 0.3, 40.0, 1.0);
        if self.model_alpha < 10.0 {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        } else {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        }
    }

    /// `EnKo_Blink`.
    fn blink(&mut self, play: &mut PlayState) {
        // DECR(blinkTimer) == 0.
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
            if self.blink_timer != 0 {
                return;
            }
        }
        self.eye_texture_index = self.eye_texture_index.wrapping_add(1);
        if HEAD_EYES[self.model().head].is_some() && self.eye_texture_index >= 3 {
            self.blink_timer = play.rand.s16_offset(30, 30);
            self.eye_texture_index = 0;
        }
    }

    /// The limb matrices `EnKo_Draw` draws with: the pose, and `EnKo_OverrideLimbDraw`'s head
    /// and torso turns (limbs 15 and 8) and its sway of limbs 8, 9 and 12.
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], head: [i16; 2], torso: [i16; 2], sway: &[(usize, i16, i16)]) -> Vec<Mat4> {
        let r = binang_to_rad;
        skeleton.pose_override(joints, |limb, _pos, rot| {
            let mut pre = Mat4::IDENTITY;
            if limb == 8 {
                pre = Mat4::from_rotation_x(r(torso[1].wrapping_neg())) * Mat4::from_rotation_z(r(torso[0]));
            }
            if limb == 15 {
                pre = Mat4::from_translation(Vec3::new(1200.0, 0.0, 0.0))
                    * Mat4::from_rotation_x(r(head[1]))
                    * Mat4::from_rotation_z(r(head[0]))
                    * Mat4::from_translation(Vec3::new(-1200.0, 0.0, 0.0));
            }
            if let Some(&(_, a, b)) = sway.iter().find(|s| s.0 == limb) {
                rot[1] = (rot[1] as f32 + sin_s(a) * 200.0) as i32 as i16;
                rot[2] = (rot[2] as f32 + cos_s(b) * 200.0) as i32 as i16;
            }
            pre
        })
    }

    fn sway_of(a: &[i16; 16], b: &[i16; 16]) -> [(usize, i16, i16); 3] {
        [(8, a[8], b[8]), (9, a[9], b[9]), (12, a[12], b[12])]
    }
}

/// Indices into the render state's extras.
mod rs {
    /// `angles`: head x, y; torso x, y; then the sway (limbs 8, 9, 12: `fidgetTableY`, `fidgetTableZ`).
    pub const HEAD: usize = 0;
    pub const TORSO: usize = 2;
    pub const SWAY: usize = 4;
    /// `values`: `modelAlpha`.
    pub const ALPHA: usize = 0;
    /// `switches`: the eye texture.
    pub const EYE: usize = 0;
}

impl ActorImpl for EnKo {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `EnKo_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.action != Action::WaitObjects {
            if self.model_alpha as i32 != 0 {
                if let Some(s) = &mut self.skel {
                    s.update();
                }
                self.func_80a98db4(play);
                self.blink(play);
            } else {
                self.func_80a98db4(play);
            }
        }
        if self.interact_info.talk_state == 0 {
            self.actor.move_forward();
        }
        let fqs = Self::forest_quest_state(play);
        if FALLS[(self.ty() as usize).min(12)][fqs] != 0 {
            self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
            self.actor.gravity = -1.0;
        } else {
            self.actor.gravity = 0.0;
        }
        match self.action {
            Action::WaitObjects => self.wait_objects(play),
            Action::Idle => self.func_80a99384(play),
            Action::FadoLaughing => self.func_80a99438(play),
            Action::FadoGiving => self.func_80a99504(play),
            Action::FadoGiven => self.func_80a99560(play),
            Action::Guard => self.guard(play),
        }
        self.func_80a9877c(play);
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }
    /// `EnKo_Draw`'s `shape.shadowAlpha = modelAlpha` (before `Actor_Draw`'s shadow reads it), and
    /// `EnKo_PostLimbDraw`, limb 15: the focus at the head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        self.actor.shape_shadow_alpha = self.model_alpha as i32 as u8;
        let (Some(skel), Some(skeleton)) = (&self.skel, &self.skeleton) else { return };
        let t = &self.interact_info;
        let bones = Self::pose(skeleton, &skel.joint_table, [t.head[0], t.head[1]], [t.torso[0], t.torso[1]], &Self::sway_of(&self.fidget_table_y, &self.fidget_table_z));
        let rs = RenderState::of(&self.actor);
        let m = oot_game::play::actor_draw_matrix(&rs);
        if let Some(head) = bones.get(14) {
            self.actor.focus_pos = (m * *head).transform_point3(Vec3::ZERO);
        }
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if let Some(s) = &self.skel {
            rs.joints = Some(eng_anim::anim::JointTable { rot: s.joint_table.clone(), face: 0 });
        }
        let t = &self.interact_info;
        let sway = Self::sway_of(&self.fidget_table_y, &self.fidget_table_z);
        rs.angles = vec![t.head[0], t.head[1], t.torso[0], t.torso[1], sway[0].1, sway[0].2, sway[1].1, sway[1].2, sway[2].1, sway[2].2];
        rs.values = vec![self.model_alpha];
        rs.switches = vec![self.eye_texture_index.clamp(0, 2) as u32];
        rs
    }
    /// `EnKo_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(skeleton), Some(joints)) = (&self.skeleton, &rs.joints) else { return };
        if rs.angles.len() < 10 || rs.values.is_empty() || rs.switches.is_empty() {
            return;
        }
        let alpha = rs.values[rs::ALPHA] as i32 as i16;
        if alpha == 0 {
            return;
        }
        let a = &rs.angles;
        let sway = [(8, a[rs::SWAY], a[rs::SWAY + 1]), (9, a[rs::SWAY + 2], a[rs::SWAY + 3]), (12, a[rs::SWAY + 4], a[rs::SWAY + 5])];
        let bones = Self::pose(skeleton, &joints.rot, [a[rs::HEAD], a[rs::HEAD + 1]], [a[rs::TORSO], a[rs::TORSO + 1]], &sway);
        let m = self.model();
        let xlu = alpha != 255;
        let a8 = if xlu { alpha as u8 } else { 255 };
        let mut sv = SegmentValues::default();
        sv.env[SEG_TUNIC as usize] = Some([m.tunic[0], m.tunic[1], m.tunic[2], a8]);
        sv.env[SEG_BOOTS as usize] = Some([m.boots[0], m.boots[1], m.boots[2], a8]);
        sv.env[SEG_ALPHA as usize] = Some([0, 0, 0, alpha.clamp(0, 255) as u8]);
        let key = MeshKey::named(keys::bake(&bake_name(m.head, rs.switches[rs::EYE] as usize, xlu)));
        let cmd = DrawCmd { mesh: key, transform: oot_game::play::actor_draw_matrix(rs), bones, params: eng_gfx::DrawParams { segments: Some(sv), ..Default::default() } };
        if xlu {
            out.xlu.push(cmd);
        } else {
            out.opa.push(cmd);
        }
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

/// `EnKo_UpdateTalkState`: the conversation's state each frame (`Npc_UpdateTalking`'s second callback). 0
/// once the box closes (setting the flag that the text was read), 1 while it's up, 3 after the
/// last text's A; a question goes on to its answer's text (2 for the one Fado's trade acts on).
fn update_talk_state(play: &mut PlayState, actor: &mut Actor, unk_210: &mut i16) -> i16 {
    use oot_game::message::*;
    match play.message_state() {
        TEXT_STATE_CLOSING => {
            // INFTABLE_* (save.h) are the bit numbers.
            let flag = match actor.text_id {
                0x1005 => 0x1E, // schema: INFTABLE_1E
                0x1008 => 0x22, // schema: INFTABLE_22
                0x100A => 0x24, // schema: INFTABLE_24
                0x100C => 0x26, // schema: INFTABLE_26
                0x100E => 0x28, // schema: INFTABLE_28
                0x104F => 0x59, // schema: INFTABLE_59
                0x1053 => 0x61, // schema: INFTABLE_61
                0x1055 => 0x41, // schema: INFTABLE_41
                0x1058 => 0x51, // schema: INFTABLE_51
                0x105D => 0x47, // schema: INFTABLE_47
                0x10D7 => 0xB7, // schema: INFTABLE_B7
                0x10BA => return 1,
                _ => return 0,
            };
            // schema: INFTABLE_* by the text read (the schema's flags)
            play.save.set_inf_table(flag);
            0
        }
        TEXT_STATE_DONE_FADING => {
            if matches!(actor.text_id, 0x10B7 | 0x10B8) && *unk_210 == 0 {
                play.audio.play_sfx_centered(oot_game::audio::sfx::NA_SE_SY_TRE_BOX_APPEAR);
                *unk_210 = 1;
            }
            1
        }
        TEXT_STATE_CHOICE => {
            if play.message_should_advance() {
                let ci = play.msg_ctx.choice_index;
                let next = match actor.text_id {
                    0x1035 => Some(if ci == 0 { 0x1036 } else { 0x1037 }),
                    0x1038 => Some(if ci != 0 { if ci == 1 { 0x103A } else { 0x103B } } else { 0x1039 }),
                    0x103E => Some(if ci == 0 { 0x103F } else { 0x1040 }),
                    0x10B7 | 0x10B8 => {
                        if actor.text_id == 0x10B7 {
                            play.save.set_inf_table(INFTABLE_BC);
                        }
                        actor.text_id = if ci == 0 { 0x10BA } else { 0x10B9 };
                        return if ci == 0 { 2 } else { 1 };
                    }
                    _ => None,
                };
                if let Some(id) = next {
                    actor.text_id = id;
                    play.continue_textbox(id);
                }
            }
            1
        }
        TEXT_STATE_DONE => {
            if play.message_should_advance() {
                3
            } else {
                1
            }
        }
        _ => 1,
    }
}
