//! The fishing pond's owner (`ovl_Fishing/z_fishing.c`: `Fishing_HandleOwnerDialog`,
//! `Fishing_UpdateOwner`): his talk, the prizes, the cameras (the lure's, a catch's, the sinking lure's),
//! the storms, and the frame of everything the overlay's other files move.

use eng_math::{approach_f, approach_s, approach_zero_f, f2s, sin_s};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_DRAW_CULLING_DISABLED};
use oot_game::audio::NA_BGM_ITEM_GET;
use oot_game::audio::sfx::*;
use oot_game::camera::{CAM_ID_MAIN, CAM_STAT_ACTIVE, CAM_STAT_WAIT};
use oot_game::env::{STORM_REQUEST_START, STORM_REQUEST_STOP};
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::interface::change_alpha;
use oot_game::item::*;
use oot_game::message::{TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_EVENT, TEXT_STATE_NONE};
use oot_game::npc::{offer_talk, process_talk_request};
use oot_game::play::PlayState;
use oot_game::sys_matrix::MtxF;
use std::f32::consts::PI;

use crate::bg_mori_hineri::NA_SE_SY_TRE_BOX_APPEAR;
use crate::boss_ganondrof::SUB_CAM_ID_DONE;
use crate::fishing::*;
use crate::fishing_effects::{spawn_dust_splash, spawn_rain_drop, spawn_water_dust, update_effects, water_surface_y};
use crate::fishing_props::{update_group_fishes, update_pond_props};
use crate::player::play_start_player_fishing;

/// `PLAYER_CSACTION_5`, `_7`, `_28` (`player.h`): still, done, holding something up.
const PLAYER_CSACTION_5: u8 = 5;
const PLAYER_CSACTION_7: u8 = 7;
const PLAYER_CSACTION_28: u8 = 28;
/// `HUD_VISIBILITY_A_B_MINIMAP` (`z64interface.h`).
const HUD_VISIBILITY_A_B_MINIMAP: u16 = 12;

/// `sPondOwnerTextIds`.
pub const POND_OWNER_TEXT_IDS: [u16; 6] = [0x4096, 0x408D, 0x408E, 0x408F, 0x4094, 0x4095];
/// `sOwnerBlinkIndex`.
const OWNER_BLINK_INDEX: [i16; 5] = [0, 1, 2, 2, 1];
/// `sStreamSfxPos`.
const STREAM_SFX_POS: Vec3 = Vec3::new(670.0, 0.0, -600.0);
/// `sSinkingLureLocations`: past the log and the lilies, the rock by the stream, the wall across from the
/// door, the end of the log by the three posts.
pub const SINKING_LURE_LOCATIONS: [[i16; 3]; 4] = [[-364, -30, -269], [1129, 3, -855], [-480, 0, -1055], [553, -48, -508]];

/// `Math_ApproachF` on each axis.
fn approach(v: &mut Vec3, target: Vec3, fraction: f32, step: Vec3) {
    approach_f(&mut v.x, target.x, fraction, step.x);
    approach_f(&mut v.y, target.y, fraction, step.y);
    approach_f(&mut v.z, target.z, fraction, step.z);
}

/// `Message_GetState() == state && Message_ShouldAdvance()`, the box then closed.
fn advanced(play: &mut PlayState, state: u8) -> bool {
    let yes = play.message_state() == state && play.message_should_advance();
    if yes {
        close(play);
    }
    yes
}

pub(crate) fn close(play: &mut PlayState) {
    play.msg_ctx.close_textbox(&mut play.audio);
}

/// `Environment_EnableUnderwaterLights`, `envCtx.adjFogNear`.
fn water_lights(play: &mut PlayState, index: u8, fog_near: i16) {
    play.env_ctx.enable_underwater_lights(&mut play.env_statics, index);
    play.env_ctx.adj_fog_near = fog_near;
}

