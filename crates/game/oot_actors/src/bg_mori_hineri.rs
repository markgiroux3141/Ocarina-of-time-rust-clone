//! `Bg_Mori_Hineri` (`ovl_Bg_Mori_Hineri/z_bg_mori_hineri.c`): the Forest Temple's twisting corridors,
//! DynaPoly actors that draw a hall straight or twisted (`object_mori_hineri1`, its other shape
//! `object_mori_hineri1a`; the second hall's `object_mori_hineri2` and `2a`; textures
//! `object_mori_tex`'s) and carry its collision.
//!
//! The shape is by the switch flag: hall 1 `hineri1` with it clear, `1a` with it set; hall 2
//! `hineri2` and `2a`. Two kinds of placement:
//! - **In the hall's room:** the hall itself. The twisted ones (1 and 2a) roll as Link walks through
//!   (`func_808A3C8C`: by how far past 1100 before its middle he is, 0 to 1000, a quarter turn in
//!   all; 2a the other way), with `CAM_SET_DUNGEON1`, and the door at the end turns with them
//!   (`gDungeonDoorDL`). Hall 1a holds the boss key's chest (`En_Box` 0x27EE, spawned once); through
//!   the twisted hall 1 the same chest is seen fixed on the wall, open once its treasure flag 0xE is
//!   set.
//! - **In the room its eye switch is in** (the bit 14 one): nothing until the flag changes; then it
//!   shows the corridor twisting: one-points 3260 and 3261 (40 frames each), the hall in the old
//!   shape, changed at the second's start (`NA_SE_SY_TRE_BOX_APPEAR`), gone at the end, with
//!   `NA_SE_EV_FLOOR_ROLLING` while the camera is within 1100.
//!
//! The whole overlay is ported. `CAM_SET_CS_TWISTED_HALLWAY` is checked for and never set, in the
//! game too.
//!
//! The original's: the Forest Temple: watchers 0x7F20 (room 11) and halls 0x0320 (room 19) at
//! (-1761, 1278, -3015); 0xFF21 (room 14) and 0x8521 (room 20) at (1999, 1278, -3015).
//!
//! Params: `switchFlag` bits 0 to 5 (the hall's shape); `otherFlag` bits 8 to 13 (read at init by a
//! hall, and its answer used for nothing); `watcher` bit 14 (1: shows the hall twisting when the flag
//! changes); `hall` bit 15 (0: the first, 1: the second).
//! Flags: reads switch flag `switchFlag` (and `otherFlag`); reads treasure flag 0xE (the boss key's
//! chest's lid).

use eng_collision::dyna::{BG_ACTOR_MAX, DYNA_TRANSFORM_POS};
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::binang_to_rad;
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::camera::{CAM_ID_MAIN, CAM_ID_NONE, CAM_ID_SUB_FIRST};
use oot_game::pack::{BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_mori::{self, actor_base};

/// `ACTOR_BG_MORI_HINERI` (`actor_table.h`: 0x0068).
pub const ACTOR_BG_MORI_HINERI: i16 = 0x0068;
/// `ACTOR_EN_BOX` (`actor_table.h`: 0x000A), the boss key's chest's params, and its flag.
const ACTOR_EN_BOX: i16 = 0x000A;
pub const BOSS_KEY_CHEST: i16 = 0x27EE;
const TREASURE_FLAG: i32 = 0xE;
/// `OBJECT_BOX` (`object_table.h`: 0x000E).
pub const OBJECT_BOX: i16 = 0x000E;

/// `NA_SE_EV_FLOOR_ROLLING` (`environmentbank_table.h`: 0x28AD), `NA_SE_SY_TRE_BOX_APPEAR`
/// (`systembank_table.h`: 0x4807).
pub const NA_SE_EV_FLOOR_ROLLING: u16 = 0x28AD;
pub const NA_SE_SY_TRE_BOX_APPEAR: u16 = 0x4807;
/// `CAM_SET_DUNGEON1`, `CAM_SET_CS_TWISTED_HALLWAY` (`camera.h`).
const CAM_SET_DUNGEON1: i16 = 0x04;
const CAM_SET_CS_TWISTED_HALLWAY: i16 = 0x26;
/// `SUB_CAM_ID_DONE` (`camera.h`).
const SUB_CAM_ID_DONE: i16 = 0;
/// The corridor twisting, and back (40 frames each).
pub const ONEPOINT_TWIST: i16 = 3260;
pub const ONEPOINT_TWIST_BACK: i16 = 3261;

/// A shape of the hall, by `actor.params` (0 to 3): its object (`OBJECT_MORI_HINERI1`, `1A`, `2`,
/// `2A`; `object_table.h`: 0x005C, 0x006F, 0x0070, 0x0071), `sDLists` and its collision.
pub struct Hall {
    pub id: i16,
    pub object: &'static str,
    pub dl: &'static str,
    pub collision: &'static str,
    bake: &'static str,
}
pub const HALLS: [Hall; 4] = [
    Hall { id: 0x005C, object: "object_mori_hineri1", dl: "object_mori_hineri1_DL_0024E0", collision: "object_mori_hineri1_Col_0054B8", bake: "Bg_Mori_Hineri/1" },
    Hall { id: 0x006F, object: "object_mori_hineri1a", dl: "object_mori_hineri1a_DL_001980", collision: "object_mori_hineri1a_Col_003490", bake: "Bg_Mori_Hineri/1a" },
    Hall { id: 0x0070, object: "object_mori_hineri2", dl: "object_mori_hineri2_DL_0020F0", collision: "object_mori_hineri2_Col_0043D0", bake: "Bg_Mori_Hineri/2" },
    Hall { id: 0x0071, object: "object_mori_hineri2a", dl: "object_mori_hineri2a_DL_002B70", collision: "object_mori_hineri2a_Col_006078", bake: "Bg_Mori_Hineri/2a" },
];
const BAKE_CHEST: &str = "Bg_Mori_Hineri/chest";
const BAKE_LID: &str = "Bg_Mori_Hineri/chest_lid";
const BOX: &str = "object_box";

/// `Bg_Mori_Hineri_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_MORI_HINERI,
    name: "Bg_Mori_Hineri",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: "gameplay_keep",
    schema: &SCHEMA,
};

