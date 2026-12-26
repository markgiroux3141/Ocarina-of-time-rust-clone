//! `Boss_Tw`'s draws (`BossTw_Draw`, `BossTw_TwinrovaDraw`, `BossTw_BlastDraw`,
//! `BossTw_DrawDeathBall`): the witches, their beams and sigils, the ground's fire and ice (each its
//! sister's), the shield's charge, the balls, heaven's light; and what those draws do to the game
//! (`update_drawn`). The overlay's notes are in `boss_tw`.
//!
//! A body is one mesh for each of its looks (`sister_bake`, `twinrova_bake`): the head and the broom
//! change with what burns, and the eyes are the mesh's textures.

use std::f32::consts::PI;

use eng_anim::anim::JointTable;
use eng_gfx::{DrawCmd, DrawParams, FogOverride, MeshKey, SegmentValues};
use eng_math::{approach_f, f2s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::draw::replace_rotation;
use oot_game::gbi::{Dl, G_CULL_BACK, G_FOG, G_RM_AA_ZB_XLU_SURF2, G_RM_FOG_SHADE_A, G_RM_PASS, G_RM_ZB_OVL_SURF2, gfx_set_fog, setup_dl};
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, SEGMENT_CALL, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::{gfx_tex_scroll, gfx_two_tex_scroll};
use oot_game::sys_matrix::MtxF;

use crate::boss_fd::{limb_matrices, rad_to_angle};
use crate::boss_tw::*;
use crate::boss_tw_effects::{BossTwEffect, draw_effects, effect_words};
use crate::en_fhg::hit_fog;

/// `TwinrovaKotakeKoumeLimb`.
const LIMB_BROOM: usize = 14;
const LIMB_HEAD: usize = 21;
/// `TwinrovaLimb`: the head's the sisters' too.
const LIMB_LEFT_HAIR_BUN: usize = 19;
const LIMB_RIGHT_HAIR_BUN: usize = 20;
const LIMB_LEFT_BROOM: usize = 34;
const LIMB_RIGHT_BROOM: usize = 40;

/// `sEyeTextures`, `sTwinrovaEyeTextures`.
const SISTER_EYES: [&str; 3] = ["gTwinrovaKotakeKoumeEyeOpenTex", "gTwinrovaKotakeKoumeEyeHalfTex", "gTwinrovaKotakeKoumeEyeClosedTex"];
const TWINROVA_EYES: [&str; 3] = ["gTwinrovaEyeOpenTex", "gTwinrovaEyeHalfTex", "gTwinrovaEyeClosedTex"];

/// The merged Twinrova's hair's and brooms' jets: `TWINROVA_LIMB_*` and the segment its scroll's on.
const JETS: [(usize, &str, u8); 8] = [
    (15, "gTwinrovaHairIceTrailDL", 9),
    (16, "gTwinrovaHairIceJetDL", 8),
    (17, "gTwinrovaHairFireJetDL", 0xA),
    (18, "gTwinrovaHairFireTrailDL", 0xB),
    (31, "gTwinrovaBroomIceTrailDL", 9),
    (32, "gTwinrovaBroomIceJetDL", 8),
    (41, "gTwinrovaBroomFireJetDL", 0xA),
    (42, "gTwinrovaBroomFireTrailDL", 0xB),
];

/// The fire's and the ice's prim colours.
pub(crate) const FIRE_PRIM: [u8; 3] = [200, 20, 0];
pub(crate) const ICE_PRIM: [u8; 3] = [195, 225, 235];

/// The colours the draw sets, on segments no list of the object calls; and a setup list.
const SEG_SETUP: u8 = 0x07;
const SEG_PRIM: u8 = 0x0E;
const SEG_ENV: u8 = 0x0F;

pub(crate) const BAKE_DOT: &str = "Boss_Tw/dot";
pub(crate) const BAKE_ICE: &str = "Boss_Tw/ice";
pub(crate) const BAKE_FIRE: &str = "Boss_Tw/fire";
pub(crate) const BAKE_ICE_CRYSTAL: &str = "Boss_Tw/ice_crystal";
pub(crate) const BAKE_HALO_RING: &str = "Boss_Tw/halo_ring";
const BAKE_HALO_GROUND: &str = "Boss_Tw/halo_ground";
const BAKE_ICE_POOL: &str = "Boss_Tw/ice_pool";
const BAKE_ICE_SHINE: &str = "Boss_Tw/ice_shine";
const BAKE_FIRE_POOL: &str = "Boss_Tw/fire_pool";
const BAKE_SMOKE: &str = "Boss_Tw/smoke";
const BAKE_BIG_FLAME: &str = "Boss_Tw/big_flame";
const BAKE_BEAM: &str = "Boss_Tw/beam";
const BAKE_SIGIL: [&str; 2] = ["Boss_Tw/sigil_kotake", "Boss_Tw/sigil_koume"];
const BAKE_HAIR: [&str; 2] = ["Boss_Tw/hair_kotake", "Boss_Tw/hair_koume"];
const BAKE_BROOM_HEAD: [&str; 2] = ["Boss_Tw/broom_head_kotake", "Boss_Tw/broom_head_koume"];
const BAKE_HALO: &str = "Boss_Tw/halo";
const BAKE_SHADOW: &str = "Boss_Tw/shadow";
const BAKE_PORTAL_SHADOW: &str = "Boss_Tw/portal_shadow";
const BAKE_LIGHT_CIRCLE: &str = "Boss_Tw/light_circle";
const BAKE_LIGHT_RAYS: &str = "Boss_Tw/light_rays";
const BAKE_LIGHT_PILLAR: &str = "Boss_Tw/light_pillar";
/// The mirror shield's charge, ice's and fire's.
const BAKE_CHARGE_SIDES: [&str; 2] = ["Boss_Tw/charge_sides_ice", "Boss_Tw/charge_sides_fire"];
const BAKE_CHARGE_CENTER: [&str; 2] = ["Boss_Tw/charge_center_ice", "Boss_Tw/charge_center_fire"];
const BAKE_SHIELD_FLASH: &str = "Boss_Tw/shield_flash";

/// A sister's looks (`BossTw_OverrideLimbDraw`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    /// Her head flaming, a plain broom.
    Flying,
    /// The broom flaming too.
    Shooting,
    /// A plain head (the intro's, before she's changed), a plain broom.
    Plain,
    /// The death's: a plain head and no broom.
    Dead,
}

const LOOKS: [Look; 4] = [Look::Flying, Look::Shooting, Look::Plain, Look::Dead];

fn sister_bake(koume: bool, look: Look, eye: usize) -> String {
    let look = match look {
        Look::Flying => "flying",
        Look::Shooting => "shooting",
        Look::Plain => "plain",
        Look::Dead => "dead",
    };
    format!("Boss_Tw/{}_{look}_{eye}", if koume { "koume" } else { "kotake" })
}

