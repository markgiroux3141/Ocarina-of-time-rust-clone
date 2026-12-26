//! `En_Ds` (`ovl_En_Ds/z_en_ds.c`): Granny of the potion shop in Kakariko's back yard, and her cat
//! (`object_ds`). She's also at the credits' feast (Lon Lon Ranch, layer 8).
//!
//! `EnDs_Wait`: with Link within 200 and her facing within 0x2151 of him she offers to talk (100)
//! for the Odd Mushroom. Accepted:
//! - the mushroom shown: `NA_SE_SY_TRE_BOX_APPEAR` and 0x504A, a choice (`EnDs_OfferOddPotion`).
//!   No: 0x504C. Yes: switch 0x3F set (the shop's flames, `En_Light`), 60 frames as the room
//!   darkens (`EnDs_BrewOddPotion1`, `Environment_AdjustLights`), 20 more (`_BrewOddPotion2`), the
//!   switch cleared, 60 as it brightens (`_BrewOddPotion3`), then 0x504D, the Odd Potion
//!   (`GI_ODD_POTION`, `EnDs_GiveOddPotion`, which stops the trade's timer) and 0x504F at once
//!   after its text, `ITEMGETINF_30` set.
//! - once `ITEMGETINF_30` is set: 0x500C, the Blue Potion for 100 Rupees (`EnDs_OfferBluePotion`):
//!   too few 0x500E, no empty bottle 0x96, no 0x500D.
//! - else 0x5049 with the mushroom in the trade slot, or 0x5048.
//!
//! Her head (limb 5) follows Link from the first time he's near (`unk_1E8` bit 0, never cleared).
//!
//! `@bug (game)`: the texts are written to Player's own `textId` after the talk was accepted; the
//! box opens with them all the same (Player reads it at the talk's start, a frame later).
//!
//! Params: none read (placed as 0, and as 0 in the credits).
//! Flags: reads and sets ITEMGETINF_30 (the Odd Potion given); sets and clears switch 0x3F while she
//! brews.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{smooth_step_to_s, step_to_f};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_TALK, ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED, Actor};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Flag, FlagUse, TextLine};
use oot_game::audio::sfx::NA_SE_SY_TRE_BOX_APPEAR;
use oot_game::collision_check::MASS_IMMOVABLE;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::item::{inventory_has_empty_bottle, rupees_change_by};
use oot_game::item_get_inf;
use oot_game::message::{MSGMODE_PAUSED, TEXT_STATE_CHOICE, TEXT_STATE_EVENT};
use oot_game::npc::{EXCH_ITEM_NONE, actor_track_player, get_player_exchange_item_id, offer_talk, offer_talk_exchange, process_talk_request, textbox_is_closing};
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::save::SUBTIMER_STATE_OFF;
use oot_game::skelanime_std::*;

use crate::bg_mori::actor_base;

/// `ACTOR_EN_DS` (`actor_table.h`: 0x0149).
pub const ACTOR_EN_DS: i16 = 0x0149;
pub const OBJECT: &str = "object_ds";

/// `En_Ds_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_DS, name: "En_Ds", category: ACTORCAT_NPC, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY, object: OBJECT, schema: &SCHEMA };

/// En_Ds's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[],
    flags: &[
        FlagUse::new(item_get_inf!(ITEMGETINF_30)).reads().sets().note("the Odd Potion given: she sells the Blue Potion"),
        FlagUse::new(Flag::Switch("0x3F")).sets().clears().note("the shop's flames, while she brews"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x5048).cond("without the Odd Mushroom").note("something smells; bring me something"),
        TextLine::new(0x5049).cond("with the Odd Mushroom in the trade slot, another item or none shown").note("that smell... a mushroom?"),
        TextLine::new(0x504A).cond("shown the Odd Mushroom").note("may I have it? (a choice)"),
        TextLine::new(0x504C).cond("answered No"),
        TextLine::new(0x504D).cond("the potion brewed").note("take it to the kid in the forest"),
        TextLine::new(0x504F).cond("after the Odd Potion's text"),
        TextLine::new(0x500C).cond("the Odd Potion given before").note("the Blue Potion for 100 Rupees (a choice)"),
        TextLine::new(0x500D).cond("answered No to the Blue Potion"),
        TextLine::new(0x500E).cond("fewer than 100 Rupees"),
        TextLine::new(0x0096).cond("no empty bottle"),
    ],
};

