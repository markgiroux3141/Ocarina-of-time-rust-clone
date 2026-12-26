//! `En_Js` (`ovl_En_Js/z_en_js.c`): the carpet merchant of the Haunted Wasteland, on his carpet
//! (`En_Jsjutan`, his child, spawned by his init).
//!
//! He slaps his knee; within 100 and in front of him (0x1800 of his facing) he offers his wares unseen
//! (0x6077): "yes" with fewer than 200 rupees 0x6075, else 200 charged and ten Bombchu given
//! (`GI_BOMBCHUS_10`), then their use explained in a talk he starts himself (0x6078); "no" 0x6074. His head
//! follows Link while he offers.
//!
//! The whole overlay is ported (`sREG(80)` and `(81)`, a debug build's, at 0). On sand he sinks 20 (his
//! shape 2000 down, 50 a frame); on his carpet, which floats, he comes back up.
//!
//! Params: `params` isn't read.
//! Flags: none (he sells as often as he's asked).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{approach_f, smooth_step_to_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind, TextLine};
use oot_game::collision_check::*;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::message::TEXT_STATE_CHOICE;
use oot_game::npc::{actor_track_player, offer_talk, process_talk_request, textbox_is_closing};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::{ANIMMODE_ONCE, Anim, SkelAnimeStd};
use oot_game::surface::SurfaceType;

use crate::bg_mori::actor_base;
use crate::en_jsjutan::ACTOR_EN_JSJUTAN;

/// `ACTOR_EN_JS` (`actor_table.h`: 0x016A).
pub const ACTOR_EN_JS: i16 = 0x016A;
/// `OBJECT_JS`.
pub const OBJECT: &str = "object_js";
/// `GI_BOMBCHUS_10` (`item.h`).
const GI_BOMBCHUS_10: i16 = 0x03;
/// `SURFACE_SFX_OFFSET_SAND` (`sfx.h`).
pub(crate) const SURFACE_SFX_OFFSET_SAND: u16 = 1;
/// What he asks.
const PRICE: i16 = 200;

/// `En_Js_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_JS, name: "En_Js", category: ACTORCAT_NPC, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY, object: OBJECT, schema: &SCHEMA };

pub const UNUSED: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Js's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x6077).cond("spoken to").note("his goods for 200 rupees? (a choice)"),
        TextLine::new(0x6075).cond("answered yes, with fewer than 200 rupees"),
        TextLine::new(0x6074).cond("answered no"),
        TextLine::new(0x6078).cond("after the Bombchu's get").note("what they are"),
    ],
};

/// `sCylinderInit`.
const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_ENEMY, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 30, height: 40, y_shift: 0, pos: [0; 3] },
};

/// `gCarpetMerchantHeadLimb`.
const LIMB_HEAD: usize = 12;
const SEG_SETUP: u8 = 0x0C;
/// `Gfx_SetupDL_37Opa` and the skeleton.
pub const BAKE: &str = "En_Js/skel";

/// Its bake.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_SETUP, BakeSegment::Commands(crate::en_owl::setup_dl_37()))],
        prelude: vec![SEG_SETUP],
        body: BakeBody::Skeleton { file: OBJECT.into(), symbol: "gCarpetMerchantSkel".into(), limbs: Vec::new() },
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_80A89304`.
    Wait,
    /// `func_80A891C4`: the choice.
    Talk,
    /// `func_80A89160`: the Bombchu offered until they're taken.
    Sell,
    /// `func_80A8910C`: the get's text closing.
    AfterGet,
    /// `func_80A890C0`: the talk about them, which Link can't refuse.
    OfferExplanation,
    /// `func_80A89078`: that text closing.
    Explain,
}

pub struct EnJs {
    pub actor: Actor,
    pub collider: ColliderCylinder,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    slapping: Anim,
    idle: Anim,
    /// `unk_278`, `unk_27E`: the head's and the torso's turn.
    pub unk_278: [i16; 3],
    pub unk_27e: [i16; 3],
    /// `unk_284`: bit 0, he's offering his talk.
    pub unk_284: u16,
    /// `unk_286`, `unk_288`: a blink nothing draws.
    pub unk_286: i16,
    pub unk_288: i16,
    pub action: Action,
}

impl EnJs {
    /// `EnJs_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let loaded = play.assets.clone().and_then(|a| {
            let r = (|| -> anyhow::Result<_> { Ok((a.skeleton(OBJECT, "gCarpetMerchantSkel")?, a.animation(OBJECT, "gCarpetMerchantSlappingKneeAnim")?, a.animation(OBJECT, "gCarpetMerchantIdleAnim")?)) })();
            r.map_err(|e| log::error!("En_Js: {e:#}")).ok()
        });
        let Some((skeleton, slapping, idle)) = loaded else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::None, 36.0);
        let mut skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), Some(slapping.clone()));
        skel.play_once(slapping.clone());
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.scale = Vec3::splat(0.01);
        actor.gravity = -1.0;
        let pos = actor.world_pos;
        if let Err(e) = play.actor_spawn_as_child(&mut actor, ACTOR_EN_JSJUTAN, pos, [0; 3], 0) {
            log::warn!("En_Js: his carpet: {e:?}");
        }
        Box::new(EnJs {
            actor,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            skel,
            skeleton,
            slapping,
            idle,
            unk_278: [0; 3],
            unk_27e: [0; 3],
            unk_284: 0,
            unk_286: 0,
            unk_288: 0,
            action: Action::Wait,
        })
    }

    fn change(&mut self, anim: Anim) {
        let last = anim.last_frame();
        self.skel.change(anim, 1.0, 0.0, last, ANIMMODE_ONCE, -4.0);
    }

    /// `func_80A89008`.
    fn func_80a89008(&mut self) {
        self.action = Action::Wait;
        self.change(self.slapping.clone());
    }

    /// `func_80A89304`, with `func_80A88F64`: the talk offered within 100 in front of him.
    fn wait(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            // func_80A89294.
            self.action = Action::Talk;
            self.change(self.idle.clone());
            return;
        }
        self.actor.text_id = 0x6077;
        let yaw_diff = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        if (yaw_diff as i32).abs() <= 0x1800 && self.actor.xz_dist_to_player < 100.0 {
            self.unk_284 |= 1;
            let a = self.actor.clone();
            offer_talk(play, &a, 100.0);
        }
    }

    /// `func_80A891C4`.
    fn talk(&mut self, play: &mut PlayState) {
        if play.message_state() != TEXT_STATE_CHOICE || !play.message_should_advance() {
            return;
        }
        match play.msg_ctx.choice_index {
            0 if play.save.rupees < PRICE => {
                play.continue_textbox(0x6075);
                self.func_80a89008();
            }
            0 => {
                oot_game::item::rupees_change_by(&mut play.save, -PRICE);
                self.action = Action::Sell;
            }
            1 => {
                play.continue_textbox(0x6074);
                self.func_80a89008();
            }
            _ => {}
        }
    }

    /// The pose with `EnJs_OverrideLimbDraw`'s head turn.
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]], turn: i16) -> Vec<Mat4> {
        skeleton.pose_override(joints, |limb, _pos, rot| {
            if limb == LIMB_HEAD {
                rot[1] = rot[1].wrapping_sub(turn);
            }
            Mat4::IDENTITY
        })
    }
}