fn twinrova_bake(stunned: bool, eye: usize, left: usize) -> String {
    format!("Boss_Tw/twinrova{}_{eye}{left}", if stunned { "_stunned" } else { "" })
}

/// The eyes a merged Twinrova can have: the same, or the left one's wink.
const TWINROVA_EYE_PAIRS: [(usize, usize); 5] = [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2)];

fn jet_bake(limb: usize) -> String {
    format!("Boss_Tw/jet_{limb}")
}

/// `gDPSetPrimColor`, `gDPSetEnvColor`.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Tint {
    pub prim: [u8; 4],
    pub env: Option<[u8; 4]>,
}

impl Tint {
    pub fn prim(prim: [u8; 4]) -> Tint {
        Tint { prim, env: None }
    }

    fn of(prim: [u8; 4], env: [u8; 4]) -> Tint {
        Tint { prim, env: Some(env) }
    }
}

/// A draw of `bake` with its colours and its segments' scrolls.
pub(crate) fn cmd(bake: &str, transform: Mat4, tint: Tint, segs: &[(u8, Vec<(u32, u32)>)]) -> DrawCmd {
    let mut sv = SegmentValues::default();
    sv.prim[SEG_PRIM as usize] = Some(tint.prim);
    sv.env[SEG_ENV as usize] = tint.env;
    for (seg, cmds) in segs {
        sv.read(*seg, cmds);
    }
    DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } }
}

/// `(s16)f` as a colour's alpha.
fn alpha(f: f32) -> u8 {
    f2s(f) as u8
}

/// What the draws read of the rest of the game, as `update_drawn` finds it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Drawn {
    player_pos: Vec3,
    effects: Vec<BossTwEffect>,
    shield: ShieldDrawn,
    /// `sKoumePtr->work[CS_TIMER_1]`.
    koume_timer: i16,
}

/// `BossTw_ShieldChargeDraw`'s.
#[derive(Debug, Clone, Copy, Default)]
struct ShieldDrawn {
    mf: Mat4,
    fire: bool,
    /// `temp_t0`: how fast it beats, 0 nothing charged.
    speed: i16,
    charge_alpha: f32,
    sides_alpha: f32,
    flash_alpha: f32,
    flash_scroll: i16,
}

/// The render states' flags.
mod flag {
    /// `this->visible`.
    pub const VISIBLE: u32 = 1;
    /// `work[FOG_TIMER] & 2`: red.
    pub const HIT: u32 = 2;
    /// `unk_5F8`.
    pub const FLAMING: u32 = 4;
    /// `actionFunc == BossTw_DeathCS`.
    pub const DEATH: u32 = 8;
    /// The shield's charge is fire's.
    pub const FIRE: u32 = 0x10;
}

/// A sister's `values`.
mod sv {
    pub const FOG: usize = 0;
    pub const SCEPTER_ALPHA: usize = 5;
    pub const PORTAL_ALPHA: usize = 6;
    pub const PORTAL_SCALE: usize = 7;
    pub const PORTAL_ROT: usize = 8;
    pub const FLAME_ALPHA: usize = 9;
    pub const FLAME_ROT: usize = 10;
    pub const BEAM_ORIGIN: usize = 11;
    pub const REFL_ORIGIN: usize = 14;
    pub const BEAM_SCALE: usize = 17;
    pub const BEAM_DIST: usize = 18;
    pub const REFL_DIST: usize = 19;
    pub const BEAM_ROLL: usize = 20;
    pub const GROUND_POS: usize = 21;
    /// `workf[]`, all.
    pub const WORKF: usize = 24;
    pub const LEN: usize = WORKF + crate::boss_tw::FWORK_MAX;
}

/// The merged Twinrova's.
mod tv {
    pub const FOG: usize = 0;
    pub const JETS: usize = 5;
    pub const MOUTH: usize = 6;
    pub const PORTAL_ALPHA: usize = 7;
    pub const PORTAL_SCALE: usize = 8;
    pub const HEAVEN_ALPHA: usize = 9;
    pub const HEAVEN_SCALE: usize = 10;
    pub const PLAYER: usize = 11;
    pub const CHARGE_ALPHA: usize = 14;
    pub const SIDES_ALPHA: usize = 15;
    pub const FLASH_ALPHA: usize = 16;
    pub const SHIELD: usize = 17;
    pub const LEN: usize = SHIELD + 16;
    /// The `switches` before the particles'.
    pub const HEADER: usize = 7;
}

/// The tail a blast is drawn with: this frame's place and the nine before.
const TAIL: usize = 10;

fn vec3(v: &[f32], i: usize) -> Vec3 {
    Vec3::new(v[i], v[i + 1], v[i + 2])
}

fn fog(v: &[f32]) -> FogOverride {
    gfx_set_fog(v[0] as u32 as u8, v[1] as u32 as u8, v[2] as u32 as u8, 0, v[3] as i32, v[4] as i32)
}

/// A counter out of a render state's word.
fn counter(w: u32) -> i32 {
    w as i32
}

impl BossTw {
    /// The body's joints, as the skeleton draws them.
    fn joints(&self) -> JointTable {
        JointTable { rot: self.skel.joint_table.clone(), face: 0 }
    }

    /// What the draws do to the game: `PostLimbDraw`'s places, `beamOrigin`, the ice that freezes Link,
    /// the shield's charge; and what they read of it.
    pub(crate) fn update_drawn(&mut self, play: &mut PlayState) {
        let Some(who) = self.who() else { return };
        if self.visible
            && let Some(skeleton) = self.skeleton.clone()
        {
            let model = actor_draw_matrix(&RenderState::of(&self.actor));
            let limbs = limb_matrices(&skeleton, &self.skel.joint_table, MtxF::from_mat4(model));
            let at = |limb: usize, v: Vec3| limbs.get(limb - 1).map_or(Vec3::ZERO, |m| m.mult_vec3f(v));
            self.actor.focus_pos = at(LIMB_HEAD, Vec3::ZERO);
            self.crown_pos = at(LIMB_HEAD, Vec3::new(0.0, 2000.0, -2000.0));
            if who == Who::Twinrova {
                self.left_scepter_pos = at(LIMB_LEFT_BROOM, Vec3::new(13000.0, 0.0, 0.0));
                self.right_scepter_pos = at(LIMB_RIGHT_BROOM, Vec3::new(13000.0, 0.0, 0.0));
            } else {
                self.scepter_flame_pos = [-10000.0, -8000.0, -9000.0, -11000.0, -12000.0].map(|z| at(LIMB_BROOM, Vec3::new(0.0, 0.0, z)));
            }
            // The death draws her halo, not her beam.
            if self.action != Action::DeathCS {
                self.beam_origin = model.transform_point3(Vec3::new(0.0, 200.0, 2000.0));
            }
        }
        match who {
            Who::Kotake => self.freeze_on_ice(play),
            Who::Koume => {}
            Who::Twinrova => {
                self.update_shield_drawn(play);
                self.drawn.player_pos = link(play).pos;
                self.drawn.effects.clone_from(&st(play).effects);
                self.drawn.koume_timer = with_tw(play, Who::Koume, |k| k.work[CS_TIMER_1]).unwrap_or(0);
            }
        }
    }

