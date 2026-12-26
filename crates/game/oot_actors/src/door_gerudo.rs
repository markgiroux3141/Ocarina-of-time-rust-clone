//! `Door_Gerudo` (`ovl_Door_Gerudo/z_door_gerudo.c`): a cell's barred door in the Thieves' Hideout:
//! `object_door_gerudo`'s `gGerudoCellDoorCol`, `gGerudoCellDoorDL`, with a small key's lock.
//!
//! It opens by the action button to a small key once the cell's guard has dropped hers (its collectible
//! flag); without one, Navi's 0x203, and without the flag, her 0x225. The lock falls off over 10 frames
//! and it slides up 200.
//!
//! The whole overlay is ported. @bug (game): with its flag set at init it's put 200 up with its lock
//! gone, but its action is still the shut one, so a door that's out of the way can still ask for a key.
//!
//! Params: `switchFlag` bits 0 to 5; `collectibleFlag` bits 8 to 12.
//! Flags: reads and sets switch flag `switchFlag`; reads collectible flag `collectibleFlag`.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile, DOORLOCK_NORMAL, actor_draw_door_lock, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_EV_CHAIN_KEY_UNLOCK, NA_SE_EV_SLIDE_DOOR_OPEN};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::sys_matrix::MtxF;

use crate::bg_mori::{actor_base, set_bg_actor};
use crate::player::{PLAYER_DOORTYPE_SLIDING, Player};

/// `ACTOR_DOOR_GERUDO` (`actor_table.h`: 0x0172).
pub const ACTOR_DOOR_GERUDO: i16 = 0x0172;
/// `OBJECT_DOOR_GERUDO` (0x014B).
pub const OBJECT: &str = "object_door_gerudo";

/// `Door_Gerudo_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_DOOR_GERUDO, name: "Door_Gerudo", category: ACTORCAT_ITEMACTION, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set as it's unlocked; set at init, it's open");
pub const COLLECTIBLE_FLAG: Field = Field::params("collectibleFlag", 8, 5, Kind::CollectibleFlag, "the cell's own key's: unset, the door won't take another");

/// Navi's, at once (a negative `naviTextId`): no key; not this cell's.
const TEXT_NO_KEY: u16 = 0x0203;
const TEXT_NOT_YET: u16 = 0x0225;

/// Door_Gerudo's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, COLLECTIBLE_FLAG],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().sets().note("set as it's unlocked; set at init, it's open"),
        FlagUse::new(Flag::Collectible("collectibleFlag")).reads().note("the key its guard drops: unset, it can't be opened"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(TEXT_NO_KEY).cond("no small key").note("Navi: the door's locked"),
        TextLine::new(TEXT_NOT_YET).cond("a small key, but not this cell's").note("Navi: this key isn't for this door"),
    ],
};

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_8099485C`: shut.
    Wait,
    /// `func_8099496C`: its lock falls.
    Unlock,
    /// `func_809949C8`: up.
    Open,
}

pub struct DoorGerudo {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `isActive`: Link opens it (`Player` sets it as he takes the door).
    pub is_active: u8,
    /// `unk_166`: the lock's frames.
    pub unk_166: i16,
}

impl DoorGerudo {
    /// `DoorGerudo_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::ONE;
        let bg = set_bg_actor(play, &actor, OBJECT, "gGerudoCellDoorCol", 0);
        let mut unk_166 = 0;
        if play.flags.get_switch(SWITCH_FLAG.value(actor.params)) {
            actor.world_pos.y = actor.home_pos.y + 200.0;
        } else {
            unk_166 = 10;
        }
        Box::new(DoorGerudo { actor, bg, action: Action::Wait, is_active: 0, unk_166 })
    }

    /// `func_80994750` (and `func_809946BC`): 1 with Link at its front and facing it, -1 its back.
    fn func_80994750(&self, play: &PlayState) -> i8 {
        if play.player_in_cs_mode() {
            return 0;
        }
        let Some(p) = play.player.and_then(|h| play.actors.actor(h)) else { return 0 };
        let rel = self.actor.world_to_actor_coords(p.world_pos);
        if rel.x.abs() > 20.0 || rel.y.abs() > 15.0 || rel.z.abs() >= 40.0 {
            return 0;
        }
        let mut diff = p.shape_rot.y.wrapping_sub(self.actor.shape_rot.y);
        if rel.z > 0.0 {
            diff = i16::MIN.wrapping_sub(diff);
        }
        match (diff as i32).abs() < 0x2000 {
            true if rel.z >= 0.0 => 1,
            true => -1,
            false => 0,
        }
    }

    /// `func_8099485C`.
    fn wait(&mut self, play: &mut PlayState) {
        let map = play.save.map_index as usize;
        if self.is_active != 0 {
            self.action = Action::Unlock;
            if let Some(k) = play.save.inventory.dungeon_keys.get_mut(map) {
                *k -= 1;
            }
            play.flags.set_switch(SWITCH_FLAG.value(self.actor.params));
            audio_play_actor_sfx2(play, NA_SE_EV_CHAIN_KEY_UNLOCK);
            return;
        }
        let direction = self.func_80994750(play);
        if direction == 0 {
            return;
        }
        let keys = play.save.inventory.dungeon_keys.get(map).copied().unwrap_or(0);
        let own = play.flags.get_collectible(COLLECTIBLE_FLAG.value(self.actor.params));
        let me = play.cur_actor;
        let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) else { return };
        if keys <= 0 {
            p.navi_text_id = -(TEXT_NO_KEY as i16);
        } else if !own {
            p.navi_text_id = -(TEXT_NOT_YET as i16);
        } else {
            p.door_type = PLAYER_DOORTYPE_SLIDING;
            p.door_direction = direction;
            p.door_actor = me;
            p.door_timer = 10;
        }
    }
}

impl ActorImpl for DoorGerudo {
    actor_base!();

    /// `DoorGerudo_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `DoorGerudo_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.wait(play),
            Action::Unlock => {
                // DECR.
                self.unk_166 = (self.unk_166 - 1).max(0);
                if self.unk_166 == 0 {
                    audio_play_actor_sfx2(play, NA_SE_EV_SLIDE_DOOR_OPEN);
                    self.action = Action::Open;
                }
            }
            Action::Open => {
                step_to_f(&mut self.actor.velocity.y, 15.0, 3.0);
                let (target, step) = (self.actor.home_pos.y + 200.0, self.actor.velocity.y);
                step_to_f(&mut self.actor.world_pos.y, target, step);
            }
        }
    }

    /// `DoorGerudo_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        crate::gfx_draw_dlist_opa(out, OBJECT, "gGerudoCellDoorDL", rs);
        if self.unk_166 != 0 {
            let mut m = MtxF::from_mat4(actor_draw_matrix(rs));
            m.scale(0.01, 0.01, 0.025);
            actor_draw_door_lock(out, &m, self.unk_166 as i32, DOORLOCK_NORMAL);
        }
    }
}
