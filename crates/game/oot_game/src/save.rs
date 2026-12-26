//! `gSaveContext` (`save.h`): the save file's contents that play reads and writes (the
//! inventory, the equipment, the story flags, each scene's flags), and what one `Play_Init`
//! passes to the next (where it enters, Link's age, the time of day, the respawn points, the
//! entrance speed, the transition type). It outlives each `PlayState`: a scene change builds a
//! new one from it, as `Play_Init` does.
//!
//! Two saves are built as the game builds them (docs/adr/0019-inventory-and-saves.md):
//! - `SaveContext::new`: a new file, `Sram_InitNewSave` (`z_sram.c`): three hearts, no rupees,
//!   no sword, no shield, the Kokiri tunic and boots.
//! - `SaveContext::debug`: the map select's file, `Sram_InitDebugSave` with `fileNum` 0xFF
//!   (`z_select.c`): most of the inventory, ten hearts, and the child with the Kokiri Sword on B
//!   and the Deku Shield.

use glam::Vec3;

use crate::item::*;

/// `RESPAWN_MODE_*`.
pub const RESPAWN_MODE_DOWN: usize = 0;
pub const RESPAWN_MODE_RETURN: usize = 1;
pub const RESPAWN_MODE_TOP: usize = 2;

/// `TRANS_NEXT_TYPE_DEFAULT`: take the transition type from the entrance table.
pub const TRANS_NEXT_TYPE_DEFAULT: u8 = 0xFF;

pub use crate::item::{ITEM_NONE, ITEM_SWORD_KOKIRI, ITEM_SWORD_MASTER};

/// `RespawnData`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RespawnData {
    pub pos: Vec3,
    pub yaw: i16,
    pub player_params: i16,
    pub entrance_index: u16,
    pub room_index: u8,
    pub data: i8,
    pub temp_swch_flags: u32,
    pub temp_collect_flags: u32,
}

/// `ItemEquips`: the buttons' items and the equipment worn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemEquips {
    /// `buttonItems`: B, C-left, C-down, C-right (`ITEM_NONE` when empty).
    pub button_items: [u8; 4],
    /// `cButtonSlots`: the inventory slot each C button shows (`SLOT_NONE`).
    pub c_button_slots: [u8; 3],
    /// `equipment`: a nibble per `EquipmentType`, each an `EquipValue*` (0 for none).
    pub equipment: u16,
}

impl ItemEquips {
    /// Nothing on the buttons, nothing worn.
    pub const NONE: ItemEquips = ItemEquips { button_items: [ITEM_NONE; 4], c_button_slots: [SLOT_NONE; 3], equipment: 0 };
}

/// `Inventory`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inventory {
    /// `items`: each slot's item (`ITEM_NONE` when empty).
    pub items: [u8; 24],
    /// `ammo`, by slot.
    pub ammo: [i8; 16],
    /// `equipment`: a nibble per `EquipmentType`, a bit per owned piece (`EquipInv*`).
    pub equipment: u16,
    /// `upgrades`: `gUpgradeMasks`' fields.
    pub upgrades: u32,
    /// `questItems` (`QUEST_*` bits, the heart pieces in the top four).
    pub quest_items: u32,
    pub dungeon_items: [u8; 20],
    pub dungeon_keys: [i8; 19],
    pub defense_hearts: i8,
    pub gs_tokens: i16,
}

/// `SavedSceneFlags`: a scene's flags, kept between visits (`Play_SaveSceneFlags` when play
/// ends, and `Actor_InitContext` loads them).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SavedSceneFlags {
    pub chest: u32,
    pub swch: u32,
    pub clear: u32,
    pub collect: u32,
    pub unk: u32,
    pub rooms: u32,
    pub floors: u32,
}

/// `sceneFlags`' size.
pub const SCENE_FLAGS_COUNT: usize = 124;

/// `FaroresWindData`: Farore's Wind's warp point (`crate::farores_wind`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FaroresWindData {
    pub pos: [i32; 3],
    pub yaw: i32,
    pub player_params: i32,
    pub entrance_index: i32,
    pub room_index: i32,
    pub set: i32,
    pub temp_swch_flags: i32,
    pub temp_collect_flags: i32,
}

/// `HorseData`: where Epona was left.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HorseData {
    pub scene_id: i16,
    pub pos: [i16; 3],
    pub angle: i16,
}

/// `TimerState` (`save.h`): `timerState`'s values.
pub const TIMER_STATE_OFF: i16 = 0;
pub const TIMER_STATE_ENV_HAZARD_INIT: i16 = 1;
pub const TIMER_STATE_ENV_HAZARD_PREVIEW: i16 = 2;
pub const TIMER_STATE_ENV_HAZARD_MOVE: i16 = 3;
pub const TIMER_STATE_ENV_HAZARD_TICK: i16 = 4;
pub const TIMER_STATE_DOWN_INIT: i16 = 5;
pub const TIMER_STATE_DOWN_PREVIEW: i16 = 6;
pub const TIMER_STATE_DOWN_MOVE: i16 = 7;
pub const TIMER_STATE_DOWN_TICK: i16 = 8;
pub const TIMER_STATE_STOP: i16 = 10;
pub const TIMER_STATE_UP_INIT: i16 = 11;
pub const TIMER_STATE_UP_PREVIEW: i16 = 12;
pub const TIMER_STATE_UP_MOVE: i16 = 13;
pub const TIMER_STATE_UP_TICK: i16 = 14;
pub const TIMER_STATE_UP_FREEZE: i16 = 15;
/// `SubTimerState` (`save.h`): `subTimerState`'s values.
pub const SUBTIMER_STATE_OFF: i16 = 0;
pub const SUBTIMER_STATE_DOWN_INIT: i16 = 1;
pub const SUBTIMER_STATE_DOWN_PREVIEW: i16 = 2;
pub const SUBTIMER_STATE_DOWN_MOVE: i16 = 3;
pub const SUBTIMER_STATE_DOWN_TICK: i16 = 4;
pub const SUBTIMER_STATE_RESPAWN: i16 = 5;
pub const SUBTIMER_STATE_STOP: i16 = 6;
pub const SUBTIMER_STATE_UP_INIT: i16 = 7;
pub const SUBTIMER_STATE_UP_PREVIEW: i16 = 8;
pub const SUBTIMER_STATE_UP_MOVE: i16 = 9;
pub const SUBTIMER_STATE_UP_TICK: i16 = 10;
/// `TimerId` (`save.h`): the index of `timerX` and `timerY`.
pub const TIMER_ID_MAIN: usize = 0;
pub const TIMER_ID_SUB: usize = 1;

/// What each scene load seeds the random numbers with: `Play_Init`'s `Rand_Seed((u32)osGetTime())`.
/// Not a field of the game's: the tests, the stills and the scripted runs need the same numbers
/// every time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaySeed {
    /// The clock, as the game does (`oot` when it's played).
    Clock,
    Fixed(u32),
}