/// `PARAMS_GET_U(params, 0, 6)`, `(params, 8, 6)`, `PARAMS_GET_NOSHIFT(params, 14, 1)`,
/// `TWISTED_HALLWAY_GET_PARAM_15`.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "the hall's shape: clear, hineri1 or hineri2; set, hineri1a or hineri2a");
pub const OTHER_FLAG: Field = Field::params("otherFlag", 8, 6, Kind::SwitchFlag, "read by a hall at init, its answer unused; not read by a watcher");
pub const WATCHER: Field = Field::params("watcher", 14, 1, Kind::Range(0, 1), "1: not the hall but the one that shows it twisting when its flag changes");
pub const HALL: Field = Field::params("hall", 15, 1, Kind::Named(&[(0, "the first (west)"), (1, "the second (east)")]), "which corridor");

/// Bg_Mori_Hineri's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, OTHER_FLAG, WATCHER, HALL],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().note("the hall's shape; a watcher shows it change"),
        FlagUse::new(Flag::Switch("otherFlag")).reads().note("read at init, unused"),
        FlagUse::new(Flag::Chest("0xE")).reads().note("the boss key's chest open, seen through the twisted hall 1"),
    ],
    todo: false,
    objects: &[
        ObjectNeed::new(bg_mori::TEX_OBJECT).note("its textures (segment 8)"),
        ObjectNeed::new("object_mori_hineri1").when("hall", &[0]).note("the hall, the flag clear"),
        ObjectNeed::new("object_mori_hineri1a").when("hall", &[0]).note("the hall, the flag set"),
        ObjectNeed::new("object_mori_hineri2").when("hall", &[1]).note("the hall, the flag clear"),
        ObjectNeed::new("object_mori_hineri2a").when("hall", &[1]).note("the hall, the flag set"),
        ObjectNeed::new(BOX).when("hall", &[0]).note("the boss key's chest"),
    ],
    texts: &[],
};

