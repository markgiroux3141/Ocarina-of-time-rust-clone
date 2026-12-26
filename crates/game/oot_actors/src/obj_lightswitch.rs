//! `Obj_Lightswitch` (`ovl_Obj_Lightswitch/z_obj_lightswitch.c`): the sun switch, a face that wakes in the
//! mirror shield's light: `object_lightswitch`'s `object_lightswitch_DL_000260` (the face, three
//! textures) and the two rings that turn round it, `_000398` and `_000408`.
//!
//! Light (0x00200000) on its sphere turns it on as its kind has it: 0 for good, 1 on and off with each
//! new light, 2 while it's lit (and seven frames), 3 it burns away. The switch flag is set as it
//! begins (with the attention camera and a chime of the kind's) and the face takes 20 frames to
//! wake. With bit 0 set it lies on a push block it spawns (`Obj_Oshihiki` 0xFF00) and goes where
//! that's pushed; with its flag set at init it's where the beam falls.
//!
//! The whole overlay is ported. @bug (game): the burning kind's draw asks for an alpha over 0 or
//! under 255, always so: it's drawn translucent from the start.
//!
//! The original's: the Spirit Temple's rooms 4 (0x2300), 8 (0x2421, on its block), 15 (0x2030,
//! 0x3430, 0x3630, 0x0F20), 18 (0x1600), 25 (0x1700) and 26 (0x2D30); Ganon's Castle's Spirit Trial.
//!
//! Params: `onBlock` bit 0; `type` bits 4 and 5; `switchFlag` bits 8 to 13; `rot.x` its pitch.
//! Flags: reads and sets switch flag `switchFlag` (types 1 and 2 clear it too).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s, step_to_s};
use glam::Vec3;
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_SWITCH, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed, Source};
use oot_game::audio::sfx::{NA_SE_EV_TRIFORCE_FLASH, NA_SE_SY_CORRECT_CHIME, NA_SE_SY_ERROR, NA_SE_SY_TRE_BOX_APPEAR};
use oot_game::collision_check::*;
use oot_game::gbi::Dl;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};

use crate::bg_hidan::model_matrix;
use crate::bg_mori::actor_base;
use crate::jya_objects::{me, target_base, target_sphere};
use crate::obj_oshihiki::{self, ACTOR_OBJ_OSHIHIKI, PUSHBLOCK_SMALL_START_ON};
use crate::obj_switch::NA_SE_EV_FOOT_SWITCH;

/// `ACTOR_OBJ_LIGHTSWITCH` (`actor_table.h`: 0x0150).
pub const ACTOR_OBJ_LIGHTSWITCH: i16 = 0x0150;
/// `OBJECT_LIGHTSWITCH` (0x012A).
pub const OBJECT: &str = "object_lightswitch";

/// `Obj_Lightswitch_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_OBJ_LIGHTSWITCH, name: "Obj_Lightswitch", category: ACTORCAT_SWITCH, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// `ObjLightswitch_Type`.
pub const TYPE_STAY_ON: i16 = 0;
pub const TYPE_1: i16 = 1;
pub const TYPE_2: i16 = 2;
pub const TYPE_BURN: i16 = 3;

pub const ON_BLOCK: Field = Field::params("onBlock", 0, 1, Kind::Named(&[(0, "on a wall"), (1, "face up on a push block it spawns")]), "whether it's on a push block");
pub const TYPE: Field = Field::params(
    "type",
    4,
    2,
    Kind::Named(&[(0, "OBJLIGHTSWITCH_TYPE_STAY_ON"), (1, "OBJLIGHTSWITCH_TYPE_1: on and off, each new light"), (2, "OBJLIGHTSWITCH_TYPE_2: on while it's lit"), (3, "OBJLIGHTSWITCH_TYPE_BURN: it burns away")]),
    "what light does to it",
);
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 8, 6, Kind::SwitchFlag, "set as it's lit; set at init, it's on (or burned away)");

pub const ROT_X: Field = Field::rot("shape.rot.x", Source::RotX, 0, 16, Kind::Rotation, "the face's pitch (-0x4000 in room 4: it lies face up under the beam)");

/// Obj_Lightswitch's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[ON_BLOCK, TYPE, SWITCH_FLAG, ROT_X],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().sets().clears().note("set as it's lit; types 1 and 2 clear it as they go out; type 0 goes out if something else clears it")],
    todo: false,
    objects: &[ObjectNeed::new(obj_oshihiki::OBJECT)],
    texts: &[],
};

