//! Switches: `Obj_Switch` (`ovl_Obj_Switch/z_obj_switch.c`), its flag a fact and its params settings.
//!
//! - **Floor** and **rusty floor**: DynaPoly actors (`gFloorSwitchCol`, moved with
//!   `DYNA_TRANSFORM_POS`) whose height is their `scale.y`, 0.165 up and 0.0165 down. A floor
//!   switch reads what stood on it since its last update (`dyna.interactFlags`): pressed once
//!   when Link is on it; toggled each time he steps on; held while anything that presses switches
//!   (`ACTOR_FLAG_CAN_PRESS_SWITCHES`) stands on it, released 6 updates after. A rusty one is
//!   pressed by the hammer (its two triangles' AC, `0x40000040`).
//! - **Eye**: two triangles that take seeds and arrows (`0x0001F824`) shot from in front; it closes
//!   over three updates, gold for once, silver for toggle, which a second shot opens.
//! - **Crystal**: a sphere most of Link's attacks hit (`0xEFC1FFFE`), red and off, white and on.
//!
//! Turned on, the camera looks at the switch (`OnePointCutscene_AttentionSetSfx`), which waits for it
//! (`func_8005B198`) or 100 updates before it moves.
//!
//! New here: `lasts`, after which it goes off by itself (in the original the gate it opened counts,
//! and clears the switch's flag), and `camera`. Not here yet: ice (`Obj_Ice_Poly`), a tilt, and the
//! held switch the wrong way round, which the original never uses.

use std::sync::Arc;

use eng_collision::dyna::{BG_ACTOR_MAX, DYNA_INTERACT_ACTOR_SWITCH_PRESSED, DYNA_INTERACT_PLAYER_ON_TOP, DYNA_TRANSFORM_POS};
use eng_collision::math3d::Sphere16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s};
use glam::Vec3;
use crate::helpers::{gfx_draw_dlist_opa, set_bg_actor, source};
use kit_world::actor::*;
use kit_project::{Fact, Kind as KitKind, Prefab, REMEMBERED, Setting};
use kit_world::actor_ctx::{ACTORCAT_SWITCH, ActorImpl, audio_play_actor_sfx2};
use kit_world::audio::sfx::{NA_SE_SY_CORRECT_CHIME, NA_SE_SY_TRE_BOX_APPEAR};
use kit_world::collision_check::*;
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::scene_table::gfx_two_tex_scroll;
use kit_world::sys_matrix::MtxF;
use kit_world::things::{Thing, ThingKind};

/// `ACTOR_OBJ_SWITCH` (`actor_table.h`).
pub const ACTOR_OBJ_SWITCH: i16 = 0x012A;

/// `OBJECT_GAMEPLAY_DANGEON_KEEP`: the dungeons' keep, on segment 5.
pub const OBJECT: &str = "gameplay_dangeon_keep";
const COLLISION: &str = "gFloorSwitchCol";

/// `NA_SE_EV_FOOT_SWITCH`, `NA_SE_EV_DIAMOND_SWITCH` (`environmentbank_table.h`: 0x2815, 0x28BA).
pub const NA_SE_EV_FOOT_SWITCH: u16 = 0x2815;
pub const NA_SE_EV_DIAMOND_SWITCH: u16 = 0x28BA;

const FLOOR: usize = 0;
const RUSTY: usize = 1;
const EYE: usize = 2;
const CRYSTAL: usize = 3;

const ON: &[Fact] = &[Fact::new("on", "it's on")];
const WORKS: &str = "once: it stays on; toggle: each time turns it on or off";
const LASTS: Setting = Setting::new("lasts", KitKind::Number(0.5, 600.0, None), "seconds until it goes off by itself, ticking (with \"works\": \"once\")");
const CAMERA: Setting = Setting::new("camera", KitKind::YesNo(true), "the camera looks at it as it's worked");

const fn kind(name: &'static str, about: &'static str, settings: &'static [Setting], look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts: ON, acts: &[] },
        id: ACTOR_OBJ_SWITCH,
        category: ACTORCAT_SWITCH,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED,
        object: OBJECT,
        needs: &[],
        look,
        init: ObjSwitch::init,
    }
}

pub static KINDS: [ThingKind; 4] = [
    kind(
        "switches/floor",
        "a switch in the floor that Link steps on",
        &[Setting::new("works", KitKind::Choice(&["once", "toggle", "held"]), "once: it stays on; toggle: each step turns it on or off; held: on while something stands on it"), LASTS, CAMERA, REMEMBERED],
        FLOOR,
    ),
    kind("switches/rusty", "a rusty switch in the floor that the hammer works", &[LASTS, CAMERA, REMEMBERED], RUSTY),
    kind("switches/eye", "an eye that an arrow or a seed closes", &[Setting::new("works", KitKind::Choice(&["once", "toggle"]), WORKS), LASTS, CAMERA, REMEMBERED], EYE),
    kind(
        "switches/crystal",
        "a crystal that any blow works",
        &[Setting::new("works", KitKind::Choice(&["once", "toggle"]), WORKS), Setting::new("target", KitKind::YesNo(false), "Link can target it"), LASTS, CAMERA, REMEMBERED],
        CRYSTAL,
    ),
];

