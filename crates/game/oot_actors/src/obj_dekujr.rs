//! `Obj_Dekujr` (`ovl_Obj_Dekujr/z_obj_dekujr.c`): the Deku Tree Sprout, of `object_dekujr`.
//!
//! In Kokiri Forest once Link has the Forest Medallion: an adult's (`gSaveContext.save.cutsceneIndex`
//! under 0xFFF0; a child's is gone) stands and talks; in a cutscene (`gKokiriForestDekuSproutPart1Cs`
//! and the credits') it follows the cue on channel 1 (`ObjDekujr_ComeUp`): put at the cue's start the
//! first time, then moved from its start to its end by a velocity of the whole over the cue's frames,
//! `NA_SE_EV_COME_UP_DEKU_JR` on the script's frame 351. The script over, it talks.
//!
//! Talking (`func_80037D98` and its helpers, `z_actor.c`, for the text group 15): offered on screen,
//! with Link in front (0x4300 each side) and within 160 (or locked on), at 80 or by its cylinder: its
//! story, 0x1062, which sets `INFTABLE_66` as it closes; 0x1066 from then on. (`func_800374E0` answers a
//! choice in 0x1062 with 0x1063 or 0x1064, but the message has none.)
//!
//! Drawn as its body, opaque (`object_dekujr_DL_0030D0`), then its face and shadow, translucent
//! (`object_dekujr_DL_0032D8`), scrolling by `play->state.frames`.
//!
//! The whole overlay is ported.
//!
//! The original's: Kokiri Forest's layers 3, 10, 12 and 13.
//!
//! Params: none read (placed 0x1E00).
//! Flags: reads INFTABLE_66 (0x1066 instead of 0x1062) and sets it; reads EVENTCHKINF_5C (0x1078);
//! the Forest Medallion.

use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_FRIENDLY, Actor};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::collision_check::*;
use oot_game::cutscene::CS_STATE_IDLE;
use oot_game::item::QUEST_MEDALLION_FOREST;
use oot_game::message::{MSGMODE_TEXT_CLOSING, TEXT_STATE_CHOICE, TEXT_STATE_CLOSING, TEXT_STATE_EVENT};
use oot_game::npc::{offer_talk, offer_talk_default, process_talk_request};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::actor_base;

/// `ACTOR_OBJ_DEKUJR` (`actor_table.h`: 0x00D3).
pub const ACTOR_OBJ_DEKUJR: i16 = 0x00D3;
pub const OBJECT: &str = "object_dekujr";
/// `NA_SE_EV_COME_UP_DEKU_JR` (`environmentbank_table.h`: 0x28BF).
pub const NA_SE_EV_COME_UP_DEKU_JR: u16 = 0x28BF;
/// `NA_SE_SY_CANCEL` (`systembank_table.h`: 0x480A).
pub const NA_SE_SY_CANCEL: u16 = 0x480A;
/// `EVENTCHKINF_5C`, `INFTABLE_66` (`save.h`).
const EVENTCHKINF_5C: u16 = 0x5C;
const INFTABLE_66: u16 = 0x66;
/// `CS_INDEX_0` (`save.h`).
const CS_INDEX_0: u16 = 0xFFF0;
const BAKE_BODY: &str = "Obj_Dekujr/body";
const BAKE_FACE: &str = "Obj_Dekujr/face";
const SEG_SCROLL: u8 = 0x08;

/// `Obj_Dekujr_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_OBJ_DEKUJR, name: "Obj_Dekujr", category: ACTORCAT_NPC, flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY, object: OBJECT, schema: &SCHEMA };

/// The placements' 0x1E00: never read.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "placed 0x1E00, never read");