/// `FaceTextureIndex`.
pub const FACE_EYES_CLOSED: u8 = 0;
pub const FACE_EYES_OPEN: u8 = 1;
pub const FACE_EYES_OPEN_SMILING: u8 = 2;
/// `sFaceTextures`.
const FACE_TEXTURES: [&str; 3] = ["object_lightswitch_Tex_000C20", "object_lightswitch_Tex_000420", "object_lightswitch_Tex_001420"];
const RINGS: [&str; 2] = ["object_lightswitch_DL_000398", "object_lightswitch_DL_000408"];

/// `D_80B97F68`: where the one on a block is once it's been lit.
const LIT_POS: Vec3 = Vec3::new(-1707.0, 843.0, -180.0);

/// `sColChkInfoInit`.
const COL_CHK_INFO_INIT: CollisionCheckInfoInit = CollisionCheckInfoInit { health: 0, cyl_radius: 12, cyl_height: 60, mass: MASS_IMMOVABLE };

const SEG_ENV: u8 = 0x0E;
/// Segment 9: `ACTOR_SETUP_OPA_DL` (nothing) or `gActorSetupXluDL`.
const SEG_SETUP: u8 = 0x09;

fn bake_name(part: &str, xlu: bool) -> String {
    format!("Obj_Lightswitch/{part}{}", if xlu { "/xlu" } else { "" })
}

/// The face with each texture and the two rings, opaque and translucent, their env colour the draw's.
/// What's left on for the rings, drawn after the face in one list: `_000260`'s geometry mode (no
/// lighting) and prim colour, and for the second ring (which sets nothing itself) the first's
/// texture, combiner and render mode, `_000398`'s, bar its call to segment 9.
const RING_STATE: [(u32, u32); 14] = [
    (0xD700_0002, 0xFFFF_FFFF),
    (0xD9F1_FFFF, 0x0000_0000),
    (0xD9FF_FFFF, 0x0001_0400),
    (0xFA00_0000, 0x9B7D_FFFF),
    (0xE700_0000, 0x0000_0000),
    (0xFD10_0000, 0x0600_1C20),
    (0xF510_0000, 0x0705_4150),
    (0xE600_0000, 0x0000_0000),
    (0xF300_0000, 0x073F_F100),
    (0xE700_0000, 0x0000_0000),
    (0xF510_1000, 0x0005_4150),
    (0xF200_0000, 0x0007_C07C),
    (0xFC12_7E05, 0xFF17_F3FF),
    (0xE200_001C, 0xC811_3078),
];
const SEG_BEFORE: u8 = 0x0C;

pub fn bakes() -> Vec<MeshBake> {
    let mut v = Vec::new();
    for xlu in [false, true] {
        let mut setup = Dl::default();
        if xlu {
            // gActorSetupXluDL (z_actor.c): the render mode G_RM_FOG_SHADE_A, G_RM_AA_ZB_XLU_SURF2 |
            // Z_UPD; G_AC_THRESHOLD.
            setup.0.push((0xE200_001C, 0xC810_49F8));
            setup.othermode_l(0, 2, 1);
        }
        setup.end();
        let mut push = |part: &str, dl: &str, tex: &str, state: &[(u32, u32)]| {
            let mut before = Dl(state.to_vec());
            before.end();
            v.push(MeshBake {
                name: bake_name(part, xlu),
                object: OBJECT.into(),
                segments: vec![
                    (SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false }),
                    (SEG_SETUP, BakeSegment::Commands(setup.0.clone())),
                    (0x08, BakeSegment::Texture { file: OBJECT.into(), symbol: tex.into() }),
                    (SEG_BEFORE, BakeSegment::Commands(before.0)),
                ],
                prelude: vec![SEG_ENV, SEG_BEFORE],
                body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]),
            });
        };
        for (i, tex) in FACE_TEXTURES.iter().enumerate() {
            push(&format!("face{i}"), "object_lightswitch_DL_000260", tex, &[]);
        }
        for (i, dl) in RINGS.iter().enumerate() {
            push(&format!("ring{i}"), dl, FACE_TEXTURES[0], &RING_STATE);
        }
    }
    v
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Off,
    TurnOn,
    On,
    TurnOff,
    DisappearDelay,
    Disappear,
}

