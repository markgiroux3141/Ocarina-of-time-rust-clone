//! `Bg_Jya_Bigmirror` (`ovl_Bg_Jya_Bigmirror/z_bg_jya_bigmirror.c`): the mirror over the Spirit Temple's great
//! hall, and what runs the light puzzle of the rooms above it: `object_jya_obj`'s `gBigMirror3DL` and
//! `gBigMirror4DL` (the mirror), `gBigMirror1DL` (the beam down to the lift) and `gBigMirror2DL` (the
//! light on it).
//!
//! In no room (`room` -1), one of it (`sIsSpawned`). In the two top rooms (25, 26) it has the two
//! turning cobras there (`Bg_Jya_Cobra` 1 and 2), remembers how they're turned as rooms change, and
//! has their beams (`Mir_Ray` 7 and 8). With both turned right (0x4000 and 0x8000) the great beam is
//! drawn in the three rooms, and `Mir_Ray` 5 is in the hall (5) and 25. `puzzleFlags` is what the
//! cobras read.
//!
//! The whole overlay is ported.
//!
//! The original's: the Spirit Temple's rooms 5, 25 and 26.
//!
//! Params: `params` isn't read.
//! Flags: reads switch flag 0x29 (`Bg_Jya_Bombiwa`'s, the rock in the first cobra's way).

use eng_gfx::{DrawCmd, MeshKey};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorHandle, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Flag, FlagUse, ObjectNeed};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sys_matrix::MtxF;

use crate::bg_jya_cobra::ACTOR_BG_JYA_COBRA;
use crate::bg_jya_lift::ACTOR_BG_JYA_LIFT;
use crate::bg_mori::actor_base;
use crate::jya_objects::*;
use crate::mir_ray::{self, ACTOR_MIR_RAY, OBJECT_MIR_RAY};

/// `ACTOR_BG_JYA_BIGMIRROR` (`actor_table.h`: 0x0158).
pub const ACTOR_BG_JYA_BIGMIRROR: i16 = 0x0158;

/// `BIGMIR_PUZZLE_*`.
pub const COBRA1_SOLVED: u8 = 1 << 0;
pub const COBRA2_SOLVED: u8 = 1 << 1;
pub const BOMBIWA_DESTROYED: u8 = 1 << 2;
pub const IN_STATUE_ROOM: u8 = 1 << 3;
pub const IN_1ST_TOP_ROOM: u8 = 1 << 4;
pub const IN_2ND_TOP_ROOM: u8 = 1 << 5;

/// `Bg_Jya_Bigmirror_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_JYA_BIGMIRROR,
    name: "Bg_Jya_Bigmirror",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// Bg_Jya_Bigmirror's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[],
    flags: &[FlagUse::new(Flag::Switch("0x29")).reads().note("the rock in the first cobra's beam's way is gone (Bg_Jya_Bombiwa)")],
    todo: false,
    objects: &[ObjectNeed::new(mir_ray::OBJECT)],
    texts: &[],
};

/// The overlay's static: `sIsSpawned`.
#[derive(Debug, Default)]
pub struct Statics {
    pub is_spawned: bool,
}

/// `sCobraSpawnData`: place, params, the turn that solves it, the one it starts with.
pub const COBRA_SPAWN_DATA: [(Vec3, i16, i16, i16); 2] =
    [(Vec3::new(-560.0, 1743.0, -310.0), 0xFF01u16 as i16, 0x4000, 0x8000u16 as i16), (Vec3::new(60.0, 1743.0, -310.0), 0xFF02u16 as i16, 0x8000u16 as i16, 0xA000u16 as i16)];
/// `sMirRayPositions`, `sMirRayParamsVals`.
const MIR_RAYS: [(Vec3, i16); 3] = [(Vec3::new(60.0, 1802.0, -1102.0), 5), (Vec3::new(-560.0, 1800.0, -310.0), 7), (Vec3::new(60.0, 1800.0, -310.0), 8)];

