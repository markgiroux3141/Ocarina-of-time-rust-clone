//! `En_Ge2` (`ovl_En_Ge2/z_en_ge2.c`): the Gerudo in purple with the glaive: Gerudo's Fortress's
//! patrols and the valley's bridge guards.
//!
//! - **`GE2_TYPE_PATROLLING`** (0): walks at 2 for `walkDuration` frames, looks about, turns round
//!   (`EnGe2_AboutTurn`), and so on. She notices Link (`Ge2_DetectPlayerInAction`) within 375 by
//!   day and 187.5 by night: at once within 50, otherwise when he makes a noise
//!   (`func_8002DDE4`), and turns to where he was (faster for the first); facing it with nothing
//!   more noticed, she looks about and goes on.
//! - **`GE2_TYPE_STATIONARY`** (1): stands facing her placement; Link within 100 is caught outright.
//! - **`GE2_TYPE_GERUDO_CARD_GIVER`** (2): talks to Link at once (0x6004) and gives him the
//!   membership card; the original places none (`En_Ge3` is who does it).
//!
//! **She sees him** (`Ge2_DetectPlayerInUpdate`) within the same distances, `yDetectRange` up or
//! down (40 per step of her placement's `rot.z`, plus 40), 0x2000 either side of ahead, with nothing
//! between her eyes and his head. Then she catches him (`EnGe2_SetupCapturePlayer`): Link gives up,
//! `NA_SE_SY_FOUND`, text 0x6000; she turns, runs at him at 4, stops within 50 of him, and he's
//! thrown out (`en_ge1::send_captured_player`) 50 frames after she set off.
//!
//! **Hit** by a sword, an arrow, the hammer.. (0x7A2) she's knocked out for good
//! (`GE2_STATE_KO`: on the ground, stars round her head); the hookshot stuns her blue, 144 frames,
//! blind meanwhile, and another hit then knocks her out.
//!
//! **The four carpenters free** (or once they are: knocked out ones stay), she's friendly
//! (`EnGe2_UpdateFriendly`): 0x6005, turning to him as he talks to her. Her patrol goes on, and she
//! still turns to a noise.
//!
//! The whole overlay is ported, `EnGe2_Update`, `_UpdateFriendly`, `_UpdateAfterTalk` and
//! `_UpdateStunned` as [`Update`]. Drawn as `EnGe2_Draw` does, after `Gfx_SetupDL_37Opa`, the eyes on
//! segment 8.
//!
//! `@bug (game)` kept: the stun's 400 frames are cut to 144 by the colour filter's byte. (The `timer`
//! of 100 set as she notices him or falls is never counted down: only the capture's is.)
//!
//! Placed by the original in Gerudo's Fortress (`spot12`, the adult's layers: four patrols, `rot.z`
//! 2), the Thieves' Hideout (`gerudoway`: a stationary one, 0xFF01, in room 0, and patrols in rooms
//! 0, 1 and 3) and Gerudo Valley (`spot09`, the child's layers: two patrols at the bridge).
//!
//! Params: `type` bits 0 to 7 (`EnGe2Type`: 0 patrolling, 1 stationary, 2 the card giver);
//! `walkDuration` bits 8 to 15 (signed, in 10 frames: how long a patrol walks before she turns
//! back). `yDetectRange`: the placement's `rot.z` (0 to 3: how far up and down she sees, 40 each,
//! plus 40).
//! Flags: reads EVENTCHKINF_CARPENTER_0_RESCUED to _3_RESCUED (all four: friendly) and, catching,
//! EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile, PLAYER_BODYPART_HEAD, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, Source, TextLine};
use oot_game::collision_check::*;
use oot_game::event_chk_inf;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::horse::SCENE_GERUDO_VALLEY;
use oot_game::message::TEXT_STATE_EVENT;
use oot_game::npc::{EXCH_ITEM_NONE, actor_track_player, offer_talk, offer_talk_range, process_talk_request, textbox_is_closing};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, Anim, LimbDraw, SkelAnimeStd, draw_opa_pose};

