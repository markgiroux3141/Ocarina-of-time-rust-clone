//! `En_Zl1` (`ovl_En_Zl1/z_en_zl1.c`): Princess Zelda as a child at the courtyard's window, an older version
//! of `En_Zl4`: no layer the game plays places her, only the courtyard's cutscene layers 5 and 6
//! (`gZeldasCourtyardLullabyCs`, `gZeldasCourtyardLullabyUnusedCs`).
//!
//! - **On a cutscene layer** (`func_80B4BC78`): along the cues of channel 0, by its animation: 7
//!   (`_12B04`), 8 (`_12118`), 9 (`_10B38`, then `_11348` over and over), her root's motion added.
//! - **The meeting** (`func_80B4B010`, `func_80B4B240`): spoken to, a camera of her own, white over the
//!   screen, `NA_BGM_APPEAR`; as she's turned round 0x702E, 0x702F (the stone? yes `_13F10`, 0x7032; no
//!   0x7031, 0x7030 again), 0x7032 (a secret? yes; no 0x7034, 0x7033 again), then
//!   `gTriforceCreationStartCs` (`func_80B4B8B4`, as on a cutscene layer) and 0x7039 (`func_80B4BBC4`): 0x703B,
//!   or 0x703A again; Zelda's Letter, `EVENTCHKINF_OBTAINED_ZELDAS_LETTER` (`func_80B4BF2C`), and 0x703C from
//!   then on.
//! - **Later** (`func_80B4AF18`): 0x703C with the letter, 0x703D with the Forest's stone (0x09) and one of
//!   the others' (0x25, 0x37); gone with all three.
//!
//! @bug (game) The meeting can't be finished with the game's texts, rewritten for `En_Zl4`: 0x702F and 0x7032
//! end in an event where she waits for a choice, and `gTriforceCreationStartCs`'s own text, ending so too,
//! starts over for ever (`CutsceneCmd_Text`).
//!
//! The whole overlay is ported but what it never reads (`z_en_zl1_camera_data.inc.c`'s cameras). Drawn as
//! `En_Zl4` is: limbs 3 to 6 not (`EnZl1_OverrideLimbDraw`), her head and torso on Link, eyes and mouth
//! swapped in.
//!
//! Params: read by nothing (-1 in the data; what she does is the scene layer's and the flags').
//! Flags: reads EVENTCHKINF_09, _25 and _37 (the Spiritual Stones) and EVENTCHKINF_OBTAINED_ZELDAS_LETTER at
//! init; sets the last with the letter.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawImage, DrawParams, MeshKey, SourceImage};
use eng_math::smooth_step_to_s;
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, ACTOR_FLAG_TALK, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile, player_play_sfx};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::NA_SE_VO_LI_SURPRISE_KID;
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_FREE0, CAM_STAT_ACTIVE, CAM_STAT_WAIT};
use oot_game::collision_check::*;
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::event_chk_inf;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::message::{MSGMODE_TEXT_CLOSING, TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_EVENT};
use oot_game::npc::{actor_track_player, offer_talk_default, process_talk_request, textbox_is_closing};
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::*;

use crate::bg_mori::{actor_base, player_pos};
use crate::boss_va::{EVENTCHKINF_37, set_fill_screen, set_screen_fill_color};
use crate::en_zl4::{EVENTCHKINF_OBTAINED_ZELDAS_LETTER, GI_ZELDAS_LETTER, HUD_VISIBILITY_ALL, HUD_VISIBILITY_NOTHING_ALT, NA_BGM_APPEAR, PLAYER_CSACTION_1, PLAYER_CSACTION_7, start_talking_without_text};

/// `ACTOR_EN_ZL1` (`actor_table.h`: 0x0029).
pub const ACTOR_EN_ZL1: i16 = 0x0029;
pub const OBJECT: &str = "object_zl1";
const SKEL: &str = "gChildZelda1Skel";
/// `EVENTCHKINF_09`, `_25` (`save.h`).
pub const EVENTCHKINF_09: u16 = 0x09;
pub const EVENTCHKINF_25: u16 = 0x25;
/// `ATTENTION_RANGE_0` (`actor.h`).
const ATTENTION_RANGE_0: u8 = 0;

/// `En_Zl1_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_ZL1,
    name: "En_Zl1",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `actor.params`: never read.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "nothing (-1 where the game places her)");

