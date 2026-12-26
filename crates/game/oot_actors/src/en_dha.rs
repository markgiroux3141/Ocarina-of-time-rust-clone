//! `En_Dha` (`ovl_En_Dha/z_en_dha.c`): Dead Hand's hands (`En_Dh`, `en_dh.rs`), the long white arms
//! standing out of the ground, which take Link by the head and hold him for it.
//!
//! The original places four in the Bottom of the Well's room 4 (`HAKAdanCH`) and six in the Shadow
//! Temple's room 4 (`HAKAdan`), round Dead Hand, which each finds for itself (`Actor_FindNearby`,
//! its `parent`).
//!
//! - **Standing** (`EnDha_Wait`), it sways. With Link within 100 its hand goes to his head (a child's
//!   38 up, an adult's 56; 5 behind him) at 16 a frame along each axis, its arm (55 and 54 long)
//!   bent after it (its upper arm's pitch, its elbow's, the hand turned to him).
//! - The hand within 12 of his head **holds him** (`play->grabPlayer`: Player's
//!   `Player_Action_8084F308`, `PLAYER_STATE2_7`), sways him (its grip sounding once a turn of the sway), and calls Dead Hand up (its params
//!   `ENDH_START_ATTACK_GRAB`). He gets free by the stick and the buttons (Player's
//!   `func_80832594`, past 100); then it lets go for 15 frames (`EnDha_TakeDamage`).
//! - A blow (sticks, swords, the hammer's jump: `sDamageTable`; health 8) makes it draw back 15
//!   frames. **Cut down** (`EnDha_Die`), it straightens up, sinks 120 into the ground in puffs of
//!   dust, stays down 300 frames and grows again, whole; it drops from table 14. While Dead Hand is
//!   underground each one cut down counts on its params (0 down to -4, `ENDH_HANDS_KILLED_4`: up it
//!   comes). When Dead Hand dies they all sink and are gone.
//!
//! The whole overlay is ported (`OOT_VERSION >= PAL_1_0`: letting Link go sets his `actionVar2` to
//! 200, which frees him).
//!
//! **@bug (game)**: a hand lets go of Link (drawing back, cut down, him out of reach) only if it's
//! his `parent`, and nothing here ever makes it that: cutting the hand that holds him doesn't free
//! him.
//! **@bug (game)**: its shadow is `ActorShadow_DrawFeet`'s, but it never sets its feet's places: the
//! feet's shadows fall at the scene's origin.
//!
//! Params: `params` isn't read.
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Sphere16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s, smooth_step_to_f, smooth_step_to_s, vec3f_pitch, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorImpl, ActorProfile, actor_find_nearby, audio_play_actor_sfx2, func_80033480};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIMMODE_LOOP, Anim, SkelAnimeStd};
use oot_game::sys_matrix::MtxF;

use crate::en_ba::func_80035844;
use crate::en_dh::{ACTOR_EN_DH, D_809EC620, ENDH_DEATH, ENDH_START_ATTACK_GRAB, ENDH_WAIT_UNDERGROUND, NA_SE_EN_DEADHAND_DAMAGE, OBJECT};
use crate::player::{Player, STATE2_7, play_grab_player};

/// `ACTOR_EN_DHA` (`actor_table.h`: 0x00A5).
pub const ACTOR_EN_DHA: i16 = 0x00A5;
/// Its skeleton (`object_dh.xml`): the arm, the forearm, the hand.
pub const SKEL: &str = "object_dh_Skel_000BD8";
/// Its one animation.
pub const ANIM: &str = "object_dh_Anim_0015B0";

/// `En_Dha_Profile`: `ACTORCAT_ENEMY`, `FLAGS` (attention-enabled, hostile, always updated).
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_DHA,
    name: "En_Dha",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The placement's params.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "not read");

/// En_Dha's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x062E).cond("C-Up while it's targeted").note("Navi: Dead Hand's hands: tap any button"),
    ],
};

