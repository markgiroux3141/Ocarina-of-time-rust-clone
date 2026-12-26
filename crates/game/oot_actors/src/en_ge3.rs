//! `En_Ge3` (`ovl_En_Ge3/z_en_ge3.c`): the Gerudo who gives the membership card, in red without
//! her veil and swords.
//!
//! She talks to Link as soon as she's there (`EnGe3_ForceTalk`: he's held by `PLAYER_CSACTION_7`,
//! text 0x6004), gives him the card (`EnGe3_WaitTillCardGiven`), and from then on stands there: her
//! head to him within 100, and 0x6005 when he speaks to her (`EnGe3_UpdateWhenNotTalking`).
//!
//! The whole overlay is ported. `EnGe3_Draw` is `gGerudoRedSkel` after `Gfx_SetupDL_37Opa`, its veil
//! and swords NULL, coloured by limb as the thief is (`en_geldb::red_bakes`); her body never turns to
//! him by the torso (`unk_306` is worked out, never drawn).
//!
//! Never placed by the original: `En_Daiku` spawns her (`params` 2) in the Thieves' Hideout as the
//! last of the four carpenters gets away.
//!
//! Params: all 16 bits kept and read by nothing (`En_Daiku` passes 2, the number of `En_Ge2`'s card
//! giver).
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_math::smooth_step_to_s;
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, TextLine};
use oot_game::collision_check::*;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::message::TEXT_STATE_EVENT;
use oot_game::npc::{EXCH_ITEM_NONE, actor_track_player, offer_talk, offer_talk_range, process_talk_request, textbox_is_closing};
use oot_game::pack::MeshBake;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, Anim, SkelAnimeStd};

use crate::en_ge1::{blink, turn_to_face_player};
use crate::en_ge2::GI_GERUDOS_CARD;
use crate::en_geldb::{GERUDO_RED_LIMB_HEAD, GERUDO_RED_LIMB_MAX, OBJECT, SKEL, draw_red, red_bakes};

/// `ACTOR_EN_GE3` (`actor_table.h`: 0x01D0).
pub const ACTOR_EN_GE3: i16 = 0x01D0;

/// `En_Ge3_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_GE3,
    name: "En_Ge3",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// En_Ge3's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[TextLine::new(0x6004).cond("at once").note("your fine work; the membership card"), TextLine::new(0x6005).cond("the card given").note("free to go through the gate to the desert")],
};

/// `PLAYER_CSACTION_7`: held.
pub const PLAYER_CSACTION_7: u8 = 7;
/// `ATTENTION_RANGE_6`.
const ATTENTION_RANGE_6: u8 = 6;
/// `gGerudoRedStandAnim`: idle, the right hand on her hip and the left over her mouth.
const ANIM: &str = "gGerudoRedStandAnim";
/// `D_80A351C8`: the focus on the head's limb.
const D_80A351C8: Vec3 = Vec3::new(600.0, 700.0, 0.0);

/// `sCylinderInit`: hit by Player (0x722), to no effect; 20 by 50.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0722, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 20, height: 50, y_shift: 0, pos: [0, 0, 0] },
};

/// The meshes `EnGe3_Draw` draws.
pub fn bakes() -> Vec<MeshBake> {
    red_bakes(PROFILE.name, false, true)
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    ForceTalk,
    GiveCard,
    WaitTillCardGiven,
    Wait,
    WaitLookAtPlayer,
}

pub struct EnGe3 {
    pub actor: Actor,
    pub collider: ColliderCylinder,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    pub eye_index: i16,
    pub blink_timer: i16,
    pub head_rot: [i16; 3],
    /// `unk_306`: the torso's turn (never drawn).
    pub unk_306: [i16; 3],
    /// `unk_30C`: 2 the animation's done, 4 Link's held.
    pub unk_30c: u16,
    pub action: Action,
    /// `actor.update == EnGe3_UpdateWhenNotTalking`.
    pub not_talking: bool,
}

