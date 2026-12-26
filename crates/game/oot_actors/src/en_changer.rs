//! `En_Changer` (`ovl_En_Changer/z_en_changer.c`): the Treasure Box Shop's chests, one of these in
//! each of its six rooms past the counter's.
//!
//! - **Rooms 1 to 5**: two chests facing each other (`sLeftChestPos`, `sRightChestPos`), the next
//!   door's key in one and a rupee in the other (green, green, blue, blue, red), swapped half the
//!   time. The Lens of Truth shows what's in them (`Item_Etcetera`'s chest game types). As Link opens
//!   one, the other's flag is set (it opens empty), and 80 frames later what was in it floats up
//!   (`En_Ex_Item`); the key lost that way sets switch 0x32 for the man (`En_Takara_Man`).
//! - **Room 6**: the big chest at the end, the piece of heart, or 50 rupees once it's been taken
//!   (`ITEMGETINF_1B`, set as it's opened).
//! - **A room come back to** with its chests opened (the first's flag, `sTreasureFlags`): both open,
//!   nothing more.
//!
//! The debug cube (`BREG(0)`) is left out. The whole overlay is ported.
//!
//! **@bug (game)**: in a room past 5 whose big chest had no room to spawn, the C reads past its
//! tables. Here it's gone.
//!
//! Params: `params` whole unused (0 in the shop); the room's number is what it goes by.
//! Flags: reads and sets the chest flags of its room's chests (2 (room - 1) and the one after; 10 in
//! room 6); reads and sets ITEMGETINF_1B (the piece of heart taken); sets switch 0x32 (the key lost).

use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::item::GI_RUPEE_GREEN_LOSE;
use oot_game::item_get_inf;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};

use crate::en_box::{ACTOR_EN_BOX, EnBox};
use crate::en_ex_item::{ACTOR_EN_EX_ITEM, EXITEM_GREEN_RUPEE_CHEST, EXITEM_SMALL_KEY_CHEST};
use crate::item_etcetera::{
    ACTOR_ITEM_ETCETERA, ITEM_ETC_HEART_PIECE_CHEST_GAME, ITEM_ETC_KEY_SMALL_CHEST_GAME, ITEM_ETC_RUPEE_BLUE_CHEST_GAME, ITEM_ETC_RUPEE_GREEN_CHEST_GAME, ITEM_ETC_RUPEE_PURPLE_CHEST_GAME, ITEM_ETC_RUPEE_RED_CHEST_GAME,
};

/// `ACTOR_EN_CHANGER` (`actor_table.h`: 0x0155).
pub const ACTOR_EN_CHANGER: i16 = 0x0155;

/// `En_Changer_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_CHANGER, name: "En_Changer", category: ACTORCAT_PROP, flags: 0, object: "gameplay_keep", schema: &SCHEMA };

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing (it goes by the room's number)");

/// `ITEMGETINF_1B` (`save.h`): the shop's piece of heart taken.
pub const ITEMGETINF_1B: u16 = 0x1B;
/// The switch flag set when the key was in the other chest (`Flags_SetSwitch(play, 0x32)`).
pub const LOST_SWITCH_FLAG: i32 = 0x32;

/// En_Changer's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(Flag::Chest("0x0")).reads().sets().note("0x0 to 0xA by the room (sTreasureFlags): 2 (room - 1) and the next, 0xA in room 6; opened already, both chests start open"),
        FlagUse::new(item_get_inf!(ITEMGETINF_1B)).reads().sets().note("the last chest's piece of heart taken: a purple rupee from then on"),
        FlagUse::new(Flag::Switch("0x32")).sets().note("the wrong chest opened (En_Takara_Man's 0x84)"),
    ],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `GI_DOOR_KEY`, `GI_RUPEE_BLUE_LOSE`, `GI_RUPEE_RED_LOSE` (`item.h`): the chest game's.
pub const GI_DOOR_KEY: i16 = 0x71;
const GI_RUPEE_BLUE_LOSE: i16 = 0x73;
const GI_RUPEE_RED_LOSE: i16 = 0x74;

/// `sLeftChestPos`, `sRightChestPos`, by room.
pub const S_LEFT_CHEST_POS: [Vec3; 6] =
    [Vec3::ZERO, Vec3::new(-100.0, 20.0, -245.0), Vec3::new(-100.0, 20.0, -685.0), Vec3::new(-100.0, 20.0, -1125.0), Vec3::new(-100.0, 20.0, -1565.0), Vec3::new(-100.0, 20.0, -2005.0)];
pub const S_RIGHT_CHEST_POS: [Vec3; 6] =
    [Vec3::ZERO, Vec3::new(140.0, 20.0, -245.0), Vec3::new(140.0, 20.0, -685.0), Vec3::new(140.0, 20.0, -1125.0), Vec3::new(140.0, 20.0, -1565.0), Vec3::new(140.0, 20.0, -2005.0)];