impl PlaySeed {
    pub fn rand(self) -> crate::play::Rand {
        crate::play::Rand {
            state: match self {
                PlaySeed::Clock => std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.as_nanos() as u32),
                PlaySeed::Fixed(n) => n,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SaveContext {
    /// Set only while a debug preset named `mq:...` is applied: the dungeons' flags as Master
    /// Quest's layouts use them (the tests' fixture, `oot_game::pack::GamePack::open_mq`).
    pub preset_mq: bool,
    /// What each scene load seeds the random numbers with ([`PlaySeed`]).
    pub play_seed: PlaySeed,
    /// `entranceIndex`: the `gEntranceTable` row the next `Play_Init` enters by (the group's
    /// first row; the scene layer is added).
    pub entrance_index: u16,
    /// `sceneLayer`.
    pub scene_layer: usize,
    /// `linkAge == LINK_AGE_ADULT`.
    pub adult: bool,
    /// `dayTime` (`CLOCK_TIME`), and `nightFlag` (`Play_Init`, `Environment_Init` and
    /// `Environment_Update` set it: crate::clock).
    pub day_time: u16,
    pub night_flag: bool,
    /// `skyboxTime`: the time the sky and the lights show (crate::clock); `nextDayTime` (the
    /// Sun's Song's next noon or midnight, then the countdown to its sound,
    /// `crate::clock::NEXT_TIME_*`); `sunsSongState` (`crate::clock::SUNSSONG_*`); `dogIsLost`.
    pub skybox_time: u16,
    pub next_day_time: u16,
    pub suns_song_state: i16,
    pub dog_is_lost: bool,
    /// `dogParams`: the params of the dog following Link (`En_Dog`), 0 for none; Player respawns
    /// it behind him on the next scene (bits 8 to 11 the dog's index, bit 15 its ability to
    /// follow).
    pub dog_params: i16,
    /// `respawn[RESPAWN_MODE_MAX]` and `respawnFlag` (0: a normal entrance; 1..3: respawn from
    /// that mode + 1; negative: the last entrance).
    pub respawn: [RespawnData; 3],
    pub respawn_flag: i32,
    /// `entranceSpeed`: Player's speed through the exit, for the walk-in on the other side.
    pub entrance_speed: f32,
    /// `entranceSound`: what Player plays at its init on the other side (a door's).
    pub entrance_sound: u16,
    /// `nextTransitionType` (`TRANS_NEXT_TYPE_DEFAULT` for the entrance table's).
    pub next_transition_type: u8,
    /// `transFadeDuration`, `transWipeSpeed`.
    pub trans_fade_duration: u16,
    pub trans_wipe_speed: u8,
    /// `retainWeatherMode`, `showTitleCard`.
    pub retain_weather_mode: bool,
    pub show_title_card: bool,
    /// `seqId`, `natureAmbienceId`: the music and the nature ambience the last scene started
    /// (`Play_Init`), `NA_BGM_DISABLED` and `NATURE_ID_DISABLED` once they've faded out (a
    /// scene left without `ENTRANCE_INFO_CONTINUE_BGM_FLAG`, a new game). `forcedSeqId`: what
    /// the next scene plays instead of its own (`Environment_ForcePlaySequence`),
    /// `NA_BGM_GENERAL_SFX` for none.
    pub seq_id: u8,
    pub nature_ambience_id: u8,
    pub forced_seq_id: u16,
    /// `cutsceneIndex`: 0 for none, 0xFFF0 and up for a scene's cutscene layer
    /// (`SCENE_LAYER_CUTSCENE_FIRST + (cutsceneIndex & 0xF)`), 0xFFFD while a script plays. The
    /// file select's new file enters with 0xFFF1, the opening on Link's house's layer 5
    /// ([`SaveContext::file_select_new`]); `SaveContext::new` enters with 0.
    pub cutscene_index: u16,
    /// `nextCutsceneIndex` (0xFFEF: none), `cutsceneTrigger` (1 an actor's script, 2 an
    /// entrance's), `cutsceneTransitionControl`.
    pub next_cutscene_index: u16,
    pub cutscene_trigger: u8,
    pub cutscene_transition_control: u8,
    /// `chamberCutsceneNum` (`CHAMBER_CS_*`): which medallion's cutscene the Chamber of the
    /// Sages' layers 0 to 3 play (`Demo_Sa`, `Demo_Du`, `En_Ru2`, `En_Nb`, `Demo_Im` read it
    /// outside a cutscene layer). Not in the save: `SaveContext_Init` (`z_common_data.c:30`) and
    /// the file select start it at `CHAMBER_CS_FOREST`; `z_demo.c`'s destinations 29 to 31 and
    /// `Door_Warp1`'s boss warps set it.
    pub chamber_cutscene_num: u8,
    /// `R_EXITED_SCENE_RIDING_HORSE` (`AREG(6)`, `regs.h`): Link left the last scene on Epona
    /// (Player's exit check while riding), so the next `Play_Init` starts him on her
    /// (`Horse_SetupInGameplay`); `En_Horse`'s init, the dismount and `En_In`'s race clear it. A
    /// debug register in the C, outliving the play states: the port keeps it here, beside the
    /// save, so `Play_Init` reads it. Not in the save.
    pub r_exited_scene_riding_horse: bool,
    /// `minigameState`: 1 horseback archery running (its score on the HUD), 3 its end (the
    /// Gerudo's Fortress spawns the horse back: `oot_game::horse`). Not in the save.
    pub minigame_state: u8,
    /// `minigameScore`: the points of the horseback archery (`En_Ge1` reads them after the ride and
    /// keeps the best in `highScores[HS_HBA]`). Not in the save.
    pub minigame_score: u16,
    /// `gameMode` (`GAMEMODE_NORMAL` 0), `fileNum` (0xFF for the map select's file).
    pub game_mode: u8,
    pub file_num: i32,
    /// `eventChkInf`, `itemGetInf`, `infTable`: the story and conversation flags.
    pub event_chk_inf: [u16; 14],
    pub item_get_inf: [u16; 4],
    pub inf_table: [u16; 30],
    /// `eventInf`: the flags of an event in progress (a minigame, the marathon), which a game
    /// over clears.
    pub event_inf: [u16; 4],
    /// `playerName`, in the file select's character codes.
    pub player_name: [u8; 8],
    /// `deaths`.
    pub deaths: u16,
    /// `naviTimer`: counts play frames outside cutscenes (`func_80A053F0`, to 25800); between 600
    /// and 3000 Navi has her C-Up text (`QuestHint_GetNaviTextId`), and talking to her with it sets
    /// 3001.
    pub navi_timer: u16,
    /// `healthCapacity`, `health` (16 a heart), `healthAccumulator` (health still to add).
    pub health_capacity: i16,
    pub health: i16,
    pub health_accumulator: i16,
    /// `magicLevel` (0: none, or a file just loaded; 1 the meter; 2 double), `magic` (what's left;
    /// `crate::magic`).
    pub magic_level: i8,
    pub magic: i8,
    /// `isMagicAcquired`, `isDoubleMagicAcquired`, `isDoubleDefenseAcquired`.
    pub is_magic_acquired: bool,
    pub is_double_magic_acquired: bool,
    pub is_double_defense_acquired: bool,
    /// `rupees`, `rupeeAccumulator` (rupees still to add or take).
    pub rupees: i16,
    pub rupee_accumulator: i16,
    /// `timerState` (`TIMER_STATE_*`), `timerSeconds`, `subTimerState` (`SUBTIMER_STATE_*`),
    /// `subTimerSeconds`, `timerX`, `timerY` (by `TIMER_ID_MAIN`, `TIMER_ID_SUB`): the HUD's
    /// timers (`Interface_SetTimer`, `Interface_SetSubTimer`).
    pub timer_state: i16,
    pub timer_seconds: i16,
    pub sub_timer_state: i16,
    pub sub_timer_seconds: i16,
    pub timer_x: [i16; 2],
    pub timer_y: [i16; 2],
    /// `swordHealth` (Biggoron's Sword), `bgsFlag`.
    pub sword_health: u16,
    pub bgs_flag: bool,
    /// `childEquips`, `adultEquips` (what `Inventory_SwapAgeEquipment` swaps in), `equips`.
    pub child_equips: ItemEquips,
    pub adult_equips: ItemEquips,
    pub equips: ItemEquips,
    /// `inventory`.
    pub inventory: Inventory,
    /// `sceneFlags`, by scene id.
    pub scene_flags: Vec<SavedSceneFlags>,
    /// `gsFlags`: the Gold Skulltulas' tokens taken, a byte of flags per index (a scene's
    /// number + 1 in the placed ones' params), four to a word (`GET_GS_FLAGS`, `SET_GS_FLAGS`).
    pub gs_flags: [i32; 6],
    /// `savedSceneId`.
    pub saved_scene_id: u16,
    /// `mapIndex`: the dungeon whose items `Item_Give` counts, or the overworld area's minimap
    /// (`Map_Init`, `crate::map`; other scenes keep the last one's).
    pub map_index: u16,
    /// `worldMapArea` (`WorldMapArea`): the scene's area on the pause menu's world map.
    pub world_map_area: u8,
    /// `buttonStatus` (B, the C buttons, A; `BTN_ENABLED` 0, `BTN_DISABLED` 0xFF).
    pub button_status: [u8; 5],
    /// `forceRisingButtonAlphas`, `nextHudVisibilityMode`, `hudVisibilityMode`, `hudVisibilityModeTimer`, `prevHudVisibilityMode`: the interface's alpha
    /// type (`Interface_ChangeHudVisibilityMode`), its fade step and the type to go back to.
    pub force_rising_button_alphas: u8,
    /// `envHazardTextTriggerFlags` (`ENV_HAZARD_TEXT_TRIGGER_*`): the hot room's and the iron
    /// boots' underwater texts shown once (`Player_GetEnvironmentalHazard`).
    pub env_hazard_text_trigger_flags: u8,
    pub next_hud_visibility_mode: u16,
    pub hud_visibility_mode: u16,
    pub hud_visibility_mode_timer: u16,
    pub prev_hud_visibility_mode: u16,
    /// `magicState`, `prevMagicState` (`crate::magic`'s `MAGIC_STATE_*`), `magicCapacity` (the
    /// meter's width), `magicFillTarget` (where a fill stops: the whole meter, or the saved amount
    /// after a load), `magicTarget` (where an addition or a consumption stops): the meter's state,
    /// outside the save.
    pub magic_state: i16,
    pub prev_magic_state: i16,
    pub magic_capacity: i16,
    pub magic_fill_target: i16,
    pub magic_target: i16,
    /// `nayrusLoveTimer`: how long Nayru's Love has shielded Link (0 not, over at 1200), outside
    /// the save.
    pub nayrus_love_timer: i16,
    /// `language`: English.
    pub language: u8,
    /// `soundSetting`, `zTargetSetting`: the SRAM header's (`Sram_InitSram`); stereo and
    /// "Switch", which a fresh header gives, are what the port plays with.
    pub sound_setting: u8,
    pub z_target_setting: u8,
    // The rest of `Save` (`save.h`), which nothing ported reads: kept so that a slot read back
    // (`Sram_OpenSave`) is written back the same (`Sram_WriteSave`, crate::sram).
    /// `totalDays`, `bgsDayCount`: the days passed (crate::clock).
    pub total_days: i32,
    pub bgs_day_count: i32,
    /// `playerData.newf`: "ZELDAZ" in a file that exists (`Sram_InitSave`).
    pub newf: [u8; 6],
    /// `playerData.n64ddFlag`, `unk_3B` (`sNewSavePlayerData`'s `unk_1F`),
    /// `ocarinaGameRoundNum`, `unk_54` (`unk_38`), `unk_58` (`unk_3C`).
    pub n64dd_flag: i16,
    pub unk_3b: u8,
    pub ocarina_game_round_num: u8,
    pub unk_54: u32,
    pub unk_58: [u8; 0x0E],
    /// `fw`.
    pub fw: FaroresWindData,
    /// `unk_E8C`, `unk_EB4`.
    pub unk_e8c: [u8; 0x10],
    pub unk_eb4: [u8; 0x4],
    /// `highScores` (`HS_*`).
    pub high_scores: [i32; 7],
    /// `unk_F34`, `worldMapAreaData` ("area_arrival"), `unk_F3C`.
    pub unk_f34: [u8; 0x4],
    pub world_map_area_data: u32,
    pub unk_f3c: [u8; 0x4],
    /// `scarecrowLongSongSet`, `scarecrowLongSong`, `unk_12A1`, `scarecrowSpawnSongSet`,
    /// `scarecrowSpawnSong`, `unk_1346` (the scarecrows' songs as `MemCopy` writes them: eight
    /// bytes a note, `ocarina::notes_to_bytes`).
    pub scarecrow_long_song_set: u8,
    pub scarecrow_long_song: [u8; 0x360],
    pub unk_12a1: [u8; 0x24],
    pub scarecrow_spawn_song_set: u8,
    pub scarecrow_spawn_song: [u8; 0x80],
    pub unk_1346: [u8; 0x2],
    /// `horseData`.
    pub horse_data: HorseData,
    /// `checksum` (`Sram_WriteSave`).
    pub checksum: u16,
}

/// `EVENTCHKINF_A8` (`save.h`): the Deku Tree's intro seen.
pub const EVENTCHKINF_A8: u16 = 0xA8;

/// `gGsFlagsMasks`, `gGsFlagsShifts` (`z_inventory.c`).
pub const GS_FLAGS_MASKS: [u32; 4] = [0x0000_00FF, 0x0000_FF00, 0x00FF_0000, 0xFF00_0000];
pub const GS_FLAGS_SHIFTS: [u32; 4] = [0, 8, 16, 24];

/// `GAMEMODE_NORMAL` (`save.h`).
pub const GAMEMODE_NORMAL: u8 = 0;
/// `GAMEMODE_TITLE_SCREEN`: the title and its demos; `GAMEMODE_FILE_SELECT`: the next transition's
/// end goes to the file select.
pub const GAMEMODE_TITLE_SCREEN: u8 = 1;
pub const GAMEMODE_FILE_SELECT: u8 = 2;
/// `GAMEMODE_END_CREDITS`: from the ending on.
pub const GAMEMODE_END_CREDITS: u8 = 3;

/// `LANGUAGE_ENG`.
pub const LANGUAGE_ENG: u8 = 0;

/// `EVENTCHKINF_04` (`save.h`: 0x04): Mido has let Link through to the Deku Tree. Set by
/// `EnMd_BlockPath` (`z_en_md.c:743`) when his text 0x1033 (Link wearing the Kokiri Sword and the
/// Deku Shield) closes; from then on he stands at his path's last point (`EnMd_SetMovedPos`).
pub const EVENTCHKINF_04: u16 = 0x04;
/// `EVENTCHKINF_05` (`save.h`: 0x05): the Deku Tree has opened his mouth. Set by
/// `func_808BC9EC` (`z_bg_treemouth.c`) when Link answers the tree's question with the first
/// choice; from then on `func_808BC8B8` holds the mouth open (`unk_168` 1).
pub const EVENTCHKINF_05: u16 = 0x05;
/// `EVENTCHKINF_07` (0x07): the Deku Tree is dead. Set with `EVENTCHKINF_09` and the Kokiri
/// Emerald by `Door_Warp1`'s blue warp out of Gohma's room (`z_door_warp1.c`, `SCENE_DEKU_TREE_BOSS`).
/// The tree and his mouth are drawn with env alpha 2150 instead of 500
/// (`Scene_DrawConfigKokiriForest`, `BgTreemouth_Draw`).
pub const EVENTCHKINF_07: u16 = 0x07;
/// `EVENTCHKINF_09` (0x09): set with `EVENTCHKINF_07` by the same blue warp.
pub const EVENTCHKINF_09: u16 = 0x09;
/// `EVENTCHKINF_0C` (0x0C): Link has met the Deku Tree. Set by `func_808BC8B8` as it starts the
/// first talk's cutscene (`gDekuTreeMeetingCs`).
pub const EVENTCHKINF_0C: u16 = 0x0C;
/// `EVENTCHKINF_OBTAINED_ZELDAS_LETTER`: Zelda's letter obtained (`(4 << 4) | 0`).
pub const EVENTCHKINF_OBTAINED_ZELDAS_LETTER: u16 = 0x40;
/// `EVENTCHKINF_ZELDA_FLED_CASTLE`, `EVENTCHKINF_C4` (`save.h`), set by `Sram_InitDebugSave`.
pub const EVENTCHKINF_ZELDA_FLED_CASTLE: u16 = 0x80;
pub const EVENTCHKINF_C4: u16 = 0xC4;
/// `EVENTCHKINF_CREATED_RAINBOW_BRIDGE` (`save.h`): the sages have made the bridge to Ganon's Castle.
pub const EVENTCHKINF_CREATED_RAINBOW_BRIDGE: u16 = 0x4D;
/// `INFTABLE_INDEX_1DX` (29): `infTable[29]` is 1 while the B button has had no sword since
/// the file began or lost it (`Sram_InitNewSave`, `Inventory_DeleteEquipment`); the pause
/// menu's equipment screen clears it when it equips a sword. `func_80083108` only gives B
/// back its stored item while it's 0.
pub const INFTABLE_INDEX_1DX: usize = 29;
/// `ENTR_LINKS_HOUSE_0` (`entrance_table.h`, row 0x0BB): Link's house, by his bed.
pub const ENTR_LINKS_HOUSE_0: u16 = 0x0BB;
/// `ENTR_LOAD_OPENING` (`scene.h`: -1): `Play_Init` goes to the title screen instead.
pub const ENTR_LOAD_OPENING: u16 = 0xFFFF;
/// `SCENE_LINKS_HOUSE` (`scene_table.h`).
pub const SCENE_LINKS_HOUSE: u16 = 0x34;
/// `MAGIC_NORMAL_METER`.
pub const MAGIC_NORMAL_METER: i8 = 0x30;
/// `ENTR_HYRULE_FIELD_0` (`entrance_table.h`, row 0x0CD): where `Sram_InitDebugSave` enters.
pub const ENTR_HYRULE_FIELD_0: u16 = 0x0CD;
/// `SCENE_WATER_TEMPLE` (`scene_table.h`, 0x05): the scene whose switch 0x1E the new saves set
/// (the water at its lowest).
pub const SCENE_WATER_TEMPLE: usize = 0x05;
pub const SCENE_SPIRIT_TEMPLE: usize = 0x06;
pub const SCENE_SHADOW_TEMPLE: usize = 0x07;
/// `FILENAME_SPACE` (`message.h`, `!OOT_NTSC`).
pub const FILENAME_SPACE: u8 = 0x3E;
/// `Sram_InitNewSave`'s and `Sram_InitDebugSave`'s Epona: Hyrule Field, (-1840, 72, 5497),
/// facing -0x6AD9.
pub const SRAM_HORSE_DATA: HorseData = HorseData { scene_id: crate::play_scene::SCENE_HYRULE_FIELD as i16, pos: [-1840, 72, 5497], angle: -0x6AD9 };

pub use crate::item::{QUEST_KOKIRI_EMERALD, QUEST_MEDALLION_FOREST};

/// A debug save preset: story flags and items set on a new save, standing in for events that
/// aren't playable yet (the Deku Tree's talk is a cutscene, and there are no cutscenes until
/// Phase 4; there's no pause menu to equip with). Not in the game.
pub struct SavePreset {
    pub name: &'static str,
    pub about: &'static str,
    pub apply: fn(&mut SaveContext),
}

/// What a save that has met the Deku Tree has from the story before it: the Kokiri Sword (from
/// its chest, `Item_Give(ITEM_SWORD_KOKIRI)`) and the Deku Shield (from the shop,
/// `Item_Give(ITEM_SHIELD_DEKU)`), both owned (`OWNED_EQUIP_FLAG`: `inventory.equipment` bits
/// 0 and 4) and equipped as the pause menu's equipment screen equips them
/// (`z_kaleido_equipment.c`: `Inventory_ChangeEquipment(EQUIP_TYPE_SWORD,
/// EQUIP_VALUE_SWORD_KOKIRI)`, `infTable[INFTABLE_INDEX_1DX] = 0`, `buttonItems[0] =
/// ITEM_SWORD_KOKIRI`; and `Inventory_ChangeEquipment(EQUIP_TYPE_SHIELD,
/// EQUIP_VALUE_SHIELD_DEKU)`): `equips.equipment` nibbles 0 and 1 are 1. Mido lets Link past
/// with both worn (`z_en_md.c`: `CUR_EQUIP_VALUE(EQUIP_TYPE_SHIELD) == EQUIP_VALUE_SHIELD_DEKU &&
/// CUR_EQUIP_VALUE(EQUIP_TYPE_SWORD) == EQUIP_VALUE_SWORD_KOKIRI`).
/// `gEquipAgeReqs` (`z_kaleido_scope.c`): who can wear each equipment type's pieces
/// (column 0 is the upgrades'), 9 either age, else `LINK_AGE_ADULT` 0 or `LINK_AGE_CHILD` 1.
pub const EQUIP_AGE_REQS: [[u8; 4]; 4] = [[0, 1, 0, 0], [9, 1, 9, 0], [0, 9, 0, 0], [9, 9, 0, 0]];
/// `LINK_AGE_ADULT`, `LINK_AGE_CHILD`.
pub const LINK_AGE_ADULT: u8 = 0;
pub const LINK_AGE_CHILD: u8 = 1;

/// `ChamberCutsceneNum` (`save.h:350-357`): the Chamber of the Sages' medallion cutscenes.
pub const CHAMBER_CS_FOREST: u8 = 0;
pub const CHAMBER_CS_FIRE: u8 = 1;
pub const CHAMBER_CS_WATER: u8 = 2;
pub const CHAMBER_CS_SPIRIT: u8 = 3;
pub const CHAMBER_CS_SHADOW: u8 = 4;
pub const CHAMBER_CS_LIGHT: u8 = 5;

/// `INFTABLE_SARIA_GREETED_LINK` (`save.h`: 0x00): set when Saria's greeting
/// (`gKokiriForestSariaGreetingCs`, `EnSa_BecomeIdle`) ends, the first time Link leaves his house.
pub const INFTABLE_SARIA_GREETED_LINK: u16 = 0x00;

/// Every preset past Link's first walk out of his house: Saria's greeting over.
pub fn left_the_house(s: &mut SaveContext) {
    s.set_inf_table(INFTABLE_SARIA_GREETED_LINK);
}

pub fn kokiri_sword_and_deku_shield(s: &mut SaveContext) {
    left_the_house(s);
    item_give(s, None, ITEM_SWORD_KOKIRI);
    item_give(s, None, ITEM_SHIELD_DEKU);
    s.equip_from_pause_menu(EQUIP_TYPE_SWORD, EQUIP_VALUE_SWORD_KOKIRI);
    s.equip_from_pause_menu(EQUIP_TYPE_SHIELD, EQUIP_VALUE_SHIELD_DEKU);
}

/// The debug save presets (`--preset` in the game and the sandbox).
pub const SAVE_PRESETS: &[SavePreset] = &[
    SavePreset {
        name: "deku-tree-open",
        about: "the Kokiri Sword and the Deku Shield owned and equipped, Mido stepped aside (EVENTCHKINF_04), the Deku Tree met and his mouth open (EVENTCHKINF_0C, EVENTCHKINF_05), as after his first talk's cutscenes",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
        },
    },
    SavePreset {
        name: "deku-tree-dead",
        about: "deku-tree-open, and the Deku Tree dead with the Kokiri Emerald (EVENTCHKINF_07, EVENTCHKINF_09, QUEST_KOKIRI_EMERALD), as after Gohma's blue warp: her heart container taken first (four hearts; her room cleared, its collectible flag 0x1F)",
        apply: deku_tree_dead,
    },
    SavePreset {
        name: "deku-tree-inside",
        about: "deku-tree-open, and the Deku Tree's intro seen (EVENTCHKINF_A8, sEntranceCutsceneTable's flag for ENTR_DEKU_TREE_0), so entering it plays no cutscene",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
        },
    },
    SavePreset {
        name: "deku-tree-inside-fairy",
        about: "deku-tree-inside, and a fairy in the first bottle (ITEM_BOTTLE_FAIRY in SLOT_BOTTLE_1), which revives Link once (Inventory_ConsumeFairy)",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            s.inventory.items[crate::item::SLOT_BOTTLE_1] = crate::item::ITEM_BOTTLE_FAIRY;
        },
    },
    SavePreset {
        name: "deku-tree-sticks",
        about: "deku-tree-inside, and ten Deku Sticks (Item_Give(ITEM_DEKU_STICKS_10)) on C-Left, as the pause menu equips them (GAME-05 milestone 4b)",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            item_give(s, None, ITEM_DEKU_STICKS_10);
            s.equip_item_on_c_left(ITEM_DEKU_STICK);
        },
    },
    SavePreset {
        name: "deku-tree-slingshot",
        about: "deku-tree-sticks, and ten Deku nuts (Item_Give(ITEM_DEKU_NUTS_10)) on C-Down and the Fairy Slingshot with 30 seeds (Item_Give(ITEM_SLINGSHOT)) on C-Right, as the pause menu equips them (GAME-05 milestone 5a): ready to use",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            item_give(s, None, ITEM_DEKU_STICKS_10);
            s.equip_item_on_c(0, ITEM_DEKU_STICK);
            item_give(s, None, ITEM_DEKU_NUTS_10);
            s.equip_item_on_c(1, ITEM_DEKU_NUT);
            item_give(s, None, ITEM_SLINGSHOT);
            s.equip_item_on_c(2, ITEM_SLINGSHOT);
        },
    },
    SavePreset {
        name: "deku-tree-gohma",
        about: "deku-tree-slingshot, for Queen Gohma's room (ENTR_DEKU_TREE_BOSS_0): the Kokiri Sword and Deku Shield, sticks on C-Left, nuts on C-Down, the slingshot on C-Right, three hearts; her battle not begun, so her intro plays whole (GAME-05 milestone 6a)",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            item_give(s, None, ITEM_DEKU_STICKS_10);
            s.equip_item_on_c(0, ITEM_DEKU_STICK);
            item_give(s, None, ITEM_DEKU_NUTS_10);
            s.equip_item_on_c(1, ITEM_DEKU_NUT);
            item_give(s, None, ITEM_SLINGSHOT);
            s.equip_item_on_c(2, ITEM_SLINGSHOT);
        },
    },
    SavePreset {
        name: "deku-tree-gohma-again",
        about: "deku-tree-gohma with her battle begun (EVENTCHKINF_BEGAN_GOHMA_BATTLE), as after a game over in her room: her intro skips the slab's fall and the look at her, and shows no title card (GAME-05 milestone 6a)",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            item_give(s, None, ITEM_DEKU_STICKS_10);
            s.equip_item_on_c(0, ITEM_DEKU_STICK);
            item_give(s, None, ITEM_DEKU_NUTS_10);
            s.equip_item_on_c(1, ITEM_DEKU_NUT);
            item_give(s, None, ITEM_SLINGSHOT);
            s.equip_item_on_c(2, ITEM_SLINGSHOT);
            // EVENTCHKINF_BEGAN_GOHMA_BATTLE (save.h).
            s.set_event_chk_inf(0x70);
        },
    },
    SavePreset {
        name: "deku-tree-gohma-cleared",
        about: "deku-tree-gohma-again, and Queen Gohma beaten: her room (SCENE_DEKU_TREE_BOSS, room 1) cleared and its heart container taken (collectible flag 0x1F, four hearts), so her init leaves the blue warp (GAME-05 milestone 6b)",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            item_give(s, None, ITEM_DEKU_STICKS_10);
            s.equip_item_on_c(0, ITEM_DEKU_STICK);
            item_give(s, None, ITEM_DEKU_NUTS_10);
            s.equip_item_on_c(1, ITEM_DEKU_NUT);
            item_give(s, None, ITEM_SLINGSHOT);
            s.equip_item_on_c(2, ITEM_SLINGSHOT);
            // EVENTCHKINF_BEGAN_GOHMA_BATTLE (save.h).
            s.set_event_chk_inf(0x70);
            // SCENE_DEKU_TREE_BOSS (0x11): BossGoma_Defeated's Flags_SetClear(room 1) and
            // Item_B_Heart's Flags_SetCollectible(0x1F), as Play_SaveSceneFlags keeps them.
            s.scene_flags[0x11].clear |= 1 << 1;
            s.scene_flags[0x11].collect |= 1 << 0x1F;
            // GI_HEART_CONTAINER_2: Item_Give(ITEM_HEART_CONTAINER).
            item_give(s, None, crate::item::ITEM_HEART_CONTAINER);
        },
    },
    SavePreset {
        name: "deku-tree-slingshot-owned",
        about: "deku-tree-sticks, ten Deku nuts on C-Down, and the Fairy Slingshot with 30 seeds owned but on no button, as room 10's chest leaves it: the pause menu equips it (GAME-05 milestone 5b)",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            item_give(s, None, ITEM_DEKU_STICKS_10);
            s.equip_item_on_c(0, ITEM_DEKU_STICK);
            item_give(s, None, ITEM_DEKU_NUTS_10);
            s.equip_item_on_c(1, ITEM_DEKU_NUT);
            item_give(s, None, ITEM_SLINGSHOT);
        },
    },
    SavePreset {
        name: "deku-tree-compass",
        about: "deku-tree-inside, the Deku Tree's compass (Item_Give(ITEM_DUNGEON_COMPASS) at mapIndex 0), and its 3F, 2F and 1F visited with rooms 0, 1 and 2 (sceneFlags[0].floors, .rooms), as after a climb to the second floor's rooms: the pause menu's map page shows those floors and the chests' marks (GAME-05 milestone 5b-2)",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            item_give(s, None, crate::item::ITEM_DUNGEON_COMPASS);
            // The Deku Tree's floors 3 (3F), 4 (2F) and 5 (1F) (`sFloorID`), as Map_Update marks
            // them; rooms 0 (the central room, on 3F to 1F), 1 and 2 (2F), as Map_InitRoomData.
            let f = &mut s.scene_flags[0];
            f.floors |= (1 << 3) | (1 << 4) | (1 << 5);
            f.rooms |= (1 << 0) | (1 << 1) | (1 << 2);
        },
    },
    SavePreset {
        name: "deku-tree-quarter-heart",
        about: "deku-tree-inside with a quarter heart left (health 4): the next hit kills Link and the game over follows (GAME-05 milestone 5b-2)",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            s.health = 4;
        },
    },
    SavePreset {
        name: "deku-tree-save",
        about: "deku-tree-inside, the Fairy Slingshot with 30 seeds owned on no button, and two hearts (health 0x20): the pause menu equips it and saves, and the file loads back with three (Sram_OpenSave) (GAME-05 milestone 5c)",
        apply: |s| {
            kokiri_sword_and_deku_shield(s);
            s.set_event_chk_inf(EVENTCHKINF_04);
            s.set_event_chk_inf(EVENTCHKINF_0C);
            s.set_event_chk_inf(EVENTCHKINF_05);
            s.set_event_chk_inf(EVENTCHKINF_A8);
            item_give(s, None, ITEM_SLINGSHOT);
            s.health = 0x20;
        },
    },
    SavePreset {
        name: "sword-and-40-rupees",
        about: "the Kokiri Sword owned and worn and 40 rupees, what a new save has on its way to the Kokiri shop (GAME-03 milestone 3); no shield, Mido still blocking",
        apply: |s| {
            left_the_house(s);
            item_give(s, None, ITEM_SWORD_KOKIRI);
            s.equip_from_pause_menu(EQUIP_TYPE_SWORD, EQUIP_VALUE_SWORD_KOKIRI);
            s.rupees = 40;
        },
    },
    SavePreset {
        name: "castle-egg",
        about: "deku-tree-dead, the castle's intro seen (EVENTCHKINF_A5), Malon met in the market and at the castle (INFTABLE_TALKED_TO_MALON_FIRST_TIME, EVENTCHKINF_TALKED_TO_MALON_FIRST_TIME, INFTABLE_MALON_SPAWNED_AT_HYRULE_CASTLE) and the Weird Egg from her (EVENTCHKINF_RECEIVED_WEIRD_EGG, ITEM_WEIRD_EGG) on C-Left, 20 rupees (GAME-07 milestone 2)",
        apply: |s| {
            castle_preset(s);
            s.equip_item_on_c_left(crate::item::ITEM_WEIRD_EGG);
        },
    },
    SavePreset {
        name: "castle-cucco",
        about: "castle-egg, the egg hatched at dawn (Inventory_ReplaceItem: ITEM_CHICKEN on C-Left), as the Cucco to wake Talon by the castle's crates (GAME-07 milestone 2)",
        apply: |s| {
            castle_preset(s);
            crate::item::inventory_replace_item(s, crate::item::ITEM_WEIRD_EGG, crate::item::ITEM_CHICKEN);
            s.equip_item_on_c_left(crate::item::ITEM_CHICKEN);
        },
    },
    SavePreset {
        name: "castle-courtyard",
        about: "castle-cucco, Talon woken and gone home (EVENTCHKINF_TALON_RETURNED_FROM_CASTLE), and the Fairy Ocarina from Saria (ITEM_OCARINA_FAIRY) on C-Down, as Link comes out of the drain into the guards' courtyard on his way to Zelda (GAME-07 milestone 4)",
        apply: |s| {
            castle_preset(s);
            crate::item::inventory_replace_item(s, crate::item::ITEM_WEIRD_EGG, crate::item::ITEM_CHICKEN);
            s.equip_item_on_c_left(crate::item::ITEM_CHICKEN);
            // save.h: EVENTCHKINF_TALON_RETURNED_FROM_CASTLE 0x14.
            s.set_event_chk_inf(0x14);
            item_give(s, None, crate::item::ITEM_OCARINA_FAIRY);
            s.equip_item_on_c(1, crate::item::ITEM_OCARINA_FAIRY);
        },
    },
    SavePreset {
        name: "zeldas-letter",
        about: "castle-courtyard, and Zelda's talk over: Zelda's Letter (Item_Give(ITEM_ZELDAS_LETTER) in place of the Cucco, on C-Left) and EVENTCHKINF_OBTAINED_ZELDAS_LETTER: Impa waits by her courtyard's entrance (GAME-07 milestone 4)",
        apply: |s| {
            castle_preset(s);
            crate::item::inventory_replace_item(s, crate::item::ITEM_WEIRD_EGG, crate::item::ITEM_CHICKEN);
            s.set_event_chk_inf(0x14);
            item_give(s, None, crate::item::ITEM_OCARINA_FAIRY);
            s.equip_item_on_c(1, crate::item::ITEM_OCARINA_FAIRY);
            item_give(s, None, crate::item::ITEM_ZELDAS_LETTER);
            s.equip_item_on_c_left(crate::item::ITEM_ZELDAS_LETTER);
            // save.h: EVENTCHKINF_OBTAINED_ZELDAS_LETTER 0x40.
            s.set_event_chk_inf(0x40);
        },
    },
    SavePreset {
        name: "kakariko-letter",
        about: "zeldas-letter, and Impa's lullaby over (EVENTCHKINF_59, Item_Give(ITEM_SONG_LULLABY)), as Link leaves Hyrule Field's goodbye for Kakariko with the letter for its gate guard (GAME-07 milestone 5)",
        apply: |s| {
            castle_preset(s);
            crate::item::inventory_replace_item(s, crate::item::ITEM_WEIRD_EGG, crate::item::ITEM_CHICKEN);
            s.set_event_chk_inf(0x14);
            item_give(s, None, crate::item::ITEM_OCARINA_FAIRY);
            s.equip_item_on_c(1, crate::item::ITEM_OCARINA_FAIRY);
            item_give(s, None, crate::item::ITEM_ZELDAS_LETTER);
            s.equip_item_on_c_left(crate::item::ITEM_ZELDAS_LETTER);
            s.set_event_chk_inf(0x40);
            // save.h: EVENTCHKINF_59 0x59 (DemoIm's lullaby script started); ITEM_SONG_LULLABY
            // (item.h: 0x60), Item_Give's quest bit.
            s.set_event_chk_inf(0x59);
            item_give(s, None, 0x60);
        },
    },
    SavePreset {
        name: "graveyard-lullaby",
        about: "kakariko-letter, and milestone 5's run over: Kakariko's intro seen (EVENTCHKINF_A3) and the letter shown at the gate (INFTABLE_76), 20 rupees: Link with Zelda's Lullaby on his way to the graveyard (GAME-07 milestone 6)",
        apply: |s| {
            castle_preset(s);
            crate::item::inventory_replace_item(s, crate::item::ITEM_WEIRD_EGG, crate::item::ITEM_CHICKEN);
            s.set_event_chk_inf(0x14);
            item_give(s, None, crate::item::ITEM_OCARINA_FAIRY);
            s.equip_item_on_c(1, crate::item::ITEM_OCARINA_FAIRY);
            item_give(s, None, crate::item::ITEM_ZELDAS_LETTER);
            s.equip_item_on_c_left(crate::item::ITEM_ZELDAS_LETTER);
            s.set_event_chk_inf(0x40);
            s.set_event_chk_inf(0x59);
            item_give(s, None, 0x60);
            // save.h: EVENTCHKINF_A3 (sEntranceCutsceneTable's flag for ENTR_KAKARIKO_VILLAGE_0),
            // INFTABLE_76 (En_Heishi2's gate opened with the letter).
            s.set_event_chk_inf(0xA3);
            s.set_inf_table(0x76);
        },
    },
    SavePreset {
        name: "graveyard-sun",
        about: "graveyard-lullaby, and milestone 6's run over: the graveyard's intro seen (EVENTCHKINF_B6), the royal tomb open (EVENTCHKINF_1D), the Sun's Song taught (Item_Give(ITEM_SONG_SUN), EVENTCHKINF_5A: its last part seen) (GAME-07 milestone 6)",
        apply: graveyard_sun,
    },
    SavePreset {
        name: "meadow-saria",
        about: "graveyard-sun, and GAME-08 milestone 1's run over: the Lost Woods' owl met (its switch flag 7), the meadow's Wolfos killed (switch flag 0x1F, its gate down), Saria's Song taught (Item_Give(ITEM_SONG_SARIA)); and the Fairy Slingshot with its 30 seeds (from the Deku Tree, which the castle's presets leave out) on C-Right (GAME-08 milestone 2)",
        apply: meadow_saria,
    },
    SavePreset {
        name: "lost-woods-games",
        about: "meadow-saria, and GAME-08 milestone 2's run over: the stump Skull Kid's piece of heart (ITEMGETINF_16), the memory game won (ITEMGETINF_17, its piece of heart, ocarinaGameRoundNum 3) and the target scrub's 40 seed bag (ITEMGETINF_1D, Item_Give(ITEM_BULLET_BAG_40): full), 26 rupees (GAME-08 milestone 3)",
        apply: lost_woods_games,
    },
    SavePreset {
        name: "ranch-epona",
        about: "lost-woods-games, and GAME-08 milestone 3's run over (Phase 9's end): the ranch's intro seen (EVENTCHKINF_B4), Malon's talks (EVENTCHKINF_TALKED_TO_CHILD_MALON_AT_RANCH, _CAN_LEARN_EPONAS_SONG, INFTABLE_TOLD_EPONA_IS_SCARED), Epona's Song (Item_Give(ITEM_SONG_EPONA)), Talon's Super Cucco game won (INFTABLE_TALKED_TO_TALON_IN_RANCH_HOUSE, ITEMGETINF_TALON_BOTTLE, Item_Give(ITEM_BOTTLE_MILK_FULL)), 16 rupees (Phase 10)",
        apply: ranch_epona,
    },
    SavePreset {
        name: "cavern-bombs",
        about: "ranch-epona, the Goron's Bracelet (Item_Give(ITEM_STRENGTH_GORONS_BRACELET)) and the 20 bomb bag (Item_Give(ITEM_BOMB_BAG_20): 20 bombs) with the bombs on C-Right: a debug start at Dodongo's Cavern's entrance for GAME-09 milestone 1's run (the story gives the bracelet in milestone 2's Goron City, the bag in the cavern)",
        apply: |s| {
            ranch_epona(s);
            item_give(s, None, crate::item::ITEM_STRENGTH_GORONS_BRACELET);
            item_give(s, None, crate::item::ITEM_BOMB_BAG_20);
            s.equips.button_items[3] = crate::item::ITEM_BOMB;
            s.equips.c_button_slots[2] = crate::item::SLOT_BOMB as u8;
        },
    },
    SavePreset {
        name: "goron-bracelet",
        about: "ranch-epona, and GAME-09 milestone 2's Darunia run over: Darunia's door open (Goron City's switch 0x1B, Zelda's Lullaby at its spot), the Goron's Bracelet (Item_Give(ITEM_STRENGTH_GORONS_BRACELET)); and the trail's and the city's intros seen (EVENTCHKINF_A1, EVENTCHKINF_A6) as on the way there (GAME-09 milestone 2's boulder run)",
        apply: goron_bracelet,
    },
    SavePreset {
        name: "cavern-open",
        about: "goron-bracelet, and GAME-09 milestone 2's boulder run over: the boulder at Dodongo's Cavern's mouth blown up (the trail's switch 4, EVENTCHKINF_23); and the Hylian Shield worn, from the graveyard's shield grave (its chest's treasure flag 0, Item_Give(ITEM_SHIELD_HYLIAN)), which the story chain's presets never opened (GAME-09 milestone 3)",
        apply: cavern_open,
    },
    SavePreset {
        name: "cavern-lobby",
        about: "cavern-open, and Dodongo's Cavern's entrance wall broken (switch 7, EVENTCHKINF_B0): the lobby",
        apply: cavern_lobby,
    },
    SavePreset {
        name: "cavern-upper",
        about: "cavern-lobby, and the way round to the lobby's upper level done: the east corridor's wall (0x1F), the lower Lizalfos (0x05), the ledge's switch (0x19), the west corridor's wall (0x1D), room 2's stairs and room 5 behind; the upper level on the map (floor 6)",
        apply: cavern_upper,
    },
    SavePreset {
        name: "cavern-loop",
        about: "cavern-upper, and the upper level done up to the bomb bag's chest: room 9's wall (0x14), the upper Lizalfos (0x06), rooms 9, 10 and 12 visited (a debug start by the chest in room 9)",
        apply: cavern_loop,
    },
    SavePreset {
        name: "cavern-bomb-bag",
        about: "cavern-loop, and room 9's big chest (En_Box 0x0644, treasure flag 4) opened: the 20 bomb bag (Item_Give(ITEM_BOMB_BAG_20))",
        apply: cavern_bomb_bag,
    },
    SavePreset {
        name: "cavern-boss",
        about: "cavern-jaw, and room 7's block pushed onto switch 0x20, door 20, the fall into room 16's pit to King Dodongo's room (room 7 on the map) (GAME-09 milestone 4's start, at ENTR_DODONGOS_CAVERN_BOSS_0)",
        apply: cavern_boss,
    },
    SavePreset {
        name: "cavern-boss-fight",
        about: "cavern-boss, and GAME-09 milestone 4's King Dodongo run over: a bomb on the cracked floor (Bg_Breakwall 0x4001's switch flag 1, 17 bombs left), the drop and his intro (EVENTCHKINF_BEGAN_KING_DODONGO_BATTLE): the fight's start, beside him",
        apply: cavern_boss_fight,
    },
    SavePreset {
        name: "cavern-boss-beaten",
        about: "cavern-boss-fight and King Dodongo beaten (the room's clear flag: his init leaves the blue warp, the heart container and the lava's cover) (GAME-09 milestone 4's Ruby run's start, a debug start)",
        apply: cavern_boss_beaten,
    },
    SavePreset {
        name: "goron-ruby",
        about: "cavern-boss-beaten, and GAME-09 milestone 4's Ruby run over: the heart container, the blue warp (EVENTCHKINF_25, the Goron's Ruby), gDMTGoronRubyCs, at Death Mountain Trail's spawn 5 (Phase 10's exit; milestones 5 and 6 start from it)",
        apply: goron_ruby,
    },
    SavePreset {
        name: "fairy-fountain",
        about: "goron-ruby, and GAME-09 milestone 6's wall run over: the Great Fairy's wall on Death Mountain's summit bombed open (Bg_Bombwall 0x8003's switch flag 3, 16 bombs left): her fountain's way in (GAME-09 milestone 6's fountain run starts from it)",
        apply: fairy_fountain,
    },
    SavePreset {
        name: "fairy-magic",
        about: "fairy-fountain, and GAME-09 milestone 6's fountain run over: Zelda's Lullaby on the Triforce, gGreatFairyMagicCs and the magic meter (isMagicAcquired, the meter grown and full: magicLevel 1, 0x30), out by the return entrance to the summit (milestone 5 and Phase 11 start from it)",
        apply: fairy_magic,
    },
    SavePreset {
        name: "mq:cavern-stairs",
        about: "Master Quest's: fairy-magic, and GAME-09 milestone 5's falling stairs run over: Dodongo's Cavern's room 2 entered, a bomb by its Bomb Flowers' junction (15 bombs left), the stairs (Bg_Ddan_Kd 0x000B) down: switch 0x0B (the room 14 run starts from it)",
        apply: cavern_stairs,
    },
    SavePreset {
        name: "mq:cavern-song-of-time",
        about: "Master Quest's: fairy-magic and the Song of Time (Item_Give(ITEM_SONG_TIME)): a debug start for Dodongo's Cavern's room 15's time blocks (GAME-09 milestone 5); a child learns it from Zelda at the castle's moat after the three stones",
        apply: |s| {
            fairy_magic(s);
            // ITEM_SONG_TIME (item.h: 0x64).
            item_give(s, None, 0x64);
        },
    },
    SavePreset {
        name: "mq:cavern-rooms",
        about: "Master Quest's: cavern-stairs, and GAME-09 milestone 5's room 14 run over: its gravestone pulled and its chest (En_Box 0x5541, treasure flag 1) opened: GI_SHIELD_HYLIAN, a blue rupee to a Link who has the shield (5 rupees)",
        apply: cavern_rooms,
    },
    SavePreset {
        name: "zora-bottle",
        about: "fairy-magic, Zora's River's falls opened (EVENTCHKINF_39), Zora's Domain's intro seen (EVENTCHKINF_A4) and the bottle of milk on C-Left (the pause menu's): a debug start in the Domain's shallows by the fish for GAME-10 milestone 1's bottle run (the story's empty bottle is King Zora's, milestone 3)",
        apply: |s| {
            zoras_domain(s);
            s.equip_item_on_c_left(crate::item::ITEM_BOTTLE_MILK_FULL);
        },
    },
    SavePreset {
        name: "lake-dive",
        about: "fairy-magic, Lake Hylia's intro seen (EVENTCHKINF_B1) and the silver scale (Item_Give(ITEM_SCALE_SILVER): dives to 240): a debug start for GAME-10 milestone 1's dive (the story's scale is the diving game's, milestone 2)",
        apply: |s| {
            fairy_magic(s);
            s.set_event_chk_inf(0xB1);
            // ITEM_SCALE_SILVER (item.h: 0x53).
            item_give(s, None, 0x53);
        },
    },
    SavePreset {
        name: "zora-diving",
        about: "fairy-magic, Zora's River's falls opened (EVENTCHKINF_39), Zora's Domain's intro seen (EVENTCHKINF_A4) and 50 rupees: a debug start for GAME-10 milestone 2's diving game (20 rupees a game; five rupees fetched win the silver scale)",
        apply: |s| {
            zoras_domain(s);
            s.rupees = 50;
        },
    },
    SavePreset {
        name: "zora-letter",
        about: "fairy-magic, Zora's River's falls opened (EVENTCHKINF_39), Zora's Domain's intro seen (EVENTCHKINF_A4), the diving game won (the silver scale, EVENTCHKINF_38), Ruto's letter taken (EVENTCHKINF_31) and in the first bottle on C-Left: a debug start for GAME-10 milestone 3's King Zora (show it to him: he moves aside)",
        apply: |s| {
            zoras_domain(s);
            diving_game_won(s);
            s.set_event_chk_inf(0x31);
            s.inventory.items[crate::item::SLOT_BOTTLE_1] = crate::item::ITEM_BOTTLE_RUTOS_LETTER;
            s.equip_item_on_c_left(crate::item::ITEM_BOTTLE_RUTOS_LETTER);
        },
    },
    SavePreset {
        name: "jabu-fish",
        about: "zora-letter's save after King Zora (EVENTCHKINF_GAVE_LETTER_TO_KING_ZORA, 0x33: the bottle emptied), the fountain's intro seen (EVENTCHKINF_B7) and a fish in that bottle on C-Left: a debug start for GAME-10 milestone 3's Lord Jabu-Jabu (let the fish out by him: he swallows Link)",
        apply: |s| {
            zoras_domain(s);
            diving_game_won(s);
            s.set_event_chk_inf(0x31);
            s.set_event_chk_inf(0x33);
            s.set_event_chk_inf(0xB7);
            s.inventory.items[crate::item::SLOT_BOTTLE_1] = crate::item::ITEM_BOTTLE_FISH;
            s.equip_item_on_c_left(crate::item::ITEM_BOTTLE_FISH);
        },
    },
    SavePreset {
        name: "jabu-jabu",
        about: "jabu-fish's save as Route::JabuFish leaves it: the fish let out (the bottle empty on C-Left), Lord Jabu-Jabu opened (EVENTCHKINF_OPENED_JABU_JABU, 0x3A) and his belly's intro seen (EVENTCHKINF_B5): GAME-10 milestone 4's start, inside at the entrance",
        apply: jabu_jabu,
    },
    SavePreset {
        name: "jabu-room-1",
        about: "jabu-jabu with the slingshot on C-Right (the bombs off it) and room 0's cow shot (its switch 0x3B is the room's own: door 1 bars again; a seed used), room 1 visited",
        apply: jabu_room_1,
    },
    SavePreset {
        name: "mq:jabu-room-14",
        about: "Master Quest's: jabu-room-1 with room 1's yellow switch stepped on (switch flag 0x19: door 2 open): Route::JabuElevator's end",
        apply: jabu_room_14,
    },
    SavePreset {
        name: "jabu-boomerang",
        about: "jabu-room-7 with Ruto's talks (INFTABLE_RUTO_EXPLAINED_WHY_IN_JABU, _LET_LINK_CARRY), room 7's yellow switch stepped on (0x1C: door 11) and room 9's chest opened (En_Box 0x10C1, treasure flag 1): the boomerang (Item_Give(ITEM_BOOMERANG)), on C-Down",
        apply: jabu_boomerang,
    },
    SavePreset {
        name: "jabu-room-7",
        about: "jabu-room-1 after room 2's hole: Ruto met (INFTABLE_RUTO_MET_FIRST_TIME: she waits in room 3), rooms 2, 3 and 7 visited",
        apply: jabu_room_7,
    },
    SavePreset {
        name: "mq:jabu-web",
        about: "Master Quest's: jabu-room-7 with room 11's chest opened (treasure flag 9: a Deku Stick, on C-Left, the bottle off it), its torch lit (switch flag 0x01, the room's timer's) and room 7's web burnt with the stick (switch flag 0x16: door 11 to room 9's tentacle), room 11 visited: Route::JabuWeb's end",
        apply: jabu_web,
    },
    SavePreset {
        name: "jabu-crystal",
        about: "jabu-boomerang with the three tentacles killed (room 10's, switch flag 0x0B: rooms 11's and 12's barriers gone; room 11's, 0x0C: room 8's; room 8's, 0x0A: the hole's in rooms 2 and 3), rooms 8, 10, 11 and 12 visited (the tentacles are the hand test's)",
        apply: jabu_crystal,
    },
    SavePreset {
        name: "jabu-barinade",
        about: "jabu-big-octo with Big Octo beaten (room 6 cleared, the platform up: switch flag 0x1F), room 1's falling platform down (0x1D), room 5's switch over door 0 shot (a seed used), rooms 4, 5 and 15 visited, and Link fallen into Barinade's room (exit 2): GAME-10 milestone 6's start",
        apply: jabu_barinade,
    },
    SavePreset {
        name: "jabu-sapphire",
        about: "jabu-crystal with Ruto carried from room 3 into room 6 and thrown onto Big Octo's platform: gRutoFoundSapphireCs (INFTABLE_RUTO_BROUGHT_TO_SAPPHIRE_ROOM), gRutoObtainingSapphireCs (_HAS_SAPPHIRE, her switch flag 0x02), room 6 visited: a debug start for the platform (in room 6 she waits on it: Link near, it rises and Big Octo comes)",
        apply: jabu_sapphire,
    },
    SavePreset {
        name: "jabu-big-octo",
        about: "jabu-sapphire, the platform risen, Ruto taken by Big Octo (INFTABLE_RUTO_ABDUCTED), the platform down with him: Big Octo's fight's start",
        apply: jabu_big_octo,
    },
    SavePreset {
        name: "barinade-fight",
        about: "jabu-barinade, and GAME-10 milestone 6's Barinade run over: his intro and title card (EVENTCHKINF_BEGAN_BARINADE_BATTLE): the fight's start (re-entered, his init calls the Bari down at once); the boomerang on C-Down for the fight (the run leaves the bombs there)",
        apply: barinade_fight,
    },
    SavePreset {
        name: "barinade-beaten",
        about: "barinade-fight and Barinade beaten (the room's clear flag: his init leaves Ruto, who rises through her blue warp, and the heart container) (GAME-10 milestone 6's Sapphire run's start, a debug start)",
        apply: barinade_beaten,
    },
    SavePreset {
        name: "zora-sapphire",
        about: "barinade-beaten, and GAME-10 milestone 6's Sapphire run over: the heart container, Ruto's warp (EVENTCHKINF_37, the Zora's Sapphire), gZorasFountainSapphireCs, at Zora's Fountain (the three spiritual stones: Phase 11's exit, part 1; milestone 7 starts from it)",
        apply: zora_sapphire,
    },
    SavePreset {
        name: "zelda-fled",
        about: "zora-sapphire, and GAME-10 milestone 7's escape run over: the drawbridge's trigger (EVENTCHKINF_ZELDA_FLED_CASTLE and EVENTCHKINF_82), gHyruleFieldZeldaEscapeCs seen: the Ocarina of Time in the moat (the ocarina run's start)",
        apply: zelda_fled,
    },
    SavePreset {
        name: "ocarina-of-time",
        about: "zelda-fled, and GAME-10 milestone 7's ocarina run over: the Ocarina of Time taken from the moat (EVENTCHKINF_43, Hyrule Field's switch flag 3, ITEM_OCARINA_OF_TIME in the Fairy Ocarina's slot), the Song of Time taught in the Temple of Time (QUEST_SONG_TIME) and gHyruleFieldGetOoTCs seen (EVENTCHKINF_A9): Phase 11's exit, part 2; Phase 12's start, in Hyrule Field",
        apply: ocarina_of_time,
    },
    SavePreset {
        name: "ocarina-c",
        about: "ocarina-of-time with the Ocarina of Time back on C-Down (where fairy-magic had the Fairy Ocarina; jabu-room-7 put the bombs there) and the Song of Storms (ITEM_SONG_STORMS, the adult's windmill's): a debug start for GAME-10 milestone 9's frogs and scarecrows",
        apply: ocarina_c,
    },
    SavePreset {
        name: "master-sword",
        about: "ocarina-of-time with the Door of Time open (EVENTCHKINF_OPENED_DOOR_OF_TIME), the Master Sword revealed (EVENTCHKINF_REVEALED_MASTER_SWORD) and once obtained (EVENTCHKINF_OBTAINED_MASTER_SWORD: the next pull's terminator 8 changes Link's age) the Temple's intro, the first return from the Chamber, Sheik's awakening and the Prelude of Light seen (EVENTCHKINF_A7, EVENTCHKINF_C9, EVENTCHKINF_C5, EVENTCHKINF_55: the story's state for a child pulling it again): GAME-11 milestone 1's debug start, a child on the pedestal's step (ENTR_TEMPLE_OF_TIME_0, then room 0)",
        apply: master_sword,
    },
    SavePreset {
        name: "master-sword-adult",
        about: "master-sword after the pull (Route::MasterSwordPull's end): the Master Sword had (Item_Give), Link an adult with the equips swapped (Inventory_SwapAgeEquipment's first time: the Master Sword on B, bombs on C-Down, the Ocarina of Time on C-Right; the Master Sword, Hylian Shield, Kokiri Tunic and Boots worn; the child's kept; EVENTCHKINF_55 from master-sword: he may put the sword back): the way back's debug start, on the pedestal (ENTR_TEMPLE_OF_TIME_2)",
        apply: master_sword_adult,
    },
    SavePreset {
        name: "door-of-time",
        about: "ocarina-of-time and GAME-11 milestone 2's door run over: the Temple of Time's intro seen (EVENTCHKINF_A7), the Ocarina of Time put on C-Down from the item page (the boomerang off it), the Song of Time played at the altar and gDoorOfTimeOpeningCs seen (EVENTCHKINF_OPENED_DOOR_OF_TIME): the first pull's start, at the Temple's entrance (ENTR_TEMPLE_OF_TIME_0)",
        apply: door_of_time,
    },
    SavePreset {
        name: "light-medallion",
        about: "door-of-time and GAME-11 milestone 2's first pull over: the Master Sword revealed (EVENTCHKINF_REVEALED_MASTER_SWORD) and pulled (Item_Give, EVENTCHKINF_OBTAINED_MASTER_SWORD), Ganondorf seen and Link an adult (terminator 25: the equips swapped as in master-sword-adult), Rauru's Light Medallion in the Chamber of the Sages: the adult's first save state, before the return to the Temple (ENTR_TEMPLE_OF_TIME_4: Sheik's awakening plays)",
        apply: light_medallion,
    },
    SavePreset {
        name: "adult-awake",
        about: "light-medallion and GAME-11 milestone 2's awakening over: Sheik's gTempleOfTimeFirstAdultCs seen (EVENTCHKINF_C5) and the return's time warp gone (EVENTCHKINF_C9): adult Link free in the Temple of Time, Phase 12's exit and Phase 13's start",
        apply: adult_awake,
    },
    SavePreset {
        name: "epona",
        about: "adult-awake with Epona had (EVENTCHKINF_EPONA_OBTAINED, 0x18: what the field's jump out of Lon Lon Ranch sets, GAME-12 milestone 3's): a debug start for GAME-12 milestone 1's ride in Hyrule Field (Epona where the new save leaves her, horseData: the field's (-1840, 72, 5497); Epona's Song calls her)",
        apply: epona,
    },
    SavePreset {
        name: "ingo-rental",
        about: "adult-awake past a first ridden rental of Ingo's horse (INFTABLE_INGO_TALKED_TO_ADULT_LINK 0x9A, INFTABLE_AB, EVENTCHKINF_1B: what EnIn_EndRentalPeriod sets), with 60 Rupees (a debug start's: 10 for the rental, 50 for the race's bet; the story's 16 aren't enough): Ingo offers the rental again (0x2031), then the race from horseback (0x2038)",
        apply: ingo_rental,
    },
    SavePreset {
        name: "ingo-race-lost",
        about: "ingo-rental with the rental paid (50 Rupees) and the race lost (eventInf's race state INGO_RACE_STATE_PLAYER_LOSE, 3, and EVENTINF_INGO_RACE_0F, as EnHorseGameCheck_FinishIngoRace leaves them): entered at ENTR_LON_LON_RANCH_8, Ingo gloats (0x203D, -50 Rupees) and offers a rematch",
        apply: ingo_race_lost,
    },
    SavePreset {
        name: "ingo-first-win",
        about: "ingo-rental with the rental paid (50 Rupees) and the first race won (race state INGO_RACE_STATE_FIRST_WIN, 4, and EVENTINF_INGO_RACE_0F): entered at ENTR_LON_LON_RANCH_7, Ingo (0x203A) calls the second race",
        apply: ingo_first_win,
    },
    SavePreset {
        name: "ingo-second-win",
        about: "ingo-first-win with the second race won too (race state INGO_RACE_STATE_TRAPPED_WIN_EPONA, 6, EVENTINF_INGO_RACE_SECOND_RACE and _0F, as EnHorseGameCheck_FinishIngoRace leaves them): entered at ENTR_LON_LON_RANCH_7, on Epona (Horse_SetupInGameplay), Ingo gives her and shuts the gate (0x203B, 0x203C)",
        apply: ingo_second_win,
    },
    SavePreset {
        name: "epona-won",
        about: "ingo-second-win with Epona had (EVENTCHKINF_EPONA_OBTAINED, 0x18: the field's fence-jump cutscene sets it), GAME-12 milestone 3's end and Phase 14's start: Link adult, Epona his (her song calls her anywhere she can come)",
        apply: epona_won,
    },
    SavePreset {
        name: "hookshot",
        about: "epona-won with Dampé's race run and its chest opened (Dampé's grave, room 4's En_Box 0x1100: chest flag 0, GI_HOOKSHOT): the hookshot, on C-Left (empty in epona-won: where a player puts it), GAME-13 milestone 1's end",
        apply: hookshot,
    },
    SavePreset {
        name: "minuet",
        about: "hookshot with adult Mido past in the Lost Woods (Saria's Song played to him: EVENTCHKINF_0A) and Sheik's Minuet of Forest at the meadow's top (EnXc_MinuetCS: EVENTCHKINF_50, Item_Give(ITEM_SONG_MINUET)), GAME-13 milestone 2's end: the way up to the Forest Temple's ledge by the hookshot",
        apply: minuet,
    },
    SavePreset {
        name: "forest-bow",
        about: "minuet in the Forest Temple with the bow (room 6's En_Box 0xB08C, chest 0x0C), on C-Down, and what the way to it sets: the elevator sunk by the Poe sisters (0x1B), the locked doors unlocked (0x01 to 0x03), the block tower's marks (0x05, 0x07), the Stalfos beaten (0x15, room 6 cleared), the small keys' chests used (0x00, 0x03), GAME-13 milestone 3's end (a debug start)",
        apply: forest_bow,
    },
    SavePreset {
        name: "forest-boss-beaten",
        about: "forest-bow with Phantom Ganon beaten: his room (SCENE_FOREST_TEMPLE_BOSS, room 1) cleared, so his init leaves the adult's blue warp and the heart container; the Forest Medallion not given yet, GAME-13 milestone 6's exit's debug start",
        apply: |s| {
            forest_bow(s);
            s.scene_flags[0x14].clear |= 1 << 1;
        },
    },
    SavePreset {
        name: "forest-medallion",
        about: "forest-boss-beaten with the blue warp taken (DoorWarp1_AdultWarpOut: EVENTCHKINF_48, the Forest Medallion, chamberCutsceneNum CHAMBER_CS_FOREST): entered at ENTR_CHAMBER_OF_THE_SAGES_0, Saria's gForestMedallionCs; at ENTR_KOKIRI_FOREST_0, the Deku Tree Sprout",
        apply: |s| {
            forest_bow(s);
            s.scene_flags[0x14].clear |= 1 << 1;
            s.set_event_chk_inf(0x48);
            crate::item::item_give(s, None, crate::item::ITEM_MEDALLION_FOREST);
            s.chamber_cutscene_num = CHAMBER_CS_FOREST;
        },
    },
    SavePreset {
        name: "fire-temple",
        about: "forest-medallion with the Goron Tunic had and worn (Link the Goron's, or the shop's) and Sheik's Bolero of Fire in the crater (EnXc_BoleroCS: EVENTCHKINF_51, Item_Give(ITEM_SONG_BOLERO)), GAME-15 milestone 1's end: the Fire Temple's debug start, ENTR_FIRE_TEMPLE_0",
        apply: fire_temple,
    },
    SavePreset {
        name: "fire-hammer",
        about: "fire-temple with the Megaton Hammer (room 13's great chest), on C-Down, the boss key, the map and the compass (a debug start: the temple's switches and doors are as a new visit finds them), GAME-15 milestone 3's end",
        apply: |s| {
            use crate::item::{ITEM_HAMMER, item_give, slot};
            fire_temple(s);
            item_give(s, None, ITEM_HAMMER);
            s.equips.button_items[2] = ITEM_HAMMER;
            s.equips.c_button_slots[1] = slot(ITEM_HAMMER) as u8;
            // DUNGEON_BOSS_KEY, DUNGEON_COMPASS, DUNGEON_MAP.
            s.inventory.dungeon_items[SCENE_FIRE_TEMPLE] |= 0b111;
        },
    },
    SavePreset {
        name: "fire-boss-beaten",
        about: "fire-hammer with Volvagia beaten: his room (SCENE_FIRE_TEMPLE_BOSS, room 1) cleared, so Boss_Fd's init leaves the adult's blue warp and the heart container; the Fire Medallion not given yet, GAME-15 milestone 4's exit's debug start",
        apply: |s| {
            let hammer = SAVE_PRESETS.iter().find(|p| p.name == "fire-hammer").expect("a preset above");
            (hammer.apply)(s);
            s.scene_flags[0x15].clear |= 1 << 1;
        },
    },
    SavePreset {
        name: "fire-medallion",
        about: "fire-boss-beaten with the blue warp taken (DoorWarp1_AdultWarpOut: EVENTCHKINF_49, the Fire Medallion, and Kakariko's script's chamberCutsceneNum CHAMBER_CS_FIRE): entered at ENTR_CHAMBER_OF_THE_SAGES_0, Darunia's gFireMedallionCs; GAME-15's end",
        apply: |s| {
            let beaten = SAVE_PRESETS.iter().find(|p| p.name == "fire-boss-beaten").expect("a preset above");
            (beaten.apply)(s);
            s.set_event_chk_inf(0x49);
            crate::item::item_give(s, None, crate::item::ITEM_MEDALLION_FIRE);
            s.chamber_cutscene_num = CHAMBER_CS_FIRE;
        },
    },
    SavePreset {
        name: "ice-cavern",
        about: "fire-medallion back in the green tunic, two bottles of blue fire on C-Left and C-Down's bow kept: the Ice Cavern's debug start, ENTR_ICE_CAVERN_0 (and Zora's Domain and Fountain as an adult), GAME-16 milestone 1",
        apply: ice_cavern,
    },
    SavePreset {
        name: "water-temple",
        about: "ice-cavern with the Iron Boots (room 7's chest) and Sheik's Serenade (EnXc_SerenadeCS: EVENTCHKINF_52, Item_Give(ITEM_SONG_SERENADE)), and the Zora Tunic (King Zora's) worn, the ocarina on C-Left: the Water Temple's debug start, ENTR_WATER_TEMPLE_0",
        apply: water_temple,
    },
    SavePreset {
        name: "water-longshot",
        about: "water-temple with the Longshot (Dark Link's room beaten), on C-Right, the boss key, the map and the compass (a debug start: the temple's water, gates and doors are as a new visit finds them)",
        apply: water_longshot,
    },
    SavePreset {
        name: "water-boss-beaten",
        about: "water-longshot with Morpha beaten: her room (SCENE_WATER_TEMPLE_BOSS, room 1) cleared, so Boss_Mo's init leaves the adult's blue warp and the heart container, the water gone; the Water Medallion not given yet, GAME-16's exit's debug start",
        apply: |s| {
            water_longshot(s);
            s.scene_flags[0x16].clear |= 1 << 1;
        },
    },
    SavePreset {
        name: "water-medallion",
        about: "water-boss-beaten with the blue warp taken (DoorWarp1_AdultWarpOut: EVENTCHKINF_4A, the Water Medallion, chamberCutsceneNum CHAMBER_CS_WATER): entered at ENTR_CHAMBER_OF_THE_SAGES_0, Ruto's gWaterMedallionCs and the lake after it; GAME-16's end",
        apply: |s| {
            let beaten = SAVE_PRESETS.iter().find(|p| p.name == "water-boss-beaten").expect("a preset above");
            (beaten.apply)(s);
            s.set_event_chk_inf(0x4A);
            crate::item::item_give(s, None, crate::item::ITEM_MEDALLION_WATER);
            s.chamber_cutscene_num = CHAMBER_CS_WATER;
        },
    },
    SavePreset {
        name: "nocturne",
        about: "water-medallion past the lake: the Forest, Fire and Water Medallions' blue warps taken (EVENTCHKINF_48, _49, _4A) and no EVENTCHKINF_AA: an adult at ENTR_KAKARIKO_VILLAGE_0 finds the village burning, the Nocturne's cutscene",
        apply: nocturne,
    },
    SavePreset {
        name: "shadow-temple",
        about: "nocturne with it heard (EVENTCHKINF_AA, _54, Item_Give(ITEM_SONG_NOCTURNE)) and the Bottom of the Well's Lens of Truth, on C-Down, by the ocarina and the Longshot, the Goron Tunic off: the Shadow Temple's debug start, ENTR_SHADOW_TEMPLE_0",
        apply: shadow_temple,
    },
    SavePreset {
        name: "shadow-hover",
        about: "shadow-temple with the Hover Boots (Dead Hand's chest, room 4) worn, the boss key, the map, the compass and five small keys (a debug start: the temple's doors and flags are as a new visit finds them)",
        apply: shadow_hover,
    },
    SavePreset {
        name: "shadow-boss-beaten",
        about: "shadow-hover with Bongo Bongo beaten: his room (SCENE_SHADOW_TEMPLE_BOSS, room 1) cleared, so Boss_Sst's init leaves the adult's blue warp and the heart container; the Shadow Medallion not given yet, GAME-17's exit's debug start",
        apply: |s| {
            shadow_hover(s);
            s.scene_flags[0x18].clear |= 1 << 1;
        },
    },
    SavePreset {
        name: "shadow-medallion",
        about: "shadow-boss-beaten with the blue warp taken (DoorWarp1_AdultWarpOut: the Shadow Medallion, chamberCutsceneNum CHAMBER_CS_SHADOW): entered at ENTR_CHAMBER_OF_THE_SAGES_0, Impa's gShadowMedallionCs and the graveyard after it; GAME-17's end",
        apply: |s| {
            let beaten = SAVE_PRESETS.iter().find(|p| p.name == "shadow-boss-beaten").expect("a preset above");
            (beaten.apply)(s);
            crate::item::item_give(s, None, crate::item::ITEM_MEDALLION_SHADOW);
            s.chamber_cutscene_num = CHAMBER_CS_SHADOW;
        },
    },
    SavePreset {
        name: "gerudo-valley",
        about: "shadow-medallion past the graveyard: Epona ready, the bow on C-Left, the Longshot on C-Down, the ocarina on C-Right: Gerudo Valley's debug start, ENTR_GERUDO_VALLEY_0 (the bridge out, the carpenters missing), and the fortress on foot, ENTR_GERUDOS_FORTRESS_0; GAME-18 milestone 1",
        apply: gerudo_valley,
    },
    SavePreset {
        name: "gerudo-card",
        about: "gerudo-valley with the four carpenters freed (EVENTCHKINF_CARPENTER_0_RESCUED to _3) and the Gerudo Membership Card (Item_Give(ITEM_GERUDOS_CARD)): the guards let him by; the horseback archery, the Training Ground and the desert's gate, the Lens on C-Left",
        apply: gerudo_card,
    },
    SavePreset {
        name: "spirit-child",
        about: "child-again at the Spirit Temple: the Requiem known (EVENTCHKINF_AC, Item_Give(ITEM_SONG_REQUIEM)), the slingshot on C-Left, the boomerang on C-Down, 20 bombchus on C-Right: the child's side's debug start, ENTR_SPIRIT_TEMPLE_0",
        apply: spirit_child,
    },
    SavePreset {
        name: "town-games",
        about: "spirit-child with 200 rupees in the adult's wallet and the Lens of Truth on C-Down: Castle Town's games' debug start: the Bombchu Bowling Alley (ENTR_BOMBCHU_BOWLING_ALLEY_0), the shooting gallery (ENTR_SHOOTING_GALLERY_0) and the Treasure Box Shop (ENTR_TREASURE_BOX_SHOP_0, whose chests the Lens sees into)",
        apply: town_games,
    },
    SavePreset {
        name: "masks",
        about: "town-games with the Bunny Hood on C-Left, the Keaton Mask on C-Down and the Mask of Truth on C-Right (one of them in the trade slot, as the game has it), Zelda's letter shown in Kakariko: the masks' debug start, anywhere in Castle Town, Kakariko or Hyrule Field",
        apply: |s| masks(s, [ITEM_MASK_BUNNY_HOOD, ITEM_MASK_KEATON, ITEM_MASK_TRUTH]),
    },
    SavePreset {
        name: "masks-2",
        about: "masks with the Skull Mask, the Spooky Mask and the Goron Mask on the C buttons: the Lost Woods, the Forest Stage and the graveyard",
        apply: |s| masks(s, [ITEM_MASK_SKULL, ITEM_MASK_SPOOKY, ITEM_MASK_GORON]),
    },
    SavePreset {
        name: "masks-3",
        about: "masks with the Zora Mask, the Gerudo Mask and the Bunny Hood on the C buttons",
        apply: |s| masks(s, [ITEM_MASK_ZORA, ITEM_MASK_GERUDO, ITEM_MASK_BUNNY_HOOD]),
    },
    SavePreset {
        name: "mask-shop",
        about: "town-games with Zelda's letter shown in Kakariko and in the trade slot: the Happy Mask Shop open and nothing borrowed yet, ENTR_HAPPY_MASK_SHOP_0",
        apply: mask_shop,
    },
    SavePreset {
        name: "mask-sold",
        about: "mask-shop with the Keaton Mask borrowed and sold (ITEMGETINF_23, _38, SOLD OUT in the trade slot): the shop asks for its 10 rupees",
        apply: |s| {
            mask_shop(s);
            s.set_item_get_inf(0x23);
            s.set_item_get_inf(0x38);
            s.inventory.items[crate::item::SLOT_TRADE_CHILD] = crate::item::ITEM_SOLD_OUT;
        },
    },
    SavePreset {
        name: "side-quests",
        about: "spirit-temple with Cojiro on C-Left (the trade slot), a Poe on C-Down and a Big Poe on C-Right (two bottles), and 900 points on the poe collector's card: Grog in the Lost Woods (ENTR_LOST_WOODS_2) and the poe collector (ENTR_MARKET_GUARD_HOUSE_0)",
        apply: |s| {
            use crate::item::{ITEM_BOTTLE_BIG_POE, ITEM_BOTTLE_POE, ITEM_COJIRO, SLOT_BOTTLE_1, SLOT_TRADE_ADULT};
            spirit_temple(s);
            let slots = [SLOT_TRADE_ADULT, SLOT_BOTTLE_1, SLOT_BOTTLE_1 + 1];
            for (i, item) in [ITEM_COJIRO, ITEM_BOTTLE_POE, ITEM_BOTTLE_BIG_POE].into_iter().enumerate() {
                s.inventory.items[slots[i]] = item;
                s.equips.button_items[i + 1] = item;
                s.equips.c_button_slots[i] = slots[i] as u8;
            }
            s.high_scores[crate::message::HS_POE_POINTS as usize] = 900;
        },
    },
    SavePreset {
        name: "fishing",
        about: "town-games at the fishing pond (ENTR_FISHING_POND_0), a child's first game: 200 rupees, the owner's record still 6 pounds",
        apply: town_games,
    },
    SavePreset {
        name: "fishing-adult",
        about: "adult-gallery at the fishing pond (ENTR_FISHING_POND_0), an adult's first game: 200 rupees, the owner in his cap",
        apply: |s| {
            spirit_temple(s);
            full_adults_wallet(s);
        },
    },
    SavePreset {
        name: "fishing-late",
        about: "fishing-adult with both ages' prizes won and seven games played (HIGH_SCORE(HS_FISHING)): the water murky, a loach among the fish, and the sinking lure somewhere to be found once the rod's paid for",
        apply: |s| {
            spirit_temple(s);
            full_adults_wallet(s);
            // The records 9 and 13 pounds, HS_FISH_PLAYED_CHILD and _ADULT, HS_FISH_PRIZE_CHILD and _ADULT.
            s.high_scores[crate::message::HS_FISHING as usize] = (60 << 24) | (7 << 16) | 0xF00 | 50;
        },
    },
    SavePreset {
        name: "adult-gallery",
        about: "spirit-temple with 200 rupees in the adult's wallet, the bow on C-Left: Kakariko's shooting gallery's debug start, ENTR_SHOOTING_GALLERY_1",
        apply: |s| {
            spirit_temple(s);
            full_adults_wallet(s);
        },
    },
    SavePreset {
        name: "spirit-temple",
        about: "gerudo-card with the Requiem known (EVENTCHKINF_AC, Item_Give(ITEM_SONG_REQUIEM)) and the Silver Gauntlets the child took (Item_Give(ITEM_STRENGTH_SILVER_GAUNTLETS)), the bow on C-Left, the Longshot on C-Down, the ocarina on C-Right: the adult's side's debug start, ENTR_SPIRIT_TEMPLE_0",
        apply: spirit_temple,
    },
    SavePreset {
        name: "spirit-mirror",
        about: "spirit-temple with the Mirror Shield (the right hand's chest) held, the boss key, the map, the compass and five small keys (a debug start: the temple's doors and flags are as a new visit finds them)",
        apply: spirit_mirror,
    },
    SavePreset {
        name: "spirit-boss-beaten",
        about: "spirit-mirror with Twinrova beaten: her room (SCENE_SPIRIT_TEMPLE_BOSS, room 3) cleared, so Boss_Tw's init leaves the adult's blue warp and the heart container; the Spirit Medallion not given yet, GAME-18's exit's debug start",
        apply: |s| {
            spirit_mirror(s);
            s.scene_flags[0x17].clear |= 1 << 3;
        },
    },
    SavePreset {
        name: "spirit-medallion",
        about: "spirit-boss-beaten with the blue warp taken (DoorWarp1_AdultWarpOut: the Spirit Medallion, chamberCutsceneNum CHAMBER_CS_SPIRIT): entered at ENTR_CHAMBER_OF_THE_SAGES_0, Nabooru's gSpiritMedallionCs and the desert after it; GAME-18's end",
        apply: |s| {
            let beaten = SAVE_PRESETS.iter().find(|p| p.name == "spirit-boss-beaten").expect("a preset above");
            (beaten.apply)(s);
            crate::item::item_give(s, None, crate::item::ITEM_MEDALLION_SPIRIT);
            s.chamber_cutscene_num = CHAMBER_CS_SPIRIT;
        },
    },
    SavePreset {
        name: "castle-escape",
        about: "spirit-mirror with the six medallions and the Light Arrows, Ganondorf just beaten: switches 0x36 and 0x37 on (the tower falling, as Boss_Ganon and En_Zl3 leave them, carried over in respawn[RESPAWN_MODE_DOWN].tempSwchFlags with respawnFlag -2) and the 180 seconds running: ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0 on, or any later ENTR_GANONS_TOWER_COLLAPSE_* or ENTR_INSIDE_GANONS_CASTLE_COLLAPSE_* with an even spawn (Zelda's there by the entrance)",
        apply: castle_escape,
    },
    SavePreset {
        name: "spells",
        about: "spirit-medallion, that cutscene over, with the three Great Fairies' spells (Din's Fire, Farore's Wind, Nayru's Love: Item_Give) and the double magic meter (isDoubleMagicAcquired): Farore's Wind on C-Left, Nayru's Love on C-Down, Din's Fire on C-Right; a debug start",
        apply: |s| {
            use crate::item::{ITEM_DINS_FIRE, ITEM_FARORES_WIND, ITEM_NAYRUS_LOVE};
            castle_ready(s);
            on_c_buttons(s, [ITEM_FARORES_WIND, ITEM_NAYRUS_LOVE, ITEM_DINS_FIRE]);
        },
    },
    SavePreset {
        name: "magic-arrows",
        about: "spells with the bow and the Fire, Ice and Light Arrows on C-Left, C-Down and C-Right (as the pause menu equips them: ITEM_BOW_FIRE, _ICE, _LIGHT in the bow's slot); a debug start",
        apply: |s| {
            castle_ready(s);
            on_c_buttons(s, [crate::item::ITEM_BOW; 3]);
            for i in 0..3 {
                s.equips.button_items[i + 1] = crate::item::ITEM_BOW_FIRE + i as u8;
            }
        },
    },
    SavePreset {
        name: "castle",
        about: "magic-arrows in Ganon's Castle: the rainbow bridge there (EVENTCHKINF_CREATED_RAINBOW_BRIDGE), the Golden Gauntlets, the Mirror Shield, the Hover Boots and the Lens of Truth (Item_Give), the Mirror Shield on, the Light Arrows on C-Right, the longshot on C-Down, the Lens on C-Left: ENTR_INSIDE_GANONS_CASTLE_0; a debug start",
        apply: castle,
    },
    SavePreset {
        name: "castle-tower",
        about: "castle with the six trials done and the tower's barrier gone (EVENTCHKINF_BB to _BF, _AD, _C3), the way up open; a debug start",
        apply: |s| {
            castle(s);
            for flag in [0xBB, 0xBC, 0xBD, 0xBE, 0xBF, 0xAD, 0xC3] {
                s.set_event_chk_inf(flag);
            }
        },
    },
    SavePreset {
        name: "ganon",
        about: "castle-tower with the Megaton Hammer on C-Down and the bow with the Light Arrows on C-Right, Biggoron's Sword owned (Item_Give; bgsFlag) for the pause menu, and the tower's fall seen (EVENTCHKINF_C7): the last fight, ENTR_GANON_BOSS_0; a debug start",
        apply: |s| {
            use crate::item::{ITEM_BOW, ITEM_BOW_LIGHT, ITEM_HAMMER, ITEM_LENS_OF_TRUTH, ITEM_SWORD_BIGGORON, item_give};
            let tower = SAVE_PRESETS.iter().find(|p| p.name == "castle-tower").expect("a preset above");
            (tower.apply)(s);
            item_give(s, None, ITEM_SWORD_BIGGORON);
            s.bgs_flag = true;
            // EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL: else the tower's fall comes first (Cutscene_HandleConditionalTriggers).
            s.set_event_chk_inf(0xC7);
            on_c_buttons(s, [ITEM_LENS_OF_TRUTH, ITEM_HAMMER, ITEM_BOW]);
            s.equips.button_items[3] = ITEM_BOW_LIGHT;
        },
    },
    SavePreset {
        name: "well",
        about: "child-again with the Song of Storms (Item_Give(ITEM_SONG_STORMS)) and Kakariko's well drained (EVENTCHKINF_DRAINED_WELL), the ocarina on C-Left, the slingshot on C-Down, the bombs on C-Right: the Bottom of the Well's start, ENTR_BOTTOM_OF_THE_WELL_0",
        apply: well,
    },
    SavePreset {
        name: "beans",
        about: "well with ten magic beans on C-Down: a child's soft soil, in the Lost Woods (ENTR_LOST_WOODS_2), the graveyard, Zora's River, Lake Hylia..., and the Song of Storms to make the plants grow",
        apply: |s| {
            use crate::item::{ITEM_BOMB, ITEM_MAGIC_BEAN, ITEM_OCARINA_OF_TIME, item_give};
            well(s);
            // Item_Give: ten bought, the seller sold out.
            for _ in 0..10 {
                item_give(s, None, ITEM_MAGIC_BEAN);
            }
            on_c_buttons(s, [ITEM_OCARINA_OF_TIME, ITEM_MAGIC_BEAN, ITEM_BOMB]);
        },
    },
    SavePreset {
        name: "beanstalks",
        about: "spirit-temple with a bean planted in each of the ten soft soils (their scenes' switch flags): the adult's beanstalk lifts, in the Lost Woods (ENTR_LOST_WOODS_2), Kokiri Forest, the graveyard, Zora's River, Lake Hylia, Gerudo Valley, the Desert Colossus, Death Mountain's trail and crater",
        apply: |s| {
            spirit_temple(s);
            // Obj_Bean's PARAMS_GET_U(params, 0, 6) in spot02, 03, 04, 06, 09, 10 (two), 11, 16, 17.
            for (scene, flag) in [(0x53, 0x03), (0x54, 0x03), (0x55, 0x09), (0x57, 0x01), (0x5A, 0x03), (0x5B, 0x04), (0x5B, 0x12), (0x5C, 0x18), (0x60, 0x06), (0x61, 0x03)] {
                s.scene_flags[scene].swch |= 1 << flag;
            }
        },
    },
    SavePreset {
        name: "well-lens",
        about: "well with the Lens of Truth (Dead Hand's chest, room 4), on C-Down",
        apply: |s| {
            use crate::item::{ITEM_LENS_OF_TRUTH, item_give, slot};
            well(s);
            item_give(s, None, ITEM_LENS_OF_TRUTH);
            s.equips.button_items[2] = ITEM_LENS_OF_TRUTH;
            s.equips.c_button_slots[1] = slot(ITEM_LENS_OF_TRUTH) as u8;
        },
    },
    SavePreset {
        name: "malon-record",
        about: "epona-won with Malon's obstacle course just ridden in 45 seconds, the first time (her thanks and the course's offer heard: INFTABLE_B8, _B9; EVENTINF_HORSES_0A, timerSeconds 45 and TIMER_STATE_UP_FREEZE, as EnHorseGameCheck_UpdateMalonRace's success leaves them; the race word as Ingo's init clears it at the ranch's gateway): entered at ENTR_LON_LON_RANCH_7, Malon at once: the record (0x208F), the cow's unlock (EVENTCHKINF_HORSE_RACE_COW_UNLOCK), the high score (HS_HORSE_RACE) 45",
        apply: malon_record,
    },
    SavePreset {
        name: "prelude",
        about: "adult-awake with the Forest Medallion's blue warp's EVENTCHKINF_48 and the Forest Medallion (Item_Give, as Door_Warp1's warp out of the Forest Temple's boss room gives it): GAME-11 milestone 3's debug start (the Forest Temple is Phase 14's), at the Temple's entrance: room 0's En_Xc 9 gives the Prelude of Light",
        apply: prelude,
    },
    SavePreset {
        name: "prelude-learned",
        about: "prelude and GAME-11 milestone 3's Prelude run over: EVENTCHKINF_55 and the Prelude of Light (ITEM_SONG_PRELUDE): the adult may put the Master Sword back, and warp to the Temple of Time with the song",
        apply: prelude_learned,
    },
    SavePreset {
        name: "child-again",
        about: "prelude-learned and the sword put back (GAME-11 milestone 3's SwordBack run over): Link a child again (Inventory_SwapAgeEquipment: the child's buttons with the Kokiri Sword back, the adult's kept), arriving on the pedestal at ENTR_TEMPLE_OF_TIME_2",
        apply: child_again,
    },
    SavePreset {
        name: "frogs-choir",
        about: "ocarina-c with the six songs played to Zora's River's frogs (EVENTCHKINF_SONGS_FOR_FROGS_ZL .. _STORMS, 0xD1 to 0xD6: their purple rupees and piece of heart taken): the ocarina out on their log starts the frogs' song game (0x40AB); a debug start",
        apply: |s| {
            ocarina_c(s);
            for f in 0xD1..=0xD6 {
                s.set_event_chk_inf(f);
            }
        },
    },
    SavePreset {
        name: "scarecrow-song",
        about: "ocarina-c with Lake Hylia's intro seen (EVENTCHKINF_B1) and Bonooru's spawn song recorded as a child (scarecrowSpawnSongSet: A, C-Down, A, C-Up, A, C-Down, A, C-Up, each held 6 audio tasks with a rest after): as an adult, Bonooru asks to hear it (0x40A8); a debug start",
        apply: |s| {
            ocarina_c(s);
            // OcarinaNotes as MemCopy keeps them (8 bytes each: pitch, pad, length, volume,
            // vibrato, bend, bFlat4Flag), the notes D4, F4, D4, D5 (OCARINA_PITCH_*) and rests
            // (0xFF), the boot's volume 0x57; the song ended by a zero length.
            let pitches = [0x2u8, 0x5, 0x2, 0xE, 0x2, 0x5, 0x2, 0xE];
            let mut song = [0u8; 0x80];
            for (i, p) in pitches.iter().flat_map(|&p| [p, 0xFF]).enumerate() {
                song[i * 8..i * 8 + 8].copy_from_slice(&[p, 0, 0, if i == 15 { 0 } else { 6 }, 0x57, 0, 0, 0]);
            }
            s.set_event_chk_inf(0xB1);
            s.scarecrow_spawn_song_set = 1;
            s.scarecrow_spawn_song = song;
        },
    },
    SavePreset {
        name: "scarecrow-pierre",
        about: "scarecrow-song, and the song played back to Bonooru as an adult (EVENTCHKINF_9C, En_Kakasi3's func_80A91A90): Pierre (En_Kakasi2) rises to it; a debug start",
        apply: |s| {
            s.apply_preset("scarecrow-song").expect("scarecrow-song");
            s.set_event_chk_inf(0x9C);
        },
    },
    SavePreset {
        name: "boomerang",
        about: "fairy-magic, Zora's River's falls opened (EVENTCHKINF_39), Zora's Domain's intro seen (EVENTCHKINF_A4) and the boomerang on C-Left (Item_Give(ITEM_BOOMERANG)): a debug start for Player's boomerang (GAME-10 milestone 4's item, ported early)",
        apply: |s| {
            zoras_domain(s);
            item_give(s, None, crate::item::ITEM_BOOMERANG);
            s.equip_item_on_c_left(crate::item::ITEM_BOOMERANG);
        },
    },
    SavePreset {
        name: "cavern-jaw",
        about: "cavern-bomb-bag, and GAME-09 milestone 3's skull run over: the bombs on C-Right, two of them dropped through the bridge's holes (18 left), both of the skull's eyes lit and its jaw open (Bg_Dodoago 0x001A's switch flag)",
        apply: cavern_jaw,
    },
    SavePreset {
        name: "ocarina-songs",
        about: "deku-tree-dead, the Fairy Ocarina (ITEM_OCARINA_FAIRY) on C-Left and Zelda's Lullaby, Epona's Song, Saria's Song, the Sun's Song, the Song of Time and the Song of Storms (ITEM_SONG_LULLABY .. ITEM_SONG_STORMS: Item_Give's quest bits) (GAME-07 milestone 3)",
        apply: |s| {
            deku_tree_dead(s);
            item_give(s, None, crate::item::ITEM_OCARINA_FAIRY);
            s.equip_item_on_c_left(crate::item::ITEM_OCARINA_FAIRY);
            // ITEM_SONG_LULLABY (0x60) .. ITEM_SONG_STORMS (0x65), item.h.
            for song in 0x60..=crate::item::ITEM_SONG_STORMS {
                item_give(s, None, song);
            }
        },
    },
];

