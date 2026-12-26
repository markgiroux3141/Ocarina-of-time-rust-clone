//! `En_Takara_Man` (`ovl_En_Takara_Man/z_en_takara_man.c`): the Treasure Box Shop's man
//! (`object_ts`), behind the counter of its first room at (133, -12, 102), at 0.013.
//!
//! He's kept through the rooms (room -1), and the duplicate the first room places when Link walks
//! back into it is killed at once (`sTakaraIsInitialized`, the overlay's static, never cleared
//! while he's there). His init is what starts the shop over: every chest shut
//! (`actorCtx.flags.chest` 0) and Link without a key (`dungeonKeys` -1).
//!
//! - **The price**: 0x6D, 10 rupees (0x85 without, 0x2D for no). Paid, he gives a key
//!   (`GI_DOOR_KEY`, wherever Link stands), the first door's; the next ones are in the chests
//!   (`En_Changer`).
//! - **From then on** he has 0x704C to say, or 0x84 once the wrong chest is opened (switch 0x32),
//!   0x6E when Link's been in the last room. He can only be talked to from his own room.
//!
//! His head and body turn to Link, his eyes blink (`object_ts_Tex_000970`, `_000D70`). The whole
//! overlay is ported.
//!
//! A second game takes leaving the shop: once he's paid (`unk_214`) he never offers it again.
//!
//! Params: `params` whole unused (0 in the shop).
//! Flags: reads switch 0x32 (a key left in the other chest: the game lost); clears the scene's
//! chest flags (`actorCtx.flags.chest`) and its small keys at init.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, MeshKey};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::item::rupees_change_by;
use oot_game::message::{TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_EVENT};
use oot_game::npc::{actor_track_player, offer_talk, process_talk_request};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::*;

use crate::en_bom_bowl_man::message_close_textbox;
use crate::en_changer::{GI_DOOR_KEY, LOST_SWITCH_FLAG};

/// `ACTOR_EN_TAKARA_MAN` (`actor_table.h`: 0x017C).
pub const ACTOR_EN_TAKARA_MAN: i16 = 0x017C;
/// `OBJECT_TS`.
pub const OBJECT: &str = "object_ts";

/// `En_Takara_Man_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_TAKARA_MAN,
    name: "En_Takara_Man",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED | ACTOR_FLAG_LOCK_ON_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The whole params, read by nothing.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Takara_Man's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(Flag::Switch("0x32")).reads().note("the key was in the chest Link didn't open (En_Changer sets it): 0x84"),
        FlagUse::new(Flag::Other("actorCtx.flags.chest")).clears().note("at init: every chest of the shop shut"),
        FlagUse::new(Flag::Other("dungeonKeys[mapIndex]")).clears().note("at init: -1, no small key"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x006D).cond("no game paid for").note("10 Rupees to play: left or right"),
        TextLine::new(0x0085).cond("yes with fewer than 10 Rupees").note("not enough Rupees"),
        TextLine::new(0x002D).cond("no").note("you don't have to play"),
        TextLine::new(0x704C).cond("paid").note("with that key, go on to the room ahead"),
        TextLine::new(0x0084).cond("the wrong chest opened").note("thanks a lot!"),
        TextLine::new(0x006E).cond("the last room reached").note("great! you are a real gambler!"),
    ],
};

/// `ATTENTION_RANGE_1`.
const ATTENTION_RANGE_1: u8 = 1;
/// The price.
const PRICE: i16 = 10;
/// The limbs `EnTakaraMan_OverrideLimbDraw` turns: the body and the head.
const LIMB_BODY: usize = 1;
const LIMB_HEAD: usize = 8;

/// `eyeTextures`.
const EYE_TEXTURES: [&str; 2] = ["object_ts_Tex_000970", "object_ts_Tex_000D70"];
const SEG_EYES: u8 = 0x08;

/// The skeleton with eye `eye` (`En_Takara_Man/eye<n>`).
pub fn bake_name(eye: usize) -> String {
    format!("En_Takara_Man/eye{eye}")
}

/// The meshes `EnTakaraMan_Draw` draws: the skeleton with each eye on segment 8.
pub fn bakes() -> Vec<MeshBake> {
    EYE_TEXTURES
        .iter()
        .enumerate()
        .map(|(eye, tex)| MeshBake {
            name: bake_name(eye),
            object: OBJECT.into(),
            segments: vec![(SEG_EYES, BakeSegment::Texture { file: OBJECT.into(), symbol: (*tex).into() })],
            prelude: Vec::new(),
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: "object_ts_Skel_004FE0".into(), limbs: Vec::new() },
        })
        .collect()
}