/// `ITEMGETINF_30` (`save.h`).
pub const ITEMGETINF_30: u16 = 0x30;
/// The switch `EnDs_OfferOddPotion` sets and `EnDs_BrewOddPotion2` clears.
pub const BREW_SWITCH: i32 = 0x3F;
/// `EXCH_ITEM_ODD_MUSHROOM` (`item.h`: 0x08).
pub const EXCH_ITEM_ODD_MUSHROOM: u8 = 0x08;
/// `ITEM_ODD_MUSHROOM` (`item.h`: 0x30).
const ITEM_ODD_MUSHROOM: u8 = 0x30;
/// `GI_ODD_POTION` (0x20), `GI_BOTTLE_POTION_BLUE` (0x12).
pub const GI_ODD_POTION: i16 = 0x20;
pub const GI_BOTTLE_POTION_BLUE: i16 = 0x12;
/// `ATTENTION_RANGE_1`.
const ATTENTION_RANGE_1: u8 = 1;
/// The head's limb (1-based), and `sMultVec`.
const HEAD_LIMB: usize = 5;
const FOCUS_IN_HEAD: Vec3 = Vec3::new(1100.0, 500.0, 0.0);

pub const BAKE: &str = "En_Ds/skel";

/// The mesh `EnDs_Draw` draws: `gPotionShopLadySkel`.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: Vec::new(),
        prelude: Vec::new(),
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: "gPotionShopLadySkel".into(), limbs: Vec::new() },
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    Talk,
    TalkNoEmptyBottle,
    TalkAfterGiveOddPotion,
    DisplayOddPotionText,
    GiveOddPotion,
    TalkAfterBrewOddPotion,
    BrewOddPotion3,
    BrewOddPotion2,
    BrewOddPotion1,
    OfferOddPotion,
    GiveBluePotion,
    OfferBluePotion,
}

pub struct EnDs {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    pub skeleton: Arc<Skeleton>,
    pub action: Action,
    /// `unk_1D8`, `unk_1DE`: the head's and torso's turns.
    pub unk_1d8: [i16; 3],
    pub unk_1de: [i16; 3],
    /// `unk_1E4`: how dark the room is.
    pub unk_1e4: f32,
    /// `unk_1E8`: bit 0, follow Link.
    pub unk_1e8: u16,
    pub brew_timer: u16,
}

