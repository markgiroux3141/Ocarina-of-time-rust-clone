//! `Door_Killer` (`ovl_Door_Killer/z_door_killer.c`): the false door: it stands against a wall
//! looking like a real one and falls on whoever opens it; and the four pieces it breaks into.
//!
//! Placed three times, all in the Fire Temple's room 10 (the maze of fire walls): two with no switch
//! flag, and one with 0x12 over a wall to be bombed (`Bg_Hidan_Kowarerukabe`) with the same flag.
//!
//! - **Waiting** (`DoorKiller_Wait`): Link within 20 either side and 50 in front of it, facing it, is
//!   offered to open it (`doorType` `PLAYER_DOORTYPE_FAKE`): A, and he takes hold of it as of any door
//!   (`Player_ActionHandler_1`). A blow of a sword's cut, a stick, an arrow, a slingshot's seed or
//!   the hookshot sets it off too.
//! - **Falling:** 10 frames on (`DoorKiller_WaitBeforeWobble`) it wobbles for 16
//!   (`DoorKiller_Wobble`), falls (`DoorKiller_FallOver`, 8: Link under it takes 16 and is knocked
//!   back; else it hits the ground) and gets up again (`DoorKiller_RiseBackUp`, 16). It can't be hurt
//!   meanwhile.
//! - **Broken** (`DoorKiller_SpawnRubble`) by the hammer's swing or an explosion (`sJntSphInit`: 80
//!   round it): four pieces of itself (`params` 1 to 4) thrown forwards, tumbling, for 80 frames,
//!   flickering for the last 20 (`DoorKiller_FallAsRubble`); its switch flag is set
//!   (`DoorKiller_Die`), and it's not there again while that's set.
//!
//! Its skeleton (`object_door_killer_Skel_001BC8`: seven slats) is never animated: its limbs are
//! turned by the timers. Its picture is the first of `sDoorTextures` whose object the room has: the
//! Fire, Water or Shadow Temple's door, or the wooden one (`gameplay_keep`, always there).
//!
//! The whole overlay is ported (the segment juggling of `DoorKiller_UpdateTexture` is the bakes').
//!
//! **@bug (game)**, kept: `DoorKiller_Init` looks through `sDoorTextures` until it finds an object, off
//! its end if there were none (`gameplay_keep` always is); the hammer's jump attack
//! (`DMG_HAMMER_JUMP`) isn't in its cylinder's `0x0001FFEE`: it does nothing to it.
//!
//! Params: `params & 0xFF` 0 the door, 1 to 4 a broken piece (its own, never placed); `(params >> 8)
//! & 0x3F` the switch flag; the top two bits set in the game's data, unread.
//! Flags: the switch flag, unless it's 0x3F: read at init (set: no door), set as it breaks.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::{Cylinder16, Sphere16};
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile, actor_get_collided_explosive, actor_set_player_knockback_large, audio_play_actor_sfx2, player_play_sfx};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::NA_SE_PL_BODY_HIT;
use oot_game::collision_check::*;
use oot_game::gbi::setup_dl;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::player::{PLAYER_DOORTYPE_FAKE, Player};

/// `ACTOR_DOOR_KILLER` (`actor_table.h`: 0x01C1).
pub const ACTOR_DOOR_KILLER: i16 = 0x01C1;
/// `OBJECT_DOOR_KILLER` (`object_table.h`: 0x018E).
pub const OBJECT: &str = "object_door_killer";
const SKEL: &str = "object_door_killer_Skel_001BC8";
/// `jointTable[9]`: the root's position and 8 limbs.
pub const JOINT_COUNT: usize = 9;

/// `Door_Killer_Profile`: `ACTORCAT_BG`, `FLAGS` (always updating); no draw till it's found its
/// picture.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_DOOR_KILLER, name: "Door_Killer", category: ACTORCAT_BG, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `DoorKillerBehaviour`.
pub const DOOR_KILLER_DOOR: i16 = 0;
pub const DOOR_KILLER_RUBBLE_PIECE_1: i16 = 1;
pub const DOOR_KILLER_RUBBLE_PIECE_2: i16 = 2;
pub const DOOR_KILLER_RUBBLE_PIECE_3: i16 = 3;
pub const DOOR_KILLER_RUBBLE_PIECE_4: i16 = 4;