    /// `BossTw_Draw`'s, Kotake's: Link on her ice, once it's thick.
    fn freeze_on_ice(&mut self, play: &mut PlayState) {
        if self.workf[UNK_F9] <= 0.0 || self.workf[UNK_F11] <= 200.0 {
            return;
        }
        let l = link(play);
        let d = self.ground_blast_pos2 - l.pos;
        if d.y.abs() < 10.0 && l.grounded && (d.x * d.x + d.z * d.z).sqrt() < self.workf[UNK_F12] * 4600.0 && st(play).freeze_state == 0 {
            st(play).freeze_state = 1;
            with_tw(play, Who::Twinrova, |t| t.timers[2] = 100);
        }
    }

    /// `BossTw_ShieldChargeDraw`'s counters and sounds.
    fn update_shield_drawn(&mut self, play: &mut PlayState) {
        let s = st(play);
        let mut speed = (s.shield_fire_charge | s.shield_ice_charge) as i16;
        let sfx = match speed {
            1 => Some(NA_SE_IT_SHIELD_CHARGE_LV1),
            2 => Some(NA_SE_IT_SHIELD_CHARGE_LV2),
            3 => Some(NA_SE_IT_SHIELD_CHARGE_LV3),
            _ => None,
        };
        match speed {
            0 => s.shield_charge_alpha = 0.0,
            1..=3 => {
                approach_f(&mut s.shield_charge_alpha, 255.0, 1.0, 20.0);
                if speed == 3 {
                    speed *= 3;
                }
            }
            _ => {
                approach_f(&mut s.shield_charge_alpha, 0.0, 1.0, 10.0);
                if s.shield_charge_alpha == 0.0 {
                    s.shield_ice_charge = 0;
                    s.shield_fire_charge = 0;
                }
                speed = 1;
            }
        }
        let out = s.shield_flash_scroll > 0;
        if s.shield_flash_timer != 0 {
            s.shield_flash_timer -= 1;
            approach_f(&mut s.shield_flash_alpha, 255.0, 1.0, if out { 100.0 } else { 60.0 });
        } else {
            approach_f(&mut s.shield_flash_alpha, 0.0, 1.0, if out { 40.0 } else { 20.0 });
        }
        let charge = s.shield_charge_alpha;
        let mut shield = ShieldDrawn { fire: s.shield_fire_charge != 0, speed, charge_alpha: charge, flash_alpha: s.shield_flash_alpha, flash_scroll: s.shield_flash_scroll, ..Default::default() };
        if let Some(id) = sfx {
            play.audio.play_sfx_centered(id - SFX_FLAG);
        }
        shield.sides_alpha = sin_s((self.work[CS_TIMER_1] as i32 * 2730 * speed as i32) as i16) * charge * 0.5 + charge * 0.5;
        let l = link(play);
        if l.mirror_shield {
            shield.mf = l.shield_mf.to_mat4();
        } else {
            shield.speed = 0;
            shield.flash_alpha = 0.0;
        }
        self.drawn.shield = shield;
    }

    /// `render_state`.
    pub(crate) fn state_to_draw(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        let mut flags = 0;
        for (on, bit) in [(self.visible, flag::VISIBLE), (self.work[FOG_TIMER] & 2 != 0, flag::HIT), (self.unk_5f8, flag::FLAMING), (self.action == Action::DeathCS, flag::DEATH), (self.drawn.shield.fire, flag::FIRE)] {
            if on {
                flags |= bit;
            }
        }
        let word = |t: i16| t as i32 as u32;
        match self.who() {
            Some(Who::Twinrova) => {
                r.joints = Some(self.joints());
                let shield = &self.drawn.shield;
                r.values.reserve(tv::LEN);
                r.values.extend(self.fog);
                r.values.extend([self.workf[UNK_F12], self.work[UNK_S8] as f32, self.spawn_portal_alpha, self.spawn_portal_scale, self.workf[UNK_F18], self.workf[UNK_F19]]);
                r.values.extend(self.drawn.player_pos.to_array());
                r.values.extend([shield.charge_alpha, shield.sides_alpha, shield.flash_alpha]);
                r.values.extend(shield.mf.to_cols_array());
                r.switches = vec![
                    flags,
                    self.eye_tex_idx as u32,
                    self.left_eye_tex_idx as u32,
                    word(self.work[CS_TIMER_1]),
                    word(self.drawn.koume_timer),
                    word(shield.speed),
                    word(shield.flash_scroll),
                ];
                r.switches.extend(effect_words(&self.drawn.effects));
            }
            Some(_) => {
                r.joints = Some(self.joints());
                r.values.reserve(sv::LEN);
                r.values.extend(self.fog);
                r.values.extend([self.scepter_alpha, self.spawn_portal_alpha, self.spawn_portal_scale, self.portal_rotation, self.flame_alpha, self.flame_rotation]);
                r.values.extend(self.beam_origin.to_array());
                r.values.extend(self.beam_reflection_origin.to_array());
                r.values.extend([self.beam_scale, self.beam_dist, self.beam_reflection_dist, self.beam_roll]);
                r.values.extend(self.ground_blast_pos2.to_array());
                r.values.extend(self.workf);
                r.angles = [self.beam_yaw, self.beam_pitch, self.beam_reflection_yaw, self.beam_reflection_pitch].map(rad_to_angle).to_vec();
                r.switches = vec![flags, self.eye_tex_idx as u32, word(self.work[CS_TIMER_1]), word(self.work[CS_TIMER_2])];
                r.switches.extend(self.workf[..8].iter().map(|&f| word(f2s(f))));
            }
            None => {
                r.values.push(self.workf[TAIL_ALPHA]);
                for i in 0..TAIL {
                    let k = (self.work[TAIL_IDX] as usize + 30 - i) % 30;
                    r.values.extend(self.blast_tail_pos[k].to_array());
                }
                r.switches = vec![word(self.work[CS_TIMER_1])];
            }
        }
        r
    }