/// `deku-tree-dead`'s save (the castle's presets and `ocarina-songs` build on it): Queen Gohma's
/// heart container taken (`GI_HEART_CONTAINER_2`: `Item_Give(ITEM_HEART_CONTAINER)`, 0x10 more
/// capacity and health; her room, `SCENE_DEKU_TREE_BOSS` 0x11 room 1, cleared by
/// `BossGoma_Defeated`'s `Flags_SetClear` and `Item_B_Heart`'s `Flags_SetCollectible(0x1F)`, as
/// `Play_SaveSceneFlags` keeps them), then her blue warp (`Door_Warp1`: `EVENTCHKINF_07` and
/// `_09`, `Item_Give(ITEM_KOKIRI_EMERALD)`). Before GAME-10 the castle's presets left the
/// container out (three hearts where the game has four).
fn deku_tree_dead(s: &mut SaveContext) {
    kokiri_sword_and_deku_shield(s);
    s.set_event_chk_inf(EVENTCHKINF_04);
    s.set_event_chk_inf(EVENTCHKINF_0C);
    s.set_event_chk_inf(EVENTCHKINF_05);
    s.scene_flags[0x11].clear |= 1 << 1;
    s.scene_flags[0x11].collect |= 1 << 0x1F;
    item_give(s, None, crate::item::ITEM_HEART_CONTAINER);
    s.set_event_chk_inf(EVENTCHKINF_07);
    s.set_event_chk_inf(EVENTCHKINF_09);
    item_give(s, None, ITEM_KOKIRI_EMERALD);
}