pub struct ObjLightswitch {
    pub actor: Actor,
    pub collider: ColliderJntSph,
    pub action: Action,
    pub timer: i16,
    pub toggle_delay: i16,
    /// `color`, `alpha`: 64 to one.
    pub color: [i16; 3],
    pub alpha: i16,
    pub flame_ring_rot: i16,
    pub flame_ring_rot_speed: i16,
    pub face_texture_index: u8,
    pub prev_frame_ac_flags: u8,
}

impl ObjLightswitch {
    fn ty(&self) -> i16 {
        TYPE.get(self.actor.params)
    }
    fn on_block(&self) -> bool {
        ON_BLOCK.get(self.actor.params) == 1
    }

    /// `ObjLightswitch_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let is_set = play.flags.get_switch(SWITCH_FLAG.value(actor.params));
        // sInitChain.
        actor.scale = Vec3::splat(0.1);
        actor.culling_volume_distance = 1000.0;
        actor.culling_volume_scale = 500.0;
        actor.culling_volume_downward = 1000.0;
        actor.set_focus(0.0);
        let mut this = ObjLightswitch {
            actor,
            collider: ColliderJntSph::new(&target_base(OC1_ON | OC1_TYPE_ALL, OC2_TYPE_2), &[target_sphere(DMG_MIR_RAY, OCELEM_ON, [0, 0, 0], 19)]),
            action: Action::Off,
            timer: 0,
            toggle_delay: 0,
            color: [0; 3],
            alpha: 0,
            flame_ring_rot: 0,
            flame_ring_rot_speed: 0,
            face_texture_index: 0,
            prev_frame_ac_flags: 0,
        };
        let mut remove_self = false;
        this.setup_off();
        if is_set {
            if this.ty() == TYPE_BURN {
                remove_self = true;
            } else {
                this.setup_on();
            }
        }
        if this.on_block() {
            let a = &mut this.actor;
            if is_set {
                a.world_pos = LIT_POS;
                a.home_pos = LIT_POS;
            }
            a.shape_rot.x = -0x4000;
            a.shape_rot.z = 0;
            a.world_rot.x = a.shape_rot.x;
            a.home_rot.x = a.shape_rot.x;
            a.world_rot.z = 0;
            a.home_rot.z = 0;
            a.flags |= ACTOR_FLAG_DRAW_CULLING_DISABLED;
            let (pos, yaw) = (a.home_pos, a.home_rot.y);
            if let Err(e) = play.actor_spawn_as_child(a, ACTOR_OBJ_OSHIHIKI, pos, [0, yaw, 0], 0xFF00u16 as i16 | PUSHBLOCK_SMALL_START_ON) {
                log::warn!("Obj_Lightswitch: Push/pull block failed to spawn: {e:?}");
                remove_self = true;
            }
        }
        // ObjLightswitch_InitCollider.
        this.collider.update_spheres(0, &model_matrix(&this.actor));
        this.actor.col_chk_info.set_info(None, &COL_CHK_INFO_INIT);
        if remove_self {
            this.actor.kill();
        }
        Box::new(this)
    }

    /// `ObjLightswitch_SetSwitchFlag`.
    fn set_switch_flag(&mut self, play: &mut PlayState) {
        let flag = SWITCH_FLAG.value(self.actor.params);
        if !play.flags.get_switch(flag) {
            play.flags.set_switch(flag);
            let sfx = match self.ty() {
                TYPE_1 => NA_SE_SY_TRE_BOX_APPEAR,
                TYPE_BURN => NA_SE_SY_ERROR,
                _ => NA_SE_SY_CORRECT_CHIME,
            };
            if let Some(me) = me(play, &self.actor) {
                play.onepoint_attention_set_sfx(me, sfx);
            }
        }
    }

    /// `ObjLightswitch_ClearSwitchFlag`.
    fn clear_switch_flag(&mut self, play: &mut PlayState) {
        let flag = SWITCH_FLAG.value(self.actor.params);
        if play.flags.get_switch(flag) {
            play.flags.unset_switch(flag);
            if self.ty() == TYPE_1
                && let Some(me) = me(play, &self.actor)
            {
                play.onepoint_attention_set_sfx(me, NA_SE_SY_TRE_BOX_APPEAR);
            }
        }
    }

    /// `ObjLightswitch_SpawnDisappearEffects`.
    fn spawn_disappear_effects(&self, play: &mut PlayState) {
        if self.alpha < 100 << 6 {
            return;
        }
        let (s, c) = (sin_s(self.actor.shape_rot.y), cos_s(self.actor.shape_rot.y));
        let x = (((1.0 - 1.0 / ((255 << 6) as f32) * self.alpha as f32) * 400.0).min(60.0) - 30.0 + 30.0) * play.rand.zero_one();
        let y = x - 30.0;
        let x = if x > 30.0 { 30.0 } else { (900.0 - (y * y)).max(100.0).sqrt() };
        let x = 2.0 * (x * (play.rand.zero_one() - 0.5));
        let z = (30.0 - x.abs()) * 0.5 + 10.0 * play.rand.zero_one();
        let wp = self.actor.world_pos;
        let pos = Vec3::new(wp.x + ((z * s) + (x * c)), wp.y + y + 10.0, wp.z + ((z * c) - (x * s)));
        play.with_ss(|ss| ss.dead_db_spawn(pos, Vec3::ZERO, Vec3::ZERO, 100, 0, [255, 255, 160, 160], [255, 0, 0], 1, 9, 1));
    }

    /// `ObjLightswitch_SetupOff`.
    fn setup_off(&mut self) {
        self.action = Action::Off;
        self.face_texture_index = FACE_EYES_CLOSED;
        self.color = [155 << 6, 125 << 6, 255 << 6];
        self.alpha = 255 << 6;
    }

    /// `ObjLightswitch_SetupTurnOn`.
    fn setup_turn_on(&mut self) {
        self.action = Action::TurnOn;
        self.toggle_delay = 100;
        self.timer = 0;
        self.face_texture_index = FACE_EYES_CLOSED;
    }

    /// `ObjLightswitch_SetupOn`.
    fn setup_on(&mut self) {
        self.action = Action::On;
        self.face_texture_index = FACE_EYES_OPEN_SMILING;
        self.color = [255 << 6; 3];
        self.alpha = 255 << 6;
        self.flame_ring_rot_speed = -0xAA;
        self.timer = 0;
    }

    /// `ObjLightswitch_SetupTurnOff`.
    fn setup_turn_off(&mut self) {
        self.action = Action::TurnOff;
        self.toggle_delay = 100;
        self.timer = 20;
        self.face_texture_index = FACE_EYES_OPEN;
    }

    /// The colour `timer` twentieths of the way on.
    fn color_by_timer(&mut self) {
        self.color[0] = self.timer * (((255 - 155) << 6) / 20) + (155 << 6);
        self.color[1] = self.timer * (((255 - 125) << 6) / 20) + (125 << 6);
    }

    /// `func_8005B198() == this->actor.category || this->toggleDelay <= 0`.
    fn seen(&self, play: &PlayState) -> bool {
        play.func_8005b198() == ACTORCAT_SWITCH as i32 || self.toggle_delay <= 0
    }

    fn hit(&self) -> bool {
        self.collider.base.ac_flags & AC_HIT != 0
    }
    /// Hit, and not the frame before.
    fn newly_hit(&self) -> bool {
        self.hit() && self.prev_frame_ac_flags & AC_HIT == 0
    }

    /// `ObjLightswitch_Off`.
    fn off(&mut self, play: &mut PlayState) {
        match self.ty() {
            TYPE_BURN => {
                if self.hit() {
                    // ObjLightswitch_SetupDisappearDelay.
                    self.action = Action::DisappearDelay;
                    self.toggle_delay = 100;
                    self.set_switch_flag(play);
                }
            }
            ty => {
                if if ty == TYPE_1 { self.newly_hit() } else { self.hit() } {
                    self.setup_turn_on();
                    self.set_switch_flag(play);
                }
            }
        }
    }

    /// `ObjLightswitch_TurnOn`.
    fn turn_on(&mut self, play: &mut PlayState) {
        if !self.seen(play) {
            return;
        }
        if self.timer == 0 {
            audio_play_actor_sfx2(play, NA_SE_EV_TRIFORCE_FLASH);
        }
        self.timer += 1;
        step_to_s(&mut self.flame_ring_rot_speed, -0xAA, 0xA);
        self.flame_ring_rot = self.flame_ring_rot.wrapping_add(self.flame_ring_rot_speed);
        self.color_by_timer();
        if self.timer >= 20 {
            self.setup_on();
        } else if self.timer == 15 {
            self.face_texture_index = FACE_EYES_OPEN;
            audio_play_actor_sfx2(play, NA_SE_EV_FOOT_SWITCH);
        }
    }

    /// `ObjLightswitch_On`.
    fn on(&mut self, play: &mut PlayState) {
        match self.ty() {
            TYPE_STAY_ON => {
                if !play.flags.get_switch(SWITCH_FLAG.value(self.actor.params)) {
                    self.setup_turn_off();
                }
            }
            TYPE_1 => {
                if self.newly_hit() {
                    self.setup_turn_off();
                    self.clear_switch_flag(play);
                }
            }
            TYPE_2 => {
                if self.hit() {
                    self.timer = 0;
                } else if self.timer >= 7 {
                    self.setup_turn_off();
                    self.clear_switch_flag(play);
                } else {
                    self.timer += 1;
                }
            }
            _ => {}
        }
        self.flame_ring_rot = self.flame_ring_rot.wrapping_add(self.flame_ring_rot_speed);
    }

    /// `ObjLightswitch_TurnOff`.
    fn turn_off(&mut self, play: &mut PlayState) {
        if self.ty() == TYPE_1 && !self.seen(play) {
            return;
        }
        self.timer -= 1;
        step_to_s(&mut self.flame_ring_rot_speed, 0, 0xA);
        self.flame_ring_rot = self.flame_ring_rot.wrapping_add(self.flame_ring_rot_speed);
        self.color_by_timer();
        if self.timer <= 0 {
            self.setup_off();
        } else if self.timer == 15 {
            self.face_texture_index = FACE_EYES_CLOSED;
            audio_play_actor_sfx2(play, NA_SE_EV_FOOT_SWITCH);
        }
    }

    /// On its block: 60 over where that is.
    fn follow_block(&mut self, play: &PlayState) {
        if let Some(c) = self.actor.child.and_then(|h| play.actors.actor(h)) {
            self.actor.world_pos = c.world_pos + Vec3::Y * 60.0;
        }
    }
}