/// Obj_Dekujr's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[
        FlagUse::new(Flag::Other("the Forest Medallion")).reads().note("gone without it"),
        FlagUse::new(Flag::InfTable("INFTABLE_66", INFTABLE_66)).reads().sets().note("0x1062 read: 0x1066 from then on"),
        FlagUse::new(Flag::EventChkInf("EVENTCHKINF_5C", EVENTCHKINF_5C)).reads().note("0x1078 from then on"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x1062).cond("before INFTABLE_66"),
        TextLine::new(0x1063).cond("0x1062's first answer, which the message doesn't offer"),
        TextLine::new(0x1064).cond("0x1062's second answer, which the message doesn't offer"),
        TextLine::new(0x1066).cond("INFTABLE_66 set"),
        TextLine::new(0x1078).cond("EVENTCHKINF_5C set"),
    ],
};

/// `sCylinderInit`.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_NONE, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_NONE, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK2,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xFFCF_FFFF, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 60, height: 80, y_shift: 0, pos: [0, 0, 0] },
};

pub struct ObjDekujr {
    pub actor: Actor,
    pub collider: ColliderCylinder,
    /// Following the cutscene's cue.
    pub unk_19b: u8,
    /// 0: the cue's start not taken yet; 1: taken; 2: no cutscene.
    pub unk_19c: u8,
    /// Talking.
    pub unk_1a0: i32,
}

fn face_scroll(frames: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, frames % 128, 0, 32, 32, 1, frames % 128, 0, 32, 32)
}

pub fn bakes() -> Vec<MeshBake> {
    let bake = |name: &str, dl: &str, segments| MeshBake { name: name.into(), object: OBJECT.into(), segments, prelude: vec![], body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]) };
    vec![bake(BAKE_BODY, "object_dekujr_DL_0030D0", vec![]), bake(BAKE_FACE, "object_dekujr_DL_0032D8", vec![(SEG_SCROLL, BakeSegment::Dynamic(face_scroll(0)))])]
}

/// `func_80035BFC(play, 15)` (`z_actor.c`): the Sprout's text.
pub fn text_id(play: &PlayState) -> u16 {
    if play.save.get_event_chk_inf(EVENTCHKINF_5C) {
        0x1078
    } else if play.save.get_inf_table(INFTABLE_66) {
        0x1066
    } else {
        0x1062
    }
}

