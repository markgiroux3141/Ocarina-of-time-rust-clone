//! `Boss_Tw`'s cutscenes, all the merged Twinrova's to run: the intro (`BossTw_TwinrovaIntroCS`), the
//! merge (`BossTw_TwinrovaMergeCS`), the death (`BossTw_TwinrovaDeathCS`, `BossTw_DeathCSMsgSfx`) with
//! the sisters' own part of it (`BossTw_DeathCS`). The overlay's notes are in `boss_tw`.

use std::f32::consts::PI;

use eng_math::{approach_f, approach_s, cos_s, f2s, sin_s};
use glam::Vec3;
use oot_game::actor::ACTOR_FLAG_ATTENTION_ENABLED;
use oot_game::actor_ctx::audio_play_actor_sfx2;
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::audio::{NA_BGM_BOSS, NA_BGM_BOSS_CLEAR, NA_BGM_KOTAKE_KOUME, SEQ_PLAYER_BGM_MAIN};
use oot_game::play::PlayState;
use oot_game::title_card::BOSS_NAMES;

use crate::boss_ganondrof::SUB_CAM_ID_DONE;
use crate::boss_tw::*;
use crate::boss_tw_effects::*;

/// `PlayerCsAction`s (`player.h`).
const PLAYER_CSACTION_1: u8 = 1;
const PLAYER_CSACTION_2: u8 = 2;
const PLAYER_CSACTION_5: u8 = 5;
const PLAYER_CSACTION_7: u8 = 7;
const PLAYER_CSACTION_8: u8 = 8;
const PLAYER_CSACTION_57: u8 = 57;

const IDLE_LOOP: &str = "gTwinrovaKotakeKoumeIdleLoopAnim";
/// `BossTw_DeathCSMsgSfx`'s `kotakeAnim`, `koumeAnim`, 1 to 4.
const DEATH_ANIMS: [&str; 4] =
    ["gTwinrovaKotakeKoumeShakeHandAnim", "gTwinrovaKotakeKoumeFloatLookForwardAnim", "gTwinrovaKotakeKoumeFloatLookUpAnim", "gTwinrovaKotakeKoumeBickerAnim"];

/// `SEQCMD_PLAY_SEQUENCE(SEQ_PLAYER_BGM_MAIN, 0, 0, id)`.
fn play_bgm(play: &mut PlayState, id: u16) {
    play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, id));
}

/// `SEQCMD_STOP_SEQUENCE(SEQ_PLAYER_BGM_MAIN, fade)`.
fn stop_bgm(play: &mut PlayState, fade: u8) {
    play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, fade));
}

/// A sister `f`, who's another than the one updating; nothing if she isn't there.
fn sister(play: &mut PlayState, who: Who, f: impl FnOnce(&mut BossTw)) {
    with_tw(play, who, f);
}

/// Where a sister is.
fn sister_pos(play: &mut PlayState, who: Who) -> Vec3 {
    with_tw(play, who, |s| s.actor.world_pos).unwrap_or(Vec3::ZERO)
}

/// The two of them round the room's middle, `radius` off and 400 up, Koume at `angle`
/// (`TwinrovaIntroCS`'s end, `TwinrovaMergeCS`).
fn circle_sisters(play: &mut PlayState, angle: f32, radius: f32, world_rot: bool) {
    let p = turned(angle, Vec3::new(radius, 400.0, 0.0));
    let yaw = (angle / PI) * 0x8000 as f32;
    for (who, pos, yaw) in [(Who::Koume, p, yaw), (Who::Kotake, Vec3::new(-p.x, p.y, -p.z), yaw + 0x8000 as f32)] {
        sfx_of(play, who, NA_SE_EN_TWINROBA_FLY - SFX_FLAG);
        sister(play, who, |s| {
            s.actor.world_pos = pos;
            s.actor.shape_rot.y = f2s(yaw);
            if world_rot {
                s.actor.world_rot.y = s.actor.shape_rot.y;
            }
        });
    }
}

impl BossTw {
    /// `Cutscene_StartManual`, `Player_SetCsActionWithHaltedActors(mode)`, a sub camera.
    fn start_cs(&mut self, play: &mut PlayState, mode: u8) {
        play.start_manual();
        player_cs(play, mode);
        self.cam.start(play);
    }

    /// The main camera back where this one is, `Cutscene_StopManual`, `PLAYER_CSACTION_7`.
    fn stop_cs(&mut self, play: &mut PlayState) {
        self.cam.finish(play);
        play.stop_manual();
        player_cs(play, PLAYER_CSACTION_7);
    }

    /// `Animation_MorphToPlayOnce` of a sister's `skelAnime`, its last frame in this one's
    /// `workf[ANIM_SW_TGT]`.
    fn sister_play_once(&mut self, play: &mut PlayState, who: Who, name: &str, morph: f32) {
        let last = with_tw(play, who, |s| {
            s.morph_to_play_once(name, morph);
            s.last_frame(name)
        });
        self.workf[ANIM_SW_TGT] = last.unwrap_or(0.0);
    }

    /// `Animation_OnFrame` of a sister's `skelAnime` at `workf[ANIM_SW_TGT]`: she flies on.
    fn sister_anim_done(&mut self, play: &mut PlayState, who: Who) {
        let at = self.workf[ANIM_SW_TGT];
        let done = with_tw(play, who, |s| {
            let done = s.skel.on_frame(at);
            if done {
                s.morph_to_loop(FLY, 0.0);
            }
            done
        });
        if done == Some(true) {
            self.workf[ANIM_SW_TGT] = 1000.0;
        }
    }