    /// `draw`.
    pub(crate) fn draw_state(&self, rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
        match self.who() {
            Some(Who::Twinrova) if rs.values.len() == tv::LEN && rs.switches.len() >= tv::HEADER => self.draw_twinrova(rs, view, out),
            Some(who) if rs.values.len() == sv::LEN && rs.angles.len() == 4 && rs.switches.len() == 12 => self.draw_sister(who == Who::Koume, rs, view, out),
            None if rs.values.len() == 1 + 3 * TAIL && rs.switches.len() == 1 => self.draw_blast(rs, view, out),
            _ => {}
        }
    }

    /// The body: `bake` posed by `rs`; its limbs' matrices.
    fn draw_body(&self, bake: &str, rs: &RenderState, sv: SegmentValues, fog: FogOverride, out: &mut DrawOut) -> Vec<Mat4> {
        let (Some(skeleton), Some(joints)) = (&self.skeleton, &rs.joints) else { return Vec::new() };
        let transform = actor_draw_matrix(rs);
        let bones = skeleton.pose(joints);
        let limbs = bones.iter().map(|&b| transform * b).collect();
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform, bones, params: DrawParams { segments: Some(sv), fog: Some(fog), ..Default::default() } });
        limbs
    }

    /// `BossTw_Draw`.
    fn draw_sister(&self, koume: bool, rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
        let (v, sw) = (&rs.values[..], &rs.switches[..]);
        let flags = sw[0];
        let k = koume as usize;
        let visible = flags & flag::VISIBLE != 0;
        if visible {
            let scepter = v[sv::SCEPTER_ALPHA];
            let flaming = flags & flag::FLAMING != 0;
            let look = match (flags & flag::DEATH != 0, flaming, scepter == 0.0) {
                (true, ..) => Look::Dead,
                (_, false, _) => Look::Plain,
                (_, true, true) => Look::Flying,
                (_, true, false) => Look::Shooting,
            };
            let fog = if flags & flag::HIT != 0 { hit_fog() } else { fog(&v[sv::FOG..]) };
            let limbs = self.draw_body(&sister_bake(koume, look, sw[1].min(2) as usize), rs, SegmentValues::default(), fog, out);
            // The crown's scrolls: `workf[OUTR_CRWN_TX_X1]` to `[INNR_CRWN_TX_Y2]`.
            let t = |i: usize, mask: u32| sw[4 + i] & mask;
            let seg8 = gfx_two_tex_scroll(0, t(OUTR_CRWN_TX_X1, 0x7F), t(OUTR_CRWN_TX_Y1, 0x7F), 0x20, 0x20, 1, t(OUTR_CRWN_TX_X2, 0x7F), t(OUTR_CRWN_TX_Y2, 0xFF), 0x20, 0x40);
            let seg9 = if koume {
                gfx_two_tex_scroll(0, t(INNR_CRWN_TX_X1, 0x7F), t(INNR_CRWN_TX_Y1, 0x7F), 0x20, 0x20, 1, t(INNR_CRWN_TX_X2, 0x7F), t(INNR_CRWN_TX_Y2, 0xFF), 0x20, 0x40)
            } else {
                gfx_tex_scroll(t(INNR_CRWN_TX_X1, 0x7F), t(INNR_CRWN_TX_Y1, 0xFF), 0x20, 0x40)
            };
            let segs = [(8, seg8), (9, seg9)];
            if scepter > 0.0
                && let Some(&m) = limbs.get(LIMB_BROOM - 1)
            {
                let a = alpha(scepter);
                // The head's prim, its outside's in the env's place.
                let (inner, outer) = if koume { ([100, 20, 0, a], [255, 70, 0, a]) } else { ([255, 225, 255, a], [195, 225, 235, a]) };
                let mut c = cmd(BAKE_BROOM_HEAD[k], m, Tint::prim(inner), &segs);
                if let Some(s) = &mut c.params.segments {
                    s.prim[SEG_ENV as usize] = Some(outer);
                }
                out.xlu.push(c);
            }
            if flaming && let Some(&m) = limbs.get(LIMB_HEAD - 1) {
                out.xlu.push(cmd(BAKE_HAIR[k], m, Tint::default(), &segs));
            }
        }
        if koume {
            draw_ground_fire(v, counter(sw[2]), view, out);
        } else {
            draw_ground_ice(v, counter(sw[3]), out);
        }
        if visible {
            if flags & flag::DEATH != 0 {
                draw_halo(rs, v[sv::WORKF + UNK_F17], out);
            } else {
                draw_sigil(koume, rs, v, counter(sw[3]), view, out);
                draw_beam(koume, rs, v, counter(sw[2]), out);
            }
        }
    }

    /// `BossTw_TwinrovaDraw`.
    fn draw_twinrova(&self, rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
        let (v, sw) = (&rs.values[..], &rs.switches[..]);
        let (flags, timer) = (sw[0], counter(sw[3]));
        if flags & flag::VISIBLE != 0 {
            let eyes = (sw[1].min(2) as usize, sw[2].min(2) as usize);
            let eyes = if TWINROVA_EYE_PAIRS.contains(&eyes) { eyes } else { (eyes.0, eyes.0) };
            let mut segs = SegmentValues::default();
            segs.env[SEG_ENV as usize] = Some([255, 255, 255, alpha(v[tv::MOUTH])]);
            segs.read(0xC, &gfx_tex_scroll(0, timer as u32, 8, 8));
            let fog = if flags & flag::HIT != 0 { hit_fog() } else { fog(&v[tv::FOG..]) };
            let limbs = self.draw_body(&twinrova_bake(flags & flag::FLAMING != 0, eyes.0, eyes.1), rs, segs, fog, out);
            let scale = v[tv::JETS];
            for (limb, _, seg) in JETS {
                let Some(&m) = limbs.get(limb - 1).filter(|_| scale > 0.0) else { continue };
                let scroll = match seg {
                    8 => gfx_two_tex_scroll(0, 0, 0, 0x20, 0x20, 1, timer as u32, (-timer * 7) as u32, 0x20, 0x40),
                    9 => gfx_tex_scroll(0, timer as u32, 0x20, 0x40),
                    0xA => gfx_two_tex_scroll(0, 0, 0, 0x20, 0x20, 1, 0, (-timer * 0xF) as u32, 0x20, 0x40),
                    _ => gfx_two_tex_scroll(0, 0, 0, 0x20, 0x20, 1, 0, (-timer * 0xA) as u32, 0x20, 0x40),
                };
                out.xlu.push(cmd(&jet_bake(limb), m * Mat4::from_scale(Vec3::splat(scale)), Tint::default(), &[(seg, scroll)]));
            }
        }
        draw_effects(&sw[tv::HEADER..], vec3(v, tv::PLAYER), view, out);
        draw_shield_charge(v, flags & flag::FIRE != 0, timer, counter(sw[5]), counter(sw[6]), out);
        if v[tv::PORTAL_ALPHA] > 0.0 {
            draw_spawn_portals(v[tv::PORTAL_SCALE], alpha(v[tv::PORTAL_ALPHA]), timer, out);
        }
        if v[tv::HEAVEN_ALPHA] > 0.0 {
            draw_heaven(v[tv::HEAVEN_ALPHA], v[tv::HEAVEN_SCALE], counter(sw[4]), out);
        }
    }

    /// `BossTw_BlastDraw`, `BossTw_DrawDeathBall`: ten of the flame, smaller and smaller behind; the
    /// ground's have none.
    fn draw_blast(&self, rs: &RenderState, view: &ViewInfo, out: &mut DrawOut) {
        let fire = match self.kind() {
            TW_FIRE_BLAST | TW_DEATHBALL_KOUME => true,
            TW_ICE_BLAST | TW_DEATHBALL_KOTAKE => false,
            _ => return,
        };
        let timer = counter(rs.switches[0]);
        let a = rs.values[0] as i32 as u8;
        if a == 0 {
            return;
        }
        let (bake, [r, g, b]) = if fire { (BAKE_FIRE, FIRE_PRIM) } else { (BAKE_ICE, ICE_PRIM) };
        for i in (0..TAIL).rev() {
            let n = i as i32;
            let seg = gfx_two_tex_scroll(0, ((timer * 3 + n * 10) & 0x7F) as u32, ((-timer * 15 + n * 50) & 0xFF) as u32, 0x20, 0x40, 1, 0, 0, 0x20, 0x20);
            let m = Mat4::from_translation(vec3(&rs.values, 1 + 3 * i)) * Mat4::from_scale(rs.scale * (1.0 - i as f32 * 0.09));
            out.xlu.push(cmd(bake, replace_rotation(m, view.billboard), Tint::prim([r, g, b, a]), &[(8, seg)]));
        }
    }
}