impl EnGe3 {
    /// `EnGe3_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play
            .assets
            .clone()
            .and_then(|a| (|| -> anyhow::Result<(Arc<Skeleton>, Anim)> { Ok((a.skeleton(OBJECT, SKEL)?, a.animation(OBJECT, ANIM)?)) })().map_err(|e| log::error!("En_Ge3: {e:#}")).ok());
        let Some((skeleton, anim)) = loaded else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        actor.shape_init(0.0, ShadowDraw::Circle, 36.0);
        let mut skel = SkelAnimeStd::init_flex(GERUDO_RED_LIMB_MAX - 1, None);
        let last = anim.last_frame();
        // Animation_PlayLoop, then EnGe3_ChangeAction(this, 0)'s Animation_Change.
        skel.change(anim.clone(), 1.0, 0.0, last, ANIMMODE_LOOP, 0.0);
        skel.change(anim, 1.0, 0.0, last, ANIMMODE_LOOP, -8.0);
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.scale = Vec3::splat(0.01);
        actor.world_rot.z = 0;
        actor.shape_rot.z = 0;
        actor.target_mode = ATTENTION_RANGE_6;
        actor.min_velocity_y = -4.0;
        actor.gravity = -1.0;
        Box::new(EnGe3 {
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            skel,
            skeleton,
            eye_index: 0,
            blink_timer: 0,
            head_rot: [0; 3],
            unk_306: [0; 3],
            unk_30c: 0,
            action: Action::ForceTalk,
            not_talking: false,
            actor,
        })
    }

    /// `EnGe3_LookAtPlayer`.
    fn look_at_player(&mut self, play: &PlayState) {
        let yaw = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y) as i32;
        if yaw.abs() <= 0x2300 && self.actor.xz_dist_to_player < 100.0 {
            let focus = self.actor.focus_pos;
            actor_track_player(play, &mut self.actor, &mut self.head_rot, &mut self.unk_306, focus);
        } else {
            smooth_step_to_s(&mut self.head_rot[0], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.head_rot[1], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.unk_306[0], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.unk_306[1], 0, 6, 6200, 100);
        }
    }

    /// `EnGe3_Wait`: talking.
    fn wait(&mut self, play: &mut PlayState) {
        if textbox_is_closing(play) {
            self.action = Action::WaitLookAtPlayer;
            self.not_talking = true;
            self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
        }
        turn_to_face_player(play, &mut self.actor, &mut self.head_rot, &mut self.unk_306);
    }

    /// `EnGe3_WaitTillCardGiven`.
    fn wait_till_card_given(&mut self, play: &mut PlayState) {
        if actor_has_parent(&self.actor) {
            self.actor.parent = None;
            self.action = Action::Wait;
        } else {
            offer_get_item_range(play, &self.actor, GI_GERUDOS_CARD, 10000.0, 50.0);
        }
    }

    /// `EnGe3_GiveCard`.
    fn give_card(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_EVENT && play.message_should_advance() {
            // Message_CloseTextbox.
            play.with_msg(|m, f| m.close_textbox(f.audio));
            self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
            self.action = Action::WaitTillCardGiven;
            offer_get_item_range(play, &self.actor, GI_GERUDOS_CARD, 10000.0, 50.0);
        }
    }

    /// `EnGe3_ForceTalk`.
    fn force_talk(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.action = Action::GiveCard;
        } else {
            if self.unk_30c & 4 == 0 {
                play.player_set_cs_action_with_halted_actors(play.cur_actor, PLAYER_CSACTION_7);
                self.unk_30c |= 4;
            }
            self.actor.text_id = 0x6004;
            self.actor.flags |= ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
            let a = self.actor.clone();
            offer_talk_range(play, &a, 300.0, 300.0, EXCH_ITEM_NONE);
        }
        self.look_at_player(play);
    }

    /// `EnGe3_UpdateCollision`.
    fn update_collision(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.actor.update_bg_check_info(&play.col, 40.0, 25.0, 40.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        if self.unk_30c & 2 == 0 && self.skel.update() {
            self.unk_30c |= 2;
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::ForceTalk => self.force_talk(play),
            Action::GiveCard => self.give_card(play),
            Action::WaitTillCardGiven => self.wait_till_card_given(play),
            Action::Wait => self.wait(play),
            Action::WaitLookAtPlayer => self.look_at_player(play),
        }
    }

    /// `EnGe3_OverrideLimbDraw`: the head's turn (its yaw only).
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], head_yaw: i16) -> Vec<Mat4> {
        skeleton.pose_override(joints, |limb, _, rot| {
            if limb == GERUDO_RED_LIMB_HEAD {
                rot[0] = rot[0].wrapping_add(head_yaw);
            }
            Mat4::IDENTITY
        })
    }
}

impl ActorImpl for EnGe3 {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `EnGe3_Update`, `EnGe3_UpdateWhenNotTalking`.
    fn update(&mut self, play: &mut PlayState) {
        let not_talking = self.not_talking;
        self.update_collision(play);
        self.run_action(play);
        if not_talking {
            if process_talk_request(&mut self.actor) {
                self.action = Action::Wait;
                self.not_talking = false;
            } else {
                self.actor.text_id = 0x6005;
                if self.actor.xz_dist_to_player < 100.0 {
                    let a = self.actor.clone();
                    offer_talk(play, &a, 100.0);
                }
            }
        }
        // EnGe3_MoveAndBlink.
        self.actor.move_forward();
        blink(play, &mut self.blink_timer, &mut self.eye_index);
    }

    /// `EnGe3_PostLimbDraw`: the focus on her head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let bones = Self::pose(&self.skeleton, &self.skel.joint_table, self.head_rot[1]);
        if let Some(head) = bones.get(GERUDO_RED_LIMB_HEAD - 1) {
            self.actor.focus_pos = (actor_draw_matrix(&RenderState::of(&self.actor)) * *head).transform_point3(D_80A351C8);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = vec![self.head_rot[1]];
        rs.switches = vec![self.eye_index as u32];
        rs
    }

    /// `EnGe3_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        let (&[yaw], &[eye]) = (rs.angles.as_slice(), rs.switches.as_slice()) else { return };
        draw_red(PROFILE.name, false, eye as usize, actor_draw_matrix(rs), Self::pose(&self.skeleton, &joints.rot, yaw), out);
    }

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
