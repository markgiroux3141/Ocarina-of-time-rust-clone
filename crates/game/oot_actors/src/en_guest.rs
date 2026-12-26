//! `En_Guest` (`ovl_En_Guest/z_en_guest.c`): the bearded man in the Happy Mask Shop, wondering when it
//! opens (0x700D); gone once the guard has Zelda's letter (INFTABLE_76). He waits for
//! `object_os_anime`, his animation's.
//!
//! Drawn as `EnGuest_Draw` does: `gHylianMan2Skel` with the bearded head, his clothes' colours on
//! segments 8 and 9, the eyes on segment 10; the head and torso turned to Link, the body swaying.
//!
//! Params: none read.
//! Flags: reads INFTABLE_76 (the guard has the letter: gone).

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind, ObjectNeed, TextLine};
use oot_game::collision_check::*;
use oot_game::inf_table;
use oot_game::message::TEXT_STATE_DONE;
use oot_game::npc::{NpcTrack, actor_update_fidget_tables, offer_talk, process_talk_request, track_point};
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::skelanime_std::*;

use crate::bg_gate_shutter::INFTABLE_76;
use crate::bg_mori::{actor_base, player_pos};
use crate::npc_util::*;

/// `ACTOR_EN_GUEST` (`actor_table.h`: 0x01A4).
pub const ACTOR_EN_GUEST: i16 = 0x01A4;
pub const OBJECT: &str = "object_boj";
/// `OBJECT_OS_ANIME` (`object_table.h`: 0x00C5).
const OBJECT_OS_ANIME: i16 = 0x00C5;

/// `En_Guest_Profile`: no draw until his animation's object is in.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_GUEST,
    name: "En_Guest",
    category: ACTORCAT_NPC,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY | ACTOR_FLAG_UPDATE_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// Read by nothing; placed as 0xFFFF.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Guest's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[FlagUse::new(inf_table!(INFTABLE_76)).reads().note("the guard has the letter, the shop is open: he's gone")],
    todo: false,
    objects: &[ObjectNeed::new("object_os_anime").note("his animation: without it he waits unseen")],
    texts: &[TextLine::new(0x700D).note("when will this strange shop open?")],
};

/// `sCylinderInit` (`ColliderCylinderInitType1`).
const CYLINDER_INIT: ColliderCylinderInit = push_cylinder(10, 60, OC2_TYPE_1);

const SKEL: &str = "gHylianMan2Skel";
const ANIM: &str = "gObjOsAnim_42AC";
/// `EnGuest_Draw`'s `D_80A50BA4`.
const EYES: [&str; 3] = ["gHylianMan2MustachedEyeOpenTex", "gHylianMan2MustachedEyeHalfTex", "gHylianMan2MustachedEyeClosedTex"];
/// `FIDGET_AMPLITUDE`; the limbs `EnGuest_OverrideLimbDraw` turns (1-based).
const FIDGET_AMPLITUDE: f32 = 200.0;
const TORSO_LIMB: usize = 8;
const HEAD_LIMB: usize = 15;
const FIDGET_LIMBS: [usize; 3] = [8, 9, 12];
/// `NPC_TRACKING_HEAD_AND_TORSO`.
const NPC_TRACKING_HEAD_AND_TORSO: i16 = 2;

/// His mesh with an eye.
pub fn bake_name(eye: usize) -> String {
    format!("En_Guest/eye{eye}")
}

/// The meshes `EnGuest_Draw` draws. `func_80A50708`: a `gDPSetEnvColor`.
pub fn bakes() -> Vec<MeshBake> {
    let env = |c: [u8; 4]| BakeSegment::Commands(vec![(0xFB00_0000, u32::from_be_bytes(c))]);
    (0..EYES.len())
        .map(|i| MeshBake {
            name: bake_name(i),
            object: OBJECT.into(),
            segments: vec![
                (0x08, env([0xFF, 0xFF, 0xFF, 0xFF])),
                (0x09, env([0xA0, 0x3C, 0xDC, 0xFF])),
                (0x0A, BakeSegment::Texture { file: OBJECT.into(), symbol: EYES[i].into() }),
            ],
            prelude: Vec::new(),
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: vec![LimbOverride { limb: (HEAD_LIMB - 1) as u8, file: OBJECT.into(), symbol: "gHylianMan2BeardedHeadDL".into() }] },
        })
        .collect()
}

pub struct EnGuest {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    model: Model,
    /// `actionFunc`: `func_80A5057C`, talking, or `func_80A50518`, offering to.
    pub talking: bool,
    pub collider: ColliderCylinder,
    pub interact_info: NpcTrack,
    pub fidget_table_y: [i16; 16],
    pub fidget_table_z: [i16; 16],
    os_anime_object_slot: Option<usize>,
    /// `actor.draw` and `func_80A505CC`: his object in, he's there.
    pub ready: bool,
    /// `unk_30D`, `unk_30E`, `unk_2CA`: blinking, the eye, the frames to the next.
    pub blinking: bool,
    pub eye: u8,
    pub blink_timer: i16,
}

