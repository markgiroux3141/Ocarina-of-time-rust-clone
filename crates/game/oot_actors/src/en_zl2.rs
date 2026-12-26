//! `En_Zl2` (`ovl_En_Zl2/z_en_zl2.c`): Zelda, grown up, in the cutscenes, on channel 0's cues, by params.
//!
//! - **0 (and any other), the Temple of Time** (`func_80B50A04`, "inAgain"; the scene's layers 12 to 14,
//!   Sheik revealed and Zelda taken): not there (cue 1), standing (2), walking up (3), speaking of the
//!   legend (4 to 6), the Light Arrows given (7: `Demo_Effect` 0x17 80 over Link, `Item_Give`), the
//!   yellow light under her (15: `Door_Warp1` `WARP_YELLOW`), then the ground shaking (8 on): a cry (9),
//!   the purple crystal round her (10: `WARP_PURPLE_CRYSTAL`, her child, kept 26 below her), beating on
//!   it (11), failing (12), carried up in it (13) and fading out with it (14), Ganondorf laughing.
//! - **1, the ending** (`func_80B51948`, "inEnding"; Hyrule Field's layer 11, before the credits): before
//!   Link in the sky, then the ocarina asked for and played to send him home: 2, 16, 17, 18, 4, 20, and the light round Link (21: `Door_Warp1` `WARP_UNK_7`). From frame 900 the ocarina's in her
//!   hand (limb 10). All but the voices' sound banks muted (`Audio_SetSfxBanksMute(0x6F)`).
//! - **4, the castle's fall** (`func_80B51FA8`, "inRunning"; `ganon_demo`'s layer 4): running along her cue
//!   (2), stopping 8 frames after its end; gone past its end or at cue 14. The escape's timer stopped.
//!
//! While Link's right hand is `PLAYER_MODELTYPE_RH_FF` (his cue in the ending), she draws the ocarina in it.
//! Her model, hair and meshes are `En_Zl3`'s (`zelda2`); hers here is only how the hair's held
//! (`func_80B4EF64`). The whole overlay is ported but its prints.
//!
//! Params: `params` whole: as above.
//! Flags: none (it gives the Light Arrows; the cutscene's own is `EVENTCHKINF_C4`).

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_gfx::{DrawCmd, MeshKey};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor, BGCHECKFLAG_GROUND, UPDBGCHECKINFO_FLAG_0, UPDBGCHECKINFO_FLAG_2};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::{NA_SE_EN_GANON_LAUGH, NA_SE_EV_EARTHQUAKE, NA_SE_EV_GOTO_HEAVEN, NA_SE_PL_WALK_GROUND, NA_SE_VO_Z1_CRY_0, NA_SE_VO_Z1_PAIN, NA_SE_VO_Z1_SURPRISE, SFX_FLAG, SfxPos};
use oot_game::camera::f_atan2f;
use oot_game::cutscene::{CS_STATE_IDLE, CsCmdActorCue};
use oot_game::env::{lerp_weight, lerp_weight_accel_decel};
use oot_game::item::{ITEM_ARROW_LIGHT, item_give};
use oot_game::pack::{BakeBody, ForeignAnim, MeshBake, keys};
use oot_game::path::rad_to_binang_trunc;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::save::SUBTIMER_STATE_OFF;
use oot_game::shadow::ShadowDraw;
use oot_game::skelanime_std::{ANIMMODE_LOOP, ANIMMODE_ONCE, LimbDraw, SkelAnimeStd, draw_opa_pose};
use oot_game::surface::SurfaceType;
use oot_game::sys_matrix::MtxF;

use crate::bg_mori::{actor_base, player_pos};
use crate::boss_goma::ACTOR_DOOR_WARP1;
use crate::demo_effect::{ACTOR_DEMO_EFFECT, DEMO_EFFECT_LIGHTARROW};
use crate::door_warp1::{DoorWarp1, WARP_PURPLE_CRYSTAL, WARP_UNK_7, WARP_YELLOW};
use crate::player::Player;
use crate::zelda2::{self, HAIR_COUNT, Hair, HairRules, OBJECT, SKEL};

/// `ACTOR_EN_ZL2` (`actor_table.h`: 0x004D).
pub const ACTOR_EN_ZL2: i16 = 0x004D;
/// Her animations' object, and its id (`OBJECT_ZL2_ANIME1`, `object_table.h`: 0x014E).
const ANIM_OBJECT: &str = "object_zl2_anime1";
const OBJECT_ZL2_ANIME1: i16 = 0x014E;
/// `SURFACE_SFX_OFFSET_STONE` (`bgcheck.h`).
const SURFACE_SFX_OFFSET_STONE: u16 = 2;

