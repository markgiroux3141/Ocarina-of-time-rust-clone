//! `En_Hs` (`ovl_En_Hs/z_en_hs.c`): Grog, the carpenters' boss's son, sitting in the Lost Woods with
//! Link an adult. Asleep (0x10B1) until he's shown Cojiro (`EnHs_SeeingCojiro`: 0x10B2, the crow 40
//! frames in), he asks for the Odd Mushroom to go to the potion shop (0x10B3): answered OK he gives
//! it, with 3 minutes on the clock (`Interface_SetSubTimer`, `EnHs_GivingOddMushroom`); I can't, and
//! he's asleep again (0x10B4). Once the Odd Potion's been given (ITEMGETINF_30) he's gone for good.
//!
//! Drawn as `EnHs_Draw` does: the skeleton without limbs 10 and 11, and as an adult's without 12 and
//! 13; his head down while he sleeps.
//!
//! Params: written at init, 0 with Link a child, 1 an adult; what's placed is not read.
//! Flags: reads ITEMGETINF_30 (the Odd Potion given: gone); clears EVENTINF_MARATHON_ACTIVE.

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::smooth_step_to_s;
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile, player_play_sfx};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_EV_CHICKEN_CRY_M, NA_SE_SY_TRE_BOX_APPEAR};
use oot_game::collision_check::*;
use oot_game::get_item::{actor_has_parent, offer_get_item_range};
use oot_game::message::{TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_EVENT};
use oot_game::npc::{actor_track_player, get_player_exchange_item_id, offer_talk, offer_talk_exchange, process_talk_request, textbox_is_closing};
use oot_game::pack::{BakeBody, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::*;
use oot_game::{event_inf, item_get_inf};

use crate::bg_mori::actor_base;
use crate::en_ds::ITEMGETINF_30;
use crate::npc_util::*;

/// `ACTOR_EN_HS` (`actor_table.h`: 0x013F).
pub const ACTOR_EN_HS: i16 = 0x013F;
pub const OBJECT: &str = "object_hs";

/// `En_Hs_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_HS, name: "En_Hs", category: ACTORCAT_NPC, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY, object: OBJECT, schema: &SCHEMA };

/// The params, written by `EnHs_Init`.
pub const PARAMS: Field = Field::whole("params", Kind::Unused, "written at init: 1 with Link an adult, else 0");

/// `EVENTINF_MARATHON_ACTIVE` (`save.h`: 0x10).
const EVENTINF_MARATHON_ACTIVE: u16 = 0x10;

/// En_Hs's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[PARAMS],
    flags: &[
        FlagUse::new(item_get_inf!(ITEMGETINF_30)).reads().note("the Odd Potion given: gone (Link an adult)"),
        FlagUse::new(event_inf!(EVENTINF_MARATHON_ACTIVE)).clears().note("the mushroom's clock started: not the marathon's"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x10B1).cond("shown nothing, or anything but Cojiro").note("he's sleeping"),
        TextLine::new(0x10B2).cond("shown Cojiro").note("only a nice guy can tame you: deliver this to the potion shop"),
        TextLine::new(0x10B3).cond("after 0x10B2").note("it disappears if you take too long (a choice)"),
        TextLine::new(0x10B4).cond("answered I can't").note("get away from me!"),
        TextLine::new(0x10B6).cond("once he's given the Odd Mushroom, until Link leaves").note("hurry up, nice guy!"),
    ],
};

/// `EXCH_ITEM_COJIRO`, `GI_ODD_MUSHROOM` (`item.h`).
pub const EXCH_ITEM_COJIRO: u8 = 0x07;
pub const GI_ODD_MUSHROOM: i16 = 0x1F;

/// `sCylinderInit`: takes hits in name only (it's never set as `AC`).
const CYLINDER_INIT: ColliderCylinderInit = push_cylinder(40, 40, OC2_TYPE_1);

const SKEL: &str = "gCarpenterSonSkel";
const SITTING: &str = "gCarpenterSonSittingAnim";
const PLEADING: &str = "gCarpenterSonPleadingAnim";
const REACHING: &str = "gCarpenterSonReachingAnim";
/// The head's limb (1-based), and `sFocusOffset`: the focus on it.
const HEAD_LIMB: usize = 9;
const FOCUS_OFFSET: Vec3 = Vec3::new(300.0, 1000.0, 0.0);