impl EnDs {
    /// `EnDs_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no assets")).and_then(|a| Ok((a.skeleton(OBJECT, "gPotionShopLadySkel")?, a.animation(OBJECT, "gPotionShopLadyAnim")?)));
        let (skeleton, anim) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("En_Ds: {e:#}");
                let mut a = actor;
                a.kill();
                return oot_game::spawn::Placeholder::init(a, play);
            }
        };
        let mut skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anim.clone()));
        skel.play_once(anim);
        let mut this = EnDs { actor, skel, skeleton, action: Action::Wait, unk_1d8: [0; 3], unk_1de: [0; 3], unk_1e4: 0.0, unk_1e8: 0, brew_timer: 0 };
        this.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 36.0);
        this.actor.col_chk_info.mass = MASS_IMMOVABLE;
        this.actor.scale = Vec3::splat(0.013);
        this.actor.target_mode = ATTENTION_RANGE_1;
        this.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        Box::new(this)
    }

    /// `Message_GetState(..) == state && Message_ShouldAdvance(..)`.
    fn advanced(play: &mut PlayState, state: u8) -> bool {
        play.message_state() == state && play.message_should_advance()
    }

    /// `EnDs_Talk`.
    fn talk(&mut self, play: &mut PlayState) {
        if textbox_is_closing(play) {
            self.action = Action::Wait;
            self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
        }
        self.unk_1e8 |= 1;
    }

    /// `EnDs_TalkNoEmptyBottle`.
    fn talk_no_empty_bottle(&mut self, play: &mut PlayState) {
        if Self::advanced(play, TEXT_STATE_EVENT) {
            play.with_msg(|m, f| m.close_textbox(f.audio));
            self.action = Action::Wait;
        }
        self.unk_1e8 |= 1;
    }

    /// `EnDs_TalkAfterGiveOddPotion`.
    fn talk_after_give_odd_potion(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.action = Action::Talk;
        } else {
            self.actor.flags |= ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
            let a = self.actor.clone();
            offer_talk(play, &a, 1000.0);
        }
    }

    /// `EnDs_DisplayOddPotionText`.
    fn display_odd_potion_text(&mut self, play: &mut PlayState) {
        if textbox_is_closing(play) {
            self.actor.text_id = 0x504F;
            self.action = Action::TalkAfterGiveOddPotion;
            self.actor.flags &= !ACTOR_FLAG_TALK;
            play.save.set_item_get_inf(ITEMGETINF_30);
        }
    }

    fn offer_item(&self, play: &mut PlayState, gi: i16) {
        let a = self.actor.clone();
        offer_get_item_range(play, &a, gi, 10000.0, 50.0);
    }

    /// `EnDs_GiveOddPotion`.
    fn give_odd_potion(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.actor.parent = None;
            self.action = Action::DisplayOddPotionText;
            play.save.sub_timer_state = SUBTIMER_STATE_OFF;
        } else {
            self.offer_item(play, GI_ODD_POTION);
        }
    }

    /// `EnDs_TalkAfterBrewOddPotion`.
    fn talk_after_brew_odd_potion(&mut self, play: &mut PlayState) {
        if Self::advanced(play, TEXT_STATE_EVENT) {
            play.with_msg(|m, f| m.close_textbox(f.audio));
            self.action = Action::GiveOddPotion;
            self.offer_item(play, GI_ODD_POTION);
        }
    }

    /// The room's light by `unk_1E4` (`Environment_AdjustLights`).
    fn darken(&self, play: &mut PlayState) {
        play.environment_adjust_lights(self.unk_1e4 * (2.0 - self.unk_1e4), 0.0, 0.1, 1.0);
    }

    /// `EnDs_BrewOddPotion3`.
    fn brew_odd_potion_3(&mut self, play: &mut PlayState) {
        if self.brew_timer > 0 {
            self.brew_timer -= 1;
        } else {
            self.action = Action::TalkAfterBrewOddPotion;
            play.continue_textbox(0x504D);
        }
        step_to_f(&mut self.unk_1e4, 0.0, 0.03);
        self.darken(play);
    }

    /// `EnDs_BrewOddPotion2`.
    fn brew_odd_potion_2(&mut self, play: &mut PlayState) {
        if self.brew_timer > 0 {
            self.brew_timer -= 1;
        } else {
            self.action = Action::BrewOddPotion3;
            self.brew_timer = 60;
            play.flags.unset_switch(BREW_SWITCH);
        }
    }

    /// `EnDs_BrewOddPotion1`.
    fn brew_odd_potion_1(&mut self, play: &mut PlayState) {
        if self.brew_timer > 0 {
            self.brew_timer -= 1;
        } else {
            self.action = Action::BrewOddPotion2;
            self.brew_timer = 20;
        }
        step_to_f(&mut self.unk_1e4, 1.0, 0.01);
        self.darken(play);
    }

    /// `EnDs_OfferOddPotion`.
    fn offer_odd_potion(&mut self, play: &mut PlayState) {
        if Self::advanced(play, TEXT_STATE_CHOICE) {
            match play.msg_ctx.choice_index {
                0 => {
                    self.action = Action::BrewOddPotion1;
                    self.brew_timer = 60;
                    play.flags.set_switch(BREW_SWITCH);
                    play.msg_ctx.msg_mode = MSGMODE_PAUSED;
                    if let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut()) {
                        p.set_exchange_item_id(EXCH_ITEM_NONE);
                    }
                }
                1 => {
                    play.continue_textbox(0x504C);
                    self.action = Action::Talk;
                }
                _ => {}
            }
        }
    }

    /// `EnDs_CheckRupeesAndBottle`.
    pub fn check_rupees_and_bottle(play: &PlayState) -> i32 {
        if play.save.rupees < 100 {
            0
        } else if !inventory_has_empty_bottle(&play.save) {
            1
        } else {
            2
        }
    }

    /// `EnDs_GiveBluePotion`.
    fn give_blue_potion(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.actor.parent = None;
            self.action = Action::Talk;
        } else {
            self.offer_item(play, GI_BOTTLE_POTION_BLUE);
        }
    }

    /// `EnDs_OfferBluePotion`.
    fn offer_blue_potion(&mut self, play: &mut PlayState) {
        if Self::advanced(play, TEXT_STATE_CHOICE) {
            match play.msg_ctx.choice_index {
                0 => match Self::check_rupees_and_bottle(play) {
                    0 => play.continue_textbox(0x500E),
                    1 => {
                        play.continue_textbox(0x96);
                        self.action = Action::TalkNoEmptyBottle;
                        return;
                    }
                    _ => {
                        rupees_change_by(&mut play.save, -100);
                        self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
                        self.offer_item(play, GI_BOTTLE_POTION_BLUE);
                        self.action = Action::GiveBluePotion;
                        return;
                    }
                },
                1 => play.continue_textbox(0x500D),
                _ => {}
            }
            self.action = Action::Talk;
        }
    }

    /// `EnDs_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            let (text, action) = if get_player_exchange_item_id(play) == EXCH_ITEM_ODD_MUSHROOM {
                play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
                (0x504A, Action::OfferOddPotion)
            } else if play.save.get_item_get_inf(ITEMGETINF_30) {
                (0x500C, Action::OfferBluePotion)
            } else if play.save.inv_content(ITEM_ODD_MUSHROOM) == ITEM_ODD_MUSHROOM {
                (0x5049, Action::Talk)
            } else {
                (0x5048, Action::Talk)
            };
            if let Some(p) = play.player.and_then(|h| play.actors.actor_mut(h)) {
                p.text_id = text;
            }
            self.action = action;
        } else {
            let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
            self.actor.text_id = 0x5048;
            if (yaw_diff as i32).abs() < 0x2151 && self.actor.xz_dist_to_player < 200.0 {
                let a = self.actor.clone();
                offer_talk_exchange(play, &a, 100.0, EXCH_ITEM_ODD_MUSHROOM);
                self.unk_1e8 |= 1;
            }
        }
    }

    /// The pose with `EnDs_OverrideLimbDraw`'s head turn.
    pub fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], head: [i16; 3]) -> Vec<Mat4> {
        skeleton.pose_override(joints, |limb, _pos, rot| {
            if limb == HEAD_LIMB {
                rot[0] = rot[0].wrapping_add(head[1]);
                rot[2] = rot[2].wrapping_add(head[0]);
            }
            Mat4::IDENTITY
        })
    }
}

