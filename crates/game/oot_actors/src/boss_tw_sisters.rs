//! `Boss_Tw`'s sisters: Kotake's ice and Koume's fire (`BossTw_Update` and the actions it runs), and
//! the wait of whoever isn't there. The overlay's notes are in `boss_tw`.

use eng_input::pad::BTN_R;
use eng_math::{approach_f, approach_s, f2s, sin_s};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, BGCHECKFLAG_GROUND, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{actor_set_player_knockback_large, audio_play_actor_sfx2};
use oot_game::audio::sfx::{NA_SE_IT_SHIELD_REFLECT_MG, SFX_FLAG, SfxPos};
use oot_game::camera::f_atan2f;
use oot_game::collision_check::{AC_HIT, COL_MATERIAL_HIT3, COL_MATERIAL_METAL};
use oot_game::play::PlayState;
use oot_game::sys_matrix::MtxF;

use crate::bg_spot02_objects::NA_SE_VO_LI_DEMO_DAMAGE;
use crate::boss_tw::*;
use crate::boss_tw_effects::*;

/// `sPillarPositions`.
pub const PILLAR_POSITIONS: [Vec3; 4] = [Vec3::new(600.0, 400.0, 0.0), Vec3::new(0.0, 400.0, 600.0), Vec3::new(-600.0, 400.0, 0.0), Vec3::new(0.0, 400.0, -600.0)];

/// `BossTw_CheckBeamReflection`'s three.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BeamShield {
    /// 0: not on a shield.
    None,
    /// 1: the mirror shield turns it.
    Reflected,
    /// 2: another splits it.
    Diverted,
}

/// `to` as seen from a beam at `from`: `Matrix_RotateX(-pitch, MTXMODE_NEW)`, `Matrix_RotateY(-yaw,
/// MTXMODE_APPLY)`: +z along it.
fn along_beam(from: Vec3, pitch: f32, yaw: f32, to: Vec3) -> Vec3 {
    let mut m = MtxF::IDENTITY;
    m.rotate_x(-pitch);
    m.rotate_y(-yaw);
    m.mult_vec3f(to - from)
}

/// `Matrix_Translate(from, MTXMODE_NEW)`, turned `yaw` and `pitch`: the beam's own way out.
pub(crate) fn beam_mtx(from: Vec3, pitch: f32, yaw: f32) -> MtxF {
    let mut m = MtxF::set_translate(from.x, from.y, from.z);
    m.rotate_y(yaw);
    m.rotate_x(pitch);
    m
}

impl BossTw {
    /// `((BossTw*)this->actor.parent)`: the other sister, as `f` sees her.
    fn other<R>(&self, play: &mut PlayState, f: impl FnOnce(&mut BossTw) -> R) -> Option<R> {
        self.actor.parent.and_then(|h| play.actors.downcast_mut::<BossTw>(h)).map(f)
    }

    /// The other sister's where, if she's shooting her beam.
    fn other_shooting(&self, play: &mut PlayState) -> Option<Vec3> {
        self.other(play, |o| (o.action == Action::ShootBeam).then_some(o.actor.world_pos)).flatten()
    }

    /// `BossTw_SetupTurnToPlayer`.
    fn setup_turn_to_player(&mut self, play: &mut PlayState) {
        self.action = Action::TurnToPlayer;
        self.timers[0] = if self.other_shooting(play).is_some() { 40 } else { 60 };
        self.rotate_speed = 0.0;
    }