/// His mesh by `params` (0 or 1).
pub fn bake_name(params: usize) -> String {
    format!("En_Hs/params{params}")
}

/// The meshes `EnHs_Draw` draws: `EnHs_OverrideLimbDraw`'s limbs left out.
pub fn bakes() -> Vec<MeshBake> {
    let none = |limb: u8| LimbOverride { limb: limb - 1, file: OBJECT.into(), symbol: String::new() };
    [vec![10, 11], vec![10, 11, 12, 13]]
        .into_iter()
        .enumerate()
        .map(|(i, limbs)| MeshBake {
            name: bake_name(i),
            object: OBJECT.into(),
            segments: Vec::new(),
            prelude: Vec::new(),
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: limbs.into_iter().map(none).collect() },
        })
        .collect()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    SleepingInteract,
    SleepingTalk,
    SeeingCojiro,
    OddMushroomChoice,
    OddMushroomYes,
    OddMushroomNo,
    GivingOddMushroom,
    SittingAwake,
    SittingAwakeTalk,
}

pub struct EnHs {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    model: Model,
    pub action: Action,
    pub collider: ColliderCylinder,
    pub head_rot: [i16; 3],
    pub torso_rot: [i16; 3],
    /// `trackingFlags & ENHS_TRACKING_PLAYER`.
    pub tracking_player: bool,
    pub cojiro_sfx_timer: i16,
}

impl EnHs {
    /// `EnHs_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::Circle, 36.0);
        let Some(model) = Model::load(play, PROFILE.name, (OBJECT, SKEL), &[SITTING, PLEADING, REACHING].map(|a| (OBJECT, a))) else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        actor.col_chk_info.mass = MASS_IMMOVABLE;
        actor.scale = Vec3::splat(0.01);
        actor.params = play.save.adult as i16;
        if play.save.adult && play.save.get_item_get_inf(ITEMGETINF_30) {
            actor.kill();
        }
        actor.target_mode = ATTENTION_RANGE_6;
        Box::new(EnHs {
            actor,
            skel: SkelAnimeStd::init_flex(model.skeleton.limbs.len(), Some(model.anim(SITTING))),
            model,
            action: Action::SleepingInteract,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            head_rot: [0; 3],
            torso_rot: [0; 3],
            tracking_player: false,
            cojiro_sfx_timer: 0,
        })
    }

    /// `Animation_Change(&skelAnime, anim, 1, 0, last, ANIMMODE_LOOP, 8)`.
    fn change(&mut self, name: &str) {
        let anim = self.model.anim(name);
        let last = anim.last_frame();
        self.skel.change(anim, 1.0, 0.0, last, ANIMMODE_LOOP, 8.0);
    }

    /// Link within 0x2150 of his front and 100 of him.
    fn player_in_front(&self) -> bool {
        let yaw = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        (yaw as i32).abs() <= 0x2150 && self.actor.xz_dist_to_player < 100.0
    }

    /// `EnHs_SleepingInteract`.
    fn sleeping_interact(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            if get_player_exchange_item_id(play) == EXCH_ITEM_COJIRO {
                set_player_text(play, 0x10B2);
                self.action = Action::SeeingCojiro;
                self.change(REACHING);
                self.cojiro_sfx_timer = 40;
                play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
            } else {
                set_player_text(play, 0x10B1);
                self.action = Action::SleepingTalk;
            }
        } else {
            self.actor.text_id = 0x10B1;
            if self.player_in_front() {
                let a = self.actor.clone();
                offer_talk_exchange(play, &a, 100.0, EXCH_ITEM_COJIRO);
            }
        }
    }

    /// `EnHs_SeeingCojiro`.
    fn seeing_cojiro(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_EVENT && play.message_should_advance() {
            play.continue_textbox(0x10B3);
            self.action = Action::OddMushroomChoice;
            self.change(PLEADING);
        }
        if self.cojiro_sfx_timer > 0 {
            self.cojiro_sfx_timer -= 1;
            if self.cojiro_sfx_timer == 0
                && let Some(p) = play.player
            {
                player_play_sfx(play, p, NA_SE_EV_CHICKEN_CRY_M);
            }
        }
        self.tracking_player = true;
    }

    fn offer_mushroom(&self, play: &mut PlayState) {
        offer_get_item_range(play, &self.actor, GI_ODD_MUSHROOM, 10000.0, 50.0);
    }

    /// `EnHs_OddMushroomChoice`.
    fn odd_mushroom_choice(&mut self, play: &mut PlayState) {
        if play.message_state() == TEXT_STATE_CHOICE && play.message_should_advance() {
            match play.msg_ctx.choice_index {
                0 => {
                    self.action = Action::OddMushroomYes;
                    self.offer_mushroom(play);
                }
                1 => {
                    play.continue_textbox(0x10B4);
                    self.action = Action::OddMushroomNo;
                }
                _ => {}
            }
            self.change(SITTING);
        }
        self.tracking_player = true;
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::SleepingInteract => self.sleeping_interact(play),
            Action::SleepingTalk | Action::OddMushroomNo => {
                if textbox_is_closing(play) {
                    self.action = Action::SleepingInteract;
                }
            }
            Action::SeeingCojiro => self.seeing_cojiro(play),
            Action::OddMushroomChoice => self.odd_mushroom_choice(play),
            Action::OddMushroomYes => {
                if actor_has_parent(&self.actor) {
                    self.actor.parent = None;
                    self.action = Action::GivingOddMushroom;
                } else {
                    self.offer_mushroom(play);
                }
                self.tracking_player = true;
            }
            Action::GivingOddMushroom => {
                if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
                    play.interface_set_sub_timer(180);
                    self.action = Action::SittingAwake;
                    play.save.clear_event_inf(EVENTINF_MARATHON_ACTIVE);
                }
                self.tracking_player = true;
            }
            // EnHs_SittingAwakeInteract(.., 0x10B6, EnHs_SittingAwakeTalk).
            Action::SittingAwake => {
                if process_talk_request(&mut self.actor) {
                    self.action = Action::SittingAwakeTalk;
                } else {
                    self.actor.text_id = 0x10B6;
                    if self.player_in_front() {
                        self.tracking_player = true;
                        let a = self.actor.clone();
                        offer_talk(play, &a, 100.0);
                    }
                }
            }
            Action::SittingAwakeTalk => {
                if textbox_is_closing(play) {
                    self.action = Action::SittingAwake;
                }
                self.tracking_player = true;
            }
        }
    }

    /// The pose with `EnHs_OverrideLimbDraw`'s head.
    fn pose(&self, joints: &[[i16; 3]], head: [i16; 2]) -> Vec<Mat4> {
        self.model.skeleton.pose_override(joints, |limb, _pos, rot| {
            if limb == HEAD_LIMB {
                rot[0] = rot[0].wrapping_add(head[1]);
                rot[2] = rot[2].wrapping_add(head[0]);
            }
            Mat4::IDENTITY
        })
    }
}