/// `En_Zl2_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_ZL2, name: "En_Zl2", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `func_80B52114`.
pub const TYPE: Field = Field::whole(
    "params",
    Kind::Named(&[(0, "the Temple of Time: the Light Arrows (layers 12 to 14)"), (1, "the ending: Link sent home (Hyrule Field's layer 11)"), (4, "running as the castle falls (ganon_demo's layer 4)")]),
    "which cutscene's; any other is as 0",
);

/// En_Zl2's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE],
    flags: &[
        FlagUse::new(Flag::Other("the cutscene's cues, channel 0")).reads().note("all she does"),
        FlagUse::new(Flag::Other("Item_Give(ITEM_ARROW_LIGHT)")).sets().note("params 0, cue 7 (the Light Arrows shown, Demo_Effect 0x17, need object_gi_m_arrow: layer 14 has it)"),
    ],
    todo: false,
    objects: &[ObjectNeed::new(ANIM_OBJECT).note("her animations: she waits for it")],
    texts: &[],
};

/// `gZelda2OcarinaDL`.
pub const BAKE_OCARINA: &str = "En_Zl2/ocarina";
/// The limb `EnZl2_PostLimbDraw` tests (1-based): a hand.
const LIMB_HAND: usize = 10;

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake { name: BAKE_OCARINA.into(), object: OBJECT.into(), segments: vec![(zelda2::SEG_SETUP, zelda2::setup_opa())], prelude: Vec::new(), body: BakeBody::DLists(vec![(OBJECT.into(), "gZelda2OcarinaDL".into())]) }]
}

/// The animations she plays from `object_zl2_anime1`, by offset.
const ANIMS: [&str; 26] = [
    "0003BC", "000A50", "000EB0", "001010", "0013A0", "001670", "001B48", "0022D0", "002750", "002B14", "002F30", "00325C", "003538", "004900", "005F40", "006778", "007D0C", "0087B8", "0090D8",
    "009AD4", "00A15C", "00A79C", "00AAD4", "00AFE0", "00B224", "00B5FC",
];

fn anim_symbol(offset: &str) -> String {
    format!("gZelda2Anime1Anim_{offset}")
}

pub fn foreign_anims() -> Vec<ForeignAnim> {
    ANIMS.iter().map(|a| ForeignAnim { anim_file: ANIM_OBJECT.into(), anim: anim_symbol(a), skel_file: OBJECT.into(), skel: SKEL.into() }).collect()
}

pub struct EnZl2 {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    pub eye_tex_index: i16,
    pub blink_timer: i16,
    pub eye_tex_index_2: i16,
    pub mouth_tex_index: i16,
    /// `sActionFuncs`' index.
    pub action: i32,
    /// `sDrawFuncs`' index: 0 nothing, 1 opaque, 2 translucent.
    pub draw_config: i32,
    pub alpha: i32,
    /// The hair's speeds, its angles (three a piece), and her head's last.
    pub unk_1ac: [i16; 24],
    pub unk_1dc: [i16; 24],
    pub unk_20c: [i16; 24],
    /// The last cue done.
    pub cue_id: i32,
    /// The Light Arrows are given.
    pub unk_244: i32,
    /// The crystal's spawned.
    pub unk_248: i32,
    /// The hair has been drawn once.
    pub unk_24c: i32,
    /// The light's spawned.
    pub unk_250: i32,
    /// The ocarina's hers from frame 900.
    pub unk_254: i32,
    /// The last frame of 0x22D0.
    pub unk_278: f32,
    /// Her eyes' closing and opening, counted.
    pub unk_27c: f32,
    /// `EnZl2_PostLimbDraw`'s ocarina in Link's hand: its matrix, from `player->shieldMf`.
    ocarina_in_links_hand: Option<Mat4>,
}

/// What holds the hair down her back (`func_80B4EF64`'s end).
struct HairHeld {
    action: i32,
    cur_frame: f32,
    unk_278: f32,
}

impl HairRules for HairHeld {
    /// (The second and third pieces' about z are never updated.)
    fn axes(&self, piece: usize) -> [bool; 3] {
        [true, true, piece != 1 && piece != 2]
    }

    fn hold_z(&self, idx: usize, rest: i32, angle: &mut i32, speed: &mut i32) {
        if idx != 2 {
            return;
        }
        let limit = match self.action {
            5 | 30 => ((3500.0 * self.cur_frame) / self.unk_278) as i32,
            6 | 31 => 0xDAC,
            20 => -0x3E8,
            _ => return,
        } + rest;
        if limit >= *angle {
            *angle = limit;
            *speed /= -2;
        }
    }
}