/// En_Zl1's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(event_chk_inf!(EVENTCHKINF_09)).reads().note("with another stone: 0x703D; with both: gone"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_25)).reads().note("the same"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_37)).reads().note("the same"),
        FlagUse::new(event_chk_inf!(EVENTCHKINF_OBTAINED_ZELDAS_LETTER)).reads().sets().note("the letter given: she only talks"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x703D).cond("with the Kokiri's Emerald and another stone").note("you finally found the Spiritual Stone"),
        TextLine::new(0x703C).cond("after Zelda's Letter").note("my attendant will guide you out"),
        TextLine::new(0x702E).cond("before Zelda's Letter").note("Who?!"),
        TextLine::new(0x702F).cond("before Zelda's Letter").note("who are you? how did you get past the guards?"),
        TextLine::new(0x7030).cond("after 0x7031").note("do you have it?"),
        TextLine::new(0x7031).cond("answered No (then the question again)").note("that's odd..."),
        TextLine::new(0x7032).cond("answered Yes").note("just as I thought!"),
        TextLine::new(0x7033).cond("after 0x7034").note("please keep this a secret"),
        TextLine::new(0x7034).cond("answered No (then the question again)").note("don't be a blabber-mouth!"),
        TextLine::new(0x7039).cond("after the Triforce's story").note("what happened? did he see you?"),
        TextLine::new(0x703A).cond("answered No (then the question again)").note("please!"),
        TextLine::new(0x703B).cond("answered Yes").note("thank you! (then the letter)"),
    ],
};

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT0, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK1,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: 0, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0, hit_backlash: 0, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 46, y_shift: 0, pos: [0; 3] },
};

/// Her eyes: open (`D_80B4E61C`'s 0), half closed (1 and 3), closed (2), then looking right and left
/// (`func_80B4AE18`'s, as she turns round).
const EYE_TEXTURES: [&str; 5] = ["gChildZelda1EyeOpenLookingUpRightTex", "gChildZelda1EyeHalf2Tex", "gChildZelda1EyeClosedTex", "gChildZelda1EyeOpenLookingRightTex", "gChildZelda1EyeOpenLookingLeftTex"];
/// `D_80B4E61C`, in those.
const BLINK: [u8; 4] = [0, 1, 2, 1];
/// `D_80B4E62C`: her mouth, the only one.
const MOUTH: &str = "gChildZelda1MouthNeutralTex";
/// The segments her eyes are bound to: a draw puts its own in the bake's place.
const SEG_RIGHT_EYE: u32 = 0x0800_0000;
const SEG_LEFT_EYE: u32 = 0x0900_0000;

/// The limbs `EnZl1_OverrideLimbDraw` turns (1-based).
const LIMB_TORSO: usize = 10;
const LIMB_HEAD: usize = 17;

/// Her skeleton's bake.
pub const BAKE: &str = "En_Zl1/skel";

/// `EnZl1_Draw`: her skeleton without limbs 3 to 6, each eye a texture of its own so a draw can tell them
/// apart.
pub fn bakes() -> Vec<MeshBake> {
    let tex = |s: &str| BakeSegment::Texture { file: OBJECT.into(), symbol: s.into() };
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(0x08, tex(EYE_TEXTURES[0])), (0x09, tex(EYE_TEXTURES[1])), (0x0A, tex(MOUTH))],
        prelude: Vec::new(),
        body: BakeBody::Skeleton {
            file: OBJECT.into(),
            symbol: SKEL.into(),
            limbs: (3u8..7).map(|l| LimbOverride { limb: l - 1, file: OBJECT.into(), symbol: String::new() }).collect(),
        },
    }]
}

