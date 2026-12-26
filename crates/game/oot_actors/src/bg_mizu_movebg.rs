//! `Bg_Mizu_Movebg` (`ovl_Bg_Mizu_Movebg/z_bg_mizu_movebg.c`): what moves in the Water Temple:
//! DynaPoly actors of `object_mizu_objects`.
//!
//! - 0, 1 and 2, the floating platforms outside the central pillar, in the west and inside the
//!   pillar: 15 above the water, no lower than 700 (710 in the west) under their homes.
//! - 3, the dragon statue before the boss's room, with a hookshot target (`Obj_Hsblock`) in its
//!   mouth: 115.2 down with the water at its first or second floor, up with it at the third.
//! - 4, 5 and 6, the dragon statues with a target of the puzzles: 115.2 up while their switch flag
//!   is set.
//! - 7, the hookshot platforms of the cavern of falling water: along a path, `speed` tenths a
//!   frame, from its end back to its start at once.
//!
//! They move at 1 a frame, one of them at a time sounding (`NA_SE_EV_ELEVATOR_MOVE`,
//! `NA_SE_EV_ROLL_STAND_2`): the overlay's static `D_8089EE40`.
//!
//! The whole overlay is ported.
//!
//! The original's: the Water Temple's rooms 0 (0x1FFF, 0x3FFF, 0x0FD9), 1 (0x2FFF), 3 (0x4FDA),
//! 5 (eight of type 7) and 6 (three 0x5FF1).
//!
//! Params: `type` bits 12 to 15; `switchFlag` bits 0 to 5 (types 4 to 6); `speed` bits 4 to 7 (type
//! 7's, and not 0 for a statue to sound); `path` bits 8 to 11 and `point` bits 0 to 3 (type 7).
//! Flags: reads switch flags 0x1C, 0x1D and 0x1E, the water's (type 3), and `switchFlag` (types 4
//! to 6).

use eng_collision::dyna::DYNA_TRANSFORM_POS;
use eng_gfx::{DrawCmd, DrawParams, MeshKey};
use eng_math::{cos_s, sin_s, step_to_f};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_ATTENTION_ENABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::pack::{MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_mizu::{self, NA_SE_EV_ELEVATOR_MOVE, NA_SE_EV_ROLL_STAND_2, OBJECT, WATER_TEMPLE_WATER_F1_FLAG, WATER_TEMPLE_WATER_F2_FLAG, WATER_TEMPLE_WATER_F3_FLAG};
use crate::bg_mori::{actor_base, set_bg_actor, source};
use crate::en_ba::func_80035844;
use crate::obj_hsblock::ACTOR_OBJ_HSBLOCK;

/// `ACTOR_BG_MIZU_MOVEBG` (`actor_table.h`: 0x0064).
pub const ACTOR_BG_MIZU_MOVEBG: i16 = 0x0064;

/// `Bg_Mizu_Movebg_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_BG_MIZU_MOVEBG, name: "Bg_Mizu_Movebg", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `BgMizuMovebgType`.
pub const FLOATING_PLATFORM_OUTSIDE_CENTER_PILLAR: i16 = 0;
pub const FLOATING_PLATFORM_WEST: i16 = 1;
pub const FLOATING_PLATFORM_INSIDE_CENTER_PILLAR: i16 = 2;
pub const DRAGON_STATUE_BOSS_ROOM: i16 = 3;
pub const DRAGON_STATUE_2: i16 = 4;
pub const DRAGON_STATUE_4: i16 = 6;
pub const HOOKSHOT_PLATFORM: i16 = 7;

/// `MOVEBG_TYPE`, `MOVEBG_FLAGS`, `MOVEBG_PATH_ID`, `MOVEBG_POINT_ID`, `MOVEBG_SPEED`.
pub const TYPE: Field = Field::params(
    "type",
    12,
    4,
    Kind::Named(&[
        (0, "floating platform outside the central pillar"),
        (1, "floating platform, west"),
        (2, "floating platform inside the central pillar"),
        (3, "dragon statue before the boss's room"),
        (4, "dragon statue (2)"),
        (5, "dragon statue (3)"),
        (6, "dragon statue (4)"),
        (7, "hookshot platform on a path"),
    ]),
    "what it is",
);
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "raises the statue").when("type", &[4, 5, 6]);
pub const PATH_ID: Field = Field::params("path", 8, 4, Kind::PathIndex, "the path it goes along").when("type", &[7]);
pub const POINT_ID: Field = Field::params("point", 0, 4, Kind::Range(0, 15), "the path's point it starts at").when("type", &[7]);
pub const SPEED: Field = Field::params("speed", 4, 4, Kind::Range(0, 15), "a platform's speed, in tenths a frame; 0: a statue moves silently").when("type", &[3, 7]);

