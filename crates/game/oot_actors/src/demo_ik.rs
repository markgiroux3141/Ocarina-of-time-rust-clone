//! `Demo_Ik` (`ovl_Demo_Ik/z_demo_ik.c`): the pieces of Nabooru's armour in the scene of her defeat
//! (`gSpiritBossNabooruKnuckleDefeatCs`).
//!
//! - **Params 0 to 2** (`z_demo_ik_inArmer.c`): a chest plate, a shoulder plate's lower half and an upper one, falling to
//!   the floor by cue channels 5, 6 and 7: cue 2 stands it at the cue's start, 3 drops it (its
//!   animation, its root's motion moving it, a clank at frame 5, 10 or 9), 4 takes it away; while its cue is 5 it
//!   burns off in blue flames.
//! - **Params 3 to 6** (`z_demo_ik_inFace.c`): the helmet's two halves, the chest and the back, on her till
//!   frame 30 of their own animation (hers has lost them then), by channel 4, `En_Ik`'s own.
//!
//! The whole overlay is ported. Each is a skeleton of one limb, a bake after `En_Ik`'s colours for
//! Nabooru (`en_ik::color_segments`); the marks on it `En_Ik`'s translucent lists.
//!
//! `@bug (game)` kept, to no effect: params 0 to 2 draw flex skeletons as normal ones.
//!
//! Placed by the original in the Spirit Temple's boss scene (`jyasinboss` room 1), one of each.
//!
//! Params: whole, 0 to 6: the piece.
//! Flags: none.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, MeshKey};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIM_FLAG_UPDATE_XZ, ANIMMODE_ONCE, Anim, SkelAnimeStd};

use crate::en_ik::{BACK_MARKING_DL, CHEST_MARKING_DL, IK_TYPE_NABOORU, LEFT_PAULDRON_MARKING_DL, NA_SE_EN_IRONNACK_ARMOR_OFF_DEMO, OBJECT, color_segments, get_cue, marking_bake, marking_bake_name, set_start_pos_rot_from_cue};

/// `ACTOR_DEMO_IK` (`actor_table.h`: 0x0114).
pub const ACTOR_DEMO_IK: i16 = 0x0114;

/// `Demo_Ik_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_DEMO_IK, name: "Demo_Ik", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `this->actor.params`.
pub const PIECE: Field = Field::whole(
    "params",
    Kind::Named(&[
        (0, "the chest plate, falling (channel 5)"),
        (1, "a lower shoulder plate, falling (channel 6)"),
        (2, "an upper shoulder plate, falling (channel 7)"),
        (3, "the helmet's left half, coming off"),
        (4, "the helmet's right half, coming off"),
        (5, "the chest plate, coming off"),
        (6, "the back plate, coming off"),
    ]),
    "which piece of the armour",
);

/// Demo_Ik's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PIECE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `NA_SE_EN_IRONNACK_ARMOR_LAND1_DEMO`, `_LAND2_DEMO`, `_LAND3_DEMO` (`enemybank_table.h`).
pub const NA_SE_EN_IRONNACK_ARMOR_LAND1_DEMO: u16 = 0x392D;
pub const NA_SE_EN_IRONNACK_ARMOR_LAND2_DEMO: u16 = 0x392E;
pub const NA_SE_EN_IRONNACK_ARMOR_LAND3_DEMO: u16 = 0x392F;

/// Each piece's skeleton, animation, shadow (`DemoIk_Type1Init`) and translucent mark
/// (`DemoIk_Type1PostLimbDraw`, `DemoIk_Type2PostLimbDraw`).
const PIECES: [(&str, &str, f32, Option<&str>); 7] = [
    ("object_ik_Skel_000C90", "object_ik_Anim_000C6C", 30.0, Some(CHEST_MARKING_DL)),
    ("object_ik_Skel_000660", "object_ik_Anim_000634", 10.0, None),
    ("object_ik_Skel_000380", "object_ik_Anim_00035C", 20.0, Some(LEFT_PAULDRON_MARKING_DL)),
    ("object_ik_Skel_01EB40", "object_ik_Anim_01EB14", 0.0, Some(HELMET_LEFT_MARKING_DL)),
    ("object_ik_Skel_01EE60", "object_ik_Anim_01EE34", 0.0, Some(HELMET_RIGHT_MARKING_DL)),
    ("object_ik_Skel_000F30", "object_ik_Anim_000F0C", 0.0, Some(CHEST_MARKING_DL)),
    ("object_ik_Skel_000900", "object_ik_Anim_0008DC", 0.0, Some(BACK_MARKING_DL)),
];
const HELMET_LEFT_MARKING_DL: &str = "object_ik_DL_017028";
const HELMET_RIGHT_MARKING_DL: &str = "object_ik_DL_017170";