    /// `BossTw_TurnToPlayer`: facing Link where she stopped; then, from a pillar and the other not
    /// shooting, the beam. (The C doesn't ask if there's another: a sister alone can't be.)
    pub(crate) fn turn_to_player(&mut self, play: &mut PlayState) {
        self.skel.update();
        approach_f(&mut self.actor.speed_xz, 0.0, 1.0, 1.0);
        let step = f2s(self.rotate_speed);
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, step);
        approach_s(&mut self.actor.shape_rot.x, 0, 5, step);
        approach_f(&mut self.rotate_speed, 4096.0, 1.0, 200.0);
        self.actor.update_velocity_xyz();
        self.actor.update_pos();
        if self.timers[0] == 0 {
            if self.other_shooting(play).is_none() && self.work[CAN_SHOOT] != 0 {
                self.work[CAN_SHOOT] = 0;
                self.setup_shoot_beam(play);
                self.actor.speed_xz = 0.0;
            } else {
                self.setup_fly_to(play);
            }
        }
    }

    /// `BossTw_SetupFlyTo`: to the other sister as she shoots, somewhere, or a pillar to shoot from.
    pub(crate) fn setup_fly_to(&mut self, play: &mut PlayState) {
        self.unk_5f8 = true;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::FlyTo;
        self.rotate_speed = 0.0;
        self.morph_to_loop(FLY, -10.0);
        let near = play.rand.zero_one() < 0.5;
        if let Some(other) = near.then(|| self.other_shooting(play)).flatten() {
            self.target_pos.x = other.x + play.rand.centered_float(200.0);
            self.target_pos.y = play.rand.zero_float(200.0) + 340.0;
            self.target_pos.z = other.z + play.rand.centered_float(200.0);
            self.timers[0] = play.rand.zero_float(50.0) as i16 + 50;
        } else if play.rand.zero_one() < 0.5 {
            self.target_pos.x = play.rand.centered_float(800.0);
            self.target_pos.y = play.rand.zero_float(200.0) + 340.0;
            self.target_pos.z = play.rand.centered_float(800.0);
            self.timers[0] = play.rand.zero_float(50.0) as i16 + 50;
        } else {
            self.target_pos = PILLAR_POSITIONS[play.rand.zero_float(4.0 - 0.01) as usize];
            self.timers[0] = 200;
            self.work[CAN_SHOOT] = 1;
        }
    }

    /// `BossTw_FlyTo`.
    pub(crate) fn fly_to(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_FLY - SFX_FLAG);
        approach_f(&mut self.scepter_alpha, 0.0, 1.0, 10.0);
        self.skel.update();
        let (pitch, yaw, xz) = way(self.actor.world_pos, self.target_pos);
        let step = f2s(self.rotate_speed);
        approach_s(&mut self.actor.world_rot.x, pitch, 0xA, step);
        approach_s(&mut self.actor.world_rot.y, yaw, 0xA, step);
        approach_s(&mut self.actor.shape_rot.y, yaw, 0xA, step);
        approach_s(&mut self.actor.shape_rot.x, pitch, 0xA, step);
        approach_f(&mut self.rotate_speed, 4096.0, 1.0, 100.0);
        approach_f(&mut self.actor.speed_xz, 10.0, 1.0, 1.0);
        self.actor.update_velocity_xyz();
        self.actor.update_pos();
        if self.timers[0] == 0 || xz < 70.0 {
            self.setup_turn_to_player(play);
        }
    }

    /// `BossTw_SetupShootBeam`.
    pub(crate) fn setup_shoot_beam(&mut self, play: &mut PlayState) {
        self.action = Action::ShootBeam;
        self.play_once_to_end("gTwinrovaKotakeKoumeChargeUpAttackStartAnim", -5.0);
        self.timers[1] = 70;
        self.target_pos = link(play).pos;
        self.cs_state1 = 0;
        self.beam_dist = 0.0;
        self.beam_reflection_dist = 0.0;
        self.beam_shoot_state = -1;
        self.beam_scale = 0.01;
        self.beam_reflection_origin = self.beam_origin;
        self.flame_alpha = 0.0;
        self.spawn_portal_alpha = 0.0;
        self.spawn_portal_scale = 2000.0;
        self.update_rate1 = 0.0;
        self.portal_rotation = 0.0;
        self.update_rate2 = 0.0;
    }

    /// `BossTw_SpawnGroundBlast`: `blast_type` 1 the fire on the ground, else the ice, each drawn by
    /// its sister.
    pub(crate) fn spawn_ground_blast(&mut self, play: &mut PlayState, blast_type: i16) {
        for _ in 0..BOSS_TW_EFFECT_COUNT {
            let vx = play.rand.centered_float(20.0);
            let vy = play.rand.zero_float(10.0);
            let vz = play.rand.centered_float(20.0);
            let ax = play.rand.centered_float(0.25);
            let az = play.rand.centered_float(0.25);
            let scale = (play.rand.zero_float(2.0) as i16 + 8) as f32;
            add_dot(play, self.ground_blast_pos, Vec3::new(vx, vy, vz), Vec3::new(ax, 0.2, az), scale, blast_type, 75);
        }
        let fire = blast_type == 1;
        st(play).ground_blast_type = if fire { 1 } else { 2 };
        let params = if fire { TW_FIRE_BLAST_GROUND } else { TW_ICE_BLAST_GROUND };
        let pos = self.ground_blast_pos;
        let blast = match play.actor_spawn_as_child(&mut self.actor, ACTOR_BOSS_TW, pos, [0; 3], params) {
            Ok(h) => h,
            Err(e) => {
                log::warn!("Boss_Tw: ground blast {params} not spawned: {e:?}");
                return;
            }
        };
        let sisters = self.with(play, Who::Twinrova, |t| t.action == Action::Wait).unwrap_or(false);
        if let Some(b) = play.actors.downcast_mut::<BossTw>(blast) {
            b.timers[0] = if sisters { 100 } else { 50 };
        }
        if fire {
            self.with(play, Who::Koume, |k| {
                k.workf[KM_GD_FLM_A] = 255.0;
                k.workf[KM_GD_SMOKE_A] = 255.0;
                k.workf[KM_GRND_CRTR_A] = 255.0;
                k.workf[KM_GD_FLM_SCL] = 1.0;
                k.workf[KM_GD_CRTR_SCL] = 0.005;
                k.ground_blast_pos2 = pos;
            });
            st(play).env_type = 4;
        } else {
            self.with(play, Who::Kotake, |k| {
                k.workf[UNK_F11] = 50.0;
                k.workf[UNK_F9] = 250.0;
                k.workf[UNK_F12] = 0.005;
                k.workf[UNK_F14] = 1.0;
                k.workf[UNK_F16] = 70.0;
                k.ground_blast_pos2 = pos;
            });
            st(play).env_type = 3;
        }
    }

    /// `BossTw_BeamHitPlayerCheck`.
    fn beam_hit_player_check(&mut self, play: &mut PlayState) -> bool {
        let l = link(play);
        let v = along_beam(self.beam_origin, self.beam_pitch, self.beam_yaw, l.pos);
        if !(v.x.abs() < 20.0 && v.y.abs() < 50.0 && v.z > 100.0 && v.z <= self.beam_dist) {
            return false;
        }
        // sTwinrovaPtr->timers[2]: since he was last hit.
        let free = with_tw(play, Who::Twinrova, |t| t.timers[2] == 0 && std::mem::replace(&mut t.timers[2], 150) == 0);
        if free == Some(true) {
            self.beam_dist = (l.pos - self.beam_origin).length();
            actor_set_player_knockback_large(play, 3.0, self.actor.shape_rot.y, 0.0, 0x20);
            if self.kind() == TW_KOTAKE {
                let s = st(play);
                if s.freeze_state == 0 {
                    s.freeze_state = 1;
                }
            } else if !l.burning {
                burn_player(play);
                player_voice(play, NA_SE_VO_LI_DEMO_DAMAGE);
            }
        }
        true
    }

    /// `BossTw_CheckBeamReflection`: the shield up, against the beam, and the beam on it.
    fn check_beam_reflection(&mut self, play: &mut PlayState) -> BeamShield {
        let l = link(play);
        if !l.shielding || !l.faces(self.actor.shape_rot.y, 0x2000) {
            return BeamShield::None;
        }
        // Ten in front of him.
        let at = l.pos + turned(l.yaw as f32 / 0x8000 as f32 * std::f32::consts::PI, Vec3::new(0.0, 0.0, 10.0));
        let v = along_beam(self.beam_origin, self.beam_pitch, self.beam_yaw, at);
        if !(v.x.abs() < 30.0 && v.y.abs() < 70.0 && v.z > 100.0 && v.z <= self.beam_dist) {
            return BeamShield::None;
        }
        let dist = (at - self.beam_origin).length();
        if l.mirror_shield {
            self.beam_dist = dist;
            return BeamShield::Reflected;
        }
        let diverted = st(play).beam_divert_timer;
        if diverted > 10 {
            return BeamShield::None;
        }
        if diverted == 0 {
            add_shield_deflect(play, 10.0, self.kind());
            play.env_ctx.light_blend = 1.0;
            self.timers[0] = 10;
            play.audio.play_sfx_centered(NA_SE_IT_SHIELD_REFLECT_MG2);
        }
        st(play).beam_divert_timer += 1;
        self.beam_dist = dist;
        BeamShield::Diverted
    }

    /// `BossTw_BeamReflHitCheck`: the turned beam on something at `pos`, which stops it a little behind.
    fn beam_refl_hit_check(&mut self, pos: Vec3) -> bool {
        let v = along_beam(self.beam_reflection_origin, self.beam_reflection_pitch, self.beam_reflection_yaw, pos);
        let hit = v.x.abs() < 50.0 && v.y.abs() < 50.0 && v.z > 100.0 && v.z <= self.beam_reflection_dist;
        if hit {
            self.beam_reflection_dist = (pos - self.beam_reflection_origin).length() * 1.1;
        }
        hit
    }

    /// `BossTw_AddFlameEffect` as the beam's: thrown about at up to `speed` a side.
    fn add_beam_flame(&self, play: &mut PlayState, pos: Vec3, speed: f32) {
        let vel = centered(play, speed);
        let scale = play.rand.zero_float(10.0) + 25.0;
        add_flame(play, pos, vel, Vec3::ZERO, scale, self.kind());
    }

    /// `BossTw_ShootBeam`: 70 frames' charge, the beam, and where it goes.
    pub(crate) fn shoot_beam(&mut self, play: &mut PlayState) {
        approach_f(&mut self.actor.world_pos.y, 400.0, 0.05, self.actor.speed_xz);
        approach_f(&mut self.actor.speed_xz, 5.0, 1.0, 0.25);
        self.skel.update();
        self.beam_roll += -0.3;
        if self.timers[1] != 0 {
            self.charge_beam(play);
        } else {
            self.throw_beam(play);
        }

        self.beam_reflection_origin = beam_mtx(self.beam_origin, self.beam_pitch, self.beam_yaw).mult_vec3f(Vec3::new(0.0, 0.0, self.beam_dist + -5.0));
        if self.cs_state1 == 0 && self.beam_shoot_state == 0 && self.timers[0] != 0 {
            self.ground_blast_pos.y = get_floor_y(self.beam_reflection_origin);
            if self.ground_blast_pos.y >= 0.0 {
                self.cs_state1 = 1;
                self.ground_blast_pos.x = self.beam_reflection_origin.x;
                self.ground_blast_pos.z = self.beam_reflection_origin.z;
                self.spawn_ground_blast(play, self.kind());
                self.timers[0] = 20;
            }
        }
        if self.beam_shoot_state == 1 {
            self.turn_beam(play);
        }
    }

    /// `BossTw_ShootBeam`, `timers[1]` running: the sigil she charges from, the flame on her broom.
    fn charge_beam(&mut self, play: &mut PlayState) {
        let l = link(play);
        approach_s(&mut self.actor.shape_rot.y, self.actor.yaw_towards_player, 5, f2s(self.rotate_speed));
        let target = if l.shielding && l.faces(self.actor.shape_rot.y, 0x2000) { l.r_hand } else { l.pos + Vec3::new(0.0, 30.0, 0.0) };
        approach_vec(&mut self.target_pos, target, 1.0, 400.0);
        self.timers[0] = 70;
        self.ground_blast_pos = Vec3::ZERO;
        self.portal_rotation += self.update_rate2 * 0.0025;
        approach_f(&mut self.spawn_portal_alpha, 255.0, 1.0, 10.0);
        approach_f(&mut self.update_rate2, 50.0, 1.0, 2.0);
        if self.timers[1] < 50 {
            if self.timers[1] < 10 {
                if self.timers[1] == 9 {
                    play.env_ctx.light_blend = 0.5;
                    play.env_ctx.light_setting = (3 - self.kind()) as usize;
                    audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_MASIC_SET);
                }
                if self.timers[1] == 5 {
                    self.scepter_alpha = 255.0;
                }
                if self.timers[1] > 4 {
                    for _ in 0..2 {
                        for pos in self.scepter_flame_pos {
                            self.add_beam_flame(play, pos, 10.0);
                        }
                    }
                }
            }
            if self.timers[1] < 20 {
                approach_f(&mut self.flame_alpha, 0.0, 1.0, 20.0);
                approach_f(&mut self.spawn_portal_alpha, 0.0, 1.0, 30.0);
            } else {
                approach_f(&mut self.flame_alpha, 255.0, 1.0, 10.0);
                let id = if self.kind() == TW_KOUME { NA_SE_EN_TWINROBA_MS_FIRE } else { NA_SE_EN_TWINROBA_MS_FREEZE };
                audio_play_actor_sfx2(play, id - SFX_FLAG);
            }
            self.flame_rotation += self.update_rate1 * 0.0025;
            approach_f(&mut self.spawn_portal_scale, 0.0, 0.1, self.update_rate1);
            approach_f(&mut self.update_rate1, 50.0, 1.0, 2.0);
        }
        if self.anim_done() {
            self.morph_to_loop("gTwinrovaKotakeKoumeChargeUpAttackLoopAnim", 0.0);
            self.workf[ANIM_SW_TGT] = 10000.0;
        }
        if self.timers[1] == 1 {
            self.play_once_to_end("gTwinrovaKotakeKoumeAttackStartAnim", 0.0);
            // unk_4DC, never read, is cleared here too.
            self.spawn_portal_alpha = 0.0;
            self.flame_alpha = 0.0;
            st(play).beam_divert_timer = 0;
        }
    }

    /// `BossTw_ShootBeam`, charged.
    fn throw_beam(&mut self, play: &mut PlayState) {
        if self.anim_done() {
            self.morph_to_loop("gTwinrovaKotakeKoumeAttackLoopAnim", 0.0);
            self.workf[ANIM_SW_TGT] = 10000.0;
        }
        if self.skel.on_frame(self.workf[ANIM_SW_TGT] - 5.0) {
            self.beam_shoot_state = 0;
            st(play).env_type = (self.kind() + 1) as i8;
        }
        if self.skel.on_frame(self.workf[ANIM_SW_TGT] - 13.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_THROW_MASIC);
            audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_SHOOT_VOICE);
        }
        let d = self.target_pos - self.beam_origin;
        self.beam_yaw = f_atan2f(d.x, d.z);
        self.beam_pitch = -f_atan2f(d.y, (d.x * d.x + d.z * d.z).sqrt());
        let koume = self.kind() == TW_KOUME;
        let (shoot, refl) = if koume { (NA_SE_EN_TWINROBA_SHOOT_FIRE, NA_SE_EN_TWINROBA_REFL_FIRE) } else { (NA_SE_EN_TWINROBA_SHOOT_FREEZE, NA_SE_EN_TWINROBA_REFL_FREEZE) };
        match self.beam_shoot_state {
            0 => {
                if self.timers[0] != 0 {
                    match self.check_beam_reflection(play) {
                        BeamShield::Reflected => self.setup_turn_beam(play),
                        BeamShield::None => {
                            self.beam_hit_player_check(play);
                            if self.cs_state1 == 0 {
                                approach_f(&mut self.beam_dist, 2.0 * d.length(), 1.0, 40.0);
                            }
                        }
                        BeamShield::Diverted => {}
                    }
                }
                self.project_sfx(play, 0, self.beam_reflection_origin);
                self.sfx_at_vec(play, 0, shoot - SFX_FLAG);
            }
            1 => {
                if play.input.cur.button & BTN_R != 0 {
                    let hand = link(play).r_hand;
                    self.beam_dist = d.length();
                    approach_f(&mut self.beam_reflection_dist, 2000.0, 1.0, 40.0);
                    approach_vec(&mut self.target_pos, hand, 1.0, 400.0);
                    if self.work[CS_TIMER_1] % 4 == 0 {
                        add_ring(play, hand, 0.5, 3.0, 0xFF, self.kind(), 1, BOSS_TW_EFFECT_COUNT);
                    }
                } else {
                    self.beam_shoot_state = 0;
                    self.beam_reflection_dist = 0.0;
                }
                self.project_sfx(play, 1, self.beam_reflection_end);
                self.sfx_at_vec(play, 1, shoot - SFX_FLAG);
                self.sfx_at_vec(play, 1, refl - SFX_FLAG);
            }
            _ => {}
        }
        if self.timers[0] == 0 {
            let s = st(play);
            if s.env_type == 1 || s.env_type == 2 {
                s.env_type = 0;
            }
            approach_f(&mut self.beam_scale, 0.0, 1.0, 0.0005);
            if self.beam_scale == 0.0 {
                self.setup_finish_beam_shoot();
                self.beam_reflection_dist = 0.0;
                self.beam_dist = 0.0;
            }
        }
    }

    /// `BossTw_ShootBeam`, the beam just come on the mirror shield.
    fn setup_turn_beam(&mut self, play: &mut PlayState) {
        let l = link(play);
        for _ in 0..150 {
            let vel = centered(play, 15.0);
            let scale = (play.rand.zero_float(2.0) as i16 + 5) as f32;
            add_dot(play, l.r_hand, vel, Vec3::ZERO, scale, self.kind(), 150);
        }
        self.beam_shoot_state = 1;
        if let Some(h) = play.player {
            play.audio.play_sfx_at_pos(SfxPos::Actor(h), NA_SE_IT_SHIELD_REFLECT_MG);
        }
        self.magic_dir = l.shield_dir();
        self.ground_blast_pos = Vec3::ZERO;
        play.env_ctx.light_blend = 1.0;
        play.rumble.request(0.0, 100, 5, 4);
    }

    /// `BossTw_ShootBeam`, `beamShootState` 1: the turned beam, on the floor, on a wall, on a sister.
    fn turn_beam(&mut self, play: &mut PlayState) {
        if self.cs_state1 == 0 {
            let dir = link(play).shield_dir();
            for (d, t) in self.magic_dir.iter_mut().zip(dir) {
                approach_s(d, t, 5, 0x2000);
            }
            self.beam_reflection_pitch = binang_to_rad_alt(self.magic_dir[0]);
            self.beam_reflection_yaw = binang_to_rad_alt(self.magic_dir[1]);
        }
        let m = beam_mtx(self.beam_reflection_origin, self.beam_reflection_pitch, self.beam_reflection_yaw);
        self.beam_reflection_end = m.mult_vec3f(Vec3::new(0.0, 0.0, self.beam_reflection_dist + -170.0));
        if self.cs_state1 == 0 {
            let mut z = 0.0;
            for _ in 0..200 {
                let at = m.mult_vec3f(Vec3::new(0.0, 0.0, z));
                self.ground_blast_pos.y = get_floor_y(at);
                if self.ground_blast_pos.y >= 0.0 {
                    if self.ground_blast_pos.y != 35.0 && 0.0 < self.beam_reflection_pitch && self.timers[0] != 0 {
                        self.cs_state1 = 1;
                        self.ground_blast_pos.x = at.x;
                        self.ground_blast_pos.z = at.z;
                        self.spawn_ground_blast(play, self.kind());
                        self.timers[0] = 20;
                    } else {
                        for _ in 0..5 {
                            self.add_beam_flame(play, self.beam_reflection_end, 20.0);
                        }
                        self.beam_reflection_dist = z;
                        approach_f(&mut play.env_ctx.light_blend, 0.8, 1.0, 0.2);
                    }
                    break;
                }
                z += 20.0;
                if self.beam_reflection_dist < z {
                    break;
                }
            }
        }
        if self.beam_refl_hit_check(self.actor.world_pos) && self.work[CS_TIMER_1] % 4 == 0 {
            add_ring(play, self.beam_reflection_end, 0.5, 3.0, 255, self.kind(), 1, BOSS_TW_EFFECT_COUNT);
        }
        let Some((h, (pos, action))) = self.actor.parent.zip(self.other(play, |o| (o.actor.world_pos, o.action))) else { return };
        if self.beam_refl_hit_check(pos) && action != Action::HitByBeam {
            for _ in 0..50 {
                let at = pos + centered(play, 50.0);
                self.add_beam_flame(play, at, 20.0);
            }
            self.other(play, |o| {
                o.setup_hit_by_beam();
                o.actor.col_chk_info.health += 1;
            });
            oot_game::actor_ctx::audio_play_actor_sfx_at(play, h, NA_SE_EN_TWINROBA_DAMAGE_VOICE);
            play.env_ctx.light_blend = 1.0;
        }
    }

    /// `BossTw_SetupFinishBeamShoot`.
    fn setup_finish_beam_shoot(&mut self) {
        self.action = Action::FinishBeamShoot;
        self.play_once_to_end("gTwinrovaKotakeKoumeAttackEndAnim", 0.0);
    }

    /// `BossTw_FinishBeamShoot`: a laugh if Link's been hit.
    pub(crate) fn finish_beam_shoot(&mut self, play: &mut PlayState) {
        self.skel.update();
        approach_f(&mut self.scepter_alpha, 0.0, 1.0, 10.0);
        if self.anim_done() {
            if with_tw(play, Who::Twinrova, |t| t.timers[2] != 0) == Some(true) {
                self.setup_laugh();
            } else {
                self.setup_fly_to(play);
            }
            self.scepter_alpha = 0.0;
        }
    }

    /// `BossTw_SetupHitByBeam`.
    pub(crate) fn setup_hit_by_beam(&mut self) {
        self.action = Action::HitByBeam;
        self.morph_to_play_once("gTwinrovaKotakeKoumeDamageStartAnim", 0.0);
        self.timers[0] = 53;
        self.actor.speed_xz = 0.0;
        if self.kind() == TW_KOTAKE {
            self.work[FOG_TIMER] = 20;
        }
    }

    /// `BossTw_HitByBeam`: Kotake burns, Koume's frozen white.
    pub(crate) fn hit_by_beam(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.work[CS_TIMER_1] % 4 == 0 {
            let pos = self.actor.world_pos + centered(play, 80.0);
            let scale = play.rand.zero_float(10.0) + 15.0;
            add_dmg_cloud(play, self.kind() + TWEFF_2, pos, Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), scale, 0, 0, 150);
        }
        if self.kind() == TW_KOUME {
            self.approach_fog([255.0, 255.0, 255.0, 900.0, 1099.0], 30.0);
        }
        let bob = sin_s((self.work[CS_TIMER_1] as i32 * 1500) as i16) * 20.0 + 350.0 + 50.0;
        approach_f(&mut self.actor.world_pos.y, bob, 0.1, self.actor.speed_xz);
        approach_f(&mut self.actor.speed_xz, 5.0, 1.0, 1.0);
        self.actor.world_pos.y -= 50.0;
        self.actor.update_bg_check_info(&play.col, 50.0, 50.0, 100.0, UPDBGCHECKINFO_FLAG_2);
        self.actor.world_pos.y += 50.0;
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            self.actor.speed_xz = 0.0;
        }
        if self.timers[0] == 1 {
            self.play_once_to_end("gTwinrovaKotakeKoumeDamageEndAnim", 0.0);
        }
        if self.timers[0] == 0 && self.anim_done() {
            self.setup_fly_to(play);
        }
    }

    /// `BossTw_SetupLaugh`.
    fn setup_laugh(&mut self) {
        self.action = Action::Laugh;
        self.play_once_to_end("gTwinrovaKotakeKoumeLaughAnim", 0.0);
        self.actor.speed_xz = 0.0;
    }

    /// `BossTw_Laugh`.
    pub(crate) fn laugh(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.skel.on_frame(10.0) {
            audio_play_actor_sfx2(play, if self.kind() == TW_KOUME { NA_SE_EN_TWINROBA_LAUGH } else { NA_SE_EN_TWINROBA_LAUGH2 });
        }
        if self.anim_done() {
            self.setup_fly_to(play);
        }
    }

    /// `BossTw_SetupSpin`.
    pub(crate) fn setup_spin(&mut self) {
        self.action = Action::Spin;
        self.play_once_to_end("gTwinrovaKotakeKoumeSpinAnim", -3.0);
        self.actor.speed_xz = 0.0;
        self.skel.update();
        self.timers[0] = 20;
    }

    /// `BossTw_Spin`: shots clang off her.
    pub(crate) fn spin(&mut self, play: &mut PlayState) {
        if self.timers[0] != 0 {
            self.collider.base.col_type = COL_MATERIAL_METAL;
            self.actor.shape_rot.y = self.actor.shape_rot.y.wrapping_sub(0x3000);
            if self.timers[0] % 4 == 0 {
                audio_play_actor_sfx2(play, NA_SE_EN_TWINROBA_ROLL);
            }
        } else {
            self.skel.update();
            approach_s(&mut self.actor.shape_rot.y, self.actor.world_rot.y, 3, 0x2000);
            if self.anim_done() {
                self.setup_fly_to(play);
            }
        }
    }

    /// `BossTw_SetupMergeCS`.
    pub(crate) fn setup_merge_cs(&mut self) {
        self.action = Action::MergeCS;
        self.rotate_speed = 0.0;
        self.actor.speed_xz = 0.0;
        self.morph_to_loop(FLY, -10.0);
    }

    /// `BossTw_MergeCS`: Twinrova moves them (`TwinrovaMergeCS`).
    pub(crate) fn merge_cs(&mut self) {
        approach_f(&mut self.scepter_alpha, 0.0, 1.0, 10.0);
        self.skel.update();
    }

    /// `BossTw_SetupWait`.
    pub(crate) fn setup_wait(&mut self) {
        self.action = Action::Wait;
        self.visible = false;
        self.actor.world_pos.y = -2000.0;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
    }

    /// `BossTw_Wait`: Twinrova, for four hits between her sisters.
    pub(crate) fn wait(&mut self, play: &mut PlayState) {
        if self.kind() != TW_TWINROVA {
            return;
        }
        let hits = |play: &mut PlayState, who| with_tw(play, who, |s| (s.action == Action::FlyTo).then_some(s.actor.col_chk_info.health as i32)).flatten();
        if let (Some(koume), Some(kotake)) = (hits(play, Who::Koume), hits(play, Who::Kotake))
            && koume + kotake >= 4
        {
            self.twinrova_setup_merge_cs(play);
            with_tw(play, Who::Kotake, |s| s.setup_merge_cs());
            with_tw(play, Who::Koume, |s| s.setup_merge_cs());
        }
    }

    /// `BossTw_Update`.
    pub(crate) fn update_sister(&mut self, play: &mut PlayState) {
        self.collider.base.col_type = COL_MATERIAL_HIT3;
        let fog = self.scene_fog(play);
        self.approach_fog(fog, 10.0);
        self.work[CS_TIMER_1] = self.work[CS_TIMER_1].wrapping_add(1);
        self.work[CS_TIMER_2] = self.work[CS_TIMER_2].wrapping_add(1);
        self.step_tail(50);
        self.count_and_act(play);
        if self.action == Action::Wait {
            return;
        }
        self.collider.dim.radius = if self.action == Action::Spin { 90 } else { 45 };
        self.collider.dim.height = 120;
        self.collider.dim.y_shift = -30;
        if self.work[INVINC_TIMER] == 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            self.collider.update(&self.actor);
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        if self.kind() == TW_KOTAKE {
            self.workf[OUTR_CRWN_TX_X2] += 1.0;
            self.workf[OUTR_CRWN_TX_Y2] -= 7.0;
            self.workf[INNR_CRWN_TX_Y1] += 1.0;
        } else {
            self.workf[OUTR_CRWN_TX_Y2] += -15.0;
            self.workf[INNR_CRWN_TX_Y2] += -10.0;
        }
        if self.work[CS_TIMER_2] % 32 == 0 && play.rand.zero_one() < 0.3 {
            self.work[BLINK_IDX] = 4;
        }
        self.blink();
        if self.action == Action::MergeCS || !self.unk_5f8 {
            return;
        }
        if self.scepter_alpha > 0.0 {
            self.add_rising_dot(play, self.scepter_flame_pos[0], self.kind(), 37);
        }
        self.add_rising_dot(play, self.crown_pos, self.kind(), 37);
    }

    /// A spark up off `from`: the updates' at the crown and the scepters.
    pub(crate) fn add_rising_dot(&self, play: &mut PlayState, from: Vec3, args: i16, limit: usize) {
        let pos = from + centered(play, 70.0);
        let ax = play.rand.centered_float(0.5);
        let az = play.rand.centered_float(0.5);
        let scale = (play.rand.zero_float(2.0) as i16 + 8) as f32;
        add_dot(play, pos, Vec3::ZERO, Vec3::new(ax, 0.4, az), scale, args, limit);
    }
}