/// The overlay's static: `sTakaraIsInitialized`.
#[derive(Debug, Default)]
pub struct Statics {
    pub takara_is_initialized: bool,
}

/// The statics, zeroed with a fresh overlay.
pub fn statics(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_EN_TAKARA_MAN)
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// None set (the duplicate).
    None,
    /// `func_80B176E0`: the idle's set-up.
    SetupIdle,
    /// `func_80B1778C`: waiting to be talked to.
    Idle,
    /// `func_80B17934`: the choice.
    Choice,
    /// `func_80B17A6C`: the key offered.
    GiveKey,
    /// `func_80B17AC4`: its text.
    KeyText,
    /// `func_80B17B14`: a last text.
    EndText,
}

pub struct EnTakaraMan {
    pub actor: Actor,
    pub action: Action,
    pub skel: SkelAnimeStd,
    pub skeleton: Arc<Skeleton>,
    pub anim: Anim,
    /// `dialogState`: the message state his text's read in.
    pub dialog_state: u8,
    pub eye_texture_idx: i16,
    pub eye_timer: i16,
    /// `unk_212`: counts up, read by nothing.
    pub unk_212: i16,
    /// `unk_214`: paid.
    pub unk_214: bool,
    pub original_room_num: i8,
    /// `unk_218`: attention on since Link's back in his room.
    pub unk_218: bool,
    /// `unk_21A`: Link has been in the last room.
    pub unk_21a: bool,
    pub height: f32,
    /// `unk_22C`, `unk_232`: the head's and the body's turns.
    pub unk_22c: [i16; 3],
    pub unk_232: [i16; 3],
}

impl EnTakaraMan {
    /// `EnTakaraMan_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no pack")).and_then(|a| Ok((a.skeleton(OBJECT, "object_ts_Skel_004FE0")?, a.animation(OBJECT, "object_ts_Anim_000498")?)));
        let (skeleton, anim) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("En_Takara_Man: {e:#}");
                let mut a = actor;
                a.kill();
                return oot_game::spawn::Placeholder::init(a, play);
            }
        };
        let mut this = EnTakaraMan {
            actor,
            action: Action::None,
            skel: SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(anim.clone())),
            skeleton,
            anim,
            dialog_state: 0,
            eye_texture_idx: 0,
            eye_timer: 0,
            unk_212: 0,
            unk_214: false,
            original_room_num: 0,
            unk_218: false,
            unk_21a: false,
            height: 0.0,
            unk_22c: [0; 3],
            unk_232: [0; 3],
        };
        if statics(play).takara_is_initialized {
            this.actor.kill();
            log::debug!("☆☆☆☆☆ I'm already here -Hara ☆☆☆☆☆");
            return Box::new(this);
        }
        statics(play).takara_is_initialized = true;
        log::debug!("☆☆☆☆☆ Bang! ☆☆☆☆☆ {:x}", play.flags.chest);
        play.flags.chest = 0;
        let map = play.save.map_index as usize;
        if let Some(keys) = play.save.inventory.dungeon_keys.get_mut(map) {
            *keys = -1;
        }
        let a = &mut this.actor;
        a.focus_pos = a.world_pos;
        a.world_pos = Vec3::new(133.0, -12.0, 102.0);
        a.scale = Vec3::splat(0.013);
        this.height = 90.0;
        this.original_room_num = a.room;
        a.room = -1;
        a.shape_rot.y = -0x4E20;
        a.world_rot.y = -0x4E20;
        a.target_mode = ATTENTION_RANGE_1;
        this.action = Action::SetupIdle;
        Box::new(this)
    }

    /// `this->dialogState == Message_GetState(&play->msgCtx) && Message_ShouldAdvance(play)`.
    fn text_advanced(&self, play: &mut PlayState) -> bool {
        self.dialog_state == play.message_state() && play.message_should_advance()
    }

    /// `func_80B176E0`.
    fn setup_idle(&mut self) {
        let frame_count = self.anim.last_frame() as i16 as f32;
        self.skel.change(self.anim.clone(), 1.0, 0.0, frame_count, ANIMMODE_LOOP, -10.0);
        if !self.unk_214 {
            self.actor.text_id = 0x6D;
            self.dialog_state = TEXT_STATE_CHOICE;
        }
        self.action = Action::Idle;
    }

    /// `func_80B1778C`.
    fn idle(&mut self, play: &mut PlayState) {
        self.skel.update();
        if process_talk_request(&mut self.actor) && self.dialog_state != TEXT_STATE_DONE {
            self.action = if !self.unk_214 { Action::Choice } else { Action::EndText };
            return;
        }
        let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        let cur_room = play.room_ctx.cur.num;
        if cur_room == 6 && !self.unk_21a {
            self.actor.text_id = 0x6E;
            self.unk_21a = true;
            self.dialog_state = TEXT_STATE_DONE;
        }
        if !self.unk_21a && self.unk_214 {
            if play.flags.get_switch(LOST_SWITCH_FLAG) {
                self.actor.text_id = 0x84;
                self.dialog_state = TEXT_STATE_EVENT;
            } else {
                self.actor.text_id = 0x704C;
                self.dialog_state = TEXT_STATE_DONE;
            }
        }
        // ABS of an s16 into an s16: -0x8000 stays itself.
        let abs_yaw_diff = (yaw_diff as i32).abs() as i16;
        if abs_yaw_diff < 0x4300 {
            if cur_room != self.original_room_num {
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
                self.unk_218 = false;
            } else {
                if !self.unk_218 {
                    self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                    self.unk_218 = true;
                }
                offer_talk(play, &self.actor, 100.0);
            }
        }
    }

    /// `func_80B17934`.
    fn choice(&mut self, play: &mut PlayState) {
        if !self.text_advanced(play) {
            return;
        }
        match play.msg_ctx.choice_index {
            // Yes.
            0 => {
                message_close_textbox(play);
                if play.save.rupees >= PRICE {
                    rupees_change_by(&mut play.save, -PRICE);
                    self.unk_214 = true;
                    self.actor.parent = None;
                    offer_get_item_range(play, &self.actor, GI_DOOR_KEY, 2000.0, 1000.0);
                    self.action = Action::GiveKey;
                } else {
                    self.actor.text_id = 0x85;
                    play.continue_textbox(self.actor.text_id);
                    self.dialog_state = TEXT_STATE_EVENT;
                    self.action = Action::EndText;
                }
            }
            // No.
            1 => {
                message_close_textbox(play);
                self.actor.text_id = 0x2D;
                play.continue_textbox(self.actor.text_id);
                self.dialog_state = TEXT_STATE_EVENT;
                self.action = Action::EndText;
            }
            _ => {}
        }
    }

    /// `func_80B17A6C`.
    fn give_key(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.action = Action::KeyText;
        } else {
            offer_get_item_range(play, &self.actor, GI_DOOR_KEY, 2000.0, 1000.0);
        }
    }

    /// `func_80B17AC4`.
    fn key_text(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
            self.action = Action::SetupIdle;
        }
    }

    /// `func_80B17B14`.
    fn end_text(&mut self, play: &mut PlayState) {
        if self.text_advanced(play) {
            message_close_textbox(play);
            self.action = Action::SetupIdle;
        }
    }
}