/// `Sfx_PlaySfxAtPos(&this->actor.projectedPos, id)`.
fn play_sfx(play: &mut PlayState, id: u16) {
    let pos = play.cur_actor.map(SfxPos::Actor).unwrap_or(SfxPos::Default);
    play.audio.play_sfx_at_pos(pos, id);
}

/// `EnZl2_GetCue(play, 0)`.
fn get_cue(play: &PlayState) -> Option<CsCmdActorCue> {
    if play.cs_ctx.state != CS_STATE_IDLE { play.cs_ctx.npc_actions[0] } else { None }
}

impl EnZl2 {
    /// `EnZl2_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.shape_init(0.0, ShadowDraw::Circle, 30.0);
        actor.shape_shadow_alpha = 0;
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("En_Zl2: {e:#}")).ok());
        let limbs = skeleton.as_ref().map_or(0, |s| s.limbs.len());
        match TYPE.get(actor.params) {
            1 => play.audio.set_sfx_banks_mute(0x6F),
            4 => play.save.sub_timer_state = SUBTIMER_STATE_OFF,
            _ => {}
        }
        Box::new(EnZl2 {
            actor,
            skel: SkelAnimeStd::init_flex(limbs, None),
            skeleton,
            eye_tex_index: 0,
            blink_timer: 0,
            eye_tex_index_2: 0,
            mouth_tex_index: 0,
            action: 0,
            draw_config: 0,
            alpha: 0,
            unk_1ac: [0; 24],
            unk_1dc: [0; 24],
            unk_20c: [0; 24],
            cue_id: 0,
            unk_244: 0,
            unk_248: 0,
            unk_24c: 0,
            unk_250: 0,
            unk_254: 0,
            unk_278: 0.0,
            unk_27c: 0.0,
            ocarina_in_links_hand: None,
        })
    }

    /// `EnZl2_UpdateEyes`: a blink every 60 to 119 frames.
    fn update_eyes(&mut self, play: &mut PlayState) {
        if self.blink_timer != 0 {
            self.blink_timer -= 1;
        }
        if self.blink_timer == 0 {
            self.blink_timer = play.rand.s16_offset(60, 60);
        }
        self.set_eyes(if self.blink_timer >= 3 { 0 } else { self.blink_timer });
    }

    /// `EnZl2_setEyesIndex`.
    fn set_eyes(&mut self, index: i16) {
        self.eye_tex_index = index;
        self.eye_tex_index_2 = index;
    }

    /// `func_80B4EA40`, `func_80B4EAF4`, `func_80B4EBB8`, `func_80B4EC48`: her eyes through `steps`
    /// (each till `unk_27C` reaches it), then `last`, or blinking.
    fn step_eyes(&mut self, play: &mut PlayState, steps: &[(f32, i16)], last: Option<i16>) {
        if let Some(&(_, eye)) = steps.iter().find(|s| self.unk_27c < s.0) {
            self.set_eyes(eye);
            self.unk_27c += 1.0;
        } else if let Some(eye) = last {
            self.set_eyes(eye);
        } else {
            self.update_eyes(play);
        }
    }

    /// `func_80B4EA40`: closing, then 5.
    fn close_eyes_to_5(&mut self, play: &mut PlayState) {
        self.step_eyes(play, &[(3.0, 0), (6.0, 1), (9.0, 2)], Some(5));
    }

    /// `func_80B4ED2C`: the floor.
    fn check_floor(&mut self, play: &PlayState) {
        self.actor.update_bg_check_info(&play.col, 75.0, 30.0, 30.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
    }

    /// `func_80B4F45C`'s hair, from where her head, in the world, has it.
    fn update_hair(&mut self, head: MtxF) {
        let held = HairHeld { action: self.action, cur_frame: self.skel.cur_frame, unk_278: self.unk_278 };
        Hair { speed: &mut self.unk_1ac, angle: &mut self.unk_1dc, last: &mut self.unk_20c, drawn: self.unk_24c != 0 }.update(head, &held);
        self.unk_24c = 1;
    }

    /// `SkelAnime_DrawFlex`'s limbs, and the matrices of limbs 10 and 14.
    fn pose(skeleton: &Skeleton, joints: &[[i16; 3]]) -> (Vec<Mat4>, Mat4, Mat4) {
        let (mut hand, mut head) = (Mat4::IDENTITY, Mat4::IDENTITY);
        let bones = draw_opa_pose(
            skeleton,
            joints,
            |_, _, _| LimbDraw::Default(Mat4::IDENTITY),
            |limb, m| match limb {
                LIMB_HAND => hand = m,
                zelda2::LIMB_COUNT => head = m,
                _ => {}
            },
        );
        (bones, hand, head)
    }

    /// `func_80B4FD00`: animation `offset` in `mode` (its backwards `arg4` is never used).
    fn change(&mut self, play: &PlayState, offset: &str, mode: u8, morph_frames: f32) {
        match play.assets.as_ref().map(|a| a.animation(ANIM_OBJECT, &anim_symbol(offset))) {
            Some(Ok(a)) => {
                let last = a.last_frame();
                self.skel.change(a, 1.0, 0.0, last, mode, morph_frames);
            }
            Some(Err(e)) => log::error!("En_Zl2: {e:#}"),
            None => {}
        }
    }

    /// Her shadow, and that she's drawn.
    fn appear(&mut self) {
        self.draw_config = 1;
        self.actor.shape_shadow_alpha = 255;
    }

    /// A cue's pose: `offset` in `mode` from the last, then `action`, drawn.
    fn pose_to(&mut self, play: &PlayState, offset: &str, mode: u8, action: i32) {
        self.change(play, offset, mode, -8.0);
        self.action = action;
        self.appear();
    }

    /// `func_80B50488` and the others like it: the animation over, `offset` over and over, and
    /// `action`.
    fn then_loop(&mut self, play: &PlayState, finished: bool, offset: &str, action: i32) -> bool {
        if finished {
            self.change(play, offset, ANIMMODE_LOOP, 0.0);
            self.action = action;
        }
        finished
    }

    /// Not there.
    fn hide(&mut self, action: i32) {
        self.action = action;
        self.draw_config = 0;
        self.actor.shape_shadow_alpha = 0;
    }

    /// `func_80B500E0` (`accel` 8), `func_80B51DA4` (0): along the cue.
    fn follow_cue(&mut self, cue: &CsCmdActorCue, frames: u16, accel: u16) {
        let lerp = lerp_weight_accel_decel(cue.end_frame, cue.start_frame, frames, accel, 8);
        let (start, end) = (cue.start_pos.as_vec3(), cue.end_pos.as_vec3());
        self.actor.world_pos = ((end - start) * lerp) + start;
    }

    // The Temple of Time (z_en_zl2_inAgain.c).

    /// `func_80B4FE10`: the ground shaking.
    fn earthquake_sfx(play: &mut PlayState) {
        if (830..1081).contains(&play.cs_ctx.frames) {
            play.audio.play_sfx_centered2(NA_SE_EV_EARTHQUAKE - SFX_FLAG);
        }
    }

    /// `EnZl2_GiveLightArrows`.
    fn give_light_arrows(&mut self, play: &mut PlayState) {
        if self.unk_244 == 0 {
            let pos = player_pos(play) + Vec3::new(0.0, 80.0, 0.0);
            if let Err(e) = play.actor_spawn(ACTOR_DEMO_EFFECT, pos, [0; 3], DEMO_EFFECT_LIGHTARROW as i16) {
                log::debug!("En_Zl2's Light Arrows: {e:?}");
            }
            item_give(&mut play.save, Some(&mut play.audio), ITEM_ARROW_LIGHT);
            self.unk_244 = 1;
        }
    }

    /// `func_80B4FF84` (`WARP_YELLOW` under her), `func_80B513A8` (`WARP_UNK_7` under Link).
    fn spawn_light(&mut self, play: &mut PlayState, pos: Vec3, params: i16) {
        if self.unk_250 == 0 {
            if let Err(e) = play.actor_spawn(ACTOR_DOOR_WARP1, pos, [0; 3], params) {
                log::debug!("En_Zl2's light: {e:?}");
            }
            self.unk_250 = 1;
        }
    }

    /// Where the crystal is: `kREG(5) + -26.0f` up from her.
    fn crystal_pos(&self) -> Vec3 {
        self.actor.world_pos + Vec3::new(0.0, -26.0, 0.0)
    }

    /// `func_80B4FFF0`: the crystal round her.
    fn spawn_crystal(&mut self, play: &mut PlayState) {
        if self.unk_248 == 0 {
            let pos = self.crystal_pos();
            if let Err(e) = play.actor_spawn_as_child(&mut self.actor, ACTOR_DOOR_WARP1, pos, [0, 0x4000, 0], WARP_PURPLE_CRYSTAL) {
                log::debug!("En_Zl2's crystal: {e:?}");
            }
            self.unk_248 = 1;
        }
    }

    /// `func_80B5008C`: the crystal kept round her.
    fn move_crystal(&mut self, play: &mut PlayState) {
        let pos = self.crystal_pos();
        if let Some(a) = self.actor.child.and_then(|c| play.actors.actor_mut(c)) {
            a.world_pos = pos;
        }
    }

    /// `func_80B501E8`: she and the crystal (`func_80B501C4`) fading out over the cue.
    fn fade(&mut self, play: &mut PlayState) {
        if let Some(cue) = get_cue(play) {
            self.alpha = ((1.0 - lerp_weight(cue.end_frame, cue.start_frame, play.cs_ctx.frames)) * 255.0) as i32;
            self.actor.shape_shadow_alpha = self.alpha as u8;
            if let Some(warp) = self.actor.child.and_then(|c| play.actors.downcast_mut::<DoorWarp1>(c)) {
                warp.crystal_alpha = self.alpha as f32;
            }
        }
    }

    /// `func_80B50A04`: a new cue on channel 0.
    fn check_in_again(&mut self, play: &mut PlayState) {
        let Some(cue) = get_cue(play) else { return };
        let next = cue.action as i32;
        if next == self.cue_id {
            return;
        }
        match next {
            // func_80B50260.
            1 => self.hide(1),
            // func_80B50278.
            2 => {
                self.actor.world_pos = cue.start_pos.as_vec3();
                self.actor.world_rot.y = cue.rot[1];
                self.actor.shape_rot.y = cue.rot[1];
                self.action = 2;
                self.appear();
            }
            3 => {
                // func_80B50304.
                let d = (cue.end_pos - cue.start_pos).as_vec3();
                self.change(play, "0003BC", ANIMMODE_LOOP, -12.0);
                self.action = 3;
                self.appear();
                let yaw = rad_to_binang_trunc(f_atan2f(d.x, d.z));
                self.actor.world_rot.y = yaw;
                self.actor.shape_rot.y = yaw;
            }
            4 => {
                // func_80B5042C.
                self.pose_to(play, "0022D0", ANIMMODE_ONCE, 5);
                self.unk_27c = 0.0;
            }
            5 => {
                // func_80B504D4.
                self.pose_to(play, "00325C", ANIMMODE_ONCE, 7);
                self.unk_27c = 0.0;
                self.mouth_tex_index = 1;
            }
            // func_80B50580.
            6 => self.pose_to(play, "000A50", ANIMMODE_ONCE, 9),
            7 => {
                // func_80B50618.
                self.give_light_arrows(play);
                self.action = 11;
            }
            // func_80B50670.
            8 => self.pose_to(play, "00B5FC", ANIMMODE_LOOP, 13),
            9 => {
                // func_80B506C4.
                self.pose_to(play, "00AAD4", ANIMMODE_ONCE, 14);
                self.set_eyes(4);
                self.mouth_tex_index = 2;
                // func_80B4FE90.
                play_sfx(play, NA_SE_VO_Z1_SURPRISE);
            }
            10 => {
                // func_80B50780.
                self.pose_to(play, "001670", ANIMMODE_ONCE, 16);
                self.spawn_crystal(play);
                self.set_eyes(3);
            }
            // func_80B5082C.
            11 => self.pose_to(play, "002B14", ANIMMODE_ONCE, 18),
            12 => {
                // func_80B508C8.
                self.pose_to(play, "001010", ANIMMODE_ONCE, 20);
                self.set_eyes(6);
            }
            // func_80B50970.
            13 => self.action = 22,
            14 => {
                // func_80B50980.
                self.action = 23;
                self.draw_config = 2;
                self.alpha = 255;
            }
            15 => {
                // func_80B50644.
                self.spawn_light(play, self.actor.world_pos, WARP_YELLOW);
                self.action = 12;
            }
            _ => log::debug!("En_Zl2_inAgain_Check_DemoMode: There is no such action!!!!!!!! ({next})"),
        }
        self.cue_id = next;
    }

    // The ending (z_en_zl2_inEnding.c).

    /// `func_80B51948`: a new cue on channel 0.
    fn check_in_ending(&mut self, play: &mut PlayState) {
        let Some(cue) = get_cue(play) else { return };
        let next = cue.action as i32;
        if next == self.cue_id {
            return;
        }
        match next {
            // func_80B515C4.
            1 => self.hide(25),
            2 => {
                // func_80B515D8 (func_80B4EDB8: at the cue's start).
                self.actor.world_pos = cue.start_pos.as_vec3();
                self.actor.world_rot.y = cue.rot[1];
                self.actor.shape_rot.y = cue.rot[1];
                self.pose_to(play, "00A15C", ANIMMODE_LOOP, 26);
                self.unk_27c = 0.0;
            }
            // func_80B51678, func_80B51704, func_80B51824, func_80B518C0.
            16 | 17 | 4 | 20 => {
                let (offset, action) = match next {
                    16 => ("007D0C", 27),
                    17 => ("0090D8", 28),
                    4 => ("0022D0", 30),
                    _ => ("004900", 32),
                };
                self.pose_to(play, offset, ANIMMODE_ONCE, action);
                self.unk_27c = 0.0;
            }
            // func_80B51790.
            18 => self.pose_to(play, "005F40", ANIMMODE_ONCE, 29),
            // func_80B513A8.
            21 => self.spawn_light(play, player_pos(play), WARP_UNK_7),
            _ => log::debug!("En_Zl2_inEnding_Check_DemoMode: There is no such action!!!!!!!! ({next})"),
        }
        self.cue_id = next;
    }

    // The castle's fall (z_en_zl2_inRunning.c).

    /// `func_80B51FA8`: a new cue on channel 0.
    fn check_in_running(&mut self, play: &mut PlayState) {
        let Some(cue) = get_cue(play) else { return };
        let next = cue.action as i32;
        if next == self.cue_id {
            return;
        }
        match next {
            // func_80B51EA8.
            1 => self.hide(33),
            2 => {
                // func_80B51EBC.
                self.actor.world_rot.y = cue.rot[1];
                self.actor.shape_rot.y = cue.rot[1];
                self.change(play, "00B224", ANIMMODE_LOOP, 0.0);
                self.action = 34;
                self.appear();
            }
            14 => self.actor.kill(),
            _ => log::debug!("En_Zl2_inRunning_Check_DemoMode: There is no such action!!!!!!!! ({next})"),
        }
        self.cue_id = next;
    }

    /// `func_80B521A0`: her animations loaded, `func_80B52114`.
    fn wait_for_anims(&mut self, play: &mut PlayState) {
        let Some(slot) = play.object_ctx.get_index(OBJECT_ZL2_ANIME1) else {
            log::debug!("En_Zl2_main_bank Can't read animation bank!!!!!!!!!!!!");
            return;
        };
        if !play.object_ctx.is_loaded(slot) {
            return;
        }
        self.unk_278 = play.assets.as_ref().and_then(|a| a.animation(ANIM_OBJECT, &anim_symbol("0022D0")).ok()).map_or(0.0, |a| a.last_frame());
        match TYPE.get(self.actor.params) {
            1 => {
                // func_80B5135C.
                self.change(play, "00A15C", ANIMMODE_LOOP, 0.0);
                self.action = 25;
                self.unk_254 = 1;
            }
            // func_80B51D0C.
            4 => self.hide(33),
            _ => {
                // func_80B4FD90.
                self.change(play, "00B5FC", ANIMMODE_LOOP, 0.0);
                self.action = 1;
            }
        }
    }

    /// Whether the ocarina's in her hand (`EnZl2_PostLimbDraw`).
    pub fn has_ocarina(&self, play: &PlayState) -> bool {
        self.draw_config == 1 && self.unk_254 != 0 && play.cs_ctx.frames >= 900
    }
}

