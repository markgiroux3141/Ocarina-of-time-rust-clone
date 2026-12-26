//! `Bg_Po_Event` (`ovl_Bg_Po_Event/z_bg_po_event.c`): the Poe sisters' paintings and Amy's falling
//! blocks, in the Forest Temple (`object_po_sisters`). `type` says which:
//!
//! **Joelle's and Beth's paintings** (2, 3): a room places the first; it spawns the second and the
//! second the third, linked in a ring (`parent`, `child`). The Poe is in one at a time
//! (`sPuzzleState`, one at random at first): it fades in (`BgPoEvent_PaintingAppear`), stays 1000
//! frames (`BgPoEvent_PaintingPresent`) and moves on, laughing, when they're up, when Link comes
//! within 150 (under 50 above it), or when he aims a bow or a hookshot at it from under 320 facing
//! it (45 degrees). Shot there with an arrow, the painting burns (`BgPoEvent_PaintingBurn`,
//! one-point 3160) and leaves the ring, and the Poe goes to another; the last one shot lets her out
//! (`En_Po_Sisters`).
//!
//! **Amy's painting** (4) and **blocks** (0: four of one picture, the first placed and the others
//! spawned by it, in a ring; 1: a fifth of another's). With Link off all five places
//! (`BgPoEvent_BlockWait`) and the painting shot (`BgPoEvent_AmyWait`, `sPuzzleState` 0x3F), the
//! blocks shake 45 frames (one-point 3150) and fall (`BgPoEvent_BlockFall`), and the fifth starts a
//! timer, 60 s at first. Link pushes them 20 at a time (`BgPoEvent_BlockPush`): the four together in
//! their square, each 60 from the next (`BgPoEvent_CheckBlock`), and they sink
//! (`BgPoEvent_BlockSolved`), the painting burns and Amy comes (one-point 3170). The time up with
//! the five at rest (`BgPoEvent_BlockReset`), they rise, turn a quarter and fall again, 10 s more
//! on the timer each time (120 at most).
//!
//! `sBlocksAtRest`, `sPuzzleState`, `firstFall` and `blockPushDist` are the overlay's statics,
//! shared by a room's blocks and painting. Drawn: the blocks and Amy's painting plain, the other
//! paintings with the Poe by the environment's alpha (255 empty, 0 there), a falling block's shadow
//! (`func_80033C30`).
//!
//! The whole overlay is ported (the landing's rumble, as everywhere, isn't: `Rumble_Request`).
//!
//! The original's: the Forest Temple: room 12's 0x021D, room 13's 0x031E, room 16's 0x001F, 0x011F
//! and 0x041F.
//!
//! A burning painting's flames (`BgPoEvent_PaintingBurn`, `BgPoEvent_AmyPuzzle`) spread along z
//! whichever way it faces: right for the game's, all on east and west walls, and off the canvas of
//! one placed facing north or south.
//!
//! Params: `switchFlag` bits 0 to 5 (the sister beaten: gone), `type` bits 8 to 11, `index` bits 12
//! to 15 (0 as placed: the others are spawned). Init keeps only the switch flag in `params`.
//! Flags: reads switch flag `switchFlag` at init.

use eng_collision::dyna::BG_ACTOR_MAX;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, scaled_step_to_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::{NA_SE_EV_ROCK_SLIDE, NA_SE_EV_STONE_BOUND, NA_SE_SY_CORRECT_CHIME, SFX_FLAG};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::save::TIMER_STATE_STOP;
use oot_game::shadow::func_80033c30;

use crate::bg_mori::{self, actor_base};
use crate::bg_spot15_rrbox::func_800435d8;
use crate::en_po_field::to_u8;
use crate::en_po_sisters::{ACTOR_EN_PO_SISTERS, NA_SE_EN_PO_LAUGH, NA_SE_EN_PO_LAUGH2, OBJECT};
use crate::obj_lift::NA_SE_EV_BLOCK_SHAKE;
use crate::obj_oshihiki::{NA_SE_EV_BLOCK_BOUND, clear_player_state2_4};

/// `ACTOR_BG_PO_EVENT` (`actor_table.h`: 0x0093).
pub const ACTOR_BG_PO_EVENT: i16 = 0x0093;
/// `NA_SE_EV_BLOCK_RISING` (`environmentbank_table.h`).
pub const NA_SE_EV_BLOCK_RISING: u16 = 0x28A4;

