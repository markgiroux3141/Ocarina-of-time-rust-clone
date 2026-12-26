//! `Boss_Tw`'s merged Twinrova (`BossTw_TwinrovaUpdate` and the actions it runs): from pillar to
//! pillar, her blasts, the stun and the damage; and what her update does for the whole fight from its
//! first frame, unseen: the room's light, the particles, Link's freezing. The overlay's notes are in
//! `boss_tw`.

use eng_math::{approach_f, approach_s, f2s, sin_s};
use glam::Vec3;
use oot_game::actor::{BGCHECKFLAG_GROUND, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::audio::sfx::{NA_SE_VO_LI_FREEZE, SFX_FLAG, SfxPos};
use oot_game::collision_check::{AC_HIT, COL_MATERIAL_HIT3, COL_MATERIAL_METAL, DMG_HOOKSHOT, collision_check_get_sword_damage};
use oot_game::env::LIGHT_BLEND_OVERRIDE_FULL_CONTROL;
use oot_game::play::PlayState;
use oot_game::skelanime_std::ANIMMODE_ONCE_INTERP;

use crate::boss_tw::*;
use crate::boss_tw_effects::*;

const HOVER: &str = "gTwinrovaHoverAnim";

impl BossTw {
    /// `Math_ApproachF` of each of her place's axes to `targetPos`, by up to 1.5 of its speed.
    fn approach_target(&mut self, fraction: f32) {
        for k in 0..3 {
            approach_f(&mut self.actor.world_pos[k], self.target_pos[k], fraction, self.actor.velocity[k].abs() * 1.5);
        }
    }

    /// `BossTw_TwinrovaSetupArriveAtTarget`.
    fn twinrova_setup_arrive_at_target(&mut self, play: &mut PlayState) {
        self.action = Action::TwinrovaArriveAtTarget;
        self.morph_to_loop(HOVER, -3.0);
        self.work[CS_TIMER_1] = play.rand.zero_float(100.0) as i16;
        self.timers[1] = 25;
        self.rotate_speed = 0.0;
    }

    /// `BossTw_TwinrovaArriveAtTarget`.
    pub(crate) fn twinrova_arrive_at_target(&mut self, _play: &mut PlayState) {
        self.skel.update();
        self.approach_target(0.1);
        approach_f(&mut self.target_pos.y, 380.0, 1.0, 2.0);
        if self.timers[1] == 1 {
            // BossTw_TwinrovaSetupChargeBlast.
            self.action = Action::TwinrovaChargeBlast;
            self.play_once_to_end("gTwinrovaWindUpAnim", -5.0);
            self.cs_state1 = 0;
        }
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, f2s(self.rotate_speed));
        approach_f(&mut self.rotate_speed, 4096.0, 1.0, 350.0);
    }

    /// `BossTw_TwinrovaChargeBlast`: which blast: three of a kind and then three of the other, any with
    /// under 10 health.
    pub(crate) fn twinrova_charge_blast(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.approach_target(0.03);
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x1000);
        if self.anim_done() {
            if (self.actor.col_chk_info.health as i8) < 10 {
                st(play).twinrova_blast_type = play.rand.zero_float(1.99) as u8;
            } else {
                let s = st(play);
                s.fixed_blast_seq += 1;
                if s.fixed_blast_seq >= 4 {
                    s.fixed_blast_seq = 1;
                    s.fixed_blast_type = (s.fixed_blast_type == 0) as u8;
                }
                s.twinrova_blast_type = s.fixed_blast_type;
            }
            self.twinrova_setup_shoot_blast(play);
        }
    }

    /// `BossTw_TwinrovaSetupShootBlast`. **@bug (game)**: the fire's last frame, the ice's too.
    pub(crate) fn twinrova_setup_shoot_blast(&mut self, play: &mut PlayState) {
        self.action = Action::TwinrovaShootBlast;
        let ice = st(play).twinrova_blast_type == 0;
        self.morph_to_play_once(if ice { "gTwinrovaIceAttackAnim" } else { "gTwinrovaFireAttackAnim" }, 0.0);
        self.workf[ANIM_SW_TGT] = self.last_frame("gTwinrovaFireAttackAnim");
    }

    /// `BossTw_TwinrovaShootBlast`: the blast at frame 12, off the scepter of its kind.
    pub(crate) fn twinrova_shoot_blast(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.on_frame(8.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_THROW_MASIC);
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_YOUNG_SHOOTVC);
        }
        if self.skel.on_frame(12.0) {
            let fire = st(play).twinrova_blast_type != 0;
            let (params, pos) = if fire { (TW_FIRE_BLAST, self.right_scepter_pos) } else { (TW_ICE_BLAST, self.left_scepter_pos) };
            // @bug (game): twMagic->blastType is read whether it's there or not.
            let blast_type = match play.actor_spawn_as_child(&mut self.actor, ACTOR_BOSS_TW, pos, [0; 3], params) {
                Ok(h) => {
                    if let Some(b) = play.actors.downcast_mut::<BossTw>(h) {
                        b.blast_type = fire as i16;
                    }
                    fire as i16
                }
                Err(e) => {
                    log::warn!("Boss_Tw: blast {params} not spawned: {e:?}");
                    0
                }
            };
            st(play).env_type = blast_type as i8 + 1;
            for _ in 0..100 {
                let vel = centered(play, 30.0);
                let scale = (play.rand.zero_float(2.0) as i16 + 11) as f32;
                add_dot(play, pos, vel, Vec3::ZERO, scale, blast_type, 75);
            }
        }
        if self.anim_done() {
            // BossTw_TwinrovaSetupDoneBlastShoot.
            self.action = Action::TwinrovaDoneBlastShoot;
            self.morph_to_loop(HOVER, -10.0);
            self.timers[1] = 60;
        }
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x1000);
    }

    /// `BossTw_TwinrovaDoneBlastShoot`: until the shield's charge is let go; a laugh if Link's been hit.
    pub(crate) fn twinrova_done_blast_shoot(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timers[1] == 0 && st(play).shield_blasting == 0 {
            if self.timers[2] == 0 {
                self.twinrova_setup_fly(play);
            } else {
                // BossTw_TwinrovaSetupLaugh.
                self.action = Action::TwinrovaLaugh;
                self.play_once_to_end("gTwinrovaLaughAnim", 0.0);
                self.actor.speed_xz = 0.0;
            }
        }
        st(play).shield_blasting = 0;
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, 0x1000);
    }

    /// `BossTw_TwinrovaDamage`: stunned, or while she is, hurt.
    pub(crate) fn twinrova_damage(&mut self, play: &mut PlayState, damage: u8) {
        if self.action != Action::TwinrovaStun {
            self.morph_to_play_once("gTwinrovaChargedAttackHitAnim", -15.0);
            self.timers[0] = 150;
            self.timers[1] = 20;
            self.cs_state1 = 0;
            self.actor.velocity.y = 0.0;
        } else {
            self.work[FOG_TIMER] = 10;
            self.work[INVINC_TIMER] = 20;
            self.play_once_to_end("gTwinrovaDamageAnim", -3.0);
            self.cs_state1 = 1;
            let health = &mut self.actor.col_chk_info.health;
            *health = health.wrapping_sub(damage);
            if (*health as i8) < 0 {
                *health = 0;
            }
            if *health == 0 {
                self.twinrova_setup_death_cs(play);
                enemy_start_finishing_blow(play, &self.actor);
                audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_YOUNG_DEAD);
                return;
            }
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_YOUNG_DAMAGE2);
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_CUTBODY);
        }
        self.action = Action::TwinrovaStun;
    }

    /// `BossTw_TwinrovaStun`: down off the air, her fires out, the hookshot pulling Link to her.
    pub(crate) fn twinrova_do_stun(&mut self, play: &mut PlayState) {
        self.unk_5f8 = true;
        self.actor.flags |= ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
        let cloud = if st(play).twinrova_blast_type == 0 { TWEFF_3 } else { TWEFF_2 };
        if self.work[CS_TIMER_1] % 8 == 0 {
            let x = play.rand.centered_float(20.0);
            let y = play.rand.centered_float(40.0) + 20.0;
            let pos = self.actor.world_pos + Vec3::new(x, y, play.rand.centered_float(20.0));
            let scale = play.rand.zero_float(5.0) + 10.0;
            add_dmg_cloud(play, cloud, pos, Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), scale, 0, 0, 150);
        }
        self.skel.update();
        self.work[UNK_S8] = (self.work[UNK_S8] + 20).min(255);
        approach_f(&mut self.workf[UNK_F12], 0.0, 1.0, 0.05);
        self.actor.world_pos.y += self.actor.velocity.y;
        approach_f(&mut self.actor.velocity.y, -5.0, 1.0, 0.5);
        self.actor.world_pos.y -= 30.0;
        self.actor.update_bg_check_info(&play.col, 50.0, 50.0, 100.0, UPDBGCHECKINFO_FLAG_2);
        self.actor.world_pos.y += 30.0;
        if self.cs_state1 == 0 {
            if self.timers[1] == 0 {
                self.cs_state1 = 1;
                self.workf[ANIM_SW_TGT] = self.last_frame("gTwinrovaStunStartAnim");
                if let Some(a) = self.anims.get("gTwinrovaStunStartAnim") {
                    self.skel.change(a.clone(), 1.0, 0.0, self.workf[ANIM_SW_TGT], ANIMMODE_ONCE_INTERP, 0.0);
                }
            }
        } else if self.anim_done() {
            self.workf[ANIM_SW_TGT] = 1000.0;
            self.morph_to_loop("gTwinrovaStunLoopAnim", 0.0);
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            self.actor.velocity.y = 0.0;
        }
        if self.timers[0] == 0 {
            // BossTw_TwinrovaSetupGetUp.
            self.play_once_to_end("gTwinrovaStunEndAnim", 0.0);
            self.action = Action::TwinrovaGetUp;
            self.timers[0] = 50;
        }
    }

    /// `BossTw_TwinrovaGetUp`.
    pub(crate) fn twinrova_get_up(&mut self, play: &mut PlayState) {
        self.skel.update();
        approach_f(&mut self.actor.world_pos.y, self.target_pos.y, 0.05, 5.0);
        if self.anim_done() {
            self.workf[ANIM_SW_TGT] = 1000.0;
            self.morph_to_loop(HOVER, 0.0);
        }
        if self.timers[0] == 0 {
            self.twinrova_setup_fly(play);
        }
    }

    /// `BossTw_TwinrovaSetupFly`: another pillar, over 300 from Link.
    pub(crate) fn twinrova_setup_fly(&mut self, play: &mut PlayState) {
        let player = link(play).pos;
        loop {
            self.work[TW_PLLR_IDX] = (self.work[TW_PLLR_IDX] + play.rand.zero_float(2.99) as i16 + 1) % 4;
            self.target_pos = TWINROVA_PILLAR_POS[self.work[TW_PLLR_IDX] as usize];
            let (dx, dz) = (self.target_pos.x - player.x, self.target_pos.z - player.z);
            if dx * dx + dz * dz > 300.0 * 300.0 {
                break;
            }
        }
        self.target_pos.y = 480.0;
        self.action = Action::TwinrovaFly;
        self.rotate_speed = 0.0;
        self.actor.speed_xz = 0.0;
        (self.actor.world_rot.x, self.actor.world_rot.y, _) = way(self.actor.world_pos, self.target_pos);
        self.morph_to_loop(HOVER, -10.0);
    }

    /// `BossTw_TwinrovaFly`.
    pub(crate) fn twinrova_fly(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_FLY - SFX_FLAG);
        self.skel.update();
        let (pitch, yaw, xz) = way(self.actor.world_pos, self.target_pos);
        let step = f2s(self.rotate_speed);
        approach_s(&mut self.actor.world_rot.x, pitch, 0xA, step);
        approach_s(&mut self.actor.world_rot.y, yaw, 0xA, step);
        approach_s(&mut self.actor.shape_rot.y, yaw, 0xA, step);
        approach_f(&mut self.rotate_speed, 2000.0, 1.0, 100.0);
        approach_f(&mut self.actor.speed_xz, 30.0, 1.0, 2.0);
        self.actor.update_velocity_xyz();
        self.approach_target(0.1);
        approach_f(&mut self.target_pos.y, 380.0, 1.0, 2.0);
        if xz < 200.0 {
            self.twinrova_setup_arrive_at_target(play);
        }
    }

    /// `BossTw_TwinrovaSpin`: shots clang off her.
    pub(crate) fn twinrova_spin(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.timers[0] != 0 {
            self.collider.base.col_type = COL_MATERIAL_METAL;
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_sub(0x3000);
            if self.timers[0] % 4 == 0 {
                audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_ROLL);
            }
        } else {
            self.twinrova_setup_fly(play);
        }
    }

    /// `BossTw_TwinrovaLaugh`.
    pub(crate) fn twinrova_laugh(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.on_frame(10.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_YOUNG_LAUGH);
        }
        if self.anim_done() {
            self.twinrova_setup_fly(play);
        }
    }

    /// `BossTw_TwinrovaUpdate`.
    pub(crate) fn update_twinrova(&mut self, play: &mut PlayState) {
        self.actor.flags &= !ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
        self.unk_5f8 = false;
        self.collider.base.col_type = COL_MATERIAL_HIT3;
        let fog = self.scene_fog(play);
        self.approach_fog(fog, 10.0);
        self.work[CS_TIMER_1] = self.work[CS_TIMER_1].wrapping_add(1);
        self.work[CS_TIMER_2] = self.work[CS_TIMER_2].wrapping_add(1);
        self.count_and_act(play);

        let l = link(play);
        if !matches!(self.action, Action::TwinrovaShootBlast | Action::TwinrovaChargeBlast)
            && self.visible
            && !self.unk_5f8
            && l.faces(self.actor.yaw_towards_player, 0x1000)
            && l.unk_a73 != 0
        {
            // BossTw_TwinrovaSetupSpin.
            self.action = Action::TwinrovaSpin;
            self.morph_to_loop(HOVER, 0.0);
            self.timers[0] = 20;
            self.actor.speed_xz = 0.0;
        }
        self.blink();
        if self.work[CS_TIMER_2] % 32 == 0 && self.action != Action::TwinrovaMergeCS && play.rand.zero_one() < 0.3 {
            self.work[BLINK_IDX] = 4;
        }
        if self.action == Action::TwinrovaMergeCS {
            self.wink();
        } else {
            match self.action {
                Action::TwinrovaStun => self.eye_tex_idx = 1,
                Action::TwinrovaDeathCS => self.eye_tex_idx = 2,
                _ => {}
            }
            self.left_eye_tex_idx = self.eye_tex_idx;
        }
        if self.visible && !self.unk_5f8 {
            self.work[UNK_S8] = (self.work[UNK_S8] - 20).max(0);
            approach_f(&mut self.workf[UNK_F12], 1.0, 1.0, 0.05);
            for (from, args) in [(self.left_scepter_pos, 0), (self.right_scepter_pos, 1)] {
                for _ in 0..2 {
                    let pos = from + centered(play, 30.0);
                    let ax = play.rand.centered_float(0.5);
                    let az = play.rand.centered_float(0.5);
                    let scale = (play.rand.zero_float(2.0) as i16 + 7) as f32;
                    add_dot(play, pos, Vec3::ZERO, Vec3::new(ax, 0.4, az), scale, args, 75);
                }
            }
        }
        self.collider.dim.radius = if self.action == Action::TwinrovaSpin { 70 } else { 35 };
        self.collider.dim.height = 150;
        self.collider.dim.y_shift = -60;
        self.collider.update(&self.actor);
        if self.work[INVINC_TIMER] == 0 {
            self.twinrova_check_hit(play);
        }
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.update_light(play);
        self.update_effects(play);

        if st(play).freeze_state == 1 {
            st(play).freeze_state = 2;
            add_player_freeze(play);
            if let Some(h) = play.player {
                play.audio.play_sfx_at_pos(SfxPos::Actor(h), NA_SE_VO_LI_FREEZE);
                play.audio.play_sfx_at_pos(SfxPos::Actor(h), NA_SE_PL_FREEZE);
            }
            let s = st(play);
            if s.shield_fire_charge != 0 {
                s.shield_fire_charge = 4;
            }
        }
        if link(play).burning {
            let s = st(play);
            if s.shield_ice_charge != 0 {
                s.shield_ice_charge = 4;
            }
        }
    }

    /// `BossTw_TwinrovaUpdate`'s hits: the shield's charge stuns her; stunned, a sword's own damage and
    /// anything else 2, but the hookshot none, and nothing but a sword the last 2 of her health.
    fn twinrova_check_hit(&mut self, play: &mut PlayState) {
        let hit = self.collider.base.ac_flags & AC_HIT != 0;
        if self.action != Action::TwinrovaStun {
            if self.twinrova_stun {
                self.twinrova_stun = false;
                self.work[FOG_TIMER] = 10;
                self.twinrova_damage(play, 0);
                audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_YOUNG_DAMAGE);
            } else if hit {
                // @bug (game): the slingshot's and the arrows' own branch is empty.
                self.collider.base.ac_flags &= !AC_HIT;
            }
        } else if hit {
            self.collider.base.ac_flags &= !AC_HIT;
            let flags = self.collider.info.ac_hit_elem.map_or(0, |e| e.at_dmg_info.dmg_flags);
            let sword = collision_check_get_sword_damage(flags);
            if flags & DMG_HOOKSHOT == 0 {
                let damage = match sword {
                    0 if (self.actor.col_chk_info.health as i8) < 3 => 0,
                    0 => 2,
                    d => d,
                };
                self.twinrova_damage(play, damage);
            }
        }
    }

    /// `BossTw_TwinrovaUpdate`'s light, by `sEnvType`.
    fn update_light(&mut self, play: &mut PlayState) {
        play.env_ctx.light_blend_override = LIGHT_BLEND_OVERRIDE_FULL_CONTROL;
        let wave = |step: i32| sin_s((self.work[CS_TIMER_1] as i32 * step) as i16);
        let (setting, target, step) = match st(play).env_type {
            // Math_ApproachZeroF.
            0 => (None, 0.0, 0.02),
            1 => (Some(3), 0.5, 0.05),
            2 => (Some(2), wave(0x3000) * 0.03 + 0.5, 0.05),
            3 => (Some(3), 1.0, 0.1),
            4 => (Some(2), wave(0x3E00) * 0.05 + 0.95, 0.1),
            5 => (Some(0), 1.0, 0.05),
            _ => return,
        };
        if let Some(s) = setting {
            play.env_ctx.light_setting = s;
        }
        approach_f(&mut play.env_ctx.light_blend, target, 1.0, step);
    }
}