impl ActorImpl for EnDs {
    actor_base!();

    /// `EnDs_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.skel.cur_frame = 0.0;
        }
        match self.action {
            Action::Wait => self.wait(play),
            Action::Talk => self.talk(play),
            Action::TalkNoEmptyBottle => self.talk_no_empty_bottle(play),
            Action::TalkAfterGiveOddPotion => self.talk_after_give_odd_potion(play),
            Action::DisplayOddPotionText => self.display_odd_potion_text(play),
            Action::GiveOddPotion => self.give_odd_potion(play),
            Action::TalkAfterBrewOddPotion => self.talk_after_brew_odd_potion(play),
            Action::BrewOddPotion3 => self.brew_odd_potion_3(play),
            Action::BrewOddPotion2 => self.brew_odd_potion_2(play),
            Action::BrewOddPotion1 => self.brew_odd_potion_1(play),
            Action::OfferOddPotion => self.offer_odd_potion(play),
            Action::GiveBluePotion => self.give_blue_potion(play),
            Action::OfferBluePotion => self.offer_blue_potion(play),
        }
        if self.unk_1e8 & 1 != 0 {
            let focus = self.actor.focus_pos;
            actor_track_player(play, &mut self.actor, &mut self.unk_1d8, &mut self.unk_1de, focus);
        } else {
            smooth_step_to_s(&mut self.unk_1d8[0], 0, 6, 0x1838, 100);
            smooth_step_to_s(&mut self.unk_1d8[1], 0, 6, 0x1838, 100);
            smooth_step_to_s(&mut self.unk_1de[0], 0, 6, 0x1838, 100);
            smooth_step_to_s(&mut self.unk_1de[1], 0, 6, 0x1838, 100);
        }
    }
    /// `EnDs_PostLimbDraw`: the focus in the head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let bones = Self::pose(&self.skeleton, &self.skel.joint_table, self.unk_1d8);
        if let Some(head) = bones.get(HEAD_LIMB - 1) {
            let m = oot_game::play::actor_draw_matrix(&RenderState::of(&self.actor));
            self.actor.focus_pos = (m * *head).transform_point3(FOCUS_IN_HEAD);
        }
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = self.unk_1d8.to_vec();
        rs
    }
    /// `EnDs_Draw`: `Gfx_SetupDL_37Opa`, the skeleton.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), [h0, h1, h2]) = (&rs.joints, rs.angles.as_slice()) else { return };
        let bones = Self::pose(&self.skeleton, &joints.rot, [*h0, *h1, *h2]);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: oot_game::play::actor_draw_matrix(rs), bones, params: Default::default() });
    }
}