/// `PARAMS_GET_U(params, 0, 8)`.
pub const BEHAVIOUR: Field = Field::params(
    "params & 0xFF",
    0,
    8,
    Kind::Named(&[
        (0, "DOOR_KILLER_DOOR: the false door"),
        (1, "DOOR_KILLER_RUBBLE_PIECE_1: a broken piece (its own)"),
        (2, "DOOR_KILLER_RUBBLE_PIECE_2: a broken piece (its own)"),
        (3, "DOOR_KILLER_RUBBLE_PIECE_3: a broken piece (its own)"),
        (4, "DOOR_KILLER_RUBBLE_PIECE_4: a broken piece (its own)"),
    ]),
    "the door, or a piece of a broken one",
);
/// `PARAMS_GET_U(params, 8, 6)`.
pub const SWITCH_FLAG: Field = Field::params("(params >> 8) & 0x3F", 8, 6, Kind::SwitchFlag, "set once it's broken, and then there's no door; 0x3F none");
/// The top two bits, set in the game's data.
pub const UNREAD: Field = Field::params("params >> 14 (unread)", 14, 2, Kind::Unused, "nothing");

/// Door_Killer's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[BEHAVIOUR, SWITCH_FLAG, UNREAD],
    flags: &[FlagUse::new(Flag::Switch("(params >> 8) & 0x3F")).reads().sets().note("unless it's 0x3F")],
    todo: false,
    objects: &[ObjectNeed::new("gameplay_keep").note("its picture: object_hidan_objects', object_mizu_objects' or object_haka_door's if the room has one, else the wooden door's")],
    texts: &[],
};

// The sounds (`include/tables/sfx/enemybank_table.h`).
/// `NA_SE_EN_KDOOR_WAVE` (0x39DB).
pub const NA_SE_EN_KDOOR_WAVE: u16 = 0x39DB;
/// `NA_SE_EN_KDOOR_HIT` (0x39DC).
pub const NA_SE_EN_KDOOR_HIT: u16 = 0x39DC;
/// `NA_SE_EN_KDOOR_BREAK` (0x39DD).
pub const NA_SE_EN_KDOOR_BREAK: u16 = 0x39DD;
/// `NA_SE_EN_KDOOR_HIT_GND` (0x39DE).
pub const NA_SE_EN_KDOOR_HIT_GND: u16 = 0x39DE;

/// `sCylinderInit`: what Link's blows meet (its AT is never set); 20 by 100.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_METAL, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x10 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0001_FFEE, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    dim: Cylinder16 { radius: 20, height: 100, y_shift: 0, pos: [0, 0, 0] },
};

/// `sJntSphElementsInit`: explosions.
const JNT_SPH_ELEMENTS: [ColliderJntSphElementInit; 1] = [ColliderJntSphElementInit {
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x0000_0008, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags: ACELEM_ON,
        oc_elem_flags: OCELEM_NONE,
    },
    limb: 0,
    model_sphere: Sphere16 { center: [0, 0, 0], radius: 100 },
    scale: 100,
}];

/// `sJntSphInit`.
const JNT_SPH_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_JNTSPH };

/// `sDoorTextures`: the object (`object_table.h`'s ids), its file and the door's picture in it.
pub const DOOR_PICTURES: [(i16, &str, &str); 4] = [
    (0x002C, "object_hidan_objects", "gFireTempleDoorKillerTex"),
    (0x0059, "object_mizu_objects", "object_mizu_objects_Tex_0035C0"),
    (0x0187, "object_haka_door", "object_haka_door_Tex_000000"),
    (0x0001, "gameplay_keep", "gWoodenDoorTex"),
];
/// `DoorKiller_DrawRubble`'s `dLists`.
const RUBBLE_DLISTS: [&str; 4] = ["object_door_killer_DL_001250", "object_door_killer_DL_001550", "object_door_killer_DL_0017B8", "object_door_killer_DL_001A58"];

/// The door with `sDoorTextures[texture]`.
pub fn door_bake(texture: usize) -> String {
    format!("Door_Killer/door{texture}")
}
/// The broken piece `piece` (0 to 3) with `sDoorTextures[texture]`.
pub fn rubble_bake(piece: usize, texture: usize) -> String {
    format!("Door_Killer/rubble{piece}_{texture}")
}

const SEG_PICTURE: u8 = 0x08;
const SEG_SETUP: u8 = 0x0A;

