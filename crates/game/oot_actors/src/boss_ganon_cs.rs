//! `Boss_Ganon`'s two cutscenes: the intro (`BossGanon_IntroCutscene`) and, in one, the death at the
//! top of the tower and the scene outside after it (`BossGanon_DeathAndTowerCutscene`, `csState` 100
//! on, params 1's). The overlay's notes are in `boss_ganon`.
//!
//! **Zelda** (`En_Zl3` 0x2000, `sZelda`) is told what to do by `unk_3C8` (0 to 8, `en_zl3`'s kind 0), and
//! moved, through the `zelda_*` functions here.

use std::f32::consts::PI;

use eng_math::{approach_f, approach_zero_f, sin_s};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_GANONDORF_BOSS, SEQ_PLAYER_BGM_MAIN};
use oot_game::interface::change_alpha;
use oot_game::message::TEXT_STATE_NONE;
use oot_game::play::PlayState;
use oot_game::title_card::BOSS_NAMES;
use oot_game::transition::{TRANS_TRIGGER_START, TRANS_TYPE_FADE_WHITE_FAST};

use crate::boss_ganon::*;
use crate::boss_ganon_effects::*;
use crate::boss_ganondrof::SUB_CAM_ID_DONE;
use crate::boss_tw::{NA_SE_VO_LI_SURPRISE, player_cs, player_voice, with_player};
use crate::en_ganon_organ::ACTOR_EN_GANON_ORGAN;
use crate::en_zl3::{ACTOR_EN_ZL3, EnZl3};

/// `ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0` (`entrance_table.h`).
pub const ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0: u16 = 0x043F;

/// `PlayerCsAction`s (`player.h`).
const PLAYER_CSACTION_5: u8 = 5;
const PLAYER_CSACTION_7: u8 = 7;
const PLAYER_CSACTION_8: u8 = 8;
const PLAYER_CSACTION_23: u8 = 23;
const PLAYER_CSACTION_57: u8 = 57;
const PLAYER_CSACTION_74: u8 = 74;
const PLAYER_CSACTION_75: u8 = 75;
const PLAYER_CSACTION_76: u8 = 76;
const PLAYER_CSACTION_77: u8 = 77;

/// `HUD_VISIBILITY_NOTHING`, `HUD_VISIBILITY_HEARTS` (`save.h`).
const HUD_VISIBILITY_NOTHING: u16 = 1;
const HUD_VISIBILITY_HEARTS: u16 = 11;

/// `bloodPrimColor`, `bloodEnvColor` (PAL 1.0 on: green).
const BLOOD: [u8; 4] = [0, 120, 0, 255];

/// `sIntroCsCameraPositions`: the eye and the at.
const INTRO_CS_CAMERA_POSITIONS: [([i16; 3], [i16; 3]); 13] = [
    ([0, 40, 0], [0, 50, 430]),
    ([-20, 30, 400], [10, 55, 440]),
    ([0, 60, 300], [0, 273, -150]),
    ([0, 180, -260], [0, 155, -300]),
    ([-30, 60, 440], [20, 25, 390]),
    ([-50, 140, -360], [50, 92, -390]),
    ([-10, 264, -121], [5, 266, -160]),
    ([-13, 200, -310], [0, 125, -410]),
    ([0, 40, -50], [0, 35, 230]),
    ([0, 140, -250], [0, 115, -570]),
    ([-410, 150, -130], [50, 155, -170]),
    ([0, 130, -230], [0, 125, -2000]),
    ([-2, 147, -293], [-200, 345, -2000]),
];

/// `sZelda = Actor_SpawnAsChild(.., ACTOR_EN_ZL3, pos, 0, 0, 0, 0x2000)`.
fn zelda_spawn(play: &mut PlayState, me: &mut Actor, pos: Vec3) {
    st(play).zelda = play.actor_spawn_as_child(me, ACTOR_EN_ZL3, pos, [0; 3], 0x2000).inspect_err(|e| log::warn!("Boss_Ganon: Zelda not spawned: {e:?}")).ok();
}

fn zelda(play: &mut PlayState) -> Option<&mut EnZl3> {
    let h = st(play).zelda?;
    play.actors.downcast_mut::<EnZl3>(h)
}

/// `sZelda->unk_3C8 = value`.
fn zelda_set_3c8(play: &mut PlayState, value: u8) {
    if let Some(z) = zelda(play) {
        z.unk_3c8 = value;
    }
}

/// `sZelda->actor.world.pos = pos`.
fn zelda_set_pos(play: &mut PlayState, pos: Vec3) {
    if let Some(z) = zelda(play) {
        z.actor.world_pos = pos;
    }
}

/// `sZelda->actor.world.pos`.
fn zelda_pos(play: &mut PlayState) -> Vec3 {
    zelda(play).map_or(Vec3::ZERO, |z| z.actor.world_pos)
}

/// `sZelda->unk_31C`: her right hand, where her triforce shows.
pub(crate) fn zelda_unk_31c(play: &mut PlayState) -> Vec3 {
    zelda(play).map_or(Vec3::ZERO, |z| z.unk_31c)
}

/// `Actor_PlaySfx(&sZelda->actor, id)`.
fn zelda_sfx(play: &mut PlayState, id: u16) {
    if let Some(h) = st(play).zelda {
        play.audio.play_sfx_at_pos(SfxPos::Actor(h), id);
    }
}

/// `SEQCMD_STOP_SEQUENCE(SEQ_PLAYER_BGM_MAIN, fade)`.
fn stop_bgm(play: &mut PlayState, fade: u8) {
    play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, fade));
}

/// `player->actor.world.pos`, and his shape's yaw where it's set too.
fn put_player(play: &mut PlayState, f: impl FnOnce(&mut Vec3)) {
    with_player(play, |p| f(&mut p.actor.world_pos));
}