    /// `BossTw_TwinrovaSetupMergeCS`.
    pub(crate) fn twinrova_setup_merge_cs(&mut self, _play: &mut PlayState) {
        self.action = Action::TwinrovaMergeCS;
        self.cs_state2 = 0;
        self.cs_state1 = 0;
    }

    /// `BossTw_TwinrovaMergeCS`: the sisters round and round each other till they're one.
    pub(crate) fn twinrova_merge_cs(&mut self, play: &mut PlayState) {
        if self.cs_state2 == 0 {
            self.cs_state2 = 1;
            self.start_cs(play, PLAYER_CSACTION_57);
            self.sub_cam_dist = 800.0;
            self.sub_cam_yaw = PI;
            for who in [Who::Koume, Who::Kotake] {
                sister(play, who, |s| {
                    s.actor.world_rot.x = 0;
                    s.actor.shape_rot.x = 0;
                });
            }
            self.workf[UNK_F9] = 0.0;
            self.workf[UNK_F10] = 0.0;
            self.workf[UNK_F11] = 600.0;
            stop_bgm(play, 200);
            self.work[CS_TIMER_2] = 0;
        }
        match self.cs_state2 {
            1 => {
                match self.work[CS_TIMER_2] {
                    20 => play.start_textbox(0x6059, None),
                    80 => play.start_textbox(0x605A, None),
                    _ => {}
                }
                self.cam.at = Vec3::new(0.0, 440.0, 0.0);
                self.cam.eye = turned(self.sub_cam_yaw, Vec3::new(0.0, 0.0, self.sub_cam_dist));
                self.cam.eye.y = 300.0;
                approach_f(&mut self.sub_cam_yaw, 0.3, 0.02, 0.03);
                approach_f(&mut self.sub_cam_dist, 200.0, 0.1, 5.0);
            }
            2 => {
                let p = turned(self.sub_cam_yaw, Vec3::new(0.0, 0.0, self.sub_cam_dist));
                self.cam.eye.x = p.x;
                self.cam.eye.z = p.z;
                let rate = self.cam.vel_factor;
                approach_f(&mut self.cam.eye.y, 420.0, 0.1, rate * 20.0);
                approach_f(&mut self.cam.at.y, 470.0, 0.1, rate * 6.0);
                approach_f(&mut self.sub_cam_yaw, 0.3, 0.02, 0.03);
                approach_f(&mut self.sub_cam_dist, 60.0, 0.1, rate * 32.0);
                approach_f(&mut self.cam.vel_factor, 1.0, 1.0, 0.1);
            }
            _ => {}
        }
        if self.cam.id != SUB_CAM_ID_DONE {
            let (at, eye) = if self.unk_5f9 { (self.sub_cam_at2, self.sub_cam_eye2) } else { (self.cam.at, self.cam.eye) };
            play.camera_set_at_eye(self.cam.id, at, eye);
        }
        match self.cs_state1 {
            0 => self.merge_sisters(play),
            1 | 2 => self.merged(play),
            _ => {}
        }
    }