/// The door (`Gfx_SetupDL_37Opa`) and its four pieces (`Gfx_DrawDListOpa`'s `Gfx_SetupDL_25Opa`)
/// with each picture.
pub fn bakes() -> Vec<MeshBake> {
    let mut setup = setup_dl::setup_dl_37();
    setup.end();
    let mut v = Vec::new();
    for (t, (_, file, tex)) in DOOR_PICTURES.iter().enumerate() {
        let picture = (SEG_PICTURE, BakeSegment::Texture { file: (*file).into(), symbol: (*tex).into() });
        v.push(MeshBake {
            name: door_bake(t),
            object: OBJECT.into(),
            segments: vec![(SEG_SETUP, BakeSegment::Commands(setup.0.clone())), picture.clone()],
            prelude: vec![SEG_SETUP],
            body: BakeBody::Skeleton { file: OBJECT.into(), symbol: SKEL.into(), limbs: Vec::new() },
        });
        for (piece, dlist) in RUBBLE_DLISTS.iter().enumerate() {
            v.push(MeshBake {
                name: rubble_bake(piece, t),
                object: OBJECT.into(),
                segments: vec![picture.clone()],
                prelude: Vec::new(),
                body: BakeBody::DLists(vec![(OBJECT.into(), (*dlist).into())]),
            });
        }
    }
    v
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `DoorKiller_WaitForObject`.
    WaitForObject,
    /// `DoorKiller_Wait`.
    Wait,
    /// `DoorKiller_WaitBeforeWobble`.
    WaitBeforeWobble,
    /// `DoorKiller_Wobble`.
    Wobble,
    /// `DoorKiller_FallOver`.
    FallOver,
    /// `DoorKiller_RiseBackUp`.
    RiseBackUp,
    /// `DoorKiller_Die`.
    Die,
    /// `DoorKiller_FallAsRubble`.
    FallAsRubble,
}

pub struct DoorKiller {
    pub actor: Actor,
    skeleton: Option<Arc<Skeleton>>,
    /// `DOOR_ACTOR_BASE`: the opening Link plays, and that he's playing it (his, `PlayRequest`).
    pub open_anim: u8,
    pub player_is_opening: bool,
    /// `jointTable`: the root's position, the door's turn (1) and its slats' (2 to 8).
    pub joint_table: [[i16; 3]; JOINT_COUNT],
    pub collider_cylinder: ColliderCylinder,
    pub collider_jnt_sph: ColliderJntSph,
    /// Bit 0: this fall has hit Link, or the ground.
    pub has_hit_player_or_ground: u16,
    pub timer: u16,
    /// `requiredObjectSlot`, `textureEntryIndex`: its picture's object, `sDoorTextures`' entry.
    pub required_object_slot: usize,
    pub texture_entry_index: usize,
    pub action: Action,
}

