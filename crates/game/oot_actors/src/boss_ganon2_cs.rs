//! `Boss_Ganon2`'s three cutscenes: the intro (`func_808FD5F4`), the first time he's down and the sword
//! picked up again (`func_80900890`), and the end (`func_8090120C`). The overlay's notes are in
//! `boss_ganon2`.
//!
//! **Zelda** (`En_Zl3` 1, `sZelda`) is told what to do by `unk_3C8` (0 to 13, `en_zl3`'s kind 1), and
//! moved, through the `zelda_*` functions here. **Link** has a cutscene action for each shot
//! (`PLAYER_CSACTION_78` to `_102`).

use eng_math::{approach_f, approach_zero_f, atan2_s, cos_s};
use glam::Vec3;
use oot_game::actor::ACTOR_FLAG_ATTENTION_ENABLED;
use oot_game::actor_ctx::ACTORCAT_ITEMACTION;
use oot_game::audio::bgm::{seq_cmd1, start_seq};
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_GANON_BOSS, NA_BGM_OPENING_GANON, SEQ_PLAYER_BGM_MAIN};
use oot_game::message::TEXT_STATE_NONE;
use oot_game::play::PlayState;
use oot_game::save::LINK_AGE_CHILD;
use oot_game::title_card::BOSS_NAMES;
use oot_game::transition::{TRANS_TRIGGER_START, TRANS_TYPE_FADE_WHITE};

use crate::bg_mori::player_pos;
use crate::bg_spot02_objects::NA_SE_EV_GRAVE_EXPLOSION;
use crate::boss_ganon2::*;
use crate::boss_ganondrof::SUB_CAM_ID_DONE;
use crate::boss_tw::{binang_to_rad_alt, player_cs, turned, with_player};
use crate::boss_va::{set_fill_screen, set_screen_fill_color};
use crate::demo_6k::NA_SE_EV_GOD_LIGHTBALL_2;
use crate::en_elf::ACTOR_EN_ELF;
use crate::en_zl3::{ACTOR_EN_ZL3, EnZl3};

/// `ENTR_CHAMBER_OF_THE_SAGES_0` (`entrance_table.h`), `CS_INDEX_2`.
pub const ENTR_CHAMBER_OF_THE_SAGES_0: u16 = 0x006B;
pub const CS_INDEX_2: u16 = 0xFFF2;

/// `sPrimColor`, `sEnvColor` of his blood (PAL 1.0 on: green).
const BLOOD: [u8; 4] = [0, 120, 0, 255];

/// `D_8090702C`, `D_80907050`: the final blow's shots, the eye and the at from Link.
const D_8090702C: [Vec3; 3] = [Vec3::new(10.0, -10.0, 0.0), Vec3::new(0.0, 0.0, -60.0), Vec3::new(70.0, -30.0, 10.0)];
const D_80907050: [Vec3; 3] = [Vec3::new(-20.0, 0.0, 0.0), Vec3::new(-15.0, 0.0, 10.0), Vec3::new(-16.0, -12.0, 40.0)];

/// `Message_GetState(&play->msgCtx) == TEXT_STATE_NONE`.
fn text_done(play: &PlayState) -> bool {
    play.message_state() == TEXT_STATE_NONE
}

/// `player->actor.world.pos.x` and `.z`, and the yaw where it's set too.
fn put_player(play: &mut PlayState, x: f32, z: f32, yaw: Option<i16>) {
    with_player(play, |p| {
        p.actor.world_pos.x = x;
        p.actor.world_pos.z = z;
        if let Some(yaw) = yaw {
            p.actor.shape_rot.y = yaw;
        }
    });
}

/// `player->actor.world.pos` and his yaw.
fn put_player_at(play: &mut PlayState, pos: Vec3, yaw: i16) {
    with_player(play, |p| p.actor.world_pos.y = pos.y);
    put_player(play, pos.x, pos.z, Some(yaw));
}

/// The room's hum behind the end: `NA_SE_EV_TIMETRIP_LIGHT - SFX_FLAG`.
fn hum(play: &mut PlayState) {
    play.audio.play_sfx_centered(NA_SE_EV_TIMETRIP_LIGHT - SFX_FLAG);
}