/// What `works` says.
const ONCE: usize = 0;
const TOGGLE: usize = 1;
const HELD: usize = 2;

/// `sFocusHeights`, by type.
const FOCUS_HEIGHTS: [f32; 4] = [10.0, 10.0, 0.0, 30.0];

/// The floor switch's `scale.y` up (`33.0f / 200.0f`) and down (`33.0f / 2000.0f`), and its step
/// a frame (`99.0f / 2000.0f`).
pub const FLOOR_UP_SCALE_Y: f32 = 33.0 / 200.0;
pub const FLOOR_DOWN_SCALE_Y: f32 = 33.0 / 2000.0;
pub const FLOOR_SCALE_STEP: f32 = 99.0 / 2000.0;

/// `cooldownTimer`'s and `releaseTimer`'s starts, and `disableAcTimer`'s.
const COOLDOWN_FRAMES: i16 = 100;
const RELEASE_FRAMES: i16 = 6;
const DISABLE_AC_FRAMES: i16 = 10;

/// `ATTENTION_RANGE_4` (`actor.h`: 700 / 1050).
const ATTENTION_RANGE_4: u8 = 4;

/// The colliders' ids for `ActorImpl::collider_mut`: `tris.collider` (rusty floor, eye),
/// `jntSph.collider` (crystal). (The C's union: a switch uses one.)
const COLLIDER_TRIS: u8 = 0;
const COLLIDER_JNT_SPH: u8 = 1;

/// A triangle element: `ACELEM_ON` only, no AT, `dmg_flags` taken.
fn tris_element(elem_material: u8, dmg_flags: u32, vtx: [Vec3; 3]) -> ColliderTrisElementInit {
    ColliderTrisElementInit {
        info: ColliderElementInit {
            elem_material,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
            at_elem_flags: ATELEM_NONE,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags: OCELEM_NONE,
        },
        vtx,
    }
}

/// `sRustyFloorTrisElementsInit`: the top's two halves, 19 up, hit by the hammer
/// (`0x40000040`: `DMG_HAMMER_SWING | DMG_HAMMER_JUMP`).
pub fn rusty_floor_tris_elements() -> [ColliderTrisElementInit; 2] {
    let v = Vec3::new;
    [
        tris_element(ELEM_MATERIAL_UNK0, 0x4000_0040, [v(-20.0, 19.0, -20.0), v(-20.0, 19.0, 20.0), v(20.0, 19.0, 20.0)]),
        tris_element(ELEM_MATERIAL_UNK0, 0x4000_0040, [v(20.0, 19.0, 20.0), v(20.0, 19.0, -20.0), v(-20.0, 19.0, -20.0)]),
    ]
}

/// `sEyeTrisElementsInit`: the eye's two halves, 8.5 in front, hit by the slingshot and the
/// arrows (`0x0001F824`); the first `ELEM_MATERIAL_UNK4`.
pub fn eye_tris_elements() -> [ColliderTrisElementInit; 2] {
    let v = Vec3::new;
    [
        tris_element(ELEM_MATERIAL_UNK4, 0x0001_F824, [v(0.0, 23.0, 8.5), v(-23.0, 0.0, 8.5), v(0.0, -23.0, 8.5)]),
        tris_element(ELEM_MATERIAL_UNK0, 0x0001_F824, [v(0.0, 23.0, 8.5), v(0.0, -23.0, 8.5), v(23.0, 0.0, 8.5)]),
    ]
}

/// `sRustyFloorTrisInit` and `sEyeTrisInit`: AC by Player's attacks only.
const TRIS_INIT: ColliderInit = ColliderInit { col_type: COL_MATERIAL_NONE, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_NONE, oc_flags2: OC2_NONE, shape: COLSHAPE_TRIS };

/// `sCrystalJntSphElementsInit`: one sphere on limb 0, `{0, 300, 0}`, 20, scale 100, hit by
/// `0xEFC1FFFE`, and OC.
pub fn crystal_jnt_sph_elements() -> [ColliderJntSphElementInit; 1] {
    [ColliderJntSphElementInit {
        info: ColliderElementInit {
            elem_material: ELEM_MATERIAL_UNK0,
            at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0 },
            ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0xEFC1_FFFE, hit_backlash: HIT_BACKLASH_NONE, defense: 0 },
            at_elem_flags: ATELEM_NONE,
            ac_elem_flags: ACELEM_ON,
            oc_elem_flags: OCELEM_ON,
        },
        limb: 0,
        model_sphere: Sphere16 { center: [0, 300, 0], radius: 20 },
        scale: 100,
    }]
}

/// `sCrystalJntSphInit`: metal, AC by Player's attacks, OC with everything (`OC2_TYPE_2`).
const JNT_SPH_INIT: ColliderInit =
    ColliderInit { col_type: COL_MATERIAL_METAL, at_flags: AT_NONE, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_2, shape: COLSHAPE_JNTSPH };