impl ActorImpl for EnHs {
    actor_base!();

    /// `EnHs_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        self.actor.move_forward();
        self.actor.update_bg_check_info(&play.col, 0.0, 0.0, 0.0, UPDBGCHECKINFO_FLAG_2);
        if self.skel.update() {
            self.skel.cur_frame = 0.0;
        }
        self.run_action(play);
        if self.tracking_player {
            let focus = self.actor.focus_pos;
            actor_track_player(play, &mut self.actor, &mut self.head_rot, &mut self.torso_rot, focus);
            self.tracking_player = false;
        } else {
            smooth_step_to_s(&mut self.head_rot[0], 12800, 6, 6200, 100);
            smooth_step_to_s(&mut self.head_rot[1], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.torso_rot[0], 0, 6, 6200, 100);
            smooth_step_to_s(&mut self.torso_rot[1], 0, 6, 6200, 100);
        }
    }

    /// `EnHs_PostLimbDraw`, limb 9: the focus.
    fn draw_update(&mut self, _play: &mut PlayState) {
        let bones = self.pose(&self.skel.joint_table, [self.head_rot[0], self.head_rot[1]]);
        let m = actor_draw_matrix(&RenderState::of(&self.actor));
        self.actor.focus_pos = (m * bones[HEAD_LIMB - 1]).transform_point3(FOCUS_OFFSET);
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.angles = vec![self.head_rot[0], self.head_rot[1]];
        rs
    }

    /// `EnHs_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), &[x, y]) = (&rs.joints, rs.angles.as_slice()) else { return };
        let bones = self.pose(&joints.rot, [x, y]);
        let mesh = MeshKey::named(keys::bake(&bake_name((PARAMS.get(self.actor.params) == 1) as usize)));
        out.opa.push(DrawCmd { mesh, transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