/// `func_80941BC0`: Kotake's ice on the ground, its shine, its halo.
fn draw_ground_ice(v: &[f32], timer: i32, out: &mut DrawOut) {
    let w = |i: usize| v[sv::WORKF + i];
    if w(UNK_F9) <= 0.0 {
        return;
    }
    let m = Mat4::from_translation(vec3(v, sv::GROUND_POS)) * Mat4::from_scale(Vec3::splat(w(UNK_F12)));
    let a = f2s(w(UNK_F11));
    if a != 0 {
        out.xlu.push(cmd(BAKE_ICE_POOL, m, Tint::of([255, 255, 255, a as u8], [0, 40, 30, 80]), &[]));
        let seg = gfx_two_tex_scroll(0, 0, 0, 0x20, 0x40, 1, w(UNK_F16) as u32 & 0x3F, ((timer * 4) & 0x3F) as u32, 0x10, 0x10);
        let shine = (a as f32 * w(UNK_F14)) as i32 as u8;
        out.xlu.push(cmd(BAKE_ICE_SHINE, m * Mat4::from_rotation_y(w(UNK_F15)), Tint::of([215, 215, 215, shine], [255, 255, 255, 128]), &[(8, seg)]));
    }
    let seg = gfx_two_tex_scroll(0, (timer & 0x7F) as u32, ((timer * 8) & 0xFF) as u32, 0x20, 0x40, 1, ((-timer * 2) & 0x3F) as u32, 0, 0x10, 0x10);
    out.xlu.push(cmd(BAKE_HALO_GROUND, m, Tint::of([195, 225, 235, alpha(w(UNK_F9))], [255, 255, 255, 128]), &[(0xD, seg)]));
}

/// `func_80942180`: Koume's scorch, its smoke, its flame.
fn draw_ground_fire(v: &[f32], timer: i32, view: &ViewInfo, out: &mut DrawOut) {
    let w = |i: usize| v[sv::WORKF + i];
    let m = Mat4::from_translation(vec3(v, sv::GROUND_POS)) * Mat4::from_scale(Vec3::splat(w(KM_GD_CRTR_SCL)));
    let up = replace_rotation(m, view.billboard);
    let mut draw = |bake: &str, m: Mat4, prim: [u8; 3], a: f32, env: [u8; 4], seg: Vec<(u32, u32)>| {
        let a = alpha(a);
        if a != 0 {
            out.xlu.push(cmd(bake, m, Tint::of([prim[0], prim[1], prim[2], a], env), &[(8, seg)]));
        }
    };
    let pool = gfx_two_tex_scroll(0, (-timer & 0x7F) as u32, 0, 0x20, 0x20, 1, ((timer * 2) & 0x7F) as u32, 0, 0x20, 0x20);
    draw(BAKE_FIRE_POOL, m, [100, 40, 0], w(KM_GRND_CRTR_A), [255, 245, 255, 128], pool);
    let rise = ((-timer * 6) & 0xFF) as u32;
    let smoke = gfx_two_tex_scroll(0, (timer & 0x7F) as u32, rise, 0x20, 0x40, 1, ((timer * 2) & 0x7F) as u32, rise, 0x20, 0x40);
    draw(BAKE_SMOKE, up, [80, 0, 0], w(KM_GD_SMOKE_A), [0, 0, 0, 100], smoke);
    let flame = gfx_two_tex_scroll(0, ((-timer * 3) & 0x7F) as u32, 0, 0x20, 0x20, 1, 0, ((-timer * 10) & 0xFF) as u32, 0x20, 0x40);
    draw(BAKE_BIG_FLAME, up * Mat4::from_scale(Vec3::splat(w(KM_GD_FLM_SCL))), [100, 50, 0], w(KM_GD_FLM_A) * 0.7, [200, 235, 240, 128], flame);
}