/// `type`.
pub const BLOCK_AMY: u8 = 0;
pub const BLOCK_BETH: u8 = 1;
pub const PAINTING_JOELLE: u8 = 2;
pub const PAINTING_BETH: u8 = 3;
pub const PAINTING_AMY: u8 = 4;

/// `PARAMS_GET_U(params, 0, 6)` (`params &= 0x3F`).
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set: the sister is beaten, and it's gone");
/// `PARAMS_GET_U(params, 8, 4)`.
pub const TYPE: Field = Field::params(
    "type",
    8,
    4,
    Kind::Named(&[(0, "Amy's four blocks"), (1, "the fifth block (another picture's)"), (2, "Joelle's paintings"), (3, "Beth's paintings"), (4, "Amy's painting")]),
    "what it is",
);
/// `PARAMS_GET_U(params, 12, 4)`.
pub const INDEX: Field = Field::params("index", 12, 4, Kind::Range(0, 3), "its place among its likes: 0, which spawns the others");

/// Bg_Po_Event's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, TYPE, INDEX],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("the sister beaten: gone; handed to the sister it lets out, who sets it")],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `Bg_Po_Event_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_PO_EVENT, name: "Bg_Po_Event", category: ACTORCAT_BG, flags: 0, object: OBJECT, schema: &SCHEMA };

/// `sTrisElementsInit`'s element: hit by arrows only (0x0001F820).
const TRIS_ELEMENT_INFO: ColliderElementInit = ColliderElementInit {
    elem_material: ELEM_MATERIAL_UNK4,
    at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
    ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0001_F820, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
    at_elem_flags: ATELEM_NONE,
    ac_elem_flags: ACELEM_ON,
    oc_elem_flags: OCELEM_NONE,
};

/// `sTrisElementsInit`: a painting's two triangles, 50 by 66.
pub const TRIS_ELEMENTS_INIT: [ColliderTrisElementInit; 2] = [
    ColliderTrisElementInit { info: TRIS_ELEMENT_INFO, vtx: [Vec3::new(25.0, 33.0, 0.0), Vec3::new(-25.0, 33.0, 0.0), Vec3::new(-25.0, -33.0, 0.0)] },
    ColliderTrisElementInit { info: TRIS_ELEMENT_INFO, vtx: [Vec3::new(25.0, 33.0, 0.0), Vec3::new(-25.0, -33.0, 0.0), Vec3::new(25.0, -33.0, 0.0)] },
];

/// `sTrisInit`.
pub const TRIS_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_TRIS };

/// `BgPoEvent_InitPaintings`'s places of the second and third paintings.
pub const PAINTING_POS_X: [f32; 4] = [-1302.0, -866.0, 1421.0, 985.0];
pub const PAINTING_POS_Y: [f32; 2] = [1107.0, 1091.0];
pub const PAINTING_POS_Z: [f32; 2] = [-3384.0, -3252.0];
/// `BgPoEvent_InitBlocks`' places of the second to fourth blocks.
pub const BLOCK_POS_X: [f32; 3] = [2149.0, 1969.0, 1909.0];
pub const BLOCK_POS_Z: [f32; 3] = [-1410.0, -1350.0, -1530.0];

/// The blocks' heights: hanging, on the floor, risen to turn, sunk.
pub const HANGING_Y: f32 = 833.0;
pub const FLOOR_Y: f32 = 433.0;
pub const TURNING_Y: f32 = 493.0;
pub const SUNK_Y: f32 = 369.0;

/// `PLAYER_CSACTION_7`, `PLAYER_CSACTION_8` (`player.h`).
const PLAYER_CSACTION_7: u8 = 7;
const PLAYER_CSACTION_8: u8 = 8;

/// The overlay's statics.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Statics {
    /// `sBlocksAtRest`: the blocks fallen and not being pushed (5 all).
    pub blocks_at_rest: u8,
    /// `sPuzzleState`: the painting the Poe is in; or Amy's: 0x01 to 0x08 the blocks in place, 0x10
    /// the fifth's, 0x20 the painting shot or the puzzle done, 0x40 the blocks rising.
    pub puzzle_state: u8,
    /// `firstFall` (`BgPoEvent_BlockFall`).
    pub first_fall: i32,
    /// `blockPushDist` (`BgPoEvent_BlockPush`).
    pub block_push_dist: f32,
}

pub fn statics(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_BG_PO_EVENT)
}