// Her animations (`gChildZelda1Anim_12B88` is at 0x11B88).
const ANIM_00438: &str = "gChildZelda1Anim_00438";
const ANIM_10B38: &str = "gChildZelda1Anim_10B38";
const ANIM_11348: &str = "gChildZelda1Anim_11348";
const ANIM_116E4: &str = "gChildZelda1Anim_116E4";
const ANIM_12B88: &str = "gChildZelda1Anim_12B88";
const ANIM_12118: &str = "gChildZelda1Anim_12118";
const ANIM_12B04: &str = "gChildZelda1Anim_12B04";
const ANIM_132D8: &str = "gChildZelda1Anim_132D8";
const ANIM_138E0: &str = "gChildZelda1Anim_138E0";
const ANIM_13F10: &str = "gChildZelda1Anim_13F10";
const ANIM_143A8: &str = "gChildZelda1Anim_143A8";

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80B4AF18`: she only talks.
    Talk,
    /// `func_80B4B010`: till she's spoken to.
    Wait,
    /// `func_80B4B240`.
    Meet,
    /// `func_80B4B8B4`: `gTriforceCreationStartCs`.
    Story,
    /// `func_80B4BBC4`.
    StoryOver,
    /// `func_80B4BC78`: a cutscene layer.
    Cues,
    /// `func_80B4BF2C`: the letter.
    Letter,
}

pub struct EnZl1 {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    pub action: Action,
    pub collider: ColliderCylinder,
    /// The meeting's step, and the letter's.
    pub unk_1e2: i16,
    pub unk_1e4: i16,
    /// `func_80B4AF18`: she's talking; the cues': the last cue.
    pub unk_1e6: i16,
    pub sub_cam_id: i16,
    /// Her right and left eye (`unk_1F4`, `unk_1F8`), in `EYE_TEXTURES`.
    pub eyes: [u8; 2],
    /// Her blink's timer (`unk_1FC`).
    pub unk_1fc: i16,
    /// Her head's and her torso's turns.
    pub unk_200: [i16; 3],
    pub unk_206: [i16; 3],
    /// Root motion queued this frame (`func_80B4B874`).
    movement_queued: bool,
    eye_images: Vec<DrawImage>,
}

/// `Message_GetState(msgCtx) == state && Message_ShouldAdvance(play)`.
fn advanced(play: &mut PlayState, state: u8) -> bool {
    play.message_state() == state && play.message_should_advance()
}

impl EnZl1 {
    /// `EnZl1_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().ok_or_else(|| anyhow::anyhow!("no assets")).and_then(|assets| {
            let eyes = EYE_TEXTURES.iter().map(|s| assets.pack.texture(OBJECT, s).map(|t| DrawImage { width: t.width, height: t.height, rgba: t.rgba.clone().into() })).collect::<anyhow::Result<Vec<_>>>()?;
            Ok((assets.skeleton(OBJECT, SKEL)?, eyes))
        });
        let (skeleton, eye_images) = match loaded {
            Ok(x) => x,
            Err(e) => {
                log::error!("En_Zl1: {e:#}");
                actor.kill();
                return oot_game::spawn::Placeholder::init(actor, play);
            }
        };
        actor.scale = Vec3::splat(0.01);
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 24.0);
        actor.target_mode = ATTENTION_RANGE_0;
        let mut this = EnZl1 {
            skel: SkelAnimeStd::init_flex(skeleton.limbs.len(), None),
            skeleton,
            action: Action::Wait,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            unk_1e2: 0,
            unk_1e4: 0,
            unk_1e6: 0,
            sub_cam_id: 0,
            eyes: [0; 2],
            unk_1fc: 0,
            unk_200: [0; 3],
            unk_206: [0; 3],
            movement_queued: false,
            eye_images,
            actor,
        };
        this.change(play, ANIM_12118, ANIMMODE_LOOP, 0.0);
        let (forest, fire, water) = (play.save.get_event_chk_inf(EVENTCHKINF_09), play.save.get_event_chk_inf(EVENTCHKINF_25), play.save.get_event_chk_inf(EVENTCHKINF_37));
        if play.is_cutscene_layer() {
            this.change(play, ANIM_00438, ANIMMODE_LOOP, 0.0);
            this.action = Action::Cues;
        } else if forest && fire && water {
            this.actor.kill();
        } else if forest && (fire || water) {
            this.change(play, ANIM_00438, ANIMMODE_LOOP, 0.0);
            this.actor.text_id = 0x703D;
            this.action = Action::Talk;
        } else if play.save.get_event_chk_inf(EVENTCHKINF_OBTAINED_ZELDAS_LETTER) {
            this.change(play, ANIM_00438, ANIMMODE_LOOP, 0.0);
            this.actor.text_id = 0x703C;
            this.action = Action::Talk;
        } else {
            this.actor.text_id = 0xFFFF;
        }
        Box::new(this)
    }

    /// `Animation_Change(&skelAnime, anim, 1.0f, 0.0f, Animation_GetLastFrame(anim), mode, morph)`.
    fn change(&mut self, play: &PlayState, anim: &str, mode: u8, morph_frames: f32) {
        match play.assets.as_ref().map(|a| a.animation(OBJECT, anim)) {
            Some(Ok(a)) => {
                let last = a.last_frame();
                self.skel.change(a, 1.0, 0.0, last, mode, morph_frames);
            }
            Some(Err(e)) => log::error!("En_Zl1: {e:#}"),
            None => {}
        }
    }

    /// Her animation at its last frame (the C compares with the animation's own).
    fn at_last_frame(&self) -> bool {
        self.skel.animation.as_ref().is_some_and(|a| self.skel.cur_frame == a.last_frame())
    }

    /// `Actor_TrackPlayer`, her focus as it was drawn.
    fn track_player(&mut self, play: &PlayState) {
        let focus = self.actor.focus_pos;
        actor_track_player(play, &mut self.actor, &mut self.unk_200, &mut self.unk_206, focus);
    }

    /// `func_80B4AE18`: her eyes: aside as she turns round, else a blink every 30 to 39 frames.
    fn update_eyes(&mut self, play: &mut PlayState) {
        if self.skel.is(ANIM_10B38) && self.skel.cur_frame < 26.0 {
            self.eyes = [3, 4];
            self.unk_1fc = 2;
        } else {
            if self.unk_1fc != 0 {
                self.unk_1fc -= 1;
            }
            if self.unk_1fc == 0 {
                self.unk_1fc = play.rand.s16_offset(30, 10);
            }
            self.eyes = [BLINK[if self.unk_1fc < 4 { self.unk_1fc as usize } else { 0 }]; 2];
        }
    }

    fn set_oc(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    fn set_player_pos(play: &mut PlayState, pos: Vec3) {
        if let Some(a) = play.player.and_then(|h| play.actors.actor_mut(h)) {
            a.world_pos = pos;
        }
    }

    /// `func_80B4AF18`: her text, to Link on her floor or over it.
    fn talk(&mut self, play: &mut PlayState) {
        self.track_player(play);
        if self.unk_1e6 != 0 {
            if textbox_is_closing(play) {
                self.unk_1e6 = 0;
            }
        } else if process_talk_request(&mut self.actor) {
            self.unk_1e6 = 1;
        } else if self.actor.world_pos.y <= player_pos(play).y {
            offer_talk_default(play, &self.actor);
        }
        self.set_oc(play);
    }

    /// `func_80B4B010`: spoken to, from before her, she turns round.
    fn wait(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.change(play, ANIM_10B38, ANIMMODE_ONCE_INTERP, -10.0);
            let player = play.player;
            self.sub_cam_id = play.create_sub_camera();
            play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
            play.change_camera_status(self.sub_cam_id, CAM_STAT_ACTIVE);
            play.play_init_camera_data_using_player(self.sub_cam_id, player, CAM_SET_FREE0);
            set_screen_fill_color(play, [255, 255, 255, 24]);
            set_fill_screen(play, true);
            play.camera_set_at_eye(self.sub_cam_id, Vec3::new(-460.0, 118.0, 0.0), Vec3::new(-406.0, 110.0, 0.0));
            play.camera_set_fov(self.sub_cam_id, 30.0);
            play.letterbox.set_size_target(32);
            oot_game::interface::change_alpha(&mut play.save, HUD_VISIBILITY_NOTHING_ALT);
            if let Some(a) = player.and_then(|h| play.actors.actor_mut(h)) {
                a.world_pos = Vec3::new(-398.0, 84.0, 0.0);
                a.speed_xz = 0.0;
            }
            self.unk_1e2 = 0;
            self.action = Action::Meet;
            play.audio.play_fanfare(NA_BGM_APPEAR);
        } else {
            let rot_diff = (self.actor.yaw_towards_player as i32 - self.actor.shape_rot.y as i32).abs() as i16;
            if rot_diff < 0x238E && player_pos(play).y >= self.actor.world_pos.y {
                offer_talk_default(play, &self.actor);
            }
        }
    }

    /// The meeting's next words.
    fn say(&mut self, play: &mut PlayState, text_id: u16) {
        self.actor.text_id = text_id;
        play.continue_textbox(text_id);
    }

    /// `func_80B4B240`: the meeting.
    fn meet(&mut self, play: &mut PlayState) {
        let choice = play.msg_ctx.choice_index;
        let mut next: Option<(&str, u8)> = None;
        match self.unk_1e2 {
            0 => match self.skel.cur_frame as i16 {
                14 => self.unk_1e4 = 0,
                // (unk_1E4 is 0: she never waits.)
                15 => {
                    if self.unk_1e4 != 0 {
                        self.unk_1e4 -= 1;
                    }
                    if self.unk_1e4 != 0 {
                        self.skel.cur_frame = 15.0;
                    }
                }
                64 => {
                    next = Some((ANIM_11348, ANIMMODE_LOOP));
                    self.actor.text_id = 0x702E;
                    play.start_textbox(0x702E, None);
                    self.unk_1e2 += 1;
                }
                _ => {}
            },
            1 => {
                if advanced(play, TEXT_STATE_EVENT) {
                    set_fill_screen(play, false);
                    play.camera_set_at_eye(self.sub_cam_id, Vec3::new(-427.0, 108.0, 26.0), Vec3::new(-340.0, 108.0, 98.0));
                    play.camera_set_fov(self.sub_cam_id, 25.0);
                    Self::set_player_pos(play, Vec3::new(-434.0, 84.0, 0.0));
                    self.say(play, 0x702F);
                    self.unk_1e2 += 1;
                }
            }
            2 => {
                if advanced(play, TEXT_STATE_CHOICE) {
                    if choice == 0 {
                        next = Some((ANIM_13F10, ANIMMODE_ONCE));
                        self.unk_1e2 += 1;
                    } else {
                        next = Some((ANIM_116E4, ANIMMODE_ONCE));
                        self.unk_1e2 = 6;
                    }
                }
            }
            // (From 8 she plays _138E0: the frame is compared with _13F10's last.)
            3 => {
                let last = play.assets.as_ref().and_then(|a| a.animation(OBJECT, ANIM_13F10).ok()).map(|a| a.last_frame());
                if last == Some(self.skel.cur_frame) {
                    next = Some((ANIM_143A8, ANIMMODE_LOOP));
                    self.say(play, 0x7032);
                    self.unk_1e2 += 1;
                }
            }
            4 => {
                if advanced(play, TEXT_STATE_CHOICE) {
                    if choice == 0 {
                        next = Some((ANIM_132D8, ANIMMODE_ONCE));
                        self.unk_1e2 = 9;
                    } else {
                        self.say(play, 0x7034);
                        self.unk_1e2 += 1;
                    }
                }
            }
            5 => {
                if advanced(play, TEXT_STATE_EVENT) {
                    self.say(play, 0x7033);
                    self.unk_1e2 -= 1;
                }
            }
            6 => {
                if self.at_last_frame() {
                    next = Some((ANIM_12B88, ANIMMODE_LOOP));
                    self.say(play, 0x7031);
                    self.unk_1e2 += 1;
                }
            }
            7 => {
                if advanced(play, TEXT_STATE_EVENT) {
                    self.say(play, 0x7030);
                    self.unk_1e2 += 1;
                }
            }
            8 => {
                if advanced(play, TEXT_STATE_CHOICE) {
                    if choice == 0 {
                        next = Some((ANIM_138E0, ANIMMODE_ONCE));
                        self.unk_1e2 = 3;
                    } else {
                        self.say(play, 0x7031);
                        self.unk_1e2 -= 1;
                    }
                }
            }
            9 => {
                if self.at_last_frame() {
                    next = Some((ANIM_00438, ANIMMODE_LOOP));
                    play.cs_ctx.segment = play.cutscene_script("gTriforceCreationStartCs");
                    play.save.cutscene_trigger = 1;
                    self.action = Action::Story;
                    self.unk_1e2 += 1;
                }
            }
            _ => {}
        }
        if let Some((anim, mode)) = next {
            self.change(play, anim, mode, -10.0);
        }
        self.track_player(play);
    }

    /// `func_80B4B8B4`'s and `func_80B4BC78`'s cue: her animation by it, and her velocity (never
    /// applied: neither calls `Actor_UpdatePos`).
    fn do_cue(&mut self, play: &PlayState, cue: &CsCmdActorCue) {
        let (start, end) = (cue.start_pos.as_vec3(), cue.end_pos.as_vec3());
        if self.unk_1e6 == 0 {
            self.actor.home_pos = start;
            self.actor.world_pos = start;
        }
        if self.unk_1e6 != cue.action as i16 {
            // spB0, spA4 (NULL for the others, which no script has).
            match cue.action {
                7 => self.change(play, ANIM_12B04, ANIMMODE_ONCE, -10.0),
                8 => self.change(play, ANIM_12118, ANIMMODE_LOOP, -10.0),
                9 => self.change(play, ANIM_10B38, ANIMMODE_ONCE, -10.0),
                id => log::warn!("En_Zl1: cue {id} has no animation"),
            }
            self.unk_1e6 = cue.action as i16;
        }
        self.actor.velocity = Vec3::ZERO;
        if play.cs_ctx.frames < cue.end_frame {
            let duration = (cue.end_frame as i32 - cue.start_frame as i32) as f32;
            self.actor.velocity = (end - start) / duration;
            self.actor.velocity.y = (self.actor.velocity.y + self.actor.gravity).max(self.actor.min_velocity_y);
        }
    }

    /// `func_80B4B874`: her root's motion queued.
    fn queue_movement(&mut self) {
        self.skel.movement_flags |= ANIM_FLAG_UPDATE_XZ;
        self.movement_queued = true;
    }

    /// `func_80B4B8B4`: the Triforce's story, till its script's over.
    fn story(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.queue_movement();
        if play.cs_ctx.state == CS_STATE_IDLE {
            self.action = Action::StoryOver;
            return;
        }
        if let Some(cue) = play.cs_ctx.npc_actions[0] {
            self.do_cue(play, &cue);
            self.track_player(play);
            play.camera_set_at_eye(self.sub_cam_id, Vec3::new(-421.0, 143.0, -5.0), Vec3::new(-512.0, 105.0, -4.0));
            play.camera_set_fov(self.sub_cam_id, 70.0);
        }
    }

    /// `func_80B4BBC4`: the story over: did he see you?
    fn story_over(&mut self, play: &mut PlayState) {
        self.change(play, ANIM_00438, ANIMMODE_LOOP, 0.0);
        play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_1);
        if let Some(h) = play.player {
            player_play_sfx(play, h, NA_SE_VO_LI_SURPRISE_KID);
        }
        self.actor.text_id = 0x7039;
        play.start_textbox(0x7039, None);
        self.unk_1e2 = 0;
        self.action = Action::Letter;
    }

    /// `func_80B4BC78`: a cutscene layer's cues.
    fn cues(&mut self, play: &mut PlayState) {
        if self.skel.update() && self.skel.is(ANIM_10B38) {
            self.change(play, ANIM_11348, ANIMMODE_LOOP, -10.0);
        }
        self.queue_movement();
        if let Some(cue) = play.cs_ctx.npc_actions[0] {
            self.do_cue(play, &cue);
        }
    }

    fn offer_letter(&self, play: &mut PlayState) {
        offer_get_item_range(play, &self.actor, GI_ZELDAS_LETTER, 120.0, 10.0);
    }

    /// `func_80B4BF2C`: Zelda's Letter, then her talk.
    fn letter(&mut self, play: &mut PlayState) {
        match self.unk_1e2 {
            0 => {
                if advanced(play, TEXT_STATE_CHOICE) {
                    if play.msg_ctx.choice_index == 0 {
                        self.say(play, 0x703B);
                        self.unk_1e2 += 1;
                    } else {
                        self.say(play, 0x703A);
                        self.unk_1e2 = 0;
                    }
                }
            }
            1 | 2 => {
                if self.unk_1e2 == 1 && advanced(play, TEXT_STATE_EVENT) {
                    self.actor.text_id = 0xFFFF;
                    start_talking_without_text(&mut self.actor, play);
                    self.offer_letter(play);
                    play.msg_ctx.msg_mode = MSGMODE_TEXT_CLOSING;
                    play.msg_ctx.state_timer = 4;
                    self.unk_1e2 += 1;
                }
                // (On into case 2.)
                if self.unk_1e2 == 2 {
                    if actor_has_parent(&self.actor) {
                        play.copy_camera(CAM_ID_MAIN, self.sub_cam_id);
                        play.change_camera_status(CAM_ID_MAIN, CAM_STAT_ACTIVE);
                        play.clear_camera(self.sub_cam_id);
                        self.actor.parent = None;
                        self.unk_1e2 += 1;
                    } else {
                        self.offer_letter(play);
                    }
                }
            }
            3 => {
                if advanced(play, TEXT_STATE_DONE) {
                    self.say(play, 0x703C);
                    play.save.set_event_chk_inf(EVENTCHKINF_OBTAINED_ZELDAS_LETTER);
                    self.unk_1e2 = 6;
                }
            }
            4 => {
                if player_pos(play).y >= self.actor.world_pos.y {
                    if process_talk_request(&mut self.actor) {
                        self.unk_1e2 += 1;
                    } else {
                        offer_talk_default(play, &self.actor);
                    }
                }
            }
            5 => {
                if textbox_is_closing(play) {
                    self.unk_1e2 -= 1;
                }
            }
            6 => {
                if textbox_is_closing(play) {
                    play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_7);
                    oot_game::interface::change_alpha(&mut play.save, HUD_VISIBILITY_ALL);
                    self.actor.flags &= !ACTOR_FLAG_TALK;
                    self.unk_1e2 = 4;
                }
            }
            _ => {}
        }
        self.track_player(play);
    }

    /// Her skeleton posed as `EnZl1_OverrideLimbDraw` turns it: her head and her torso.
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], head: [i16; 3], torso: [i16; 3]) -> Vec<Mat4> {
        skeleton.pose_override(joints, |limb, _pos, rot| {
            let add = match limb {
                LIMB_HEAD => [head[1], head[2], head[0]],
                LIMB_TORSO => [torso[1], torso[0], torso[2]],
                _ => [0; 3],
            };
            for (r, a) in rot.iter_mut().zip(add) {
                *r = r.wrapping_add(a);
            }
            Mat4::IDENTITY
        })
    }
}