pub const UNUSED: Field = Field::params("unused", 0, 12, Kind::Unused, "read by nothing").when("type", &[0, 1, 2]);
pub const UNUSED_STATUE: Field = Field::params("unused (statue 3)", 0, 4, Kind::Unused, "read by nothing").when("type", &[3]);
pub const UNUSED_STATUE_8: Field = Field::params("unused (statue 3, bits 8 to 11)", 8, 4, Kind::Unused, "read by nothing").when("type", &[3]);
pub const UNUSED_6: Field = Field::params("unused (statues 4 to 6)", 6, 6, Kind::Unused, "read by nothing").when("type", &[4, 5, 6]);

/// Bg_Mizu_Movebg's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[TYPE, SWITCH_FLAG, PATH_ID, POINT_ID, SPEED, UNUSED, UNUSED_STATUE, UNUSED_STATUE_8, UNUSED_6],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).reads().note("types 4 to 6: up while it's set"),
        FlagUse::new(Flag::Switch("0x1C")).reads().note("type 3: the water at the first floor, down"),
        FlagUse::new(Flag::Switch("0x1D")).reads().note("type 3: the water at the second floor, down"),
        FlagUse::new(Flag::Switch("0x1E")).reads().note("type 3: the water at the third floor, up"),
    ],
    todo: false,
    objects: &[ObjectNeed::new("object_d_hsblock").when("type", &[3, 4, 5, 6]).note("the hookshot target it spawns")],
    texts: &[],
};

/// `sDragonStatueBossRoomOffsetPosY`, `sOffsetPosition1` (and `2`).
pub const DRAGON_STATUE_BOSS_ROOM_OFFSET_POS_Y: [f32; 4] = [-115.200005, -115.200005, -115.200005, 0.0];
pub const OFFSET_POSITION: Vec3 = Vec3::new(0.0, 80.0, 23.0);

/// `sDLists`, `sColHeaders`, by type.
const DLS: [&str; 8] = [
    "gWaterTempleFloatingPlatformOutsideCentralPillarDL",
    "gWaterTempleFloatingPlatformWestDL",
    "gWaterTempleFloatingPlatformInsideCentralPillarDL",
    "gWaterTempleDragonStatueDL",
    "gWaterTempleDragonStatueDL",
    "gWaterTempleDragonStatueDL",
    "gWaterTempleDragonStatueDL",
    "gWaterTempleHookshotPlatformDL",
];
const COLLISIONS: [&str; 8] = [
    "gWaterTempleFloatingPlatformOutsideCentralPillarCol",
    "gWaterTempleFloatingPlatformWestCol",
    "gWaterTempleFloatingPlatformInsideCentralPillarCol",
    "gWaterTempleDragonStatueCol",
    "gWaterTempleDragonStatueCol",
    "gWaterTempleDragonStatueCol",
    "gWaterTempleDragonStatueCol",
    "gWaterTempleHookshotPlatformCol",
];

fn bake_name(dl: &str) -> String {
    format!("Bg_Mizu_Movebg/{dl}")
}

/// The five models.
pub fn bakes() -> Vec<MeshBake> {
    [DLS[0], DLS[1], DLS[2], DLS[3], DLS[7]].into_iter().map(|dl| bg_mizu::wall_bake(&bake_name(dl), dl)).collect()
}

/// The overlay's static `D_8089EE40`: bit 0 a platform sounds, bit 1 a statue does.
#[derive(Debug, Default)]
pub struct Statics {
    pub d_8089ee40: u8,
}