/// The overlay's static: `sSubCamId`.
#[derive(Debug)]
pub struct Statics {
    pub sub_cam_id: i16,
}
impl Default for Statics {
    fn default() -> Self {
        Statics { sub_cam_id: CAM_ID_NONE }
    }
}
fn statics(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_BG_MORI_HINERI)
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_808A39FC`: waiting for its objects.
    WaitForObjects,
    /// `BgMoriHineri_SpawnBossKeyChest`.
    SpawnBossKeyChest,
    /// `BgMoriHineri_DoNothing`.
    DoNothing,
    /// `func_808A3C8C`: rolling with Link.
    Roll,
    /// `func_808A3D58`: a watcher, waiting for the flag to change.
    Watch,
    /// `func_808A3E54`: showing it twist.
    Twist,
}

pub struct BgMoriHineri {
    /// `dyna.actor`, `dyna.bgId`. `actor.params` is the hall's shape (0 to 3; 4 more on a watcher
    /// until its objects are in).
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub mori_hineri_object_slot: Option<usize>,
    pub box_object_slot: Option<usize>,
    pub mori_tex_object_slot: Option<usize>,
    pub switch_flag: i32,
    pub drawn: bool,
}

/// The four halls and the chest seen through the first.
pub fn bakes() -> Vec<MeshBake> {
    let mut v: Vec<MeshBake> = HALLS.iter().map(|h| bg_mori::bake(h.bake, h.object, &[h.dl], vec![])).collect();
    // gSPSegment(0x08, ACTOR_SETUP_OPA_DL): an empty list.
    for (name, dl) in [(BAKE_CHEST, "gTreasureChestBossKeyChestFrontDL"), (BAKE_LID, "gTreasureChestBossKeyChestSideAndTopDL")] {
        let mut b = bg_mori::bake(name, BOX, &[dl], vec![]);
        b.segments = vec![(0x08, BakeSegment::Commands(vec![(0xDF00_0000, 0)]))];
        v.push(b);
    }
    v
}

impl BgMoriHineri {
    /// `BgMoriHineri_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::ONE;
        let switch_flag_param = SWITCH_FLAG.value(actor.params);
        let watcher = WATCHER.get(actor.params) != 0;
        let switch_flag = if watcher { switch_flag_param } else { play.flags.get_switch(OTHER_FLAG.value(actor.params)) as i32 };
        // TWISTED_HALLWAY_GET_PARAM_15: bit 15 down to bit 1.
        let mut shape = HALL.get(actor.params) << 1;
        if play.flags.get_switch(switch_flag_param) {
            shape |= 1;
        }
        let slot = play.object_ctx.get_index(HALLS[shape as usize].id);
        let box_object_slot = if shape == 0 && !watcher { play.object_ctx.get_index(OBJECT_BOX) } else { None };
        let mori_tex_object_slot = bg_mori::mori_tex_slot(play);
        actor.params = if watcher { shape + 4 } else { shape };
        if slot.is_none() || mori_tex_object_slot.is_none() {
            log::error!("Bg_Mori_Hineri: its objects aren't in the room");
            actor.kill();
        }
        Box::new(BgMoriHineri { actor, bg: BG_ACTOR_MAX, action: Action::WaitForObjects, mori_hineri_object_slot: slot, box_object_slot, mori_tex_object_slot, switch_flag, drawn: false })
    }

    /// `actor.params` as `BgMoriHineri_Init` leaves them: the hall's shape, 4 more on a watcher
    /// until its objects are in.
    pub fn shape(&self) -> i16 {
        // schema: written over the params at init.
        self.actor.params
    }

    /// `func_808A39FC`: its objects in, a watcher looks up the other shape's and watches; a hall
    /// gets its collision and its action by shape.
    fn func_808a39fc(&mut self, play: &mut PlayState) {
        let loaded = |s: Option<usize>| s.is_some_and(|s| play.object_ctx.is_loaded(s));
        if !loaded(self.mori_hineri_object_slot) || !loaded(self.mori_tex_object_slot) || !(self.box_object_slot.is_none() || loaded(self.box_object_slot)) {
            return;
        }
        self.actor.obj_bank_index = self.mori_hineri_object_slot;
        if self.shape() >= 4 {
            self.actor.params -= 4;
            self.mori_hineri_object_slot = play.object_ctx.get_index(HALLS[(self.shape() ^ 1) as usize].id);
            if self.mori_hineri_object_slot.is_none() {
                self.actor.kill();
            } else {
                self.action = Action::Watch;
            }
        } else {
            self.drawn = true;
            self.action = match self.shape() {
                0 => Action::Roll,
                1 => Action::SpawnBossKeyChest,
                2 => Action::DoNothing,
                _ => Action::Roll,
            };
            let h = &HALLS[self.shape() as usize];
            self.bg = bg_mori::set_bg_actor(play, &self.actor, h.object, h.collision, DYNA_TRANSFORM_POS);
        }
    }

    /// `BgMoriHineri_SpawnBossKeyChest`.
    fn spawn_boss_key_chest(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos + Vec3::new(147.0, -245.0, -453.0);
        if let Err(e) = play.actor_spawn(ACTOR_EN_BOX, pos, [0, 0x4000, 0], BOSS_KEY_CHEST) {
            log::warn!("Bg_Mori_Hineri: the boss key's chest: {e:?}");
        }
        self.action = Action::DoNothing;
    }

    /// `func_808A3C8C`: rolled by how far through Link is.
    fn func_808a3c8c(&mut self, play: &mut PlayState) {
        let f0 = 1100.0 - (bg_mori::player_pos(play).z - self.actor.world_pos.z);
        // Assigned to an s16: 1000 * 16.384 is 0x4000.
        self.actor.shape_rot.z = (f0.clamp(0.0, 1000.0) * 16.384) as i32 as i16;
        play.camera_change_setting(CAM_ID_MAIN, CAM_SET_DUNGEON1);
        if self.shape() != 0 {
            self.actor.shape_rot.z = self.actor.shape_rot.z.wrapping_neg();
        }
    }

    /// `func_808A3D58`: the flag no longer the shape's: the cameras.
    fn func_808a3d58(&mut self, play: &mut PlayState) {
        // schema: `switch_flag` is `switchFlag` on a watcher.
        let set = play.flags.get_switch(self.switch_flag);
        if set != (self.shape() & 1 != 0) {
            self.drawn = true;
            self.action = Action::Twist;
            let main_cam_child_id = play.cam_child(CAM_ID_MAIN);
            if main_cam_child_id != CAM_ID_MAIN && play.camera(main_cam_child_id).is_some_and(|c| c.setting == CAM_SET_CS_TWISTED_HALLWAY) {
                play.onepoint_end_cutscene(main_cam_child_id);
            }
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(ONEPOINT_TWIST, 40, me, CAM_ID_MAIN);
            let sub_cam_id = play.onepoint_cutscene_init(ONEPOINT_TWIST_BACK, 40, me, CAM_ID_MAIN);
            statics(play).sub_cam_id = sub_cam_id;
        }
    }

    /// `func_808A3E54`: the shape changed as the second camera starts; away as the main one's back.
    fn func_808a3e54(&mut self, play: &mut PlayState) {
        let sub_cam_id = statics(play).sub_cam_id;
        if play.active_cam_id == sub_cam_id {
            if sub_cam_id != SUB_CAM_ID_DONE {
                std::mem::swap(&mut self.actor.obj_bank_index, &mut self.mori_hineri_object_slot);
                self.actor.params ^= 1;
                statics(play).sub_cam_id = SUB_CAM_ID_DONE;
                play.audio.play_sfx_centered(NA_SE_SY_TRE_BOX_APPEAR);
            } else {
                self.drawn = false;
                self.action = Action::Watch;
                statics(play).sub_cam_id = CAM_ID_NONE;
            }
        }
        if statics(play).sub_cam_id >= CAM_ID_SUB_FIRST && play.camera(play.active_cam_id).is_some_and(|c| c.eye.z - self.actor.world_pos.z < 1100.0) {
            self.actor.play_sfx_flagged_centered2(NA_SE_EV_FLOOR_ROLLING - SFX_FLAG);
        }
    }
}