/// `Play_CreateSubCamera`, the main camera waiting; from where it is.
fn start_sub_cam(s: &mut Statics, play: &mut PlayState) {
    s.sub_cam_id = play.create_sub_camera();
    play.change_camera_status(CAM_ID_MAIN, CAM_STAT_WAIT);
    play.change_camera_status(s.sub_cam_id, CAM_STAT_ACTIVE);
}
fn sub_cam_from_main(s: &mut Statics, play: &PlayState) {
    s.sub_cam_eye = play.game_camera.eye;
    s.sub_cam_at = play.game_camera.at;
}

/// The main camera back, from where the overlay's is.
fn finish_sub_cam(s: &mut Statics, play: &mut PlayState) {
    play.game_camera.eye = s.sub_cam_eye;
    play.game_camera.eye_next = s.sub_cam_eye;
    play.game_camera.at = s.sub_cam_at;
    play.play_return_to_main_cam(s.sub_cam_id, 0);
    play.stop_manual();
}

impl Fishing {
    /// `Fishing_HandleOwnerDialog`.
    pub(crate) fn handle_owner_dialog(&mut self, s: &mut Statics, play: &mut PlayState) {
        match self.state_and_timer {
            0 => {
                self.actor.text_id = if s.fishing_playing_state == 0 {
                    let played = high_score(play);
                    if s.adult && played & HS_FISH_PLAYED_CHILD != 0 && played & HS_FISH_PLAYED_ADULT == 0 { 0x4093 } else { 0x407B }
                } else if !s.is_owners_hat_hooked {
                    0x4084
                } else {
                    0x4097
                };
                if process_talk_request(&mut self.actor) {
                    if s.fishing_playing_state == 0 {
                        self.state_and_timer = 1;
                        *high_score_mut(play) |= if s.adult { HS_FISH_PLAYED_ADULT } else { HS_FISH_PLAYED_CHILD };
                    } else {
                        self.state_and_timer = 10;
                    }
                } else {
                    offer_talk(play, &self.actor, 100.0);
                }
            }
            1 => {
                if advanced(play, TEXT_STATE_CHOICE) {
                    match play.msg_ctx.choice_index {
                        0 => {
                            if play.save.rupees >= 20 {
                                rupees_change_by(&mut play.save, -20);
                                // Rumble_Controller1HasRumblePak.
                                self.actor.text_id = if play.rumble.has_pak { 0x407D } else { 0x407C };
                                play.continue_textbox(self.actor.text_id);
                                self.state_and_timer = 2;
                            } else {
                                play.continue_textbox(0x407E);
                                self.state_and_timer = 3;
                            }
                        }
                        1 => {
                            play.continue_textbox(0x2D);
                            self.state_and_timer = 3;
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                if advanced(play, TEXT_STATE_EVENT) {
                    play.continue_textbox(0x407F);
                    self.state_and_timer = 4;
                }
            }
            3 => {
                if advanced(play, TEXT_STATE_EVENT) {
                    self.state_and_timer = 0;
                }
                if play.message_state() == TEXT_STATE_DONE {
                    self.state_and_timer = 0;
                }
            }
            4 => {
                if advanced(play, TEXT_STATE_CHOICE) {
                    match play.msg_ctx.choice_index {
                        0 => {
                            s.fish_length_to_weigh = s.fishing_record_length as u16;
                            play.continue_textbox(0x4080);
                            self.state_and_timer = 5;
                        }
                        1 => play.continue_textbox(0x407F),
                        _ => {}
                    }
                }
            }
            5 => {
                if advanced(play, TEXT_STATE_EVENT) {
                    play.interface_ctx.unk_260 = 1;
                    play_start_player_fishing(play);
                    s.fishing_playing_state = 1;
                    s.owner_theft_timer = 20;
                    self.state_and_timer = 0;
                    if high_score(play) & 0xFF_0000 < 0xFF_0000 {
                        *high_score_mut(play) += HS_FISH_PLAYED;
                    }
                }
            }
            10 => self.handle_owner_question(s, play),
            11 => {
                // The prize, and the record.
                if matches!(play.message_state(), TEXT_STATE_EVENT | TEXT_STATE_NONE) && play.message_should_advance() {
                    close(play);
                    if let Some(gi) = self.collect_prize(s, play) {
                        self.actor.parent = None;
                        offer_get_item_range(play, &self.actor, gi, 2000.0, 1000.0);
                        self.state_and_timer = 23;
                    } else {
                        self.state_and_timer = 0;
                    }
                }
            }
            20 => {
                if advanced(play, TEXT_STATE_EVENT) {
                    self.state_and_timer = 0;
                }
            }
            21 => {
                if advanced(play, TEXT_STATE_CHOICE) {
                    match play.msg_ctx.choice_index {
                        0 => self.state_and_timer = 0,
                        1 => self.stop_fishing(s, play),
                        _ => {}
                    }
                }
            }
            22 => {
                if play.message_state() == TEXT_STATE_NONE {
                    self.state_and_timer = 0;
                    if s.is_owners_hat_hooked {
                        s.owner_hair = FS_OWNER_CAPPED;
                        s.is_owners_hat_hooked = false;
                    }
                    s.fishing_playing_state = 0;
                    play.interface_ctx.unk_260 = 0;
                }
            }
            23 => {
                s.is_rod_visible = false;
                if actor_has_parent(&self.actor) {
                    self.state_and_timer = 24;
                } else {
                    // @bug (game): the scale, whatever the prize was.
                    offer_get_item_range(play, &self.actor, GI_SCALE_GOLDEN, 2000.0, 1000.0);
                }
            }
            24 => {
                s.is_rod_visible = false;
                if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
                    if !s.fish_on_hand_is_loach {
                        self.state_and_timer = 0;
                    } else {
                        play.start_textbox(0x409C, None);
                        self.state_and_timer = 20;
                    }
                }
            }
            _ => {}
        }
    }

    /// `Fishing_HandleOwnerDialog`'s 10: his cap asked back, or the fish, a talk, or an end to it.
    fn handle_owner_question(&mut self, s: &mut Statics, play: &mut PlayState) {
        if !advanced(play, TEXT_STATE_CHOICE) {
            return;
        }
        let choice = play.msg_ctx.choice_index;
        if s.is_owners_hat_hooked {
            match choice {
                0 => {
                    play.continue_textbox(0x40B2);
                    s.owner_hair = FS_OWNER_CAPPED;
                    s.is_owners_hat_hooked = false;
                    self.state_and_timer = 20;
                }
                1 => self.state_and_timer = 0,
                _ => {}
            }
            return;
        }
        match choice {
            0 => {
                (self.actor.text_id, self.state_and_timer) = if s.fish_on_hand_length == 0.0 {
                    (0x408C, 20)
                } else if s.fish_on_hand_is_loach {
                    (0x409B, 11)
                } else {
                    s.fish_length_to_weigh = s.fish_on_hand_length as u16;
                    if f2s(s.fishing_record_length) >= f2s(s.fish_on_hand_length) {
                        (0x408B, 20)
                    } else if s.lure_caught_with == FS_LURE_SINKING {
                        (0x40B0, 11)
                    } else {
                        (0x4086, 11)
                    }
                };
                play.continue_textbox(self.actor.text_id);
            }
            1 => {
                if s.fishing_time_played > 36000 {
                    s.fishing_time_played = 30000;
                    play.continue_textbox(0x4088);
                } else {
                    if !s.fishing_foggy && s.pond_owner_text_id_index == 0 {
                        s.pond_owner_text_id_index += 1;
                    }
                    let text = POND_OWNER_TEXT_IDS[s.pond_owner_text_id_index as usize];
                    play.continue_textbox(if s.lure_equipped == FS_LURE_SINKING && text == 0x408D { 0x40AF } else { text });
                    s.pond_owner_text_id_index += 1;
                    if s.pond_owner_text_id_index >= if s.adult { 6 } else { 4 } {
                        s.pond_owner_text_id_index = 0;
                    }
                }
                self.state_and_timer = 0;
            }
            2 => self.stop_fishing(s, play),
            _ => {}
        }
    }

    /// The rod given back: a word on it, for a child or with nothing caught.
    fn stop_fishing(&mut self, s: &Statics, play: &mut PlayState) {
        if s.fishes_caught == 0 {
            play.continue_textbox(0x4085);
        } else if !s.adult {
            play.continue_textbox(0x4092);
        }
        self.state_and_timer = 22;
    }

    /// `Fishing_HandleOwnerDialog`'s 11: the record written, and the prize's `GI_*`; none for a fish
    /// caught with the sinking lure.
    fn collect_prize(&mut self, s: &mut Statics, play: &mut PlayState) -> Option<i16> {
        if s.fish_on_hand_is_loach {
            // A loach isn't recorded.
            s.fish_on_hand_length = 0.0;
            return Some(GI_RUPEE_PURPLE);
        }
        s.fishing_record_length = s.fish_on_hand_length;
        s.fish_on_hand_length = 0.0;
        let record = s.fishing_record_length;
        let sinking = s.lure_caught_with == FS_LURE_SINKING;
        let hs = high_score_mut(play);
        let length = record as i32 & HS_FISH_LENGTH_CHILD;
        if !s.adult {
            *hs &= 0xFFFF_FF00u32 as i32;
            *hs |= length;
            if (((*hs & HS_FISH_LENGTH_ADULT) >> 0x18) as f32) < record {
                *hs &= 0xFF_FFFF;
                *hs |= length << 0x18;
                if sinking {
                    *hs |= HS_FISH_CHEAT_ADULT;
                }
            }
            if sinking {
                *hs |= HS_FISH_CHEAT_CHILD;
                return None;
            }
        } else {
            *hs &= 0xFF_FFFF;
            *hs |= length << 0x18;
            if sinking {
                *hs |= HS_FISH_CHEAT_ADULT;
                return None;
            }
        }
        let mut gi = match record {
            r if r >= 60.0 => GI_RUPEE_PURPLE, // 13 lbs
            r if r >= 50.0 => GI_RUPEE_RED,    // 9 lbs
            r if r >= 40.0 => GI_RUPEE_BLUE,   // 6 lbs
            _ => GI_RUPEE_GREEN,
        };
        let (least, won, prize) = if s.adult { (60.0, HS_FISH_PRIZE_ADULT, GI_SCALE_GOLDEN) } else { (50.0, HS_FISH_PRIZE_CHILD, GI_HEART_PIECE) };
        if record >= least && *hs & won == 0 {
            *hs |= won;
            gi = prize;
            s.sinking_lure_location = play.rand.zero_float(3.999) as u8 + 1;
        }
        Some(gi)
    }

    /// `Fishing_UpdateOwner`.
    pub(crate) fn update_owner(&mut self, s: &mut Statics, play: &mut PlayState) {
        let water = water_surface_y(play);
        with_player(play, |p| {
            let pos = p.actor.world_pos;
            let mut alpha = p.actor.shape_shadow_alpha as i16;
            let target = if pos.x * pos.x + pos.z * pos.z < 920.0 * 920.0 { 0 } else { 200 };
            approach_s(&mut alpha, target, 1, 40);
            p.actor.shape_shadow_alpha = alpha as u8;
        });
        self.skel.update();
        let talking = play.message_state() != TEXT_STATE_NONE;
        if s.owner_theft_timer != 0 || talking {
            self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        } else {
            self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED;
        }
        let head_rot_target = if self.actor.xz_dist_to_player < 120.0 || talking { self.actor.shape_rot.y.wrapping_sub(self.actor.yaw_towards_player) } else { 0 };
        approach_s(&mut self.unk_164, head_rot_target.clamp(-10000, 10000), 3, 5000);
        if play.gameplay_frames.is_multiple_of(32) && play.rand.zero_one() < 0.3 {
            self.unk_162 = 4;
        }
        self.unk_160 = OWNER_BLINK_INDEX[self.unk_162 as usize];
        if self.unk_162 != 0 {
            self.unk_162 -= 1;
        }
        if s.owner_theft_timer != 0 {
            s.owner_theft_timer -= 1;
        }
        // His cap, on the hook.
        if !s.is_owners_hat_hooked
            && s.lure_equipped != FS_LURE_SINKING
            && s.rod_cast_state > 0
            && s.owner_hair == FS_OWNER_CAPPED
            && s.owner_theft_timer == 0
            && s.owner_head_pos.distance(s.lure_pos) < 25.0
        {
            s.owner_hair = FS_OWNER_BALD;
            s.is_owners_hat_hooked = true;
            play.start_textbox(0x4087, None);
        }
        if s.owner_hair == FS_OWNER_BALD {
            *high_score_mut(play) |= HS_FISH_STOLE_HAT;
        } else if s.owner_hair == FS_OWNER_CAPPED {
            *high_score_mut(play) &= !HS_FISH_STOLE_HAT;
        }
        if s.fishing_caught_text_delay != 0 {
            s.fishing_caught_text_delay -= 1;
            if s.fishing_caught_text_delay == 0 {
                play.start_textbox(s.fishing_caught_text_id, None);
            }
        }
        self.handle_owner_dialog(s, play);
        s.fishing_line_scale = 0.0015;
        s.fishing_time_played += 1;
        if s.fishing_playing_state != 0 && s.is_rod_visible {
            self.update_lure(s, play);
        }
        update_effects(s, play);
        let player_pos = link(play).pos;
        update_pond_props(s, play, player_pos);
        if no_sub_cam(s) {
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
        update_group_fishes(s, play, player_pos);
        // No leaving with the rod.
        if s.fishing_playing_state != 0 && s.fishing_player_cinematic_state == 0 && player_pos.z > 1360.0 && player_pos.x.abs() < 25.0 {
            hold_at_door(play);
            if s.fishing_cinematic_timer == 0 {
                s.fishing_player_cinematic_state = 10;
            }
        }
        // The sinking lure, found.
        let player_pos = link(play).pos;
        if s.sinking_lure_location != 0 {
            let [x, y, z] = SINKING_LURE_LOCATIONS[s.sinking_lure_location as usize - 1].map(|v| v as f32);
            if (player_pos.x - x).abs() < 25.0 && (player_pos.y - y).abs() < 10.0 && (player_pos.z - z).abs() < 25.0 {
                s.sinking_lure_location = 0;
                s.fishing_player_cinematic_state = 20;
                play.rumble.set_override(0.0, 150, 10, 10);
                play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
                stop_bgm(play, 20);
            }
        }
        if s.fishing_cinematic_timer != 0 {
            s.fishing_cinematic_timer -= 1;
        }
        self.update_cinematic(s, play);
        if s.sub_cam_id != SUB_CAM_ID_DONE {
            play.camera_set_at_eye(s.sub_cam_id, s.sub_cam_at, s.sub_cam_eye);
            approach_f(&mut s.sub_cam_vel_factor, 1.0, 1.0, 0.02);
            if s.sub_cam_eye.y <= water + 1.0 {
                water_lights(play, 1, if s.fishing_foggy { -178 } else { -46 });
            } else {
                water_lights(play, 0, 0);
            }
        }
        self.wade(s, play, water);
        self.update_storm(s, play);
        self.sfx_vecs[SFX_STREAM as usize] = project(play, STREAM_SFX_POS);
        if let Some(h) = play.cur_actor {
            play.audio.play_sfx_at_pos(SfxPos::ActorVec(h, SFX_STREAM), NA_SE_EV_WATER_WALL - SFX_FLAG);
        }
        // A length's weight in pounds.
        let length = s.fish_length_to_weigh as f32;
        play.save.minigame_score = (length * length * 0.0036 + 0.5) as i32 as u16;
    }

    /// `Fishing_UpdateOwner`'s `sFishingPlayerCinematicState`.
    fn update_cinematic(&mut self, s: &mut Statics, play: &mut PlayState) {
        let me = play.cur_actor;
        match s.fishing_player_cinematic_state {
            1 | 2 => {
                if s.fishing_player_cinematic_state == 1 {
                    start_sub_cam(s, play);
                    sub_cam_from_main(s, play);
                    s.fishing_player_cinematic_state = 2;
                    change_alpha(&mut play.save, HUD_VISIBILITY_A_B_MINIMAP);
                    s.sub_cam_vel_factor = 0.0;
                }
                self.follow_lure(s, play);
            }
            3 => {
                finish_sub_cam(s, play);
                s.fishing_player_cinematic_state = 0;
                s.sub_cam_id = SUB_CAM_ID_DONE;
                water_lights(play, 0, 0);
                with_player(play, |p| p.unk_860 = -5);
                s.d_80b7e0b0 = 5;
            }
            10 | 11 => {
                // The owner wants the rod back.
                if s.fishing_player_cinematic_state == 10 {
                    play.start_manual();
                    start_sub_cam(s, play);
                    play.player_set_cs_action_with_halted_actors(me, PLAYER_CSACTION_5);
                    sub_cam_from_main(s, play);
                    play.start_textbox(0x409E, None);
                    s.fishing_player_cinematic_state = 11;
                    play.rumble.set_override(0.0, 150, 10, 10);
                }
                hold_at_door(play);
                if play.message_state() == TEXT_STATE_NONE {
                    finish_sub_cam(s, play);
                    play.player_set_cs_action_with_halted_actors(me, PLAYER_CSACTION_7);
                    s.fishing_player_cinematic_state = 0;
                    s.sub_cam_id = SUB_CAM_ID_DONE;
                    s.fishing_cinematic_timer = 30;
                    water_lights(play, 0, 0);
                }
            }
            20 | 21 => {
                if s.fishing_player_cinematic_state == 20 {
                    play.start_manual();
                    start_sub_cam(s, play);
                    play.player_set_cs_action_with_halted_actors(me, PLAYER_CSACTION_5);
                    sub_cam_from_main(s, play);
                    play.start_textbox(0x409A, None);
                    s.fishing_player_cinematic_state = 21;
                    s.catch_cam_x = 45.0;
                    s.fishing_cinematic_timer = 10;
                }
                if s.fishing_cinematic_timer == 0 && play.message_should_advance() {
                    s.fishing_player_cinematic_state = 22;
                    s.fishing_cinematic_timer = 40;
                    play.player_set_cs_action_with_halted_actors(me, PLAYER_CSACTION_28);
                    s.sinking_lure_held_y = 0.0;
                }
            }
            22 => {
                if s.fishing_cinematic_timer == 30 {
                    play_bgm(play, 9, NA_BGM_ITEM_GET);
                }
                s.sinking_lure_found = true;
                approach_f(&mut s.sinking_lure_held_y, 71.0, 0.5, 3.0);
                let player = link(play);
                let mut m = MtxF::IDENTITY;
                m.rotate_y(eng_math::binang_to_rad(player.yaw));
                let mut src = Vec3::new(sin_s(play.gameplay_frames.wrapping_mul(0x1000) as i16), s.sinking_lure_held_y, -5.0);
                if !s.adult {
                    src.y -= 20.0;
                }
                s.sinking_lure_base_pos = player.pos + m.mult_vec3f(src);
                approach_f(&mut s.catch_cam_x, 15.0, 0.1, 0.75);
                let (y, z, at_y) = if s.adult { (60.0, -30.0, 62.0) } else { (40.0, -35.0, 40.0) };
                s.sub_cam_eye = player.pos + m.mult_vec3f(Vec3::new(s.catch_cam_x - 15.0, y, z));
                s.sub_cam_at = player.pos + Vec3::new(0.0, at_y, 0.0);
                if s.fishing_cinematic_timer == 0 && matches!(play.message_state(), TEXT_STATE_CHOICE | TEXT_STATE_NONE) && play.message_should_advance() {
                    close(play);
                    if play.msg_ctx.choice_index == 0 {
                        s.lure_equipped = FS_LURE_SINKING;
                        s.pond_owner_text_id_index = 0;
                    }
                    finish_sub_cam(s, play);
                    play.player_set_cs_action_with_halted_actors(me, PLAYER_CSACTION_7);
                    s.fishing_player_cinematic_state = 0;
                    s.sub_cam_id = SUB_CAM_ID_DONE;
                    with_player(play, |p| p.unk_860 = -5);
                    s.d_80b7e0b0 = 5;
                    s.sinking_lure_found = false;
                    s.fishing_music_delay = 20;
                    water_lights(play, 0, 0);
                }
            }
            _ => {}
        }
    }

    /// `Fishing_UpdateOwner`'s cinematic state 2: behind Link, on the lure; Z zooms in on it.
    fn follow_lure(&mut self, s: &mut Statics, play: &mut PlayState) {
        play.letterbox.set_size_target(27);
        let player = link(play);
        let (dx, dz) = (s.lure_pos.x - player.pos.x, s.lure_pos.z - player.pos.z);
        let lure_dist_xz = (dx * dx + dz * dz).sqrt();
        let mut m = MtxF::IDENTITY;
        m.rotate_y(atan2f(dz, dx));
        let lure_dist = m.mult_vec3f(Vec3::new(0.0, 0.0, 100.0));
        let frac = if s.rod_cast_state == 1 { 0.2 } else { 0.1 };
        let f = s.sub_cam_vel_factor;
        approach(&mut s.sub_cam_at, s.lure_pos, frac, Vec3::new(lure_dist.x.abs(), 50.0, lure_dist.z.abs()) * f);
        let src = Vec3::new(0.0 - s.d_80b7fed0, if s.adult { 80.0 } else { 55.0 }, -80.0);
        let mut eye_target = player.pos + m.mult_vec3f(src);
        approach_f(&mut s.d_80b7fed0, 30.0, 0.1, 0.4);
        if play.input.press.button & eng_input::pad::BTN_Z != 0 && s.lure_camera_zoom_level >= 0 && s.lure_bit_timer == 0 {
            s.lure_camera_zoom_level += 1;
            if s.lure_camera_zoom_level >= 4 {
                s.lure_camera_zoom_level = 0;
            }
            play.audio.play_sfx_centered(if matches!(s.lure_camera_zoom_level, 0 | 3) { NA_SE_SY_CAMERA_ZOOM_DOWN } else { NA_SE_SY_CAMERA_ZOOM_UP });
        }
        if s.rod_cast_state >= 3 {
            if lure_dist_xz < 110.0 {
                s.lure_camera_zoom_level = -1;
            } else if lure_dist_xz > 300.0 && s.lure_camera_zoom_level < 0 {
                s.lure_camera_zoom_level = 0;
            }
        }
        if s.lure_camera_zoom_level > 0 {
            // (lureDist is the way to the lure by now, 100 long.)
            let dist = ((lure_dist.x * lure_dist.x + lure_dist.z * lure_dist.z).sqrt() * 0.001).min(1.0);
            let offset = if s.lure_camera_zoom_level == 2 { 0.3 } else { 0.1 };
            let factor = 0.4 + offset + (dist * 0.4);
            eye_target.x += (s.lure_pos.x - eye_target.x) * factor;
            eye_target.y += ((s.lure_pos.y - eye_target.y) * factor) + 20.0;
            eye_target.z += (s.lure_pos.z - eye_target.z) * factor;
            s.fishing_line_scale = 0.0005000001;
        }
        approach(&mut s.sub_cam_eye, eye_target, 0.3, Vec3::new(lure_dist.x.abs(), 20.0, lure_dist.z.abs()) * f);
    }

    /// `Fishing_UpdateOwner`'s mud and splashes round Link's feet.
    fn wade(&mut self, s: &mut Statics, play: &mut PlayState, water: f32) {
        let player = link(play);
        if player.floor_height < water - 3.0 && player.pos.y < player.floor_height + 3.0 && player.speed > 1.0 && play.gameplay_frames.is_multiple_of(2) {
            let x = player.pos.x + play.rand.centered_float(20.0);
            let z = player.pos.z + play.rand.centered_float(20.0);
            spawn_water_dust(&mut s.effects, &mut play.rand, None, Vec3::new(x, player.floor_height + 5.0, z), 0.5);
        }
        if player.floor_height < water && player.floor_height > water - 10.0 && player.speed >= 4.0 && play.gameplay_frames.is_multiple_of(4) {
            for _ in 0..10 {
                let speed_xz = play.rand.zero_float(1.5) + 1.5;
                let angle = play.rand.zero_float(6.28);
                let vel = Vec3::new(angle.sin() * speed_xz, play.rand.zero_float(3.0) + 2.0, angle.cos() * speed_xz);
                let pos = Vec3::new(player.pos.x + 2.0 * vel.x, water, player.pos.z + 2.0 * vel.z);
                let scale = play.rand.zero_float(0.01) + 0.020000001;
                spawn_dust_splash(&mut s.effects, &mut play.rand, None, pos, vel, scale);
            }
        }
    }

    /// `Fishing_UpdateOwner`'s weather.
    fn update_storm(&mut self, s: &mut Statics, play: &mut PlayState) {
        if s.storm_chance_timer >= 2 {
            s.storm_chance_timer -= 1;
        }
        if s.storm_chance_timer == 1 && play.message_state() == TEXT_STATE_NONE && s.fishing_time_played & 0xFFF == 0xFFF {
            s.storm_chance_timer = 200;
            if play.rand.zero_one() < 0.5 {
                s.storm_strength_target = play.rand.zero_float(10.0) as u8 + 5;
                play.env_ctx.storm_request = STORM_REQUEST_START;
            } else {
                s.storm_strength_target = 0;
                play.env_ctx.storm_request = STORM_REQUEST_STOP;
            }
        }
        approach_f(&mut s.storm_strength, s.storm_strength_target as f32, 1.0, 0.05);
        if s.storm_strength > 0.0 {
            let target = ((s.storm_strength * 0.03) + 0.8).min(1.2);
            approach_f(&mut s.storm_sfx_freq_scale, target, 1.0, 0.01);
        }
        let target = ((10.0 - s.storm_strength) * 150.1).max(0.0);
        let storm_z = &mut self.sfx_vecs[SFX_STORM as usize].z;
        approach_f(storm_z, target, 1.0, 5.0);
        if *storm_z < 1500.0
            && let Some(h) = play.cur_actor
        {
            play.audio.func_800f436c(SfxPos::ActorVec(h, SFX_STORM), NA_SE_EV_RAIN - SFX_FLAG, s.storm_sfx_freq_scale);
        }
        if s.storm_strength_target != 0 {
            approach_f(&mut s.fishing_storm_shade, -200.0, 1.0, 2.0);
        } else {
            approach_zero_f(&mut s.fishing_storm_shade, 1.0, 2.0);
        }
        play.env_ctx.adj_light1_color = [f2s(s.fishing_storm_shade); 3];
        let drops = s.storm_strength as u8;
        if drops > 0 {
            let rot = Vec3::new(PI / 2.0 + 0.1, 1.0, (play.input_dir_yaw() as f32 * -(PI / 32768.0)) + 1.0);
            let mut i = 0;
            while i < drops {
                let x = play.view.eye.x + play.rand.centered_float(700.0);
                let y = (play.rand.zero_float(100.0) + 150.0) - 170.0;
                let z = play.view.eye.z + play.rand.centered_float(700.0);
                let pos = Vec3::new(x, y, z);
                if pos.z < 1160.0 {
                    // One behind the camera is tried again.
                    if project(play, pos).z < 0.0 {
                        continue;
                    }
                    spawn_rain_drop(&mut s.effects, pos, rot);
                }
                i += 1;
            }
        }
    }
}

/// Link's held at the door.
fn hold_at_door(play: &mut PlayState) {
    with_player(play, |p| {
        p.actor.world_pos.z = 1360.0;
        p.actor.speed_xz = 0.0;
    });
}