/// The draw's `gDPSetEnvColor`, as a dynamic colour run before the paintings' lists.
const SEG_ENV: u8 = 0x0B;

/// `displayLists`, by type.
pub const DISPLAY_LISTS: [&str; 5] = ["gPoSistersAmyBlockDL", "gPoSistersAmyBethBlockDL", "gPoSistersJoellePaintingDL", "gPoSistersBethPaintingDL", "gPoSistersAmyPaintingDL"];

/// Joelle's or Beth's painting with its environment colour.
pub fn painting_bake(ty: u8) -> &'static str {
    if ty == PAINTING_JOELLE { "Bg_Po_Event/joelle" } else { "Bg_Po_Event/beth" }
}

pub fn bakes() -> Vec<MeshBake> {
    [PAINTING_JOELLE, PAINTING_BETH]
        .into_iter()
        .map(|ty| MeshBake {
            name: painting_bake(ty).into(),
            object: OBJECT.into(),
            segments: vec![(SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false })],
            prelude: vec![SEG_ENV],
            body: BakeBody::DLists(vec![(OBJECT.into(), DISPLAY_LISTS[ty as usize].into())]),
        })
        .collect()
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    BlockWait,
    BlockShake,
    BlockFall,
    BlockIdle,
    BlockPush,
    BlockReset,
    BlockSolved,
    AmyWait,
    AmyPuzzle,
    PaintingEmpty,
    PaintingAppear,
    PaintingVanish,
    PaintingPresent,
    PaintingBurn,
}

pub struct BgPoEvent {
    /// `dyna.actor`, `dyna.bgId` (the blocks' only).
    pub actor: Actor,
    pub bg: u16,
    /// `None` when init didn't get to it (killed).
    pub action: Option<Action>,
    /// `actor.draw` isn't NULL (a burnt painting's is).
    pub drawn: bool,
    pub ty: u8,
    pub index: u8,
    pub direction: i8,
    pub timer: i16,
    pub collider: ColliderTris,
}

/// `DECR`.
fn decr(v: &mut i16) {
    if *v != 0 {
        *v -= 1;
    }
}

/// `BgPoEvent_CheckBlock` for the block `index` at `pos`, its `child` at `child`: they're in line
/// and 60 apart the way the picture goes. The positions as `s32`s, as the C has them.
pub fn check_block(puzzle_state: &mut u8, index: u8, pos: Vec3, child: Vec3) {
    let (px, pz, cx, cz) = (pos.x as i32, pos.z as i32, child.x as i32, child.z as i32);
    // (phi_v1, phi_a1), (phi_t0, phi_a3).
    let (line, apart) = match index {
        3 => ((pz, cz), (cx, px)),
        1 => ((pz, cz), (px, cx)),
        0 => ((px, cx), (cz, pz)),
        _ => ((px, cx), (pz, cz)),
    };
    if line.0 == line.1 && apart.0 - apart.1 == 60 {
        *puzzle_state |= 1 << index;
    } else {
        *puzzle_state &= !(1 << index);
    }
}