impl ActorImpl for ObjLightswitch {
    actor_base!();

    /// `ObjLightswitch_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.toggle_delay > 0 {
            self.toggle_delay -= 1;
        }
        match self.action {
            Action::Off => self.off(play),
            Action::TurnOn => self.turn_on(play),
            Action::On => self.on(play),
            Action::TurnOff => self.turn_off(play),
            Action::DisappearDelay => {
                if self.seen(play) {
                    // ObjLightswitch_SetupDisappear.
                    self.action = Action::Disappear;
                    self.alpha = 255 << 6;
                }
            }
            Action::Disappear => {
                self.alpha -= 200;
                self.spawn_disappear_effects(play);
                if self.alpha < 0 {
                    self.actor.kill();
                }
            }
        }
        if self.actor.killed {
            return;
        }
        if self.on_block() {
            self.follow_block(play);
            self.actor.set_focus(0.0);
        }
        self.prev_frame_ac_flags = self.collider.base.ac_flags;
        self.collider.base.ac_flags &= !AC_HIT;
        play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
    }

    /// What `ObjLightswitch_Draw` writes: on a block, the sphere (where `Actor_Draw`'s matrix has it)
    /// and then the place, the block having moved.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.on_block() {
            self.collider.update_spheres(0, &model_matrix(&self.actor));
            if self.ty() != TYPE_BURN {
                self.follow_block(play);
            }
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.angles = vec![self.flame_ring_rot];
        rs
    }

    /// `ObjLightswitch_DrawOpa`, `ObjLightswitch_DrawXlu` (the burning kind).
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let xlu = self.ty() == TYPE_BURN;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ENV as usize] = Some([(self.color[0] >> 6) as u8, (self.color[1] >> 6) as u8, (self.color[2] >> 6) as u8, (self.alpha >> 6) as u8]);
        let ring = rs.angles.first().copied().unwrap_or(0);
        let face = format!("face{}", self.face_texture_index);
        for (part, turn) in [(face.as_str(), 0), ("ring0", ring), ("ring1", ring.wrapping_neg())] {
            let mut at = rs.clone();
            at.rot[2] = at.rot[2].wrapping_add(turn);
            let cmd = DrawCmd {
                mesh: MeshKey::named(keys::bake(&bake_name(part, xlu))),
                transform: actor_draw_matrix(&at),
                bones: Vec::new(),
                params: DrawParams { segments: Some(sv.clone()), ..Default::default() },
            };
            if xlu { out.xlu.push(cmd) } else { out.opa.push(cmd) }
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::JntSph(&mut self.collider))
    }
}