/// `deadDbOffsets`: the flames' places about a piece, by cue channel from `startIndex` to `endIndex`.
const DEAD_DB_OFFSETS: [Vec3; 11] = [
    Vec3::new(-14.0, 5.0, 5.0),
    Vec3::new(-20.0, 12.0, 0.0),
    Vec3::new(-5.0, 10.0, -1.0),
    Vec3::new(-10.0, 8.0, 14.0),
    Vec3::new(-3.0, 10.0, 7.0),
    Vec3::new(-10.0, 11.0, 0.0),
    Vec3::new(9.0, 10.0, -8.0),
    Vec3::new(4.0, 10.0, 3.0),
    Vec3::new(-6.0, 13.0, -5.0),
    Vec3::new(1.0, 9.0, 3.0),
    Vec3::new(-10.0, 9.0, 1.0),
];

/// A piece's mesh.
pub fn bake_name(piece: usize) -> String {
    format!("Demo_Ik/{piece}")
}

/// The meshes `DemoIk_Type1Draw` and `DemoIk_Type2Draw` draw (`En_Ik` has the marks they share).
pub fn bakes() -> Vec<MeshBake> {
    let mut v: Vec<MeshBake> = PIECES
        .iter()
        .enumerate()
        .map(|(i, (skel, ..))| MeshBake {
            name: bake_name(i),
            object: OBJECT.into(),
            segments: color_segments(IK_TYPE_NABOORU as usize),
            prelude: Vec::new(),
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: (*skel).into(), limbs: Vec::new() },
        })
        .collect();
    v.extend([HELMET_LEFT_MARKING_DL, HELMET_RIGHT_MARKING_DL].map(marking_bake));
    v
}

/// `actionMode` (`sActionFuncs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Type1Action0,
    Type1Action1,
    Type1Action2,
    Type2Action0,
    Type2Action1,
    Type2Action2,
}

pub struct DemoIk {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Arc<Skeleton>,
    pub action_mode: Action,
    /// `drawMode`: 0 nothing (else `DemoIk_Type1Draw` or `_Type2Draw`, its type's).
    pub drawn: bool,
    pub cue_id: u32,
    /// Root motion queued this frame (`AnimTaskQueue_AddActorMovement`).
    movement_queued: bool,
}

impl DemoIk {
    /// The piece: params over 6 are the last (the C's `default`s).
    fn piece(&self) -> usize {
        let p = PIECE.get(self.actor.params);
        if (0..PIECES.len() as i16).contains(&p) { p as usize } else { PIECES.len() - 1 }
    }

    fn is_type1(&self) -> bool {
        self.piece() < 3
    }