impl ObjDekujr {
    /// `ObjDekujr_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = ObjDekujr { actor, collider: ColliderCylinder::new(&CYLINDER_INIT), unk_19b: 1, unk_19c: 0, unk_1a0: 0 };
        if play.save.cutscene_index < CS_INDEX_0 {
            if !play.save.adult {
                this.actor.kill();
                return Box::new(this);
            }
            this.unk_19c = 2;
            this.unk_19b = 0;
        }
        if !play.save.check_quest_item(QUEST_MEDALLION_FOREST) {
            this.actor.kill();
            return Box::new(this);
        }
        this.actor.shape_init(0.0, oot_game::shadow::ShadowDraw::None, 0.0);
        this.actor.col_chk_info.mass = MASS_IMMOVABLE;
        this.actor.text_id = text_id(play);
        this.actor.scale = Vec3::splat(0.4);
        Box::new(this)
    }

    /// `ObjDekujr_ComeUp`.
    fn come_up(&mut self, play: &mut PlayState) {
        if play.cs_ctx.state == CS_STATE_IDLE {
            self.unk_19c = 2;
            self.unk_19b = 0;
            return;
        }
        let cur_frame = play.cs_ctx.frames;
        if cur_frame == 351 {
            audio_play_actor_sfx2(play, NA_SE_EV_COME_UP_DEKU_JR);
        }
        let Some(cue) = play.cs_ctx.npc_actions[1] else { return };
        let (init_pos, final_pos) = (cue.start_pos.as_vec3(), cue.end_pos.as_vec3());
        if self.unk_19c == 0 {
            self.actor.world_pos = init_pos;
            self.unk_19c = 1;
        }
        self.actor.shape_rot.x = cue.rot[0];
        self.actor.shape_rot.y = cue.rot[1];
        self.actor.shape_rot.z = cue.rot[2];
        self.actor.velocity = Vec3::ZERO;
        if cue.end_frame as i32 >= cur_frame as i32 {
            let cue_duration = (cue.end_frame as i32 - cue.start_frame as i32) as f32;
            self.actor.velocity = (final_pos - init_pos) / cue_duration;
            self.actor.velocity.y += self.actor.gravity;
            self.actor.velocity.y = self.actor.velocity.y.max(self.actor.min_velocity_y);
        }
    }

    /// `func_80037CB8(play, actor, 15)`: true once the text is over. A choice (or an event's text)
    /// advanced: `func_800374E0`, 0x1062's answers continue the box (`func_80035B18`); any other
    /// text's closes it.
    fn func_80037cb8(&mut self, play: &mut PlayState) -> bool {
        match play.message_state() {
            TEXT_STATE_CLOSING => {
                // func_80037C5C, func_80036E50(.., 15).
                if self.actor.text_id == 0x1062 {
                    play.save.set_inf_table(INFTABLE_66);
                }
                true
            }
            TEXT_STATE_CHOICE | TEXT_STATE_EVENT if play.message_should_advance() => {
                if self.actor.text_id == 0x1062 {
                    let answer = match play.msg_ctx.choice_index {
                        0 => 0x1063,
                        1 => 0x1064,
                        _ => return false,
                    };
                    play.continue_textbox(answer);
                    self.actor.text_id = answer;
                    return false;
                }
                play.audio.play_sfx_centered(NA_SE_SY_CANCEL);
                play.msg_ctx.msg_mode = MSGMODE_TEXT_CLOSING;
                true
            }
            _ => false,
        }
    }

    /// `func_80037D98(play, actor, 15, &this->unk_1A0)`.
    fn func_80037d98(&mut self, play: &mut PlayState) {
        if process_talk_request(&mut self.actor) {
            self.unk_1a0 = 1;
            return;
        }
        if self.unk_1a0 == 1 {
            if self.func_80037cb8(play) {
                self.unk_1a0 = 0;
            }
            return;
        }
        let (x, y) = oot_game::target::actor_screen_pos(play.view_proj, &self.actor);
        if !(0..=320).contains(&x) || !(0..=240).contains(&y) {
            return;
        }
        let yaw = self.actor.yaw_towards_player.wrapping_sub(self.actor.shape_rot.y);
        if (yaw as i32).abs() >= 0x4300 {
            return;
        }
        let dist_sq = self.actor.xyz_dist_to_player_sq;
        if dist_sq > 160.0 * 160.0 && !self.actor.is_targeted {
            return;
        }
        let offered = if dist_sq <= 80.0 * 80.0 { offer_talk(play, &self.actor, 80.0) } else { offer_talk_default(play, &self.actor) };
        if offered {
            self.actor.text_id = text_id(play);
        }
    }
}

impl ActorImpl for ObjDekujr {
    actor_base!();

    /// `ObjDekujr_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.collider.update(&self.actor);
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        if play.save.cutscene_index >= CS_INDEX_0 && self.unk_19b == 0 {
            self.unk_19c = 0;
            self.unk_19b = 1;
        }
        if self.unk_19b == 1 {
            self.come_up(play);
            self.actor.world_pos += self.actor.velocity;
        } else {
            self.func_80037d98(play);
            self.actor.set_focus(40.0);
        }
    }

    /// `ObjDekujr_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let cmd = |bake: &str, params| DrawCmd { mesh: MeshKey::named(keys::bake(bake)), transform: actor_draw_matrix(rs), bones: Vec::new(), params };
        out.opa.push(cmd(BAKE_BODY, DrawParams::default()));
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &face_scroll(play.state_frames));
        out.xlu.push(cmd(BAKE_FACE, DrawParams { segments: Some(sv), ..Default::default() }));
    }
}