impl ActorImpl for EnZl2 {
    actor_base!();

    /// `EnZl2_Update`: `sActionFuncs[action]` (each after `func_80B4FCCC`, her animations' segment).
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            0 => self.wait_for_anims(play),
            // The Temple of Time.
            // func_80B50BBC.
            1 => self.check_in_again(play),
            // func_80B50BEC, func_80B50CA8, func_80B50DE8, func_80B50E90, func_80B50EE4, func_80B50F38,
            // func_80B50F8C.
            2 | 4 | 8 | 10 | 11 | 12 | 13 => {
                if self.action == 13 {
                    Self::earthquake_sfx(play);
                }
                self.check_floor(play);
                self.update_eyes(play);
                self.skel.update();
                self.check_in_again(play);
            }
            3 => {
                // func_80B50C40 (func_80B4FDD4: a step).
                if self.skel.on_frame(14.0) {
                    play_sfx(play, NA_SE_PL_WALK_GROUND + SURFACE_SFX_OFFSET_STONE);
                }
                self.check_floor(play);
                self.update_eyes(play);
                self.skel.update();
                if let Some(cue) = get_cue(play) {
                    self.follow_cue(&cue, play.cs_ctx.frames, 8);
                    // func_80B503DC.
                    if play.cs_ctx.frames >= cue.end_frame {
                        self.action = 4;
                    }
                }
            }
            5 => {
                // func_80B50CFC, func_80B50488.
                self.check_floor(play);
                self.close_eyes_to_5(play);
                let finished = self.skel.update();
                if self.then_loop(play, finished, "002750", 6) {
                    self.draw_config = 1;
                }
            }
            // func_80B50D50.
            6 => {
                self.check_floor(play);
                self.skel.update();
                self.check_in_again(play);
            }
            7 => {
                // func_80B50D94 (func_80B4EAF4: her eyes opening), func_80B5053C.
                self.check_floor(play);
                self.step_eyes(play, &[(2.0, 5), (4.0, 2), (6.0, 1)], None);
                let finished = self.skel.update();
                self.then_loop(play, finished, "003538", 8);
            }
            9 => {
                // func_80B50E3C, func_80B505D4.
                self.check_floor(play);
                self.update_eyes(play);
                let finished = self.skel.update();
                self.then_loop(play, finished, "000EB0", 10);
            }
            // func_80B50FE8, func_80B51080, func_80B51118, func_80B511B0.
            14 | 16 | 18 | 20 => {
                Self::earthquake_sfx(play);
                self.check_floor(play);
                let finished = self.skel.update();
                match self.action {
                    // func_80B5073C.
                    14 => {
                        self.then_loop(play, finished, "00AFE0", 15);
                    }
                    // func_80B507E8.
                    16 => {
                        self.then_loop(play, finished, "001B48", 17);
                    }
                    // func_80B50880, func_80B4FEB4.
                    18 => {
                        if self.then_loop(play, finished, "002F30", 19) {
                            play_sfx(play, NA_SE_VO_Z1_PAIN);
                        }
                    }
                    // func_80B50928, func_80B4FED8.
                    _ => {
                        if self.then_loop(play, finished, "0013A0", 21) {
                            play_sfx(play, NA_SE_VO_Z1_CRY_0);
                        }
                    }
                }
            }
            // func_80B51034, func_80B510CC, func_80B51164.
            15 | 17 | 19 => {
                Self::earthquake_sfx(play);
                self.check_floor(play);
                self.skel.update();
                self.check_in_again(play);
            }
            21 => {
                // func_80B511FC.
                self.check_floor(play);
                self.skel.update();
                self.move_crystal(play);
                self.check_in_again(play);
            }
            22 => {
                // func_80B51250 (func_80B4FE48).
                play_sfx(play, NA_SE_EV_GOTO_HEAVEN - SFX_FLAG);
                self.check_floor(play);
                self.skel.update();
                if let Some(cue) = get_cue(play) {
                    self.follow_cue(&cue, play.cs_ctx.frames, 8);
                }
                self.move_crystal(play);
                self.check_in_again(play);
            }
            23 => {
                // func_80B512B8.
                self.check_floor(play);
                self.skel.update();
                self.fade(play);
                // func_80B509A0.
                if get_cue(play).is_some_and(|c| play.cs_ctx.frames >= c.end_frame) {
                    self.action = 24;
                    self.draw_config = 0;
                    // func_80B4FE6C.
                    play_sfx(play, NA_SE_EN_GANON_LAUGH);
                }
            }
            24 => {
                // func_80B51310.
                if get_cue(play).is_none() {
                    if let Some(a) = self.actor.child.and_then(|c| play.actors.actor_mut(c)) {
                        a.kill();
                    }
                    self.actor.kill();
                }
            }
            // The ending.
            // func_80B51A5C.
            25 => self.check_in_ending(play),
            26 => {
                // func_80B51A8C, func_80B51418.
                self.check_floor(play);
                self.update_eyes(play);
                self.mouth_tex_index = (play.cs_ctx.frames < 431) as i16;
                self.skel.update();
                self.check_in_ending(play);
            }
            // func_80B51AE4, func_80B51B44, func_80B51BA8, func_80B51CA8.
            27 | 28 | 29 | 32 => {
                self.check_floor(play);
                let frames = play.cs_ctx.frames;
                match self.action {
                    27 => self.update_eyes(play),
                    28 => {
                        // func_80B5149C: looking down, each eye its own.
                        if frames < 988 {
                            self.eye_tex_index = 7;
                            self.eye_tex_index_2 = 8;
                        } else {
                            self.update_eyes(play);
                        }
                        self.mouth_tex_index = 0;
                    }
                    29 => {
                        // func_80B514F8.
                        self.update_eyes(play);
                        self.mouth_tex_index = (frames < 1190) as i16;
                    }
                    _ => {
                        // func_80B5154C: her eyes closed (func_80B4EBB8) till frame 1520, then opened
                        // (func_80B4EC48).
                        if self.skel.mode != ANIMMODE_LOOP {
                            self.update_eyes(play);
                        } else if frames < 1520 {
                            self.step_eyes(play, &[(2.0, 0), (4.0, 1)], Some(2));
                        } else if frames == 1520 {
                            self.unk_27c = 0.0;
                        } else {
                            self.step_eyes(play, &[(2.0, 2), (4.0, 1)], None);
                        }
                    }
                }
                // func_80B51644, func_80B516D0, func_80B5175C, func_80B5187C: then its loop, each time
                // the animation ends (a loop never does).
                if self.skel.update() {
                    let next = match self.action {
                        27 => "0087B8",
                        28 => "009AD4",
                        29 => "006778",
                        _ => "00A79C",
                    };
                    self.change(play, next, ANIMMODE_LOOP, -8.0);
                    if self.action == 32 {
                        self.unk_27c = 0.0;
                    }
                }
                self.check_in_ending(play);
            }
            30 => {
                // func_80B51C0C (func_80B5146C), func_80B517E0.
                self.check_floor(play);
                self.close_eyes_to_5(play);
                self.mouth_tex_index = 0;
                if self.skel.update() {
                    self.change(play, "002750", ANIMMODE_LOOP, -8.0);
                    self.action = 31;
                }
            }
            31 => {
                // func_80B51C64.
                self.check_floor(play);
                self.skel.update();
                self.check_in_ending(play);
            }
            // The castle's fall.
            // func_80B52068.
            33 => self.check_in_running(play),
            34 => {
                // func_80B52098.
                self.check_floor(play);
                self.update_eyes(play);
                self.skel.update();
                // func_80B51D24.
                if (self.skel.on_frame(6.0) || self.skel.on_frame(0.0)) && self.actor.bg_check_flags & BGCHECKFLAG_GROUND != 0 {
                    let offset = play.audio.tables.surface_sfx_id(self.actor.floor_poly.map(|p| play.col.sfx_type(p)).unwrap_or(0));
                    play_sfx(play, NA_SE_PL_WALK_GROUND.wrapping_add(offset));
                }
                if let Some(cue) = get_cue(play) {
                    let frames = play.cs_ctx.frames;
                    // func_80B51F38.
                    if frames as i32 - 8 >= cue.end_frame as i32 {
                        self.change(play, "00B5FC", ANIMMODE_LOOP, -8.0);
                        self.action = 35;
                    }
                    // func_80B51DA4.
                    self.follow_cue(&cue, frames, 0);
                    if cue.end_frame < frames {
                        self.actor.kill();
                    }
                }
            }
            // func_80B52108: nothing.
            35 => {}
            _ => log::debug!("The main mode is wrong!!!!!!!!!!!!!!!!!!!!!!!!!"),
        }
    }

    /// The draw's own: the hair (`func_80B4F45C`), and `EnZl2_PostLimbDraw`'s ocarina in Link's hand.
    fn draw_update(&mut self, play: &mut PlayState) {
        self.ocarina_in_links_hand = None;
        if self.draw_config == 0 {
            return;
        }
        let Some(skeleton) = self.skeleton.clone() else { return };
        let (_, _, head) = Self::pose(&skeleton, &self.skel.joint_table);
        self.update_hair(MtxF::from_mat4(actor_draw_matrix(&RenderState::of(&self.actor)) * head));
        if self.draw_config == 1
            && let Some(p) = play.player.and_then(|h| play.actors.downcast::<Player>(h))
            && p.right_hand_ff
        {
            let mut m = MtxF::from_mat4(p.shield_mf);
            m.translate(180.0, 979.0, -375.0);
            m.rotate_zyx(-0x5DE7, -0x53E9, 0x3333);
            m.scale(1.2, 1.2, 1.2);
            self.ocarina_in_links_hand = Some(m.to_mat4());
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs.values = vec![self.alpha as f32];
        rs.angles = self.unk_1dc[..HAIR_COUNT * 3].to_vec();
        rs
    }

    /// `EnZl2_Draw` (`sDrawFuncs`): `func_80B523C8`, `func_80B525D4`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton), [alpha]) = (&rs.joints, &self.skeleton, rs.values.as_slice()) else { return };
        if self.draw_config == 0 {
            return;
        }
        let xlu = self.draw_config == 2;
        let (bones, hand, head) = Self::pose(skeleton, &joints.rot);
        let cmd = zelda2::draw_cmd(rs, bones, head, &rs.angles, xlu, self.eye_tex_index, self.mouth_tex_index, *alpha as i32);
        if xlu {
            out.xlu.push(cmd);
            return;
        }
        out.opa.push(cmd);
        let in_her_hand = self.has_ocarina(play).then(|| actor_draw_matrix(rs) * hand);
        for transform in in_her_hand.into_iter().chain(self.ocarina_in_links_hand) {
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_OCARINA)), transform, bones: Vec::new(), params: Default::default() });
        }
    }
}