    /// `DemoIk_Init` (`DemoIk_Type1Init`, `DemoIk_Type2Init`).
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let p = PIECE.get(actor.params);
        let (skel, anim, shadow, _) = PIECES[if (0..PIECES.len() as i16).contains(&p) { p as usize } else { PIECES.len() - 1 }];
        let loaded = play
            .assets
            .clone()
            .and_then(|a| (|| -> anyhow::Result<(Arc<Skeleton>, Anim)> { Ok((a.skeleton(OBJECT, skel)?, a.animation(OBJECT, anim)?)) })().map_err(|e| log::error!("Demo_Ik: {e:#}")).ok());
        let Some((skeleton, anim)) = loaded else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        let mut skel = SkelAnimeStd::init_flex(skeleton.limbs.len(), None);
        let last = anim.last_frame();
        skel.change(anim, 1.0, 0.0, last, ANIMMODE_ONCE, 0.0);
        let mut this = DemoIk { actor, skel, skeleton, action_mode: Action::Type1Action0, drawn: false, cue_id: 0, movement_queued: false };
        if this.is_type1() {
            this.actor.shape_init(0.0, ShadowDraw::Circle, shadow);
        } else {
            this.action_mode = Action::Type2Action0;
        }
        Box::new(this)
    }

    /// `DemoIk_GetCueChannel`: params 0 to 2 their own, the others `En_Ik`'s.
    pub fn cue_channel(&self) -> usize {
        match self.piece() {
            0 => 5,
            1 => 6,
            2 => 7,
            _ => 4,
        }
    }

    /// `DemoIk_BgCheck`.
    fn bg_check(&mut self, play: &PlayState) {
        self.actor.update_bg_check_info(&play.col, 75.0, 30.0, 30.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
    }

    /// `DemoIk_Type1PlaySfx`, `DemoIk_Type2PlaySfx`.
    fn play_sfx(&self, play: &mut PlayState) {
        let (frame, id) = match self.piece() {
            0 => (5.0, NA_SE_EN_IRONNACK_ARMOR_LAND1_DEMO),
            1 => (10.0, NA_SE_EN_IRONNACK_ARMOR_LAND3_DEMO),
            2 => (9.0, NA_SE_EN_IRONNACK_ARMOR_LAND2_DEMO),
            3 => (33.0, NA_SE_EN_IRONNACK_ARMOR_OFF_DEMO),
            5 => (44.0, NA_SE_EN_IRONNACK_ARMOR_OFF_DEMO),
            _ => return,
        };
        if self.skel.on_frame(frame) {
            audio_play_actor_sfx2(play, id);
        }
    }

    /// `DemoIk_SpawnDeadDb`.
    fn spawn_dead_db(&self, play: &mut PlayState) {
        let cue_channel = self.cue_channel();
        if get_cue(play, cue_channel).is_some_and(|c| c.action == 5) {
            let offsets = match cue_channel {
                5 => 0..4,
                7 => 4..8,
                _ => 8..11,
            };
            for &offset in &DEAD_DB_OFFSETS[offsets] {
                let pos = self.actor.world_pos + offset;
                play.with_ss(|s| s.dead_db_spawn(pos, Vec3::ZERO, Vec3::ZERO, 10, 7, [255, 255, 255, 255], [0, 0, 255], 1, 9, 1));
            }
        }
    }

    /// The mode and draw a cue sets, the animation from its start.
    fn set_mode(&mut self, action_mode: Action) {
        self.action_mode = action_mode;
        self.drawn = true;
        self.skel.cur_frame = 0.0;
        if self.is_type1() {
            self.actor.shape_shadow_alpha = 255;
        }
    }

    /// `func_809839D0` (params 0 to 2).
    fn func_809839d0(&mut self, play: &mut PlayState) {
        let cue_channel = self.cue_channel();
        let Some(cue) = get_cue(play, cue_channel) else { return };
        let next = cue.action as u32;
        if next == self.cue_id {
            return;
        }
        match next {
            // func_8098393C.
            1 => {
                self.action_mode = Action::Type1Action0;
                self.drawn = false;
                self.actor.shape_shadow_alpha = 0;
            }
            // func_8098394C, with DemoIk_EndMove.
            2 => {
                self.skel.movement_flags &= !ANIM_FLAG_UPDATE_XZ;
                set_start_pos_rot_from_cue(&mut self.actor, play, cue_channel);
                self.set_mode(Action::Type1Action1);
            }
            // func_809839AC.
            3 => self.set_mode(Action::Type1Action2),
            4 => self.actor.kill(),
            5 | 6 => {}
            _ => log::error!("Demo_Ik_Check_DemoMode: There is no such action!!!!!!!! ({next})"),
        }
        self.cue_id = next;
    }

    /// `func_80984048` (params 3 to 6).
    fn func_80984048(&mut self, play: &mut PlayState) {
        let Some(cue) = get_cue(play, 4) else { return };
        let next = cue.action as u32;
        if next == self.cue_id {
            return;
        }
        match next {
            // func_80983FDC.
            1 => {
                self.action_mode = Action::Type2Action0;
                self.drawn = false;
            }
            // func_80983FEC.
            5 => {
                set_start_pos_rot_from_cue(&mut self.actor, play, 4);
                self.set_mode(Action::Type2Action1);
            }
            // func_8098402C.
            6 => self.set_mode(Action::Type2Action2),
            7 => self.actor.kill(),
            _ => log::debug!("Demo_Ik_inFace_Check_DemoMode: There is no such action!!!!!!!! ({next})"),
        }
        self.cue_id = next;
    }

    /// Whether its lists are drawn (`DemoIk_Type2OverrideLimbDraw`: params 3 to 6 from frame 30).
    pub fn visible(&self) -> bool {
        self.drawn && (self.is_type1() || self.skel.cur_frame >= 30.0)
    }
}

impl ActorImpl for DemoIk {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `DemoIk_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action_mode {
            Action::Type1Action0 => self.func_809839d0(play),
            Action::Type1Action1 => {
                self.bg_check(play);
                self.func_809839d0(play);
            }
            Action::Type1Action2 => {
                self.skel.update();
                self.play_sfx(play);
                // DemoIk_SetMove.
                self.skel.movement_flags |= ANIM_FLAG_UPDATE_XZ;
                self.movement_queued = true;
                self.bg_check(play);
                self.spawn_dead_db(play);
                self.func_809839d0(play);
            }
            Action::Type2Action0 | Action::Type2Action1 => self.func_80984048(play),
            Action::Type2Action2 => {
                self.skel.update();
                self.play_sfx(play);
                self.func_80984048(play);
            }
        }
    }

    /// `AnimTask_ActorMovement` for its queued move: its root's motion, at its scale.
    fn animation_update(&mut self) {
        if !std::mem::take(&mut self.movement_queued) {
            return;
        }
        let diff = self.skel.update_translation(self.actor.shape_rot.y);
        self.actor.world_pos += diff * self.actor.scale;
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.switches = vec![self.visible() as u32];
        rs
    }

    /// `DemoIk_Type1Draw`, `DemoIk_Type2Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = &rs.joints else { return };
        if rs.switches.first() != Some(&1) {
            return;
        }
        let m = actor_draw_matrix(rs);
        let bones = self.skeleton.pose_override(&joints.rot, |_, _, _| Mat4::IDENTITY);
        if let (Some(symbol), Some(limb)) = (PIECES[self.piece()].3, bones.first()) {
            out.xlu.push(DrawCmd::new(MeshKey::named(keys::bake(&marking_bake_name(symbol))), m * *limb));
        }
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(self.piece()))), transform: m, bones, params: Default::default() });
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