/// `func_809426F0`: the sigil a sister charges before, the eight flames closing on it.
fn draw_sigil(koume: bool, rs: &RenderState, v: &[f32], timer: i32, view: &ViewInfo, out: &mut DrawOut) {
    let model = actor_draw_matrix(rs) * Mat4::from_translation(Vec3::new(0.0, 0.0, 5000.0));
    let scale = v[sv::PORTAL_SCALE];
    let a = alpha(v[sv::PORTAL_ALPHA]);
    if a != 0 {
        let seg = gfx_two_tex_scroll(0, 0, ((-timer * 15) & 0xFF) as u32, 0x20, 0x40, 1, 0, 0, 0x40, 0x40);
        let m = model * Mat4::from_scale(Vec3::splat(scale / 2000.0)) * Mat4::from_rotation_z(v[sv::PORTAL_ROT]);
        out.xlu.push(cmd(BAKE_SIGIL[koume as usize], m, Tint::prim(if koume { [255, 255, 0, a] } else { [135, 175, 165, a] }), &[(8, seg)]));
    }
    let a = alpha(v[sv::FLAME_ALPHA]);
    if a != 0 {
        // The ice's own colours, but the fire's list for both (the C's).
        let (bake, [r, g, b]) = if koume { (BAKE_FIRE, FIRE_PRIM) } else { (BAKE_SIGIL_ICE_FLAME, ICE_PRIM) };
        for i in 0..8 {
            let seg = gfx_two_tex_scroll(0, ((timer * 3 + i * 10) & 0x7F) as u32, ((-timer * 15 + i * 50) & 0xFF) as u32, 0x20, 0x40, 1, 0, 0, 0x20, 0x20);
            let m = model * Mat4::from_rotation_z(i as f32 * PI * 2.0 * 0.125 + v[sv::FLAME_ROT]) * Mat4::from_translation(Vec3::new(0.0, scale * 1.5, 0.0)) * Mat4::from_scale(Vec3::splat(0.4));
            out.xlu.push(cmd(bake, replace_rotation(m, view.billboard), Tint::prim([r, g, b, a]), &[(8, seg)]));
        }
    }
}

/// Kotake's eight: `gTwinrovaIceMaterialDL`, then `gTwinrovaFireDL`.
const BAKE_SIGIL_ICE_FLAME: &str = "Boss_Tw/sigil_ice_flame";

/// `func_80942C70`: the beam, and what the mirror shield turns of it.
fn draw_beam(koume: bool, rs: &RenderState, v: &[f32], timer: i32, out: &mut DrawOut) {
    let dist = v[sv::BEAM_DIST];
    if dist == 0.0 {
        return;
    }
    let scale = v[sv::BEAM_SCALE];
    let a = alpha(scale * 100.0 * 255.0);
    let tint = if koume { Tint::of([255, 255, 60, a], [255, 0, 0, 128]) } else { Tint::of([255, 255, 255, a], [100, 100, 255, 128]) };
    let seg = gfx_tex_scroll(0, ((timer * -0xF) & 0xFF) as u32, 0x20, 0x40);
    let mut draw = |from: Vec3, yaw: i16, pitch: i16, len: f32| {
        let r = eng_math::binang_to_rad;
        let m = Mat4::from_translation(from) * Mat4::from_rotation_y(r(yaw)) * Mat4::from_rotation_x(r(pitch)) * Mat4::from_rotation_z(v[sv::BEAM_ROLL]);
        out.xlu.push(cmd(BAKE_BEAM, m * Mat4::from_scale(Vec3::new(scale, scale, len / 20000.0)), tint, &[(0xC, seg.clone())]));
    };
    draw(vec3(v, sv::BEAM_ORIGIN), rs.angles[0], rs.angles[1], dist * 0.01 * 98.0);
    if v[sv::REFL_DIST] > 10.0 {
        draw(vec3(v, sv::REFL_ORIGIN), rs.angles[2], rs.angles[3], v[sv::REFL_DIST] * 0.01 * 100.0);
    }
}

/// `func_80943028`: a dead sister's halo and her shadow.
fn draw_halo(rs: &RenderState, scale: f32, out: &mut DrawOut) {
    let halo = Mat4::from_translation(rs.pos + Vec3::new(0.0, 57.0, 0.0)) * Mat4::from_scale(Vec3::splat(scale));
    if scale != 0.0 {
        out.xlu.push(cmd(BAKE_HALO, halo, Tint::prim([255; 4]), &[]));
    }
    let s = (rs.scale.x * 4000.0) / 100.0;
    out.xlu.push(cmd(BAKE_SHADOW, Mat4::from_translation(Vec3::new(rs.pos.x, 240.0, rs.pos.z)) * Mat4::from_scale(Vec3::new(s, 1.0, s)), Tint::prim([0, 0, 0, 200]), &[]));
}

/// `BossTw_ShieldChargeDraw`: `speed` its `temp_t0`, `scroll` `D_8094C872`.
fn draw_shield_charge(v: &[f32], fire: bool, timer: i32, speed: i32, scroll: i32, out: &mut DrawOut) {
    let mut mf = [0.0; 16];
    mf.copy_from_slice(&v[tv::SHIELD..tv::SHIELD + 16]);
    let m = Mat4::from_cols_array(&mf) * Mat4::from_rotation_x(PI / 2.0);
    let k = fire as usize;
    if speed != 0 {
        let sides = alpha(v[tv::SIDES_ALPHA]);
        let a = alpha(v[tv::CHARGE_ALPHA]);
        out.xlu.push(cmd(BAKE_CHARGE_SIDES[k], m, Tint::of([0; 4], if fire { [255, 245, 255, sides] } else { [225, 255, 255, sides] }), &[]));
        let (prim, seg) = if fire {
            ([100, 20, 0, a], gfx_two_tex_scroll(0, (timer * 2 * speed) as u32, 0, 0x20, 0x20, 1, (-timer * 2 * speed) as u32, 0, 0x20, 0x20))
        } else {
            ([175, 205, 195, a], gfx_two_tex_scroll(0, 0, (-timer * 5 * speed) as u32, 0x20, 0x40, 1, (timer * 4 * speed) as u32, 0, 0x20, 0x20))
        };
        out.xlu.push(cmd(BAKE_CHARGE_CENTER[k], m, Tint::prim(prim), &[(8, seg)]));
    }
    if v[tv::FLASH_ALPHA] > 0.0 {
        let a = alpha(v[tv::FLASH_ALPHA]);
        let tint = if fire { Tint::of([255, 220, 20, a], [255, 0, 20, 110]) } else { Tint::of([255, 255, 255, a], [185, 225, 205, 150]) };
        let t = (timer * scroll) as u32;
        let scale = if scroll > 0 { 1.3 } else { 1.0 };
        out.xlu.push(cmd(BAKE_SHIELD_FLASH, m * Mat4::from_scale(Vec3::splat(scale)), tint, &[(8, gfx_two_tex_scroll(0, 0, t, 0x20, 0x40, 1, 0, t, 0x20, 0x20))]));
    }
}