impl ActorImpl for EnZl1 {
    actor_base!();

    /// `EnZl1_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if !matches!(self.action, Action::Story | Action::Cues) {
            self.skel.update();
        }
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        match self.action {
            Action::Talk => self.talk(play),
            Action::Wait => self.wait(play),
            Action::Meet => self.meet(play),
            Action::Story => self.story(play),
            Action::StoryOver => self.story_over(play),
            Action::Cues => self.cues(play),
            Action::Letter => self.letter(play),
        }
        // (func_80B4AF18 has set it already: twice a frame, as the C.)
        if self.action != Action::Story {
            self.set_oc(play);
        }
        let world = self.actor.world_rot;
        smooth_step_to_s(&mut self.actor.shape_rot.x, world.x, 10, 1000, 1);
        smooth_step_to_s(&mut self.actor.shape_rot.y, world.y, 10, 1000, 1);
        smooth_step_to_s(&mut self.actor.shape_rot.z, world.z, 10, 1000, 1);
        self.update_eyes(play);
    }

    /// `AnimTask_ActorMovement` for her queued move.
    fn animation_update(&mut self) {
        if std::mem::take(&mut self.movement_queued) {
            let diff = self.skel.update_translation(self.actor.shape_rot.y);
            self.actor.world_pos += diff * self.actor.scale;
        }
    }

    /// `EnZl1_PostLimbDraw`: her focus at her head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let bones = Self::pose(&self.skeleton, &self.skel.joint_table, self.unk_200, self.unk_206);
        if let Some(head) = bones.get(LIMB_HEAD - 1) {
            self.actor.focus_pos = (actor_draw_matrix(&RenderState::of(&self.actor)) * *head).transform_point3(Vec3::ZERO);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = self.unk_200.into_iter().chain(self.unk_206).collect();
        rs.switches = self.eyes.map(u32::from).to_vec();
        rs
    }

    /// `EnZl1_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), &[hx, hy, hz, tx, ty, tz], &[right, left]) = (&rs.joints, &rs.angles[..], &rs.switches[..]) else { return };
        let bones = Self::pose(&self.skeleton, &joints.rot, [hx, hy, hz], [tx, ty, tz]);
        let eye = |source: u32, i: u32| SourceImage { source, image: self.eye_images[(i as usize).min(EYE_TEXTURES.len() - 1)].clone() };
        out.opa.push(DrawCmd {
            mesh: MeshKey::named(keys::bake(BAKE)),
            transform: actor_draw_matrix(rs),
            bones,
            params: DrawParams { texture_images: vec![eye(SEG_RIGHT_EYE, right), eye(SEG_LEFT_EYE, left)], ..Default::default() },
        });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