/// `Message_GetState(&play->msgCtx) == TEXT_STATE_NONE`.
fn text_done(play: &PlayState) -> bool {
    play.message_state() == TEXT_STATE_NONE
}

/// The room shaking: `NA_SE_EV_EARTHQUAKE - SFX_FLAG`.
fn earthquake_sfx(play: &mut PlayState) {
    play.audio.play_sfx_centered(NA_SE_EV_EARTHQUAKE - SFX_FLAG);
}

impl BossGanon {
    /// `BossGanon_SetupIntroCutscene`.
    pub(crate) fn setup_intro_cutscene(&mut self) {
        self.action = Action::IntroCutscene;
        self.unk_198 = 1;
        self.morph_to_loop("gGanondorfPlayOrganAnim", 0.0);
    }

    /// `BossGanon_SetIntroCsCamera`.
    fn set_intro_cs_camera(&mut self, i: usize) {
        let (eye, at) = INTRO_CS_CAMERA_POSITIONS[i];
        self.cam.eye = Vec3::from_array(eye.map(f32::from));
        self.cam.at = Vec3::from_array(at.map(f32::from));
    }

    /// The next of the cutscene's shots.
    fn cs_to(&mut self, state: i16) {
        self.cs_state = state;
        self.cs_timer = 0;
    }

    /// `Cutscene_StartManual`, `PLAYER_CSACTION_8`, a sub camera.
    fn start_cs(&mut self, play: &mut PlayState) {
        play.start_manual();
        player_cs(play, PLAYER_CSACTION_8);
        self.cam.start(play);
    }

    /// The main camera back where this one is, `Cutscene_StopManual`, `PLAYER_CSACTION_7`.
    fn stop_cs(&mut self, play: &mut PlayState) {
        self.cam.finish(play);
        play.stop_manual();
        player_cs(play, PLAYER_CSACTION_7);
    }

    /// A triforce's shot: it comes in, big, white and unseen yet.
    fn start_triforce(&mut self, whose: i16) {
        self.triforce_type = whose;
        self.fwork[TRIFORCE_SCALE] = 10.0;
        self.fwork[TRIFORCE_PRIM_A] = 0.0;
        self.fwork[TRIFORCE_PRIM_B] = 255.0;
        self.fwork[TRIFORCE_ENV_G] = 100.0;
    }

    /// The triforce closes on the hand it's for.
    fn show_triforce(&mut self, scale: f32) {
        approach_f(&mut self.fwork[TRIFORCE_PRIM_A], 255.0, 1.0, 10.0);
        approach_f(&mut self.fwork[TRIFORCE_SCALE], scale, 1.0, 0.3);
        approach_f(&mut self.fwork[TRIFORCE_PRIM_B], 170.0, 1.0, 2.55);
        approach_f(&mut self.fwork[TRIFORCE_ENV_G], 200.0, 1.0, 3.0);
    }

    /// The dark on Link: `GDF_SHOCK_PLAYER_PURPLE` twice.
    fn purple_shocks(play: &mut PlayState) {
        spawn_shock(play, 700.0, SHOCK_PLAYER_PURPLE);
        spawn_shock(play, 700.0, SHOCK_PLAYER_PURPLE);
    }

    /// The camera on its way (`moveCam`).
    fn move_cam(&mut self) {
        let (f, s) = (self.cs_cam_movement_scale, self.cs_cam_max_step_scale);
        for (v, target, step) in [(&mut self.cam.eye, self.cam.eye_next, self.cs_cam_eye_max_step), (&mut self.cam.at, self.cam.at_next, self.cs_cam_at_max_step)] {
            approach_f(&mut v.x, target.x, f, step.x * s);
            approach_f(&mut v.y, target.y, f, step.y * s);
            approach_f(&mut v.z, target.z, f, step.z * s);
        }
    }

    /// `BossGanon_IntroCutscene`.
    pub(crate) fn intro_cutscene(&mut self, play: &mut PlayState) {
        cape_sway(play, -2.0, 0.25, -1.0, Some(0.0));
        self.cs_timer += 1;
        self.skel.update();
        let mut move_cam = false;
        // The cases in their order, each falling into the next where the C's does.
        if self.cs_state == 0 {
            self.intro_start(play);
        }
        match self.cs_state {
            1 => {
                self.env_light_mode = 3;
                if self.cs_timer == 70 {
                    self.cs_to(2);
                }
            }
            2 | 3 => self.intro_look_up(play),
            4 => self.intro_rise(),
            5 => {
                self.env_light_mode = 5;
                if self.cs_timer < 50 {
                    play.env_ctx.light_blend = 1.0;
                }
                if self.cs_timer == 10 {
                    player_cs(play, PLAYER_CSACTION_75);
                }
                if self.cs_timer == 70 {
                    self.set_intro_cs_camera(3);
                    self.cs_to(6);
                    self.env_light_mode = 3;
                }
            }
            6 | 7 => self.intro_link_triforce(play),
            8 | 9 => self.intro_zelda_triforce(play),
            10 => {
                // From over him as he plays.
                self.env_light_mode = 3;
                self.set_intro_cs_camera(7);
                if self.cs_timer == 40 {
                    self.cs_to(11);
                    self.fwork[TRIFORCE_PRIM_A] = 0.0;
                }
            }
            11 => {
                // Link is healed.
                self.env_light_mode = 3;
                self.set_intro_cs_camera(8);
                put_player(play, |p| p.z = 20.0);
                match self.cs_timer {
                    20 => {
                        player_cs(play, PLAYER_CSACTION_23);
                        change_alpha(&mut play.save, HUD_VISIBILITY_HEARTS);
                    }
                    25 => play.save.health_accumulator = 0x140,
                    100 => change_alpha(&mut play.save, HUD_VISIBILITY_NOTHING),
                    120 => self.cs_to(12),
                    _ => {}
                }
            }
            12 => self.intro_first_words(play),
            15 => {
                // The three of them from the side.
                self.env_light_mode = 0;
                play.env_ctx.light_blend = 0.0;
                self.set_intro_cs_camera(10);
                if self.cs_timer == 30 {
                    play.start_textbox(0x70C9, None);
                }
                if self.cs_timer > 100 && text_done(play) {
                    self.cs_to(16);
                    self.set_intro_cs_camera(11);
                    self.unk_198 = 2;
                    zelda_set_3c8(play, 2);
                    self.timers[2] = 110;
                    self.env_light_mode = 3;
                }
            }
            16 => {
                self.env_light_mode = 3;
                if self.cs_timer <= 20 {
                    if self.cs_timer == 20 {
                        self.play_once_to_end("gGanondorfStandUpFromOrganAnim", -5.0);
                    }
                } else if self.anim_done() {
                    play.start_textbox(0x70CA, None);
                    self.morph_to_loop("gGanondorfStandBackwardsAnim", -5.0);
                    self.fwork[FWORK_1] = 1000.0;
                }
                if self.cs_timer > 100 && text_done(play) {
                    self.cs_to(17);
                }
            }
            17 => self.intro_turn_around(play),
            18 | 19 => self.intro_raise_hand(play),
            20..=22 => move_cam = self.intro_vortex(play),
            _ => {}
        }
        if self.cam.id != SUB_CAM_ID_DONE {
            if move_cam {
                self.move_cam();
            }
            play.camera_set_at_eye(self.cam.id, self.cam.at, self.cam.eye);
            play.camera_set_fov(self.cam.id, self.cs_cam_fov);
        }
    }