impl DoorKiller {
    /// `DoorKiller_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // @bug (game): off the table's end were there none; gameplay_keep, the last, always is.
        let found = DOOR_PICTURES.iter().enumerate().find_map(|(i, t)| play.object_ctx.get_index(t.0).map(|slot| (i, slot)));
        let (texture_entry_index, required_object_slot) = found.unwrap_or((DOOR_PICTURES.len() - 1, 0));
        actor.shape_init(0.0, oot_game::shadow::ShadowDraw::None, 0.0);
        actor.scale = Vec3::splat(0.01);
        let skeleton = play.assets.clone().and_then(|a| a.skeleton(OBJECT, SKEL).map_err(|e| log::error!("Door_Killer: {e:#}")).ok());
        let mut d = DoorKiller {
            actor,
            skeleton,
            open_anim: 0,
            player_is_opening: false,
            joint_table: [[0; 3]; JOINT_COUNT],
            collider_cylinder: ColliderCylinder::new(&CYLINDER_INIT),
            collider_jnt_sph: ColliderJntSph::new(&JNT_SPH_INIT, &JNT_SPH_ELEMENTS),
            has_hit_player_or_ground: 0,
            timer: 0,
            required_object_slot,
            texture_entry_index,
            action: Action::WaitForObject,
        };
        match BEHAVIOUR.get(d.actor.params) {
            DOOR_KILLER_DOOR => {
                d.wait_for_object(play);
                // The whole door's turn.
                d.joint_table[1] = [0x4000, 0, 0x4000];
                let p = d.actor.world_pos;
                d.collider_jnt_sph.elements[0].dim.world_sphere = Sphere16 { center: [p.x as i32 as i16, (p.y as i32 as i16).wrapping_add(50), p.z as i32 as i16], radius: 80 };
                let flag = SWITCH_FLAG.get(d.actor.params);
                if flag != 0x3F && play.flags.get_switch(flag as i32) {
                    d.actor.kill();
                }
            }
            DOOR_KILLER_RUBBLE_PIECE_1..=DOOR_KILLER_RUBBLE_PIECE_4 => {
                d.wait_for_object(play);
                d.actor.gravity = -0.6;
                d.actor.min_velocity_y = -6.0;
                // Thrown forwards, a little either side.
                let rand_f = play.rand.centered_float(8.0);
                let forwards = play.rand.zero_float(8.0);
                let (sin, cos) = (sin_s(d.actor.world_rot.y), cos_s(d.actor.world_rot.y));
                d.actor.velocity.x = cos * rand_f + sin * forwards;
                d.actor.velocity.z = -sin * rand_f + cos * forwards;
                d.actor.velocity.y = play.rand.zero_float(4.0) + 4.0;
                // world.rot: how it tumbles, a frame.
                d.actor.world_rot.x = play.rand.centered_float(0x1000 as f32) as i32 as i16;
                d.actor.world_rot.y = play.rand.centered_float(0x1000 as f32) as i32 as i16;
                d.actor.world_rot.z = play.rand.centered_float(0x1000 as f32) as i32 as i16;
                d.timer = 80;
            }
            _ => {}
        }
        Box::new(d)
    }

    /// `DoorKiller_WaitForObject`: its picture's object loaded (from then on it's drawn).
    fn wait_for_object(&mut self, play: &mut PlayState) {
        if play.object_ctx.is_loaded(self.required_object_slot) {
            match BEHAVIOUR.get(self.actor.params) {
                DOOR_KILLER_DOOR => self.action = Action::Wait,
                DOOR_KILLER_RUBBLE_PIECE_1..=DOOR_KILLER_RUBBLE_PIECE_4 => self.action = Action::FallAsRubble,
                _ => {}
            }
        }
    }

    /// `DoorKiller_SpawnRubble`, and its breaking's sound.
    fn break_up(&mut self, play: &mut PlayState) {
        let p = self.actor.world_pos;
        let r = self.actor.shape_rot;
        for (offset, piece) in [
            (Vec3::new(0.0, 9.0, 0.0), DOOR_KILLER_RUBBLE_PIECE_1),
            (Vec3::new(7.88, 39.8, 0.0), DOOR_KILLER_RUBBLE_PIECE_2),
            (Vec3::new(-15.86, 61.98, 0.0), DOOR_KILLER_RUBBLE_PIECE_3),
            (Vec3::new(3.72, 85.1, 0.0), DOOR_KILLER_RUBBLE_PIECE_4),
        ] {
            let _ = play.actor_spawn(ACTOR_DOOR_KILLER, p + offset, [r.x, r.y, r.z], piece);
        }
        self.action = Action::Die;
        play.sfx_source_play_sfx_at_fixed_world_pos(p, 20, NA_SE_EN_KDOOR_BREAK);
    }

    /// `DoorKiller_FallAsRubble`.
    fn fall_as_rubble(&mut self) {
        self.actor.velocity.y += self.actor.gravity;
        if self.actor.velocity.y < self.actor.min_velocity_y {
            self.actor.velocity.y = self.actor.min_velocity_y;
        }
        self.actor.velocity.x *= 0.98;
        self.actor.velocity.z *= 0.98;
        let (shape, spin) = (&mut self.actor.shape_rot, self.actor.world_rot);
        shape.x = shape.x.wrapping_add(spin.x);
        shape.y = shape.y.wrapping_add(spin.y);
        shape.z = shape.z.wrapping_add(spin.z);
        if self.timer != 0 {
            self.timer -= 1;
        } else {
            self.actor.kill();
        }
        self.actor.update_pos();
    }

    /// `DoorKiller_SetAC`.
    fn set_ac(&mut self, play: &mut PlayState) {
        self.collider_cylinder.update(&self.actor);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider_cylinder);
        play.collision_check_set_ac(&self.actor, 1, &mut self.collider_jnt_sph);
    }

    /// `DoorKiller_Die`: its switch flag set, and gone.
    fn die(&mut self, play: &mut PlayState) {
        let switch_flag = SWITCH_FLAG.get(self.actor.params);
        if switch_flag != 0x3F {
            play.flags.set_switch(switch_flag as i32);
        }
        self.actor.kill();
    }

    /// The slats' (`jointTable[2..9]`) turn on `axis`.
    fn bend(&mut self, axis: usize, rotation: i16) {
        for j in &mut self.joint_table[2..] {
            j[axis] = rotation;
        }
    }

    /// `(s16)(Math_SinS(timer * 0x2000) * timer * 100.0f)`: the wobble, dying down.
    fn wobble_angle(&self) -> i16 {
        (sin_s((self.timer as i32 * 0x2000) as i16) * self.timer as f32 * 100.0) as i32 as i16
    }

    /// `DoorKiller_RiseBackUp`.
    fn rise_back_up(&mut self, play: &mut PlayState) {
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.action = Action::Wait;
            self.timer = 16;
            self.set_ac(play);
            return;
        }
        let t = self.timer as i32;
        self.actor.shape_rot.x = if t >= 8 { (t * 0x800 - 0x4000) as i16 } else { 0 };
        let rotation = match t {
            12.. => -t * -500 - 8000,
            8..=11 => -2000,
            5..=7 => t * -500 + 2000,
            _ => 0,
        };
        self.bend(2, -rotation as i16);
        if t < 8 {
            let rotation = self.wobble_angle();
            self.bend(1, rotation);
        }
    }

    /// `DoorKiller_FallOver`: down onto the floor, by where Link is rather than its collider.
    fn fall_over(&mut self, play: &mut PlayState) {
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.action = Action::RiseBackUp;
            self.timer = 16;
            return;
        }
        let t = self.timer as i32;
        self.actor.shape_rot.x = if t >= 4 { (0x8000 - t * 0x1000) as i16 } else { 0x4000 };
        let rotation = match t {
            6.. => -t * -500 - 4000,
            4..=5 => -1000,
            3 => t * -500 + 1000,
            _ => 0,
        };
        self.bend(2, rotation as i16);

        if t == 4 {
            // Dust from all it's about to cover.
            let (sin, cos) = (sin_s(self.actor.world_rot.y), cos_s(self.actor.world_rot.y));
            for _ in 0..20 {
                let rand_f = play.rand.centered_float(40.0);
                let out = play.rand.zero_float(100.0);
                let offset = Vec3::new(cos * rand_f + sin * out, 0.0, -sin * rand_f + cos * out);
                let velocity = Vec3::new(offset.x * 0.2, 0.0, offset.z * 0.2);
                let accel = Vec3::new(-velocity.x * 0.1, 1.0, -velocity.z * 0.1);
                let pos = offset + self.actor.world_pos;
                play.with_ss(|s| s.func_8002865c(pos, velocity, accel, 300, 30));
            }
        }
        if self.has_hit_player_or_ground & 1 == 0
            && let Some(ph) = play.player
            && let Some(player_pos) = play.actors.actor(ph).map(|p| p.world_pos)
        {
            let rel = self.actor.world_to_actor_coords(player_pos);
            if rel.y.abs() < 20.0 && rel.x.abs() < 20.0 && rel.z < 100.0 && rel.z > 0.0 {
                self.has_hit_player_or_ground |= 1;
                actor_set_player_knockback_large(play, 6.0, self.actor.yaw_towards_player, 6.0, 0x10);
                audio_play_actor_sfx2(play, NA_SE_EN_KDOOR_HIT);
                player_play_sfx(play, ph, NA_SE_PL_BODY_HIT);
            }
        }
        if self.has_hit_player_or_ground & 1 == 0 && self.timer == 2 {
            self.has_hit_player_or_ground |= 1;
            audio_play_actor_sfx2(play, NA_SE_EN_KDOOR_HIT_GND);
        }
    }

    /// `DoorKiller_Wobble`.
    fn wobble(&mut self, play: &mut PlayState) {
        if self.timer == 16 || self.timer == 8 {
            audio_play_actor_sfx2(play, NA_SE_EN_KDOOR_WAVE);
        }
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.action = Action::FallOver;
            self.timer = 8;
            self.has_hit_player_or_ground &= !1;
            return;
        }
        let rotation = self.wobble_angle();
        self.bend(1, rotation);
        let rotation = ((-cos_s((self.timer as i32 * 0x1000) as i16) * 1000.0) as i32 + 1000) as i16;
        self.bend(2, rotation);
    }

    /// `DoorKiller_WaitBeforeWobble`.
    fn wait_before_wobble(&mut self) {
        if self.timer > 0 {
            self.timer -= 1;
        } else {
            self.timer = 16;
            self.action = Action::Wobble;
        }
    }

    /// `DoorKiller_Wait`.
    fn wait(&mut self, play: &mut PlayState) {
        // (Set by Player: `PlayRequest::OpenDoor`.)
        if self.player_is_opening {
            self.action = Action::WaitBeforeWobble;
            self.timer = 10;
            self.player_is_opening = false;
            return;
        }
        let player = play.player.and_then(|h| play.actors.actor(h)).map(|p| (p.world_pos, p.shape_rot.y));
        // DoorKiller_IsHit.
        let hit = self.collider_cylinder.info.ac_hit_elem.filter(|_| self.collider_cylinder.base.ac_flags & AC_HIT != 0);
        if let Some(hit) = hit {
            let dmg_flags = hit.at_dmg_info.dmg_flags;
            if dmg_flags & (DMG_RANGED | DMG_SLASH | DMG_DEKU_STICK) != 0 {
                self.timer = 16;
                self.action = Action::Wobble;
            } else if dmg_flags & (DMG_HAMMER_SWING | DMG_EXPLOSIVE) != 0 {
                self.break_up(play);
            }
        } else if actor_get_collided_explosive(play, &mut self.collider_jnt_sph.base).is_some() {
            self.break_up(play);
        } else if !play.player_in_cs_mode()
            && let Some((player_pos, player_yaw)) = player
        {
            let rel = self.actor.world_to_actor_coords(player_pos);
            if rel.y.abs() < 20.0 && rel.x.abs() < 20.0 && rel.z < 50.0 && rel.z > 0.0 {
                // (rel.z > 0, here for certain: the other way round.)
                let facing = i16::MIN.wrapping_sub(player_yaw.wrapping_sub(self.actor.shape_rot.y));
                if (facing as i32).abs() < 0x3000 {
                    let me = play.cur_actor;
                    if let Some(p) = play.player.and_then(|h| play.actors.downcast_mut::<Player>(h)) {
                        p.door_type = PLAYER_DOORTYPE_FAKE;
                        p.door_direction = 1;
                        p.door_actor = me;
                    }
                }
            }
        }
        self.set_ac(play);
    }
}