impl ActorImpl for EnJs {
    actor_base!();

    /// `EnJs_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
        if self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
            if self.actor.floor_poly.is_some_and(|p| play.audio.tables.surface_sfx_id(play.col.sfx_type(p)) == SURFACE_SFX_OFFSET_SAND) {
                approach_f(&mut self.actor.shape_y_offset, -2000.0, 1.0, 50.0);
            }
        } else {
            approach_f(&mut self.actor.shape_y_offset, 0.0, 1.0, 50.0);
        }
        if self.skel.update() {
            self.skel.cur_frame = 0.0;
        }
        match self.action {
            Action::Wait => self.wait(play),
            Action::Talk => self.talk(play),
            Action::Sell => {
                if actor_has_parent(&self.actor) {
                    self.actor.parent = None;
                    self.action = Action::AfterGet;
                } else {
                    let a = self.actor.clone();
                    offer_get_item_range(play, &a, GI_BOMBCHUS_10, 10000.0, 50.0);
                }
            }
            Action::AfterGet => {
                if textbox_is_closing(play) {
                    self.actor.text_id = 0x6078;
                    self.action = Action::OfferExplanation;
                    self.actor.flags |= ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
                }
            }
            Action::OfferExplanation => {
                if process_talk_request(&mut self.actor) {
                    self.action = Action::Explain;
                } else {
                    let a = self.actor.clone();
                    offer_talk(play, &a, 1000.0);
                }
            }
            Action::Explain => {
                if textbox_is_closing(play) {
                    self.func_80a89008();
                    self.actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
                }
            }
        }
        if self.unk_284 & 1 != 0 {
            let focus = self.actor.focus_pos;
            actor_track_player(play, &mut self.actor, &mut self.unk_278, &mut self.unk_27e, focus);
        } else {
            for v in [&mut self.unk_278, &mut self.unk_27e] {
                smooth_step_to_s(&mut v[0], 0, 6, 0x1838, 0x64);
                smooth_step_to_s(&mut v[1], 0, 6, 0x1838, 0x64);
            }
        }
        self.unk_284 &= !1;
        if self.unk_288 != 0 {
            self.unk_288 -= 1;
        }
        if self.unk_288 == 0 {
            self.unk_288 = play.rand.s16_offset(0x3C, 0x3C);
        }
        self.unk_286 = if self.unk_288 >= 3 { 0 } else { self.unk_288 };
    }

    /// `EnJs_Destroy`: the cylinder (nothing to free).
    fn destroy(&mut self, _play: &mut PlayState) {}

    /// `EnJs_PostLimbDraw`: the focus at his head.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let bones = Self::pose(&self.skeleton, &self.skel.joint_table, self.unk_278[1]);
        if let Some(head) = bones.get(LIMB_HEAD - 1) {
            self.actor.focus_pos = (actor_draw_matrix(&RenderState::of(&self.actor)) * *head).transform_point3(Vec3::ZERO);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = vec![self.unk_278[1]];
        rs
    }

    /// `EnJs_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), [turn]) = (&rs.joints, rs.angles.as_slice()) else { return };
        let bones = Self::pose(&self.skeleton, &joints.rot, *turn);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
