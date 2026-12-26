//! `En_Horse_Ganon` (`ovl_En_Horse_Ganon/z_en_horse_ganon.c`): Ganondorf's horse as an actor of its
//! own, which no scene places and nothing spawns (the cutscenes' is `En_Viewer`'s). It's
//! `En_Horse_Zelda` but for what's here; the code is `crate::en_horse_zelda`'s, ported whole.
//!
//! Params: none read.
//! Flags: none.

use oot_game::actor::ACTOR_FLAG_UPDATE_CULLING_DISABLED;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};

/// `ACTOR_EN_HORSE_GANON` (`actor_table.h`: 0x0042).
pub const ACTOR_EN_HORSE_GANON: i16 = 0x0042;
pub const OBJECT: &str = "object_horse_ganon";

/// `En_Horse_Ganon_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_EN_HORSE_GANON, name: "En_Horse_Ganon", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

pub const PARAMS: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// En_Horse_Ganon's configuration (docs/adr/0066-the-actor-schema.md): none.
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[PARAMS], flags: &[], todo: false, objects: &[], texts: &[] };

/// `D_80A69248`, the speed 7 at each.
pub const D_80A69248: [[i16; 3]; 14] = [
    [0x09B8, 0x0126, 0x0E2C],
    [0x0C11, 0x017A, 0x1269],
    [0x064E, -0x0105, 0x1DAC],
    [0x02F2, -0x00BB, 0x244F],
    [-0x0692, -0x01F4, 0x3122],
    [-0x0CD8, -0x01F4, 0x32D5],
    [-0x1416, -0x01A1, 0x2D6E],
    [-0x16A2, -0x01D9, 0x2565],
    [-0x1A6D, -0x01F4, 0x20AC],
    [-0x19DB, -0x0189, 0x1B07],
    [-0x1449, 0x007C, 0x1539],
    [-0x0B9A, 0x0002, 0x11B9],
    [-0x0B85, -0x0023, 0x11AF],
    [-0x0773, -0x002F, 0x0BA2],
];

/// `sAnimations`, `splaySpeeds`.
pub const S_ANIMATIONS: [&str; 6] = ["gHorseGanonIdleAnim", "gHorseGanonWhinnyAnim", "gHorseGanonWalkingAnim", "gHorseGanonTrottingAnim", "gHorseGanonGallopingAnim", "gHorseGanonRearingAnim"];
pub const S_PLAY_SPEEDS: [f32; 6] = [2.0 / 3.0, 2.0 / 3.0, 1.0, 1.0, 1.0, 2.0 / 3.0];
/// `D_80A692B8`: the walk's hoof frames.
pub const D_80A692B8: [i32; 2] = [0, 16];