/// `NAVI_ENEMY_DEAD_HANDS_HAND` (`actor.h`: 0x2E).
pub const NAVI_ENEMY_DEAD_HANDS_HAND: u8 = 0x2E;
/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_14, false)`.
const DROP_TABLE_14: i16 = 14 * 16;

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_DEADHAND_GRIP` (0x3902).
pub const NA_SE_EN_DEADHAND_GRIP: u16 = 0x3902;
/// `NA_SE_EN_DEADHAND_HAND_AT` (0x3903).
pub const NA_SE_EN_DEADHAND_HAND_AT: u16 = 0x3903;
/// `NA_SE_EN_DEADHAND_HAND_DEAD` (0x39AA).
pub const NA_SE_EN_DEADHAND_HAND_DEAD: u16 = 0x39AA;

/// One of `sJntSphElementsInit`'s: hit by Player, some pushing.
const fn sphere(limb: u8, x: i16, radius: i16, oc: u8) -> ColliderJntSphElementInit {
    ColliderJntSphElementInit {
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK0,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
            at_elem_flags: ATELEM_NONE,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags: oc,
        },
        limb,
        model_sphere: Sphere16 { center: [x, 0, 0], radius },
        scale: 100,
    }
}

/// `sJntSphElementsInit`: the hand, two along the arm, two along the forearm.
const JNT_SPH_ELEMENTS_INIT: [ColliderJntSphElementInit; 5] =
    [sphere(1, 0, 12, OCELEM_NONE), sphere(2, 3200, 10, OCELEM_ON), sphere(3, 1200, 10, OCELEM_ON), sphere(4, 2700, 10, OCELEM_NONE), sphere(5, 1200, 10, OCELEM_ON)];

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit = ColliderInit {
    col_type: COL_MATERIAL_HIT6,
    at_flags: AT_NONE,
    ac_flags: AC_ON | AC_TYPE_PLAYER,
    oc_flags1: OC1_ON | OC1_TYPE_PLAYER | OC1_TYPE_1,
    oc_flags2: OC2_TYPE_1,
    shape: COLSHAPE_JNTSPH,
};

pub const BAKE: &str = "En_Dha/arm";

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: Vec::new(),
        prelude: Vec::new(),
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    TakeDamage,
    Die,
}

pub struct EnDha {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anim: Option<Anim>,
    pub action: Action,
    /// `unk_1C0`: 0 can be hit; 8 cut down, 9 hit: not till it stands again.
    pub unk_1c0: u8,
    pub action_timer: i16,
    /// `timer`: the hold's sway, its phase.
    pub timer: i16,
    /// `unk_1CC`: it has taken hold.
    pub unk_1cc: u8,
    /// `limbAngleX`: the arm's pitch, the elbow's.
    pub limb_angle_x: [i16; 2],
    pub limb_angle_y: i16,
    /// `handAngle`: x, y (z isn't used).
    pub hand_angle: [i16; 2],
    /// `handPos`: the palm (1100 along the hand), the wrist.
    pub hand_pos: [Vec3; 2],
    /// `armPos`: the elbow.
    pub arm_pos: Vec3,
    pub collider: ColliderJntSph,
}

/// Player's `stateFlags2 & PLAYER_STATE2_7` (held), and his `parent` the updating hand.
fn player_held(play: &PlayState) -> (bool, bool) {
    play.player.and_then(|h| play.actors.downcast::<Player>(h)).map_or((false, false), |p| (p.state2 & STATE2_7 != 0, play.cur_actor.is_some() && p.actor.parent == play.cur_actor))
}

/// Link let go if he's held with this hand his `parent` (never: the module's docs).
fn release_player(play: &mut PlayState) {
    if player_held(play) == (true, true)
        && let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h))
    {
        p.state2 &= !STATE2_7;
        p.actor.parent = None;
        p.action_var2 = 200;
    }
}