use crate::en_ge1::{EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL, NA_SE_SY_FOUND, PLAYER_CSACTION_95, blink, carpenters_all_rescued, send_captured_player, turn_to_face_player};
use crate::en_toryo::{EVENTCHKINF_CARPENTER_0_RESCUED, EVENTCHKINF_CARPENTER_1_RESCUED, EVENTCHKINF_CARPENTER_2_RESCUED, EVENTCHKINF_CARPENTER_3_RESCUED};
use crate::player::{Player, STATE2_3};

/// `ACTOR_EN_GE2` (`actor_table.h`: 0x0186).
pub const ACTOR_EN_GE2: i16 = 0x0186;
/// `OBJECT_GLA`.
pub const OBJECT: &str = "object_gla";
const SKEL: &str = "gGerudoPurpleSkel";

/// `En_Ge2_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_GE2,
    name: "En_Ge2",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `PARAMS_GET_S(params, 0, 8)`: `EnGe2Type`.
pub const TYPE: Field =
    Field::params("type", 0, 8, Kind::Named(&[(0, "GE2_TYPE_PATROLLING"), (1, "GE2_TYPE_STATIONARY"), (2, "GE2_TYPE_GERUDO_CARD_GIVER")]), "walks to and fro, stands guard, or gives the membership card").signed();
/// `PARAMS_GET_S(params, 8, 8)`.
pub const WALK_DURATION: Field = Field::params("walkDuration", 8, 8, Kind::Range(-1, 127), "how long a patrol walks before she turns back (in 10 frames)").signed();
/// `this->actor.world.rot.z`.
pub const Y_DETECT_RANGE: Field = Field::rot("yDetectRange", Source::RotZ, 0, 16, Kind::Range(0, 16), "how far up and down she sees Link (40 each, plus 40)");

const RESCUED_NOTE: &str = "all four: friendly";
const RESCUED_BY: &str = "en_ge1::carpenters_all_rescued reads the four";

/// En_Ge2's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, WALK_DURATION, Y_DETECT_RANGE],
    flags: &[
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_0_RESCUED)).reads().note(RESCUED_NOTE).indirect(RESCUED_BY),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_1_RESCUED)).reads().note(RESCUED_NOTE).indirect(RESCUED_BY),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_2_RESCUED)).reads().note(RESCUED_NOTE).indirect(RESCUED_BY),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_CARPENTER_3_RESCUED)).reads().note(RESCUED_NOTE).indirect(RESCUED_BY),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL)).reads().note("catching him: been in the cell before").indirect("en_ge1::send_captured_player"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x6000).when("type", &[0, 1]).cond("catching Link (the carpenters not all free)").note("halt! stay where you are!"),
        TextLine::new(0x6004).when("type", &[2]).cond("at once").note("your fine work; the membership card"),
        TextLine::new(0x6005).cond("the carpenters free (type 2: once she's given the card)").note("free to go through the gate to the desert"),
    ],
};

/// `EnGe2Type`.
pub const GE2_TYPE_PATROLLING: i16 = 0;
pub const GE2_TYPE_STATIONARY: i16 = 1;
pub const GE2_TYPE_GERUDO_CARD_GIVER: i16 = 2;

/// `GE2_STATE_*`.
pub const GE2_STATE_ANIMCOMPLETE: u16 = 1 << 1;
pub const GE2_STATE_KO: u16 = 1 << 2;
pub const GE2_STATE_CAPTURING: u16 = 1 << 3;
pub const GE2_STATE_TALKED: u16 = 1 << 4;

/// `GI_GERUDOS_CARD` (`item.h`: 0x3A).
pub const GI_GERUDOS_CARD: i16 = 0x3A;
/// `NA_SE_VO_SK_CRASH` (`voicebank_table.h`: 0x6872).
pub const NA_SE_VO_SK_CRASH: u16 = 0x6872;