impl BgPoEvent {
    /// `BgPoEvent_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::ONE;
        let ty = TYPE.get(actor.params) as u8;
        let index = INDEX.get(actor.params) as u8;
        // schema: only the switch flag stays in the params.
        actor.params &= 0x3F;
        let mut this = BgPoEvent { actor, bg: BG_ACTOR_MAX, action: None, drawn: true, ty, index, direction: 0, timer: 0, collider: ColliderTris::new(&TRIS_INIT, &TRIS_ELEMENTS_INIT) };
        if play.flags.get_switch(this.switch_flag()) {
            this.actor.kill();
        } else if this.ty >= PAINTING_JOELLE {
            this.init_paintings(play);
        } else {
            this.init_blocks(play);
        }
        Box::new(this)
    }

    /// `actor.params` (after init's `&= 0x3F`): the switch flag.
    pub fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// The next of its kind, spawned as its child: `((index + 1) << 12) + (type << 8) + params`.
    fn spawn_next(&mut self, play: &mut PlayState, pos: Vec3, rot: [i16; 3]) -> bool {
        // schema: the spawned one's params, whole.
        let params = ((self.index as i16 + 1) << 12) + ((self.ty as i16) << 8) + self.actor.params;
        play.actor_spawn_as_child(&mut self.actor, ACTOR_BG_PO_EVENT, pos, rot, params).is_ok()
    }

    /// `actor.child`, `count` times on.
    fn descendant(&self, play: &PlayState, count: usize) -> Option<ActorHandle> {
        (1..count).try_fold(self.actor.child?, |h, _| play.actors.actor(h)?.child)
    }

    /// The ring closed from the first one's init: its parent the last, whose child it is.
    fn close_ring(&mut self, play: &mut PlayState, last: ActorHandle) {
        self.actor.parent = Some(last);
        play.adopt_as_child_from_init(last);
    }

    /// `BgPoEvent_InitPaintings`: the canvas to be shot, the next painting, the first picture.
    fn init_paintings(&mut self, play: &mut PlayState) {
        let (yaw, home) = (self.actor.shape_rot.y, self.actor.home_pos);
        let (mut sins, mut coss, mut scale_y) = (sin_s(yaw), cos_s(yaw), 1.0);
        if self.ty == PAINTING_AMY {
            sins *= 2.4;
            scale_y = 1.818;
            coss *= 2.4;
        }
        for (i, e) in TRIS_ELEMENTS_INIT.iter().enumerate() {
            let [a, b, c] = e.vtx.map(|v| Vec3::new((v.x * coss) + (home.x + (sins * v.z)), (v.y * scale_y) + home.y, home.z + (coss * v.z) - (v.x * sins)));
            self.collider.set_vertices(i, a, b, c);
        }
        if self.ty != PAINTING_AMY && self.index != 2 {
            let i = self.index as usize;
            let phi_t2 = if self.ty == PAINTING_JOELLE { i } else { i + 2 };
            let pos = Vec3::new(PAINTING_POS_X[phi_t2], PAINTING_POS_Y[i], PAINTING_POS_Z[i]);
            if !self.spawn_next(play, pos, [0, yaw.wrapping_add(i16::MIN), 0]) {
                self.actor.kill();
                return;
            }
            if self.index == 0 {
                let Some(last) = self.descendant(play, 2) else {
                    self.actor.kill();
                    return;
                };
                self.close_ring(play, last);
            }
        }
        self.timer = 0;
        if self.ty == PAINTING_AMY {
            statics(play).puzzle_state = 0;
            self.action = Some(Action::AmyWait);
        } else {
            let first = (play.rand.zero_one() * 3.0) as i32 % 3;
            statics(play).puzzle_state = first as u8;
            self.action = Some(Action::PaintingEmpty);
        }
    }

    /// `BgPoEvent_InitBlocks`: the collision, the next block, up in the ceiling.
    fn init_blocks(&mut self, play: &mut PlayState) {
        self.actor.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED;
        // DynaPolyActor_Init(0), DynaPoly_SetBgActor.
        self.bg = bg_mori::set_bg_actor(play, &self.actor, OBJECT, "gPoSistersAmyBlockCol", 0);
        if self.ty == BLOCK_AMY && self.index != 3 {
            let i = self.index as usize;
            let r = self.actor.shape_rot;
            let pos = Vec3::new(BLOCK_POS_X[i], self.actor.world_pos.y, BLOCK_POS_Z[i]);
            if !self.spawn_next(play, pos, [0, r.y, r.z.wrapping_sub(0x4000)]) {
                self.actor.kill();
                return;
            }
            if self.index == 0 {
                if self.descendant(play, 2).is_none() {
                    self.actor.kill();
                    return;
                }
                let Some(last) = self.descendant(play, 3) else {
                    self.actor.kill();
                    if let Some(c) = self.actor.child.and_then(|c| play.actors.actor_mut(c)) {
                        c.kill();
                    }
                    return;
                };
                self.close_ring(play, last);
            }
        }
        self.actor.world_pos.y = HANGING_Y;
        // BgCheck_EntityRaycastDown4.
        let (y, poly) = play.col.entity_raycast_down_actor(self.actor.world_pos, self.bg);
        self.actor.floor_height = y;
        self.actor.floor_poly = poly;
        self.action = Some(Action::BlockWait);
    }

    /// Link's push let go: `player->stateFlags2 &= ~PLAYER_STATE2_4`, `dyna.unk_150 = 0`.
    fn drop_push(&self, play: &mut PlayState) {
        clear_player_state2_4(play);
        play.col.dyna.set_unk_150(self.bg, 0.0);
    }

    /// `func_800435D8(play, &this->dyna, 0x1E, 0x32, -0x14)`: the way clear.
    fn way_clear(&self, play: &PlayState) -> bool {
        func_800435d8(play, &self.actor, self.bg, 0x1E, 0x32, -0x14)
    }

    /// `BgPoEvent_CheckBlock(this)`.
    fn check_self(&self, play: &mut PlayState) {
        let Some(child) = self.actor.child.and_then(|c| play.actors.actor(c)).map(|a| a.world_pos) else { return };
        check_block(&mut statics(play).puzzle_state, self.index, self.actor.world_pos, child);
    }

    /// `BgPoEvent_CheckBlock((BgPoEvent*)this->dyna.actor.parent)`: this one is its child.
    fn check_parent(&self, play: &mut PlayState) {
        let Some((index, pos)) = self.actor.parent.and_then(|p| play.actors.downcast::<BgPoEvent>(p)).map(|p| (p.index, p.actor.world_pos)) else { return };
        check_block(&mut statics(play).puzzle_state, index, pos, self.actor.world_pos);
    }

    /// `BgPoEvent_BlockWait`: until the painting is shot with Link clear of the five places.
    fn block_wait(&mut self, play: &mut PlayState) {
        self.actor.world_pos.y = HANGING_Y;
        let bit = if self.ty != BLOCK_BETH { 1 << self.index } else { 0x10 };
        let clear = self.actor.xz_dist_to_player > 50.0;
        let st = statics(play);
        if st.puzzle_state == 0x3F {
            if self.ty == BLOCK_BETH {
                play.onepoint_cutscene_init(3150, 65, None, CAM_ID_MAIN);
            }
            self.timer = 45;
            self.action = Some(Action::BlockShake);
        } else if clear {
            st.puzzle_state |= bit;
        } else {
            st.puzzle_state &= !bit;
        }
    }

    /// `BgPoEvent_BlockShake`.
    fn block_shake(&mut self, play: &mut PlayState) {
        decr(&mut self.timer);
        if self.timer < 15 {
            self.actor.world_pos.x = self.actor.home_pos.x + 2.0 * ((self.timer % 3) - 1) as f32;
            if self.timer % 4 == 0 {
                audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_SHAKE);
            }
        }
        if self.timer == 0 {
            self.actor.world_pos.x = self.actor.home_pos.x;
            statics(play).puzzle_state = 0;
            self.timer = 60;
            self.action = Some(Action::BlockFall);
        }
    }

    /// `BgPoEvent_BlockFall`: the fifth one lands with the quake and starts the clock.
    fn block_fall(&mut self, play: &mut PlayState) {
        self.actor.velocity.y += 1.0;
        if !step_to_f(&mut self.actor.world_pos.y, FLOOR_Y, self.actor.velocity.y) {
            return;
        }
        self.actor.flags &= !ACTOR_FLAG_DRAW_CULLING_DISABLED;
        self.actor.velocity.y = 0.0;
        let st = statics(play);
        st.blocks_at_rest = st.blocks_at_rest.wrapping_add(1);
        if self.ty != BLOCK_BETH {
            self.check_self(play);
        } else {
            audio_play_actor_sfx2(play, NA_SE_EV_STONE_BOUND);
            play.actor_request_quake_and_rumble(5, 5);
            play.interface_set_timer(self.timer);
            let st = statics(play);
            if st.first_fall == 0 {
                st.first_fall = 1;
            } else {
                play.player_set_cs_action_with_halted_actors(play.player, PLAYER_CSACTION_7);
            }
        }
        self.direction = 0;
        self.action = Some(Action::BlockIdle);
    }

    /// `BgPoEvent_BlockIdle`: solved, out of time, or pushed.
    fn block_idle(&mut self, play: &mut PlayState) {
        if statics(play).puzzle_state == 0xF {
            self.action = Some(Action::BlockSolved);
            if self.ty == BLOCK_AMY && self.index == 0 {
                let pos = self.actor.world_pos + Vec3::new(30.0, -30.0, 30.0);
                // schema: Amy (0x300) with the switch flag.
                let amy = play.actor_spawn(ACTOR_EN_PO_SISTERS, pos, [0, self.actor.shape_rot.y, 0], self.actor.params + 0x300);
                if let Ok(amy) = amy {
                    let amy = play.cam_actor(amy);
                    play.onepoint_cutscene_init(3170, 30, amy, CAM_ID_MAIN);
                }
                play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
                play.save.timer_state = TIMER_STATE_STOP;
            }
            return;
        }
        if play.save.timer_seconds == 0 && statics(play).blocks_at_rest == 5 {
            clear_player_state2_4(play);
            let st = statics(play);
            st.puzzle_state = 0x10;
            st.blocks_at_rest = 0;
        }
        let puzzle_state = statics(play).puzzle_state;
        let unk_150 = play.col.dyna.unk_150(self.bg);
        if puzzle_state == 0x40 || (puzzle_state == 0x10 && !play.player_in_cs_mode()) {
            self.actor.world_rot.z = self.actor.shape_rot.z;
            self.action = Some(Action::BlockReset);
            if puzzle_state == 0x10 {
                statics(play).puzzle_state = 0x40;
                audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_RISING);
                play.player_set_cs_action_with_halted_actors(play.player, PLAYER_CSACTION_8);
            }
        } else if unk_150 != 0.0 {
            if self.direction == 0 {
                if self.way_clear(play) {
                    let st = statics(play);
                    st.blocks_at_rest = st.blocks_at_rest.wrapping_sub(1);
                    self.direction = if unk_150 >= 0.0 { 1 } else { -1 };
                    self.action = Some(Action::BlockPush);
                } else {
                    self.drop_push(play);
                }
            } else {
                self.drop_push(play);
                self.direction -= 1;
            }
        } else {
            self.direction = 0;
        }
    }

    /// `BgPoEvent_BlockPush`: 20 along, up to 2 a frame.
    fn block_push(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = (self.actor.speed_xz + 0.1).min(2.0);
        let st = statics(play);
        let block_stop = step_to_f(&mut st.block_push_dist, 20.0, self.actor.speed_xz);
        let displacement = self.direction as f32 * st.block_push_dist;
        let yaw = play.col.dyna.unk_158(self.bg);
        self.actor.world_pos.x = (sin_s(yaw) * displacement) + self.actor.home_pos.x;
        self.actor.world_pos.z = (cos_s(yaw) * displacement) + self.actor.home_pos.z;
        if block_stop {
            clear_player_state2_4(play);
            if play.col.dyna.unk_150(self.bg) > 0.0 && !self.way_clear(play) {
                audio_play_actor_sfx2(play, NA_SE_EV_BLOCK_BOUND);
            }
            play.col.dyna.set_unk_150(self.bg, 0.0);
            self.actor.home_pos.x = self.actor.world_pos.x;
            self.actor.home_pos.z = self.actor.world_pos.z;
            self.actor.speed_xz = 0.0;
            self.direction = 5;
            let st = statics(play);
            st.block_push_dist = 0.0;
            st.blocks_at_rest = st.blocks_at_rest.wrapping_add(1);
            self.action = Some(Action::BlockIdle);
            if self.ty == BLOCK_BETH {
                return;
            }
            self.check_self(play);
            self.check_parent(play);
        }
        self.actor.play_sfx_flagged(NA_SE_EV_ROCK_SLIDE - SFX_FLAG);
    }

    /// `BgPoEvent_BlockReset`: up 60, a quarter turn, and down again, the next of the picture.
    fn block_reset(&mut self, play: &mut PlayState) {
        if play.col.dyna.unk_150(self.bg) != 0.0 {
            self.drop_push(play);
        }
        let target = self.actor.world_rot.z.wrapping_sub(0x4000);
        if step_to_f(&mut self.actor.world_pos.y, TURNING_Y, 1.0) && scaled_step_to_s(&mut self.actor.shape_rot.z, target, 0x400) {
            self.index = (self.index + 1) % 4;
            self.action = Some(Action::BlockFall);
            statics(play).puzzle_state = 0;
            if self.ty == BLOCK_BETH {
                self.timer = (self.timer + 10).min(120);
            }
        }
    }

    /// `BgPoEvent_BlockSolved`: into the floor.
    fn block_solved(&mut self, play: &mut PlayState) {
        if play.col.dyna.unk_150(self.bg) != 0.0 {
            clear_player_state2_4(play);
        }
        if step_to_f(&mut self.actor.world_pos.y, SUNK_Y, 2.0) {
            statics(play).puzzle_state = 0x20;
            self.actor.kill();
        }
    }

    /// `BgPoEvent_AmyWait`.
    fn amy_wait(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT != 0 {
            statics(play).puzzle_state |= 0x20;
            self.timer = 5;
            self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 5);
            audio_play_actor_sfx2(play, NA_SE_EN_PO_LAUGH2);
            self.action = Some(Action::AmyPuzzle);
        }
    }

    /// `BgPoEvent_AmyPuzzle`: burning green as the puzzle is solved, gone as the blocks are.
    fn amy_puzzle(&mut self, play: &mut PlayState) {
        match statics(play).puzzle_state {
            0xF => {
                let p = self.actor.world_pos;
                let y = play.rand.centered_float(120.0) + p.y;
                let z = play.rand.centered_float(120.0) + p.z;
                let pos = Vec3::new(p.x - 5.0, y, z);
                play.with_ss(|s| s.dead_db_spawn(pos, Vec3::ZERO, Vec3::ZERO, 170, 0, [200, 255, 100, 170], [0, 255, 0], 1, 9, 1));
            }
            0x20 => self.actor.kill(),
            _ => decr(&mut self.timer),
        }
    }

    /// `BgPoEvent_NextPainting`: the Poe to one of its neighbours in the ring; false if there's
    /// none left.
    fn next_painting(&self, play: &mut PlayState) -> bool {
        let next = match (self.actor.parent, self.actor.child) {
            (Some(p), Some(c)) => {
                if play.rand.zero_one() < 0.5 {
                    p
                } else {
                    c
                }
            }
            (Some(h), None) | (None, Some(h)) => h,
            (None, None) => return false,
        };
        if let Some(index) = play.actors.downcast::<BgPoEvent>(next).map(|p| p.index) {
            statics(play).puzzle_state = index;
        }
        true
    }

    /// `BgPoEvent_PaintingEmpty`.
    fn painting_empty(&mut self, play: &mut PlayState) {
        if statics(play).puzzle_state == self.index {
            self.timer = 255;
            self.action = Some(Action::PaintingAppear);
        }
    }

    /// `BgPoEvent_PaintingAppear`.
    fn painting_appear(&mut self) {
        self.timer -= 20;
        if self.timer <= 0 {
            self.timer = 1000;
            self.action = Some(Action::PaintingPresent);
        }
    }

    /// `BgPoEvent_PaintingVanish`.
    fn painting_vanish(&mut self, play: &mut PlayState) {
        self.timer += 20;
        if self.timer >= 255 {
            self.next_painting(play);
            self.action = Some(Action::PaintingEmpty);
        }
    }

    /// `BgPoEvent_PaintingPresent`'s test: its time up, Link too near, or Link aiming at it from
    /// under 320 (and not 100 above it; the third, under the balcony, only from below).
    fn scared(&self, play: &PlayState) -> bool {
        let (xz, y) = (self.actor.xz_dist_to_player, self.actor.y_dist_to_player);
        if self.timer == 0 || (xz < 150.0 && y < 50.0) {
            return true;
        }
        let Some(p) = play.player.and_then(|h| play.actors.get(h)) else { return false };
        let aiming = p.as_player().is_some_and(|p| p.func_8002dd78());
        aiming && xz < 320.0 && y < if self.index != 2 { 100.0 } else { 0.0 } && self.actor.player_is_facing(p.base().shape_rot.y, 0x2000)
    }

    /// `BgPoEvent_PaintingPresent`.
    fn painting_present(&mut self, play: &mut PlayState) {
        decr(&mut self.timer);
        if self.scared(play) && (self.actor.parent.is_some() || self.actor.child.is_some()) {
            self.timer = 0;
            audio_play_actor_sfx2(play, NA_SE_EN_PO_LAUGH);
            self.action = Some(Action::PaintingVanish);
        } else if self.collider.base.ac_flags & AC_HIT != 0 {
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            if !self.next_painting(play) {
                let pos = self.actor.world_pos - Vec3::Y * 40.0;
                // schema: the sister (type - 1) with the switch flag.
                let params = self.actor.params + ((self.ty as i16 - 1) << 8);
                let _ = play.actor_spawn(ACTOR_EN_PO_SISTERS, pos, [0, self.actor.shape_rot.y, 0], params);
                play.onepoint_cutscene_init(3160, 80, me, CAM_ID_MAIN);
                play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            } else {
                audio_play_actor_sfx2(play, NA_SE_EN_PO_LAUGH2);
                play.onepoint_cutscene_init(3160, 35, me, CAM_ID_MAIN);
            }
            // Out of the ring: the two left still have each other the other way round.
            if let Some(p) = self.actor.parent.take().and_then(|h| play.actors.actor_mut(h)) {
                p.child = None;
            }
            if let Some(c) = self.actor.child.take().and_then(|h| play.actors.actor_mut(h)) {
                c.parent = None;
            }
            self.timer = 20;
            self.action = Some(Action::PaintingBurn);
        }
    }

    /// `BgPoEvent_PaintingBurn`: 20 frames of flames, then nothing for 60.
    fn painting_burn(&mut self, play: &mut PlayState) {
        self.timer -= 1;
        let p = self.actor.world_pos;
        let x = (sin_s(self.actor.shape_rot.y) * 5.0) + p.x;
        let y = play.rand.centered_float(66.0) + p.y;
        let z = play.rand.centered_float(50.0) + p.z;
        if self.timer >= 0 {
            let (prim, env) = if self.ty == PAINTING_JOELLE { ([255, 255, 150, 170], [255, 0, 0]) } else { ([200, 255, 255, 170], [50, 100, 255]) };
            play.with_ss(|s| s.dead_db_spawn(Vec3::new(x, y, z), Vec3::ZERO, Vec3::ZERO, 100, 0, prim, env, 1, 9, 1));
        }
        if self.timer == 0 {
            self.drawn = false;
        }
        if self.timer < -60 {
            self.actor.kill();
        }
    }
}