/// `ObjSwitch_DrawFloor`'s `floorSwitchDLists`, by subtype (the held ones share a list).
const FLOOR_SWITCH_DLISTS: [&str; 3] = ["gFloorSwitch1DL", "gFloorSwitch3DL", "gFloorSwitch2DL"];
const RUSTY_FLOOR_SWITCH_DL: &str = "gRustyFloorSwitchDL";

/// `ObjSwitch_DrawEye`'s `eyeTextures` (segment 8) by subtype and `eyeTexIndex`: each texture is a bake of its list (docs/adr/0012-actor-bakes.md).
pub const EYE_TEXTURES: [[&str; 4]; 2] = [
    ["gEyeSwitchGoldOpenTex", "gEyeSwitchGoldOpeningTex", "gEyeSwitchGoldClosingTex", "gEyeSwitchGoldClosedTex"],
    ["gEyeSwitchSilverOpenTex", "gEyeSwitchSilverHalfTex", "gEyeSwitchSilverClosedTex", "gEyeSwitchSilverClosedTex"],
];

/// `ObjSwitch_DrawCrystal`'s lists by subtype: the translucent ones
/// (no segments), and the opaque ones, which call segment 8 (`Gfx_TwoTexScroll`) and, the
/// diamond's, a texture on segment 9 (`crystalSubtype1texture`).
const XLU_DLISTS: [&str; 2] = ["gCrystalSwitchCoreXluDL", "gCrystalSwitchDiamondXluDL"];
const OPA_DLISTS: [&str; 2] = ["gCrystalSwitchCoreOpaDL", "gCrystalSwitchDiamondOpaDL"];
const SEG_SCROLL: u8 = 0x08;
/// The segment the bakes take `gDPSetEnvColor(crystalColor, 128)` from (the draw's own command,
/// before the list).
const SEG_ENV: u8 = 0x0B;

/// `crystalSubtype1texture`: `gCrystalSwitchRedTex` off, `gCrystalSwitchBlueTex` on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrystalTex {
    Red,
    Blue,
}

impl CrystalTex {
    pub fn symbol(self) -> &'static str {
        match self {
            CrystalTex::Red => "gCrystalSwitchRedTex",
            CrystalTex::Blue => "gCrystalSwitchBlueTex",
        }
    }
}

fn eye_bake(tex: &str) -> String {
    format!("Obj_Switch/eye/{tex}")
}

fn crystal_opa_bake(dl: &str, tex: Option<CrystalTex>) -> String {
    match tex {
        Some(t) => format!("Obj_Switch/{dl}/{}", t.symbol()),
        None => format!("Obj_Switch/{dl}"),
    }
}

/// `Gfx_TwoTexScroll(gfxCtx, G_TX_RENDERTILE, x1, y1, 0x20, 0x20, 1, x2, y2, 0x20, 0x20)`: the
/// crystal's scroll on segment 8.
pub fn crystal_scroll(x1: u8, y1: u8, x2: u8, y2: u8) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, x1 as u32, y1 as u32, 0x20, 0x20, 1, x2 as u32, y2 as u32, 0x20, 0x20)
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    FloorUp,
    FloorPress,
    FloorDown,
    FloorRelease,
    EyeOpen,
    EyeClosing,
    EyeClosed,
    EyeOpening,
    CrystalOff,
    CrystalTurnOn,
    CrystalOn,
    CrystalTurnOff,
}

pub struct ObjSwitch {
    /// `dyna.actor`.
    pub actor: Actor,
    /// `dyna.bgId`: the floor types' bg actor (`BG_ACTOR_MAX` for the others, which have none).
    pub bg: u16,
    pub action: Action,
    /// `releaseTimer`: the held subtypes' frames before the release.
    pub release_timer: i16,
    /// `disableAcTimer`: the crystal's frames without AC after a hit.
    pub disable_ac_timer: i16,
    /// `cooldownTimer`: the most frames a switch waits for the attention camera.
    pub cooldown_timer: i16,
    /// `cooldownOn`: the flag changed with a camera to wait for.
    pub cooldown_on: bool,
    /// `eyeTexIndex`: 0 open to 3 closed.
    pub eye_tex_index: i16,
    /// `crystalSubtype1texture`.
    pub crystal_subtype1_texture: CrystalTex,
    /// `x1TexScroll`, `y1TexScroll`, `x2TexScroll`, `y2TexScroll`.
    pub x1_tex_scroll: u8,
    pub y1_tex_scroll: u8,
    pub x2_tex_scroll: u8,
    pub y2_tex_scroll: u8,
    /// `crystalColor`.
    pub crystal_color: [u8; 3],
    /// `prevColFlags`: last update's `dyna.interactFlags` (floors) or AC flags (eye, crystal).
    pub prev_col_flags: u8,
    /// `tris.collider` (rusty floor, eye).
    pub tris: ColliderTris,
    /// `jntSph.collider` (crystal).
    pub jnt_sph: ColliderJntSph,
    thing: Arc<Thing>,
    /// The fact it sets.
    on: String,
    /// Updates until it goes off by itself, once it's on.
    left: i32,
}