/// `BossTw_SpawnPortalDraw`: the intro's sigils on two of the pillars, the one Kotake's, the other
/// Koume's, each over its shadow.
fn draw_spawn_portals(scale: f32, a: u8, timer: i32, out: &mut DrawOut) {
    let seg = gfx_two_tex_scroll(0, 0, (-timer * 15) as u32, 0x20, 0x40, 1, 0, 0, 0x40, 0x40);
    for (z, k, [r, g, b]) in [(-600.0, 0, [135, 175, 165]), (600.0, 1, [255, 255, 0])] {
        let m = Mat4::from_translation(Vec3::new(0.0, 232.0, z)) * Mat4::from_scale(Vec3::splat(scale));
        out.xlu.push(cmd(BAKE_PORTAL_SHADOW, m, Tint::prim([0, 0, 0, a]), &[]));
        let m = m * Mat4::from_translation(Vec3::new(0.0, 2.0, 0.0)) * Mat4::from_rotation_x(PI / 2.0);
        out.xlu.push(cmd(BAKE_SIGIL[k], m, Tint::prim([r, g, b, a]), &[(8, seg.clone())]));
    }
}

/// `func_80944C50`: heaven's light, the sisters' way up.
fn draw_heaven(a: f32, circle: f32, timer: i32, out: &mut DrawOut) {
    let m = Mat4::from_translation(Vec3::new(0.0, 750.0, 0.0)) * Mat4::from_scale(Vec3::splat(0.35));
    out.xlu.push(cmd(BAKE_LIGHT_CIRCLE, m * Mat4::from_scale(Vec3::splat(circle)), Tint::default(), &[]));
    let t = |n: i32| (-timer * n) as u32;
    let rays = gfx_two_tex_scroll(0, t(2), 0, 0x20, 0x20, 1, t(2), 0, 0x20, 0x40);
    out.xlu.push(cmd(BAKE_LIGHT_RAYS, m, Tint::prim([255, 255, 255, (f2s(a) / 2) as u8]), &[(8, rays)]));
    let pillar = gfx_two_tex_scroll(0, t(5), t(2), 0x20, 0x40, 1, 0, t(2), 0x10, 0x10);
    let s = (a / 150.0).min(1.0);
    out.xlu.push(cmd(BAKE_LIGHT_PILLAR, m * Mat4::from_scale(Vec3::new(s, 1.0, s)), Tint::prim([255, 255, 255, alpha(a * 0.3)]), &[(8, pillar)]));
}

/// The scrolled tiles' sizes.
const SMALL: (i32, i32) = (0x10, 0x10);
const SQUARE: (i32, i32) = (0x20, 0x20);
const TALL: (i32, i32) = (0x20, 0x40);
const BIG: (i32, i32) = (0x40, 0x40);