impl EnDha {
    /// `EnDha_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.navi_enemy_id = NAVI_ENEMY_DEAD_HANDS_HAND;
        actor.target_arrow_offset = 2000.0;
        actor.scale = Vec3::splat(0.01);
        // sDamageTable: Dead Hand's own, entry for entry.
        actor.col_chk_info.damage_table = Some(&D_809EC620);
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Feet, 90.0);
        actor.focus_pos = actor.world_pos + Vec3::Y * 50.0;
        actor.col_chk_info.mass = MASS_HEAVY;
        actor.col_chk_info.health = 8;
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        let assets = play.assets.clone();
        let skeleton = assets.as_ref().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Dha: {e:#}")).ok());
        let anim = assets.as_ref().and_then(|a| a.animation(OBJECT, ANIM).map_err(|e| log::error!("En_Dha: {e:#}")).ok());
        let mut this = EnDha {
            skel: SkelAnimeStd::init_flex(skeleton.as_ref().map_or(3, |s| s.limbs.len()), anim.clone()),
            skeleton,
            anim,
            action: Action::Wait,
            unk_1c0: 0,
            action_timer: 0,
            timer: 0,
            unk_1cc: 0,
            limb_angle_x: [-0x4000, 0],
            limb_angle_y: 0,
            hand_angle: [0; 2],
            hand_pos: [Vec3::ZERO; 2],
            arm_pos: Vec3::ZERO,
            collider: ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS_INIT),
            actor,
        };
        this.setup_wait(play);
        Box::new(this)
    }

    /// `this->actor.parent->params` (`None` without Dead Hand).
    fn dead_hand_params(&self, play: &PlayState) -> Option<i16> {
        // schema: Dead Hand's params, what it's told
        self.actor.parent.and_then(|h| play.actors.actor(h)).map(|a| a.params)
    }

    /// `EnDha_SetupWait`.
    fn setup_wait(&mut self, play: &mut PlayState) {
        if let Some(a) = self.anim.clone() {
            let last = a.last_frame();
            self.skel.change(a, 1.0, 0.0, last, ANIMMODE_LOOP, 0.0);
        }
        self.unk_1c0 = 0;
        self.action_timer = (play.rand.zero_one() * 10.0 + 5.0) as i16;
        self.actor.speed_xz = 0.0;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.actor.home_rot.z = 1;
        self.action = Action::Wait;
    }

    /// `EnDha_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        let Some((mut player_pos, player_yaw)) = play.player.and_then(|h| play.actors.actor(h)).map(|p| (p.world_pos, p.shape_rot.y)) else { return };
        player_pos.x += sin_s(player_yaw) * -5.0;
        player_pos.z += cos_s(player_yaw) * -5.0;
        player_pos.y += if play.save.adult { 56.0 } else { 38.0 };

        if self.actor.xz_dist_to_player <= 100.0 {
            self.hand_angle = [0; 2];
            self.limb_angle_y = 0;
            if player_pos.distance(self.hand_pos[0]) <= 12.0 {
                if self.unk_1cc == 0 {
                    if play_grab_player(play) {
                        self.timer = 0;
                        self.unk_1cc += 1;
                        if let Some(dh) = self.actor.parent.and_then(|h| play.actors.actor_mut(h)) {
                            dh.params = ENDH_START_ATTACK_GRAB;
                        }
                        audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_GRIP);
                    }
                } else {
                    self.timer = self.timer.wrapping_add(0x1194);
                    self.limb_angle_y = (sin_s(self.timer) * 1820.0) as i16;
                    if !player_held(play).0 {
                        self.unk_1cc = 0;
                        self.setup_take_damage();
                        return;
                    }
                    if self.timer < -0x6E6B {
                        audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_GRIP);
                    }
                }
                let [x, y] = func_80035844(self.hand_pos[1], player_pos, false);
                self.hand_angle[1] = y.wrapping_sub(self.actor.shape_rot.y.wrapping_add(self.limb_angle_y));
                self.hand_angle[0] = x.wrapping_sub(self.actor.shape_rot.x.wrapping_add(self.limb_angle_x[0]).wrapping_add(self.limb_angle_x[1]));
            } else {
                release_player(play);
                if self.actor.home_rot.z != 0 {
                    audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_HAND_AT);
                    self.actor.home_rot.z = 0;
                }
            }

            let base = self.actor.world_pos;
            self.actor.shape_rot.y = vec3f_yaw(base, player_pos);
            smooth_step_to_f(&mut self.hand_pos[0].x, player_pos.x, 1.0, 16.0, 0.0);
            smooth_step_to_f(&mut self.hand_pos[0].y, player_pos.y, 1.0, 16.0, 0.0);
            smooth_step_to_f(&mut self.hand_pos[0].z, player_pos.z, 1.0, 16.0, 0.0);

            // The elbow: 54 back from the hand towards where it was, then 55 out from the base that
            // way.
            let hand = self.hand_pos[0];
            let [x, y] = func_80035844(self.arm_pos, hand, false);
            let mut m = MtxF::set_translate(hand.x, hand.y, hand.z);
            m.rotate_zyx(x, y, 0);
            self.arm_pos = m.mult_vec3f(Vec3::new(0.0, 0.0, -54.0));
            let mut m = MtxF::set_translate(base.x, base.y, base.z);
            let [x, y] = func_80035844(base, self.arm_pos, false);
            m.rotate_zyx(x, y, 0);
            self.arm_pos = m.mult_vec3f(Vec3::new(0.0, 0.0, 55.0));
            self.limb_angle_x[0] = vec3f_pitch(base, self.arm_pos);
            let yaw = vec3f_yaw(base, self.arm_pos).wrapping_sub(self.actor.shape_rot.y);
            if (yaw as i32).abs() >= 0x4000 {
                self.limb_angle_x[0] = i16::MIN.wrapping_sub(self.limb_angle_x[0]);
            }
            self.limb_angle_x[1] = vec3f_pitch(self.arm_pos, hand).wrapping_sub(self.limb_angle_x[0]);
            if self.limb_angle_x[1] < 0 {
                self.limb_angle_x[0] = self.limb_angle_x[0].wrapping_add(self.limb_angle_x[1].wrapping_mul(2));
                self.limb_angle_x[1] = self.limb_angle_x[1].wrapping_mul(-2);
            }
        } else {
            release_player(play);
            self.actor.home_rot.z = 1;
            smooth_step_to_s(&mut self.limb_angle_x[1], 0, 1, 0x3E8, 0);
            smooth_step_to_s(&mut self.limb_angle_x[0], -0x4000, 1, 0x3E8, 0);
            self.skel.update();
        }
    }

    /// `EnDha_SetupTakeDamage`: 15 frames.
    fn setup_take_damage(&mut self) {
        self.action_timer = 15;
        self.action = Action::TakeDamage;
    }

    /// `EnDha_TakeDamage`: drawing back up.
    fn take_damage(&mut self, play: &mut PlayState) {
        release_player(play);
        smooth_step_to_s(&mut self.limb_angle_x[1], 0, 1, 2000, 0);
        smooth_step_to_s(&mut self.limb_angle_y, 0, 1, 600, 0);
        smooth_step_to_s(&mut self.limb_angle_x[0], -0x4000, 1, 2000, 0);
        self.skel.update();
        self.action_timer -= 1;
        if self.action_timer == 0 {
            self.setup_wait(play);
        }
    }

    /// `EnDha_SetupDeath`: counted on Dead Hand's params while it's underground.
    fn setup_death(&mut self, play: &mut PlayState) {
        self.unk_1c0 = 8;
        self.action_timer = 300;
        if let Some(params) = self.dead_hand_params(play) {
            if params != ENDH_DEATH {
                audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_HAND_DEAD);
            }
            if params <= ENDH_WAIT_UNDERGROUND
                && let Some(dh) = self.actor.parent.and_then(|h| play.actors.actor_mut(h))
            {
                dh.params = params.wrapping_sub(1);
            }
        }
        self.action = Action::Die;
    }

    /// `EnDha_Die`: straight up, then down 120, 300 frames there, and up again.
    fn die(&mut self, play: &mut PlayState) {
        release_player(play);
        smooth_step_to_s(&mut self.limb_angle_x[1], 0, 1, 0x7D0, 0);
        let angle = smooth_step_to_s(&mut self.limb_angle_x[0], -0x4000, 1, 0x7D0, 0);
        self.skel.update();
        if angle == 0 {
            let vec = self.actor.world_pos;
            if self.action_timer != 0 {
                if self.actor.shape_y_offset > -12000.0 {
                    self.actor.shape_y_offset -= 1000.0;
                    func_80033480(play, vec, 7.0, 1, 0x5A, 0x14, 1);
                } else {
                    self.action_timer -= 1;
                    if self.dead_hand_params(play) == Some(ENDH_DEATH) {
                        self.actor.kill();
                    }
                }
            } else {
                self.actor.shape_y_offset += 500.0;
                func_80033480(play, vec, 7.0, 1, 0x5A, 0x14, 1);
                if self.actor.shape_y_offset == 0.0 {
                    self.setup_wait(play);
                }
            }
        }
    }

    /// `EnDha_UpdateHealth`: a blow; Dead Hand dead, it goes too.
    fn update_health(&mut self, play: &mut PlayState) {
        if self.unk_1c0 < 8 && self.collider.base.ac_flags & AC_HIT != 0 {
            self.collider.base.ac_flags &= !AC_HIT;
            let reaction = self.actor.col_chk_info.damage_reaction;
            if reaction == 0 || reaction == 6 {
                return;
            }
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 8);
            if self.actor.apply_damage() == 0 {
                self.setup_death(play);
                self.actor.col_chk_info.health = 8;
                let pos = self.actor.world_pos;
                crate::en_item00::item_drop_collectible_random(play, Some(&self.actor), pos, DROP_TABLE_14);
            } else {
                audio_play_actor_sfx2(play, NA_SE_EN_DEADHAND_DAMAGE);
                self.unk_1c0 = 9;
                self.setup_take_damage();
            }
        }
        if self.dead_hand_params(play) == Some(ENDH_DEATH) {
            self.setup_death(play);
        }
    }

    /// The limbs under `EnDha_OverrideLimbDraw`'s turns: `t` is `limbAngleX`, `limbAngleY`,
    /// `handAngle.x` and `.y`.
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], t: [i16; 5]) -> Vec<Mat4> {
        let [x0, x1, y, hand_x, hand_y] = t;
        skeleton.pose_override(joints, |limb, _pos, rot| {
            match limb {
                1 => {
                    rot[1] = x0.wrapping_add(0x4000).wrapping_neg();
                    rot[2] = rot[2].wrapping_add(y);
                }
                2 => {
                    rot[2] = x1;
                    rot[1] = rot[1].wrapping_sub(y);
                }
                3 => {
                    rot[1] = hand_y.wrapping_neg();
                    rot[2] = hand_x.wrapping_neg();
                }
                _ => {}
            }
            Mat4::IDENTITY
        })
    }

    fn turns(&self) -> [i16; 5] {
        [self.limb_angle_x[0], self.limb_angle_x[1], self.limb_angle_y, self.hand_angle[0], self.hand_angle[1]]
    }
}