/// `ObjSwitch_RotateY`.
pub fn rotate_y(src: Vec3, rot_y: i16) -> Vec3 {
    let s = sin_s(rot_y);
    let c = cos_s(rot_y);
    Vec3::new(src.z * s + src.x * c, src.y, src.z * c - src.x * s)
}

impl ObjSwitch {
    fn ty(&self) -> usize {
        self.thing.kind.look
    }

    fn sub_type(&self) -> usize {
        self.thing.settings.choice("works")
    }

    fn is_floor(&self) -> bool {
        matches!(self.ty(), FLOOR | RUSTY)
    }

    /// `Flags_GetSwitch`.
    fn is_on(&self, play: &PlayState) -> bool {
        play.fact(&self.on) != 0
    }

    /// Something holds it down.
    pub fn held_down(&self, play: &PlayState) -> bool {
        self.ty() == FLOOR && self.sub_type() == HELD && self.is_on(play)
    }

    /// How many updates it stays on, if not for good.
    fn lasts(&self) -> Option<i32> {
        let s = self.thing.settings.number("lasts").filter(|_| self.sub_type() == ONCE)?;
        Some((s * 20.0) as i32)
    }

    /// `dyna.interactFlags` (`DYNA_INTERACT_*`): what stood on it since its last update.
    fn interact_flags(&self, play: &PlayState) -> u8 {
        play.col.dyna.actors.get(self.bg as usize).map_or(0, |a| a.interact_flags.get())
    }