impl ActorImpl for BgPoEvent {
    actor_base!();

    /// `BgPoEvent_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Some(Action::BlockWait) => self.block_wait(play),
            Some(Action::BlockShake) => self.block_shake(play),
            Some(Action::BlockFall) => self.block_fall(play),
            Some(Action::BlockIdle) => self.block_idle(play),
            Some(Action::BlockPush) => self.block_push(play),
            Some(Action::BlockReset) => self.block_reset(play),
            Some(Action::BlockSolved) => self.block_solved(play),
            Some(Action::AmyWait) => self.amy_wait(play),
            Some(Action::AmyPuzzle) => self.amy_puzzle(play),
            Some(Action::PaintingEmpty) => self.painting_empty(play),
            Some(Action::PaintingAppear) => self.painting_appear(),
            Some(Action::PaintingVanish) => self.painting_vanish(play),
            Some(Action::PaintingPresent) => self.painting_present(play),
            Some(Action::PaintingBurn) => self.painting_burn(play),
            None => {}
        }
        if matches!(self.action, Some(Action::AmyWait | Action::PaintingPresent)) {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        if self.ty <= BLOCK_BETH {
            play.col.dyna.set_source(self.bg, bg_mori::source(&self.actor));
        }
    }

    /// `BgPoEvent_Destroy`: the blocks' collision; the fifth stops a running clock. The overlay's
    /// statics go with the last instance.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.ty <= BLOCK_BETH {
            play.col.dyna.delete_bg_actor(self.bg);
            if self.ty == BLOCK_BETH && play.save.timer_seconds > 0 {
                play.save.timer_state = TIMER_STATE_STOP;
            }
        }
        // Actor_FreeOverlay.
        let is_event = |h: ActorHandle| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BG_PO_EVENT);
        if !play.actors.all().into_iter().any(is_event) {
            play.overlay_statics.remove(&ACTOR_BG_PO_EVENT);
        }
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        (self.ty <= BLOCK_BETH).then_some(self.bg)
    }

    /// `actor->draw != NULL`.
    fn has_draw(&self) -> bool {
        self.drawn
    }

    /// `BgPoEvent_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let model = actor_draw_matrix(rs);
        match self.ty {
            PAINTING_JOELLE | PAINTING_BETH => {
                let alpha = match self.action {
                    Some(Action::PaintingEmpty) => 255,
                    Some(Action::PaintingPresent) => 0,
                    _ => self.timer as u8,
                };
                let mut sv = SegmentValues::default();
                sv.env[SEG_ENV as usize] = Some([255, 255, 255, alpha]);
                out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(painting_bake(self.ty))), transform: model, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
            }
            ty => {
                if let Some(dl) = DISPLAY_LISTS.get(ty as usize) {
                    out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, dl)), model));
                }
            }
        }
        if self.ty <= BLOCK_BETH {
            let pos = rs.pos;
            let sp48 = (HANGING_Y - pos.y) * 0.0025;
            if sp48 <= 1.0 {
                let scale = (sp48 * 0.3) + 0.4;
                out.opa.push(func_80033c30(&play.col, pos - Vec3::Y * 30.0, Vec3::new(scale, 1.0, scale), to_u8(155.0 + sp48 * 100.0)));
            }
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Tris(&mut self.collider))
    }
}