impl BossGanon2 {
    pub(crate) fn zelda<'a>(&self, play: &'a mut PlayState) -> Option<&'a mut EnZl3> {
        play.actors.downcast_mut::<EnZl3>(self.zelda?)
    }

    /// `sZelda->unk_3C8 = value`.
    pub(crate) fn zelda_set_3c8(&self, play: &mut PlayState, value: u8) {
        if let Some(z) = self.zelda(play) {
            z.unk_3c8 = value;
        }
    }

    /// `sZelda->actor.world.pos`.
    pub(crate) fn zelda_pos(&self, play: &mut PlayState) -> Vec3 {
        self.zelda(play).map_or(Vec3::ZERO, |z| z.actor.world_pos)
    }

    /// `sZelda->actor.world.pos = pos`, and her shape's yaw where it's set too.
    fn put_zelda(&self, play: &mut PlayState, pos: Vec3, yaw: Option<i16>) {
        if let Some(z) = self.zelda(play) {
            z.actor.world_pos = pos;
            if let Some(yaw) = yaw {
                z.actor.shape_rot.y = yaw;
            }
        }
    }

    /// `Actor_PlaySfx(&sZelda->actor, id)`.
    fn zelda_sfx(&self, play: &mut PlayState, id: u16) {
        if let Some(h) = self.zelda {
            play.audio.play_sfx_at_pos(SfxPos::Actor(h), id);
        }
    }

    /// The next of the cutscene's shots.
    fn cs_to(&mut self, shot: i16) {
        self.unk_39c = shot;
        self.unk_398 = 0;
    }

    /// `Cutscene_StartManual`, a sub camera, the main one waiting.
    fn start_cs(&mut self, play: &mut PlayState) {
        play.start_manual();
        self.cam.start(play);
    }

    /// The main camera back where this one is, `Cutscene_StopManual`, `PLAYER_CSACTION_7`.
    fn stop_cs(&mut self, play: &mut PlayState) {
        self.cam.finish(play);
        play.stop_manual();
        player_cs(play, 7);
    }

    /// The camera: the eye and the at.
    fn look(&mut self, eye: Vec3, at: Vec3) {
        self.cam.eye = eye;
        self.cam.at = at;
    }

    /// `func_808FD5F4`: the intro.
    pub(crate) fn func_808fd5f4(&mut self, play: &mut PlayState) {
        self.unk_398 += 1;
        // The light orbs' first flash is a silent one.
        let mut sp8d = false;
        // The cases in their order, each falling into the next where the C's does.
        if self.unk_39c == 0 {
            self.intro_start(play);
        }
        if self.unk_39c == 1 {
            self.intro_from_above(play);
        }
        match self.unk_39c {
            2 | 3 => self.intro_link_and_zelda(play),
            4 => {
                self.unk_339 = 4;
                let f = self.unk_410.x;
                approach_f(&mut self.cam.eye.x, -360.0, 0.1, f * 1290.0);
                approach_f(&mut self.cam.eye.z, -20.0, 0.1, f * 170.0);
                approach_f(&mut self.unk_410.x, 0.04, 1.0, 0.0005);
                if self.unk_398 == 100 {
                    self.stop_cs(play);
                    self.cs_to(5);
                }
            }
            5 => {
                self.unk_339 = 4;
                if self.actor.xz_dist_to_player < 500.0 {
                    play.with_msg(|m, f| m.close_textbox(f.audio));
                    self.cs_to(10);
                    self.start_cs(play);
                    self.intro_noise(play);
                }
            }
            10 => self.intro_noise(play),
            11 => {
                self.intro_noise_again(play);
                if self.unk_39c == 12 {
                    self.intro_burst_out(play);
                }
            }
            12 | 13 => self.intro_burst_out(play),
            14 => self.intro_float(play),
            15 => {
                self.intro_triforce(play);
                if self.unk_39c == 16 {
                    sp8d = self.intro_transform(play);
                }
            }
            16 => sp8d = self.intro_transform(play),
            17..=20 => self.intro_fall(play),
            21 => {
                self.unk_339 = 6;
                self.skel.update();
                self.unk_41c = cos_s((play.gameplay_frames as i32).wrapping_mul(0x8000) as i16) * self.unk_420;
                approach_zero_f(&mut self.unk_420, 1.0, 0.75);
                if self.unk_398 == 30 {
                    self.unk_39c = 22;
                    self.unk_30c = 10.0;
                    self.intro_swords(play);
                }
            }
            22 => self.intro_swords(play),
            23 => self.intro_strike(play),
            24 => {
                self.skel.update();
                let sword = self.effects[0].position;
                self.look(sword + Vec3::new(70.0, -30.0, 70.0), sword);
                if self.unk_398 & 3 == 0 {
                    play.audio.play_sfx_centered(NA_SE_IT_SWORD_SWING);
                }
                if self.unk_398 == 25 {
                    player_cs(play, 87);
                    self.cs_to(25);
                }
            }
            25 => {
                self.skel.update();
                let p = player_pos(play);
                self.look(Vec3::new((p.x - 40.0) + 80.0, p.y + 40.0 + 10.0, p.z + 20.0 + 10.0), Vec3::new(p.x - 20.0, ((p.y + 10.0 + 60.0) - 20.0) - 3.0, (p.z - 40.0) - 10.0));
                if self.unk_398 == 10 {
                    // The sword comes down behind the ring of fire, by Zelda.
                    let z = self.zelda_pos(play);
                    let e = &mut self.effects[0];
                    e.unk_2e = 1;
                    e.position = Vec3::new(z.x + 50.0 + 10.0, z.y + 350.0, z.z - 25.0);
                    e.velocity = Vec3::new(0.0, -30.0, 0.0);
                    self.cs_to(26);
                    self.intro_sword_down(play);
                }
            }
            26 => self.intro_sword_down(play),
            27 | 28 => self.intro_fairy(play),
            29 => self.intro_roar(play),
            _ => {}
        }
        if self.unk_30c > 4.0 && !sp8d {
            self.sfx(play, NA_SE_EN_GANON_BODY_SPARK - SFX_FLAG);
        }
        if self.cam.id != SUB_CAM_ID_DONE {
            self.cam.at.y += self.unk_41c;
            play.camera_set_at_eye_up(self.cam.id, self.cam.at, self.cam.eye, self.sub_cam_up);
        }
    }

    /// `unk_39C` 0.
    fn intro_start(&mut self, play: &mut PlayState) {
        play.start_manual();
        player_cs(play, 8);
        self.cam.start(play);
        self.unk_39c = 1;
        self.zelda = play
            .actor_spawn_as_child(&mut self.actor, ACTOR_EN_ZL3, Vec3::new(970.0, 1086.0, -200.0), [0; 3], 1)
            .inspect_err(|e| log::warn!("Boss_Ganon2: Zelda not spawned: {e:?}"))
            .ok();
        self.zelda_set_3c8(play, 0);
        self.put_zelda(play, Vec3::new(970.0, 1086.0, -214.0), Some(-0x7000));
        self.sub_cam_up = Vec3::Y;
        self.unk_398 = 0;
        self.cam.eye = Vec3::new(0.0, 1400.0, 1600.0);
        put_player_at(play, Vec3::new(970.0, 1086.0, -186.0), -0x5000);
        self.morph_to_loop("gGanondorfBurstOutAnim", 0.0);
        play.env_ctx.light_blend = 0.0;
    }

    /// `unk_39C` 1: round the arena from above.
    fn intro_from_above(&mut self, play: &mut PlayState) {
        if self.unk_398 < 70 {
            play.env_ctx.light_blend = 0.0;
        }
        self.unk_339 = 3;
        let f = self.unk_410.x;
        approach_f(&mut self.cam.eye.x, 1500.0, 0.1, f * 1500.0);
        approach_f(&mut self.cam.eye.z, -160.0, 0.1, f * 1760.0);
        approach_f(&mut self.unk_410.x, 0.0075, 1.0, 0.0001);
        self.cam.at = Vec3::new(-200.0, 1086.0, -200.0);
        if self.unk_398 == 150 {
            play.start_textbox(0x70D3, None);
        }
        if self.unk_398 > 250 && text_done(play) {
            self.cs_to(2);
            self.unk_410.x = 0.0;
            play.env_ctx.light_blend = 1.0;
        }
    }

    /// `unk_39C` 2 and 3: she speaks, and then the noise.
    fn intro_link_and_zelda(&mut self, play: &mut PlayState) {
        self.unk_339 = 4;
        if self.unk_39c == 3 {
            let y = player_pos(play).y;
            approach_f(&mut self.cam.at.y, y + 47.0 + 7.0, 0.1, 2.0);
            match self.unk_398 {
                10 => {
                    self.sfx_at(play, 0, NA_SE_EV_STONE_BOUND);
                    play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 0));
                }
                20 => {
                    self.zelda_set_3c8(play, 3);
                    player_cs(play, 80);
                }
                55 => {
                    self.cs_to(4);
                    self.unk_410.x = 0.0;
                    self.zelda_set_3c8(play, 4);
                    player_cs(play, 80);
                }
                _ => {}
            }
            return;
        }
        put_player_at(play, Vec3::new(970.0, 1086.0, -166.0), -0x5000);
        self.put_zelda(play, Vec3::new(974.0, 1086.0, -186.0), Some(-0x5000));
        match self.unk_398 {
            60 => play.start_textbox(0x70D4, None),
            40 => {
                self.zelda_set_3c8(play, 1);
                player_cs(play, 78);
            }
            85 => {
                self.zelda_set_3c8(play, 2);
                player_cs(play, 79);
            }
            _ => {}
        }
        let p = player_pos(play);
        self.cam.eye = Vec3::new(930.0, 1129.0, -181.0);
        self.cam.at.x = p.x;
        self.cam.at.z = (p.z - 15.0) + 5.0;
        if self.unk_398 > 104 {
            approach_f(&mut self.cam.at.y, p.y + 47.0 + 7.0 + 15.0, 0.1, self.unk_410.x);
            approach_f(&mut self.unk_410.x, 2.0, 1.0, 0.1);
        } else {
            self.cam.at.y = p.y + 47.0 + 7.0;
        }
        if self.unk_398 > 170 && text_done(play) {
            self.cs_to(3);
            self.unk_410.x = 0.0;
        }
    }

    /// The two of them in the ruins, as they hear him.
    fn put_both(&self, play: &mut PlayState) -> Vec3 {
        put_player_at(play, Vec3::new(490.0, 1086.0, -166.0), -0x4000);
        self.put_zelda(play, Vec3::new(724.0, 1086.0, -186.0), Some(-0x5000));
        player_pos(play)
    }

    /// `unk_39C` 10: the ring of fire rises.
    fn intro_noise(&mut self, play: &mut PlayState) {
        let p = self.put_both(play);
        self.look(Vec3::new(410.0, 1096.0, -110.0), Vec3::new(p.x + 10.0, (p.y + 200.0) - 160.0, p.z));
        if self.unk_398 >= 20 {
            play.audio.play_sfx_centered(NA_SE_EN_GOMA_LAST - SFX_FLAG);
            approach_f(&mut self.unk_324, 255.0, 1.0, 10.0);
            self.unk_339 = 5;
            if self.unk_398 == 20 {
                self.unk_33c = 0.0;
                play.env_ctx.light_blend = 0.0;
            }
        } else {
            self.unk_339 = 4;
        }
        if self.unk_398 == 30 {
            self.zelda_set_3c8(play, 5);
            player_cs(play, 81);
        }
        if self.unk_398 == 50 {
            self.cs_to(11);
        }
    }

    /// `unk_39C` 11.
    fn intro_noise_again(&mut self, play: &mut PlayState) {
        self.unk_339 = 5;
        play.audio.play_sfx_centered(NA_SE_EN_GOMA_LAST - SFX_FLAG);
        let p = self.put_both(play);
        self.look(Vec3::new(450.0, 1121.0, -158.0), Vec3::new((p.x - 20.0) + 2.0, ((p.y + 200.0) - 151.0) - 2.0, p.z + 2.0));
        match self.unk_398 {
            10 => self.sfx_at(play, 0, NA_SE_EV_STONE_BOUND),
            20 => play.audio.play_sfx_centered(NA_SE_EV_STONE_BOUND),
            30 => player_cs(play, 82),
            50 => {
                self.cs_to(12);
                self.play_once_to_end("gGanondorfBurstOutAnim", 0.0);
                self.actor.world_pos = Vec3::new(-200.0, 1009.0, -200.0);
                self.actor.shape_y_offset = 7000.0;
                self.actor.world_rot.y = 0x5000;
                self.look(Vec3::new(-60.0, 1106.0, -200.0), Vec3::new(-200.0, self.actor.world_pos.y + 70.0, -200.0));
                play.env_ctx.light_blend = 0.0;
                play.env_ctx.light_setting = 0;
                play.env_ctx.prev_light_setting = 0;
                self.unk_339 = 0;
            }
            _ => {}
        }
    }

    /// `unk_39C` 12: out of the pile.
    fn intro_burst_out(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.unk_398 == 30 {
            self.burst = true;
            self.unk_314 = 1;
            play.rumble.set_override(0.0, 200, 20, 20);
            play.audio.play_sfx_centered(NA_SE_EV_GRAVE_EXPLOSION);
        }
        if self.unk_398 >= 30 {
            approach_f(&mut self.actor.world_pos.y, 1289.0, 0.1, 10.0);
            self.cam.at.y = self.actor.world_pos.y + 70.0;
        }
        if self.anim_done() {
            self.morph_to_loop("gGanondorfFloatingHeavyBreathingAnim", 0.0);
            self.cs_to(14);
            self.actor.world_pos = Vec3::new(-200.0, self.actor.world_pos.y - 30.0, -200.0);
            play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_OPENING_GANON));
            self.intro_float(play);
        }
    }

    /// `NA_SE_EN_GANON_BREATH`, every 32 frames.
    fn breathe(&self, play: &mut PlayState, id: u16) {
        if play.gameplay_frames % 32 == 0 {
            self.sfx(play, id);
        }
    }

    /// `unk_39C` 14: Link from over his shoulder.
    fn intro_float(&mut self, play: &mut PlayState) {
        self.skel.update();
        approach_f(&mut self.actor.world_pos.y, 1289.0, 0.05, 1.0);
        put_player_at(play, Vec3::new(250.0, 1086.0, -266.0), -0x4000);
        self.put_zelda(play, Vec3::new(724.0, 1086.0, -186.0), None);
        let (me, p) = (self.actor.world_pos, player_pos(play));
        self.look(Vec3::new(me.x + -10.0, me.y + 80.0, me.z + 50.0), Vec3::new(p.x, p.y, p.z - 200.0));
        if self.unk_398 == 20 {
            player_cs(play, 30);
        }
        if self.unk_398 == 60 {
            self.look(Vec3::new((me.x + 200.0) - 154.0, me.y + 60.0, me.z - 15.0), Vec3::new(me.x, me.y + 77.0 + 100.0, me.z + 5.0));
            self.cs_to(15);
            self.unk_314 = 2;
        }
        self.breathe(play, NA_SE_EN_GANON_BREATH);
    }

    /// `unk_39C` 15: the triforce on his hand.
    fn intro_triforce(&mut self, play: &mut PlayState) {
        if self.unk_398 < 100 {
            self.breathe(play, NA_SE_EN_GANON_BREATH);
        }
        self.skel.update();
        approach_f(&mut self.cam.at.y, self.actor.world_pos.y + 77.0, 0.05, 5.0);
        if self.unk_398 >= 50 {
            if self.unk_398 == 50 {
                self.play_once_to_end("gGanondorfShowTriforceStartAnim", 0.0);
                self.unk_314 = 3;
            }
            if self.anim_done() {
                self.morph_to_loop("gGanondorfShowTriforceLoopAnim", 0.0);
                self.unk_194 = 1000.0;
            }
        }
        if self.unk_398 > 70 {
            approach_f(&mut self.unk_1b4, 255.0, 1.0, 10.0);
        }
        if self.unk_398 == 140 {
            self.cs_to(16);
            self.play_once_to_end("gGanondorfTransformStartAnim", 0.0);
            self.unk_339 = 55;
            play.env_ctx.light_blend = 1.0;
            self.sfx(play, NA_SE_EN_GANON_CASBREAK);
        }
    }

    /// `unk_39C` 16: he turns into Ganon; is the light on him still silent?
    fn intro_transform(&mut self, play: &mut PlayState) -> bool {
        if self.unk_398 < 25 {
            self.unk_339 = 55;
        } else {
            self.unk_339 = 6;
            let (most, step) = if self.unk_194 > 100.0 { (15.0, 2.0) } else { (7.0, 0.2) };
            approach_f(&mut self.unk_30c, most, 1.0, step);
        }
        self.unk_1b4 = 0.0;
        self.skel.update();
        if self.anim_done() {
            self.morph_to_play_once("gGanondorfTransformEndAnim", 0.0);
            self.unk_194 = 1000.0;
        }
        let me = self.actor.world_pos;
        approach_f(&mut self.cam.eye.x, (me.x + 200.0) - 90.0, 0.1, 6.3999996);
        approach_f(&mut self.cam.eye.y, ((me.y + 60.0) - 60.0) - 70.0, 0.1, 13.0);
        approach_f(&mut self.cam.at.y, me.y + 40.0, 0.1, 3.6999998);
        if self.unk_398 == 30 {
            self.sfx(play, NA_SE_EN_GANON_BIGMASIC);
            self.sfx(play, NA_SE_EN_GANON_THROW_BIG);
        }
        let silent = self.unk_398 <= 50;
        if self.unk_398 >= 60 {
            play.game_camera.eye = self.cam.eye;
            play.game_camera.eye_next = self.cam.eye;
            play.game_camera.at = self.cam.at;
            self.cs_to(17);
            self.turn_into_ganon();
            player_cs(play, 84);
            self.unk_314 = 3;
        }
        silent
    }

    /// `unk_39C` 17 to 20: Ganon, curled up in the air, and down on Link.
    fn intro_fall(&mut self, play: &mut PlayState) {
        self.unk_339 = 6;
        let me = self.actor.world_pos;
        match self.unk_39c {
            17 => {
                self.skel.update();
                let p = player_pos(play);
                self.look(Vec3::new(p.x - 40.0, p.y + 40.0, p.z + 20.0), Vec3::new(p.x, (p.y + 10.0 + 60.0) - 30.0, p.z));
                if self.unk_398 == 25 {
                    self.cs_to(18);
                    self.morph_to_play_once("gGanonUncurlAndFlailAnim", 0.0);
                    self.skel.play_speed = 0.0;
                    self.look(Vec3::new(((me.x + 500.0) - 350.0) - 50.0, me.y, me.z), Vec3::new(me.x + 50.0, me.y + 60.0, me.z));
                    self.actor.world_rot.y = 0x4000;
                }
            }
            18 => {
                if self.unk_398 == 30 {
                    play.audio.queue_seq_cmd(start_seq(SEQ_PLAYER_BGM_MAIN, 0, NA_BGM_GANON_BOSS));
                }
                approach_f(&mut self.unk_30c, 7.0, 1.0, 0.1);
                approach_f(&mut self.cam.eye.x, (me.x + 500.0) - 350.0, 0.1, 1.0);
                approach_f(&mut self.cam.at.x, me.x, 0.1, 1.0);
                approach_f(&mut self.unk_228, 1.0, 0.1, 0.02);
                if self.unk_398 == 65 {
                    self.cs_to(19);
                }
            }
            19 => {
                self.unk_394 += 0.5;
                self.actor.world_pos.y += self.actor.velocity.y;
                self.actor.velocity.y -= 1.0;
                if self.unk_398 == 10 {
                    self.cs_to(20);
                    self.actor.world_pos.x += 250.0;
                    self.actor.world_pos.y = 1886.0;
                    self.unk_394 = 0.0;
                    player_cs(play, 83);
                    self.unk_30c = 5.0;
                    self.unk_228 = 1.0;
                }
            }
            _ => {
                self.skel.update();
                self.actor.world_pos.y += self.actor.velocity.y;
                self.actor.velocity.y -= 1.0;
                put_player_at(play, Vec3::new(250.0, 1086.0, -266.0), -0x4000);
                let p = player_pos(play);
                self.look(
                    Vec3::new((p.x - 40.0) - 200.0, (p.y + 40.0) - 30.0, (p.z - 20.0) + 100.0),
                    Vec3::new(p.x, ((p.y + 10.0 + 60.0) - 20.0) + 30.0, p.z),
                );
                self.sub_cam_up.x = 0.8;
                if self.actor.world_pos.y <= 1099.0 {
                    self.actor.world_pos.y = 1099.0;
                    self.cs_to(21);
                    self.unk_420 = 10.0;
                    self.actor.velocity.y = 0.0;
                    self.morph_to_play_once("gGanonUncurlAndFlailAnim", 0.0);
                    self.func_808fd4d4(play, 0, 3);
                    play.rumble.set_override(0.0, 200, 20, 20);
                }
            }
        }
    }

    /// `NA_SE_EN_MGANON_SWORD`, `NA_SE_EN_MGANON_ROAR`: a sword's swing.
    fn swing_sfx(play: &mut PlayState) {
        play.audio.play_sfx_centered(NA_SE_EN_MGANON_SWORD);
        play.audio.play_sfx_centered(NA_SE_EN_MGANON_ROAR);
    }

    /// `unk_39C` 22: his name, his swords.
    fn intro_swords(&mut self, play: &mut PlayState) {
        if self.unk_398 < 60 {
            self.unk_339 = 7;
        }
        self.sub_cam_up.x = 0.0;
        self.actor.world_pos.y = 1099.0;
        self.skel.update();
        approach_zero_f(&mut self.unk_30c, 1.0, 0.1);
        if self.unk_398 > 50 {
            approach_f(&mut self.unk_224, 1.0, 1.0, 0.025);
        }
        if self.unk_398 == 60 {
            self.unk_336 = 2;
        }
        if self.unk_398 == 80
            && let Some(&(object, offset, w, h)) = BOSS_NAMES.iter().find(|n| n.0 == OBJECT)
        {
            play.title_ctx.init_boss_name(object, offset, 160, 180, w, h);
        }
        let me = self.actor.world_pos;
        self.look(Vec3::new(((me.x + 500.0) - 350.0) + 100.0, me.y, me.z), Vec3::new(me.x, (self.unk_1b8.y + 60.0) - 40.0, me.z));
        match self.unk_398 {
            167..=172 | 203..=209 => self.unk_312 = 2,
            187..=195 => self.unk_312 = 1,
            _ => {}
        }
        if matches!(self.unk_398, 166 | 185 | 200) {
            Self::swing_sfx(play);
        }
        if self.unk_398 == 215 {
            self.unk_39c = 23;
            self.unk_224 = 0.0;
            player_cs(play, 85);
        }
    }

    /// `unk_39C` 23: the Master Sword struck out of Link's hand.
    fn intro_strike(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.unk_398 > 222 && self.unk_398 < 232 {
            self.unk_312 = 2;
        }
        if self.unk_398 == 222 {
            Self::swing_sfx(play);
        }
        let p = player_pos(play);
        self.look(Vec3::new((p.x - 40.0) + 6.0, p.y + 40.0, (p.z + 20.0) - 7.0), Vec3::new(p.x, ((p.y + 10.0 + 60.0) - 20.0) - 2.0, p.z));
        if self.unk_398 == 228 {
            play.audio.play_sfx_centered(NA_SE_IT_SHIELD_REFLECT_SW);
            play.rumble.set_override(0.0, 255, 10, 50);
            player_cs(play, 86);
        }
        if self.unk_398 >= 229 {
            set_fill_screen(play, true);
            set_screen_fill_color(play, [255, 255, 255, 100]);
            if self.unk_398 == 234 {
                set_fill_screen(play, false);
                self.cs_to(24);
                self.func_808fd210(p + Vec3::Y * 60.0);
                play.env_ctx.light_blend = 0.0;
                play.env_ctx.prev_light_setting = 0;
                self.unk_339 = 0;
            }
        }
    }

    /// `unk_39C` 26: by Zelda, out of the ring.
    fn intro_sword_down(&mut self, play: &mut PlayState) {
        let z = self.zelda_pos(play);
        self.look(Vec3::new(z.x + 100.0 + 30.0, z.y + 10.0, z.z + 5.0), Vec3::new(z.x, z.y + 30.0, z.z - 20.0));
        self.sub_cam_up.z = -0.5;
        if self.unk_398 == 13 {
            self.zelda_set_3c8(play, 6);
        }
        if self.unk_398 == 50 {
            self.cs_to(27);
        }
    }

    /// `unk_39C` 27 and 28: Link without it, and Navi.
    fn intro_fairy(&mut self, play: &mut PlayState) {
        let fairy_pos = |play: &PlayState, h| play.actors.actor(h).map(|a| a.world_pos);
        if self.unk_39c == 27 {
            self.sub_cam_up.z = 0.0;
            if self.unk_398 == 4 {
                player_cs(play, 88);
            }
            let p = player_pos(play);
            self.look(Vec3::new(p.x - 20.0, p.y + 50.0, p.z), Vec3::new(p.x, p.y + 50.0, p.z));
            if self.unk_398 == 26 {
                let list = play.actors.category(ACTORCAT_ITEMACTION).iter().copied();
                self.fairy = list.into_iter().find(|&h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_ELF));
                if let Some(f) = self.fairy.and_then(|h| fairy_pos(play, h)) {
                    self.look(f - Vec3::X * 30.0, f);
                }
                self.cs_to(28);
            }
            return;
        }
        if self.unk_398 == 5 {
            play.start_textbox(0x70D6, None);
        }
        // @bug (game): without a fairy, no further.
        let Some(f) = self.fairy.and_then(|h| fairy_pos(play, h)) else { return };
        self.cam.eye = f - Vec3::X * 20.0;
        crate::boss_tw::approach_vec(&mut self.cam.at, f, 0.2, 50.0);
        if self.unk_398 > 40 && text_done(play) {
            self.cs_to(29);
            self.play_once_to_end("gGanonRoarAnim", 0.0);
            self.actor.shape_y_offset = 0.0;
            self.actor.world_pos.y = 1086.0;
            self.actor.gravity = -1.0;
            self.unk_335 = 1;
            self.unk_224 = 1.0;
        }
    }

    /// `unk_39C` 29: he roars, and the fight's on.
    fn intro_roar(&mut self, play: &mut PlayState) {
        self.skel.update();
        let me = self.actor.world_pos;
        self.look(Vec3::new((((me.x + 500.0) - 350.0) + 100.0) - 60.0, me.y, me.z + 10.0), Vec3::new(me.x, (self.unk_1b8.y + 60.0) - 40.0, me.z));
        put_player(play, 140.0, -196.0, Some(-0x4000));
        if self.unk_398 == 50 {
            self.sfx(play, NA_SE_EN_MGANON_ROAR);
        }
        if self.anim_done() {
            self.stop_cs(play);
            self.unk_39c = 0;
            self.unk_337 = 1;
            self.func_808ffdb0(play);
            self.unk_1a2[1] = 50;
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            self.zelda_set_3c8(play, 7);
        }
    }

    // --- Down.

    /// `func_80900818`.
    pub fn func_80900818(&mut self, play: &mut PlayState) {
        self.play_once_to_end("gGanonDownedStartAnim", -5.0);
        self.action = Action::Downed;
        self.unk_1ac = 0;
        self.unk_39c = 0;
        self.sfx(play, NA_SE_EN_MGANON_DEAD1);
        self.unk_336 = 0;
    }

    /// `func_80900890`: he's down, and Zelda calls; the sword picked up (`unk_39C` 10, the thrown sword's
    /// update); then he's up again, once Link's back in the ring.
    pub(crate) fn func_80900890(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.unk_398 += 1;
        self.unk_339 = 20;
        if self.unk_39c == 0 {
            self.start_cs(play);
            player_cs(play, 8);
            self.unk_39c = 1;
            self.look(play.game_camera.eye, play.game_camera.at);
            self.unk_1a2[0] = 300;
            self.unk_1a2[1] = 100;
            play.env_ctx.light_blend = 0.0;
        }
        if self.unk_39c == 10 {
            self.start_cs(play);
            self.unk_39c = 11;
            self.unk_334 = 1;
            player_cs(play, 96);
            self.unk_398 = 0;
        }
        match self.unk_39c {
            1 => {
                if self.unk_1a2[1] == 50 {
                    play.audio.play_sfx_centered(NA_SE_EN_MGANON_WALK);
                }
                let off = turned(binang_to_rad_alt(self.actor.shape_rot.y) + 0.3, Vec3::Z * 250.0);
                let me = self.actor.world_pos;
                crate::boss_tw::approach_vec(&mut self.cam.eye, Vec3::new(me.x + off.x, 1136.0, me.z + off.z), 0.2, 100.0);
                crate::boss_tw::approach_vec(&mut self.cam.at, self.unk_1b8, 0.2, 100.0);
                if self.unk_1a2[1] == 0 {
                    self.unk_39c = 2;
                    self.unk_1a2[1] = 90;
                }
            }
            2 => {
                self.unk_1a2[0] = 300;
                let z = self.zelda_pos(play);
                self.look(Vec3::new(z.x - 100.0, z.y + 30.0, (z.z + 30.0) - 60.0), Vec3::new(z.x, z.y + 30.0, z.z - 10.0));
                approach_zero_f(&mut self.unk_324, 1.0, 5.0);
                approach_f(&mut play.env_ctx.light_blend, 1.0, 1.0, 1.0 / 51.0);
                if self.unk_1a2[1] == 80 {
                    play.start_textbox(0x70D7, None);
                }
                if self.unk_1a2[1] < 30 && text_done(play) {
                    self.stop_cs(play);
                    self.unk_39c = 3;
                }
            }
            11 => {
                let z = self.zelda_pos(play);
                put_player(play, z.x + 50.0 + 10.0, z.z - 25.0, Some(-0x8000));
                let p = player_pos(play);
                self.look(Vec3::new((p.x + 100.0) - 80.0, (p.y + 60.0) - 40.0, p.z - 110.0), Vec3::new(p.x, (p.y + 60.0) - 25.0, p.z));
                if self.unk_398 == 80 {
                    self.unk_39c = 3;
                    self.stop_cs(play);
                }
            }
            _ => {}
        }
        if self.cam.id != SUB_CAM_ID_DONE {
            play.camera_set_at_eye(self.cam.id, self.cam.at, self.cam.eye);
        }
        match self.unk_1ac {
            0 => self.lie_down(),
            1 => {
                self.breathe(play, NA_SE_EN_MGANON_BREATH);
                if (self.unk_1a2[0] == 0 || self.unk_334 != 0) && Self::in_ring(play) {
                    self.play_once_to_end("gGanonGetUpAnim", 0.0);
                    self.unk_1ac = 2;
                    self.unk_1a2[0] = 40;
                    self.sfx(play, NA_SE_EN_MGANON_ROAR);
                }
            }
            2 => {
                approach_f(&mut self.unk_324, 255.0, 1.0, 10.0);
                approach_zero_f(&mut play.env_ctx.light_blend, 1.0, 2.0 / 51.0);
                if self.anim_done() {
                    self.func_808ffdb0(play);
                    if self.unk_334 == 0 {
                        self.actor.col_chk_info.health = 25;
                    }
                    self.unk_336 = 1;
                }
            }
            _ => {}
        }
        approach_zero_f(&mut self.actor.speed_xz, 0.5, 1.0);
    }

    /// `unk_1AC` 0, of both: the fall over, he lies there.
    fn lie_down(&mut self) {
        if self.anim_done() {
            self.morph_to_loop("gGanonDownedLoopAnim", 0.0);
            self.unk_1ac = 1;
        }
    }

    // --- The end.

    /// `func_80901020`.
    pub fn func_80901020(&mut self, play: &mut PlayState) {
        self.play_once_to_end("gGanonDownedStartAnim", -5.0);
        self.action = Action::Finished;
        self.unk_1ac = 0;
        self.unk_39c = 0;
        self.sfx(play, NA_SE_EN_MGANON_DEAD1);
        self.unk_314 = 4;
    }

    /// `func_8090109C`: his blood.
    fn func_8090109c(&self, play: &mut PlayState) {
        let pos = self.unk_1b8;
        play.with_ss(|ss| {
            for _ in 0..70 {
                let x = ss.rand.centered_float(50.0);
                let y = ss.rand.centered_float(10.0) + 5.0;
                let velocity = Vec3::new(x, y, ss.rand.centered_float(50.0));
                let scale = ss.rand.zero_float(50.0) as i32 as i16 + 50;
                ss.func_8002836c(pos, velocity, Vec3::NEG_Y, BLOOD, BLOOD, scale, 0, 17);
            }
        });
    }

    /// `func_8090120C`.
    pub(crate) fn func_8090120c(&mut self, play: &mut PlayState) {
        self.unk_398 += 1;
        self.skel.update();
        self.sub_cam_up = Vec3::Y;
        if self.unk_39c == 0 {
            self.start_cs(play);
            player_cs(play, 8);
            self.cs_to(1);
            self.zelda_set_3c8(play, 9);
            self.unk_31c = 0;
            self.unk_1a2[2] = 0;
            self.unk_336 = 0;
            self.unk_324 = 0.0;
            self.actor.speed_xz = 0.0;
            self.unk_31a = 0;
            play.env_ctx.light_blend = 0.0;
        }
        match self.unk_39c {
            1 => self.end_held(play),
            2..=4 => self.end_zelda_light(play),
            5 => self.end_sword_light(play),
            6 => self.end_wait_for_blow(play),
            7 => self.end_final_blow(play),
            75 => {
                self.unk_339 = 23;
                if self.unk_398 == 55 {
                    self.play_once_to_end("gGanonDeadStartAnim", 0.0);
                    player_cs(play, 98);
                    self.unk_39c = 8;
                    self.unk_398 = 1000;
                }
            }
            8 => self.end_death(play),
            9 => {
                self.unk_339 = 24;
                self.look_at_zelda(play);
                if self.unk_398 > 60 {
                    self.cs_to(10);
                    self.unk_410.x = 0.0;
                }
            }
            10 => self.end_sages(play),
            20 => Self::end_leave(play),
            _ => {}
        }
        if self.cam.id != SUB_CAM_ID_DONE {
            play.camera_set_at_eye_up(self.cam.id, self.cam.at, self.cam.eye, self.sub_cam_up);
        }
        match self.unk_1ac {
            0 => self.lie_down(),
            1 if self.unk_39c < 7 => self.breathe(play, NA_SE_EN_MGANON_BREATH),
            _ => {}
        }
    }

    /// `unk_39C` 1: Zelda's light on him.
    fn end_held(&mut self, play: &mut PlayState) {
        if self.unk_398 < 90 {
            self.unk_339 = 20;
            approach_f(&mut play.env_ctx.light_blend, 1.0, 1.0, 0.1);
        } else {
            self.unk_339 = 21;
            approach_zero_f(&mut play.env_ctx.light_blend, 1.0, 0.08);
        }
        if self.unk_398 == 50 {
            play.audio.play_sfx_centered(NA_SE_EN_MGANON_WALK);
        }
        if self.unk_398 > 90 {
            approach_f(&mut self.unk_380, 0.25, 1.0, 0.0125);
            self.unk_37c = 200.0;
            hum(play);
        }
        if self.unk_398 >= 110 {
            if self.unk_398 == 110 {
                self.sfx(play, NA_SE_EN_GANON_HIT_THUNDER);
                self.sfx(play, NA_SE_EN_MGANON_DAMAGE);
            }
            approach_f(&mut self.unk_30c, 10.0, 0.2, 5.0);
            self.skel.play_speed = 3.0;
        }
        if self.unk_398 == 120 {
            player_cs(play, 99);
        }
        self.actor.world_rot.y = 0x4000;
        self.actor.world_pos.x = 0.0;
        self.actor.world_pos.z = 0.0;
        put_player(play, 200.0, 30.0, Some(-0x4000));
        if let Some(z) = self.zelda(play) {
            z.actor.world_pos.x = 340.0;
            z.actor.world_pos.z = -250.0;
            z.actor.world_rot.y = -0x2000;
            z.actor.shape_rot.y = -0x2000;
        }
        self.look(Vec3::new(250.0, 1150.0, 0.0), self.unk_1b8);
        if self.unk_398 > 135 {
            self.cs_to(2);
        }
    }

    /// Zelda's shot in the end.
    fn look_at_zelda(&mut self, play: &mut PlayState) {
        let z = self.zelda_pos(play);
        self.look(Vec3::new(330.0, 1120.0, -150.0), Vec3::new(z.x, z.y + 40.0, z.z));
    }

    /// `unk_39C` 2 to 4: she's holding him.
    fn end_zelda_light(&mut self, play: &mut PlayState) {
        match self.unk_39c {
            2 => {
                self.unk_339 = 22;
                approach_f(&mut play.env_ctx.light_blend, 1.0, 1.0, 0.1);
                hum(play);
                self.cam.eye = Vec3::new(250.0, 1150.0, 0.0);
                let z = self.zelda_pos(play);
                approach_f(&mut self.cam.at.x, z.x, 0.2, 20.0);
                approach_f(&mut self.cam.at.y, z.y + 50.0, 0.2, 10.0);
                approach_f(&mut self.cam.at.z, z.z, 0.2, 20.0);
                if self.unk_398 == 50 {
                    self.cs_to(3);
                }
            }
            3 => {
                self.unk_339 = 22;
                hum(play);
                self.look_at_zelda(play);
                if self.unk_398 == 10 {
                    play.start_textbox(0x70D8, None);
                }
                if self.unk_398 > 80 && text_done(play) {
                    self.cs_to(4);
                }
            }
            _ => {
                if self.unk_398 > 10 {
                    approach_zero_f(&mut self.unk_37c, 1.0, 10.0);
                    if self.unk_398 == 30 {
                        self.zelda_set_3c8(play, 10);
                    }
                    self.unk_339 = 23;
                    approach_zero_f(&mut play.env_ctx.light_blend, 1.0, 0.05);
                } else {
                    self.unk_339 = 22;
                }
                if self.unk_398 == 100 {
                    self.unk_39c = 5;
                    self.unk_398 = 40;
                    self.skel.play_speed = 1.0;
                    player_cs(play, 100);
                }
            }
        }
    }

    /// `unk_39C` 5: the Master Sword's own light.
    fn end_sword_light(&mut self, play: &mut PlayState) {
        self.unk_339 = 23;
        if (60..=90).contains(&self.unk_398) {
            if self.unk_398 == 62 {
                play.audio.play_sfx_centered(NA_SE_EV_TRIFORCE_FLASH);
            }
            approach_f(&mut self.unk_38c, 200.0, 1.0, 8.0);
        } else {
            approach_zero_f(&mut self.unk_38c, 1.0, 8.0);
        }
        match self.unk_398 {
            70 => player_cs(play, 101),
            150 => player_cs(play, 102),
            _ => {}
        }
        self.unk_30c = 10.0;
        put_player(play, 250.0, 30.0, None);
        let p = player_pos(play);
        self.look(Vec3::new(p.x - 50.0, p.y + 50.0, p.z + 40.0), Vec3::new(p.x, p.y + 40.0, p.z));
        if self.unk_398 == 166 {
            self.stop_cs(play);
            self.unk_39c = 6;
        }
    }

    /// `unk_39C` 6: Link before his face, and a swing of the Master Sword.
    fn end_wait_for_blow(&mut self, play: &mut PlayState) {
        self.unk_339 = 23;
        let master = play.data.items.ap("SWORD_MASTER");
        let neck = self.unk_1b8;
        let blow = with_player(play, |p| {
            let (x, z) = (neck.x - p.actor.world_pos.x, neck.z - p.actor.world_pos.z);
            let turn = atan2_s(z, x).wrapping_sub(p.actor.shape_rot.y);
            (turn as i32).abs() < 0x2000 && (sq(x) + sq(z)).sqrt() < 70.0 && p.melee_weapon_state != 0 && p.held_item_ap == master
        });
        if blow != Some(true) {
            return;
        }
        self.start_cs(play);
        self.cs_to(7);
        self.play_once_to_end("gGanonFinalBlowAnim", 0.0);
        // play->tryPlayerCsAction(play, &this->actor, PLAYER_CSACTION_97).
        if !play.player_in_blocking_cs_mode() {
            let (data, me) = (play.data.clone(), play.cur_actor);
            with_player(play, |p| p.start_tried_cs_action(&data, me, 97));
        }
        self.end_final_blow(play);
    }

    /// `unk_39C` 7: four strokes.
    fn end_final_blow(&mut self, play: &mut PlayState) {
        self.unk_339 = 23;
        approach_zero_f(&mut play.env_ctx.light_blend, 1.0, 0.2);
        put_player(play, 250.0, 30.0, Some(-0x4000));
        let t = self.unk_398;
        if matches!(t, 20 | 30 | 65 | 40) {
            play.audio.play_sfx_centered(NA_SE_VO_LI_SWORD_N);
            play.audio.play_sfx_centered(NA_SE_IT_SWORD_SWING_HARD);
        }
        if matches!(t, 22 | 35 | 72 | 45) {
            play.audio.play_sfx_centered(NA_SE_EN_MGANON_DAMAGE);
            play.audio.play_sfx_centered(NA_SE_IT_SHIELD_BOUND);
            play.env_ctx.light_blend = 1.0;
            self.func_8090109c(play);
        }
        if (34..40).contains(&t) {
            self.look(Vec3::new(269.0, 1112.0, -28.0), Vec3::new(234.0, 1117.0, -11.0));
        } else {
            let i = match t {
                ..30 => 0,
                30..43 => 1,
                _ => {
                    self.sub_cam_up.z = -0.8;
                    put_player(play, 200.0, 10.0, None);
                    2
                }
            };
            let p = player_pos(play);
            self.look(D_8090702C[i] + Vec3::new(p.x - 50.0, p.y + 50.0, p.z + 40.0), D_80907050[i] + Vec3::new(p.x, p.y + 40.0, p.z));
        }
        if t > 80 {
            play.audio.queue_seq_cmd(seq_cmd1(SEQ_PLAYER_BGM_MAIN, 1));
            self.cs_to(75);
            self.look(Vec3::new(112.0, 1146.0, 202.0), Vec3::new(110.0, 1144.0, 177.0));
            with_player(play, |p| p.actor.world_pos.x = 200.0);
            self.sub_cam_up.z = 0.0;
        }
    }

    /// `unk_39C` 8 (`unk_398` from 1000): he falls dead.
    fn end_death(&mut self, play: &mut PlayState) {
        if self.unk_398 == 1025 {
            self.sfx(play, NA_SE_EN_MGANON_STAND);
        }
        if (1000..1040).contains(&self.unk_398) {
            self.unk_339 = 23;
            approach_zero_f(&mut play.env_ctx.light_blend, 1.0, 0.2);
        }
        if self.unk_398 == 1040 {
            self.sfx(play, NA_SE_EN_MGANON_DEAD2);
            self.unk_336 = 2;
            self.unk_339 = 0;
            play.env_ctx.prev_light_setting = 0;
            play.env_ctx.light_blend = 0.0;
        }
        if self.anim_done() {
            self.morph_to_play_once("gGanonDeadLoopAnim", 0.0);
            self.unk_398 = 0;
            self.unk_194 = 1000.0;
        }
        self.look(Vec3::new(250.0, 1150.0, 0.0), self.unk_1b8);
        if self.unk_398 < 1000 && self.unk_398 % 16 == 0 {
            self.sfx(play, NA_SE_EN_MGANON_SWORD);
        }
        if self.unk_398 == 40 {
            self.cs_to(9);
            self.zelda_set_3c8(play, 11);
            play.start_textbox(0x70D9, None);
            self.unk_336 = 0;
            play.env_ctx.light_blend = 0.0;
        }
    }

    /// `unk_39C` 10: she calls the sages.
    fn end_sages(&mut self, play: &mut PlayState) {
        self.unk_339 = 24;
        let f = self.unk_410.x;
        approach_f(&mut self.cam.eye.x, 290.0, 0.05, f);
        approach_f(&mut self.cam.eye.y, 1130.0, 0.05, f * 0.25);
        approach_f(&mut self.cam.eye.z, -260.0, 0.05, f * 1.25);
        if (40..=110).contains(&self.unk_398) {
            approach_f(&mut play.env_ctx.light_blend, 1.0, 1.0, 0.02);
            approach_f(&mut self.unk_384, 10.0, 0.1, 0.2);
            self.zelda_sfx(play, NA_SE_EV_GOD_LIGHTBALL_2 - SFX_FLAG);
        } else {
            approach_zero_f(&mut self.unk_384, 1.0, 0.2);
        }
        let y = self.zelda_pos(play).y;
        if self.unk_398 > 130 {
            approach_f(&mut self.cam.at.y, (y + 40.0 + 10.0) - 20.0, 0.1, f);
        } else {
            approach_f(&mut self.cam.at.y, y + 40.0 + 10.0, 0.05, f * 0.25);
        }
        approach_f(&mut self.unk_410.x, 1.0, 1.0, 0.01);
        match self.unk_398 {
            10 => self.zelda_set_3c8(play, 12),
            110 => self.zelda_set_3c8(play, 13),
            140 => self.zelda_sfx(play, NA_SE_EV_HUMAN_BOUND),
            _ => {}
        }
        if self.unk_398 >= 160 {
            Self::end_leave(play);
        }
    }

    /// `unk_39C` 20: to the Chamber of the Sages, its third cutscene; Link a child.
    fn end_leave(play: &mut PlayState) {
        play.transition.next_entrance_index = ENTR_CHAMBER_OF_THE_SAGES_0;
        play.save.next_cutscene_index = CS_INDEX_2;
        play.transition.trigger = TRANS_TRIGGER_START;
        play.transition.ty = TRANS_TYPE_FADE_WHITE;
        play.link_age_on_load = LINK_AGE_CHILD;
    }
}