impl ActorImpl for EnTakaraMan {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnTakaraMan_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.eye_timer != 0 {
            self.eye_timer -= 1;
        }
        self.actor.set_focus(self.height);
        let focus = self.actor.focus_pos;
        actor_track_player(play, &mut self.actor, &mut self.unk_22c, &mut self.unk_232, focus);
        if self.eye_timer == 0 {
            self.eye_texture_idx += 1;
            if self.eye_texture_idx >= 2 {
                self.eye_texture_idx = 0;
                self.eye_timer = play.rand.zero_float(60.0) as i16 + 20;
            }
        }
        self.unk_212 = self.unk_212.wrapping_add(1);
        match self.action {
            Action::None => {}
            Action::SetupIdle => self.setup_idle(),
            Action::Idle => self.idle(play),
            Action::Choice => self.choice(play),
            Action::GiveKey => self.give_key(play),
            Action::KeyText => self.key_text(play),
            Action::EndText => self.end_text(play),
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = vec![self.unk_232[1], self.unk_22c[1], self.unk_22c[2]];
        rs.switches = vec![self.eye_texture_idx as u32];
        rs
    }

    /// `EnTakaraMan_Draw`, through `EnTakaraMan_OverrideLimbDraw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let ([eye], [body, head_x, head_z]) = (rs.switches.as_slice(), rs.angles.as_slice()) else { return };
        let bones = self.skeleton.pose_override(&joints.rot, |limb, _pos, rot| {
            if limb == LIMB_BODY {
                rot[0] = rot[0].wrapping_add(*body);
            }
            if limb == LIMB_HEAD {
                rot[0] = rot[0].wrapping_add(*head_x);
                rot[2] = rot[2].wrapping_add(*head_z);
            }
            Mat4::IDENTITY
        });
        let eye = (*eye as usize).min(EYE_TEXTURES.len() - 1);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(eye))), transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