    /// `TwinrovaMergeCS`, `csState1` 0: the sisters.
    fn merge_sisters(&mut self, play: &mut PlayState) {
        circle_sisters(play, self.workf[UNK_F9], self.workf[UNK_F11], false);
        approach_f(&mut self.workf[UNK_F11], 0.0, 0.1, 7.0);
        self.workf[UNK_F9] -= self.workf[UNK_F10];
        approach_f(&mut self.workf[UNK_F10], 0.5, 1.0, 0.0039999997);
        if self.workf[UNK_F11] < 10.0 {
            if self.work[PLAYED_CHRG_SFX] == 0 {
                sfx_of(play, Who::Koume, NA_SE_EN_TWINROBA_POWERUP);
                self.work[PLAYED_CHRG_SFX] = 1;
            }
            let scale = with_tw(play, Who::Koume, |s| {
                approach_f(&mut s.actor.scale.x, 0.005000001, 1.0, 0.0003750001);
                s.actor.scale.x
            })
            .unwrap_or(0.0);
            // A ball of flames, as wide as she still is.
            for _ in 0..4 {
                let r = scale * 3000.0;
                let y = play.rand.centered_float(r * 2.0);
                let size = play.rand.zero_float(5.0) + 10.0;
                let args = play.rand.zero_float(1.99) as i16;
                add_merge_flame(play, Vec3::new(3000.0, 400.0 + y, 0.0), size, (r * r - y * y).sqrt(), args);
            }
            if scale <= 0.0051 {
                self.actor.world_pos.y = 400.0;
                for _ in 0..50 {
                    let vel = centered(play, 20.0);
                    let size = play.rand.zero_float(10.0) + 25.0;
                    add_flame(play, self.actor.world_pos + vel, vel, Vec3::ZERO, size, (vel.x < 0.0) as i16);
                }
                self.cs_state1 = 1;
                self.visible = true;
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                self.actor.shape_rot.y = 0;
                sister(play, Who::Kotake, |s| s.setup_wait());
                sister(play, Who::Koume, |s| s.setup_wait());
                self.actor.scale = Vec3::ZERO;
                self.play_once_to_end("gTwinrovaIntroAnim", 0.0);
                self.timers[0] = 50;
                player_cs(play, PLAYER_CSACTION_2);
                audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_TRANSFORM);
                play_bgm(play, NA_BGM_BOSS);
            }
        }
        let scale = with_tw(play, Who::Koume, |s| s.actor.scale.x).unwrap_or(0.0);
        sister(play, Who::Koume, |s| s.actor.scale = Vec3::splat(scale));
        sister(play, Who::Kotake, |s| s.actor.scale = Vec3::splat(scale));
    }

    /// `TwinrovaMergeCS`, `csState1` 1 (falling to 2): Twinrova, Link's face, her wink.
    fn merged(&mut self, play: &mut PlayState) {
        if self.cs_state1 == 1 {
            if self.anim_done() {
                self.morph_to_loop("gTwinrovaHoverAnim", -15.0);
            }
            st(play).env_type = -1;
            play.env_ctx.light_setting = 4;
            approach_f(&mut play.env_ctx.light_blend, 1.0, 1.0, 0.1);
        }
        self.skel.update();
        approach_f(&mut self.actor.scale.x, 0.0069999993, 1.0, 0.0006999999);
        self.actor.scale = Vec3::splat(self.actor.scale.x);
        if self.timers[0] == 1 {
            self.cs_state2 = 2;
            self.cam.vel_factor = 0.0;
            self.timers[1] = 65;
            self.timers[2] = 90;
            self.timers[3] = 50;
            let pos = Vec3::new(0.0, 240.0, 270.0);
            with_player(play, |p| {
                p.actor.world_pos = pos;
                p.actor.world_rot.y = -0x8000;
                p.actor.shape_rot.y = -0x8000;
            });
            self.sub_cam_eye2 = Vec3::new(0.0, 290.0, 222.0);
            self.sub_cam_at2 = pos + Vec3::new(0.0, 54.0, 0.0);
        }
        if self.timers[3] == 19 {
            player_cs(play, PLAYER_CSACTION_5);
        }
        if self.timers[3] == 16 {
            player_voice(play, NA_SE_VO_LI_SURPRISE);
        }
        self.unk_5f9 = self.timers[3] != 0 && self.timers[3] < 20;
        if self.unk_5f9 {
            approach_f(&mut self.sub_cam_eye2.z, 242.0, 0.2, 100.0);
        }
        if self.timers[1] == 8 {
            self.work[TW_BLINK_IDX] = 8;
            play.audio.play_sfx_centered(NA_SE_EN_TWINROBA_YOUNG_WINK);
        }
        if self.timers[2] == 4 {
            st(play).env_type = 0;
            play.env_ctx.prev_light_setting = 5;
        }
        if self.timers[2] == 1 {
            self.stop_cs(play);
            self.cs_state2 = SUB_CAM_ID_DONE;
            self.work[TW_PLLR_IDX] = 0;
            self.target_pos = TWINROVA_PILLAR_POS[0];
            self.twinrova_setup_fly(play);
        }
    }

    /// `BossTw_SetupDeathCS`.
    fn setup_death_cs(&mut self, timer: i16) {
        self.action = Action::DeathCS;
        self.morph_to_loop(IDLE_LOOP, -3.0);
        self.unk_5f8 = false;
        self.work[CS_TIMER_2] = timer;
    }

    /// `BossTw_DeathCS`, a sister's: paler as she goes.
    pub(crate) fn death_cs(&mut self, play: &mut PlayState) {
        if self.timers[0] == 0 {
            self.skel.update();
        }
        approach_s(&mut self.actor.shape_rot.y, self.work[YAW_TGT], 5, f2s(self.rotate_speed));
        approach_f(&mut self.rotate_speed, 20480.0, 1.0, 1000.0);
        if with_tw(play, Who::Twinrova, |t| t.work[CS_TIMER_2] > 140) == Some(true) {
            self.approach_fog([100.0, 255.0, 255.0, 850.0, 1099.0], 15.0);
        }
    }

    /// `BossTw_SetupCSWait`: unseen until the intro.
    pub(crate) fn setup_cs_wait(&mut self) {
        self.action = Action::CSWait;
        self.visible = false;
        self.actor.world_pos.y = -2000.0;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
    }

    /// `BossTw_TwinrovaSetupIntroCS`.
    pub(crate) fn twinrova_setup_intro_cs(&mut self) {
        self.action = Action::TwinrovaIntroCS;
        self.visible = false;
        self.actor.world_pos.y = -2000.0;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
    }

    /// The intro's camera on its way to `eye`, `at`: `dist_step` of what's left a frame.
    fn intro_shot(&mut self, eye: Vec3, at: Vec3, dist_step: f32) {
        self.cam.eye_next = eye;
        self.cam.at_next = at;
        // subCamEyeVel, subCamAtVel.
        self.cam.set_speed(1.0);
        self.sub_cam_dist_step = dist_step;
        self.work[CS_TIMER_1] = 0;
    }

    /// `BossTw_TwinrovaIntroCS`: the sigils on two of the pillars, Koume's shot (2 to 4), Kotake's (10 to
    /// 12), both in the air (20).
    pub(crate) fn twinrova_intro_cs(&mut self, play: &mut PlayState) {
        let mut update_cam = false;
        if self.cs_sfx_timer > 220 && self.cs_sfx_timer < 630 {
            play.audio.play_sfx_centered(NA_SE_EN_TWINROBA_UNARI - SFX_FLAG);
        }
        if self.cs_sfx_timer == 180 {
            self.sfx_at_vec(play, SFX_VEC_FAR, NA_SE_EN_TWINROBA_LAUGH);
            self.sfx_at_vec(play, SFX_VEC_FAR, NA_SE_EN_TWINROBA_LAUGH2);
            play_bgm(play, NA_BGM_KOTAKE_KOUME);
        }
        self.cs_sfx_timer = self.cs_sfx_timer.wrapping_add(1);
        match self.cs_state2 {
            0 => {
                self.cs_sfx_timer = 0;
                let p = link(play).pos;
                if p.x * p.x + p.z * p.z < 150.0 * 150.0 {
                    with_player(play, |p| {
                        p.actor.world_pos.x = 0.0;
                        p.actor.world_pos.z = 0.0;
                    });
                    self.cs_state2 = 1;
                    self.start_cs(play, PLAYER_CSACTION_57);
                    self.cam.eye = Vec3::new(0.0, 350.0, 200.0);
                    self.cam.at = Vec3::new(0.0, 270.0, 0.0);
                    self.intro_shot(Vec3::new(450.0, 900.0, 530.0), Vec3::new(0.0, 240.0, 140.0), 0.05);
                }
            }
            1 => {
                update_cam = true;
                if self.work[CS_TIMER_1] == 30 {
                    play.start_textbox(0x6048, None);
                }
                approach_f(&mut self.cam.vel_factor, 0.01, 1.0, 0.0001);
                if self.work[CS_TIMER_1] > 100 {
                    play.env_ctx.light_setting = 0;
                    approach_f(&mut play.env_ctx.light_blend, 1.0, 1.0, 0.03);
                }
                if self.work[CS_TIMER_1] == 180 {
                    play.audio.play_sfx_centered(NA_SE_EN_TWINROBA_APPEAR_MS);
                }
                if self.work[CS_TIMER_1] > 180 {
                    self.spawn_portal_scale = 0.05;
                    approach_f(&mut self.spawn_portal_alpha, 255.0, 1.0, 5.0);
                    if self.work[CS_TIMER_1] >= 236 {
                        self.intro_appear(play, Who::Koume);
                    }
                }
            }
            2 | 10 => {
                let (who, side) = self.intro_sister();
                sister(play, who, |s| {
                    s.skel.update();
                    approach_f(&mut s.actor.world_pos.y, 240.0, 0.05, 5.0);
                });
                self.cam.eye.x -= 0.2;
                self.cam.eye.z += 0.2 * side;
                if self.work[CS_TIMER_1] > 50 {
                    self.cs_state2 += 1;
                    self.intro_shot(Vec3::new(-30.0, 260.0, 530.0 * side), Vec3::new(0.0, 265.0, 580.0 * side), 0.1);
                    self.cam.vel_factor = 0.0;
                }
            }
            3 | 11 => {
                let (who, side) = self.intro_sister();
                update_cam = true;
                sister(play, who, |s| {
                    s.skel.update();
                    approach_f(&mut s.actor.world_pos.y, 240.0, 0.05, 5.0);
                });
                approach_f(&mut self.cam.vel_factor, 1.0, 1.0, 0.02);
                if self.work[CS_TIMER_1] == 30 {
                    play.start_textbox(if who == Who::Koume { 0x6049 } else { 0x604A }, None);
                }
                if self.work[CS_TIMER_1] > 80 {
                    self.cs_state2 += 1;
                    self.actor.speed_xz = 0.0;
                    let at = sister_pos(play, who) + Vec3::new(0.0, 20.0, 0.0);
                    self.intro_shot(Vec3::new(-80.0, 260.0, 430.0 * side), at, 0.05);
                    self.cam.vel_factor = 0.0;
                    self.sister_play_once(play, who, "gTwinrovaKotakeKoumeIdleEndAnim", 0.0);
                }
            }
            4 | 12 => {
                update_cam = true;
                self.intro_change(play);
            }
            20 => self.intro_end(play),
            _ => {}
        }
        if self.cam.id != SUB_CAM_ID_DONE {
            if update_cam {
                let (step, rate) = (self.sub_cam_dist_step, self.cam.vel_factor);
                for k in 0..3 {
                    approach_f(&mut self.cam.eye[k], self.cam.eye_next[k], step, self.cam.eye_vel[k] * rate);
                    approach_f(&mut self.cam.at[k], self.cam.at_next[k], step, self.cam.at_vel[k] * rate);
                }
            }
            play.camera_set_at_eye(self.cam.id, self.cam.at, self.cam.eye);
        }
    }

    /// The intro's sister and which way of the room she is: Koume at +z (states 2 to 4), Kotake at -z.
    fn intro_sister(&self) -> (Who, f32) {
        if self.cs_state2 < 10 { (Who::Koume, 1.0) } else { (Who::Kotake, -1.0) }
    }

    /// Up out of her sigil (into states 2 and 10).
    fn intro_appear(&mut self, play: &mut PlayState, who: Who) {
        self.cs_state2 = if who == Who::Koume { 2 } else { 10 };
        let (_, side) = self.intro_sister();
        sister(play, who, |s| {
            s.visible = true;
            s.morph_to_loop(IDLE_LOOP, 0.0);
            s.actor.world_pos = Vec3::new(0.0, 80.0, 600.0 * side);
            let yaw = if side > 0.0 { -0x8000 } else { 0 };
            s.actor.world_rot.y = yaw;
            s.actor.shape_rot.y = yaw;
            s.actor.scale = Vec3::splat(0.014999999);
        });
        self.cam.eye = Vec3::new(-30.0, 260.0, 470.0 * side);
        self.cam.at = Vec3::new(0.0, 270.0, 600.0 * side);
        self.work[CS_TIMER_1] = 0;
    }

    /// `TwinrovaIntroCS`'s states 4 and 12: she spins up into the air and her head takes fire.
    fn intro_change(&mut self, play: &mut PlayState) {
        let (who, side) = self.intro_sister();
        let koume = who == Who::Koume;
        let speed = self.actor.speed_xz;
        let y = with_tw(play, who, |s| {
            s.skel.update();
            let y = s.actor.world_pos.y;
            approach_f(&mut s.actor.world_pos.y, 350.0, 0.1, speed);
            y
        });
        self.cam.at_next.y = y.unwrap_or(0.0) + 20.0;
        approach_f(&mut self.actor.speed_xz, 9.0, 1.0, 0.9);
        approach_f(&mut self.cam.vel_factor, 1.0, 1.0, 0.02);
        let timer = self.work[CS_TIMER_1];
        if timer < 30 {
            if timer % 8 == 0 {
                sfx_of(play, who, NA_SE_EN_TWINROBA_ROLL);
            }
            self.intro_turn(play, who);
            approach_f(&mut self.sub_cam_yaw_step, 12288.0, 1.0, 384.0);
            self.sister_anim_done(play, who);
            return;
        }
        if timer < 45 {
            if koume {
                play.env_ctx.prev_light_setting = 0;
            }
            play.env_ctx.light_setting = if koume { 2 } else { 3 };
            play.env_ctx.light_blend = 1.0;
        } else {
            approach_f(&mut play.env_ctx.light_blend, 0.0, 1.0, 0.1);
        }
        if timer == 30 {
            let at = sister_pos(play, who);
            for _ in 0..50 {
                let pos = at + centered(play, 50.0);
                let vel = centered(play, 20.0);
                let size = play.rand.zero_float(10.0) + 25.0;
                add_flame(play, pos, vel, Vec3::ZERO, size, koume as i16);
            }
            sfx_of(play, who, NA_SE_EN_TWINROBA_TRANSFORM);
            play.env_ctx.light_blend = 0.0;
        }
        if timer < 35 {
            self.intro_turn(play, who);
            return;
        }
        if timer < 50 {
            let target = (sin_s((timer as i32 * 0x4200) as i16) * 20.0) / 10000.0 + 0.024999999;
            sister(play, who, |s| approach_f(&mut s.actor.scale.x, target, 1.0, 0.005));
        } else {
            if timer == 50 {
                self.sister_play_once(play, who, "gTwinrovaKotakeKoumeLaughAnim", -5.0);
            }
            if timer == 60 {
                sfx_of(play, who, if koume { NA_SE_EN_TWINROBA_LAUGH } else { NA_SE_EN_TWINROBA_LAUGH2 });
            }
            self.sister_anim_done(play, who);
            sister(play, who, |s| approach_f(&mut s.actor.scale.x, 0.024999999, 0.1, 0.005));
        }
        sister(play, who, |s| {
            s.actor.scale = Vec3::splat(s.actor.scale.x);
            s.actor.shape_rot.y = if side > 0.0 { -0x8000 } else { 0 };
            s.unk_5f8 = true;
        });
        if timer == 100 {
            if koume {
                self.sub_cam_yaw_step = 0.0;
                self.intro_appear(play, Who::Kotake);
            } else {
                self.cs_state2 = 20;
                self.work[CS_TIMER_1] = 0;
                self.workf[UNK_F11] = 600.0;
                self.cam.eye = Vec3::new(800.0, 300.0, 0.0);
                self.cam.at = Vec3::new(0.0, 400.0, 0.0);
                self.workf[UNK_F9] = -PI / 2.0;
                self.workf[UNK_F10] = 0.0;
                self.cam.eye_vel.x = 0.0;
                self.spawn_portal_alpha = 0.0;
            }
        }
    }

    /// `shape.rot.y += (s16)this->subCamYawStep`.
    fn intro_turn(&mut self, play: &mut PlayState, who: Who) {
        let step = f2s(self.sub_cam_yaw_step);
        sister(play, who, |s| s.actor.shape_rot.y = s.actor.shape_rot.y.wrapping_add(step));
    }

    /// `TwinrovaIntroCS`'s state 20: the two of them in the air, the name, the fight.
    fn intro_end(&mut self, play: &mut PlayState) {
        let timer = self.work[CS_TIMER_1];
        if timer > 20 && timer < 120 {
            play.env_ctx.light_setting = 1;
            approach_f(&mut play.env_ctx.light_blend, 1.0, 1.0, 0.015);
        }
        if timer == 90 {
            stop_bgm(play, 90);
        }
        if timer == 120 {
            st(play).env_type = 0;
            play.env_ctx.prev_light_setting = 1;
            play.env_ctx.light_setting = 1;
            play.env_ctx.light_blend = 0.0;
            if let Some(&(object, offset, w, h)) = BOSS_NAMES.iter().find(|n| n.0 == OBJECT) {
                play.title_ctx.init_boss_name(object, offset, 160, 180, w, h);
            }
            play.save.set_event_chk_inf(EVENTCHKINF_BEGAN_TWINROVA_BATTLE);
            play_bgm(play, NA_BGM_BOSS);
        }
        let vel = &mut self.cam.eye_vel.x;
        if timer >= 160 {
            if timer == 160 {
                *vel = 0.0;
            }
            approach_f(&mut self.cam.eye.x, 0.0, 0.05, *vel * 0.5);
            approach_f(&mut self.cam.eye.z, 1000.0, 0.05, *vel);
            approach_f(vel, 40.0, 1.0, 1.0);
        } else {
            approach_f(&mut self.cam.eye.x, 300.0, 0.05, *vel);
            approach_f(vel, 5.0, 1.0, 0.5);
        }
        if timer < 200 {
            circle_sisters(play, self.workf[UNK_F9], self.workf[UNK_F11], true);
            approach_f(&mut self.workf[UNK_F11], 80.0, 0.1, 5.0);
            self.workf[UNK_F9] -= self.workf[UNK_F10];
            approach_f(&mut self.workf[UNK_F10], 0.19999999, 1.0, 0.0019999994);
        }
        if timer == 200 {
            for (who, x) in [(Who::Koume, 600.0), (Who::Kotake, -600.0)] {
                sister(play, who, |s| {
                    s.action = Action::FlyTo;
                    s.target_pos = Vec3::new(x, 400.0, 0.0);
                    s.timers[0] = 100;
                });
            }
        }
        if timer == 260 {
            self.stop_cs(play);
            self.cs_state2 = SUB_CAM_ID_DONE;
            self.setup_wait();
        }
    }

    /// `BossTw_TwinrovaSetupDeathCS`.
    pub(crate) fn twinrova_setup_death_cs(&mut self, play: &mut PlayState) {
        self.action = Action::TwinrovaDeathCS;
        self.morph_to_loop("gTwinrovaDamageAnim", -3.0);
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.cs_state1 = 0;
        self.cs_state2 = 0;
        self.work[CS_TIMER_1] = 0;
        self.work[CS_TIMER_2] = 0;
        self.work[INVINC_TIMER] = 10000;
        for who in [Who::Koume, Who::Kotake] {
            let timer = play.rand.zero_float(20.0) as i16;
            sister(play, who, |s| s.setup_death_cs(timer));
        }
        sister(play, Who::Kotake, |s| s.timers[0] = 8);
        self.workf[UNK_F19] = 1.0;
    }

    /// `BossTw_DeathCSMsgSfx`: what they say, and do, to each other; then up to heaven.
    fn death_cs_msg_sfx(&mut self, play: &mut PlayState) {
        let timer = self.work[CS_TIMER_2];
        let turn = |play: &mut PlayState, who, yaw| {
            sister(play, who, |s| {
                s.work[YAW_TGT] = yaw;
                s.rotate_speed = 0.0;
            });
        };
        // kotakeAnim, koumeAnim.
        let (kotake, koume) = match timer {
            80 => (0, 1),
            140 | 350 | 400 => (2, 2),
            170 => (3, 0),
            270 => (0, 3),
            380 | 860 => (3, 3),
            430 | 530 => (0, 4),
            480 => (4, 0),
            500 => (0, 2),
            _ => (0, 0),
        };
        match timer {
            170 => {
                turn(play, Who::Kotake, -0x4000);
                sfx_of(play, Who::Kotake, NA_SE_EN_TWINROBA_SENSE);
            }
            270 => {
                turn(play, Who::Koume, 0x4000);
                sfx_of(play, Who::Koume, NA_SE_EN_TWINROBA_SENSE);
            }
            350 => {
                turn(play, Who::Koume, 0);
                turn(play, Who::Kotake, 0);
            }
            480 => sister(play, Who::Kotake, |s| s.work[YAW_TGT] = -0x4000),
            530 => sister(play, Who::Koume, |s| s.work[YAW_TGT] = 0x4000),
            820 => stop_bgm(play, 80),
            900 => {
                sfx_of(play, Who::Koume, NA_SE_EN_TWINROBA_DIE);
                sfx_of(play, Who::Kotake, NA_SE_EN_TWINROBA_DIE);
            }
            _ => {}
        }
        if timer > 440 && timer < 860 {
            play.audio.play_sfx_centered(NA_SE_EN_TWINROBA_FIGHT - SFX_FLAG);
        }
        let text = match timer {
            80 => 0x604B,
            170 => 0x604C,
            290 => 0x604D,
            430 => 0x604E,
            480 => 0x604F,
            530 => 0x6050,
            580 => 0x6051,
            620 => 0x6052,
            660 => 0x6053,
            700 => 0x6054,
            740 => 0x6055,
            780 => 0x6056,
            820 => 0x6057,
            930 => 0x6058,
            _ => 0,
        };
        if text != 0 {
            play.start_textbox(text, None);
        }
        for (who, anim) in [(Who::Kotake, kotake), (Who::Koume, koume)] {
            if anim != 0 {
                sister(play, who, |s| s.morph_to_loop(DEATH_ANIMS[anim - 1], -5.0));
            }
        }
        if (120..500).contains(&timer) {
            approach_f(&mut self.workf[UNK_F18], 255.0, 0.1, 5.0);
        }
        if timer >= 150 {
            let wave = |t: i16, step: i32| (t as i32 * step) as i16;
            let koume_halo = sin_s(wave(self.work[CS_TIMER_1], 2000)) * 0.05 + 0.4;
            let kotake_halo = cos_s(wave(self.work[CS_TIMER_1], 1700)) * 0.05 + 0.4;
            sister(play, Who::Koume, |s| approach_f(&mut s.workf[UNK_F17], koume_halo, 0.1, 0.01));
            sister(play, Who::Kotake, |s| approach_f(&mut s.workf[UNK_F17], kotake_halo, 0.1, 0.01));
            let speed = self.actor.speed_xz;
            if timer >= 880 {
                sister(play, Who::Kotake, |s| approach_f(&mut s.actor.world_pos.y, 2000.0, 1.0, speed));
                sister(play, Who::Koume, |s| approach_f(&mut s.actor.world_pos.y, 2000.0, 1.0, speed));
                approach_f(&mut self.actor.speed_xz, 10.0, 1.0, 0.25);
                if timer >= 930 {
                    approach_f(&mut self.workf[UNK_F19], 5.0, 1.0, 0.05);
                    approach_f(&mut self.workf[UNK_F18], 0.0, 1.0, 3.0);
                }
                audio_play_actor_sfx2(play, NA_SE_EV_GOTO_HEAVEN - SFX_FLAG);
            } else {
                let (a, b) = (cos_s(wave(timer, 1700)) * 4.0, sin_s(wave(timer, 1500)) * 4.0);
                sister(play, Who::Kotake, |s| approach_f(&mut s.actor.world_pos.y, 20.0 + (263.0 + a), 0.1, speed));
                sister(play, Who::Koume, |s| approach_f(&mut s.actor.world_pos.y, 20.0 + (263.0 + b), 0.1, speed));
                approach_f(&mut self.actor.speed_xz, 1.0, 1.0, 0.05);
            }
        }
    }

    /// `BossTw_TwinrovaDeathCS`: she shrinks into two balls (`csState1`), and the camera's shots
    /// (`csState2`) with the sisters come back (3).
    pub(crate) fn twinrova_death_cs(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.work[UNK_S8] = (self.work[UNK_S8] + 20).min(255);
        approach_f(&mut self.workf[UNK_F12], 0.0, 1.0, 0.05);
        self.unk_5f8 = true;
        if self.cs_state1 == 0 {
            self.shrink_to_death(play);
        }
        match self.cs_state2 {
            0 => {
                self.cs_state2 = 1;
                let (eye, at) = (play.game_camera.eye, play.game_camera.at);
                self.start_cs(play, PLAYER_CSACTION_8);
                self.cam.eye = eye;
                self.cam.at = at;
                stop_bgm(play, 1);
            }
            1 => {
                let pos = self.actor.world_pos;
                let yaw = self.actor.world_rot.y;
                approach_vec(&mut self.cam.eye, Vec3::new(sin_s(yaw) * 200.0 + pos.x, 300.0, cos_s(yaw) * 200.0 + pos.z), 0.1, 50.0);
                approach_vec(&mut self.cam.at, pos, 0.1, 50.0);
                if self.work[CS_TIMER_1] == 170 {
                    self.cs_state2 = 2;
                    self.work[CS_TIMER_2] = 0;
                    self.sub_cam_dist = 170.0;
                    self.cam.eye = Vec3::new(0.0, 260.0, 170.0);
                    self.cam.at = Vec3::new(0.0, 263.0 + 17.0, 0.0);
                    with_player(play, |p| {
                        p.actor.shape_rot.y = -0x8000;
                        p.actor.world_pos = Vec3::new(-40.0, 240.0, 90.0);
                    });
                    for (who, x) in [(Who::Koume, -37.0), (Who::Kotake, 37.0)] {
                        sister(play, who, |s| {
                            s.actor.world_pos = Vec3::new(x, 263.0, 0.0);
                            s.work[YAW_TGT] = 0;
                            s.actor.shape_rot.x = 0;
                            s.actor.shape_rot.y = 0;
                        });
                    }
                    // Player looks at Koume.
                    let koume = handle(play, Who::Koume);
                    play.player_set_cs_action_with_halted_actors(koume, PLAYER_CSACTION_1);
                    sister(play, Who::Koume, |s| s.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED);
                }
            }
            2 if self.work[CS_TIMER_2] == 100 => {
                let at = [(sister_pos(play, Who::Koume), 1), (sister_pos(play, Who::Kotake), 0)];
                for _ in 0..50 {
                    for (pos, args) in at {
                        let vel = centered(play, 3.0);
                        let size = play.rand.zero_float(2.0) + 5.0;
                        add_flame(play, pos + vel * 2.0, vel, Vec3::ZERO, size, args);
                    }
                }
                for who in [Who::Koume, Who::Kotake] {
                    sister(play, who, |s| {
                        s.actor.scale = Vec3::ZERO;
                        s.visible = true;
                    });
                }
                play.audio.play_sfx_centered(NA_SE_EN_TWINROBA_TRANSFORM);
                play_bgm(play, NA_BGM_KOTAKE_KOUME);
                self.cs_state2 = 3;
                self.work[CS_TIMER_2] = 0;
                self.sub_cam_yaw = 0.0;
                self.sub_cam_yaw_step = 0.0;
                self.actor.speed_xz = 0.0;
                self.sub_cam_dist_step = 0.0;
            }
            3 => self.farewell(play),
            4 => st(play).env_type = 0,
            _ => {}
        }
        if self.cam.id != SUB_CAM_ID_DONE {
            play.camera_set_at_eye(self.cam.id, self.cam.at, self.cam.eye);
        }
    }

    /// `TwinrovaDeathCS`, `csState1` 0: spinning, smaller and smaller, into the two balls.
    fn shrink_to_death(&mut self, play: &mut PlayState) {
        let timer = self.work[CS_TIMER_1];
        if timer == 15 {
            self.morph_to_play_once("gTwinrovaDeathAnim", -3.0);
        }
        if timer >= 15 {
            approach_f(&mut self.actor.world_pos.y, 400.0, 0.05, 10.0);
        }
        if timer >= 55 {
            if timer == 55 {
                play.env_ctx.light_blend = 0.0;
            }
            st(play).env_type = -1;
            play.env_ctx.prev_light_setting = 5;
            play.env_ctx.light_setting = 0;
            approach_f(&mut play.env_ctx.light_blend, 1.0, 1.0, 0.015);
            approach_f(&mut self.actor.scale.x, 0.00024999998, 0.1, 0.00005);
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_add(f2s(self.actor.speed_xz));
            self.workf[UNK_F13] += self.actor.speed_xz;
            if self.workf[UNK_F13] > 65536.0 {
                self.workf[UNK_F13] -= 65536.0;
                audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_ROLL);
            }
            approach_f(&mut self.actor.speed_xz, 12288.0, 1.0, 256.0);
            if timer == 135 {
                play.audio.play_sfx_centered(NA_SE_EN_TWINROBA_TRANSFORM);
                for _ in 0..100 {
                    let vel = centered(play, 5.0);
                    let size = play.rand.zero_float(2.0) + 5.0;
                    let args = play.rand.zero_float(1.99) as i16;
                    add_flame(play, self.actor.world_pos + vel, vel, Vec3::ZERO, size, args);
                }
                self.cs_state1 = 1;
                self.visible = false;
                self.actor.scale.x = 0.0;
                self.spawn_death_balls(play);
                self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            }
        }
        self.actor.scale = Vec3::splat(self.actor.scale.x);
    }

    /// The balls, each a quarter turn off her own yaw (`BossTw_Init`'s, which reads `sTwinrovaPtr`'s).
    fn spawn_death_balls(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        for (params, turn) in [(TW_DEATHBALL_KOUME, -0x4000), (TW_DEATHBALL_KOTAKE, 0x4000)] {
            let yaw = self.actor.world_rot.y.wrapping_add(turn);
            match play.actor_spawn_as_child(&mut self.actor, ACTOR_BOSS_TW, pos, [0; 3], params) {
                Ok(h) => {
                    if let Some(a) = play.actors.actor_mut(h) {
                        a.world_rot.y = yaw;
                    }
                }
                Err(e) => log::warn!("Boss_Tw: ball {params} not spawned: {e:?}"),
            }
        }
    }

    /// `TwinrovaDeathCS`, `csState2` 3: 1020 frames of the sisters, then the warp, the heart container
    /// and the room's clear flag.
    fn farewell(&mut self, play: &mut PlayState) {
        self.death_cs_msg_sfx(play);
        let timer = self.work[CS_TIMER_2];
        play.env_ctx.prev_light_setting = 1;
        if timer < 150 {
            play.env_ctx.light_setting = 0;
            approach_f(&mut play.env_ctx.light_blend, 0.0, 1.0, 0.1);
        } else {
            play.env_ctx.light_setting = 6;
            let target = sin_s((timer as i32 * 4096) as i16) / 4.0 + 0.75;
            approach_f(&mut play.env_ctx.light_blend, target, 1.0, 0.1);
        }
        let koume_y = sister_pos(play, Who::Koume).y;
        approach_f(&mut self.cam.at.y, koume_y + 17.0, 0.05, 10.0);
        if timer >= 50 {
            approach_f(&mut self.sub_cam_dist, 110.0, 0.05, self.sub_cam_dist_step);
            approach_f(&mut self.sub_cam_dist_step, 1.0, 1.0, 0.025);
            self.cam.eye.x = self.sub_cam_dist * self.sub_cam_yaw.sin();
            self.cam.eye.z = self.sub_cam_dist * self.sub_cam_yaw.cos();
            if timer >= 151 {
                self.sub_cam_yaw += self.sub_cam_yaw_step;
                approach_f(&mut self.sub_cam_yaw_step, if timer >= 800 { 0.0 } else { 0.015 }, 1.0, 0.0001);
            }
        }
        let scale = with_tw(play, Who::Koume, |s| {
            approach_f(&mut s.actor.scale.x, 0.009999999, 0.1, 0.001);
            s.actor.scale.x
        });
        for who in [Who::Koume, Who::Kotake] {
            sister(play, who, |s| s.actor.scale = Vec3::splat(scale.unwrap_or(0.0)));
        }
        if timer >= 1020 {
            self.stop_cs(play);
            self.cs_state2 = 4;
            play_bgm(play, NA_BGM_BOSS_CLEAR);
            self.spawn_rewards(play);
            self.actor.world_pos.y = -2000.0;
            self.workf[UNK_F18] = 0.0;
            sister(play, Who::Koume, |s| s.visible = false);
            sister(play, Who::Kotake, |s| s.visible = false);
            play.flags.set_clear(play.room_ctx.cur.num);
        }
    }
}