/// The bodies, and everything about them.
pub(crate) fn bakes() -> Vec<MeshBake> {
    // The prim colour and the env colour of a `Tint`, called (`PRIM`, `ENV`) where the C sets them.
    let prim = || (SEG_PRIM, BakeSegment::Dynamic(vec![(0xFA00_0000, 0xFFFF_FFFF), (0xDF00_0000, 0)]));
    let env = || (SEG_ENV, BakeSegment::Dynamic(vec![(0xFB00_0000, 0xFFFF_FFFF), (0xDF00_0000, 0)]));
    // The two tiles' sizes are the draw's own: a clamped one's cut off where the bake has its end.
    let two = |s: u8, (w1, h1): (i32, i32), (w2, h2): (i32, i32)| (s, BakeSegment::Dynamic(gfx_two_tex_scroll(0, 0, 0, w1, h1, 1, 0, 0, w2, h2)));
    let one = |s: u8| (s, BakeSegment::Dynamic(gfx_tex_scroll(0, 0, 0x20, 0x40)));
    let setup = |mut dl: Dl| {
        dl.end();
        (SEG_SETUP, BakeSegment::Commands(dl.0))
    };
    let obj = |s: &str| (OBJECT.to_string(), s.to_string());
    let call = |s: u8| (SEGMENT_CALL.to_string(), format!("{s:x}"));
    let mesh = |name: &str, segments: Vec<(u8, BakeSegment)>, prelude: Vec<u8>, body: Vec<(String, String)>| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments,
        prelude,
        body: BakeBody::DLists(body),
    };
    // gDPSetPrimColor, gDPSetEnvColor and one list, its scroll on `seg`.
    let tinted = |name: &str, seg: Option<(u8, BakeSegment)>, dl: &str| {
        let mut segments = vec![prim(), env()];
        segments.extend(seg);
        mesh(name, segments, vec![SEG_PRIM, SEG_ENV], vec![obj(dl)])
    };
    // gDPSetPrimColor and one list, whose env is its own.
    let primed = |name: &str, seg: Option<(u8, BakeSegment)>, dl: &str| {
        let mut segments = vec![prim()];
        segments.extend(seg);
        mesh(name, segments, vec![SEG_PRIM], vec![obj(dl)])
    };
    let halo = |name: &str, c1: u32, c2: u32, lit: bool| {
        let mut dl = Dl::default();
        dl.pipe_sync();
        dl.render_mode(c1, c2);
        if lit {
            dl.set_geometry_mode(G_CULL_BACK | G_FOG);
        } else {
            dl.clear_geometry_mode(G_CULL_BACK | G_FOG);
        }
        mesh(name, vec![prim(), env(), setup(dl), two(0xD, TALL, SMALL)], vec![SEG_PRIM, SEG_ENV, SEG_SETUP], vec![obj("gTwinrovaEffectHaloDL")])
    };
    // gDPSetEnvColor(255, 215, 255, 128).
    let fire_env = (SEG_ENV, BakeSegment::Commands(vec![(0xFB00_0000, 0xFFD7_FF80), (0xDF00_0000, 0)]));
    let mut shadow = crate::boss_mo_effects::shadow_bake(BAKE_SHADOW);
    shadow.object = OBJECT.into();
    shadow.segments = vec![setup(setup_dl::setup_dl_44()), prim()];
    shadow.prelude = vec![SEG_SETUP, SEG_PRIM];

    let mut v = vec![
        mesh(BAKE_DOT, vec![prim()], vec![], vec![obj("gTwinrovaMagicParticleMaterialDL"), call(SEG_PRIM), obj("gTwinrovaMagicParticleModelDL")]),
        mesh(BAKE_ICE, vec![prim(), two(8, TALL, SQUARE)], vec![], vec![obj("gTwinrovaIceMaterialDL"), call(SEG_PRIM), obj("gTwinrovaIceModelDL")]),
        mesh(BAKE_FIRE, vec![prim(), fire_env, two(8, TALL, SQUARE)], vec![SEG_PRIM, SEG_ENV], vec![obj("gTwinrovaFireDL")]),
        mesh(BAKE_SIGIL_ICE_FLAME, vec![prim(), two(8, TALL, SQUARE)], vec![], vec![call(SEG_PRIM), obj("gTwinrovaIceMaterialDL"), obj("gTwinrovaFireDL")]),
        mesh(BAKE_ICE_CRYSTAL, vec![prim(), two(8, TALL, SQUARE)], vec![], vec![obj("gTwinrovaIceSurroundingPlayerMaterialDL"), call(SEG_PRIM), obj("gTwinrovaIceModelDL")]),
        halo(BAKE_HALO_RING, G_RM_PASS, G_RM_AA_ZB_XLU_SURF2, false),
        halo(BAKE_HALO_GROUND, G_RM_FOG_SHADE_A, G_RM_ZB_OVL_SURF2, true),
        tinted(BAKE_ICE_POOL, None, "gTwinrovaIcePoolDL"),
        tinted(BAKE_ICE_SHINE, Some(two(8, TALL, SMALL)), "gTwinrovaIcePoolShineDL"),
        tinted(BAKE_FIRE_POOL, Some(two(8, SQUARE, SQUARE)), "gTwinrovaFirePoolDL"),
        tinted(BAKE_SMOKE, Some(two(8, TALL, TALL)), "gTwinrovaFireSmokeDL"),
        tinted(BAKE_BIG_FLAME, Some(two(8, SQUARE, TALL)), "gTwinrovaBigFlameDL"),
        tinted(BAKE_BEAM, Some(one(0xC)), "gTwinrovaBeamDL"),
        primed(BAKE_SIGIL[0], Some(two(8, TALL, BIG)), "gTwinrovaKotakeMagicSigilDL"),
        primed(BAKE_SIGIL[1], Some(two(8, TALL, BIG)), "gTwinrovaKoumeMagicSigilDL"),
        mesh(BAKE_HAIR[0], vec![two(8, SQUARE, TALL), one(9)], vec![], vec![obj("gTwinrovaKotakeIceHairDL")]),
        mesh(BAKE_HAIR[1], vec![two(8, SQUARE, TALL), two(9, SQUARE, TALL)], vec![], vec![obj("gTwinrovaKoumeFireHairDL")]),
        primed(BAKE_HALO, None, "gTwinrovaHaloDL"),
        shadow,
        primed(BAKE_PORTAL_SHADOW, None, "gTwinrovaSpawnPortalShadowDL"),
        mesh(BAKE_LIGHT_CIRCLE, vec![], vec![], vec![obj("gTwinrovaLightCircleDL")]),
        primed(BAKE_LIGHT_RAYS, Some(two(8, SQUARE, TALL)), "gTwinrovaLightRaysDL"),
        primed(BAKE_LIGHT_PILLAR, Some(two(8, TALL, SMALL)), "gTwinrovaLightPillarDL"),
        mesh(BAKE_CHARGE_SIDES[0], vec![env()], vec![SEG_ENV], vec![obj("gTwinrovaMirrorShieldIceChargeSidesDL")]),
        mesh(BAKE_CHARGE_SIDES[1], vec![env()], vec![SEG_ENV], vec![obj("gTwinrovaMirrorShieldFireChargeSidesDL")]),
        primed(BAKE_CHARGE_CENTER[0], Some(two(8, TALL, SQUARE)), "gTwinrovaMirrorShieldIceChargeCenterDL"),
        primed(BAKE_CHARGE_CENTER[1], Some(two(8, SQUARE, SQUARE)), "gTwinrovaMirrorShieldFireChargeCenterDL"),
        tinted(BAKE_SHIELD_FLASH, Some(two(8, TALL, SQUARE)), "gTwinrovaShieldAbsorbAndReflectEffectDL"),
    ];
    // Inside and outside, each with its prim colour (the second on the env's segment).
    let outer = || (SEG_ENV, BakeSegment::Dynamic(vec![(0xFA00_0000, 0xFFFF_FFFF), (0xDF00_0000, 0)]));
    for (name, seg9, inner, outside) in [
        (BAKE_BROOM_HEAD[0], one(9), "gTwinrovaKotakeIceBroomHeadDL", "gTwinrovaKotakeIceBroomHeadOuterDL"),
        (BAKE_BROOM_HEAD[1], two(9, SQUARE, TALL), "gTwinrovaKotakeFireBroomHeadDL", "gTwinrovaKotakeFireBroomHeadOuterDL"),
    ] {
        v.push(mesh(name, vec![prim(), outer(), two(8, SQUARE, TALL), seg9], vec![SEG_PRIM], vec![obj(inner), call(SEG_ENV), obj(outside)]));
    }
    for (limb, dl, seg) in JETS {
        v.push(mesh(&jet_bake(limb), vec![if seg == 9 { one(9) } else { two(seg, SQUARE, TALL) }], vec![], vec![obj(dl)]));
    }
    let limb = |limb: usize, symbol: &str| LimbOverride { limb: (limb - 1) as u8, file: OBJECT.into(), symbol: symbol.into() };
    let eye = |seg: u8, tex: &str| (seg, BakeSegment::Texture { file: OBJECT.into(), symbol: tex.into() });
    for (koume, who) in [(false, "Kotake"), (true, "Koume")] {
        for look in LOOKS {
            let (head, broom) = (limb(LIMB_HEAD, &format!("gTwinrova{who}HeadDL")), limb(LIMB_BROOM, &format!("gTwinrova{who}BroomDL")));
            let limbs = match look {
                Look::Flying => vec![broom],
                Look::Shooting => vec![],
                Look::Plain => vec![head, broom],
                Look::Dead => vec![head, limb(LIMB_BROOM, "")],
            };
            for (i, tex) in SISTER_EYES.iter().enumerate() {
                v.push(MeshBake {
                    name: sister_bake(koume, look, i),
                    object: OBJECT.into(),
                    segments: vec![eye(0xA, tex)],
                    prelude: vec![],
                    body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SISTER_SKELS[koume as usize].into(), limbs: limbs.clone() },
                });
            }
        }
    }
    for stunned in [false, true] {
        for (e, left) in TWINROVA_EYE_PAIRS {
            let mut limbs: Vec<LimbOverride> = JETS.iter().map(|j| limb(j.0, "")).collect();
            if stunned {
                limbs.extend([limb(LIMB_LEFT_HAIR_BUN, "gTwinrovaLeftHairBunDL"), limb(LIMB_RIGHT_HAIR_BUN, "gTwinrovaRightHairBunDL"), limb(LIMB_LEFT_BROOM, ""), limb(LIMB_RIGHT_BROOM, "")]);
            }
            v.push(MeshBake {
                name: twinrova_bake(stunned, e, left),
                object: OBJECT.into(),
                segments: vec![env(), eye(8, TWINROVA_EYES[e]), eye(9, TWINROVA_EYES[left]), (0xC, BakeSegment::Dynamic(gfx_tex_scroll(0, 0, 8, 8)))],
                prelude: vec![SEG_ENV],
                body: BakeBody::Skeleton { file: OBJECT.into(), symbol: TWINROVA_SKEL.into(), limbs },
            });
        }
    }
    v
}