/// `ATTENTION_RANGE_6`.
const ATTENTION_RANGE_6: u8 = 6;
/// `gGerudoPurpleSkel`'s limbs (1-based): what the head's turn turns, and the head.
const LIMB_NECK: usize = 3;
const LIMB_HEAD: usize = 6;
const LIMBS: usize = 21;
/// `D_80A343B0`: the focus on the head's limb.
const D_80A343B0: Vec3 = Vec3::new(600.0, 700.0, 0.0);

/// `sCylinderInit`: hit by Player (0x7A2); 20 by 60.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_07A2, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 60, y_shift: 0, pos: [0, 0, 0] },
};

/// `eyeTextures`.
const EYE_TEXTURES: [&str; 3] = ["gGerudoPurpleEyeOpenTex", "gGerudoPurpleEyeHalfTex", "gGerudoPurpleEyeClosedTex"];
const SEG_EYES: u8 = 0x08;
const SEG_SETUP: u8 = 0x0C;

/// The skeleton with eye `eye` on segment 8, after `Gfx_SetupDL_37Opa`.
pub fn bake_name(eye: usize) -> String {
    format!("En_Ge2/eye{eye}")
}

/// The meshes `EnGe2_Draw` draws: `gGerudoPurpleSkel` with each eye.
pub fn bakes() -> Vec<MeshBake> {
    (0..EYE_TEXTURES.len())
        .map(|eye| MeshBake {
            name: bake_name(eye),
            object: OBJECT.into(),
            segments: vec![(SEG_EYES, BakeSegment::Texture { file: OBJECT.into(), symbol: EYE_TEXTURES[eye].into() }), (SEG_SETUP, BakeSegment::Commands(crate::en_owl::setup_dl_37()))],
            prelude: vec![SEG_SETUP],
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
        })
        .collect()
}

/// `sActionFuncs` by `EnGe2Action`, then the card giver's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Walk,
    AboutTurn,
    TurnPlayerSpotted,
    KnockedOut,
    CaptureTurn,
    CaptureCharge,
    CaptureClose,
    Stand,
    WaitLookAtPlayer,
    SetActionAfterTalk,
    WaitTillCardGiven,
    GiveCard,
    ForceTalk,
}

/// `actor.update`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Update {
    /// `EnGe2_Update`: on guard.
    Guard,
    /// `EnGe2_UpdateFriendly`.
    Friendly,
    /// `EnGe2_UpdateAfterTalk`.
    AfterTalk,
    /// `EnGe2_UpdateStunned`.
    Stunned,
}

const ANIMATIONS: [&str; 4] = ["gGerudoPurpleWalkingAnim", "gGerudoPurpleLookingAboutAnim", "gGerudoPurpleFallingToGroundAnim", "gGerudoPurpleChargingAnim"];

/// `sAnimations`, `sAnimModes`: an action's animation (its index in `ANIMATIONS`) and mode.
fn animation_of(action: Action) -> (usize, u8) {
    match action {
        Action::Walk => (0, ANIMMODE_LOOP),
        Action::AboutTurn => (1, ANIMMODE_ONCE),
        Action::KnockedOut => (2, ANIMMODE_ONCE),
        Action::CaptureCharge => (3, ANIMMODE_LOOP),
        Action::WaitLookAtPlayer => (1, ANIMMODE_ONCE),
        _ => (1, ANIMMODE_LOOP),
    }
}

/// `ABS` of an s16 in an expression (an `int`: -0x8000 is 0x8000).
fn abs_i(v: i16) -> i32 {
    (v as i32).abs()
}

// shared: Message_CloseTextbox
/// `Message_CloseTextbox` (`z_message.c`), as the other modules write it inline.
fn message_close_textbox(play: &mut PlayState) {
    play.with_msg(|m, f| m.close_textbox(f.audio));
}