    /// `IntroCutscene`, `csState` 0.
    fn intro_start(&mut self, play: &mut PlayState) {
        put_player(play, |p| *p = Vec3::new(0.0, 0.0, 430.0));
        self.actor.world_pos = Vec3::new(0.0, 112.0, -333.0);
        self.actor.shape_y_offset = -7000.0;
        self.actor.shape_rot.y = 0;
        self.start_cs(play);
        self.cs_cam_fov = 60.0;
        if play.save.get_event_chk_inf(EVENTCHKINF_BEGAN_GANONDORF_BATTLE) {
            // A second try: most of it skipped.
            self.cs_to(17);
            put_player(play, |p| p.z = 20.0);
            self.use_open_hand = false;
            self.morph_to_loop("gGanondorfStandBackwardsAnim", -5.0);
            self.fwork[FWORK_1] = 1000.0;
            self.set_intro_cs_camera(11);
            self.unk_198 = 2;
            self.timers[2] = 110;
            play.save.health_accumulator = 0x140;
            stop_bgm(play, 0);
        } else {
            self.use_open_hand = true;
            self.set_intro_cs_camera(0);
            self.cs_state = 1;
            zelda_spawn(play, &mut self.actor, Vec3::new(0.0, 220.0, -150.0));
        }
        if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_EN_GANON_ORGAN, Vec3::ZERO, [0; 3], 1) {
            log::warn!("Boss_Ganon: the organ not spawned: {e:?}");
        }
        cape(play, |c| c.min_y = 57.0);
        // The fall into case 1, whichever state is next.
        self.env_light_mode = 3;
    }

    /// `csState` 2 and 3: Link sees, and up from him to the organ.
    fn intro_look_up(&mut self, play: &mut PlayState) {
        if self.cs_state == 2 {
            self.set_intro_cs_camera(1);
            if self.cs_timer == 10 {
                player_cs(play, PLAYER_CSACTION_5);
            }
            if self.cs_timer == 13 {
                player_voice(play, NA_SE_VO_LI_SURPRISE);
            }
            if self.cs_timer != 35 {
                return;
            }
            self.cs_to(3);
            self.cam.eye = Vec3::new(0.0, 60.0, 300.0);
            self.cam.at.x = 0.0;
            self.unk_704 = 2.0 * PI / 5.0;
        }
        self.env_light_mode = 0;
        play.env_ctx.light_blend = 0.0;
        self.cam.at.y = (self.unk_704.sin() * 300.0) + self.cam.eye.y;
        self.cam.at.z = (self.unk_704.cos() * -300.0) + self.cam.eye.z;
        approach_f(&mut self.unk_704, 0.25, 0.05, self.cs_cam_at_max_step.y);
        approach_f(&mut self.cs_cam_at_max_step.y, 0.01, 1.0, 0.0001);
        if self.cs_timer != 200 {
            return;
        }
        player_cs(play, PLAYER_CSACTION_8);
        self.set_intro_cs_camera(2);
        self.cs_to(4);
        self.intro_rise();
    }

    /// `csState` 4: three steps nearer.
    fn intro_rise(&mut self) {
        if matches!(self.cs_timer, 0 | 10 | 20) {
            self.cam.eye.y += 68.0;
            self.cam.eye.z -= 142.0;
        }
        self.env_light_mode = if self.cs_timer >= 20 { 4 } else { 35 };
        if self.cs_timer == 60 {
            self.set_intro_cs_camera(1);
            self.cs_to(5);
        }
    }

    /// `csState` 6 and 7: the triforce on Link's hand.
    fn intro_link_triforce(&mut self, play: &mut PlayState) {
        if self.cs_state == 6 {
            self.env_light_mode = 3;
            if self.cs_timer != 30 {
                return;
            }
            self.cs_to(7);
            self.set_intro_cs_camera(4);
            self.start_triforce(TRIFORCE_PLAYER);
            play.audio.play_sfx_centered(NA_SE_EV_TRIFORCE_MARK);
            play.env_ctx.light_blend = 0.0;
        }
        self.env_light_mode = 6;
        self.show_triforce(0.4);
        if self.cs_timer >= 30 {
            self.env_light_mode = 65;
        }
        if self.cs_timer == 30 {
            play.env_ctx.light_blend = 1.0;
        }
        self.set_intro_cs_camera(4);
        self.cam.eye.x += 5.0;
        self.cam.eye.z += -10.0;
        self.cam.at.x += 18.0;
        if self.cs_timer == 60 {
            self.cs_to(8);
        }
    }

    /// `csState` 8 and 9: the triforce on Zelda's.
    fn intro_zelda_triforce(&mut self, play: &mut PlayState) {
        if self.cs_state == 8 {
            self.env_light_mode = 3;
            self.set_intro_cs_camera(5);
            if self.cs_timer != 30 {
                return;
            }
            self.cs_to(9);
            player_cs(play, PLAYER_CSACTION_8);
            zelda_set_3c8(play, 0);
            self.start_triforce(TRIFORCE_ZELDA);
            play.audio.play_sfx_centered(NA_SE_EV_TRIFORCE_MARK);
            play.env_ctx.light_blend = 0.0;
        }
        self.env_light_mode = 7;
        self.set_intro_cs_camera(6);
        self.show_triforce(0.4);
        if self.cs_timer == 30 {
            zelda_set_3c8(play, 1);
        }
        if self.cs_timer >= 32 {
            self.env_light_mode = 75;
        }
        if self.cs_timer == 32 {
            play.env_ctx.light_blend = 1.0;
        }
        if self.cs_timer == 50 {
            self.cs_to(10);
        }
    }

    /// `csState` 12: he stops playing, his back to Link.
    fn intro_first_words(&mut self, play: &mut PlayState) {
        self.env_light_mode = 3;
        self.set_intro_cs_camera(9);
        if self.cs_timer == 30 {
            stop_bgm(play, 1);
            self.play_once_to_end("gGanondorfStopPlayingOrganAnim", -5.0);
        }
        if self.cs_timer > 30 && self.anim_done() {
            self.morph_to_loop("gGanondorfLeanOnOrganAnim", 0.0);
            self.fwork[FWORK_1] = 1000.0;
        }
        if self.cs_timer == 80 {
            play.start_textbox(0x70C8, None);
        }
        if self.cs_timer > 180 && text_done(play) {
            self.cs_to(15);
            self.use_open_hand = false;
        }
    }

    /// `csState` 17: he turns round.
    fn intro_turn_around(&mut self, play: &mut PlayState) {
        self.env_light_mode = 3;
        if self.cs_timer == 20 {
            self.play_once_to_end("gGanondorfTurnAroundAnim", -5.0);
        }
        if self.cs_timer <= 10 {
            return;
        }
        if self.cs_timer == 62 {
            cape(play, |c| c.attach_right_arm_timer = 20.0);
        }
        if self.cs_timer == 57 {
            self.sfx(play, NA_SE_EV_GANON_MANTLE);
        }
        approach_f(&mut self.cs_cam_fov, 110.0, 0.1, self.cs_cam_max_step_scale * 2.0);
        approach_f(&mut self.cam.eye.z, -290.0, 0.1, self.cs_cam_max_step_scale * 2.4);
        approach_f(&mut self.cs_cam_max_step_scale, 0.75, 1.0, 0.05);
        if self.cs_timer == 70 {
            self.cs_to(18);
            self.cs_cam_fov = 60.0;
            self.set_intro_cs_camera(12);
            play.start_textbox(0x70CB, None);
        }
    }

    /// `csState` 18 and 19: his hand up, the triforce on it.
    fn intro_raise_hand(&mut self, play: &mut PlayState) {
        if self.cs_state == 18 {
            self.env_light_mode = 3;
            self.set_intro_cs_camera(12);
            self.cam.eye.y += -6.0;
            self.cam.eye.z += 6.0;
            if self.skel.on_frame(self.fwork[FWORK_1] - 5.0) {
                self.morph_to_loop("gGanondorfStandIdleAnim", -5.0);
                self.fwork[FWORK_1] = 1000.0;
            }
            if self.cs_timer <= 50 || !text_done(play) {
                return;
            }
            self.cs_to(19);
            play.start_textbox(0x70CC, None);
            self.morph_to_play_once("gGanondorfRaiseHandStartAnim", -5.0);
            self.start_triforce(TRIFORCE_DORF);
            play.env_ctx.light_blend = 0.0;
        }
        self.env_light_mode = 8;
        if self.cs_timer >= 60 {
            self.env_light_mode = 9;
            if self.cs_timer == 60 {
                play.env_ctx.light_blend = 1.0;
            }
        }
        self.set_intro_cs_camera(12);
        self.cam.eye.y += -6.0;
        self.cam.eye.z += 6.0;
        if self.cs_timer >= 30 {
            if self.cs_timer == 30 {
                play.audio.play_sfx_centered(NA_SE_EV_TRIFORCE_MARK);
            }
            self.show_triforce(0.6);
        }
        if self.cs_timer == 17 {
            self.morph_to_loop("gGanondorfRaiseHandLoopAnim", -5.0);
        }
        if self.cs_timer > 80 && text_done(play) {
            self.cs_to(20);
            self.cam.eye_next = self.cam.eye + Vec3::new(-50.0, -100.0, 400.0);
            self.cs_cam_eye_max_step = Vec3::new(50.0, 100.0, 400.0);
            self.cs_cam_at_max_step.x = 400.0;
            self.cs_cam_max_step_scale = 0.0;
            self.cam.at_next = self.cam.at + Vec3::new(400.0, 0.0, 0.0);
            self.cs_cam_movement_scale = 0.2;
            self.fwork[VORTEX_ALPHA] = 0.0;
            self.fwork[VORTEX_SCALE] = 0.1;
            self.sfx(play, NA_SE_EN_GANON_DARKWAVE);
        }
    }

    /// `csState` 20 to 22: the camera back, the dark on Link, and up he goes. True: `moveCam`.
    fn intro_vortex(&mut self, play: &mut PlayState) -> bool {
        let mut move_cam = false;
        match self.cs_state {
            20 => {
                self.env_light_mode = 10;
                move_cam = true;
                approach_f(&mut self.cs_cam_max_step_scale, 0.15, 1.0, 0.015);
                if self.cs_timer <= 40 {
                    approach_f(&mut self.fwork[VORTEX_ALPHA], 255.0, 1.0, 6.5);
                    approach_f(&mut self.fwork[VORTEX_SCALE], 0.2, 1.0, 0.025);
                }
                if self.cs_timer > 20 {
                    self.sfx(play, NA_SE_EN_GANON_DARKWAVE_M - SFX_FLAG);
                    Self::purple_shocks(play);
                }
                if self.cs_timer == 30 {
                    player_cs(play, PLAYER_CSACTION_74);
                }
                if self.cs_timer <= 50 {
                    return move_cam;
                }
                self.cs_to(21);
                self.fwork[TRIFORCE_PRIM_A] = 0.0;
                self.fwork[VORTEX_SCALE] = 0.16;
            }
            21 => {
                self.env_light_mode = 11;
                self.sfx(play, NA_SE_EN_GANON_DARKWAVE_M - SFX_FLAG);
                Self::purple_shocks(play);
            }
            _ => {
                self.intro_take_off(play);
                return false;
            }
        }
        // skip_sound_and_fx:
        self.cam.eye = Vec3::new(-30.0, 37.0, -30.0);
        self.cam.at = Vec3::new(-10.0, 45.0, 0.0);
        if self.cs_timer == 13 {
            play.start_textbox(0x70CD, None);
        }
        if self.cs_timer <= 120 || !text_done(play) {
            return move_cam;
        }
        self.cs_to(22);
        self.timers[2] = 30;
        self.organ_alpha = 254;
        self.cam.at = self.unk_1fc + Vec3::new(-10.0, 30.0, 0.0);
        self.fwork[VORTEX_ALPHA] = 255.0;
        self.fwork[VORTEX_SCALE] = 0.2;
        self.intro_take_off(play);
        move_cam
    }

    /// `csState` 22: off the ground, the organ fading, his name, and the fight.
    fn intro_take_off(&mut self, play: &mut PlayState) {
        self.env_light_mode = if self.cs_timer > 30 { 0 } else { 12 };
        approach_zero_f(&mut self.fwork[VORTEX_ALPHA], 1.0, 10.0);
        self.cam.eye = Vec3::new(-30.0, 137.0, -110.0);
        approach_f(&mut self.cam.at.y, self.unk_1fc.y + 30.0, 0.1, 20.0);
        approach_f(&mut self.cam.at.x, self.unk_1fc.x - 10.0, 0.1, 5.0);
        if self.cs_timer == 20 {
            self.morph_to_play_once(GET_UP_3, 0.0);
            self.skel.update();
            self.actor.shape_y_offset = 0.0;
            self.cape_to_shoulders(play, 18.0);
            self.unk_198 = 0;
            play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_GANONDORF_BOSS));
        }
        if self.cs_timer == 50 {
            if !play.save.get_event_chk_inf(EVENTCHKINF_BEGAN_GANONDORF_BATTLE)
                && let Some(&(object, offset, w, h)) = BOSS_NAMES.iter().find(|n| n.0 == OBJECT)
            {
                play.title_ctx.init_boss_name(object, offset, 160, 180, w, h);
            }
            play.save.set_event_chk_inf(EVENTCHKINF_BEGAN_GANONDORF_BATTLE);
        }
        if self.cs_timer >= 20 {
            self.leg_sway_enabled = true;
            self.sfx(play, NA_SE_EN_GANON_FLOAT - SFX_FLAG);
            approach_f(&mut self.actor.world_pos.y, 228.0, 0.05, 2.0);
            approach_f(&mut self.actor.world_pos.z, -230.0, 0.05, 4.0);
            cape_sway(play, -3.0, 0.25, -3.0, None);
            let t = self.cs_timer as i16;
            self.actor.velocity.y = self.fwork[FWORK_0] * sin_of(t, 1500) * 0.04;
            self.actor.world_pos.y += self.actor.velocity.y;
            self.actor.world_pos.x = self.fwork[FWORK_0] * cos_of(t, 1800) * 0.5;
            self.actor.velocity.x = self.actor.world_pos.x - self.actor.prev_pos.x;
            approach_f(&mut self.fwork[FWORK_0], 50.0, 1.0, 1.0);
        }
        if self.cs_timer > 30 {
            self.organ_alpha = (self.organ_alpha - 5).max(0);
        }
        if self.cs_timer == 120 {
            self.stop_cs(play);
            self.cs_state = 0;
            self.setup_wait(play);
        }
        if st(play).zelda.is_some() {
            zelda_set_pos(play, Vec3::new(0.0, 350.0, 0.0));
        }
    }

    // --- The death, and the tower's outside.

    /// `BossGanon_SetupDeathCutscene`.
    pub fn setup_death_cutscene(&mut self) {
        self.action = Action::DeathAndTowerCutscene;
        self.cs_to(0);
        self.unk_198 = 1;
        self.play_once_to_end("gGanondorfDefeatedStartAnim", 0.0);
        self.unk_508 = 0.0;
    }

    /// `BossGanon_SetupTowerCutscene`: Link's health and magic full.
    pub(crate) fn setup_tower_cutscene(&mut self, play: &mut PlayState) {
        self.play_once_to_end("gGanondorfDefeatedStartAnim", 0.0);
        self.action = Action::DeathAndTowerCutscene;
        self.cs_to(100);
        self.unk_198 = 1;
        play.save.magic = play.save.magic_capacity as i8;
        play.save.health = play.save.health_capacity;
    }

    /// `BossGanon_DeathAndTowerCutscene`.
    pub(crate) fn death_and_tower_cutscene(&mut self, play: &mut PlayState) {
        self.cs_timer += 1;
        self.skel.update();
        let mut move_cam = false;
        match self.cs_state {
            0..=5 => self.death_words(play),
            6..=9 => move_cam = self.death_windows(play),
            100..=103 => self.tower_zelda_comes(play),
            104..=109 | 1055..=1057 => self.tower_shakes(play),
            _ => {}
        }
        if self.cs_state >= 100 {
            self.env_light_mode = 20;
        }
        if self.cam.id != SUB_CAM_ID_DONE {
            if move_cam {
                self.move_cam();
            }
            let at = self.cam.at + Vec3::new(0.0, self.unk_70c, 0.0);
            play.camera_set_at_eye(self.cam.id, at, self.cam.eye);
        }
    }

    /// `csState` 0 to 5: on his knees, his words, the blood.
    fn death_words(&mut self, play: &mut PlayState) {
        if self.cs_state == 0 {
            self.start_cs(play);
            self.actor.world_pos = Vec3::new(0.0, 70.0, -80.0);
            self.actor.shape_y_offset = -7000.0;
            self.actor.shape_rot.y = 0;
            self.cs_to(1);
            self.use_open_hand = true;
        }
        match self.cs_state {
            1 => {
                with_player(play, |p| {
                    p.actor.shape_rot.y = -0x8000;
                    p.actor.world_pos = Vec3::new(-10.0, 0.0, 115.0);
                });
                self.env_light_mode = 13;
                if self.cs_timer < 30 {
                    play.env_ctx.light_blend = 0.0;
                }
                if self.cs_timer >= 2 {
                    crate::boss_va::set_fill_screen(play, false);
                }
                self.cam.eye = Vec3::new(-50.0, 50.0, -50.0);
                self.cam.at = self.unk_1fc + Vec3::new(0.0, 30.0, 0.0);
                if self.anim_done() {
                    self.morph_to_loop("gGanondorfDefeatedLoopAnim", 0.0);
                    self.cs_to(2);
                }
            }
            2 => {
                self.cam.eye = Vec3::new(-100.0, 20.0, -130.0);
                self.env_light_mode = 13;
                self.cam.at = self.unk_1fc + Vec3::new(0.0, 0.0, 40.0);
                if self.cs_timer >= 30 {
                    self.cs_to(3);
                    play.start_textbox(0x70CE, None);
                    self.fwork[FWORK_1] = 1000.0;
                }
                if self.unk_1a2 % 32 == 0 {
                    self.sfx(play, NA_SE_EN_GANON_BREATH);
                }
            }
            3 => self.death_blood(play),
            4 => {
                self.env_light_mode = 14;
                if self.cs_timer == 30 {
                    play.start_textbox(0x70CF, None);
                    self.cs_to(5);
                }
            }
            _ => {
                self.env_light_mode = 14;
                if self.cs_timer > 70 && text_done(play) {
                    self.cs_to(6);
                    self.play_once_to_end("gGanondorfYellStartAnim", 0.0);
                    self.cs_cam_movement_scale = 0.05;
                    self.cs_cam_max_step_scale = 0.0;
                    self.cam.eye_next = Vec3::new(7.0, 12.0, 70.0);
                    self.cam.at_next = self.close_at();
                    self.cs_cam_eye_max_step = (self.cam.eye - self.cam.eye_next).abs();
                    self.cs_cam_at_max_step = (self.cam.at - self.cam.at_next).abs();
                    self.sfx(play, NA_SE_EN_GANON_CASBREAK);
                }
            }
        }
    }

    /// The at of the close shots of him.
    fn close_at(&self) -> Vec3 {
        Vec3::new(self.unk_1fc.x - 5.0, (self.unk_1fc.y + 30.0) - 10.0, self.unk_1fc.z)
    }

    /// `csState` 3: his first words, then he coughs blood.
    fn death_blood(&mut self, play: &mut PlayState) {
        self.env_light_mode = 14;
        let talking = self.fwork[FWORK_1] > 100.0;
        if talking && self.unk_1a2 % 32 == 0 {
            self.sfx(play, NA_SE_EN_GANON_BREATH);
        }
        self.cam.eye = Vec3::new(7.0, 52.0, -15.0);
        self.cam.at = self.close_at();
        if talking && self.cs_timer > 100 && text_done(play) {
            self.play_once_to_end("gGanondorfVomitStartAnim", 0.0);
            self.sfx(play, NA_SE_EN_GANON_TOKETU);
            return;
        }
        if self.skel.on_frame(self.fwork[FWORK_1] - 16.0) {
            let pos = self.unk_208 - Vec3::new(0.0, 10.0, 0.0);
            for _ in 0..40 {
                let x = play.rand.centered_float(5.0);
                let y = play.rand.centered_float(1.5) + 1.0;
                let vel = Vec3::new(x, y, play.rand.zero_float(5.0) + 2.0);
                let scale = play.rand.zero_float(50.0) as i16 + 50;
                play.with_ss(|s| s.func_8002836c(pos, vel, Vec3::new(0.0, -1.0, 0.0), BLOOD, BLOOD, scale, 0, 17));
            }
        }
        if self.anim_done() {
            self.morph_to_loop("gGanondorfVomitLoopAnim", 0.0);
            self.cs_to(4);
        }
    }

    /// `csState` 6 to 9: he yells, the light on him, and the windows go. True: `moveCam`.
    fn death_windows(&mut self, play: &mut PlayState) -> bool {
        match self.cs_state {
            6 => {
                self.env_light_mode = 14;
                approach_f(&mut self.cs_cam_max_step_scale, 0.2, 1.0, 0.01);
                if self.anim_done() {
                    self.morph_to_loop("gGanondorfYellLoopAnim", 0.0);
                    self.cs_to(7);
                    self.unk_2e8 = 0;
                    self.env_light_mode = 15;
                    self.unk_508 = 0.0;
                    self.fwork[FWORK_1] = 1000.0;
                    play.env_ctx.light_blend = 0.0;
                }
                return true;
            }
            7 => {
                if self.cs_timer < 10 {
                    play.env_ctx.light_blend = 0.0;
                }
                if self.cs_timer == 30 {
                    self.cs_to(8);
                    self.unk_70c = 0.0;
                }
            }
            8 => {
                self.cam.eye = Vec3::new(-60.0, 80.0, -130.0);
                self.cam.at = Vec3::new(0.0, 0.0, 70.0);
                self.shake(0.2);
                earthquake_sfx(play);
            }
            _ => {
                self.death_leave(play);
                return false;
            }
        }
        // skip_cam_and_quake:
        self.env_light_mode = 15;
        self.sfx(play, NA_SE_EN_GANON_BODY_SPARK - SFX_FLAG);
        self.unk_4e4[1..15].fill(0xA);
        self.unk_2e6 = 20000;
        approach_f(&mut self.unk_508, 5.0, 0.05, 0.1);
        if self.cs_timer == 30 {
            self.cs_to(9);
            self.cam.eye = Vec3::new(-30.0, 40.0, 60.0);
            self.cam.at = Vec3::new(492.0, 43.0, 580.0);
            self.cs_cam_max_step_scale = 0.0;
            self.unk_710 = 10.0;
        }
        false
    }

    /// `unk_70C = Math_SinS(this->csTimer * 0x6300) * by`.
    fn shake(&mut self, by: f32) {
        self.unk_70c = sin_s((self.cs_timer * 0x6300) as i16) * by;
    }

    /// `csState` 9: the windows, the white, and out.
    fn death_leave(&mut self, play: &mut PlayState) {
        self.sfx(play, NA_SE_EN_GANON_BODY_SPARK - SFX_FLAG);
        if self.cs_timer == 2 {
            player_cs(play, PLAYER_CSACTION_57);
        }
        if self.cs_timer > 50 {
            approach_zero_f(&mut self.unk_710, 1.0, 0.2);
            let s = self.cs_cam_max_step_scale;
            approach_f(&mut self.cam.eye.x, 270.0, 0.05, s * 30.0);
            approach_f(&mut self.cam.eye.z, 260.0, 0.05, s * 20.0);
            approach_f(&mut self.cam.at.y, 103.0, 0.05, s * 6.0);
            approach_f(&mut self.cam.at.z, 280.0, 0.05, s * 20.0);
            approach_f(&mut self.cs_cam_max_step_scale, 1.0, 1.0, 0.01);
        }
        self.shake(self.unk_710);
        earthquake_sfx(play);
        (self.window_shatter_state, self.env_light_mode) = if self.cs_timer < 100 { (WINDOW_SHATTER_PARTIAL, 15) } else { (WINDOW_SHATTER_FULL, 16) };
        if self.cs_timer >= 130 {
            approach_f(&mut self.white_fill_alpha, 255.0, 1.0, 5.0);
        }
        if self.cs_timer == 180 {
            play.transition.trigger = TRANS_TRIGGER_START;
            play.transition.next_entrance_index = ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0;
            play.transition.ty = TRANS_TYPE_FADE_WHITE_FAST;
        }
    }

    /// `csState` 100 to 103: he falls dead on the tower's outside, Link's worn out, Zelda comes down.
    fn tower_zelda_comes(&mut self, play: &mut PlayState) {
        if self.cs_state == 100 {
            self.start_cs(play);
            self.morph_to_play_once("gGanondorfCollapseAnim", 0.0);
            // @bug (game): another animation's length; nothing reads it.
            self.fwork[FWORK_1] = self.last_frame("gGanondorfDefeatedStartAnim");
            self.cs_state = 101;
            self.skel.play_speed = 0.0;
            zelda_spawn(play, &mut self.actor, Vec3::new(0.0, 6000.0, 0.0));
            with_player(play, |p| {
                p.actor.world_pos = Vec3::new(-472.0, 4102.0, -130.0);
                p.actor.shape_rot.y = -0x8000;
            });
            self.actor.world_pos = Vec3::new(-472.0, 4172.0, -400.0);
            self.actor.shape_y_offset = -7000.0;
            self.actor.shape_rot.y = 0;
            self.cam.eye = Vec3::new(-472.0, 4152.0, -160.0);
            self.cam.at = Vec3::new(-472.0, 4152.0, -100.0);
            cape_sway(play, -2.0, 0.25, -1.0, Some(0.0));
            cape(play, |c| {
                c.min_y = 4104.0;
                c.tear_timer = 20;
            });
            self.white_fill_alpha = 255.0;
            play.env_ctx.light_blend = 1.0;
        }
        match self.cs_state {
            101 => {
                put_player(play, |p| p.y = 4102.0);
                approach_zero_f(&mut self.white_fill_alpha, 1.0, 5.0);
                if self.cs_timer <= 40 {
                    return;
                }
                approach_f(&mut self.cam.eye.z, -520.0, 0.1, self.cs_cam_max_step_scale);
                approach_f(&mut self.cs_cam_max_step_scale, 5.0, 1.0, 0.1);
                match self.cs_timer {
                    150 => self.skel.play_speed = 1.0,
                    160 => self.sfx(play, NA_SE_PL_BOUND_NOWEAPON),
                    187 => self.sfx(play, NA_SE_PL_BODY_HIT),
                    180 => self.sfx(play, NA_SE_EV_GANON_MANTLE),
                    190 => spawn_dust_dark(play, self.actor.world_pos.with_y(4102.0), 0.2, 0.7),
                    230 => self.cs_to(102),
                    _ => {}
                }
            }
            102 => {
                put_player(play, |p| p.y = 4102.0);
                self.cam.eye = Vec3::new(-442.0, 4152.0, -135.0);
                self.cam.at = Vec3::new(-472.0, 4152.0, -135.0);
                match self.cs_timer {
                    5 => player_cs(play, PLAYER_CSACTION_76),
                    70 => player_cs(play, PLAYER_CSACTION_77),
                    90 => {
                        self.cs_to(103);
                        zelda_set_pos(play, Vec3::new(-472.0, 4352.0, -200.0));
                        zelda_set_3c8(play, 3);
                    }
                    _ => {}
                }
            }
            _ => {
                zelda_sfx(play, NA_SE_EV_DOWN_TO_GROUND - SFX_FLAG);
                let mut z = zelda_pos(play);
                approach_f(&mut z.y, 4102.0, 0.05, 1.5);
                zelda_set_pos(play, z);
                self.cam.eye = Vec3::new(-242.0, 4122.0, -190.0);
                self.cam.at = z + Vec3::new(0.0, 45.0, 0.0);
                if self.cs_timer == 200 {
                    zelda_set_pos(play, z.with_y(4102.0));
                    self.cs_to(104);
                    self.tower_shakes(play);
                }
            }
        }
    }

    /// The eye and the at on Zelda as she speaks (105, 106).
    fn on_zelda(&mut self, play: &mut PlayState) {
        self.cam.eye = Vec3::new(-450.0, 4154.0, -182.0);
        self.cam.at = zelda_pos(play) + Vec3::new(-5.0, 45.0, -25.0);
    }

    /// The at of 107 and 108: low, past her.
    fn past_zelda(&mut self, play: &mut PlayState) {
        self.cam.at = zelda_pos(play) + Vec3::new(-35.0, 25.0, 55.0);
    }

    /// `csState` 104 to 109 (and 1055 to 1057): she speaks, the tower shakes, and off they go.
    fn tower_shakes(&mut self, play: &mut PlayState) {
        match self.cs_state {
            104 => {
                self.cam.eye = Vec3::new(-432.0, 4147.0, -200.0);
                self.cam.at = zelda_pos(play) + Vec3::new(0.0, 45.0, 0.0);
                if self.cs_timer >= 10 {
                    approach_zero_f(&mut play.env_ctx.light_blend, 1.0, 0.05);
                }
                match self.cs_timer {
                    10 => zelda_set_3c8(play, 8),
                    50 => zelda_set_3c8(play, 4),
                    100 => self.cs_to(105),
                    _ => {}
                }
            }
            105 => {
                self.on_zelda(play);
                if self.cs_timer == 10 {
                    play.start_textbox(0x70D0, None);
                }
                if self.cs_timer > 100 && text_done(play) {
                    self.cs_to(1055);
                }
            }
            1055 => {
                self.shake(0.3);
                earthquake_sfx(play);
                if self.cs_timer == 20 {
                    zelda_set_3c8(play, 5);
                    player_cs(play, PLAYER_CSACTION_57);
                }
                if self.cs_timer == 40 {
                    self.cs_to(1056);
                }
            }
            1056 => {
                self.shake(0.3);
                earthquake_sfx(play);
                self.cam.eye = Vec3::new(-503.0, 4128.0, -162.0);
                self.cam.at = Vec3::new(-416.0, 4181.0, -75.0);
                if self.cs_timer > 40 {
                    self.cs_to(1057);
                }
            }
            1057 => {
                self.shake(50.0 * self.cs_cam_movement_scale);
                earthquake_sfx(play);
                let s = self.cs_cam_movement_scale;
                approach_f(&mut self.cam.eye.x, -1200.0, 0.1, s * 697.0);
                approach_f(&mut self.cam.eye.y, 4241.0, 0.1, s * 113.0);
                approach_f(&mut self.cam.eye.z, -1048.0, 0.1, s * 886.0);
                approach_f(&mut self.cs_cam_movement_scale, 0.05, 1.0, 0.001);
                if self.cs_timer > 80 {
                    self.cs_to(106);
                    self.cs_timer = 60;
                }
            }
            106 => {
                self.on_zelda(play);
                self.shake(0.3);
                earthquake_sfx(play);
                if self.cs_timer == 70 {
                    zelda_set_3c8(play, 6);
                }
                if self.cs_timer == 90 {
                    play.start_textbox(0x70D1, None);
                }
                if self.cs_timer > 150 && text_done(play) {
                    self.cs_to(107);
                    play.start_textbox(0x70D2, None);
                    player_cs(play, PLAYER_CSACTION_57);
                }
            }
            107 => {
                self.shake(0.8);
                earthquake_sfx(play);
                self.cam.eye = Vec3::new(-380.0, 4154.0, -242.0);
                self.past_zelda(play);
                if self.cs_timer > 50 && text_done(play) {
                    zelda_set_3c8(play, 7);
                    self.cs_to(108);
                }
            }
            108 => {
                self.shake(0.8);
                earthquake_sfx(play);
                self.past_zelda(play);
                if self.cs_timer > 50 {
                    self.stop_cs(play);
                    self.cs_state = 109;
                    play.flags.set_switch(SWITCH_COLLAPSE);
                }
            }
            _ => earthquake_sfx(play),
        }
    }
}