impl ActorImpl for BgMoriHineri {
    actor_base!();

    /// `BgMoriHineri_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitForObjects => self.func_808a39fc(play),
            Action::SpawnBossKeyChest => self.spawn_boss_key_chest(play),
            Action::DoNothing => {}
            Action::Roll => self.func_808a3c8c(play),
            Action::Watch => self.func_808a3d58(play),
            Action::Twist => self.func_808a3e54(play),
        }
        play.col.dyna.set_source(self.bg, bg_mori::source(&self.actor));
    }

    /// `BgMoriHineri_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    fn dyna_bg_id(&self) -> Option<u16> {
        Some(self.bg)
    }

    /// `BgMoriHineri_DrawHallAndRoom`: the hall; the door at its end turned with it; the boss key's
    /// chest through the twisted hall 1.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if !self.drawn {
            return;
        }
        let Some(h) = HALLS.get(self.shape() as usize) else { return };
        bg_mori::draw_opa(out, h.bake, rs);
        if self.action == Action::Roll && self.actor.shape_rot.z != 0 {
            let x = if self.shape() == 0 { -1761.0 } else { 1999.0 };
            // Matrix_RotateZYX(0, -0x8000, shape.rot.z).
            let m = Mat4::from_translation(Vec3::new(x, 1278.0, -1821.0))
                * Mat4::from_rotation_z(binang_to_rad(rs.rot[2]))
                * Mat4::from_rotation_y(binang_to_rad(-0x8000))
                * Mat4::from_translation(Vec3::new(0.0, -50.0, 0.0));
            out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh("gameplay_keep", "gDungeonDoorDL")), m));
        }
        if self.box_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
            let mtx = actor_draw_matrix(rs);
            let scale = Mat4::from_scale(Vec3::splat(0.01));
            let front = mtx * Mat4::from_translation(Vec3::new(147.0, -245.0, -453.0)) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2) * scale;
            out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(BAKE_CHEST)), front));
            let z = if play.flags.get_treasure(TREASURE_FLAG) { binang_to_rad(0x3500) } else { std::f32::consts::PI };
            let lid = mtx * Mat4::from_translation(Vec3::new(167.0, -218.0, -453.0)) * Mat4::from_rotation_z(z) * scale;
            out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(BAKE_LID)), lid));
        }
    }
}