pub struct BgMizuMovebg {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub home_y: f32,
    /// `scrollAlpha1` to `4`.
    pub scroll_alphas: [i32; 4],
    /// Which of `D_8089EE40`'s bits it holds.
    pub sfx_flags: u8,
    pub waypoint_id: usize,
}

impl BgMizuMovebg {
    /// `MOVEBG_TYPE`: past 7 the C reads past its tables; 7 here.
    pub fn ty(&self) -> i16 {
        TYPE.get(self.actor.params).min(HOOKSHOT_PLATFORM)
    }

    /// `BgMizuMovebg_GetDragonStatueBossRoomOffsetIndex`'s offset.
    fn boss_room_offset(play: &PlayState) -> f32 {
        let i = if play.flags.get_switch(WATER_TEMPLE_WATER_F1_FLAG) {
            1
        } else if play.flags.get_switch(WATER_TEMPLE_WATER_F2_FLAG) {
            2
        } else if play.flags.get_switch(WATER_TEMPLE_WATER_F3_FLAG) {
            3
        } else {
            1
        };
        DRAGON_STATUE_BOSS_ROOM_OFFSET_POS_Y[i]
    }

    /// The path's point `i` (`BgMizuMovebg_SetPosFromPath`), and how many it has.
    fn path_point(&self, play: &PlayState, i: usize) -> Option<(Vec3, usize)> {
        let path = play.setup_path_list().get(PATH_ID.get(self.actor.params) as usize)?;
        let p = path.points.get(i)?;
        Some((Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32), path.count()))
    }

    /// A floating platform's height: 15 above the water, `depth` under its home at the lowest.
    fn float(&mut self, play: &PlayState) {
        let depth = if self.ty() == FLOATING_PLATFORM_WEST { 710.0 } else { 700.0 };
        let target_pos_y = bg_mizu::water_level(play) + 15.0;
        self.actor.world_pos.y = if target_pos_y < self.home_y - depth { self.home_y - depth } else { target_pos_y };
    }

    /// The target in a statue's mouth, in the room.
    fn mouth(&self) -> Vec3 {
        let yaw = self.actor.world_rot.y;
        let (sin, cos) = (sin_s(yaw), cos_s(yaw));
        self.actor.world_pos + Vec3::new(OFFSET_POSITION.z * sin, OFFSET_POSITION.y, OFFSET_POSITION.z * cos)
    }

    /// `BgMizuMovebg_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.culling_volume_scale = 1500.0;
        actor.culling_volume_downward = 1100.0;
        actor.culling_volume_distance = 1000.0;
        actor.scale = Vec3::splat(0.1);
        let home_y = actor.world_pos.y;
        let mut this = BgMizuMovebg { actor, bg: 0, home_y, scroll_alphas: [0; 4], sfx_flags: 0, waypoint_id: 0 };
        let ty = this.ty();
        this.bg = set_bg_actor(play, &this.actor, OBJECT, COLLISIONS[ty as usize], DYNA_TRANSFORM_POS);
        match ty {
            FLOATING_PLATFORM_OUTSIDE_CENTER_PILLAR..=FLOATING_PLATFORM_INSIDE_CENTER_PILLAR => this.float(play),
            DRAGON_STATUE_BOSS_ROOM => this.actor.world_pos.y = home_y + Self::boss_room_offset(play),
            DRAGON_STATUE_2..=DRAGON_STATUE_4 => {
                if play.flags.get_switch(SWITCH_FLAG.value(this.actor.params)) {
                    this.actor.world_pos.y = (home_y as f64 + 115.19999999999999) as f32;
                }
            }
            _ => {
                this.scroll_alphas = [160; 4];
                this.waypoint_id = POINT_ID.get(this.actor.params) as usize;
                if let Some((p, _)) = this.path_point(play, this.waypoint_id) {
                    this.actor.world_pos = p;
                }
            }
        }
        if (DRAGON_STATUE_BOSS_ROOM..=DRAGON_STATUE_4).contains(&ty) {
            let (pos, r) = (this.mouth(), this.actor.world_rot);
            if play.actor_spawn_as_child(&mut this.actor, ACTOR_OBJ_HSBLOCK, pos, [r.x, r.y, r.z], 2).is_err() {
                this.actor.kill();
            }
        }
        play.col.dyna.set_source(this.bg, source(&this.actor));
        Box::new(this)
    }

    /// Takes `D_8089EE40`'s `bit` if it's free and `speed` isn't 0; whether it holds it.
    fn take_sound(&mut self, play: &mut PlayState, bit: u8) -> bool {
        let s = play.overlay_static::<Statics>(ACTOR_BG_MIZU_MOVEBG);
        // MOVEBG_SPEED of any type's params, a statue's switch flag's high bits among them.
        if s.d_8089ee40 & bit == 0 && SPEED.get(self.actor.params) != 0 {
            s.d_8089ee40 |= bit;
            self.sfx_flags |= bit;
        }
        self.sfx_flags & bit != 0
    }

    /// `BgMizuMovebg_UpdateMain`.
    fn update_main(&mut self, play: &mut PlayState) {
        self.scroll_alphas = bg_mizu::scroll_alphas(play);
        let ty = self.ty();
        if ty <= FLOATING_PLATFORM_INSIDE_CENTER_PILLAR {
            self.float(play);
            return;
        }
        let boss_room = ty == DRAGON_STATUE_BOSS_ROOM;
        let target_pos_y = if boss_room {
            self.home_y + Self::boss_room_offset(play)
        } else if play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) {
            self.home_y + 115.200005
        } else {
            self.home_y
        };
        if !step_to_f(&mut self.actor.world_pos.y, target_pos_y, 1.0) && self.take_sound(play, 2) {
            if boss_room && self.actor.room == 0 {
                self.actor.play_sfx_flagged(NA_SE_EV_ELEVATOR_MOVE - SFX_FLAG);
            } else {
                self.actor.play_sfx_flagged_centered2(NA_SE_EV_ELEVATOR_MOVE - SFX_FLAG);
            }
        }
        if play.room_ctx.cur.num == self.actor.room {
            let mouth = self.mouth();
            if let Some(c) = self.actor.child.and_then(|h| play.actors.actor_mut(h)) {
                c.world_pos = mouth;
                c.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
            }
        }
    }

    /// `BgMizuMovebg_UpdateHookshotPlatform`.
    fn update_hookshot_platform(&mut self, play: &mut PlayState) {
        self.actor.speed_xz = SPEED.get(self.actor.params) as f32 * 0.1;
        if let Some((waypoint, count)) = self.path_point(play, self.waypoint_id) {
            let dist = self.actor.world_pos.distance(waypoint);
            if dist < self.actor.speed_xz {
                self.actor.speed_xz = dist;
            }
            let [x, y] = func_80035844(self.actor.world_pos, waypoint, true);
            self.actor.world_rot.x = x;
            self.actor.world_rot.y = y;
            self.actor.move_xyz();
            let d = (waypoint - self.actor.world_pos).abs();
            if d.x < 2.0 && d.y < 2.0 && d.z < 2.0 {
                self.waypoint_id += 1;
                if self.waypoint_id >= count {
                    self.waypoint_id = 0;
                    if let Some((p, _)) = self.path_point(play, 0) {
                        self.actor.world_pos = p;
                    }
                }
            }
        }
        if self.take_sound(play, 1) {
            self.actor.play_sfx_flagged_centered2(NA_SE_EV_ROLL_STAND_2 - SFX_FLAG);
        }
    }
}

impl ActorImpl for BgMizuMovebg {
    actor_base!();

    /// `BgMizuMovebg_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
        play.overlay_static::<Statics>(ACTOR_BG_MIZU_MOVEBG).d_8089ee40 &= !self.sfx_flags;
    }
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != eng_collision::dyna::BG_ACTOR_MAX).then_some(self.bg)
    }

    /// `BgMizuMovebg_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.ty() == HOOKSHOT_PLATFORM { self.update_hookshot_platform(play) } else { self.update_main(play) }
        play.col.dyna.set_source(self.bg, source(&self.actor));
    }

    /// `BgMizuMovebg_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let sv = bg_mizu::wall_segments(play.gameplay_frames, self.scroll_alphas);
        let mesh = MeshKey::named(keys::bake(&bake_name(DLS[self.ty() as usize])));
        out.opa.push(DrawCmd { mesh, transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