/// `BigmirrorCobra`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CobraInfo {
    pub cobra: Option<ActorHandle>,
    pub rot_y: i16,
}

pub struct BgJyaBigmirror {
    pub actor: Actor,
    pub cobra_info: [CobraInfo; 2],
    pub light_beams: [Option<ActorHandle>; 3],
    pub mir_ray_object_slot: Option<usize>,
    pub lift_height: f32,
    pub puzzle_flags: u8,
    pub spawned: bool,
    /// The lift's place, as the draw finds it (`Actor_Find`).
    lift: Option<Vec3>,
}

impl BgJyaBigmirror {
    /// `BgJyaBigmirror_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let s = play.overlay_static::<Statics>(ACTOR_BG_JYA_BIGMIRROR);
        let spawned = !std::mem::replace(&mut s.is_spawned, true);
        if spawned {
            actor.scale = Vec3::splat(0.1);
            actor.room = -1;
        } else {
            actor.kill();
        }
        Box::new(BgJyaBigmirror {
            actor,
            cobra_info: COBRA_SPAWN_DATA.map(|(.., rot_y)| CobraInfo { cobra: None, rot_y }),
            light_beams: [None; 3],
            mir_ray_object_slot: None,
            lift_height: 0.0,
            puzzle_flags: 0,
            spawned,
            lift: None,
        })
    }

    /// `BgJyaBigmirror_SetRoomFlag`.
    fn set_room_flag(&mut self, play: &PlayState) {
        self.puzzle_flags &= !(IN_STATUE_ROOM | IN_1ST_TOP_ROOM | IN_2ND_TOP_ROOM);
        self.puzzle_flags |= match play.room_ctx.cur.num {
            5 => IN_STATUE_ROOM,
            0x19 => IN_1ST_TOP_ROOM,
            0x1A => IN_2ND_TOP_ROOM,
            _ => 0,
        };
    }

    /// `BgJyaBigmirror_HandleCobra`.
    fn handle_cobra(&mut self, play: &mut PlayState) {
        let in_top_rooms = self.puzzle_flags & (IN_1ST_TOP_ROOM | IN_2ND_TOP_ROOM) != 0;
        for (i, (pos, params, solved, _)) in COBRA_SPAWN_DATA.into_iter().enumerate() {
            if in_top_rooms {
                if let Some(cobra) = self.cobra_info[i].cobra {
                    if let Some(a) = play.actors.actor(cobra) {
                        self.cobra_info[i].rot_y = a.shape_rot.y;
                    }
                    let flag = [COBRA1_SOLVED, COBRA2_SOLVED][i];
                    if self.cobra_info[i].rot_y == solved {
                        self.puzzle_flags |= flag;
                    } else {
                        self.puzzle_flags &= !flag;
                    }
                } else {
                    let rot = [0, self.cobra_info[i].rot_y, 0];
                    match play.actor_spawn_as_child(&mut self.actor, ACTOR_BG_JYA_COBRA, pos, rot, params) {
                        Ok(h) => self.cobra_info[i].cobra = Some(h),
                        Err(e) => log::warn!("Bg_Jya_Bigmirror: Cobra failed to spawn: {e:?}"),
                    }
                    self.actor.child = None;
                }
            } else if let Some(cobra) = self.cobra_info[i].cobra.take()
                && let Some(a) = play.actors.actor_mut(cobra)
            {
                a.kill();
                if let Some(child) = a.child.take()
                    && let Some(c) = play.actors.actor_mut(child)
                {
                    c.kill();
                }
            }
        }
    }

    /// `BgJyaBigmirror_SetBombiwaFlag`.
    fn set_bombiwa_flag(&mut self, play: &PlayState) {
        if play.flags.get_switch(0x29) {
            self.puzzle_flags |= BOMBIWA_DESTROYED;
        } else {
            self.puzzle_flags &= !BOMBIWA_DESTROYED;
        }
    }

    fn solved(&self) -> bool {
        self.puzzle_flags & (COBRA1_SOLVED | COBRA2_SOLVED) == COBRA1_SOLVED | COBRA2_SOLVED
    }

    /// `BgJyaBigmirror_HandleMirRay`.
    fn handle_mir_ray(&mut self, play: &mut PlayState) {
        let slot = play.object_ctx.get_index(OBJECT_MIR_RAY);
        if let (Some(bank), true) = (slot, slot == self.mir_ray_object_slot) {
            let great = self.puzzle_flags & (IN_STATUE_ROOM | IN_1ST_TOP_ROOM) != 0 && self.solved();
            let cobras = self.puzzle_flags & (IN_1ST_TOP_ROOM | IN_2ND_TOP_ROOM) != 0;
            for (i, on) in [great, cobras, cobras].into_iter().enumerate() {
                if on {
                    if self.light_beams[i].is_none() && play.object_ctx.is_loaded(bank) {
                        let (pos, params) = MIR_RAYS[i];
                        self.light_beams[i] = play.actor_spawn(ACTOR_MIR_RAY, pos, [0, 0, 0], params).inspect_err(|e| log::warn!("Bg_Jya_Bigmirror: Mir Ray failed to spawn: {e:?}")).ok();
                    }
                } else if let Some(a) = self.light_beams[i].take().and_then(|h| play.actors.actor_mut(h)) {
                    a.kill();
                }
            }
        } else {
            self.light_beams = [None; 3];
        }
        self.mir_ray_object_slot = slot;
    }
}