/// `graveyard-sun`'s save (`meadow-saria` builds on it).
fn graveyard_sun(s: &mut SaveContext) {
    castle_preset(s);
    crate::item::inventory_replace_item(s, crate::item::ITEM_WEIRD_EGG, crate::item::ITEM_CHICKEN);
    s.set_event_chk_inf(0x14);
    item_give(s, None, crate::item::ITEM_OCARINA_FAIRY);
    s.equip_item_on_c(1, crate::item::ITEM_OCARINA_FAIRY);
    item_give(s, None, crate::item::ITEM_ZELDAS_LETTER);
    s.equip_item_on_c_left(crate::item::ITEM_ZELDAS_LETTER);
    s.set_event_chk_inf(0x40);
    s.set_event_chk_inf(0x59);
    item_give(s, None, 0x60);
    s.set_event_chk_inf(0xA3);
    s.set_inf_table(0x76);
    // save.h: EVENTCHKINF_B6 (sEntranceCutsceneTable's flag for ENTR_GRAVEYARD_0),
    // EVENTCHKINF_1D (the tomb opened), EVENTCHKINF_5A (ENTR_ROYAL_FAMILYS_TOMB_1's part 3
    // seen); ITEM_SONG_SUN (item.h: 0x63).
    s.set_event_chk_inf(0xB6);
    s.set_event_chk_inf(0x1D);
    s.set_event_chk_inf(0x5A);
    item_give(s, None, 0x63);
}