// shared: func_8002DDE4
/// `func_8002DDE4`: Link makes a noise (`PLAYER_STATE2_3`: running, rolling, landing).
fn func_8002dde4(play: &PlayState) -> bool {
    play.player.and_then(|h| play.actors.downcast::<Player>(h)).is_some_and(|p| p.state2 & STATE2_3 != 0)
}

pub struct EnGe2 {
    pub actor: Actor,
    pub collider: ColliderCylinder,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    anims: Vec<Anim>,
    pub eye_index: i16,
    pub blink_timer: i16,
    pub head_rot: [i16; 3],
    /// `unk_2EE`: the torso's turn (never drawn).
    pub unk_2ee: [i16; 3],
    pub state_flags: u16,
    pub walk_direction: i16,
    pub yaw_towards_player: i16,
    pub y_detect_range: f32,
    pub walk_duration: u16,
    pub walk_timer: u16,
    pub timer: u8,
    pub player_spotted_param: u8,
    pub action: Action,
    pub update: Update,
}

impl EnGe2 {
    pub fn ty(&self) -> i16 {
        TYPE.get(self.actor.params)
    }

    /// `EnGe2_ChangeAction`.
    pub fn change_action(&mut self, action: Action) {
        self.action = action;
        let (anim, mode) = animation_of(action);
        let a = self.anims[anim].clone();
        let last = a.last_frame();
        self.skel.change(a, 1.0, 0.0, last, mode, -8.0);
        self.state_flags &= !GE2_STATE_ANIMCOMPLETE;
    }