impl ActorImpl for BgJyaBigmirror {
    actor_base!();

    /// `BgJyaBigmirror_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.spawned {
            play.overlay_static::<Statics>(ACTOR_BG_JYA_BIGMIRROR).is_spawned = false;
        }
    }

    /// `BgJyaBigmirror_Update`.
    fn update(&mut self, play: &mut PlayState) {
        self.set_room_flag(play);
        self.handle_cobra(play);
        self.set_bombiwa_flag(play);
        self.handle_mir_ray(play);
    }

    /// `BgJyaBigmirror_DrawLightBeam`'s `Actor_Find`.
    fn draw_update(&mut self, play: &mut PlayState) {
        self.lift = play.actors.find(ACTOR_BG_JYA_LIFT, ACTORCAT_BG).and_then(|h| play.actors.actor(h)).map(|a| a.world_pos);
        if let Some(l) = self.lift {
            self.lift_height = l.y;
        }
    }

    /// The lift's height is blended with the lift's own.
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.values = vec![self.lift_height];
        rs
    }

    /// `BgJyaBigmirror_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if self.puzzle_flags & IN_1ST_TOP_ROOM != 0 {
            draw_opa(out, "gBigMirror3DL", rs);
            draw_xlu(out, "gBigMirror4DL", rs);
        }
        if self.puzzle_flags & (IN_STATUE_ROOM | IN_1ST_TOP_ROOM | IN_2ND_TOP_ROOM) == 0 || !self.solved() {
            return;
        }
        // BgJyaBigmirror_DrawLightBeam.
        let height = rs.values.first().copied().unwrap_or(self.lift_height);
        let mut m = MtxF::set_translate_rotate_yxz(rs.pos.x, rs.pos.y + 40.0, rs.pos.z, rs.rot);
        m.scale(0.1, (height * -(1.0 / 1280.0)) + (1779.4 / 1280.0), 0.1);
        out.xlu.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, "gBigMirror1DL")), m.to_mat4()));
        if let Some(l) = self.lift {
            let mut m = MtxF::set_translate_rotate_yxz(l.x, height, l.z, [0, 0, 0]);
            m.scale(0.1, 0.1, 0.1);
            out.xlu.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, "gBigMirror2DL")), m.to_mat4()));
        }
    }
}