/// Sets switch flags (0 to 0x1F: the ones a scene's save keeps) in `scene`'s saved flags: the
/// original's, or Master Quest's in an `mq:` preset (`SaveContext::preset_mq`).
fn dungeon_switches(s: &mut SaveContext, scene: usize, original: &[u32], mq: &[u32]) {
    for &flag in if s.preset_mq { mq } else { original } {
        s.scene_flags[scene].swch |= 1 << flag;
    }
}

/// The same for the rooms entered (`Map_InitRoomData`).
fn dungeon_rooms(s: &mut SaveContext, scene: usize, original: &[u32], mq: &[u32]) {
    for &room in if s.preset_mq { mq } else { original } {
        s.scene_flags[scene].rooms |= 1 << room;
    }
}

/// `SCENE_DODONGOS_CAVERN` (`scene_table.h`: 0x01).
const SCENE_DODONGOS_CAVERN: usize = 0x01;

/// `cavern-open`'s save (`cavern-loop` builds on it).
fn cavern_open(s: &mut SaveContext) {
    goron_bracelet(s);
    // SCENE_DEATH_MOUNTAIN_TRAIL (scene_table.h: 0x60): Bg_Spot16_Bombstone 0x04FF's switch flag;
    // save.h: EVENTCHKINF_23.
    s.scene_flags[0x60].swch |= 1 << 4;
    s.set_event_chk_inf(0x23);
    // SCENE_GRAVE_WITH_FAIRYS_FOUNTAIN (scene_table.h: 0x40, the shield grave): En_Box 0x5540
    // (GI_SHIELD_HYLIAN 0x2A, treasure flag 0). Worn as the pause menu's equipment page puts it on.
    s.scene_flags[0x40].chest |= 1 << 0;
    item_give(s, None, crate::item::ITEM_SHIELD_HYLIAN);
    s.equip_from_pause_menu(crate::item::EQUIP_TYPE_SHIELD, crate::item::EQUIP_VALUE_SHIELD_HYLIAN);
}

/// `cavern-lobby`'s save: the cavern's entrance wall broken (Bg_Breakwall 0x0007's switch 7 and
/// EVENTCHKINF_B0); room 0 on the map (floor 7). Master Quest's also: its Wonder Item's 0x18, Navi's
/// text (0x0C).
fn cavern_lobby(s: &mut SaveContext) {
    cavern_open(s);
    dungeon_switches(s, SCENE_DODONGOS_CAVERN, &[0x07], &[0x07, 0x18, 0x0C]);
    dungeon_rooms(s, SCENE_DODONGOS_CAVERN, &[0], &[0]);
    s.scene_flags[SCENE_DODONGOS_CAVERN].floors |= 1 << 7;
    s.set_event_chk_inf(0xB0);
}

/// `cavern-upper`'s save, up the long way as the original goes: the east corridor's wall (Bg_Breakwall
/// 0xA01F), the lower Lizalfos (En_Zf 0x0500), the switch on the lobby's ledge (Obj_Switch 0x1900),
/// the west corridor's wall (Bg_Breakwall 0xA01D); room 2's stairs (Bg_Ddan_Kd 0x0023) and room 5's
/// switch are flags the scene doesn't save. The upper level on the map (floor 6, above y 280:
/// `sFloorCoordY`). Master Quest's: the pit's boulder and the shortcut pillar's switch.
fn cavern_upper(s: &mut SaveContext) {
    cavern_lobby(s);
    dungeon_switches(s, SCENE_DODONGOS_CAVERN, &[0x1F, 0x05, 0x19, 0x1D], &[0x0E, 0x0A]);
    dungeon_rooms(s, SCENE_DODONGOS_CAVERN, &[1, 2, 3, 4, 5], &[]);
    s.scene_flags[SCENE_DODONGOS_CAVERN].floors |= 1 << 6;
}

/// `cavern-loop`'s save: the upper level's way to the bomb bag: room 9's wall (Bg_Breakwall 0xA014),
/// the upper Lizalfos (En_Zf 0x0600). Master Quest's: its loop to the bomb bag, which is in the lobby
/// (`ddan_scene`'s Bg_Breakwall 0x0007, En_Wonder_Item 0x3FD8, Elf_Msg 0x0C15, Obj_Bombiwa 0x000E and
/// 0x0015, Obj_Switch 0x0A00, Bg_Ydan_Sp 0x1FD4, En_Zf 0x0600 and 0x0500, Obj_Bombiwa 0x8004,
/// Bg_Breakwall 0xA01F, Obj_Bombiwa 0x8012, En_Wonder_Item 0x18DB).
fn cavern_loop(s: &mut SaveContext) {
    if s.preset_mq {
        cavern_open(s);
        s.scene_flags[SCENE_DODONGOS_CAVERN].floors |= (1 << 6) | (1 << 7);
        s.set_event_chk_inf(0xB0);
    } else {
        cavern_upper(s);
    }
    dungeon_switches(s, SCENE_DODONGOS_CAVERN, &[0x14, 0x06], &[0x07, 0x18, 0x0C, 0x0E, 0x0A, 0x15, 0x14, 0x06, 0x04, 0x1F, 0x12, 0x05, 0x1B]);
    dungeon_rooms(s, SCENE_DODONGOS_CAVERN, &[9, 10, 12], &[0, 1, 3, 4, 9, 10, 12]);
}

/// `cavern-bomb-bag`'s save (`cavern-jaw` builds on it).
fn cavern_bomb_bag(s: &mut SaveContext) {
    cavern_loop(s);
    // SCENE_DODONGOS_CAVERN (scene_table.h: 0x01): En_Box 0x0644's treasure flag.
    s.scene_flags[0x01].chest |= 1 << 4;
    item_give(s, None, crate::item::ITEM_BOMB_BAG_20);
}

/// `cavern-jaw`'s save (`cavern-boss` builds on it): the bombs on C-Right (the pause menu's
/// item page), two spent, Bg_Dodoago 0x001A's flag.
fn cavern_jaw(s: &mut SaveContext) {
    cavern_bomb_bag(s);
    s.equips.button_items[3] = crate::item::ITEM_BOMB;
    s.equips.c_button_slots[2] = crate::item::SLOT_BOMB as u8;
    s.inventory.ammo[crate::item::SLOT_BOMB] = 18;
    // The original's way back from the bag comes out by the shortcut pillar's switch (Obj_Switch
    // 0x0A00); Master Quest's pressed it long before.
    dungeon_switches(s, SCENE_DODONGOS_CAVERN, &[0x0A, 0x1A], &[0x1A]);
}

/// `cavern-boss`'s save.
fn cavern_boss(s: &mut SaveContext) {
    cavern_jaw(s);
    // Map_InitRoomData: room 7 entered (room 16 is only fallen through).
    s.scene_flags[0x01].rooms |= 1 << 7;
}

/// `cavern-boss-fight`'s save (`Route::KingDodongo`'s end). SCENE_DODONGOS_CAVERN_BOSS
/// (scene_table.h: 0x12): Bg_Breakwall 0x4001's switch flag 1; save.h:
/// EVENTCHKINF_BEGAN_KING_DODONGO_BATTLE (0x71).
fn cavern_boss_fight(s: &mut SaveContext) {
    cavern_boss(s);
    s.inventory.ammo[crate::item::SLOT_BOMB] = 17;
    s.scene_flags[0x12].swch |= 1 << 1;
    s.set_event_chk_inf(0x71);
}

/// `cavern-boss-beaten`'s save: King Dodongo's room (room 1) cleared (Flags_SetClear at his death).
fn cavern_boss_beaten(s: &mut SaveContext) {
    cavern_boss_fight(s);
    s.scene_flags[0x12].clear |= 1 << 1;
}

/// `goron-ruby`'s save (`Route::Ruby`'s end): the heart container (its flag, Item_Give(ITEM_HEART_CONTAINER):
/// 0x10 more capacity, the health refilled), EVENTCHKINF_25 and the Goron's Ruby
/// (DoorWarp1_ChildWarpOut), the trail's spawn 5.
fn goron_ruby(s: &mut SaveContext) {
    cavern_boss_beaten(s);
    // Item_B_Heart taken: its collectible flag 0x1F (ItemBHeart_Update's Flags_SetCollectible).
    s.scene_flags[0x12].collect |= 1 << 0x1F;
    s.health_capacity += 0x10;
    s.health = s.health_capacity;
    s.set_event_chk_inf(0x25);
    crate::item::item_give(s, None, 0x6D);
}

/// `fairy-fountain`'s save (`Route::FairyWall`'s end): Death Mountain Trail's (SCENE_DEATH_MOUNTAIN_TRAIL
/// 0x60) switch flag 3, the Great Fairy's wall (`Bg_Bombwall` 0x8003), and the bomb it took.
fn fairy_fountain(s: &mut SaveContext) {
    goron_ruby(s);
    s.scene_flags[0x60].swch |= 1 << 3;
    crate::item::inventory_change_ammo(s, crate::item::ITEM_BOMB, -1);
}

/// `fairy-magic`'s save (`Route::GreatFairy`'s end): `isMagicAcquired` (`Bg_Dy_Yoseizo`'s reward on
/// her cue 0x0A), and the meter as `Interface_Update` and `Magic_Update` leave it: `magicLevel` 1,
/// its capacity and `magic` 0x30 (`magicFillTarget` 0x30).
fn fairy_magic(s: &mut SaveContext) {
    fairy_fountain(s);
    s.is_magic_acquired = true;
    s.magic_level = 1;
    s.magic = MAGIC_NORMAL_METER;
    s.magic_capacity = MAGIC_NORMAL_METER as i16;
    s.magic_fill_target = MAGIC_NORMAL_METER as i16;
}

/// fairy-magic's save as the way into Zora's Domain leaves it (`Route::ZorasRiver`'s end):
/// Zelda's Lullaby played at Zora's River's falls (`En_Okarina_Tag` type 1: EVENTCHKINF_39) and the
/// Domain's intro seen (EVENTCHKINF_A4).
fn zoras_domain(s: &mut SaveContext) {
    fairy_magic(s);
    s.set_event_chk_inf(0x39);
    s.set_event_chk_inf(0xA4);
}

/// The diving game's win in the story (not a run, by the user's call of 2026-10-21): the
/// silver scale (`EnDivingGame_GiveScale`: `GI_SCALE_SILVER`, `Item_Give(ITEM_SCALE_SILVER)`) and,
/// once its text is read, `EVENTCHKINF_OBTAINED_SILVER_SCALE` (`save.h`: 0x38,
/// `EnDivingGame_EndMinigameAfterScaleGiven`). Ruto's letter (`zora-letter` on) needs the scale.
fn diving_game_won(s: &mut SaveContext) {
    item_give(s, None, crate::item::ITEM_SCALE_SILVER);
    s.set_event_chk_inf(0x38);
}

/// `jabu-jabu`'s save: `jabu-fish`'s once the fish is let out and Lord Jabu-Jabu has swallowed
/// Link (`Route::JabuFish`'s end).
fn jabu_jabu(s: &mut SaveContext) {
    zoras_domain(s);
    diving_game_won(s);
    s.set_event_chk_inf(0x31);
    s.set_event_chk_inf(0x33);
    s.set_event_chk_inf(0xB7);
    // EVENTCHKINF_OPENED_JABU_JABU (save.h: 0x3A), EVENTCHKINF_B5 (gJabuIntroCs seen).
    s.set_event_chk_inf(0x3A);
    s.set_event_chk_inf(0xB5);
    s.inventory.items[crate::item::SLOT_BOTTLE_1] = crate::item::ITEM_BOTTLE_EMPTY;
    s.equip_item_on_c_left(crate::item::ITEM_BOTTLE_EMPTY);
    // Room 0 on the map (Map_InitRoomData: room 0, its floor's bit 6).
    let f = &mut s.scene_flags[SCENE_JABU_JABU];
    f.rooms |= 1 << 0;
    f.floors |= 1 << 6;
}

/// `SCENE_JABU_JABU` (`scene_table.h`: 0x02).
const SCENE_JABU_JABU: usize = 0x02;

/// `jabu-room-1`'s save: the slingshot on C-Right (the bombs off it), a seed shot. The cow's switch is
/// 0x3B, which leaving the room clears; Master Quest's west cow's, 0x15, stays.
fn jabu_room_1(s: &mut SaveContext) {
    jabu_jabu(s);
    s.equip_item_on_c(2, crate::item::ITEM_SLINGSHOT);
    crate::item::inventory_change_ammo(s, crate::item::ITEM_SLINGSHOT, -1);
    dungeon_switches(s, SCENE_JABU_JABU, &[], &[0x15]);
    dungeon_rooms(s, SCENE_JABU_JABU, &[1], &[1]);
}

/// Master Quest's `jabu-room-14`'s save (`Route::JabuElevator`'s end): the yellow switch's flag 0x19.
fn jabu_room_14(s: &mut SaveContext) {
    jabu_room_1(s);
    let f = &mut s.scene_flags[SCENE_JABU_JABU];
    f.swch |= 1 << 0x19;
    // The pit's floor on the map (Map_InitRoomData: room 1's lower floor, bit 7).
    f.floors |= 1 << 7;
}

/// `jabu-boomerang`'s save: Ruto carried about, room 7's yellow switch (Bg_Bdan_Switch 0x1C01), room
/// 9's chest (En_Box 0x10C1's treasure flag 1) and the boomerang, on C-Down. Master Quest's
/// (`Route::JabuBoomerang`'s end): room 14's chest (treasure flag 6), before Ruto.
fn jabu_boomerang(s: &mut SaveContext) {
    if s.preset_mq {
        jabu_room_14(s);
        item_give(s, None, crate::item::ITEM_BOOMERANG);
        s.scene_flags[SCENE_JABU_JABU].chest |= 1 << 6;
    } else {
        jabu_room_7(s);
        // INFTABLE_RUTO_EXPLAINED_WHY_IN_JABU, _LET_LINK_CARRY (save.h: 0x142, 0x143).
        s.set_inf_table(0x142);
        s.set_inf_table(0x143);
        item_give(s, None, crate::item::ITEM_BOOMERANG);
        s.equip_item_on_c(1, crate::item::ITEM_BOOMERANG);
        s.scene_flags[SCENE_JABU_JABU].chest |= 1 << 1;
    }
    dungeon_switches(s, SCENE_JABU_JABU, &[0x1C], &[]);
    dungeon_rooms(s, SCENE_JABU_JABU, &[9], &[14]);
}

/// `jabu-room-7`'s save: Ruto met in room 2 and dropped to room 3 with Link. Master Quest's
/// (`Route::JabuRuto`'s end), after the boomerang: the bombs on C-Down, room 2's boulders and cow.
fn jabu_room_7(s: &mut SaveContext) {
    if s.preset_mq {
        jabu_boomerang(s);
        s.equip_item_on_c(1, crate::item::ITEM_BOMB);
        crate::item::inventory_change_ammo(s, crate::item::ITEM_BOMB, -1);
        crate::item::inventory_change_ammo(s, crate::item::ITEM_SLINGSHOT, -1);
    } else {
        jabu_room_1(s);
        // The pit's floor on the map (room 3's, bit 7).
        s.scene_flags[SCENE_JABU_JABU].floors |= 1 << 7;
    }
    // INFTABLE_RUTO_MET_FIRST_TIME (save.h: 0x141).
    s.set_inf_table(0x141);
    dungeon_switches(s, SCENE_JABU_JABU, &[], &[0x06, 0x11, 0x1A, 0x13]);
    dungeon_rooms(s, SCENE_JABU_JABU, &[2, 3, 7], &[2, 7]);
}

/// Master Quest's `jabu-web`'s save (`Route::JabuWeb`'s end): room 11's stick, its torch, room 7's web.
fn jabu_web(s: &mut SaveContext) {
    jabu_room_7(s);
    item_give(s, None, crate::item::ITEM_DEKU_STICK);
    s.equip_item_on_c(0, crate::item::ITEM_DEKU_STICK);
    let f = &mut s.scene_flags[SCENE_JABU_JABU];
    f.chest |= 1 << 9;
    f.swch |= (1 << 0x01) | (1 << 0x16);
    f.rooms |= 1 << 11;
}

/// `jabu-crystal`'s save: the three tentacles (En_Ba 0x0B00, 0x0C02, 0x0A01: rooms 10, 11 and 8), whose
/// flags take the barriers (En_Bx) away. Master Quest's: the way's two (gray 0x0A, red 0x0B) and room
/// 7's boulders (0x1C).
fn jabu_crystal(s: &mut SaveContext) {
    if s.preset_mq { jabu_web(s) } else { jabu_boomerang(s) }
    dungeon_switches(s, SCENE_JABU_JABU, &[0x0B, 0x0C, 0x0A], &[0x0A, 0x0B, 0x1C]);
    dungeon_rooms(s, SCENE_JABU_JABU, &[8, 10, 11, 12], &[8, 9]);
}

/// `jabu-barinade`'s save: Big Octo beaten, up through rooms 6 and 4, room 1's platform ridden down,
/// door 0's switch shot (0x3D: room 5's own). Master Quest's (`Route::JabuCrystal`'s end): the
/// crystal's flag 0x14, rooms 5 and 15.
fn jabu_barinade(s: &mut SaveContext) {
    if s.preset_mq {
        jabu_crystal(s);
    } else {
        jabu_big_octo(s);
        // Room 6 cleared with Big Octo beaten; Bg_Bdan_Objects 0x1F00 up, 0x1D03 fallen.
        s.scene_flags[SCENE_JABU_JABU].clear |= 1 << 6;
    }
    crate::item::inventory_change_ammo(s, crate::item::ITEM_SLINGSHOT, -1);
    dungeon_switches(s, SCENE_JABU_JABU, &[0x1F, 0x1D], &[0x14]);
    dungeon_rooms(s, SCENE_JABU_JABU, &[4, 5, 15], &[5, 15]);
}

/// `jabu-sapphire`'s save: Ruto's walk to the Sapphire (`save.h`: `INFTABLE_RUTO_EXPLAINED_WHY_IN_JABU`
/// 0x142, `_LET_LINK_CARRY` 0x143, `_BROUGHT_TO_SAPPHIRE_ROOM` 0x144, `_HAS_SAPPHIRE` 0x145; her switch
/// flag 0x02, `En_Ru1` 0x0203's). Master Quest's, a side trip there: the green tentacle too (0x0C).
fn jabu_sapphire(s: &mut SaveContext) {
    if s.preset_mq { jabu_room_7(s) } else { jabu_crystal(s) }
    for f in [0x142, 0x143, 0x144, 0x145] {
        s.set_inf_table(f);
    }
    dungeon_switches(s, SCENE_JABU_JABU, &[0x02], &[0x0C, 0x02]);
    dungeon_rooms(s, SCENE_JABU_JABU, &[6], &[3, 6, 10]);
}

/// `jabu-big-octo`'s save (`Route::JabuOcto`'s end): `INFTABLE_RUTO_ABDUCTED` (0x146).
fn jabu_big_octo(s: &mut SaveContext) {
    jabu_sapphire(s);
    s.set_inf_table(0x146);
}

/// `SCENE_JABU_JABU_BOSS` (`scene_table.h`: 0x13).
const SCENE_JABU_JABU_BOSS: usize = 0x13;

/// `barinade-fight`'s save (`Route::Barinade`'s end): `EVENTCHKINF_BEGAN_BARINADE_BATTLE` (0x76),
/// set by his intro as the title card shows; and, for the fight's debug starts, the boomerang on
/// C-Down in place of the bombs (no use against him), as the pause menu's item page would put it.
fn barinade_fight(s: &mut SaveContext) {
    jabu_barinade(s);
    s.set_event_chk_inf(0x76);
    s.equip_item_on_c(1, crate::item::ITEM_BOOMERANG);
}