impl ActorImpl for EnDha {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnDha_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.actor.parent.is_none() {
            self.actor.parent = actor_find_nearby(play, &self.actor, play.cur_actor, ACTOR_EN_DH, ACTORCAT_ENEMY, 10000.0);
        }
        self.update_health(play);
        match self.action {
            Action::Wait => self.wait(play),
            Action::TakeDamage => self.take_damage(play),
            Action::Die => self.die(play),
        }
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    /// `EnDha_PostLimbDraw`: its spheres on its limbs, the elbow, the palm and the wrist.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let Some(skeleton) = &self.skeleton else { return };
        let bones = Self::pose(skeleton, &self.skel.joint_table, self.turns());
        let model = actor_draw_matrix(&RenderState::of(&self.actor));
        for (i, bone) in bones.iter().enumerate() {
            let m = model * *bone;
            match i + 1 {
                1 => {
                    self.collider.update_spheres(2, &m);
                    self.collider.update_spheres(3, &m);
                }
                2 => {
                    self.collider.update_spheres(4, &m);
                    self.collider.update_spheres(5, &m);
                    self.arm_pos = m.transform_point3(Vec3::ZERO);
                }
                3 => {
                    self.collider.update_spheres(1, &m);
                    self.hand_pos = [m.transform_point3(Vec3::new(1100.0, 0.0, 0.0)), m.transform_point3(Vec3::ZERO)];
                }
                _ => {}
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = self.turns().to_vec();
        rs
    }

    /// `EnDha_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        let Ok(turns) = <[i16; 5]>::try_from(rs.angles.as_slice()) else { return };
        let bones = Self::pose(skeleton, &joints.rot, turns);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