/// The last room's chest.
pub const FINAL_CHEST_POS: Vec3 = Vec3::new(20.0, 20.0, -2500.0);
/// `sLoserGetItemIds`, `sItemEtcTypes`, by room.
const S_LOSER_GET_ITEM_IDS: [i16; 6] = [0, GI_RUPEE_GREEN_LOSE, GI_RUPEE_GREEN_LOSE, GI_RUPEE_BLUE_LOSE, GI_RUPEE_BLUE_LOSE, GI_RUPEE_RED_LOSE];
const S_ITEM_ETC_TYPES: [i16; 6] =
    [0, ITEM_ETC_RUPEE_GREEN_CHEST_GAME, ITEM_ETC_RUPEE_GREEN_CHEST_GAME, ITEM_ETC_RUPEE_BLUE_CHEST_GAME, ITEM_ETC_RUPEE_BLUE_CHEST_GAME, ITEM_ETC_RUPEE_RED_CHEST_GAME];
/// `sTreasureFlags`, by the minigame's room (from 0).
const S_TREASURE_FLAGS: [i16; 6] = [0x0, 0x2, 0x4, 0x6, 0x8, 0xA];

/// `ChangerChestSide`.
pub const CHEST_LEFT: i16 = 0;
pub const CHEST_RIGHT: i16 = 1;

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// None set (gone in its init).
    None,
    Wait,
    OpenChests,
    SetHeartPieceFlag,
}

pub struct EnChanger {
    pub actor: Actor,
    pub action: Action,
    pub left_chest: Option<ActorHandle>,
    pub right_chest: Option<ActorHandle>,
    pub final_chest: Option<ActorHandle>,
    /// `leftChestNum`, `rightChestNum`: their chest flags.
    pub left_chest_num: i16,
    pub right_chest_num: i16,
    pub left_chest_get_item_id: i16,
    pub right_chest_get_item_id: i16,
    /// `selectedChest` (`ChangerChestSide`).
    pub selected_chest: i16,
    pub timer: i16,
    pub room_chests_opened: bool,
}

/// `chest->unk_1F4 != 0`: Link's opening it.
fn opening(play: &PlayState, chest: Option<ActorHandle>) -> bool {
    chest.and_then(|h| play.actors.downcast::<EnBox>(h)).is_some_and(|b| b.unk_1f4 != 0)
}