/// `barinade-beaten`'s save: Barinade's room (room 1) cleared (`Flags_SetClear` at his death).
fn barinade_beaten(s: &mut SaveContext) {
    barinade_fight(s);
    s.scene_flags[SCENE_JABU_JABU_BOSS].clear |= 1 << 1;
}

/// `zora-sapphire`'s save (`Route::Sapphire`'s end): the heart container (its flag 0x1F,
/// Item_Give(ITEM_HEART_CONTAINER): 0x10 more capacity, the health refilled), EVENTCHKINF_37 and the
/// Zora's Sapphire (`DoorWarp1_RutoWarpOut`), at Zora's Fountain after `gZorasFountainSapphireCs`.
fn zora_sapphire(s: &mut SaveContext) {
    barinade_beaten(s);
    // Item_B_Heart taken: its collectible flag 0x1F (ItemBHeart_Update's Flags_SetCollectible).
    s.scene_flags[SCENE_JABU_JABU_BOSS].collect |= 1 << 0x1F;
    s.health_capacity += 0x10;
    s.health = s.health_capacity;
    s.set_event_chk_inf(0x37);
    crate::item::item_give(s, None, crate::item::ITEM_ZORA_SAPPHIRE);
}

/// `zelda-fled`'s save (`Route::Escape`'s end): `Bg_Spot00_Hanebasi`'s trigger set
/// `EVENTCHKINF_ZELDA_FLED_CASTLE` (0x80) and `EVENTCHKINF_82`.
fn zelda_fled(s: &mut SaveContext) {
    zora_sapphire(s);
    s.set_event_chk_inf(EVENTCHKINF_ZELDA_FLED_CASTLE);
    s.set_event_chk_inf(0x82);
}

/// `ocarina-of-time`'s save (`Route::OcarinaOfTime`'s end): `ItemOcarina_WaitInWater` taken
/// (`EVENTCHKINF_43`, `Flags_SetSwitch(play, 3)` in `SCENE_HYRULE_FIELD`, 0x51), its get-item
/// (`Item_Give(ITEM_OCARINA_OF_TIME)`: the Fairy Ocarina's slot), the Temple of Time's playback
/// (`Item_Give(ITEM_SONG_TIME)`) and `gHyruleFieldGetOoTCs` (`sEntranceCutsceneTable`'s
/// `EVENTCHKINF_A9`).
fn ocarina_of_time(s: &mut SaveContext) {
    zelda_fled(s);
    s.set_event_chk_inf(0x43);
    s.scene_flags[0x51].swch |= 1 << 3;
    crate::item::item_give(s, None, crate::item::ITEM_OCARINA_OF_TIME);
    crate::item::item_give(s, None, crate::item::ITEM_SONG_TIME);
    s.set_event_chk_inf(0xA9);
}

/// `ocarina-c`'s save (`frogs-choir` and `scarecrow-song` build on it): `ocarina-of-time` with
/// the Ocarina of Time on C-Down (the item page's `KaleidoScope_SetupItemEquip`) and the Song of
/// Storms.
fn ocarina_c(s: &mut SaveContext) {
    ocarina_of_time(s);
    s.equip_item_on_c(1, crate::item::ITEM_OCARINA_OF_TIME);
    crate::item::item_give(s, None, crate::item::ITEM_SONG_STORMS);
}

/// `master-sword`'s save: `ocarina-of-time` with the Door of Time opened
/// (`EVENTCHKINF_OPENED_DOOR_OF_TIME`, 0x4B), the sword revealed
/// (`EVENTCHKINF_REVEALED_MASTER_SWORD`, 0x4F) and obtained (`EVENTCHKINF_OBTAINED_MASTER_SWORD`,
/// 0x45): `Bg_Toki_Swd` offers itself to the child, and the pull's terminator 8 makes him an
/// adult at `ENTR_TEMPLE_OF_TIME_2` rather than going to the cutscene map. And what comes before
/// any second pull in the story: `EVENTCHKINF_A7`, the Temple's intro (`ENTR_TEMPLE_OF_TIME_0`,
/// the debug start's entrance); `EVENTCHKINF_C9`, the first return from the Chamber of the Sages
/// (`Demo_Effect`'s time warp shrinking at `ENTR_TEMPLE_OF_TIME_4`); `EVENTCHKINF_C5`, Sheik's
/// awakening (`En_Xc` 9 would start it as the adult arrives); and `EVENTCHKINF_55`, the Prelude of
/// Light, which a child pulling the sword again always has (the adult puts it back only with it:
/// without it `En_Xc` 9 would stand by the pedestal, blocking it, where the adult arrives).
fn master_sword(s: &mut SaveContext) {
    ocarina_of_time(s);
    s.set_event_chk_inf(0xA7);
    s.set_event_chk_inf(0x4B);
    s.set_event_chk_inf(0x4F);
    s.set_event_chk_inf(0x45);
    s.set_event_chk_inf(0xC9);
    s.set_event_chk_inf(0xC5);
    s.set_event_chk_inf(0x55);
}

/// `master-sword-adult`'s save (`Route::MasterSwordPull`'s end): `master-sword` with the pull's
/// `Item_Give(ITEM_SWORD_MASTER)` and the terminator's age change (`Play_Destroy`'s
/// `Inventory_SwapAgeEquipment` while a child, then `Player_Destroy`'s `linkAge`).
fn master_sword_adult(s: &mut SaveContext) {
    master_sword(s);
    crate::item::item_give(s, None, crate::item::ITEM_SWORD_MASTER);
    s.inventory_swap_age_equipment();
    s.adult = true;
}

/// `door-of-time`'s save (`Route::DoorOfTime`'s end): `ocarina-of-time` with the Temple's intro
/// (`sEntranceCutsceneTable`'s `EVENTCHKINF_A7`), the Ocarina of Time on C-Down (the item page's
/// `KaleidoScope_SetupItemEquip`) and the door opened (`Demo_Kankyo`'s
/// `EVENTCHKINF_OPENED_DOOR_OF_TIME`).
fn door_of_time(s: &mut SaveContext) {
    ocarina_of_time(s);
    s.set_event_chk_inf(0xA7);
    s.equip_item_on_c(1, crate::item::ITEM_OCARINA_OF_TIME);
    s.set_event_chk_inf(0x4B);
}

/// `light-medallion`'s save (`Route::FirstPull`'s end): `door-of-time` with the reveal
/// (`EVENTCHKINF_REVEALED_MASTER_SWORD`), the pull (`Item_Give(ITEM_SWORD_MASTER)`, terminator
/// 8's `EVENTCHKINF_OBTAINED_MASTER_SWORD`), terminator 25's age change (`Play_Destroy`'s
/// `Inventory_SwapAgeEquipment` while a child, then `Player_Destroy`'s `linkAge`) and Rauru's
/// `Item_Give(ITEM_MEDALLION_LIGHT)`.
fn light_medallion(s: &mut SaveContext) {
    door_of_time(s);
    s.set_event_chk_inf(0x4F);
    crate::item::item_give(s, None, crate::item::ITEM_SWORD_MASTER);
    s.set_event_chk_inf(0x45);
    s.inventory_swap_age_equipment();
    s.adult = true;
    crate::item::item_give(s, None, crate::item::ITEM_MEDALLION_LIGHT);
}

/// `adult-awake`'s save (`Route::Awakening`'s end): `light-medallion` with Sheik's awakening
/// (`EnXc_InitTempleOfTime`'s `EVENTCHKINF_C5`) and the return's time warp gone
/// (`DemoEffect_UpdateTimeWarpReturnFromChamberOfSages`' `EVENTCHKINF_C9`).
fn adult_awake(s: &mut SaveContext) {
    light_medallion(s);
    s.set_event_chk_inf(0xC5);
    s.set_event_chk_inf(0xC9);
}

/// `epona`'s save, a debug start: `adult-awake` with `EVENTCHKINF_EPONA_OBTAINED` (0x18).
fn epona(s: &mut SaveContext) {
    adult_awake(s);
    s.set_event_chk_inf(0x18);
}

/// `ingo-rental`'s save: `adult-awake` past a first ridden rental, with 60 Rupees.
fn ingo_rental(s: &mut SaveContext) {
    adult_awake(s);
    s.set_inf_table(0x9A);
    s.set_inf_table(0xAB);
    s.set_event_chk_inf(0x1B);
    s.rupees = 60;
}

/// `eventInf[EVENTINF_INDEX_HORSES]` after `EnHorseGameCheck_FinishIngoRace`: the race's state
/// (bits 0 to 3) and `EVENTINF_INGO_RACE_0F` (bit 15); the race was on Epona
/// (`EVENTINF_INGO_RACE_HORSETYPE` 0).
fn ingo_race_over(s: &mut SaveContext, state: u16) {
    ingo_rental(s);
    s.rupees = 50;
    s.event_inf[0] = state | (1 << 15);
}

/// `ingo-race-lost`'s save.
fn ingo_race_lost(s: &mut SaveContext) {
    ingo_race_over(s, 3);
}

/// `ingo-first-win`'s save.
fn ingo_first_win(s: &mut SaveContext) {
    ingo_race_over(s, 4);
}

/// `ingo-second-win`'s save.
fn ingo_second_win(s: &mut SaveContext) {
    ingo_race_over(s, 6);
    // EVENTINF_INGO_RACE_SECOND_RACE (bit 6), set as the first win called the second race.
    s.event_inf[0] |= 1 << 6;
}

/// `epona-won`'s save.
fn epona_won(s: &mut SaveContext) {
    ingo_second_win(s);
    s.set_event_chk_inf(0x18);
}

/// `hookshot`'s save: `epona-won` with Dampé's chest (`SCENE_WINDMILL_AND_DAMPES_GRAVE`, 0x48:
/// chest flag 0, `ENBOX_GET_CHEST_FLAG(0x1100)`) opened and its hookshot (`Item_Give`), put on
/// C-Left (the story leaves the buttons to the player; C-Left is `epona-won`'s empty one).
fn hookshot(s: &mut SaveContext) {
    use crate::item::{ITEM_HOOKSHOT, item_give, slot};
    epona_won(s);
    s.scene_flags[0x48].chest |= 1 << 0;
    item_give(s, None, ITEM_HOOKSHOT);
    s.equips.button_items[1] = ITEM_HOOKSHOT;
    s.equips.c_button_slots[0] = slot(ITEM_HOOKSHOT) as u8;
}

/// `minuet`'s save: `hookshot` with what the Lost Woods and the meadow's top set: Mido let by
/// (`EnMd_BlockPath` after Saria's Song: `EVENTCHKINF_0A`) and Sheik's lesson
/// (`EnXc_MinuetCS`: `EVENTCHKINF_50`, `Item_Give(ITEM_SONG_MINUET)`).
fn minuet(s: &mut SaveContext) {
    hookshot(s);
    s.set_event_chk_inf(0x0A);
    s.set_event_chk_inf(0x50);
    crate::item::item_give(s, None, crate::item::ITEM_SONG_MINUET);
}

/// `SCENE_FOREST_TEMPLE` (`scene_table.h`: 0x03).
const SCENE_FOREST_TEMPLE: usize = 0x03;
const SCENE_FIRE_TEMPLE: usize = 0x04;

/// `fire-temple`'s save, a debug start: `forest-medallion` with the Goron Tunic worn and the Bolero of
/// Fire learned.
fn fire_temple(s: &mut SaveContext) {
    use crate::item::{ITEM_SONG_BOLERO, ITEM_TUNIC_GORON, item_give};
    let forest = SAVE_PRESETS.iter().find(|p| p.name == "forest-medallion").expect("a preset above");
    (forest.apply)(s);
    item_give(s, None, ITEM_TUNIC_GORON);
    // Inventory_ChangeEquipment(EQUIP_TYPE_TUNIC, EQUIP_VALUE_TUNIC_GORON).
    s.equips.equipment = s.equips.equipment & !0x0F00 | 2 << 8;
    s.set_event_chk_inf(0x51);
    item_give(s, None, ITEM_SONG_BOLERO);
}

/// `forest-bow`'s save, a debug start: `minuet` with the Forest Temple played to the bow. The
/// elevator's flag is the Poe sisters' (`En_Po_Sisters`' intro sets 0x1B), the locked doors' are
/// their `Door_Shutter`s' and `En_Door`'s (14: 0x0081; 25 and 26: 0x02C2, 0x02C3), 0x05 and 0x07
/// `Obj_Blockstop`'s, 0x15 `Bg_Mori_Bigst`'s; the chests with the keys used and the bow's.
fn forest_bow(s: &mut SaveContext) {
    use crate::item::{ITEM_BOW, item_give, slot};
    minuet(s);
    let f = &mut s.scene_flags[SCENE_FOREST_TEMPLE];
    for flag in [0x01, 0x02, 0x03, 0x05, 0x07, 0x15, 0x1B] {
        f.swch |= 1 << flag;
    }
    for chest in [0x00, 0x03, 0x0C] {
        f.chest |= 1 << chest;
    }
    f.clear |= 1 << 6;
    for room in [0, 1, 2, 4, 5, 6, 11, 12, 19] {
        f.rooms |= 1 << room;
    }
    item_give(s, None, ITEM_BOW);
    s.equips.button_items[2] = ITEM_BOW;
    s.equips.c_button_slots[1] = slot(ITEM_BOW) as u8;
}

/// `ice-cavern`'s save, a debug start: `fire-medallion` in the Kokiri Tunic
/// (`Inventory_ChangeEquipment(EQUIP_TYPE_TUNIC, EQUIP_VALUE_TUNIC_KOKIRI)`) with blue fire caught in
/// two bottles, on C-Left (the cavern has its own, En_Ice_Hono's; King Zora wants some).
fn ice_cavern(s: &mut SaveContext) {
    use crate::item::{ITEM_BOTTLE_BLUE_FIRE, SLOT_BOTTLE_1};
    let fire = SAVE_PRESETS.iter().find(|p| p.name == "fire-medallion").expect("a preset above");
    (fire.apply)(s);
    s.equips.equipment = s.equips.equipment & !0x0F00 | 1 << 8;
    s.inventory.items[SLOT_BOTTLE_1] = ITEM_BOTTLE_BLUE_FIRE;
    s.inventory.items[SLOT_BOTTLE_1 + 1] = ITEM_BOTTLE_BLUE_FIRE;
    s.equips.button_items[1] = ITEM_BOTTLE_BLUE_FIRE;
    s.equips.c_button_slots[0] = SLOT_BOTTLE_1 as u8;
}

/// `water-temple`'s save, a debug start: `ice-cavern` with the cavern's chest and Sheik's song, and
/// King Zora thawed (`EnKz_Update`: `INFTABLE_138`) and his tunic given.
fn water_temple(s: &mut SaveContext) {
    use crate::item::{ITEM_BOOTS_IRON, ITEM_OCARINA_OF_TIME, ITEM_SONG_SERENADE, ITEM_TUNIC_ZORA, item_give, slot};
    ice_cavern(s);
    item_give(s, None, ITEM_BOOTS_IRON);
    s.set_event_chk_inf(0x52);
    item_give(s, None, ITEM_SONG_SERENADE);
    s.set_inf_table(0x138);
    s.set_inf_table(0x139);
    item_give(s, None, ITEM_TUNIC_ZORA);
    // Inventory_ChangeEquipment(EQUIP_TYPE_TUNIC, EQUIP_VALUE_TUNIC_ZORA).
    s.equips.equipment = s.equips.equipment & !0x0F00 | 3 << 8;
    s.equips.button_items[1] = ITEM_OCARINA_OF_TIME;
    s.equips.c_button_slots[0] = slot(ITEM_OCARINA_OF_TIME) as u8;
}

/// `water-longshot`'s save, a debug start: `water-temple` with the Longshot in the hookshot's place
/// (`Item_Give(ITEM_LONGSHOT)`), on C-Right, and the temple's DUNGEON_BOSS_KEY, _COMPASS and _MAP.
fn water_longshot(s: &mut SaveContext) {
    use crate::item::{ITEM_LONGSHOT, item_give, slot};
    water_temple(s);
    item_give(s, None, ITEM_LONGSHOT);
    s.equips.button_items[3] = ITEM_LONGSHOT;
    s.equips.c_button_slots[2] = slot(ITEM_LONGSHOT) as u8;
    s.inventory.dungeon_items[SCENE_WATER_TEMPLE] |= 0b111;
}

/// `nocturne`'s save: `water-medallion`'s, out of the Chamber.
fn nocturne(s: &mut SaveContext) {
    let water = SAVE_PRESETS.iter().find(|p| p.name == "water-medallion").expect("a preset above");
    (water.apply)(s);
}

/// `shadow-temple`'s save, a debug start: `nocturne` with the Nocturne and the Lens of Truth.
/// `spells`' and `magic-arrows`' save: all six medallions, the three spells, the three magic arrows and
/// the double magic meter.
fn castle_ready(s: &mut SaveContext) {
    use crate::item::*;
    let spirit = SAVE_PRESETS.iter().find(|p| p.name == "spirit-medallion").expect("a preset above");
    (spirit.apply)(s);
    s.chamber_cutscene_num = 0;
    for i in [ITEM_DINS_FIRE, ITEM_FARORES_WIND, ITEM_NAYRUS_LOVE, ITEM_ARROW_FIRE, ITEM_ARROW_ICE, ITEM_ARROW_LIGHT] {
        item_give(s, None, i);
    }
    // Bg_Dy_Yoseizo's upgrade.
    s.is_double_magic_acquired = true;
    s.magic_level = 2;
    s.magic = crate::magic::MAGIC_DOUBLE_METER;
    s.magic_capacity = crate::magic::MAGIC_DOUBLE_METER as i16;
    s.magic_fill_target = crate::magic::MAGIC_DOUBLE_METER as i16;
}
/// `castle`'s save, a debug start.
fn castle(s: &mut SaveContext) {
    use crate::item::*;
    castle_ready(s);
    for i in [ITEM_STRENGTH_GOLD_GAUNTLETS, ITEM_SHIELD_MIRROR, ITEM_BOOTS_HOVER, ITEM_LENS_OF_TRUTH, ITEM_LONGSHOT] {
        item_give(s, None, i);
    }
    // Inventory_ChangeEquipment(EQUIP_TYPE_SHIELD, EQUIP_VALUE_SHIELD_MIRROR).
    s.equips.equipment = s.equips.equipment & !0x00F0 | 3 << 4;
    on_c_buttons(s, [ITEM_LENS_OF_TRUTH, ITEM_LONGSHOT, ITEM_BOW]);
    s.equips.button_items[3] = ITEM_BOW_LIGHT;
    s.set_event_chk_inf(EVENTCHKINF_CREATED_RAINBOW_BRIDGE);
}
/// `items` on C-Left, C-Down and C-Right.
fn on_c_buttons(s: &mut SaveContext, items: [u8; 3]) {
    for (i, item) in items.into_iter().enumerate() {
        s.equips.button_items[i + 1] = item;
        s.equips.c_button_slots[i] = crate::item::slot(item) as u8;
    }
}
fn gerudo_valley(s: &mut SaveContext) {
    use crate::item::{ITEM_BOW, ITEM_LONGSHOT, ITEM_OCARINA_OF_TIME};
    let shadow = SAVE_PRESETS.iter().find(|p| p.name == "shadow-medallion").expect("a preset above");
    (shadow.apply)(s);
    s.chamber_cutscene_num = 0;
    // Inventory_ChangeEquipment(EQUIP_TYPE_BOOTS, EQUIP_VALUE_BOOTS_KOKIRI).
    s.equips.equipment = s.equips.equipment & !0xF000 | 1 << 12;
    on_c_buttons(s, [ITEM_BOW, ITEM_LONGSHOT, ITEM_OCARINA_OF_TIME]);
}
fn gerudo_card(s: &mut SaveContext) {
    use crate::item::{ITEM_BOW, ITEM_GERUDOS_CARD, ITEM_LENS_OF_TRUTH, ITEM_OCARINA_OF_TIME, item_give};
    gerudo_valley(s);
    for flag in 0x90..=0x93 {
        s.set_event_chk_inf(flag);
    }
    item_give(s, None, ITEM_GERUDOS_CARD);
    on_c_buttons(s, [ITEM_LENS_OF_TRUTH, ITEM_BOW, ITEM_OCARINA_OF_TIME]);
}
fn spirit_child(s: &mut SaveContext) {
    use crate::item::{ITEM_BOMBCHU, ITEM_BOMBCHUS_20, ITEM_BOOMERANG, ITEM_SLINGSHOT, ITEM_SONG_REQUIEM, item_give};
    child_again(s);
    s.set_event_chk_inf(0xAC);
    item_give(s, None, ITEM_SONG_REQUIEM);
    item_give(s, None, ITEM_BOMBCHUS_20);
    on_c_buttons(s, [ITEM_SLINGSHOT, ITEM_BOOMERANG, ITEM_BOMBCHU]);
}
/// `town-games`' save, a debug start.
fn town_games(s: &mut SaveContext) {
    use crate::item::{ITEM_BOMBCHU, ITEM_LENS_OF_TRUTH, ITEM_SLINGSHOT, item_give};
    spirit_child(s);
    item_give(s, None, ITEM_LENS_OF_TRUTH);
    on_c_buttons(s, [ITEM_SLINGSHOT, ITEM_LENS_OF_TRUTH, ITEM_BOMBCHU]);
    full_adults_wallet(s);
}
/// The Happy Mask Shop open (`INFTABLE_76`: Zelda's letter shown to Kakariko's guard) and the letter
/// in the trade slot.
fn mask_shop(s: &mut SaveContext) {
    town_games(s);
    s.set_inf_table(0x76);
    s.inventory.items[crate::item::SLOT_TRADE_CHILD] = crate::item::ITEM_ZELDAS_LETTER;
}
/// Three masks on the C buttons, the first in the trade slot.
fn masks(s: &mut SaveContext, items: [u8; 3]) {
    mask_shop(s);
    s.inventory.items[crate::item::SLOT_TRADE_CHILD] = items[0];
    s.equips.button_items[1..4].copy_from_slice(&items);
    s.equips.c_button_slots = [crate::item::SLOT_TRADE_CHILD as u8; 3];
}
/// The adult's wallet, full: 200 rupees.
fn full_adults_wallet(s: &mut SaveContext) {
    crate::item::item_give(s, None, crate::item::ITEM_ADULTS_WALLET);
    s.rupees = 200;
}
fn spirit_temple(s: &mut SaveContext) {
    use crate::item::{ITEM_BOW, ITEM_LONGSHOT, ITEM_OCARINA_OF_TIME, ITEM_SONG_REQUIEM, ITEM_STRENGTH_SILVER_GAUNTLETS, item_give};
    gerudo_card(s);
    s.set_event_chk_inf(0xAC);
    item_give(s, None, ITEM_SONG_REQUIEM);
    item_give(s, None, ITEM_STRENGTH_SILVER_GAUNTLETS);
    on_c_buttons(s, [ITEM_BOW, ITEM_LONGSHOT, ITEM_OCARINA_OF_TIME]);
}
fn spirit_mirror(s: &mut SaveContext) {
    spirit_temple(s);
    crate::item::item_give(s, None, crate::item::ITEM_SHIELD_MIRROR);
    // Inventory_ChangeEquipment(EQUIP_TYPE_SHIELD, EQUIP_VALUE_SHIELD_MIRROR).
    s.equips.equipment = s.equips.equipment & !0x00F0 | 3 << 4;
    s.inventory.dungeon_items[SCENE_SPIRIT_TEMPLE] |= 0b111;
    s.inventory.dungeon_keys[SCENE_SPIRIT_TEMPLE] = 5;
}
/// `castle-escape`'s save, a debug start.
fn castle_escape(s: &mut SaveContext) {
    use crate::item::{ITEM_ARROW_LIGHT, ITEM_MEDALLION_FOREST, ITEM_MEDALLION_LIGHT, item_give};
    spirit_mirror(s);
    for item in ITEM_MEDALLION_FOREST..=ITEM_MEDALLION_LIGHT {
        item_give(s, None, item);
    }
    item_give(s, None, ITEM_ARROW_LIGHT);
    s.respawn[RESPAWN_MODE_DOWN].temp_swch_flags = 1 << (0x36 - 0x20) | 1 << (0x37 - 0x20);
    s.respawn_flag = -2;
    s.sub_timer_state = SUBTIMER_STATE_DOWN_INIT;
    s.sub_timer_seconds = 180;
}
fn shadow_temple(s: &mut SaveContext) {
    use crate::item::{ITEM_LENS_OF_TRUTH, ITEM_SONG_NOCTURNE, item_give, slot};
    nocturne(s);
    s.set_event_chk_inf(0xAA);
    s.set_event_chk_inf(0x54);
    item_give(s, None, ITEM_SONG_NOCTURNE);
    item_give(s, None, ITEM_LENS_OF_TRUTH);
    // Inventory_ChangeEquipment(EQUIP_TYPE_TUNIC, EQUIP_VALUE_TUNIC_KOKIRI).
    s.equips.equipment = s.equips.equipment & !0x0F00 | 1 << 8;
    s.equips.button_items[2] = ITEM_LENS_OF_TRUTH;
    s.equips.c_button_slots[1] = slot(ITEM_LENS_OF_TRUTH) as u8;
}