impl EnGuest {
    /// `EnGuest_Init` (without `object_os_anime` in a slot the C stops with an `ASSERT`: here he
    /// waits).
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let model = Model::load(play, PROFILE.name, (OBJECT, SKEL), &[("object_os_anime", ANIM)]);
        let (Some(model), false) = (model, play.save.get_inf_table(INFTABLE_76)) else {
            actor.kill();
            return oot_game::spawn::Placeholder::init(actor, play);
        };
        Box::new(EnGuest {
            actor,
            skel: SkelAnimeStd::init_flex(model.skeleton.limbs.len(), None),
            model,
            talking: false,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
            interact_info: NpcTrack::default(),
            fidget_table_y: [0; 16],
            fidget_table_z: [0; 16],
            os_anime_object_slot: play.object_ctx.get_index(OBJECT_OS_ANIME),
            ready: false,
            blinking: false,
            eye: 0,
            blink_timer: 0,
        })
    }

    /// `func_80A5046C`: the blink.
    fn update_blink(&mut self, play: &mut PlayState) {
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
        } else if !self.blinking {
            self.blinking = true;
        } else {
            self.eye += 1;
            if self.eye >= 3 {
                self.eye = 0;
                self.blinking = false;
                self.blink_timer = play.rand.zero_float(60.0) as i16 + 20;
            } else {
                self.blink_timer = 1;
            }
        }
    }

    /// The pose with `EnGuest_OverrideLimbDraw`'s turns and sway.
    fn pose(&self, joints: &[[i16; 3]], a: &[i16]) -> Vec<Mat4> {
        let r = |b: i16| (b as f32 / 32768.0) * std::f32::consts::PI;
        self.model.skeleton.pose_override(joints, |limb, _pos, rot| {
            let mut pre = Mat4::IDENTITY;
            if limb == HEAD_LIMB {
                let at = |x| Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
                pre = at(1400.0) * Mat4::from_rotation_x(r(a[1])) * Mat4::from_rotation_z(r(a[0])) * at(-1400.0);
            }
            if limb == TORSO_LIMB {
                pre = Mat4::from_rotation_x(r(a[3].wrapping_neg())) * Mat4::from_rotation_z(r(a[2]));
            }
            if let Some(i) = FIDGET_LIMBS.iter().position(|&l| l == limb) {
                rot[1] = (rot[1] as f32 + sin_s(a[4 + i * 2]) * FIDGET_AMPLITUDE) as i32 as i16;
                rot[2] = (rot[2] as f32 + cos_s(a[5 + i * 2]) * FIDGET_AMPLITUDE) as i32 as i16;
            }
            pre
        })
    }
}

impl ActorImpl for EnGuest {
    actor_base!();

    /// `EnGuest_Update` until his object's in, then `func_80A505CC`.
    fn update(&mut self, play: &mut PlayState) {
        if !self.ready {
            if self.os_anime_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
                self.actor.flags &= !ACTOR_FLAG_UPDATE_CULLING_DISABLED;
                // sInitChain.
                self.actor.target_mode = ATTENTION_RANGE_6;
                self.actor.target_arrow_offset = 500.0;
                let anim = self.model.anim(ANIM);
                let last = anim.last_frame();
                self.skel.change(anim, 1.0, 0.0, last, ANIMMODE_LOOP, 0.0);
                self.ready = true;
                self.actor.set_focus(60.0);
                self.actor.text_id = 0x700D;
            }
            return;
        }
        self.update_blink(play);
        if self.talking {
            // func_80A5057C.
            if play.message_state() == TEXT_STATE_DONE && play.message_should_advance() {
                self.talking = false;
            }
        } else if process_talk_request(&mut self.actor) {
            // func_80A50518.
            self.talking = true;
        } else if self.actor.xz_dist_to_player < 100.0 {
            let a = self.actor.clone();
            offer_talk(play, &a, 100.0);
        }
        self.interact_info.target = player_pos(play);
        self.interact_info.eye_height = if play.save.adult { 10.0 } else { 20.0 };
        track_point(play, &mut self.actor, &mut self.interact_info, 6, NPC_TRACKING_HEAD_AND_TORSO);
        actor_update_fidget_tables(play, &mut self.fidget_table_y, &mut self.fidget_table_z, 16);
        self.skel.update();
        self.actor.set_focus(60.0);
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.switches = vec![self.ready as u32, self.eye as u32];
        let t = &self.interact_info;
        rs.angles = vec![t.head[0], t.head[1], t.torso[0], t.torso[1]];
        rs.angles.extend(FIDGET_LIMBS.iter().flat_map(|&l| [self.fidget_table_y[l], self.fidget_table_z[l]]));
        rs
    }

    /// `EnGuest_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let Some(joints) = rs.joints.as_ref().filter(|_| rs.switches[0] != 0) else { return };
        let bones = self.pose(&joints.rot, &rs.angles);
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&bake_name(rs.switches[1] as usize))), transform: actor_draw_matrix(rs), bones, params: Default::default() });
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