    /// `EnGe2_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().and_then(|a| {
            (|| -> anyhow::Result<_> { Ok((a.skeleton(OBJECT, SKEL)?, ANIMATIONS.iter().map(|n| a.animation(OBJECT, n)).collect::<anyhow::Result<Vec<_>>>()?)) })()
                .map_err(|e| log::error!("En_Ge2: {e:#}"))
                .ok()
        });
        let Some((skeleton, anims)) = loaded else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        actor.shape_init(0.0, ShadowDraw::Circle, 36.0);
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.scale = Vec3::splat(0.01);
        actor.culling_volume_distance = if play.scene_id == SCENE_GERUDO_VALLEY { 1000.0 } else { 1200.0 };
        let y_detect_range = (Y_DETECT_RANGE.get(actor.world_rot.z) as i32 + 1) as f32 * 40.0;
        actor.world_rot.z = 0;
        actor.shape_rot.z = 0;
        actor.min_velocity_y = -4.0;
        actor.gravity = -1.0;
        // SkelAnime_InitFlex(.., &gGerudoPurpleSkel, NULL, .., 22).
        let skel = SkelAnimeStd::init_flex(LIMBS, Some(anims[0].clone()));
        let mut this = EnGe2 {
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            skel,
            skeleton,
            anims,
            eye_index: 0,
            blink_timer: 0,
            head_rot: [0; 3],
            unk_2ee: [0; 3],
            state_flags: 0,
            walk_direction: actor.world_rot.y,
            yaw_towards_player: 0,
            y_detect_range,
            walk_duration: (WALK_DURATION.get(actor.params) as i32 * 10) as u16,
            walk_timer: 0,
            timer: 0,
            player_spotted_param: 0,
            action: Action::Walk,
            update: Update::Guard,
            actor,
        };
        match this.ty() {
            GE2_TYPE_GERUDO_CARD_GIVER => {
                this.change_action(Action::WaitLookAtPlayer);
                this.update = Update::AfterTalk;
                this.action = Action::ForceTalk;
                this.actor.target_mode = ATTENTION_RANGE_6;
            }
            ty => {
                if ty != GE2_TYPE_PATROLLING && ty != GE2_TYPE_STATIONARY {
                    log::error!("En_Ge2: type {ty} (the C asserts)");
                }
                this.change_action(if ty == GE2_TYPE_STATIONARY { Action::Stand } else { Action::Walk });
                if carpenters_all_rescued(play) {
                    this.befriend();
                }
            }
        }
        this.state_flags = 0;
        Box::new(this)
    }

    fn befriend(&mut self) {
        self.update = Update::Friendly;
        self.actor.target_mode = ATTENTION_RANGE_6;
    }

    /// `250.0f * visionScale`: how far she notices him.
    fn vision(play: &PlayState) -> f32 {
        250.0 * if play.save.is_day() { 1.5 } else { 0.75 }
    }

    /// `Ge2_DetectPlayerInAction`: 2 beside her, 1 heard, 0 not noticed.
    fn detect_player_in_action(&self, play: &PlayState) -> u8 {
        if Self::vision(play) < self.actor.xz_dist_to_player {
            0
        } else if self.actor.xz_dist_to_player < 50.0 {
            2
        } else {
            func_8002dde4(play) as u8
        }
    }

    /// `Ge2_DetectPlayerInUpdate`: seen.
    fn detect_player_in_update(&self, play: &PlayState) -> bool {
        if Self::vision(play) < self.actor.xz_dist_to_player || self.y_detect_range < self.actor.y_dist_to_player.abs() {
            return false;
        }
        if abs_i(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y)) > 0x2000 {
            return false;
        }
        let Some(head) = play.player.and_then(|h| play.actors.get(h)).and_then(|p| p.as_player()).map(|p| p.body_part(PLAYER_BODYPART_HEAD)) else { return false };
        // BgCheck_AnyLineTest1(.., false).
        play.col.any_line_test3(self.actor.focus_pos, head, true, true, true, false).is_none()
    }

    /// `EnGe2_CaptureClose`.
    fn capture_close(&mut self, play: &mut PlayState) {
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            send_captured_player(play);
        }
    }

    fn turn_world_to(&mut self, yaw: i16, step: i16, min_step: i16) {
        smooth_step_to_s(&mut self.actor.world_rot.y, yaw, 2, step, min_step);
    }

    /// `EnGe2_CaptureCharge`.
    fn capture_charge(&mut self, play: &mut PlayState) {
        self.turn_world_to(self.actor.yaw_towards_player, 0x400, 0x100);
        self.actor.shape_rot.y = self.actor.world_rot.y;
        if self.actor.xz_dist_to_player < 50.0 {
            self.change_action(Action::CaptureClose);
            self.actor.speed_xz = 0.0;
        }
        // (The rest is EnGe2_CaptureClose's code.)
        self.capture_close(play);
    }

    /// `EnGe2_CaptureTurn`.
    fn capture_turn(&mut self) {
        self.turn_world_to(self.actor.yaw_towards_player, 0x400, 0x100);
        self.actor.shape_rot.y = self.actor.world_rot.y;
        if self.actor.world_rot.y == self.actor.yaw_towards_player {
            self.change_action(Action::CaptureCharge);
            self.timer = 50;
            self.actor.speed_xz = 4.0;
        }
    }

    /// `EnGe2_KnockedOut`: stars round her head once she's down.
    fn knocked_out(&mut self, play: &mut PlayState) {
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        if self.state_flags & GE2_STATE_ANIMCOMPLETE != 0 {
            // (play->state.frames: gameplayFrames here.)
            let angle = play.gameplay_frames.wrapping_mul(0x2800) as i16;
            let pos = self.actor.focus_pos + Vec3::new(cos_s(angle) * 5.0, 10.0, sin_s(angle) * 5.0);
            play.with_ss(|s| s.kirakira_spawn_dispersed(pos, Vec3::new(0.0, -0.05, 0.0), Vec3::new(0.0, -0.025, 0.0), [255, 255, 255, 0], [255, 150, 0, 0], 1000, 16));
        }
    }

    /// `EnGe2_TurnPlayerSpotted`.
    fn turn_player_spotted(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = 0.0;
        if self.state_flags & GE2_STATE_TALKED != 0 {
            self.state_flags &= !GE2_STATE_TALKED;
        } else {
            let player_spotted = self.detect_player_in_action(play);
            if player_spotted != 0 {
                self.timer = 100;
                self.yaw_towards_player = self.actor.yaw_towards_player;
                self.player_spotted_param = self.player_spotted_param.max(player_spotted);
            } else if self.actor.world_rot.y == self.yaw_towards_player {
                self.player_spotted_param = 0;
                self.change_action(Action::AboutTurn);
                return;
            }
        }
        match self.player_spotted_param {
            1 => self.turn_world_to(self.yaw_towards_player, 0x200, 0x100),
            2 => self.turn_world_to(self.yaw_towards_player, 0x600, 0x180),
            _ => {}
        }
        self.actor.shape_rot.y = self.actor.world_rot.y;
    }

    /// Noticed (`EnGe2_AboutTurn`, `EnGe2_Walk`).
    fn spotted(&mut self, player_spotted: u8) {
        self.change_action(Action::TurnPlayerSpotted);
        self.timer = 100;
        self.player_spotted_param = player_spotted;
        self.yaw_towards_player = self.actor.yaw_towards_player;
    }

    /// `EnGe2_AboutTurn`.
    fn about_turn(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = 0.0;
        let player_spotted = self.detect_player_in_action(play);
        if player_spotted != 0 {
            self.spotted(player_spotted);
        } else if self.state_flags & GE2_STATE_ANIMCOMPLETE != 0 {
            self.turn_world_to(self.walk_direction, 0x400, 0x200);
            self.actor.shape_rot.y = self.actor.world_rot.y;
        }
        if self.actor.shape_rot.y == self.walk_direction {
            self.change_action(Action::Walk);
        }
    }

    /// `EnGe2_Walk`.
    fn walk(&mut self, play: &mut PlayState) {
        let player_spotted = self.detect_player_in_action(play);
        if player_spotted != 0 {
            self.actor.speed_xz = 0.0;
            self.spotted(player_spotted);
        } else if self.walk_timer >= self.walk_duration {
            self.walk_timer = 0;
            self.walk_direction = self.walk_direction.wrapping_add(-0x8000);
            self.change_action(Action::AboutTurn);
            self.actor.speed_xz = 0.0;
        } else {
            self.walk_timer += 1;
            self.actor.speed_xz = 2.0;
        }
    }

    /// `EnGe2_LookAtPlayer`.
    fn look_at_player(&mut self, play: &PlayState) {
        if abs_i(self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y)) <= 0x4300 && self.actor.xz_dist_to_player < 200.0 {
            let focus = self.actor.focus_pos;
            actor_track_player(play, &mut self.actor, &mut self.head_rot, &mut self.unk_2ee, focus);
        } else {
            smooth_step_to_s(&mut self.head_rot[0], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.head_rot[1], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.unk_2ee[0], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.unk_2ee[1], 0, 6, 6200, 100);
        }
    }

    /// `EnGe2_SetActionAfterTalk`.
    fn set_action_after_talk(&mut self, play: &mut PlayState) {
        if textbox_is_closing(play) {
            match self.ty() {
                GE2_TYPE_PATROLLING => self.change_action(Action::AboutTurn),
                GE2_TYPE_STATIONARY => self.change_action(Action::Stand),
                GE2_TYPE_GERUDO_CARD_GIVER => self.action = Action::WaitLookAtPlayer,
                _ => {}
            }
            self.update = Update::Friendly;
            self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
        }
        turn_to_face_player(play, &mut self.actor, &mut self.head_rot, &mut self.unk_2ee);
    }

    /// `EnGe2_WaitTillCardGiven`.
    fn wait_till_card_given(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.actor.parent = None;
            self.action = Action::SetActionAfterTalk;
        } else {
            offer_get_item_range(play, &self.actor, GI_GERUDOS_CARD, 10000.0, 50.0);
        }
    }

    /// `EnGe2_GiveCard`.
    fn give_card(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_EVENT && play.message_should_advance() {
            message_close_textbox(play);
            self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
            self.action = Action::WaitTillCardGiven;
            offer_get_item_range(play, &self.actor, GI_GERUDOS_CARD, 10000.0, 50.0);
        }
    }

    /// `EnGe2_ForceTalk`.
    fn force_talk(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.action = Action::GiveCard;
        } else {
            self.actor.text_id = 0x6004;
            self.actor.flags |= ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
            let a = self.actor.clone();
            offer_talk_range(play, &a, 300.0, 300.0, EXCH_ITEM_NONE);
        }
        self.look_at_player(play);
    }

    /// `EnGe2_SetupCapturePlayer`.
    fn setup_capture_player(&mut self, play: &mut PlayState) {
        self.state_flags |= GE2_STATE_CAPTURING;
        self.actor.speed_xz = 0.0;
        self.change_action(Action::CaptureTurn);
        play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_95);
        play.audio.play_sfx_centered(NA_SE_SY_FOUND);
        play.start_textbox(0x6000, play.cur_actor);
    }

    fn update_collider(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.actor.update_bg_check_info(&play.col, 40.0, 25.0, 40.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
    }

    /// `EnGe2_MaintainColliderAndSetAnimState`.
    fn maintain_collider_and_set_anim_state(&mut self, play: &mut PlayState) {
        self.update_collider(play);
        if self.state_flags & GE2_STATE_ANIMCOMPLETE == 0 && self.skel.update() {
            self.state_flags |= GE2_STATE_ANIMCOMPLETE;
        }
    }

    /// `EnGe2_MoveAndBlink`.
    fn move_and_blink(&mut self, play: &mut PlayState) {
        self.actor.move_forward();
        blink(play, &mut self.blink_timer, &mut self.eye_index);
    }

    /// Hit: down for good.
    fn knock_out(&mut self, play: &mut PlayState) {
        self.change_action(Action::KnockedOut);
        self.timer = 100;
        self.state_flags |= GE2_STATE_KO;
        self.actor.speed_xz = 0.0;
        audio_play_actor_sfx2(play, NA_SE_VO_SK_CRASH);
    }

    /// Whether what hit her is the hookshot (`acHitElem->atDmgInfo.dmgFlags & DMG_HOOKSHOT`).
    fn hit_by_hookshot(&self) -> bool {
        self.collider.info.ac_hit_elem.is_some_and(|h| h.at_dmg_info.dmg_flags & DMG_HOOKSHOT != 0)
    }

    /// `EnGe2_Update`.
    fn update_guard(&mut self, play: &mut PlayState) {
        self.maintain_collider_and_set_anim_state(play);
        if self.state_flags & (GE2_STATE_KO | GE2_STATE_CAPTURING) != 0 {
            self.run_action(play);
        } else if self.collider.base.ac_flags & AC_HIT != 0 {
            if self.hit_by_hookshot() {
                // @bug (game): the duration's kept in a byte: 400 is 144 frames.
                self.actor.set_color_filter(COLORFILTER_COLORFLAG_BLUE, 120, COLORFILTER_BUFFLAG_OPA, 400);
                self.update = Update::Stunned;
                return;
            }
            self.knock_out(play);
        } else {
            self.run_action(play);
            if self.detect_player_in_update(play) {
                self.setup_capture_player(play);
            }
            if self.ty() == GE2_TYPE_STATIONARY && self.actor.xz_dist_to_player < 100.0 {
                self.setup_capture_player(play);
            }
        }
        if self.state_flags & GE2_STATE_KO == 0 && matches!(self.ty(), GE2_TYPE_PATROLLING | GE2_TYPE_STATIONARY) {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        self.move_and_blink(play);
        if carpenters_all_rescued(play) && self.state_flags & GE2_STATE_KO == 0 {
            self.befriend();
        }
    }

    /// `EnGe2_UpdateFriendly`.
    fn update_friendly(&mut self, play: &mut PlayState) {
        self.maintain_collider_and_set_anim_state(play);
        self.run_action(play);
        if process_talk_request(&mut self.actor) {
            if self.ty() == GE2_TYPE_PATROLLING {
                self.actor.speed_xz = 0.0;
                self.change_action(Action::WaitLookAtPlayer);
            }
            self.action = Action::SetActionAfterTalk;
            self.update = Update::AfterTalk;
        } else {
            self.actor.text_id = 0x6005;
            if self.actor.xz_dist_to_player < 100.0 {
                let a = self.actor.clone();
                offer_talk(play, &a, 100.0);
            }
        }
        self.move_and_blink(play);
    }

    /// `EnGe2_UpdateStunned`.
    fn update_stunned(&mut self, play: &mut PlayState) {
        self.update_collider(play);
        if self.collider.base.ac_flags & AC_HIT != 0 && !self.hit_by_hookshot() {
            self.actor.color_filter_timer = 0;
            self.knock_out(play);
        }
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        if carpenters_all_rescued(play) {
            self.befriend();
            self.actor.color_filter_timer = 0;
        } else if self.actor.color_filter_timer == 0 {
            self.update = Update::Guard;
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Walk => self.walk(play),
            Action::AboutTurn => self.about_turn(play),
            Action::TurnPlayerSpotted => self.turn_player_spotted(play),
            Action::KnockedOut => self.knocked_out(play),
            Action::CaptureTurn => self.capture_turn(),
            Action::CaptureCharge => self.capture_charge(play),
            Action::CaptureClose => self.capture_close(play),
            // EnGe2_Stand.
            Action::Stand => self.turn_world_to(self.walk_direction, 0x400, 0x200),
            Action::WaitLookAtPlayer => self.look_at_player(play),
            Action::SetActionAfterTalk => self.set_action_after_talk(play),
            Action::WaitTillCardGiven => self.wait_till_card_given(play),
            Action::GiveCard => self.give_card(play),
            Action::ForceTalk => self.force_talk(play),
        }
    }

    /// `EnGe2_OverrideLimbDraw`.
    fn override_limb(limb: usize, rot: &mut [i16; 3], head_rot: [i16; 3]) {
        if limb == LIMB_NECK {
            rot[0] = rot[0].wrapping_add(head_rot[1]);
            rot[2] = rot[2].wrapping_add(head_rot[0]);
        }
    }
}

impl ActorImpl for EnGe2 {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    fn update(&mut self, play: &mut PlayState) {
        match self.update {
            Update::Guard => self.update_guard(play),
            Update::Friendly => self.update_friendly(play),
            Update::AfterTalk => {
                self.state_flags |= GE2_STATE_TALKED;
                self.maintain_collider_and_set_anim_state(play);
                self.run_action(play);
                self.move_and_blink(play);
            }
            Update::Stunned => self.update_stunned(play),
        }
    }

    /// `EnGe2_PostLimbDraw`: the focus on her head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let m = actor_draw_matrix(&RenderState::of(&self.actor));
        let head_rot = self.head_rot;
        let bones = draw_opa_pose(
            &self.skeleton,
            &self.skel.joint_table,
            |limb, _, rot| {
                Self::override_limb(limb, rot, head_rot);
                LimbDraw::Default(Mat4::IDENTITY)
            },
            |_, _| {},
        );
        if let Some(head) = bones.get(LIMB_HEAD - 1) {
            self.actor.focus_pos = (m * *head).transform_point3(D_80A343B0);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = self.head_rot.to_vec();
        rs.switches = vec![self.eye_index as u32];
        rs
    }

    /// `EnGe2_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let (&[x, y, z], &[eye]) = (rs.angles.as_slice(), rs.switches.as_slice()) else { return };
        let bones = self.skeleton.pose_override(&joints.rot, |limb, _, rot| {
            Self::override_limb(limb, rot, [x, y, z]);
            Mat4::IDENTITY
        });
        let eye = (eye as usize).min(EYE_TEXTURES.len() - 1);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(eye))), transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }

    /// `EnGe2_Destroy`: `Collider_DestroyCylinder`.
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