/// `shadow-hover`'s save, a debug start: `shadow-temple` with its Hover Boots, keys and map.
fn shadow_hover(s: &mut SaveContext) {
    shadow_temple(s);
    crate::item::item_give(s, None, crate::item::ITEM_BOOTS_HOVER);
    // Inventory_ChangeEquipment(EQUIP_TYPE_BOOTS, EQUIP_VALUE_BOOTS_HOVER).
    s.equips.equipment = s.equips.equipment & !0xF000 | 3 << 12;
    s.inventory.dungeon_items[SCENE_SHADOW_TEMPLE] |= 0b111;
    s.inventory.dungeon_keys[SCENE_SHADOW_TEMPLE] = 5;
}

/// `well`'s save, a debug start: `child-again` with the well drained.
fn well(s: &mut SaveContext) {
    use crate::item::{ITEM_BOMB, ITEM_OCARINA_OF_TIME, ITEM_SLINGSHOT, ITEM_SONG_STORMS, item_give, slot};
    child_again(s);
    item_give(s, None, ITEM_SONG_STORMS);
    s.set_event_chk_inf(0x67);
    for (button, item) in [(1, ITEM_OCARINA_OF_TIME), (2, ITEM_SLINGSHOT), (3, ITEM_BOMB)] {
        s.equips.button_items[button] = item;
        s.equips.c_button_slots[button - 1] = slot(item) as u8;
    }
}

/// `malon-record`'s save, a debug start: `epona-won` with the obstacle course just won in 45
/// seconds (`EnHorseGameCheck_UpdateMalonRace`'s `MALONRACE_SUCCESS`: the timer frozen counting up;
/// Malon's talks set `INFTABLE_B8` (her thanks, 0x2000), `INFTABLE_B9` (0x2002) and
/// `EVENTINF_HORSES_0A` (the course taken)). The race word is as `En_In`'s init leaves it at the
/// ranch's gateway (`sIsObedient`: 0), then bit 0x0A.
fn malon_record(s: &mut SaveContext) {
    epona_won(s);
    s.set_inf_table(0xB8);
    s.set_inf_table(0xB9);
    s.event_inf[0] = 1 << 0x0A;
    s.timer_seconds = 45;
    s.timer_state = TIMER_STATE_UP_FREEZE;
}

/// `prelude`'s save, a debug start: `adult-awake` with what the Forest Temple's blue warp gives
/// (`DoorWarp1_AdultWarpOut`: `EVENTCHKINF_48`, `Item_Give(ITEM_MEDALLION_FOREST)`).
fn prelude(s: &mut SaveContext) {
    adult_awake(s);
    s.set_event_chk_inf(0x48);
    crate::item::item_give(s, None, crate::item::ITEM_MEDALLION_FOREST);
}

/// `prelude-learned`'s save (`Route::Prelude`'s end): `EnXc_InitTempleOfTime`'s
/// `EVENTCHKINF_55` and `Item_Give(ITEM_SONG_PRELUDE)` (`item.h`: 0x5F).
fn prelude_learned(s: &mut SaveContext) {
    prelude(s);
    s.set_event_chk_inf(0x55);
    crate::item::item_give(s, None, 0x5F);
}

/// `child-again`'s save (`Route::SwordBack`'s end): terminator 8's age change while an adult
/// (`Inventory_SwapAgeEquipment`, then `Player_Destroy`'s `linkAge`).
fn child_again(s: &mut SaveContext) {
    prelude_learned(s);
    s.inventory_swap_age_equipment();
    s.adult = false;
}

/// `cavern-stairs`' save (`Route::FallingStairs`' end): `SCENE_DODONGOS_CAVERN` (`scene_table.h`:
/// 0x01): `Bg_Ddan_Kd` 0x000B's switch flag, room 2 on the map (`Map_InitRoomData`), a bomb.
fn cavern_stairs(s: &mut SaveContext) {
    fairy_magic(s);
    let f = &mut s.scene_flags[0x01];
    f.swch |= 1 << 0x0B;
    f.rooms |= 1 << 2;
    crate::item::inventory_change_ammo(s, crate::item::ITEM_BOMB, -1);
}

/// `cavern-rooms`' save (`Route::ShieldChest`'s end): room 14's chest (`En_Box` 0x5541: treasure
/// flag 1, `GI_SHIELD_HYLIAN`, a blue rupee as Link has the shield: `Item_CheckObtainability`),
/// room 14 on the map.
fn cavern_rooms(s: &mut SaveContext) {
    cavern_stairs(s);
    let f = &mut s.scene_flags[0x01];
    f.chest |= 1 << 1;
    f.rooms |= 1 << 14;
    s.rupees += 5;
}

/// `goron-bracelet`'s save (`cavern-open` builds on it).
fn goron_bracelet(s: &mut SaveContext) {
    ranch_epona(s);
    // save.h: EVENTCHKINF_A1, EVENTCHKINF_A6 (sEntranceCutsceneTable's flags for
    // ENTR_DEATH_MOUNTAIN_TRAIL_0 and ENTR_GORON_CITY_0). SCENE_GORON_CITY (scene_table.h: 0x62):
    // Bg_Spot18_Shutter 0x001B's switch flag, which En_Okarina_Tag 0x1C9B sets.
    s.set_event_chk_inf(0xA1);
    s.set_event_chk_inf(0xA6);
    s.scene_flags[0x62].swch |= 1 << 0x1B;
    item_give(s, None, crate::item::ITEM_STRENGTH_GORONS_BRACELET);
}

/// `ranch-epona`'s save (`cavern-bombs` builds on it).
fn ranch_epona(s: &mut SaveContext) {
    lost_woods_games(s);
    // save.h: EVENTCHKINF_B4 (sEntranceCutsceneTable's flag for ENTR_LON_LON_RANCH_0),
    // EVENTCHKINF_TALKED_TO_CHILD_MALON_AT_RANCH 0x15, EVENTCHKINF_CAN_LEARN_EPONAS_SONG 0x16,
    // INFTABLE_TOLD_EPONA_IS_SCARED 0x85, INFTABLE_TALKED_TO_TALON_IN_RANCH_HOUSE 0x7E,
    // ITEMGETINF_TALON_BOTTLE 0x02. item.h: ITEM_SONG_EPONA 0x61, ITEM_BOTTLE_MILK_FULL 0x1A
    // (into the first bottle's slot). The cucco game's 10 rupees.
    s.set_event_chk_inf(0xB4);
    s.set_event_chk_inf(0x15);
    s.set_event_chk_inf(0x16);
    s.set_inf_table(0x85);
    s.set_inf_table(0x7E);
    s.set_item_get_inf(0x02);
    item_give(s, None, 0x61);
    item_give(s, None, 0x1A);
    s.rupees -= 10;
}

/// `lost-woods-games`' save (`ranch-epona` builds on it).
fn lost_woods_games(s: &mut SaveContext) {
    meadow_saria(s);
    // save.h: ITEMGETINF_16 (En_Skj's heart piece), ITEMGETINF_17 (the memory game's),
    // ITEMGETINF_1D (En_Dnt_Nomal's seed bag). item.h: ITEM_HEART_PIECE 0x73 (Item_Give
    // adds one to questItems' count), ITEM_BULLET_BAG_40 0x48 (the upgrade and its 40
    // seeds). sOcarinaGameRewards' green and blue rupees: 20 + 1 + 5.
    s.set_item_get_inf(0x16);
    s.set_item_get_inf(0x17);
    s.set_item_get_inf(0x1D);
    item_give(s, None, crate::item::ITEM_HEART_PIECE);
    item_give(s, None, crate::item::ITEM_HEART_PIECE);
    item_give(s, None, crate::item::ITEM_BULLET_BAG_40);
    s.ocarina_game_round_num = 3;
    s.rupees += 1 + 5;
}

/// `meadow-saria`'s save (`lost-woods-games` builds on it).
fn meadow_saria(s: &mut SaveContext) {
    graveyard_sun(s);
    // SCENE_LOST_WOODS (0x5B): En_Owl 0x02C7's switch flag; SCENE_SACRED_FOREST_MEADOW
    // (0x56): En_Wf 0x1F00's. ITEM_SONG_SARIA (item.h: 0x62).
    s.scene_flags[0x5B].swch |= 1 << 7;
    s.scene_flags[0x56].swch |= 1 << 0x1F;
    item_give(s, None, 0x62);
    item_give(s, None, ITEM_SLINGSHOT);
    s.equip_item_on_c(2, ITEM_SLINGSHOT);
}

/// The castle's presets' common part (`castle-egg`, `castle-cucco`).
fn castle_preset(s: &mut SaveContext) {
    // EVENTCHKINF_A5 (sEntranceCutsceneTable's flag for ENTR_HYRULE_CASTLE_0); the Malon flags
    // (save.h: INFTABLE_TALKED_TO_MALON_FIRST_TIME 0x84, INFTABLE_MALON_SPAWNED_AT_HYRULE_CASTLE
    // 0x8B, EVENTCHKINF_TALKED_TO_MALON_FIRST_TIME 0x10, EVENTCHKINF_RECEIVED_WEIRD_EGG 0x12).
    deku_tree_dead(s);
    s.set_event_chk_inf(0xA5);
    s.set_inf_table(0x84);
    s.set_inf_table(0x8B);
    s.set_event_chk_inf(0x10);
    s.set_event_chk_inf(0x12);
    item_give(s, None, crate::item::ITEM_WEIRD_EGG);
    s.rupees = 20;
}

impl Default for SaveContext {
    fn default() -> SaveContext {
        SaveContext::new(0, false, 0)
    }
}

impl SaveContext {
    /// The fields play sets, around a file's contents.
    pub(crate) fn blank(entrance_index: u16, adult: bool, day_time: u16) -> SaveContext {
        SaveContext {
            play_seed: PlaySeed::Fixed(1),
            preset_mq: false,
            entrance_index,
            scene_layer: 0,
            adult,
            day_time,
            night_flag: false,
            // SaveContext_Init (z_common_data.c): skyboxTime 0, nextDayTime NEXT_TIME_NONE,
            // dogIsLost true; z_construct.c: sunsSongState SUNSSONG_INACTIVE.
            skybox_time: 0,
            next_day_time: crate::clock::NEXT_TIME_NONE,
            suns_song_state: crate::clock::SUNSSONG_INACTIVE,
            dog_is_lost: true,
            dog_params: 0,
            respawn: [RespawnData::default(); 3],
            respawn_flag: 0,
            entrance_speed: 0.0,
            entrance_sound: 0,
            next_transition_type: TRANS_NEXT_TYPE_DEFAULT,
            trans_fade_duration: 0,
            trans_wipe_speed: 0,
            retain_weather_mode: false,
            show_title_card: true,
            // SaveContext_Init (z_common_data.c); the file select (z_file_choose.c) and the map
            // select (z_select.c) set the same.
            seq_id: crate::audio::NA_BGM_DISABLED as u8,
            nature_ambience_id: crate::audio::NATURE_ID_DISABLED,
            forced_seq_id: crate::audio::NA_BGM_GENERAL_SFX,
            cutscene_index: 0,
            // SaveContext_Init (z_common_data.c).
            next_cutscene_index: 0xFFEF,
            cutscene_trigger: 0,
            cutscene_transition_control: 0,
            chamber_cutscene_num: CHAMBER_CS_FOREST,
            minigame_state: 0,
            minigame_score: 0,
            r_exited_scene_riding_horse: false,
            game_mode: GAMEMODE_NORMAL,
            file_num: 0,
            event_chk_inf: [0; 14],
            item_get_inf: [0; 4],
            inf_table: [0; 30],
            event_inf: [0; 4],
            player_name: [FILENAME_SPACE; 8],
            deaths: 0,
            navi_timer: 0,
            health_capacity: 0,
            health: 0,
            health_accumulator: 0,
            magic_level: 0,
            magic: 0,
            is_magic_acquired: false,
            is_double_magic_acquired: false,
            is_double_defense_acquired: false,
            rupees: 0,
            rupee_accumulator: 0,
            timer_state: TIMER_STATE_OFF,
            timer_seconds: 0,
            sub_timer_state: SUBTIMER_STATE_OFF,
            sub_timer_seconds: 0,
            timer_x: [0; 2],
            timer_y: [0; 2],
            sword_health: 0,
            bgs_flag: false,
            child_equips: ItemEquips::NONE,
            adult_equips: ItemEquips::NONE,
            equips: ItemEquips::NONE,
            inventory: Inventory {
                items: [ITEM_NONE; 24],
                ammo: [0; 16],
                equipment: 0,
                upgrades: 0,
                quest_items: 0,
                dungeon_items: [0; 20],
                dungeon_keys: [0; 19],
                defense_hearts: 0,
                gs_tokens: 0,
            },
            scene_flags: vec![SavedSceneFlags::default(); SCENE_FLAGS_COUNT],
            gs_flags: [0; 6],
            saved_scene_id: 0,
            map_index: 0,
            world_map_area: 0,
            button_status: [0; 5],
            force_rising_button_alphas: 0,
            env_hazard_text_trigger_flags: 0,
            next_hud_visibility_mode: 0,
            hud_visibility_mode: 0,
            hud_visibility_mode_timer: 0,
            prev_hud_visibility_mode: 0,
            magic_state: 0,
            prev_magic_state: 0,
            magic_capacity: 0,
            magic_fill_target: 0,
            magic_target: 0,
            nayrus_love_timer: 0,
            language: LANGUAGE_ENG,
            sound_setting: 0,
            z_target_setting: 0,
            total_days: 0,
            bgs_day_count: 0,
            newf: [0; 6],
            n64dd_flag: 0,
            unk_3b: 0,
            ocarina_game_round_num: 0,
            unk_54: 0,
            unk_58: [0; 0x0E],
            fw: FaroresWindData::default(),
            unk_e8c: [0; 0x10],
            unk_eb4: [0; 0x4],
            high_scores: [0; 7],
            unk_f34: [0; 0x4],
            world_map_area_data: 0,
            unk_f3c: [0; 0x4],
            scarecrow_long_song_set: 0,
            scarecrow_long_song: [0; 0x360],
            unk_12a1: [0; 0x24],
            scarecrow_spawn_song_set: 0,
            scarecrow_spawn_song: [0; 0x80],
            unk_1346: [0; 0x2],
            horse_data: HorseData::default(),
            checksum: 0,
        }
    }

    /// `bzero(&gSaveContext.save.info, sizeof(SaveInfo))`: every `SaveInfo` field zero.
    pub fn clear_info(&mut self) {
        // SaveInfo is playerData, equips, inventory and the rest: everything from deaths to the
        // checksum, but not Save's own words (entranceIndex .. bgsDayCount) nor the runtime part.
        self.newf = [0; 6];
        self.deaths = 0;
        self.player_name = [0; 8];
        self.n64dd_flag = 0;
        self.health_capacity = 0;
        self.health = 0;
        self.magic_level = 0;
        self.magic = 0;
        self.rupees = 0;
        self.sword_health = 0;
        self.navi_timer = 0;
        self.is_magic_acquired = false;
        self.unk_3b = 0;
        self.is_double_magic_acquired = false;
        self.is_double_defense_acquired = false;
        self.bgs_flag = false;
        self.ocarina_game_round_num = 0;
        self.child_equips = ItemEquips { button_items: [0; 4], c_button_slots: [0; 3], equipment: 0 };
        self.adult_equips = self.child_equips;
        self.unk_54 = 0;
        self.unk_58 = [0; 0x0E];
        self.saved_scene_id = 0;
        self.equips = self.child_equips;
        self.inventory = Inventory { items: [0; 24], ammo: [0; 16], equipment: 0, upgrades: 0, quest_items: 0, dungeon_items: [0; 20], dungeon_keys: [0; 19], defense_hearts: 0, gs_tokens: 0 };
        self.scene_flags = vec![SavedSceneFlags::default(); SCENE_FLAGS_COUNT];
        self.fw = FaroresWindData::default();
        self.unk_e8c = [0; 0x10];
        self.gs_flags = [0; 6];
        self.unk_eb4 = [0; 0x4];
        self.high_scores = [0; 7];
        self.event_chk_inf = [0; 14];
        self.item_get_inf = [0; 4];
        self.inf_table = [0; 30];
        self.unk_f34 = [0; 0x4];
        self.world_map_area_data = 0;
        self.unk_f3c = [0; 0x4];
        self.scarecrow_long_song_set = 0;
        self.scarecrow_long_song = [0; 0x360];
        self.unk_12a1 = [0; 0x24];
        self.scarecrow_spawn_song_set = 0;
        self.scarecrow_spawn_song = [0; 0x80];
        self.unk_1346 = [0; 0x2];
        self.horse_data = HorseData::default();
        self.checksum = 0;
    }

    /// `Sram_InitNewSave` (`z_sram.c`): the save's info cleared, then `sNewSavePlayerData`,
    /// `sNewSaveEquips`, `sNewSaveInventory`, `sNewSaveChecksum` (0), Epona in Hyrule Field,
    /// `magicLevel` 0, `infTable[INFTABLE_INDEX_1DX]` 1 and the Water Temple's switch 0x1E.
    /// `entranceIndex`, `linkAge`, `cutsceneIndex`, `dayTime` and `nightFlag` are left as they
    /// were.
    pub fn init_new_save(&mut self) {
        self.clear_info();
        self.total_days = 0;
        self.bgs_day_count = 0;
        // sNewSavePlayerData: no newf, no deaths, the name all FILENAME_SPACE, three hearts, the
        // normal meter (level 0), no rupees, both ages' equips empty, Link's house.
        self.player_name = [FILENAME_SPACE; 8];
        self.health_capacity = 0x30;
        self.health = 0x30;
        self.magic = MAGIC_NORMAL_METER;
        self.child_equips = ItemEquips::NONE;
        self.adult_equips = ItemEquips::NONE;
        self.saved_scene_id = SCENE_LINKS_HOUSE;
        // sNewSaveEquips: nothing on the buttons, the Kokiri tunic and boots worn.
        self.equips = ItemEquips { button_items: [ITEM_NONE; 4], c_button_slots: [SLOT_NONE; 3], equipment: 0x1100 };
        // sNewSaveInventory: no items, the Kokiri tunic and boots owned, no keys (-1).
        self.inventory = Inventory {
            items: [ITEM_NONE; 24],
            ammo: [0; 16],
            equipment: owned_equip_flag(EQUIP_TYPE_TUNIC, EQUIP_INV_TUNIC_KOKIRI) | owned_equip_flag(EQUIP_TYPE_BOOTS, EQUIP_INV_BOOTS_KOKIRI),
            upgrades: 0,
            quest_items: 0,
            dungeon_items: [0; 20],
            dungeon_keys: [-1; 19],
            defense_hearts: 0,
            gs_tokens: 0,
        };
        self.checksum = 0;
        self.horse_data = SRAM_HORSE_DATA;
        self.magic_level = 0;
        self.inf_table[INFTABLE_INDEX_1DX] = 1;
        self.scene_flags[SCENE_WATER_TEMPLE].swch = 0x4000_0000;
    }