impl ActorImpl for DoorKiller {
    fn name(&self) -> &'static str {
        PROFILE.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `DoorKiller_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitForObject => self.wait_for_object(play),
            Action::Wait => self.wait(play),
            Action::WaitBeforeWobble => self.wait_before_wobble(),
            Action::Wobble => self.wobble(play),
            Action::FallOver => self.fall_over(play),
            Action::RiseBackUp => self.rise_back_up(play),
            Action::Die => self.die(play),
            Action::FallAsRubble => self.fall_as_rubble(),
        }
    }

    /// `actor->draw`: none till its picture's object is loaded.
    fn has_draw(&self) -> bool {
        self.action != Action::WaitForObject
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.joint_table.to_vec(), face: 0 });
        rs.switches = vec![self.timer as u32];
        rs
    }

    /// `DoorKiller_DrawDoor`, `DoorKiller_DrawRubble` (flickering for its last 20 frames).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let model = actor_draw_matrix(rs);
        if self.action == Action::FallAsRubble {
            let [timer] = rs.switches.as_slice() else { return };
            if *timer >= 20 || timer & 1 == 0 {
                let piece = (BEHAVIOUR.get(self.actor.params) - 1) as usize;
                out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&rubble_bake(piece, self.texture_entry_index))), model));
            }
        } else if let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) {
            out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&door_bake(self.texture_entry_index))), transform: model, bones: skeleton.pose(joints), params: Default::default() });
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            0 => Some(ColliderMut::Cylinder(&mut self.collider_cylinder)),
            1 => Some(ColliderMut::JntSph(&mut self.collider_jnt_sph)),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