    /// The switch as the one-point cutscenes read it (it's out of the arena in its update).
    fn cam_actor(&self, play: &PlayState) -> Option<kit_world::camera::CamActor> {
        play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor))
    }

    /// `ObjSwitch_InitJntSphCollider`: the sphere placed once, through the actor's matrix
    /// (`Matrix_SetTranslateRotateYXZ` at the position plus `shape.yOffset * scale.y`, then
    /// `Matrix_Scale`), `Collider_UpdateSpheres(0)`.
    fn init_jnt_sph_collider(&mut self) {
        let mut c = ColliderJntSph::new(&JNT_SPH_INIT, &crystal_jnt_sph_elements());
        let a = &self.actor;
        let r = a.shape_rot;
        let mut m = MtxF::set_translate_rotate_yxz(a.world_pos.x, a.world_pos.y + a.shape_y_offset * a.scale.y, a.world_pos.z, [r.x, r.y, r.z]);
        m.scale(a.scale.x, a.scale.y, a.scale.z);
        c.update_spheres(0, &m.to_mat4());
        self.jnt_sph = c;
    }

    /// `ObjSwitch_InitTrisCollider`: each vertex turned by `home.rot.y` (`ObjSwitch_RotateY`)
    /// about the position.
    fn init_tris_collider(&mut self, elements: &[ColliderTrisElementInit; 2]) {
        let mut c = ColliderTris::new(&TRIS_INIT, elements);
        for (i, e) in elements.iter().enumerate() {
            let pos = e.vtx.map(|v| rotate_y(v, self.actor.home_rot.y) + self.actor.world_pos);
            c.set_vertices(i, pos[0], pos[1], pos[2]);
        }
        self.tris = c;
    }

    /// `ObjSwitch_SetOn`: on (if it wasn't) with the camera on the switch: `cooldownOn`.
    fn set_on(&mut self, play: &mut PlayState) {
        self.cooldown_on = false;
        if !self.is_on(play) {
            play.set_fact(&self.on, 1);
            self.left = self.lasts().unwrap_or(0);
            self.look_at(play, if self.sub_type() == ONCE { NA_SE_SY_CORRECT_CHIME } else { NA_SE_SY_TRE_BOX_APPEAR });
        }
    }

    /// `ObjSwitch_SetOff`: off (if it was on); a toggle's with the camera, `cooldownOn`.
    fn set_off(&mut self, play: &mut PlayState) {
        self.cooldown_on = false;
        if self.is_on(play) {
            play.set_fact(&self.on, 0);
            if self.sub_type() == TOGGLE {
                self.look_at(play, NA_SE_SY_TRE_BOX_APPEAR);
            }
        }
    }

    /// `OnePointCutscene_AttentionSetSfx`, or only its sound.
    fn look_at(&mut self, play: &mut PlayState, sfx: u16) {
        if self.thing.settings.yes("camera") {
            if let Some(me) = self.cam_actor(play) {
                play.onepoint_attention_set_sfx(me, sfx);
            }
            self.cooldown_on = true;
        } else {
            play.audio.play_sfx_centered(sfx);
        }
    }

    /// On for a time: it ticks, and at the end it's off.
    fn count_down(&mut self, play: &mut PlayState) {
        if self.left > 0 && self.is_on(play) {
            self.left -= 1;
            self.actor.play_sfx_flagged_timer(self.left);
            if self.left == 0 {
                self.set_off(play);
            }
        }
    }

    /// `ObjSwitch_UpdateTwoTexScrollXY`.
    fn update_two_tex_scroll_xy(&mut self) {
        self.x1_tex_scroll = self.x1_tex_scroll.wrapping_sub(1) & 0x7F;
        self.y1_tex_scroll = self.y1_tex_scroll.wrapping_add(1) & 0x7F;
        self.x2_tex_scroll = self.x2_tex_scroll.wrapping_add(1) & 0x7F;
        self.y2_tex_scroll = self.y2_tex_scroll.wrapping_sub(1) & 0x7F;
    }

    /// `ObjSwitch_Init`.
    pub fn init(actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        let mut this = ObjSwitch {
            actor,
            bg: BG_ACTOR_MAX,
            action: Action::FloorUp,
            release_timer: 0,
            disable_ac_timer: 0,
            cooldown_timer: 0,
            cooldown_on: false,
            eye_tex_index: 0,
            crystal_subtype1_texture: CrystalTex::Red,
            x1_tex_scroll: 0,
            y1_tex_scroll: 0,
            x2_tex_scroll: 0,
            y2_tex_scroll: 0,
            crystal_color: [0; 3],
            prev_col_flags: 0,
            tris: ColliderTris::default(),
            jnt_sph: ColliderJntSph::default(),
            on: thing.fact("on"),
            left: 0,
            thing,
        };
        if this.lasts().is_some() {
            // Left before its time was up.
            play.set_fact(&this.on, 0);
        }
        let is_on = this.is_on(play);
        let ty = this.ty();
        if this.is_floor() {
            this.bg = set_bg_actor(play, &this.actor, OBJECT, COLLISION, DYNA_TRANSFORM_POS);
        }
        // Actor_ProcessInitChain(sInitChain): ICHAIN_VEC3F_DIV1000(scale, 100), cullingVolumeDistance
        // 2000, cullingVolumeScale 400, cullingVolumeDownward 2000.
        this.actor.scale = Vec3::splat(0.1);
        this.actor.culling_volume_distance = 2000.0;
        this.actor.culling_volume_scale = 400.0;
        this.actor.culling_volume_downward = 2000.0;
        if this.is_floor() {
            this.actor.world_pos.y = this.actor.home_pos.y + 1.0;
        }
        this.actor.set_focus(FOCUS_HEIGHTS[ty]);
        if ty == RUSTY {
            this.init_tris_collider(&rusty_floor_tris_elements());
        } else if ty == EYE {
            this.init_tris_collider(&eye_tris_elements());
        } else if ty == CRYSTAL {
            this.init_jnt_sph_collider();
        }
        if this.thing.settings.yes("target") {
            this.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
            this.actor.target_mode = ATTENTION_RANGE_4;
        }
        this.actor.col_chk_info.mass = MASS_IMMOVABLE;
        match (ty, is_on) {
            (FLOOR | RUSTY, true) => this.floor_down_init(),
            (FLOOR | RUSTY, false) => this.floor_up_init(),
            (EYE, true) => this.eye_closed_init(),
            (EYE, false) => this.eye_open_init(),
            (_, true) => this.crystal_on_init(),
            (_, false) => this.crystal_off_init(),
        }
        if this.bg != BG_ACTOR_MAX {
            play.col.dyna.set_source(this.bg, source(&this.actor));
        }
        Box::new(this)
    }

    /// Nothing to wait for, or the camera's on it (or never came).
    fn may_move(&self, play: &PlayState) -> bool {
        !self.cooldown_on || play.func_8005b198() == self.actor.category as i32 || self.cooldown_timer <= 0
    }

    /// `ObjSwitch_FloorUpInit`.
    fn floor_up_init(&mut self) {
        self.actor.scale.y = FLOOR_UP_SCALE_Y;
        self.action = Action::FloorUp;
    }

    /// `ObjSwitch_FloorUp`: a rusty one waits for the hammer; the others for what their
    /// subtype reads of what stood on them.
    fn floor_up(&mut self, play: &mut PlayState) {
        if self.ty() == RUSTY {
            if self.tris.base.ac_flags & AC_HIT != 0 {
                self.floor_press_init();
                self.set_on(play);
                self.tris.base.ac_flags &= !AC_HIT;
            } else {
                play.collision_check_set_ac(&self.actor, COLLIDER_TRIS, &mut self.tris);
            }
            return;
        }
        let flags = self.interact_flags(play);
        match self.sub_type() {
            ONCE => {
                // DynaPolyActor_IsPlayerOnTop.
                if flags & DYNA_INTERACT_PLAYER_ON_TOP != 0 {
                    self.floor_press_init();
                    self.set_on(play);
                }
            }
            TOGGLE => {
                if flags & DYNA_INTERACT_PLAYER_ON_TOP != 0 && self.prev_col_flags & DYNA_INTERACT_PLAYER_ON_TOP == 0 {
                    self.floor_press_init();
                    self.set_on(play);
                }
            }
            HELD => {
                // DynaPolyActor_IsSwitchPressed.
                if flags & DYNA_INTERACT_ACTOR_SWITCH_PRESSED != 0 {
                    self.floor_press_init();
                    self.set_on(play);
                }
            }
            _ => {}
        }
    }

    /// `ObjSwitch_FloorPressInit`.
    fn floor_press_init(&mut self) {
        self.action = Action::FloorPress;
        self.cooldown_timer = COOLDOWN_FRAMES;
    }

    /// `ObjSwitch_FloorPress`: down by 0.0495 a frame once the camera looks at it (or with
    /// nothing to wait for), with the switch's sound at the bottom.
    fn floor_press(&mut self, play: &mut PlayState) {
        if self.may_move(play) {
            self.actor.scale.y -= FLOOR_SCALE_STEP;
            if self.actor.scale.y <= FLOOR_DOWN_SCALE_Y {
                self.floor_down_init();
                audio_play_actor_sfx2(play, NA_SE_EV_FOOT_SWITCH);
                play.rumble.request(self.actor.xyz_dist_to_player_sq, 120, 20, 10);
            }
        }
    }

    /// `ObjSwitch_FloorDownInit`.
    fn floor_down_init(&mut self) {
        self.actor.scale.y = FLOOR_DOWN_SCALE_Y;
        self.release_timer = RELEASE_FRAMES;
        self.action = Action::FloorDown;
    }

    /// `ObjSwitch_FloorDown`.
    fn floor_down(&mut self, play: &mut PlayState) {
        match self.sub_type() {
            ONCE => {
                if !self.is_on(play) {
                    self.floor_release_init();
                }
            }
            TOGGLE => {
                if self.interact_flags(play) & DYNA_INTERACT_PLAYER_ON_TOP != 0 && self.prev_col_flags & DYNA_INTERACT_PLAYER_ON_TOP == 0 {
                    self.floor_release_init();
                    self.set_off(play);
                }
            }
            HELD => {
                if self.interact_flags(play) & DYNA_INTERACT_ACTOR_SWITCH_PRESSED == 0 && !play.player_in_cs_mode() {
                    if self.release_timer <= 0 {
                        self.floor_release_init();
                        self.set_off(play);
                    }
                } else {
                    self.release_timer = RELEASE_FRAMES;
                }
            }
            _ => {}
        }
    }

    /// `ObjSwitch_FloorReleaseInit`.
    fn floor_release_init(&mut self) {
        self.action = Action::FloorRelease;
        self.cooldown_timer = COOLDOWN_FRAMES;
    }

    /// `ObjSwitch_FloorRelease`: up by 0.0495 a frame (a toggle once the camera looks at it), with the switch's sound at the top.
    fn floor_release(&mut self, play: &mut PlayState) {
        if self.sub_type() != TOGGLE || self.may_move(play) {
            self.actor.scale.y += FLOOR_SCALE_STEP;
            if self.actor.scale.y >= FLOOR_UP_SCALE_Y {
                self.floor_up_init();
                audio_play_actor_sfx2(play, NA_SE_EV_FOOT_SWITCH);
                play.rumble.request(self.actor.xyz_dist_to_player_sq, 120, 20, 10);
            }
        }
    }

    /// `ObjSwitch_EyeIsHit`: a new hit (not last frame's too) by an actor facing the eye's
    /// front (its `world.rot.y` more than 0x5000 from the eye's `shape.rot.y`).
    fn eye_is_hit(&self, play: &PlayState) -> bool {
        if self.tris.base.ac_flags & AC_HIT != 0
            && self.prev_col_flags & AC_HIT == 0
            && let Some(colliding) = self.tris.base.ac.and_then(|h| play.actors.actor(h))
        {
            let yaw_diff = colliding.world_rot.y.wrapping_sub(self.actor.shape_rot.y);
            // ABS on the s16, promoted to int: -0x8000 counts as 0x8000.
            if (yaw_diff as i32).abs() > 0x5000 {
                return true;
            }
        }
        false
    }

    /// `ObjSwitch_EyeOpenInit`.
    fn eye_open_init(&mut self) {
        self.action = Action::EyeOpen;
        self.eye_tex_index = 0;
    }

    /// `ObjSwitch_EyeOpen`.
    fn eye_open(&mut self, play: &mut PlayState) {
        if self.eye_is_hit(play) {
            self.eye_closing_init();
            self.set_on(play);
        }
    }

    /// `ObjSwitch_EyeClosingInit`.
    fn eye_closing_init(&mut self) {
        self.action = Action::EyeClosing;
        self.cooldown_timer = COOLDOWN_FRAMES;
    }

    /// `ObjSwitch_EyeClosing`: a texture a frame once the camera looks at it.
    fn eye_closing(&mut self, play: &mut PlayState) {
        if self.may_move(play) {
            self.eye_tex_index += 1;
            if self.eye_tex_index >= 3 {
                self.eye_closed_init();
                audio_play_actor_sfx2(play, NA_SE_EV_FOOT_SWITCH);
            }
        }
    }

    /// `ObjSwitch_EyeClosedInit`.
    fn eye_closed_init(&mut self) {
        self.action = Action::EyeClosed;
        self.eye_tex_index = 3;
    }

    /// `ObjSwitch_EyeClosed`.
    fn eye_closed(&mut self, play: &mut PlayState) {
        match self.sub_type() {
            ONCE => {
                if !self.is_on(play) {
                    self.eye_opening_init();
                }
            }
            TOGGLE => {
                if self.eye_is_hit(play) {
                    self.eye_opening_init();
                    self.set_off(play);
                }
            }
            _ => {}
        }
    }

    /// `ObjSwitch_EyeOpeningInit`.
    fn eye_opening_init(&mut self) {
        self.action = Action::EyeOpening;
        self.cooldown_timer = COOLDOWN_FRAMES;
    }

    /// `ObjSwitch_EyeOpening`.
    fn eye_opening(&mut self, play: &mut PlayState) {
        if self.sub_type() != TOGGLE || self.may_move(play) {
            self.eye_tex_index -= 1;
            if self.eye_tex_index <= 0 {
                self.eye_open_init();
                audio_play_actor_sfx2(play, NA_SE_EV_FOOT_SWITCH);
            }
        }
    }

    /// `ObjSwitch_CrystalOffInit`: black, the red texture.
    fn crystal_off_init(&mut self) {
        self.crystal_color = [0, 0, 0];
        self.crystal_subtype1_texture = CrystalTex::Red;
        self.action = Action::CrystalOff;
    }

    /// `ObjSwitch_CrystalOff`.
    fn crystal_off(&mut self, play: &mut PlayState) {
        let hit = self.jnt_sph.base.ac_flags & AC_HIT != 0;
        match self.sub_type() {
            ONCE => {
                if hit && self.disable_ac_timer <= 0 {
                    self.disable_ac_timer = DISABLE_AC_FRAMES;
                    self.set_on(play);
                    self.crystal_turn_on_init();
                }
            }
            TOGGLE => {
                if hit && self.prev_col_flags & AC_HIT == 0 && self.disable_ac_timer <= 0 {
                    self.disable_ac_timer = DISABLE_AC_FRAMES;
                    self.set_on(play);
                    self.crystal_turn_on_init();
                }
                self.update_two_tex_scroll_xy();
            }
            _ => {}
        }
    }

    /// `ObjSwitch_CrystalTurnOnInit`.
    fn crystal_turn_on_init(&mut self) {
        self.action = Action::CrystalTurnOn;
        self.cooldown_timer = COOLDOWN_FRAMES;
    }

    /// `ObjSwitch_CrystalTurnOn`.
    fn crystal_turn_on(&mut self, play: &mut PlayState) {
        if self.may_move(play) {
            self.crystal_on_init();
            if self.sub_type() == TOGGLE {
                self.update_two_tex_scroll_xy();
            }
            audio_play_actor_sfx2(play, NA_SE_EV_DIAMOND_SWITCH);
        }
    }

    /// `ObjSwitch_CrystalOnInit`: white, the blue texture.
    fn crystal_on_init(&mut self) {
        self.crystal_color = [255, 255, 255];
        self.crystal_subtype1_texture = CrystalTex::Blue;
        self.action = Action::CrystalOn;
    }

    /// `ObjSwitch_CrystalOn`.
    fn crystal_on(&mut self, play: &mut PlayState) {
        match self.sub_type() {
            ONCE => {
                if !self.is_on(play) {
                    self.crystal_turn_off_init();
                }
            }
            TOGGLE => {
                if self.jnt_sph.base.ac_flags & AC_HIT != 0 && self.prev_col_flags & AC_HIT == 0 && self.disable_ac_timer <= 0 {
                    self.disable_ac_timer = DISABLE_AC_FRAMES;
                    self.crystal_turn_off_init();
                    self.set_off(play);
                }
            }
            _ => {}
        }
        self.update_two_tex_scroll_xy();
    }

    /// `ObjSwitch_CrystalTurnOffInit`.
    fn crystal_turn_off_init(&mut self) {
        self.action = Action::CrystalTurnOff;
        self.cooldown_timer = COOLDOWN_FRAMES;
    }

    /// `ObjSwitch_CrystalTurnOff`.
    fn crystal_turn_off(&mut self, play: &mut PlayState) {
        if self.sub_type() != TOGGLE || self.may_move(play) {
            self.crystal_off_init();
            self.update_two_tex_scroll_xy();
            audio_play_actor_sfx2(play, NA_SE_EV_DIAMOND_SWITCH);
        }
    }

    /// `ObjSwitch_DrawFloor`: `Gfx_DrawDListOpa` of the subtype's list.
    fn draw_floor(&self, rs: &RenderState, out: &mut DrawOut) {
        gfx_draw_dlist_opa(out, OBJECT, FLOOR_SWITCH_DLISTS[self.sub_type()], rs);
    }

    /// `ObjSwitch_DrawFloorRusty`.
    fn draw_floor_rusty(&self, rs: &RenderState, out: &mut DrawOut) {
        gfx_draw_dlist_opa(out, OBJECT, RUSTY_FLOOR_SWITCH_DL, rs);
    }

    /// `ObjSwitch_DrawEye`: `Gfx_SetupDL_25Opa`, the texture by `eyeTexIndex` on segment 8, the
    /// subtype's list (a bake per texture).
    fn draw_eye(&self, rs: &RenderState, out: &mut DrawOut) {
        let Some(tex) = EYE_TEXTURES[self.sub_type()].get(self.eye_tex_index as usize) else { return };
        out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(&eye_bake(tex))), actor_draw_matrix(rs)));
    }

    /// `ObjSwitch_DrawCrystal`: the translucent list, then `Gfx_SetupDL_25Opa`, the toggle's
    /// texture on segment 9, `gDPSetEnvColor(crystalColor, 128)`, the scroll on segment 8 and the
    /// opaque list.
    fn draw_crystal(&self, rs: &RenderState, out: &mut DrawOut) {
        let sub_type = self.sub_type();
        let m = actor_draw_matrix(rs);
        out.xlu.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, XLU_DLISTS[sub_type])), m));
        let dl = OPA_DLISTS[sub_type];
        let tex = (sub_type == TOGGLE).then_some(self.crystal_subtype1_texture);
        let [r, g, b] = self.crystal_color;
        let mut sv = SegmentValues::default();
        sv.env[SEG_ENV as usize] = Some([r, g, b, 128]);
        sv.read(SEG_SCROLL, &crystal_scroll(self.x1_tex_scroll, self.y1_tex_scroll, self.x2_tex_scroll, self.y2_tex_scroll));
        out.opa.push(DrawCmd { mesh: MeshKey::named(keys::bake(&crystal_opa_bake(dl, tex))), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}

impl ActorImpl for ObjSwitch {
    fn name(&self) -> &'static str {
        "Obj_Switch"
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `ObjSwitch_Update`: the timers, the action, then by type: a floor keeps this frame's
    /// interact flags; an eye its AC flags, and registers its AC; a crystal counts its AC down
    /// (not while Player's in a cutscene), keeps its AC flags, and registers its AC (when the
    /// count is out) and OC. A floor's new height goes to `DynaPoly_UpdateContext`.
    fn update(&mut self, play: &mut PlayState) {
        if self.release_timer > 0 {
            self.release_timer -= 1;
        }
        if self.cooldown_timer > 0 {
            self.cooldown_timer -= 1;
        }
        self.count_down(play);
        match self.action {
            Action::FloorUp => self.floor_up(play),
            Action::FloorPress => self.floor_press(play),
            Action::FloorDown => self.floor_down(play),
            Action::FloorRelease => self.floor_release(play),
            Action::EyeOpen => self.eye_open(play),
            Action::EyeClosing => self.eye_closing(play),
            Action::EyeClosed => self.eye_closed(play),
            Action::EyeOpening => self.eye_opening(play),
            Action::CrystalOff => self.crystal_off(play),
            Action::CrystalTurnOn => self.crystal_turn_on(play),
            Action::CrystalOn => self.crystal_on(play),
            Action::CrystalTurnOff => self.crystal_turn_off(play),
        }
        match self.ty() {
            FLOOR | RUSTY => {
                self.prev_col_flags = self.interact_flags(play);
            }
            EYE => {
                self.prev_col_flags = self.tris.base.ac_flags;
                self.tris.base.ac_flags &= !AC_HIT;
                play.collision_check_set_ac(&self.actor, COLLIDER_TRIS, &mut self.tris);
            }
            CRYSTAL => {
                if !play.player_in_cs_mode() && self.disable_ac_timer > 0 {
                    self.disable_ac_timer -= 1;
                }
                self.prev_col_flags = self.jnt_sph.base.ac_flags;
                self.jnt_sph.base.ac_flags &= !AC_HIT;
                if self.disable_ac_timer <= 0 {
                    play.collision_check_set_ac(&self.actor, COLLIDER_JNT_SPH, &mut self.jnt_sph);
                }
                play.collision_check_set_oc(&self.actor, COLLIDER_JNT_SPH, &mut self.jnt_sph);
            }
            _ => {}
        }
        if self.bg != BG_ACTOR_MAX {
            play.col.dyna.set_source(self.bg, source(&self.actor));
        }
    }

    /// `ObjSwitch_Draw`: `sDrawFuncs[type]`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        match self.ty() {
            FLOOR => self.draw_floor(rs, out),
            RUSTY => self.draw_floor_rusty(rs, out),
            EYE => self.draw_eye(rs, out),
            CRYSTAL => self.draw_crystal(rs, out),
            _ => {}
        }
    }

    /// `ObjSwitch_Destroy`: the floors' bg actor (the colliders are the actor's own).
    fn destroy(&mut self, play: &mut PlayState) {
        if self.is_floor() {
            play.col.dyna.delete_bg_actor(self.bg);
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        match id {
            COLLIDER_TRIS => Some(ColliderMut::Tris(&mut self.tris)),
            COLLIDER_JNT_SPH => Some(ColliderMut::JntSph(&mut self.jnt_sph)),
            _ => None,
        }
    }

    /// The floors' `dyna.bgId` (`DynaPoly_UnsetAllInteractFlags` finds no other: they never
    /// call `DynaPoly_SetBgActor`).
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.is_floor() && self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