    /// `Sram_InitDebugSave` (`z_sram.c`): the save's info cleared, then `sDebugSavePlayerData`
    /// ("ZELDAZ", "LINK", 14 hearts, 150 rupees, `swordHealth` 8, magic acquired, Hyrule
    /// Field), `sDebugSaveEquips` (B the Master Sword, C the bow, bombs and the Fairy Ocarina;
    /// the Master Sword, Hylian Shield, Kokiri tunic and boots worn), `sDebugSaveInventory`
    /// (most items with ammo, every sword but the broken knife, every shield, tunic and boots,
    /// upgrades 0x125249, quest items 0x1E3FFFF, the first ten dungeons' items and 8 keys
    /// everywhere), Epona in Hyrule Field, the story flags; a child (`LINK_AGE_IN_YEARS`, read
    /// from `linkAge` as it stands) gets the Kokiri Sword on B and, with `fileNum` 0xFF (the map
    /// select's), the slingshot on C-Left and the Deku Shield. Then `ENTR_HYRULE_FIELD_0`,
    /// `magicLevel` 0 and the Water Temple's switch.
    pub fn init_debug_save(&mut self) {
        self.clear_info();
        self.total_days = 0;
        self.bgs_day_count = 0;
        self.newf = *b"ZELDAZ";
        // FILENAME_UPPERCASE('L'), 'I', 'N', 'K' (OOT_VERSION >= PAL_1_0), then FILENAME_SPACE.
        self.player_name = [0x15, 0x12, 0x17, 0x14, FILENAME_SPACE, FILENAME_SPACE, FILENAME_SPACE, FILENAME_SPACE];
        self.health_capacity = 0xE0;
        self.health = 0xE0;
        self.magic = MAGIC_NORMAL_METER;
        self.rupees = 150;
        self.sword_health = 8;
        self.is_magic_acquired = true;
        self.child_equips = ItemEquips::NONE;
        self.adult_equips = ItemEquips::NONE;
        self.saved_scene_id = crate::play_scene::SCENE_HYRULE_FIELD;
        self.equips = ItemEquips {
            button_items: [ITEM_SWORD_MASTER, ITEM_BOW, ITEM_BOMB, ITEM_OCARINA_FAIRY],
            c_button_slots: [SLOT_BOW as u8, SLOT_BOMB as u8, SLOT_OCARINA as u8],
            equipment: (EQUIP_VALUE_SWORD_MASTER << 0) | (EQUIP_VALUE_SHIELD_HYLIAN << 4) | (EQUIP_VALUE_TUNIC_KOKIRI << 8) | (EQUIP_VALUE_BOOTS_KOKIRI << 12),
        };
        self.inventory = Inventory {
            items: [
                ITEM_DEKU_STICK,
                ITEM_DEKU_NUT,
                ITEM_BOMB,
                ITEM_BOW,
                ITEM_ARROW_FIRE,
                ITEM_DINS_FIRE,
                ITEM_SLINGSHOT,
                ITEM_OCARINA_FAIRY,
                ITEM_BOMBCHU,
                ITEM_HOOKSHOT,
                ITEM_ARROW_ICE,
                ITEM_FARORES_WIND,
                ITEM_BOOMERANG,
                ITEM_LENS_OF_TRUTH,
                ITEM_MAGIC_BEAN,
                ITEM_HAMMER,
                ITEM_ARROW_LIGHT,
                ITEM_NAYRUS_LOVE,
                ITEM_BOTTLE_EMPTY,
                ITEM_BOTTLE_POTION_RED,
                ITEM_BOTTLE_POTION_GREEN,
                ITEM_BOTTLE_POTION_BLUE,
                ITEM_POCKET_EGG,
                ITEM_WEIRD_EGG,
            ],
            ammo: [50, 50, 10, 30, 1, 1, 30, 1, 50, 1, 1, 1, 1, 1, 1, 1],
            // Every sword but the broken knife, every shield, tunic and boots.
            equipment: 0x7 | (0x7 << 4) | (0x7 << 8) | (0x7 << 12),
            upgrades: 0x125249,
            quest_items: 0x1E3FFFF,
            dungeon_items: [7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            dungeon_keys: [8; 19],
            defense_hearts: 0,
            gs_tokens: 0,
        };
        self.checksum = 0;
        self.horse_data = SRAM_HORSE_DATA;
        // INFTABLE_SARIA_GREETED_LINK, _SARIA_WAS_TOLD_ABOUT_MIDO, INFTABLE_0C, INFTABLE_0E.
        self.inf_table[0] |= 0x5009;
        // EVENTCHKINF_00_UNUSED, _01_UNUSED, _MIDO_DENIED_DEKU_TREE_ACCESS,
        // _SARIA_WAS_TOLD_ABOUT_MIDO, _04, _05, _09, _0C.
        self.event_chk_inf[0] |= 0x123F;
        self.set_event_chk_inf(EVENTCHKINF_ZELDA_FLED_CASTLE);
        self.set_event_chk_inf(EVENTCHKINF_C4);
        if !self.adult {
            self.equips.button_items[0] = ITEM_SWORD_KOKIRI;
            self.inventory_change_equipment(EQUIP_TYPE_SWORD, EQUIP_VALUE_SWORD_KOKIRI);
            if self.file_num == 0xFF {
                self.equips.button_items[1] = ITEM_SLINGSHOT;
                self.equips.c_button_slots[0] = SLOT_SLINGSHOT as u8;
                self.inventory_change_equipment(EQUIP_TYPE_SHIELD, EQUIP_VALUE_SHIELD_DEKU);
            }
        }
        self.entrance_index = ENTR_HYRULE_FIELD_0;
        self.magic_level = 0;
        self.scene_flags[SCENE_WATER_TEMPLE].swch = 0x4000_0000;
    }

    /// A new file entering by `entrance_index`, Link `adult` or not, at `day_time`:
    /// `Sram_InitNewSave` (`z_sram.c`).
    /// - `sNewSavePlayerData`: three hearts, no rupees, the normal magic meter (level 0), both
    ///   ages' equips empty, `savedSceneId` `SCENE_LINKS_HOUSE`;
    /// - `sNewSaveEquips`: nothing on the buttons, equipment 0x1100 (the Kokiri tunic and boots
    ///   worn, no sword, no shield);
    /// - `sNewSaveInventory`: no items or ammo, the Kokiri tunic and boots owned, the dungeon
    ///   keys at -1;
    /// - `infTable[INFTABLE_INDEX_1DX] = 1`, `sceneFlags[5].swch = 0x40000000`.
    ///
    /// The name is "LINK" (the file select's name entry writes its own).
    pub fn new(entrance_index: u16, adult: bool, day_time: u16) -> SaveContext {
        let mut s = SaveContext::blank(entrance_index, adult, day_time);
        s.init_new_save();
        // FILENAME_UPPERCASE('L'), 'I', 'N', 'K': what the name entry would write.
        s.player_name = [0x15, 0x12, 0x17, 0x14, FILENAME_SPACE, FILENAME_SPACE, FILENAME_SPACE, FILENAME_SPACE];
        s
    }

    /// A new file as the file select starts it: file 2 (`fileNum` 1; the first file is the map
    /// select's in this debug ROM, `FS_BTN_SELECT_FILE_1`) made on a fresh SRAM as the name
    /// entry makes it ("LINK", `Sram_InitSave`), then loaded (`FileSelect_LoadGame`): see
    /// [`crate::file_select::new_game`].
    /// - `Sram_InitSave`: `Sram_InitNewSave`, then `ENTR_LINKS_HOUSE_0`, child, 10:00 and
    ///   `cutsceneIndex` 0xFFF1, the opening on Link's house's layer 5; "ZELDAZ";
    /// - `FileSelect_LoadGame`: `Sram_OpenSave` (Link's house from `savedSceneId`), `fileNum` 1,
    ///   `GAMEMODE_NORMAL`, `respawn[RESPAWN_MODE_DOWN]`'s entrance `ENTR_LOAD_OPENING` (-1),
    ///   `respawnFlag` 0, `showTitleCard`, the next transition, cutscene and trigger cleared,
    ///   every button enabled, the interface's alpha types, `magic` and `magicLevel` 0 (the meter
    ///   grows back), `naviTimer` 0, and the sword's equip with nothing on B.
    pub fn file_select_new() -> SaveContext {
        let mut sram = crate::sram::Sram::default();
        crate::file_select::new_game(&mut sram, 2, None).expect("a fresh SRAM's file 2 is empty")
    }

    /// The map select's file (`MapSelect_LoadGame` with `fileNum` 0xFF): `Sram_InitDebugSave`
    /// ([`Self::init_debug_save`]) with Link `adult` or not, the map select's entrance, then its
    /// magic reset and enabled buttons.
    pub fn debug(entrance_index: u16, adult: bool, day_time: u16) -> SaveContext {
        let mut s = SaveContext::blank(entrance_index, adult, day_time);
        s.file_num = 0xFF;
        s.init_debug_save();
        // MapSelect_LoadGame: the entrance picked; the fill target the saved magic, then
        // magicCapacity, magicLevel and magic 0 (to grow back), every button enabled, the
        // interface's alpha types cleared.
        s.entrance_index = entrance_index;
        s.magic_fill_target = s.magic as i16;
        s.magic_capacity = 0;
        s.magic_level = 0;
        s.magic = 0;
        s.button_status = [crate::interface::BTN_ENABLED; 5];
        s
    }

    /// `CUR_CAPACITY(UPG_WALLET)`.
    pub fn wallet_capacity(&self) -> i16 {
        self.cur_capacity(UPG_WALLET) as i16
    }

    /// `CUR_UPG_VALUE(upg)`.
    pub fn cur_upg_value(&self, upg: usize) -> u32 {
        (self.inventory.upgrades & UPGRADE_MASKS[upg]) >> UPGRADE_SHIFTS[upg]
    }

    /// `CUR_CAPACITY(upg)`.
    pub fn cur_capacity(&self, upg: usize) -> u16 {
        capacity(upg, self.cur_upg_value(upg))
    }

    /// `Inventory_ChangeUpgrade`.
    pub fn inventory_change_upgrade(&mut self, upg: usize, value: u32) {
        self.inventory.upgrades &= !UPGRADE_MASKS[upg];
        self.inventory.upgrades |= value << UPGRADE_SHIFTS[upg];
    }

    /// `CUR_EQUIP_VALUE(equip)`.
    pub fn cur_equip_value(&self, equip: usize) -> u16 {
        (self.equips.equipment & EQUIP_MASKS[equip]) >> EQUIP_SHIFTS[equip]
    }

    /// `ALL_EQUIP_VALUE(equip)`: the owned pieces' bits.
    pub fn all_equip_value(&self, equip: usize) -> u16 {
        (self.inventory.equipment & EQUIP_MASKS[equip]) >> EQUIP_SHIFTS[equip]
    }

    /// `CHECK_OWNED_EQUIP(equip, value)`.
    pub fn check_owned_equip(&self, equip: usize, value: u16) -> bool {
        owned_equip_flag(equip, value) & self.inventory.equipment != 0
    }

    /// `Inventory_ChangeEquipment`.
    pub fn inventory_change_equipment(&mut self, equip: usize, value: u16) {
        self.equips.equipment &= EQUIP_NEG_MASKS[equip];
        self.equips.equipment |= value << EQUIP_SHIFTS[equip];
    }

    /// What the pause menu's equipment page does when A equips an owned piece
    /// (`KaleidoScope_DrawEquipment`, `z_kaleido_equipment.c`): `Inventory_ChangeEquipment`,
    /// and for a sword `infTable[INFTABLE_INDEX_1DX] = 0` and the sword on B
    /// (`gEquipAgeReqs`' age check, Biggoron's Sword and the broken knife's cases aside).
    /// The page itself is `kaleido/equipment.rs`; this is its effect, for the presets and the
    /// tests. `Player_SetEquipmentData` runs when the menu closes (Player reads the save).
    pub fn equip_from_pause_menu(&mut self, equip: usize, value: u16) {
        self.inventory_change_equipment(equip, value);
        if equip == EQUIP_TYPE_SWORD {
            self.inf_table[INFTABLE_INDEX_1DX] = 0;
            // pauseCtx->cursorItem[PAUSE_EQUIP]: ITEM_SWORD_KOKIRI + value - 1.
            self.equips.button_items[0] = ITEM_SWORD_KOKIRI + value as u8 - 1;
        }
    }

    /// `Inventory_SwapAgeEquipment` (`z_parameter.c:1210-1317`), which `Play_Destroy` runs while
    /// the old age is still current when `linkAgeOnLoad` differs from it.
    ///
    /// A child keeps his buttons and equipment as `childEquips` (B as the Kokiri Sword, whatever
    /// it holds) and takes the adult's back; the first time (`adultEquips`' B is `ITEM_NONE`)
    /// that's the Master Sword on B, Deku Nuts on C-Left if owned, bombs on C-Down (owned or
    /// not), the ocarina's slot on C-Right, and the Master Sword, Hylian Shield, Kokiri Tunic and
    /// Kokiri Boots worn. An adult keeps his as `adultEquips` and takes the child's back (if
    /// `childEquips` has a B: never `ITEM_NONE` once a child has been swapped), the Kokiri Sword
    /// worn. A bottle or a trade item on a button is re-read from its slot (it may have changed
    /// meanwhile). Last, a worn shield no longer owned (burnt, eaten) is taken off.
    pub fn inventory_swap_age_equipment(&mut self) {
        use crate::item::*;
        // A bottle's or a trade item's button shows its slot's current content.
        // @bug (game): for B (i = 0) the check reads cButtonSlots[-1], which is buttonItems[3]
        // (the struct's previous byte); B never holds those items in play.
        fn reread(e: &mut ItemEquips, items: &[u8; 24], i: usize) {
            let it = e.button_items[i];
            if (ITEM_BOTTLE_EMPTY..=ITEM_BOTTLE_POE).contains(&it) || (ITEM_WEIRD_EGG..=ITEM_CLAIM_CHECK).contains(&it) {
                let slot = if i == 0 { e.button_items[3] } else { e.c_button_slots[i - 1] };
                e.button_items[i] = items.get(slot as usize).copied().unwrap_or(ITEM_NONE);
            }
        }
        if !self.adult {
            // LINK_AGE_IN_YEARS == YEARS_CHILD.
            for i in 0..4 {
                self.child_equips.button_items[i] = if i != 0 { self.equips.button_items[i] } else { ITEM_SWORD_KOKIRI };
                if i != 0 {
                    self.child_equips.c_button_slots[i - 1] = self.equips.c_button_slots[i - 1];
                }
            }
            self.child_equips.equipment = self.equips.equipment;
            if self.adult_equips.button_items[0] == ITEM_NONE {
                self.equips.button_items[0] = ITEM_SWORD_MASTER;
                if self.inventory.items[SLOT_DEKU_NUT] != ITEM_NONE {
                    self.equips.button_items[1] = ITEM_DEKU_NUT;
                    self.equips.c_button_slots[0] = SLOT_DEKU_NUT as u8;
                } else {
                    // buttonItems[1] = cButtonSlots[0] = ITEM_NONE (0xFF, SLOT_NONE's value).
                    self.equips.button_items[1] = ITEM_NONE;
                    self.equips.c_button_slots[0] = ITEM_NONE;
                }
                self.equips.button_items[2] = ITEM_BOMB;
                self.equips.button_items[3] = self.inventory.items[SLOT_OCARINA];
                self.equips.c_button_slots[1] = SLOT_BOMB as u8;
                self.equips.c_button_slots[2] = SLOT_OCARINA as u8;
                self.equips.equipment = (EQUIP_VALUE_SWORD_MASTER << (EQUIP_TYPE_SWORD * 4))
                    | (EQUIP_VALUE_SHIELD_HYLIAN << (EQUIP_TYPE_SHIELD * 4))
                    | (EQUIP_VALUE_TUNIC_KOKIRI << (EQUIP_TYPE_TUNIC * 4))
                    | (EQUIP_VALUE_BOOTS_KOKIRI << (EQUIP_TYPE_BOOTS * 4));
            } else {
                for i in 0..4 {
                    self.equips.button_items[i] = self.adult_equips.button_items[i];
                    if i != 0 {
                        self.equips.c_button_slots[i - 1] = self.adult_equips.c_button_slots[i - 1];
                    }
                    reread(&mut self.equips, &self.inventory.items, i);
                }
                self.equips.equipment = self.adult_equips.equipment;
            }
        } else {
            for i in 0..4 {
                self.adult_equips.button_items[i] = self.equips.button_items[i];
                if i != 0 {
                    self.adult_equips.c_button_slots[i - 1] = self.equips.c_button_slots[i - 1];
                }
            }
            self.adult_equips.equipment = self.equips.equipment;
            if self.child_equips.button_items[0] != ITEM_NONE {
                for i in 0..4 {
                    self.equips.button_items[i] = self.child_equips.button_items[i];
                    if i != 0 {
                        self.equips.c_button_slots[i - 1] = self.child_equips.c_button_slots[i - 1];
                    }
                    reread(&mut self.equips, &self.inventory.items, i);
                }
                self.equips.equipment = self.child_equips.equipment;
                self.equips.equipment &= !(0xF << (EQUIP_TYPE_SWORD * 4));
                self.equips.equipment |= EQUIP_VALUE_SWORD_KOKIRI << (EQUIP_TYPE_SWORD * 4);
            }
        }
        // CHECK_OWNED_EQUIP_ALT(EQUIP_TYPE_SHIELD, value - 1).
        let shield = self.cur_equip_value(EQUIP_TYPE_SHIELD);
        if shield != 0 && !self.check_owned_equip(EQUIP_TYPE_SHIELD, shield - 1) {
            self.equips.equipment &= EQUIP_NEG_MASKS[EQUIP_TYPE_SHIELD];
        }
    }

    /// What the pause menu's item screen does when C-Left equips `item` from its slot: see
    /// [`Self::equip_item_on_c`].
    pub fn equip_item_on_c_left(&mut self, item: u8) {
        self.equip_item_on_c(0, item);
    }

    /// What the pause menu's item page does when C button `target` (0 C-Left, 1 C-Down, 2
    /// C-Right) equips `item` from its slot, for the presets: the equip's end
    /// (`crate::kaleido::item::item_equip_write`, `KaleidoScope_UpdateItemEquip`) without the
    /// icon's flight.
    pub fn equip_item_on_c(&mut self, target: usize, item: u8) {
        crate::kaleido::item::item_equip_write(self, target, item as u16, slot(item) as u16);
    }

    /// `INV_CONTENT(item)`.
    pub fn inv_content(&self, item: u8) -> u8 {
        self.inventory.items.get(slot(item)).copied().unwrap_or(ITEM_NONE)
    }

    pub fn set_inv_content(&mut self, item: u8, v: u8) {
        if let Some(s) = self.inventory.items.get_mut(slot(item)) {
            *s = v;
        }
    }

    /// `AMMO(item)`.
    pub fn ammo(&self, item: u8) -> i8 {
        self.inventory.ammo.get(slot(item)).copied().unwrap_or(0)
    }

    /// `B_BTN_ITEM`: B's item, `ITEM_NONE` while B is disabled (`buttonStatus[0]` holds
    /// `ITEM_NONE` then), the broken knife as Biggoron's Sword.
    pub fn b_btn_item(&self) -> u8 {
        if self.button_status[0] == ITEM_NONE {
            ITEM_NONE
        } else if self.equips.button_items[0] == ITEM_GIANTS_KNIFE {
            ITEM_SWORD_BIGGORON
        } else {
            self.equips.button_items[0]
        }
    }

    /// `C_BTN_ITEM(button)` (0 C-left, 1 C-down, 2 C-right).
    pub fn c_btn_item(&self, button: usize) -> u8 {
        if self.button_status[button + 1] != crate::interface::BTN_DISABLED { self.equips.button_items[button + 1] } else { ITEM_NONE }
    }

    /// `GET_EVENTCHKINF` (`Flags_GetEventChkInf`).
    pub fn get_event_chk_inf(&self, flag: u16) -> bool {
        self.event_chk_inf[(flag >> 4) as usize] & (1 << (flag & 0xF)) != 0
    }

    /// `SET_EVENTCHKINF` (`Flags_SetEventChkInf`).
    pub fn set_event_chk_inf(&mut self, flag: u16) {
        self.event_chk_inf[(flag >> 4) as usize] |= 1 << (flag & 0xF);
    }

    /// `CLEAR_EVENTCHKINF`.
    pub fn clear_event_chk_inf(&mut self, flag: u16) {
        self.event_chk_inf[(flag >> 4) as usize] &= !(1 << (flag & 0xF));
    }

    /// `GET_ITEMGETINF`, `SET_ITEMGETINF`.
    pub fn get_item_get_inf(&self, flag: u16) -> bool {
        self.item_get_inf[(flag >> 4) as usize] & (1 << (flag & 0xF)) != 0
    }
    pub fn set_item_get_inf(&mut self, flag: u16) {
        self.item_get_inf[(flag >> 4) as usize] |= 1 << (flag & 0xF);
    }

    /// Applies the debug save preset `name` (see `SAVE_PRESETS`); `mq:` before it, with the
    /// dungeons' flags as Master Quest's layouts use them (for the tests' fixture).
    pub fn apply_preset(&mut self, name: &str) -> Result<(), String> {
        // `mq:cavern-loop`: the same moment in Master Quest's layout. The few that only it has are
        // listed under their full name.
        let (mq, plain) = name.strip_prefix("mq:").map_or((false, name), |n| (true, n));
        self.preset_mq = mq;
        let p = SAVE_PRESETS.iter().find(|p| p.name == name || p.name == plain).ok_or_else(|| {
            let names: Vec<_> = SAVE_PRESETS.iter().map(|p| p.name).collect();
            format!("no save preset {name} (there are: {})", names.join(", "))
        })?;
        (p.apply)(self);
        self.preset_mq = false;
        Ok(())
    }

    /// `GET_EVENTINF`, `SET_EVENTINF`, `CLEAR_EVENTINF`.
    pub fn get_event_inf(&self, flag: u16) -> bool {
        self.event_inf[(flag >> 4) as usize] & (1 << (flag & 0xF)) != 0
    }
    pub fn set_event_inf(&mut self, flag: u16) {
        self.event_inf[(flag >> 4) as usize] |= 1 << (flag & 0xF);
    }
    pub fn clear_event_inf(&mut self, flag: u16) {
        self.event_inf[(flag >> 4) as usize] &= !(1 << (flag & 0xF));
    }

    /// `GET_INFTABLE`, `SET_INFTABLE`.
    pub fn get_inf_table(&self, flag: u16) -> bool {
        self.inf_table[(flag >> 4) as usize] & (1 << (flag & 0xF)) != 0
    }
    pub fn set_inf_table(&mut self, flag: u16) {
        self.inf_table[(flag >> 4) as usize] |= 1 << (flag & 0xF);
    }
    /// `CLEAR_INFTABLE`.
    pub fn clear_inf_table(&mut self, flag: u16) {
        self.inf_table[(flag >> 4) as usize] &= !(1 << (flag & 0xF));
    }

    /// `CHECK_QUEST_ITEM` (`gBitFlags[item] & questItems`).
    pub fn check_quest_item(&self, item: u32) -> bool {
        self.inventory.quest_items & (1 << item) != 0
    }

    /// `sceneFlags[scene]` (a zeroed entry past the table).
    pub fn scene_flags(&self, scene: u16) -> SavedSceneFlags {
        self.scene_flags.get(scene as usize).copied().unwrap_or_default()
    }

    /// `IS_DAY`.
    pub fn is_day(&self) -> bool {
        !self.night_flag
    }

    /// `GET_GS_FLAGS(index)` (`save.h`): `gsFlags[index >> 2]`'s byte `index & 3`
    /// (`gGsFlagsMasks`, `gGsFlagsShifts`).
    pub fn get_gs_flags(&self, index: i32) -> u32 {
        (self.gs_flags[(index >> 2) as usize] as u32 & GS_FLAGS_MASKS[(index & 3) as usize]) >> GS_FLAGS_SHIFTS[(index & 3) as usize]
    }

    /// `SET_GS_FLAGS(index, value)` (`save.h`): `value` or'ed into that byte.
    pub fn set_gs_flags(&mut self, index: i32, value: i32) {
        self.gs_flags[(index >> 2) as usize] |= value << GS_FLAGS_SHIFTS[(index & 3) as usize];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_file_has_nothing_to_fight_with() {
        let s = SaveContext::new(0, false, 0);
        // sNewSaveEquips: equipment 0x1100, nothing on B.
        assert_eq!((s.equips.equipment, s.equips.button_items[0], s.b_btn_item()), (0x1100, ITEM_NONE, ITEM_NONE));
        assert_eq!((s.cur_equip_value(EQUIP_TYPE_SWORD), s.cur_equip_value(EQUIP_TYPE_SHIELD)), (0, 0));
        assert_eq!((s.cur_equip_value(EQUIP_TYPE_TUNIC), s.cur_equip_value(EQUIP_TYPE_BOOTS)), (1, 1));
        // sNewSaveInventory: the Kokiri tunic and boots owned (bits 8 and 12).
        assert_eq!(s.inventory.equipment, 0x1100);
        assert_eq!((s.health, s.rupees, s.inf_table[INFTABLE_INDEX_1DX]), (0x30, 0, 1));
    }

    #[test]
    fn the_file_selects_new_file_starts_the_opening() {
        let s = SaveContext::file_select_new();
        // Sram_InitSave (file 2): ENTR_LINKS_HOUSE_0, child, CLOCK_TIME(10, 0), 0xFFF1.
        assert_eq!((s.entrance_index, s.adult, s.day_time, s.cutscene_index), (ENTR_LINKS_HOUSE_0, false, 0x6AAB, 0xFFF1));
        // Sram_InitNewSave's file, then FileSelect_LoadGame's resets.
        let n = SaveContext::new(ENTR_LINKS_HOUSE_0, false, 0x6AAB);
        assert_eq!((s.equips, s.inventory.clone(), s.health), (n.equips, n.inventory.clone(), n.health));
        assert_eq!((s.file_num, s.game_mode, s.respawn[RESPAWN_MODE_DOWN].entrance_index, s.respawn_flag), (1, GAMEMODE_NORMAL, ENTR_LOAD_OPENING, 0));
        assert_eq!((s.next_cutscene_index, s.cutscene_trigger, s.navi_timer, s.magic, s.prev_hud_visibility_mode), (0xFFEF, 0, 0, 0, 0x32));
        assert_eq!(s.button_status, [crate::interface::BTN_ENABLED; 5]);
    }

    #[test]
    fn the_map_selects_child_has_the_kokiri_sword_and_the_deku_shield() {
        let s = SaveContext::debug(0, false, 0);
        assert_eq!(s.b_btn_item(), ITEM_SWORD_KOKIRI);
        assert_eq!((s.cur_equip_value(EQUIP_TYPE_SWORD), s.cur_equip_value(EQUIP_TYPE_SHIELD)), (EQUIP_VALUE_SWORD_KOKIRI, EQUIP_VALUE_SHIELD_DEKU));
        assert_eq!((s.equips.button_items[1], s.c_btn_item(0)), (ITEM_SLINGSHOT, ITEM_SLINGSHOT));
        let a = SaveContext::debug(0, true, 0);
        assert_eq!((a.b_btn_item(), a.cur_equip_value(EQUIP_TYPE_SHIELD)), (ITEM_SWORD_MASTER, EQUIP_VALUE_SHIELD_HYLIAN));
        // eventChkInf[0] |= 0x123F: EVENTCHKINF_05 and EVENTCHKINF_0C among them.
        assert!(s.get_event_chk_inf(EVENTCHKINF_05) && s.get_event_chk_inf(EVENTCHKINF_0C));
    }

    #[test]
    fn the_deku_tree_presets_own_and_wear_the_sword_and_shield() {
        let mut s = SaveContext::new(0, false, 0);
        s.apply_preset("deku-tree-open").unwrap();
        assert_eq!(s.inventory.equipment & 0xFF, 0x11);
        assert_eq!(s.equips.equipment, 0x1111);
        assert_eq!((s.equips.button_items[0], s.inf_table[INFTABLE_INDEX_1DX]), (ITEM_SWORD_KOKIRI, 0));
    }
}