impl EnChanger {
    /// `EnChanger_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = EnChanger {
            actor,
            action: Action::None,
            left_chest: None,
            right_chest: None,
            final_chest: None,
            left_chest_num: 0,
            right_chest_num: 0,
            left_chest_get_item_id: 0,
            right_chest_get_item_id: 0,
            selected_chest: CHEST_LEFT,
            timer: 0,
            room_chests_opened: false,
        };
        this.init_chests(play);
        Box::new(this)
    }

    /// `EnChanger_Init`'s body.
    fn init_chests(&mut self, play: &mut PlayState) {
        let room = play.room_ctx.cur.num.max(0) as usize;
        let mut minigame_room_num = (room as i16 - 1).max(0);
        if S_TREASURE_FLAGS.get(minigame_room_num as usize).is_some_and(|&f| play.flags.get_treasure(f as i32)) {
            self.room_chests_opened = true;
        }
        minigame_room_num *= 2;

        // The piece of heart's chest (a purple rupee's once it's won).
        if room >= 6 {
            let won = play.save.get_item_get_inf(ITEMGETINF_1B);
            let reward_chest_params = S_TREASURE_FLAGS[5] | if won { 0x4EA0 } else { 0x4EC0 };
            self.final_chest = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_BOX, FINAL_CHEST_POS, [0, 0x7FFF, 0], reward_chest_params).ok();
            if self.final_chest.is_some() {
                if self.room_chests_opened {
                    play.flags.set_treasure((reward_chest_params & 0x1F) as i32);
                    self.actor.kill();
                } else {
                    let reward_params = if won { ITEM_ETC_RUPEE_PURPLE_CHEST_GAME } else { ITEM_ETC_HEART_PIECE_CHEST_GAME } & 0xFF;
                    let _ = play.actor_spawn(ACTOR_ITEM_ETCETERA, FINAL_CHEST_POS, [0; 3], ((S_TREASURE_FLAGS[5] & 0x1F) << 8) + reward_params);
                    self.action = Action::SetHeartPieceFlag;
                }
                return;
            }
            // @bug (game): no return: the tables read past their ends.
            log::warn!("En_Changer: no room for the last chest (the C reads past its tables)");
            self.actor.kill();
            return;
        }

        // A rupee in the left one, the key in the right one, or the other way round.
        let (loser, loser_etc) = (S_LOSER_GET_ITEM_IDS[room], S_ITEM_ETC_TYPES[room]);
        let loser_params = (loser << 5) | 0x4000 | minigame_room_num;
        let key_params = minigame_room_num | 0x4E21;
        let (left_chest_params, right_chest_params, left_chest_item, right_chest_item);
        if play.rand.zero_float(1.99) < 1.0 {
            (left_chest_params, right_chest_params) = (key_params, loser_params);
            (left_chest_item, right_chest_item) = (ITEM_ETC_KEY_SMALL_CHEST_GAME, loser_etc);
            self.left_chest_num = minigame_room_num | 1;
            self.right_chest_num = minigame_room_num;
            self.left_chest_get_item_id = GI_DOOR_KEY;
            self.right_chest_get_item_id = loser;
        } else {
            (left_chest_params, right_chest_params) = (loser_params, key_params);
            (left_chest_item, right_chest_item) = (loser_etc, ITEM_ETC_KEY_SMALL_CHEST_GAME);
            self.left_chest_num = minigame_room_num;
            self.right_chest_num = minigame_room_num | 1;
            self.left_chest_get_item_id = loser;
            self.right_chest_get_item_id = GI_DOOR_KEY;
        }

        let left_pos = S_LEFT_CHEST_POS[room];
        self.left_chest = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_BOX, left_pos, [0, -0x3FFF, 0], left_chest_params).ok();
        if self.left_chest.is_some() {
            if self.room_chests_opened {
                play.flags.set_treasure((self.left_chest_num & 0x1F) as i32);
            } else {
                let _ = play.actor_spawn(ACTOR_ITEM_ETCETERA, left_pos, [0; 3], ((self.left_chest_num & 0x1F) << 8) + (left_chest_item & 0xFF));
            }
        }

        let right_pos = S_RIGHT_CHEST_POS[room];
        self.right_chest = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_BOX, right_pos, [0, 0x3FFF, 0], right_chest_params).ok();
        if self.right_chest.is_some() {
            if self.room_chests_opened {
                play.flags.set_treasure((self.right_chest_num & 0x1F) as i32);
                self.actor.kill();
                return;
            }
            let _ = play.actor_spawn(ACTOR_ITEM_ETCETERA, right_pos, [0; 3], ((self.right_chest_num & 0x1F) << 8) + (right_chest_item & 0xFF));
        }

        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::Wait;
    }

    /// `EnChanger_Wait`: one opened, the other's flag set.
    fn wait(&mut self, play: &mut PlayState) {
        if opening(play, self.left_chest) {
            self.timer = 80;
            play.flags.set_treasure((self.right_chest_num & 0x1F) as i32);
            self.action = Action::OpenChests;
        } else if opening(play, self.right_chest) {
            self.selected_chest = CHEST_RIGHT;
            self.timer = 80;
            play.flags.set_treasure((self.left_chest_num & 0x1F) as i32);
            self.action = Action::OpenChests;
        }
    }

    /// `EnChanger_OpenChests`: what the other chest had in it.
    fn open_chests(&mut self, play: &mut PlayState) {
        if self.timer != 0 {
            return;
        }
        let (other, get_item_id) = if self.selected_chest == CHEST_LEFT { (self.right_chest, self.right_chest_get_item_id) } else { (self.left_chest, self.left_chest_get_item_id) };
        if let Some(pos) = other.and_then(|h| play.actors.actor(h)).map(|a| a.world_pos) {
            if get_item_id == GI_DOOR_KEY {
                let _ = play.actor_spawn(ACTOR_EN_EX_ITEM, pos, [0; 3], EXITEM_SMALL_KEY_CHEST);
                play.flags.set_switch(LOST_SWITCH_FLAG);
            } else {
                let _ = play.actor_spawn(ACTOR_EN_EX_ITEM, pos, [0; 3], (get_item_id - GI_RUPEE_GREEN_LOSE) + EXITEM_GREEN_RUPEE_CHEST);
            }
        }
        self.actor.kill();
    }

    /// `EnChanger_SetHeartPieceFlag`: the last chest opened.
    fn set_heart_piece_flag(&mut self, play: &mut PlayState) {
        if opening(play, self.final_chest) {
            if !play.save.get_item_get_inf(ITEMGETINF_1B) {
                play.save.set_item_get_inf(ITEMGETINF_1B);
            }
            self.actor.kill();
        }
    }
}

impl ActorImpl for EnChanger {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnChanger_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::None => {}
            Action::Wait => self.wait(play),
            Action::OpenChests => self.open_chests(play),
            Action::SetHeartPieceFlag => self.set_heart_piece_flag(play),
        }
        if self.timer != 0 {
            self.timer -= 1;
        }
    }

    fn render_state(&self) -> RenderState {
        RenderState::of(&self.actor)
    }
    /// No draw (NULL in the profile).
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, _out: &mut DrawOut) {}
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
