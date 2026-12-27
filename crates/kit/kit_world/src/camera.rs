//! The game camera from `z_camera.c`: `Camera_Init`, `Camera_InitDataUsingPlayer`, the
//! player-following part of `Camera_Update` (with the floor's bg camera), the mode and setting
//! changes (`Camera_RequestModeImpl`, `Camera_RequestSettingImpl`, `Camera_RequestBgCam`,
//! `Camera_ChangeDoorCam`, `func_80057FC4`) and these mode functions
//! (docs/adr/0013-camera-modes-and-screen.md, docs/adr/0015-camera-settings-and-bg-cameras.md):
//!
//! - `Camera_Normal1` (NORMAL and STILL), with `Camera_CalcAtDefault`, `Camera_ClampDist`,
//!   `Camera_CalcDefaultYaw`/`Pitch`, `Camera_GetPitchAdjFromFloorHeightDiffs` and the swing
//!   `func_80046E20` / `func_80045508`;
//! - `Camera_Parallel1` (TARGET: Z held with nothing to lock on to, and PUSHPULL), with
//!   `Camera_CalcAtForParallel` and `func_800458D4`;
//! - `Camera_KeepOn1` (FOLLOWTARGET: locked on to a non-enemy), with `Camera_CalcAtForLockOn`;
//! - the scene cameras: `Camera_Fixed2` (`PIVOT_CRAWLSPACE`), `Camera_Fixed3`
//!   (`PREREND_FIXED`), `Camera_Fixed4` (`PIVOT_IN_FRONT`), `Camera_Data4`
//!   (`PIVOT_SHOP_BROWSING`), `Camera_Unique0` (`START1`), `Camera_Unique2`
//!   (`SCENE_TRANSITION`), `Camera_Unique3` (`DOOR0`), `Camera_Unique6` (`FREE0`),
//!   `Camera_Unique7` (`PREREND_PIVOT`) and `Camera_Special9` (`DOORC`);
//! - the camera bgcheck (`Camera_BGCheckInfo`, `Camera_BGCheckCorner`, `Camera_GetFloorYLayer`,
//!   `Camera_CheckOOB`);
//! - `Camera_UpdateInterface`, driving `crate::letterbox` and the interface's alpha type.
//!
//! Vector-sphere maths is `z_olib.c`; `Math_FAtan2F` is the Taylor-series version from
//! `math64.c`. `OREG` values (`sOREGInit`) and every setting's modes, functions and
//! data (`sCameraSettings`) come from `z_camera_data.inc.c`, through the asset pack
//! (`CameraData`); the scene's bg cameras from its collision header (`BgCamInfo`).
//! `PREG(75)` and `PREG(76)` are 0 (only the debug register editor sets them), so the
//! at-calculations skip their slope adjustment and take the fov-based off-ground branch.
//!
//! Every function a setting's data names is here. A mode its setting has no data for runs the
//! setting's NORMAL function, else `Camera_Normal1` on NORMAL0's NORMAL data; `camera->mode`
//! still changes as in the game. The quakes (`crate::quake`) shake the view as `Camera_Update`
//! applies them. Not modelled: the debug camera. The camera's sounds (`CamSfx`) are played by
//! the play state.

use eng_collision::bgcheck::{self, CollisionContext, PolyId};
use eng_input::pad::{BTN_CLEFT, BTN_CRIGHT, Input};
use eng_math::{binang_to_rad, cos_s, is_zero, rad_to_binang, sin_s};
use glam::Vec3;

use crate::actor_ctx::ActorHandle;
use crate::letterbox::Letterbox;
use crate::surface::SurfaceType;

/// `BGCHECK_SCENE`: the bgId of static collision.
const BGCHECK_SCENE: i32 = 50;

/// Values from `z_camera_data.inc.c` (read by `oot_import::tables`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CameraData {
    /// `sOREGInit`: `OREG(0)`..
    pub oreg: Vec<i16>,
    /// `sCameraSettings`, indexed by `CAM_SET_*` (entry 0, `CAM_SET_NONE`, has no modes).
    pub settings: Vec<CamSettingData>,
    /// The one-point cutscenes' tables (`z_onepointdemo.c`, and `Camera_Demo5`'s in
    /// `z_camera_data.inc.c`), as the ROM starts them: the game writes into them as it runs, so
    /// the play state keeps a copy (`crate::onepoint::OnePointStatics`).
    pub onepoint: OnePointData,
}

/// `OnePointCsFull` (`camera.h`): one keyframe of a `Camera_Unique9` cutscene.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OnePointCsFull {
    /// `actionFlags`: the action in bits 0..4, 0x40 to hold Player where he was, 0x80 to
    /// bgcheck the eye.
    pub action_flags: u8,
    /// `initField`: 0xFF none, `0x8X` sets `D_8011D3AC`, `0xCX` the interface, else Player's
    /// cutscene mode.
    pub init_field: u8,
    /// `initFlags`: the at's (bits 0..7) and the eye's (8..15) target kinds.
    pub init_flags: i16,
    pub timer_init: i16,
    /// `rollTargetInit` (degrees), `fovTargetInit`, `lerpStepScale`.
    pub roll_target_init: i16,
    pub fov_target_init: f32,
    pub lerp_step_scale: f32,
    pub at_target_init: Vec3,
    pub eye_target_init: Vec3,
}

/// The one-point cutscenes' static tables, by symbol (`D_801208EC`), as the ROM has them.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OnePointData {
    /// Every `OnePointCsFull` array (a two-dimensional one flattened row by row).
    pub keyframes: Vec<(String, Vec<OnePointCsFull>)>,
    /// Every `CutsceneCameraPoint` array (`Camera_Demo9`'s splines).
    pub points: Vec<(String, Vec<crate::cutscene::CutsceneCameraPoint>)>,
    /// The `s16`s beside them (`sCrawlspaceTimer`: a spline's timer...).
    pub shorts: Vec<(String, i16)>,
}

impl OnePointData {
    /// The index of the keyframe table `name` in `keyframes`.
    pub fn keyframe_table(&self, name: &str) -> Option<usize> {
        self.keyframes.iter().position(|(n, _)| n == name)
    }
    pub fn points(&self, name: &str) -> Option<&[crate::cutscene::CutsceneCameraPoint]> {
        self.points.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_slice())
    }
    pub fn short(&self, name: &str) -> Option<i16> {
        self.shorts.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }
}

/// A `CameraSetting` (`sCameraSettings[setting]`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CamSettingData {
    /// `CAM_SET_NORMAL0`.
    pub name: String,
    /// `unk_00`: the valid modes in bits 0..29 (`validModes`), the priority in bits 24..27
    /// (`Camera_RequestSettingImpl`), 0x40000000 (don't become `prevSetting`) and 0x80000000
    /// (`Camera_RequestBgCam` keeps the index even when the setting change is refused).
    pub flags: u32,
    /// The `sCamSet*Modes` array, indexed by `CAM_MODE_*`; `{ CAM_FUNC_NONE, 0, NULL }`
    /// entries are `None`, and the array can be shorter than `CAM_MODE_MAX`.
    pub modes: Vec<Option<CamModeData>>,
}

/// A `CameraMode` entry (`CAM_SETTING_MODE_ENTRY(func, data)`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CamModeData {
    /// `CAM_FUNC_*`, e.g. `CAM_FUNC_PARA1`.
    pub func: String,
    /// The data's symbol, e.g. `sSetNormal0ModeZParallelData`.
    pub data: String,
    /// The `CAM_FUNCDATA_*` arguments in order (`values[i].val`).
    pub values: Vec<i16>,
}

impl CameraData {
    pub fn oreg(&self, n: usize) -> i16 {
        self.oreg.get(n).copied().unwrap_or(0)
    }
    /// `CAM_DATA_SCALED(OREG(n))`.
    fn oreg_s(&self, n: usize) -> f32 {
        self.oreg(n) as f32 * 0.01
    }
    /// `sCameraSettings[setting]`.
    pub fn setting(&self, setting: i16) -> Option<&CamSettingData> {
        usize::try_from(setting).ok().and_then(|s| self.settings.get(s))
    }
    /// `sCameraSettings[setting].unk_00` (0 for a setting past the table).
    pub fn setting_flags(&self, setting: i16) -> u32 {
        self.setting(setting).map(|s| s.flags).unwrap_or(0)
    }
    /// `sCameraSettings[setting].cameraModes[mode]`.
    pub fn mode(&self, setting: i16, mode: i16) -> Option<&CamModeData> {
        self.setting(setting)?.modes.get(usize::try_from(mode).ok()?)?.as_ref()
    }
    /// The value `i` of a mode's data (`GET_NEXT_RO_DATA` in order).
    fn value(&self, (setting, mode): (i16, i16), i: usize) -> i16 {
        self.mode(setting, mode).and_then(|m| m.values.get(i)).copied().unwrap_or(0)
    }
    /// The `CAM_SET_*` value of a setting name.
    pub fn setting_id(&self, name: &str) -> Option<i16> {
        self.settings.iter().position(|s| s.name == name).map(|i| i as i16)
    }
}

// CAM_SET_* (camera.h) the camera and the ported actors name.
pub const CAM_SET_NONE: i16 = 0x00;
pub const CAM_SET_NORMAL0: i16 = 0x01;
pub const CAM_SET_DUNGEON0: i16 = 0x03;
/// `CAM_SET_CHU_BOWLING` ("BOWLING_BOMCHU"): the Bombchu Bowling Alley's lane.
pub const CAM_SET_CHU_BOWLING: i16 = 0x15;
pub const CAM_SET_PIVOT_CRAWLSPACE: i16 = 0x16;
pub const CAM_SET_PIVOT_SHOP_BROWSING: i16 = 0x17;
pub const CAM_SET_PIVOT_IN_FRONT: i16 = 0x18;
pub const CAM_SET_PREREND_FIXED: i16 = 0x19;
pub const CAM_SET_PREREND_PIVOT: i16 = 0x1A;
pub const CAM_SET_DOOR0: i16 = 0x1C;
pub const CAM_SET_DOORC: i16 = 0x1D;
pub const CAM_SET_CRAWLSPACE: i16 = 0x1E;
pub const CAM_SET_FREE0: i16 = 0x21;
/// `CAM_SET_CS_0` ("DEMO0"): a cutscene script's camera (`Camera_Demo1`).
pub const CAM_SET_CS_0: i16 = 0x25;
/// `CAM_SET_SLOW_CHEST_CS` ("ITEM0"): a big chest opening on a major item.
pub const CAM_SET_SLOW_CHEST_CS: i16 = 0x28;
pub const CAM_SET_CS_ATTENTION: i16 = 0x2B;
/// `CAM_SET_BEAN_GENERIC` ("UFOBEAN"), `CAM_SET_BEAN_LOST_WOODS` ("LIFTBEAN"): the beanstalk lifts.
pub const CAM_SET_BEAN_GENERIC: i16 = 0x2C;
pub const CAM_SET_BEAN_LOST_WOODS: i16 = 0x2D;
pub const CAM_SET_SCENE_TRANSITION: i16 = 0x2F;
/// `CAM_SET_ELEVATOR_PLATFORM` ("HIDAN1"): the Fire Temple's rising platforms, the Spirit Temple's
/// (`Camera_Special7`).
pub const CAM_SET_ELEVATOR_PLATFORM: i16 = 0x30;
/// `CAM_SET_FIRE_STAIRCASE` ("HIDAN2"): the Fire Temple's stairs driven down (`Camera_Special4`).
pub const CAM_SET_FIRE_STAIRCASE: i16 = 0x31;
pub const CAM_SET_MEADOW_BIRDS_EYE: i16 = 0x35;
pub const CAM_SET_MEADOW_UNUSED: i16 = 0x36;
pub const CAM_SET_TURN_AROUND: i16 = 0x38;
/// `CAM_SET_PIVOT_VERTICAL` ("CIRCLE6"): lowering platforms (`Camera_Special0`).
pub const CAM_SET_PIVOT_VERTICAL: i16 = 0x39;
pub const CAM_SET_MAX: i16 = 0x42;

/// The mode functions the settings' data names (`CAM_FUNC_*`; a mode without data falls back,
/// `GameCamera::update`).
const PORTED: &[&str] = &[
    "CAM_FUNC_NORM1",
    "CAM_FUNC_PARA1",
    "CAM_FUNC_KEEP1",
    "CAM_FUNC_KEEP3",
    "CAM_FUNC_KEEP0",
    "CAM_FUNC_FIXD1",
    "CAM_FUNC_FIXD2",
    "CAM_FUNC_FIXD3",
    "CAM_FUNC_FIXD4",
    "CAM_FUNC_DATA4",
    "CAM_FUNC_UNIQ0",
    "CAM_FUNC_UNIQ2",
    "CAM_FUNC_SPEC0",
    "CAM_FUNC_SPEC4",
    "CAM_FUNC_SPEC5",
    "CAM_FUNC_SPEC7",
    "CAM_FUNC_UNIQ3",
    "CAM_FUNC_UNIQ6",
    "CAM_FUNC_UNIQ7",
    "CAM_FUNC_SPEC9",
    "CAM_FUNC_KEEP4",
    "CAM_FUNC_DEMO3",
    "CAM_FUNC_SUBJ4",
    "CAM_FUNC_SUBJ3",
    "CAM_FUNC_DEMO1",
    "CAM_FUNC_UNIQ9",
    "CAM_FUNC_DEMO9",
    "CAM_FUNC_DEMO5",
    "CAM_FUNC_DEMO6",
    "CAM_FUNC_JUMP1",
    "CAM_FUNC_JUMP2",
    "CAM_FUNC_JUMP3",
    "CAM_FUNC_UNIQ1",
    "CAM_FUNC_BATT1",
    "CAM_FUNC_SPEC6",
    "CAM_FUNC_BATT4",
    "CAM_FUNC_NORM3",
    "CAM_FUNC_NORM2",
    "CAM_FUNC_PARA3",
];

/// A sound the camera asks for (`z_camera.c`), played by the play state where the C plays it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CamSfx {
    /// `Camera_RequestModeImpl`' `sModeRequestFlags` (1, 2, 4 or 8): `Sfx_PlaySfxCentered(0)`,
    /// `NA_SE_SY_ATTENTION_ON` (`_URGENCY` in a dungeon room), `_URGENCY`, `_ON`.
    ModeChange(u8),
    /// First person refused: `NA_SE_SY_ERROR`.
    Error,
    /// `Camera_Subj4`'s `func_800F4010(&player->actor.projectedPos, player->floorSfxOffset + 0x8B0, 4.0f)`.
    Crawl,
    /// `Camera_Demo5`'s `Sfx_PlaySfxCentered(camera->data1)`.
    Sfx(u16),
}

// CAM_STAT_* (camera.h).
pub const CAM_STAT_CUT: i16 = 0;
pub const CAM_STAT_WAIT: i16 = 1;
pub const CAM_STAT_UNK3: i16 = 3;
pub const CAM_STAT_ACTIVE: i16 = 7;
pub const CAM_STAT_UNK100: i16 = 0x100;

// Camera ids (camera.h).
pub const NUM_CAMS: usize = 4;
pub const CAM_ID_MAIN: i16 = 0;
pub const CAM_ID_SUB_FIRST: i16 = 1;
pub const CAM_ID_NONE: i16 = -1;

/// `CAM_VIEW_UP` (camera.h): `camera->up` set by `Camera_SetViewParam`.
pub const CAM_VIEW_UP: i16 = 1 << 2;

/// `z_camera.c`'s file-scope state that every camera shares: what `Camera_Init` resets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraGlobals {
    /// `sCameraInterfaceField`: the letterbox (`0xF000`) and interface alpha (`0x0F00`) bits the
    /// last mode function asked for.
    pub interface_flags: i16,
    /// `sCameraHudVisibilityMode`: the alpha type last asked for.
    pub interface_alpha: u16,
    /// `sSceneInitLetterboxTimer`: after a `Camera_Init`, the main camera's first three active updates hold the
    /// interface at 0x3200 (the letterbox's target 32, alpha type 2).
    pub scene_init_letterbox_timer: i16,
    /// `Camera_Update`'s `sOOBTimer`: frames the camera's player has been over no floor.
    pub oob_timer: u32,
    /// `sNextUID`.
    pub next_uid: i16,
    /// `Camera_UpdateDistortion`'s statics `depthPhase` (0x3F0 at boot) and `screenPlanePhase`
    /// (0x156).
    pub depth_phase: i16,
    pub screen_plane_phase: i16,
}

impl CameraGlobals {
    /// As `Camera_Init` then `Camera_InitDataUsingPlayer` leave them for the main camera.
    pub fn main_init() -> CameraGlobals {
        let mut g = CameraGlobals { interface_flags: 0, interface_alpha: 0, scene_init_letterbox_timer: 0, oob_timer: 0, next_uid: 0, depth_phase: 0x3F0, screen_plane_phase: 0x156 };
        g.camera_init();
        // Camera_InitDataUsingPlayer, for the main camera.
        g.interface_flags = 0xB200u16 as i16;
        g
    }

    /// `Camera_Init`'s writes to the shared state (`sCameraLetterboxSize` 32 isn't kept: only
    /// `Camera_UpdateInterface` sets it before reading it). Returns the new camera's uid
    /// (`sNextUID`, skipping 0).
    pub fn camera_init(&mut self) -> i16 {
        let mut uid = self.next_uid;
        self.next_uid = self.next_uid.wrapping_add(1);
        if uid == 0 {
            uid = self.next_uid;
            self.next_uid = self.next_uid.wrapping_add(1);
        }
        self.interface_alpha = 0;
        self.interface_flags = 0xFF00u16 as i16;
        self.scene_init_letterbox_timer = 3;
        uid
    }
}

/// `func_800BB0A0` (`z_cutscene_spline.c`): the cubic B-spline through four points at `u`: position,
/// roll and view angle.
fn func_800bb0a0(u: f32, p: [[f32; 5]; 4]) -> (Vec3, f32, f32) {
    let u = u.min(1.0);
    let coeff = [(1.0 - u) * (1.0 - u) * (1.0 - u) / 6.0, u * u * u / 2.0 - u * u + 2.0 / 3.0, -u * u * u / 2.0 + u * u / 2.0 + u / 2.0 + 1.0 / 6.0, u * u * u / 6.0];
    let c = |k: usize| coeff[0] * p[0][k] + coeff[1] * p[1][k] + coeff[2] * p[2][k] + coeff[3] * p[3][k];
    (Vec3::new(c(0), c(1), c(2)), c(3), c(4))
}

/// `func_800BB2B4` (`z_cutscene_spline.c`): the point on the spline of `points` at `keyframe` +
/// `cur_frame`, then the step to the next frame, by the next two points' `nextPointFrame`s.
/// Returns the position, roll and fov (`None` for each left as it was, when the spline is over
/// before it starts), and true when the spline is over.
///
/// The fov isn't written when the spline returns early (a point `CS_CAM_STOP` within the next
/// three), as in the C.
pub fn func_800bb2b4(points: &[crate::cutscene::CutsceneCameraPoint], keyframe: &mut i16, cur_frame: &mut f32, fov: &mut f32) -> (bool, Option<(Vec3, f32)>) {
    use crate::cutscene::CS_CAM_STOP;
    let mut progress = *cur_frame;
    let key = *keyframe as i32;
    if key < 0 {
        progress = 0.0;
    }
    let pt = |i: i32| points.get(usize::try_from(i).unwrap_or(usize::MAX)).copied().unwrap_or_default();
    if pt(key).continue_flag == CS_CAM_STOP || pt(key + 1).continue_flag == CS_CAM_STOP || pt(key + 2).continue_flag == CS_CAM_STOP {
        return (true, None);
    }
    let mut data = [[0.0f32; 5]; 4];
    for (i, d) in data.iter_mut().enumerate() {
        let p = pt(key + i as i32);
        *d = [p.pos[0] as f32, p.pos[1] as f32, p.pos[2] as f32, p.camera_roll as f32, p.view_angle];
    }
    let (pos, roll, view_angle) = func_800bb0a0(progress, data);
    *fov = view_angle;
    let mut speed1 = 0.0;
    let mut speed2 = 0.0;
    if pt(*keyframe as i32 + 1).next_point_frame != 0 {
        speed1 = 1.0 / pt(*keyframe as i32 + 1).next_point_frame as f32;
    }
    if pt(*keyframe as i32 + 2).next_point_frame != 0 {
        speed2 = 1.0 / pt(*keyframe as i32 + 2).next_point_frame as f32;
    }
    let mut advance = (*cur_frame * (speed2 - speed1)) + speed1;
    if advance < 0.0 {
        advance = 0.0;
    }
    *cur_frame += advance;
    let mut ret = false;
    if *cur_frame >= 1.0 {
        *keyframe += 1;
        if pt(*keyframe as i32 + 3).continue_flag == CS_CAM_STOP {
            *keyframe = 0;
            ret = true;
        }
        *cur_frame -= 1.0;
    }
    (ret, Some((pos, roll)))
}

/// `Demo1ReadOnlyData`, `Demo1ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Demo1 {
    interface_flags: i16,
    cur_frame: f32,
    keyframe: i16,
    /// `Camera_Demo1`'s `csEyeUpdate`, `csAtUpdate` and `newRoll`, as last written.
    eye_update: Vec3,
    at_update: Vec3,
    roll: f32,
}

// CAM_MODE_* (camera.h).
pub const CAM_MODE_NORMAL: i16 = 0;
pub const CAM_MODE_Z_PARALLEL: i16 = 1;
pub const CAM_MODE_Z_TARGET_FRIENDLY: i16 = 2;
pub const CAM_MODE_TALK: i16 = 3;
pub const CAM_MODE_Z_TARGET_UNFRIENDLY: i16 = 4;
pub const CAM_MODE_WALL_CLIMB: i16 = 5;
pub const CAM_MODE_FIRST_PERSON: i16 = 6;
pub const CAM_MODE_AIM_ADULT: i16 = 7;
pub const CAM_MODE_Z_AIM: i16 = 8;
pub const CAM_MODE_HOOKSHOT_FLY: i16 = 9;
pub const CAM_MODE_AIM_BOOMERANG: i16 = 10;
pub const CAM_MODE_AIM_CHILD: i16 = 11;
pub const CAM_MODE_Z_WALL_CLIMB: i16 = 12;
pub const CAM_MODE_JUMP: i16 = 13;
pub const CAM_MODE_LEDGE_HANG: i16 = 14;
pub const CAM_MODE_Z_LEDGE_HANG: i16 = 15;
pub const CAM_MODE_FREE_FALL: i16 = 16;
pub const CAM_MODE_CHARGE: i16 = 17;
pub const CAM_MODE_STILL: i16 = 18;
pub const CAM_MODE_PUSH_PULL: i16 = 19;
pub const CAM_MODE_FOLLOW_BOOMERANG: i16 = 20;

// Named OREGs (regs.h).
const R_CAM_MAX_PITCH: usize = 5;
const R_CAM_DEFAULT_ANIM_TIME: usize = 23;
const R_CAM_MIN_PITCH_1: usize = 34;
const R_CAM_MIN_PITCH_2: usize = 35;
const R_CAM_PITCH_UPDATE_RATE_INV: usize = 7;
const R_CAM_PITCH_FLOOR_CHECK_NEAR_DIST_FAC: usize = 17;
const R_CAM_PITCH_FLOOR_CHECK_FAR_DIST_FAC: usize = 18;
const R_CAM_PITCH_FLOOR_CHECK_OFFSET_Y_FAC: usize = 19;
const R_CAM_PITCH_FLOOR_CHECK_NEAR_WEIGHT: usize = 20;
const R_CAM_AT_LERP_STEP_SCALE_MIN: usize = 41;
const R_CAM_AT_LERP_STEP_SCALE_FAC: usize = 42;
const R_CAM_YOFFSET_NORM: usize = 46;
const R_CAM_BATTLE1_ROLL_TARGET_BASE: usize = 36;
const R_CAM_BATTLE1_ROLL_STEP_SCALE: usize = 37;
const R_CAM_BATTLE1_XYZ_OFFSET_UPDATE_RATE_TARGET: usize = 40;
/// `BATTLE1_FLAG_0`, `BATTLE1_FLAG_1` (`camera.h`).
const BATTLE1_FLAG_0: i16 = 1 << 0;
const BATTLE1_FLAG_1: i16 = 1 << 1;
/// `PLAYER_STATE1_CHARGING_SPIN_ATTACK`.
const PLAYER_STATE1_CHARGING_SPIN_ATTACK: u32 = 1 << 12;

// ---------------------------------------------------------------------------------------------
// Maths (z_olib.c, math64.c, z_camera.c helpers)
// ---------------------------------------------------------------------------------------------

/// `VecSphGeo`: radius, pitch, yaw. "Geo" variants measure pitch from the horizon.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct VecSphGeo {
    pub r: f32,
    pub pitch: i16,
    pub yaw: i16,
}

fn atan_taylor_qf(x: f32) -> f32 {
    const COEFFS: [f32; 9] = [-1.0 / 3.0, 1.0 / 5.0, -1.0 / 7.0, 1.0 / 9.0, -1.0 / 11.0, 1.0 / 13.0, -1.0 / 15.0, 1.0 / 17.0, 0.0];
    let mut poly = x;
    let sq = x * x;
    let mut exp = x * sq;
    for c in COEFFS {
        let term = c * exp;
        if poly + term == poly {
            break;
        }
        poly += term;
        exp *= sq;
    }
    poly
}

/// `Math_FAtanTaylorF`.
fn atan_taylor_f(x: f32) -> f32 {
    let t = x.abs();
    if x == 0.0 {
        return 0.0;
    }
    if x.is_nan() {
        return f32::NAN;
    }
    let s2 = std::f32::consts::SQRT_2;
    if t <= s2 - 1.0 {
        return atan_taylor_qf(x);
    }
    let q = if t >= s2 + 1.0 {
        std::f32::consts::FRAC_PI_2 - atan_taylor_qf(1.0 / t)
    } else {
        std::f32::consts::FRAC_PI_4 - atan_taylor_qf((1.0 - t) / (1.0 + t))
    };
    if x > 0.0 { q } else { -q }
}

/// `Math_FAtan2F(y, x)` (`gUseAtanContFrac` is 0, so the Taylor series).
pub fn f_atan2f(y: f32, x: f32) -> f32 {
    use std::f32::consts::{FRAC_PI_2, PI};
    if x == 0.0 {
        if y == 0.0 {
            0.0
        } else if y > 0.0 {
            FRAC_PI_2
        } else {
            -FRAC_PI_2
        }
    } else if x >= 0.0 {
        atan_taylor_f(y / x)
    } else if y < 0.0 {
        atan_taylor_f(y / x) - PI
    } else {
        PI - atan_taylor_f(-(y / x))
    }
}

/// `RAD_TO_DEG`.
fn rad_to_deg(r: f32) -> f32 {
    r * (180.0 / std::f32::consts::PI)
}

/// `CAM_DEG_TO_BINANG`: `(s16)((degrees) * 182.04167f + .5f)`.
pub fn cam_deg_to_binang(d: f32) -> i16 {
    (d * 182.04167 + 0.5) as i32 as i16
}

/// `CAM_BINANG_TO_DEG` (the C's constants as written).
#[allow(clippy::excessive_precision)]
pub fn cam_binang_to_deg(b: i16) -> f32 {
    b as f32 * (360.0001525 / 65535.0)
}

/// `DEG_TO_RAD`.
fn deg_to_rad(d: f32) -> f32 {
    d * (std::f32::consts::PI / 180.0)
}

/// `OLib_Vec3fToVecSph`.
pub fn vec3_to_sph(v: Vec3) -> VecSphGeo {
    let dist_sq = v.x * v.x + v.z * v.z;
    let dist = dist_sq.sqrt();
    let pitch = if dist == 0.0 && v.y == 0.0 { 0 } else { cam_deg_to_binang(rad_to_deg(f_atan2f(dist, v.y))) };
    let r = (v.y * v.y + dist_sq).sqrt();
    let yaw = if v.x == 0.0 && v.z == 0.0 { 0 } else { cam_deg_to_binang(rad_to_deg(f_atan2f(v.x, v.z))) };
    VecSphGeo { r, pitch, yaw }
}

/// `OLib_Vec3fToVecGeo`.
pub fn vec3_to_sph_geo(v: Vec3) -> VecSphGeo {
    let mut s = vec3_to_sph(v);
    s.pitch = 0x3FFFi16.wrapping_sub(s.pitch);
    s
}

/// `OLib_Vec3fDiffToVecGeo(a, b)`: geographic coordinates of `b - a`.
pub fn diff_to_sph_geo(a: Vec3, b: Vec3) -> VecSphGeo {
    vec3_to_sph_geo(b - a)
}

/// `OLib_VecSphToVec3f`.
pub fn sph_to_vec3(s: VecSphGeo) -> Vec3 {
    let (sp, cp, sy, cy) = (sin_s(s.pitch), cos_s(s.pitch), sin_s(s.yaw), cos_s(s.yaw));
    Vec3::new(s.r * sp * sy, s.r * cp, s.r * sp * cy)
}

/// `OLib_VecGeoToVec3f`.
pub fn sph_geo_to_vec3(s: VecSphGeo) -> Vec3 {
    sph_to_vec3(VecSphGeo { r: s.r, pitch: 0x3FFFi16.wrapping_sub(s.pitch), yaw: s.yaw })
}

/// `Camera_AddVecGeoToVec3f`.
pub fn sph_geo_add(a: Vec3, s: VecSphGeo) -> Vec3 {
    a + sph_geo_to_vec3(s)
}

fn dist_xz(a: Vec3, b: Vec3) -> f32 {
    ((a.x - b.x).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

/// `OLib_ClampMinDist`.
fn clamp_min_dist(v: f32, min: f32) -> f32 {
    if min <= v.abs() { v } else if v >= 0.0 { min } else { -min }
}

/// `OLib_ClampMaxDist`.
fn clamp_max_dist(v: f32, max: f32) -> f32 {
    if v.abs() <= max { v } else if v >= 0.0 { max } else { -max }
}

/// `OLib_Vec3fDistNormalize(a, b)`: unit vector from `a` to `b`.
fn dist_normalize(a: Vec3, b: Vec3) -> Vec3 {
    let v = b - a;
    v / clamp_min_dist(v.length(), 0.01)
}

/// `Camera_LERPCeilF`.
pub fn lerp_ceil_f(target: f32, cur: f32, step_scale: f32, min_diff: f32) -> f32 {
    let diff = target - cur;
    if diff.abs() >= min_diff { cur + diff * step_scale } else { target }
}

/// `Camera_LERPCeilS`.
pub fn lerp_ceil_s(target: i16, cur: i16, step_scale: f32, min_diff: i16) -> i16 {
    let diff = target.wrapping_sub(cur);
    if (diff as i32).abs() >= min_diff as i32 {
        let step = (diff as f32 * step_scale + 0.5) as i32 as i16;
        (cur as i32 + step as i32) as i16
    } else {
        target
    }
}

/// `Camera_LERPFloorS`: like `Camera_LERPCeilS`, but within `minDiff` it stays at `cur`.
pub fn lerp_floor_s(target: i16, cur: i16, step_scale: f32, min_diff: i16) -> i16 {
    let diff = target.wrapping_sub(cur);
    if (diff as i32).abs() >= min_diff as i32 {
        let step = (diff as f32 * step_scale + 0.5) as i32 as i16;
        (cur as i32 + step as i32) as i16
    } else {
        cur
    }
}

/// `Camera_LERPFloorF`: like `Camera_LERPCeilF`, but within `minDiff` it stays at `cur`.
pub fn lerp_floor_f(target: f32, cur: f32, step_scale: f32, min_diff: f32) -> f32 {
    let diff = target - cur;
    if diff.abs() >= min_diff { cur + diff * step_scale } else { cur }
}

/// `Camera_LERPCeilVec3f`.
fn lerp_ceil_vec3(target: Vec3, cur: &mut Vec3, y_step: f32, xz_step: f32, min_diff: f32) {
    cur.x = lerp_ceil_f(target.x, cur.x, xz_step, min_diff);
    cur.y = lerp_ceil_f(target.y, cur.y, y_step, min_diff);
    cur.z = lerp_ceil_f(target.z, cur.z, xz_step, min_diff);
}

/// `Camera_InterpolateCurve`.
pub fn interpolate_curve(a: f32, b: f32) -> f32 {
    let t = 0.4f32;
    let abs_b = b.abs();
    if a < abs_b {
        1.0
    } else {
        let t2 = 1.0 - t;
        if a * t2 > abs_b {
            (b * b * (1.0 - t)) / (a * t2).powi(2)
        } else {
            1.0 - ((a - abs_b).powi(2) * t) / (0.4 * a).powi(2)
        }
    }
}

/// `Math3D_Cos`.
fn math3d_cos(a: Vec3, b: Vec3) -> f32 {
    let m = a.length() * b.length();
    if is_zero(m) { 0.0 } else { a.dot(b) / m }
}

/// `Math3D_PlaneVsPlaneNewLine`: a point and direction of the planes' intersection.
fn plane_vs_plane_line(a: Vec3, a_dist: f32, b: Vec3, b_dist: f32) -> Option<(Vec3, Vec3)> {
    let dir = a.cross(b);
    if is_zero(dir.x) && is_zero(dir.y) && is_zero(dir.z) {
        return None;
    }
    // Math3D_FindPointOnPlaneIntersect(a1, a2, b1, b2, axis3Dir, aDist, bDist).
    let find = |a1: f32, a2: f32, b1: f32, b2: f32, d: f32| ((a2 * b_dist - b2 * a_dist) / d, (b1 * a_dist - a1 * b_dist) / d);
    let (dx, dy, dz) = (dir.x.abs(), dir.y.abs(), dir.z.abs());
    let point = if dx >= dy && dx >= dz {
        let (y, z) = find(a.y, a.z, b.y, b.z, dir.x);
        Vec3::new(0.0, y, z)
    } else if dy >= dx && dy >= dz {
        let (z, x) = find(a.z, a.x, b.z, b.x, dir.y);
        Vec3::new(x, 0.0, z)
    } else {
        let (x, y) = find(a.x, a.y, b.x, b.y, dir.z);
        Vec3::new(x, y, 0.0)
    };
    Some((point, dir))
}

/// `Math3D_LineVsLineClosestTwoPoints`: the point on line A closest to line B.
fn line_vs_line_closest(a0: Vec3, a1: Vec3, b0: Vec3, b1: Vec3) -> Option<Vec3> {
    let la = a1 - a0;
    let lb = b1 - b0;
    let sq = lb.length_squared();
    if is_zero(sq) {
        return None;
    }
    let scale = 1.0 / sq;
    let comp_a = la.dot(lb) * scale;
    let comp_ba = lb.dot(a0 - b0) * scale;
    let a_perp = la - lb * comp_a;
    let sq = a_perp.length_squared();
    if is_zero(sq) {
        return None;
    }
    let ba_perp = (a0 - b0) - lb * comp_ba;
    let t = -a_perp.dot(ba_perp) / sq;
    Some(la * t + a0)
}

// ---------------------------------------------------------------------------------------------
// The camera
// ---------------------------------------------------------------------------------------------

/// `CamColChk`.
#[derive(Debug, Clone, Copy, Default)]
struct ColChk {
    pos: Vec3,
    norm: Vec3,
    poly: Option<PolyId>,
    sph_norm: VecSphGeo,
}

/// `SwingAnimation`.
#[derive(Debug, Clone, Copy, Default)]
struct Swing {
    collision_close_point: Vec3,
    at_eye_poly: Option<PolyId>,
    swing_update_rate: f32,
    unk_14: i16,
    unk_16: i16,
    unk_18: i16,
    swing_update_rate_timer: i16,
}

/// `Normal1ReadOnlyData`.
#[derive(Debug, Clone, Copy, Default)]
struct Norm1Ro {
    y_offset: f32,
    dist_min: f32,
    dist_max: f32,
    unk_0c: f32,
    unk_10: f32,
    unk_14: f32,
    fov_target: f32,
    at_lerp_scale_max: f32,
    pitch_target: i16,
    interface_flags: i16,
}

/// `Normal3ReadOnlyData` (riding Epona, `CAM_SET_HORSE`).
#[derive(Debug, Clone, Copy, Default)]
struct Norm3Ro {
    y_offset: f32,
    dist_min: f32,
    dist_max: f32,
    pitch_target: i16,
    yaw_update_speed: f32,
    unk_10: f32,
    fov_target: f32,
    max_at_lerp_scale: f32,
    interface_field: i16,
}

/// `Normal3ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Norm3Rw {
    swing: Swing,
    cur_pitch: i16,
    unk_1c: f32,
    unk_20: f32,
    yaw_upd_amt: i16,
    dist_timer: i16,
    yaw_timer: i16,
}

/// `Normal2ReadOnlyData` (`unk_10` is never read).
#[derive(Debug, Clone, Copy, Default)]
struct Norm2Ro {
    unk_00: f32,
    unk_04: f32,
    unk_08: f32,
    unk_0c: f32,
    unk_14: f32,
    unk_18: f32,
    unk_1c: i16,
    interface_field: i16,
}

/// `Normal2ReadWriteData` (`unk_18` is only ever 0).
#[derive(Debug, Clone, Copy, Default)]
struct Norm2Rw {
    unk_00: Vec3,
    unk_0c: Vec3,
    unk_1c: f32,
    unk_20: i16,
    unk_22: i16,
    unk_24: f32,
    unk_28: i16,
}

/// `Normal1ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Norm1Rw {
    swing: Swing,
    y_offset: f32,
    unk_20: f32,
    slope_pitch_adj: i16,
    swing_yaw_target: i16,
    unk_28: i16,
    start_swing_timer: i16,
}

/// `Jump1ReadOnlyData`, `Jump1ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Jump1Ro {
    at_y_offset: f32,
    dist_min: f32,
    dist_max: f32,
    yaw_update_rate_target: f32,
    max_yaw_update: f32,
    // (itemType, value 5, is never used.)
    at_lerp_scale_max: f32,
    interface_flags: i16,
}
#[derive(Debug, Clone, Copy, Default)]
struct Jump1Rw {
    swing: Swing,
    unk_1c: f32,
    unk_20: VecSphGeo,
}

/// `Jump2ReadOnlyData`, `Jump2ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Jump2Ro {
    at_y_offset: f32,
    min_dist: f32,
    max_dist: f32,
    min_max_dist_factor: f32,
    yaw_upd_rate_target: f32,
    xz_upd_rate_target: f32,
    fov_target: f32,
    at_lerp_step_scale: f32,
    interface_flags: i16,
}
#[derive(Debug, Clone, Copy, Default)]
struct Jump2Rw {
    floor_y: f32,
    yaw_target: i16,
    /// `initYawDiff`, `onFloor`: set but not read.
    init_yaw_diff: i16,
    yaw_adj: i16,
    on_floor: i16,
    anim_timer: i16,
}

/// `Jump3ReadOnlyData`.
#[derive(Debug, Clone, Copy, Default)]
struct Jump3Ro {
    y_offset: f32,
    dist_min: f32,
    dist_max: f32,
    pitch_target: i16,
    swing_update_rate: f32,
    /// `unk_10`: read, unused.
    #[allow(dead_code)]
    unk_10: f32,
    unk_14: f32,
    fov_target: f32,
    unk_1c: f32,
    interface_field: i16,
}
/// `Jump3ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Jump3Rw {
    swing: Swing,
    /// `unk_1C`: the floor when the mode started (set, unused).
    unk_1c: f32,
    anim_timer: i16,
    /// `mode`: the data's mode, `CAM_MODE_NORMAL` or (the eye under water) `CAM_MODE_AIM_BOOMERANG`.
    mode: i16,
}

/// `Unique1ReadOnlyData`, `Unique1ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Uniq1Ro {
    y_offset: f32,
    dist_min: f32,
    dist_max: f32,
    fov_target: f32,
    at_lerp_scale_max: f32,
    pitch_target: i16,
    interface_flags: i16,
}
#[derive(Debug, Clone, Copy, Default)]
struct Uniq1Rw {
    /// `unk_00`: unused.
    unk_00: f32,
    yaw_target: i16,
    yaw_target_adj: i16,
    timer: i16,
}

/// `Parallel1ReadOnlyData`.
#[derive(Debug, Clone, Copy, Default)]
struct Para1Ro {
    y_offset: f32,
    dist_target: f32,
    pitch_target: i16,
    yaw_target: i16,
    unk_08: f32,
    unk_0c: f32,
    fov_target: f32,
    unk_14: f32,
    interface_flags: i16,
    unk_18: f32,
    unk_1c: f32,
}

/// `Parallel1ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Para1Rw {
    unk_00_x: f32,
    y_target: f32,
    unk_10: i16,
    yaw_target: i16,
    pitch_target: i16,
    unk_16: i16,
    anim_timer: i16,
}

/// `KeepOn1ReadOnlyData`.
#[derive(Debug, Clone, Copy, Default)]
struct Keep1Ro {
    unk_00: f32,
    unk_04: f32,
    unk_08: f32,
    unk_0c: f32,
    unk_10: f32,
    unk_14: f32,
    unk_18: f32,
    unk_1c: f32,
    unk_20: f32,
    unk_24: f32,
    interface_flags: i16,
    unk_28: f32,
    unk_2c: f32,
}

/// `KeepOn3ReadOnlyData`.
#[derive(Debug, Clone, Copy, Default)]
struct Keep3Ro {
    y_offset: f32,
    min_dist: f32,
    max_dist: f32,
    swing_yaw_initial: f32,
    swing_yaw_final: f32,
    swing_pitch_initial: f32,
    swing_pitch_final: f32,
    swing_pitch_adj: f32,
    fov_target: f32,
    at_lerp_scale_max: f32,
    init_timer: i16,
    flags: i16,
}

/// `KeepOn3ReadWriteData` (`eyeToAtTarget` is (r, yaw, pitch) steps as x, y, z).
#[derive(Debug, Clone, Copy, Default)]
struct Keep3Rw {
    eye_to_at_target: Vec3,
    target: Option<ActorHandle>,
    at_target: Vec3,
    anim_timer: i16,
}

/// `KeepOn0ReadOnlyData`, `KeepOn0ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Keep0 {
    fov_scale: f32,
    yaw_scale: f32,
    timer_init: i16,
    interface_flags: i16,
    fov_target: f32,
    anim_timer: i16,
}

/// `sCamCheckAroundOffsetsYaw`, `sCamCheckAroundOffsetsPitch` (`z_camera_data.inc.c`): the yaw and pitch offsets `Camera_KeepOn3`
/// tries in turn when the line to its eye is blocked.
const S_CAM_CHECK_AROUND_OFFSETS_YAW: [u16; 14] = [0x0AAA, 0xF556, 0x1555, 0xEAAB, 0x2AAA, 0xD556, 0x3FFF, 0xC001, 0x5555, 0xAAAB, 0x6AAA, 0x9556, 0x7FFF, 0x0000];
const S_CAM_CHECK_AROUND_OFFSETS_PITCH: [u16; 14] = [0x0000, 0x02C6, 0x058C, 0x0000, 0x0000, 0xFD3A, 0x0000, 0x0852, 0x0000, 0x0000, 0x0B18, 0x02C6, 0xFA74, 0x0000];

/// `KeepOn4ReadOnlyData` (`yOffset` .. `initTimer`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Keep4Ro {
    y_offset: f32,
    eye_dist: f32,
    pitch_target: f32,
    yaw_target: f32,
    at_offset_player_forwards: f32,
    unk_14: f32,
    fov_target: f32,
    interface_field: i16,
    init_timer: i16,
}

/// `KeepOn4ReadWriteData`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Keep4Rw {
    at_to_eye_target_step_yaw: f32,
    at_to_eye_target_step_pitch: f32,
    unk_08: f32,
    at_to_eye_target_yaw: i16,
    at_to_eye_target_pitch: i16,
    anim_timer: i16,
    unk_12: i16,
    item_type: i16,
}

/// `Demo3ReadOnlyData`, `Demo3ReadWriteData`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Demo3 {
    fov: f32,
    interface_flags: i16,
    initial_at: Vec3,
    unk_0c: f32,
    anim_frame: i16,
    yaw_dir: i16,
}

/// `D_8011D658` (`z_camera_data.inc.c`): `Camera_Demo3`'s eye offsets (r, pitch, yaw) at its four
/// key frames.
const D_8011D658: [VecSphGeo; 4] = [
    VecSphGeo { r: 50.0, pitch: 0xEE3Au16 as i16, yaw: 0xD558u16 as i16 },
    VecSphGeo { r: 75.0, pitch: 0x0000, yaw: 0x8008u16 as i16 },
    VecSphGeo { r: 80.0, pitch: 0xEE3Au16 as i16, yaw: 0x8008u16 as i16 },
    VecSphGeo { r: 15.0, pitch: 0xEE3Au16 as i16, yaw: 0x8008u16 as i16 },
];
/// `D_8011D678`: its `at` offsets from where the chest opening started.
const D_8011D678: [Vec3; 4] = [Vec3::new(0.0, 40.0, 20.0), Vec3::new(0.0, 40.0, 0.0), Vec3::new(0.0, 3.0, -3.0), Vec3::new(0.0, 3.0, -3.0)];

/// `Subj4ReadOnlyData` (`interfaceFlags`, the only value it reads) and `Subj4ReadWriteData`
/// (`crawlspaceLine` is an `InfiniteLine`: the crawlspace's line through `line_point` along
/// `line_dir`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Subj4 {
    interface_flags: i16,
    line_point: Vec3,
    line_dir: Vec3,
    xz_speed: f32,
    eye_lerp: f32,
    eye_lerp_phase: i16,
    is_sfx_off: bool,
    forward_yaw: i16,
    zoom_timer: i16,
}

/// `Subj3ReadWriteData`: where the eye was when first person began, and the frames of the
/// ease into it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Subj3 {
    r: f32,
    yaw: i16,
    pitch: i16,
    anim_timer: i16,
}

/// `BINANG_LERPIMPINV(v0, v1, t)`: `v0 + (s16)(v1 - v0) / t`, an integer division.
fn binang_lerpimpinv(v0: i16, v1: i16, t: i16) -> i16 {
    (v0 as i32 + v1.wrapping_sub(v0) as i32 / t as i32) as i16
}

/// `Camera_XZAngle(to, from)`.
pub(crate) fn camera_xz_angle(to: Vec3, from: Vec3) -> i16 {
    cam_deg_to_binang(rad_to_deg(f_atan2f(from.x - to.x, from.z - to.z)))
}

/// `Battle1ReadOnlyData`.
#[derive(Debug, Clone, Copy, Default)]
struct Batt1Ro {
    y_offset: f32,
    distance: f32,
    swing_yaw_initial: f32,
    swing_yaw_final: f32,
    swing_pitch_initial: f32,
    swing_pitch_final: f32,
    swing_pitch_adj: f32,
    fov: f32,
    at_lerp_scale_on_ground: f32,
    y_offset_off_ground: f32,
    at_lerp_scale_off_ground: f32,
    interface_field: i16,
}

/// `Battle1ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Batt1Rw {
    initial_eye_to_at_dist: f32,
    roll: f32,
    y_pos_offset: f32,
    target: Option<ActorHandle>,
    unk_10: f32,
    /// Unused.
    unk_14: i16,
    initial_eye_to_at_yaw: i16,
    initial_eye_to_at_pitch: i16,
    anim_timer: i16,
    charge_timer: i16,
}

/// `Battle4ReadOnlyData` (`CAM_FUNCDATA_BATT4`).
#[derive(Debug, Clone, Copy, Default)]
struct Batt4Ro {
    y_offset: f32,
    r_target: f32,
    pitch_target: i16,
    lerp_update_rate: f32,
    fov_target: f32,
    at_lerp_target: f32,
    interface_field: i16,
}

/// `Battle4ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Batt4Rw {
    anim_timer: i16,
}

/// `KeepOn1ReadWriteData`.
#[derive(Debug, Clone, Copy, Default)]
struct Keep1Rw {
    unk_00: f32,
    unk_04: f32,
    unk_08: f32,
    unk_0c: Option<ActorHandle>,
    unk_10: i16,
    unk_12: i16,
    unk_14: i16,
    unk_16: i16,
}

/// `Camera_Special5`'s `paramData` (`Special5ReadOnlyData`, `Special5ReadWriteData`).
#[derive(Debug, Clone, Copy, Default)]
struct Special5 {
    y_offset: f32,
    eye_dist: f32,
    min_dist_for_rot: f32,
    fov_target: f32,
    at_max_lerp_scale: f32,
    timer_init: i16,
    pitch: i16,
    interface_field: i16,
    anim_timer: i16,
}

/// `Camera_Special6`'s `paramData` (`Special6ReadOnlyData`, `Special6ReadWriteData`).
#[derive(Debug, Clone, Copy, Default)]
struct Special6 {
    interface_field: i16,
    initial_player_y: f32,
    anim_timer: i16,
}

/// The fixed and data cameras' `paramData` (`Fixed1`..`Fixed4`, `Data4`; `camera.h`).
#[derive(Debug, Clone, Copy, Default)]
struct FixedData {
    // Fixed1ReadOnlyData / Fixed1ReadWriteData.
    fixd1_unk_00: f32,
    fixd1_lerp_step: f32,
    fixd1_fov: f32,
    fixd1_interface_field: i16,
    fixd1_eye_pos_target: Vec3,
    fixd1_eye_rot_target: [i16; 3],
    fixd1_rw_fov: i16,
    // Fixed2ReadOnlyData / Fixed2ReadWriteData.
    fixd2_y_offset: f32,
    fixd2_eye_step_scale: f32,
    fixd2_pos_step_scale: f32,
    fixd2_fov: f32,
    fixd2_interface_flags: i16,
    fixd2_eye: Vec3,
    fixd2_rw_fov: i16,
    // Fixed3ReadOnlyData / Fixed3ReadWriteData.
    fixd3_interface_flags: i16,
    fixd3_rot: [i16; 3],
    fixd3_fov: i16,
    fixd3_upd_dir_timer: i16,
    fixd3_room_image_override_bg_cam_index: i16,
    // Fixed4ReadOnlyData / Fixed4ReadWriteData.
    fixd4_y_offset: f32,
    fixd4_speed_to_eye_pos: f32,
    fixd4_follow_speed: f32,
    fixd4_fov: f32,
    fixd4_interface_flags: i16,
    fixd4_eye_target: Vec3,
    fixd4_rw_follow_speed: f32,
    // Data4ReadOnlyData / Data4ReadWriteData.
    data4_y_offset: f32,
    data4_fov: f32,
    data4_interface_flags: i16,
    data4_eye_pos: Vec3,
    data4_eye_rot: [i16; 3],
    data4_rw_fov: i16,
    data4_flags: i16,
}

/// The unique and special cameras' `paramData` (`Unique0`, `Unique2`, `Unique3`, `Unique6`,
/// `Unique7`, `Special9`).
#[derive(Debug, Clone, Copy, Default)]
struct UniqueData {
    // Unique0: roData.interfaceFlags; rwData.initalPos, animTimer, eyeAndDirection.
    uniq0_interface_flags: i16,
    uniq0_inital_pos: Vec3,
    uniq0_anim_timer: i16,
    uniq0_eye_point: Vec3,
    uniq0_eye_dir: Vec3,
    // Unique2ReadOnlyData / Unique2ReadWriteData.
    uniq2_y_offset: f32,
    uniq2_dist_target: f32,
    uniq2_fov_target: f32,
    uniq2_interface_flags: i16,
    uniq2_unk_00: f32,
    uniq2_unk_04: i16,
    // Unique3ReadOnlyData / Unique3ReadWriteData.
    uniq3_y_offset: f32,
    uniq3_fov: f32,
    uniq3_interface_flags: i16,
    uniq3_initial_fov: f32,
    uniq3_initial_dist: f32,
    // Unique6ReadOnlyData.
    uniq6_interface_flags: i16,
    // Unique7ReadOnlyData / Unique7ReadWriteData.
    uniq7_fov: f32,
    uniq7_interface_flags: i16,
    uniq7_unk_00_x: i16,
    // Special9ReadOnlyData / Special9ReadWriteData.
    spec9_y_offset: f32,
    spec9_unk_04: f32,
    spec9_interface_flags: i16,
    spec9_target_yaw: i16,
}

/// An `OnePointCsFull*` into the one-point tables (`crate::onepoint::OnePointStatics`): the
/// table and the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyFramesRef {
    pub table: usize,
    pub start: usize,
}

/// `OnePointCsInfo` (`paramData.uniq9.csInfo`, `ONEPOINT_CS_INFO`): the keyframes
/// `Camera_Unique9` plays.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct OnePointCsInfo {
    pub key_frame_cnt: i32,
    /// `keyFrames` (`None`: NULL).
    pub key_frames: Option<KeyFramesRef>,
}

/// `OnePointCamData` (`paramData.demo9.onePointCamData`, `OnePointCutscene_SetCsCamPoints`):
/// `Camera_Demo9`'s splines, by their index in the one-point tables' point lists.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct OnePointCamData {
    pub at_points: Option<usize>,
    pub eye_points: Option<usize>,
    /// `actionParameters`: what the points are relative to (bits 0..11), and what happens at
    /// the end (0x1000 copies the camera to the main one, 0x2000 starts 1020).
    pub action_parameters: i16,
    pub init_timer: i16,
}

/// `Unique9ReadOnlyData`, `Unique9ReadWriteData`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Uniq9 {
    interface_flags: i16,
    /// `curKeyFrame`: the row last advanced to.
    cur_key_frame: Option<KeyFramesRef>,
    at_target: Vec3,
    eye_target: Vec3,
    player_pos: Vec3,
    fov_target: f32,
    at_eye_offset_target: VecSphGeo,
    roll_target: i16,
    cur_key_frame_idx: i16,
    unk_38: i16,
    is_new_key_frame: bool,
    key_frame_timer: i16,
}

/// `Demo9ReadOnlyData`, `Demo9ReadWriteData`, and the spline's outputs as last written (the
/// stack slots a call that returns early leaves as they were).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Demo9 {
    interface_flags: i16,
    keyframe: i16,
    finish_action: i32,
    cur_frame: f32,
    anim_timer: i16,
    do_lerp_at: bool,
    eye_update: Vec3,
    at_update: Vec3,
    roll: f32,
}

/// `Demo6ReadWriteData`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Demo6 {
    anim_timer: i16,
    at_target: Vec3,
}

/// What the camera functions read of an actor (`camera->target`, `camera->player`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CamActor {
    pub handle: ActorHandle,
    pub category: usize,
    /// `update != NULL`: not killed.
    pub alive: bool,
    /// `Actor_GetFocus`, `Actor_GetWorld`, and `Actor_GetWorldPosShapeRot`'s rotation.
    pub focus_pos: Vec3,
    pub focus_rot: [i16; 3],
    pub world_pos: Vec3,
    pub world_rot: [i16; 3],
    pub shape_rot: [i16; 3],
    /// `Actor_GetScreenPos` with the last frame's `viewProjectionMtxF`.
    pub screen_pos: (i16, i16),
    /// `func_800C0D34`: a door's front yaw, when it's a transition actor between two rooms.
    pub door_yaw: Option<i16>,
}

/// What a camera function does to the rest of play from inside the C's `Camera_Update`,
/// applied by the play state right after the update, in order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CamRequest {
    /// `Player_SetCsAction(play, actor, mode)` (`door` false) or `Player_SetCsActionWithHaltedActors` (true).
    PlayerCsMode { actor: Option<ActorHandle>, mode: u8, door: bool },
    /// `Camera_Unique9`'s action flag 0x40: Player held where he was (`y` only swimming).
    PlayerPos { x: f32, z: f32, y: Option<f32> },
    /// `Camera_Demo5` while swimming: `PLAYER_STATE1_29` and `freezeTimer`.
    PlayerFreeze { timer: i16 },
    /// `Camera_Copy(play->cameraPtrs[dest], camera)` with the camera's at, eye, fov and roll then.
    CopyTo { dest: i16, at: Vec3, eye: Vec3, fov: f32, roll: i16 },
    /// `Camera_RequestModeImpl(play->cameraPtrs[cam], mode, flags)`.
    ChangeModeFlags { cam: i16, mode: i16, flags: u8 },
    /// `OnePointCutscene_Init(play, cs_id, timer, NULL, parent)`.
    OnePointInit { cs_id: i16, timer: i16, parent: i16 },
    /// `Environment_EnableUnderwaterLights(play, waterLightsIndex)` (`Some`) or
    /// `Environment_DisableUnderwaterLights` (`None`): the eye going under or out of water.
    UnderwaterLights(Option<u8>),
    /// `Audio_SetExtraFilter(filter)`: 0x20 with the eye under water, else 0.
    ExtraFilter(u8),
    /// `View_SetDistortionOrientation`, `View_SetDistortionScale`, `View_SetDistortionSpeed` on
    /// `play->view` (`Camera_UpdateDistortion`).
    ViewDistortion { orientation: Vec3, scale: Vec3, speed: f32 },
    /// `View_ClearDistortion(&play->view)`.
    ViewClearDistortion,
}

/// What `Camera_Update` is given each frame besides the camera data.
pub struct CamFrame<'a> {
    /// Where Link browses a shop's shelves from (`PlayState::browse_shelves`), and whether the place's a
    /// shop with cameras of its own.
    pub shelves: Option<(BgCamFuncData, bool)>,
    pub col: &'a CollisionContext,
    pub player: PlayerView,
    /// `Actor_GetFocus(camera->target)`, or `None` when there's no target or it was killed
    /// (`target->update == NULL`).
    pub target_focus: Option<Vec3>,
    /// `Actor_GetWorldPosShapeRot(doorParams.doorActor)`: the door's position and shape
    /// rotation, if the door camera has one.
    pub door: Option<(Vec3, [i16; 3])>,
    /// `play->transitionMode != TRANS_MODE_OFF`.
    pub transitioning: bool,
    /// `play->state.frames`.
    pub frames: u32,
    /// `D_8015BD7C->state.input[0]`: the modes that end on a button press read it.
    pub input: Input,
    /// Player (`camera->player`), and the OC colliders registered this frame, for
    /// `CollisionCheck_LineOCCheck`.
    pub player_actor: Option<ActorHandle>,
    pub oc_lines: &'a crate::collision_check::OcLines,
    /// `play->csCtx.state != CS_STATE_IDLE`.
    pub cs_active: bool,
    /// `camera->target`'s world position and shape rotation (`Actor_GetWorldPosShapeRot`), for
    /// `Camera_KeepOn4`'s target-relative item cameras.
    pub target_pos_rot: Option<(Vec3, [i16; 3])>,
    /// `camera->target` as the one-point cameras read it (`None`: NULL).
    pub target: Option<CamActor>,
    /// Player as `camera->player` (`None`: no Player).
    pub player_actor_info: Option<CamActor>,
    /// `play->view`'s eye, at and fovy: the view the last active camera set (`View_LookAt`).
    pub view: CamView,
    /// The main camera's `playerPosRot` (its position and shape yaw), which `Camera_Demo9`
    /// turns its points around.
    pub main_player_pos_rot: (Vec3, i16),
    /// `player->bodyPartsPos[PLAYER_BODYPART_WAIST]` (`Camera_Unique1`).
    pub player_waist: Vec3,
    /// `player->meleeWeaponState != 0` and `gSaveContext.save.info.playerData.health`
    /// (`Camera_Battle1`'s fov).
    pub player_melee_weapon_active: bool,
    pub health: i16,
    /// `play->envCtx.skyboxDisabled` (the room's `SCENE_CMD_SKYBOX_DISABLES`).
    pub skybox_disabled: bool,
    /// `play->cameraPtrs`: each camera's eye and at before this update (`None`: NULL), which
    /// `Quake_Update` reads for the quakes on the other cameras (`crate::quake`).
    pub cameras: [Option<(Vec3, Vec3)>; NUM_CAMS],
    /// `play->sceneId` (`BgCheck_GetWaterSurfaceAllHack`'s Zora's Domain box).
    pub scene_id: u16,
    /// The current room, as `func_80057FC4` reads it (leaving the water).
    pub room: CamRoom,
}

/// `paramData.doorParams` (`Camera_ChangeDoorCam`): what a door camera reads. In the C it's
/// in the union with the mode functions' data, so a function's reload overwrites it; here it
/// stays until the next `Camera_ChangeDoorCam` (the only difference is for a `START1` camera
/// whose own timer is -1, reached some other way than a spawn or a door).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DoorParams {
    pub door_actor: Option<ActorHandle>,
    pub bg_cam_index: i16,
    pub timer1: i16,
    pub timer2: i16,
    pub timer3: i16,
}

/// What `func_80057FC4` reads of the current room.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CamRoom {
    /// `roomShape->base.type == ROOM_SHAPE_TYPE_IMAGE`.
    pub image: bool,
    /// `behaviorType1` (`ROOM_BEHAVIOR_TYPE1_*`).
    pub behavior_type1: u8,
    /// `environmentType` (`behaviorType2`: `ROOM_ENV_HOT` gives `Camera_UpdateHotRoom`'s
    /// distortion).
    pub env_type: u8,
}

/// `BgCamFuncData` (`bgcheck.h`): a bg camera's `Vec3s` data as position, rotation, fov and
/// the field that's `roomImageOverrideBgCamIndex`, `timer` or `flags` by setting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BgCamFuncData {
    pub pos: [i16; 3],
    pub rot: [i16; 3],
    pub fov: i16,
    pub flags: i16,
    pub unk_10: i16,
}

impl BgCamFuncData {
    fn pos_f(&self) -> Vec3 {
        Vec3::new(self.pos[0] as f32, self.pos[1] as f32, self.pos[2] as f32)
    }
}

/// `BgCheck_GetBgCamSettingImpl(colCtx, bgCamIndex, BGCHECK_SCENE)`. An index past the list is
/// `CAM_SET_NONE` here (the C reads past the array).
pub fn bg_cam_setting(col: &CollisionContext, bg_cam_index: i32) -> i16 {
    usize::try_from(bg_cam_index).ok().and_then(|i| col.header.bg_cams.get(i)).map(|c| c.setting as i16).unwrap_or(CAM_SET_NONE)
}

/// `BgCheck_GetBgCamFuncDataImpl(colCtx, bgCamIndex, BGCHECK_SCENE)` as a `BgCamFuncData`
/// (`None` for a NULL pointer or an index past the list; missing entries read as 0).
pub fn bg_cam_func_data(col: &CollisionContext, bg_cam_index: i32) -> Option<BgCamFuncData> {
    let c = col.header.bg_cams.get(usize::try_from(bg_cam_index).ok()?)?;
    if c.data.is_empty() {
        return None;
    }
    let v = |i: usize| c.data.get(i).copied().unwrap_or([0; 3]);
    let (pos, rot, rest) = (v(0), v(1), v(2));
    Some(BgCamFuncData { pos, rot, fov: rest[0], flags: rest[1], unk_10: rest[2] })
}

/// What `Camera_Update` reads from Player each frame.
#[derive(Debug, Clone, Copy)]
pub struct PlayerView {
    /// `actor.world.pos`.
    pub pos: Vec3,
    /// `actor.shape.rot.y`, `actor.shape.rot.x`.
    pub shape_yaw: i16,
    pub shape_pitch: i16,
    /// `actor.world.rot.y` (`Actor_GetWorld`).
    pub world_yaw: i16,
    pub adult: bool,
    /// `R_RUN_SPEED_LIMIT` (for `func_8002DCE4`).
    pub run_speed_limit: i16,
    /// `actor.gravity`.
    pub gravity: f32,
    /// `stateFlags1 & PLAYER_STATE1_21` (climbing).
    pub climbing: bool,
    /// `stateFlags1` (`Camera_Unique0` reads `PLAYER_STATE1_29`).
    pub state1: u32,
    /// `stateFlags2` (`Camera_UpdateWater` reads `PLAYER_STATE2_11`, diving).
    pub state2: u32,
    /// `currentBoots == PLAYER_BOOTS_IRON`.
    pub iron_boots: bool,
    /// `Actor_GetFocus`: `actor.focus.pos` and `actor.focus.rot` (`Camera_Subj3`'s first person).
    pub focus_pos: Vec3,
    pub focus_rot: [i16; 3],
    /// `rideActor` while riding (`PLAYER_STATE1_23`): the horse, for `Camera_CalcAtForHorse`.
    pub ride: Option<RideView>,
}

/// What the camera reads of the horse Link rides (`Actor_GetWorldPosShapeRot(player->rideActor)`,
/// `EN_HORSE_CHECK_JUMPING`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RideView {
    pub pos: Vec3,
    pub jumping: bool,
}

/// `PLAYER_STATE1_23` (riding).
const PLAYER_STATE1_23: u32 = 1 << 23;

/// `PLAYER_STATE1_29`: Player in a cutscene-like state (walking through an exit or a door).
const PLAYER_STATE1_29: u32 = 1 << 29;
/// `PLAYER_STATE1_CARRYING_ACTOR` (holding something over his head), `PLAYER_STATE1_27` (swimming).
const PLAYER_STATE1_CARRYING_ACTOR: u32 = 1 << 11;
const PLAYER_STATE1_27: u32 = 1 << 27;
/// `PLAYER_STATE2_11` (diving).
const PLAYER_STATE2_11: u32 = 1 << 11;
/// `CAM_STATE_*` (`camera.h`): the water's.
const CAM_STATE_CHECK_WATER: i16 = 1 << 1;
const CAM_STATE_CAMERA_IN_WATER: i16 = 1 << 8;
const CAM_STATE_PLAYER_IN_WATER: i16 = 1 << 9;
const CAM_STATE_PLAYER_DIVING: i16 = (1u16 << 15) as i16;
/// `CAM_SET_NORMAL3`, `CAM_SET_PIVOT_WATER_SURFACE` (`camera.h`: 0x05, 0x24).
pub const CAM_SET_NORMAL3: i16 = 0x05;
pub const CAM_SET_PIVOT_WATER_SURFACE: i16 = 0x24;
/// `CAM_REQUEST_SETTING_IGNORE_PRIORITY`, `_PRESERVE_BG_CAM_INDEX` (`camera.h`).
const CAM_REQUEST_SETTING_IGNORE_PRIORITY: i16 = 1 << 0;
const CAM_REQUEST_SETTING_PRESERVE_BG_CAM_INDEX: i16 = 1 << 2;
/// `JUMP3_FLAG_2`, `JUMP3_FLAG_4` (`camera.h`).
const JUMP3_FLAG_2: i16 = 1 << 2;
const JUMP3_FLAG_4: i16 = 1 << 4;
/// `SCENE_ZORAS_DOMAIN` (`scene_table.h`: 0x58), `SCENE_FISHING_POND` (0x49).
const SCENE_ZORAS_DOMAIN: u16 = 0x58;
const SCENE_FISHING_POND: u16 = 0x49;
/// `SCENE_SACRED_FOREST_MEADOW` (`scene_table.h`: 0x56).
const SCENE_SACRED_FOREST_MEADOW: u16 = 0x56;
/// `DISTORTION_*` (`camera.h`).
pub const DISTORTION_HOT_ROOM: i16 = 1 << 0;
pub const DISTORTION_UNDERWATER_WEAK: i16 = 1 << 1;
pub const DISTORTION_UNDERWATER_MEDIUM: i16 = 1 << 2;
pub const DISTORTION_UNDERWATER_STRONG: i16 = 1 << 3;
pub const DISTORTION_UNDERWATER_FISHING: i16 = 1 << 4;
/// `CAM_STATE_DISTORTION` (`camera.h`: 1 << 6).
const CAM_STATE_DISTORTION: i16 = 1 << 6;
/// `ROOM_ENV_HOT` (`room.h`).
const ROOM_ENV_HOT: u8 = 3;

/// `BgCheck_GetWaterSurfaceAllHack`: Zora's Domain's own box (King Zora's room, finite in depth:
/// `sZorasDomainWaterBox`, bg camera 4, light index 1, its surface 877) for a point inside it, else
/// the water box at x, z (`BgCheck_GetWaterSurface`) in the current room: its surface and its bg
/// camera index (`WaterBox_GetBgCamIndex`).
fn water_surface_all_hack(f: &CamFrame, x: f32, z: f32, y: f32) -> Option<(f32, u32)> {
    water_box_all_hack(f, x, z, y).map(|(y, props)| (y, props & 0xFF))
}

/// `water_surface_all_hack` with the box's light index (`WaterBox_GetLightIndex`: properties bits
/// 8 to 12) instead.
fn water_light_all_hack(f: &CamFrame, x: f32, z: f32, y: f32) -> Option<(f32, u8)> {
    water_box_all_hack(f, x, z, y).map(|(y, props)| (y, (props >> 8 & 0x1F) as u8))
}

/// `BgCheck_GetWaterSurfaceAllHack`: the surface and the box's properties.
fn water_box_all_hack(f: &CamFrame, x: f32, z: f32, y: f32) -> Option<(f32, u32)> {
    // WATERBOX_PROPERTIES(4, 1, 1, false).
    if f.scene_id == SCENE_ZORAS_DOMAIN && -348.0 < x && x < 205.0 && 777.0 < y && y < 977.0 && -1746.0 < z && z < -967.0 {
        return Some((877.0, 4 | 1 << 8 | 1 << 13));
    }
    let room = f.col.water_room;
    f.col.header.water_boxes.iter().find_map(|w| {
        let r = (w.properties >> 13) & 0x3F;
        if (r == room || r == 0x3F) && w.properties & (1 << 19) == 0 {
            let (x0, z0) = (w.x_min as f32, w.z_min as f32);
            if x0 < x && x < x0 + w.x_length as f32 && z0 < z && z < z0 + w.z_length as f32 {
                return Some((w.y_surface as f32, w.properties));
            }
        }
        None
    })
}

impl PlayerView {
    /// `Player_GetHeight`: 32 more riding a horse (`PLAYER_STATE1_23`).
    pub fn height(&self) -> f32 {
        let offset = if self.state1 & PLAYER_STATE1_23 != 0 { 32.0 } else { 0.0 };
        offset + if self.adult { 68.0 } else { 44.0 }
    }
}

#[derive(Debug, Clone)]
pub struct GameCamera {
    pub eye: Vec3,
    pub at: Vec3,
    pub eye_next: Vec3,
    pub fov: f32,
    pub roll: i16,
    pub dist: f32,
    /// `inputDir` (pitch, yaw, roll): what `Camera_GetInputDirYaw` returns (`.1`).
    pub input_dir: [i16; 3],
    /// `camDir`: the eye-to-at direction the last `Camera_Update` ended on.
    pub cam_dir: [i16; 3],
    pub up: Vec3,
    /// `camera->play->sceneId` and `LINK_IS_ADULT`, as `Camera_RequestSettingImpl` reads them:
    /// set at creation and by `Play_Init` (`PlayState::reset_cameras`), refreshed each update.
    pub scene_id: u16,
    pub link_adult: bool,
    player_pos: Vec3,
    player_rot_y: i16,
    xz_speed: f32,
    speed_ratio: f32,
    player_ground_y: f32,
    floor_norm: Vec3,
    player_floor_poly: Option<PolyId>,
    pos_offset: Vec3,
    at_lerp_step_scale: f32,
    yaw_update_rate_inv: f32,
    pitch_update_rate_inv: f32,
    r_update_rate_inv: f32,
    xz_offset_update_rate: f32,
    y_offset_update_rate: f32,
    fov_update_rate: f32,
    anim_state: i16,
    /// `mode`: a `CAM_MODE_*`.
    pub mode: i16,
    /// `setting`, `prevSetting`: `CAM_SET_*`.
    pub setting: i16,
    pub prev_setting: i16,
    /// `bgCamIndex`, `prevBgCamIndex`, `nextBgCamIndex`: the scene's bg camera in use (-1 for
    /// none), the one before, and the one the floor asks for.
    pub bg_cam_index: i16,
    pub prev_bg_cam_index: i16,
    pub next_bg_cam_index: i16,
    /// `paramData.doorParams`.
    pub door_params: DoorParams,
    /// `timer` (-1: none).
    pub timer: i16,
    /// `data2`, `data3` (`Camera_SetCameraData`).
    pub data2: i16,
    pub data3: i16,
    /// `behaviorFlags`: bits 0x20 and 2 mark a mode request this frame.
    pub behavior_flags: i16,
    /// `stateFlags`: 0x20 while `Camera_Parallel1` animates (mode requests are then refused).
    pub state_flags: i16,
    /// `paramFlags` (`Camera_SetViewParam`): 8 once `target` is set.
    pub param_flags: i16,
    /// `target` (`Camera_SetViewParam(camera, 8, actor)`): what KEEPON looks at.
    pub target: Option<ActorHandle>,
    /// `targetPosRot.pos`.
    target_pos: Vec3,
    /// `playerPosDelta`.
    player_pos_delta: Vec3,
    /// `sCameraInterfaceField`: the letterbox (`0xF000`) and interface alpha (`0x0F00`) bits.
    pub interface_flags: i16,
    /// `play->view.unk_124`: non-zero when a mode function asks for another `Camera_Update`
    /// at the end of `Play_Draw` (`camId | 0x50`).
    pub view_unk_124: u16,
    /// `sCameraHudVisibilityMode` (0 from `Camera_Init`): the alpha type last asked for.
    interface_alpha: u16,
    /// The `Interface_ChangeHudVisibilityMode` this frame's `Camera_UpdateInterface` asked for (PlayState
    /// applies it to the save).
    pub interface_alpha_change: Option<u16>,
    /// What `Camera_Subj4` wrote to `camera->player` this update: its `world.pos` and
    /// `shape.rot.y` (PlayState applies them to Player right after the update).
    pub player_write: Option<(Vec3, i16)>,
    /// What `Camera_Special6` wrote to `camera->player->actor.freezeTimer` this update
    /// (PlayState applies it to Player right after the update).
    pub player_freeze: Option<u16>,
    /// The sounds the camera asked for since the play state last took them, in order
    /// (`PlayState::camera_sfx` plays them).
    pub sfx: Vec<CamSfx>,
    /// `status` (`CAM_STAT_*`), `camId`, `uid`.
    pub status: i16,
    pub cam_id: i16,
    pub uid: i16,
    /// `camera->player != NULL`: the main camera follows Player; a sub camera only once a
    /// cutscene's points are relative to him (`Camera_SetCSParams`).
    pub has_player: bool,
    /// `data0`, `data1` (`Camera_SetCSParams`): a cutscene's at and eye points.
    pub cs_at_points: Vec<crate::cutscene::CutsceneCameraPoint>,
    pub cs_eye_points: Vec<crate::cutscene::CutsceneCameraPoint>,
    /// `parentCamId`, `childCamId`: the one-point cutscenes' queue (`z_onepointdemo.c`).
    pub parent_cam_id: i16,
    pub child_cam_id: i16,
    /// `csId`: the one-point cutscene this camera plays (0x7FFF from `Camera_Init`).
    pub cs_id: i16,
    /// `data1` as the attention cutscenes use it: the sound `Camera_Demo5` plays.
    pub data1: u16,
    /// `paramData.uniq9.csInfo` and `paramData.demo9.onePointCamData`.
    pub cs_info: OnePointCsInfo,
    pub one_point_cam_data: OnePointCamData,
    /// What the update did to the rest of play (`CamRequest`), for the play state to apply.
    pub requests: Vec<CamRequest>,
    demo1: Demo1,
    uniq9: Uniq9,
    demo9: Demo9,
    demo6: Demo6,
    jump1_ro: Jump1Ro,
    jump1_rw: Jump1Rw,
    jump2_ro: Jump2Ro,
    jump2_rw: Jump2Rw,
    jump3_ro: Jump3Ro,
    jump3_rw: Jump3Rw,
    /// `waterYPos`: the water's surface Player swims in (or the eye is under).
    pub water_y_pos: f32,
    /// `waterCamSetting`: the setting the water gave, for after a dive.
    pub water_cam_setting: i16,
    /// `bgCamIndexBeforeUnderwater`.
    pub bg_cam_index_before_underwater: i16,
    /// `waterQuakeIndex`: the quake while the eye is under water (`QUAKE_TYPE_5`).
    pub water_quake_index: i16,
    /// `waterDistortionTimer`: the strong distortion's frames left after the eye goes under.
    pub water_distortion_timer: i16,
    /// `distortionFlags` (`DISTORTION_*`): what `Camera_UpdateDistortion` distorts the view for.
    pub distortion_flags: i16,
    uniq1_ro: Uniq1Ro,
    uniq1_rw: Uniq1Rw,
    ro: Norm1Ro,
    rw: Norm1Rw,
    /// `paramData.norm3`: `Camera_Normal3`'s read-only and read-write data.
    norm3_ro: Norm3Ro,
    norm3_rw: Norm3Rw,
    norm2_ro: Norm2Ro,
    norm2_rw: Norm2Rw,
    para1_ro: Para1Ro,
    para1_rw: Para1Rw,
    keep1_ro: Keep1Ro,
    keep1_rw: Keep1Rw,
    batt1_ro: Batt1Ro,
    batt1_rw: Batt1Rw,
    batt4_ro: Batt4Ro,
    batt4_rw: Batt4Rw,
    keep3_ro: Keep3Ro,
    keep3_rw: Keep3Rw,
    keep0: Keep0,
    keep4_ro: Keep4Ro,
    keep4_rw: Keep4Rw,
    demo3: Demo3,
    subj4: Subj4,
    subj3: Subj3,
    fixd: FixedData,
    spec5: Special5,
    /// `Special4ReadWriteData.initialTimer`, `Special7ReadWriteData.index`.
    spec4_initial_timer: i16,
    spec7_index: usize,
    spec6: Special6,
    uniq: UniqueData,
    update_direction: bool,
    oob_timer: u32,
    // Statics of Camera_GetPitchAdjFromFloorHeightDiffs and func_80046E20.
    floor_y_near: f32,
    floor_y_far: f32,
    far_col_chk: ColChk,
    at_eye_col_chk: ColChk,
    eye_at_col_chk: ColChk,
    new_eye_col_chk: ColChk,
    /// Not in the C: the camera was put somewhere new at once this frame (a cut), so the
    /// renderer's 60 Hz blending between game frames shows the new view without easing into
    /// it. `PlayState`'s render capture reads and clears it.
    pub view_cut: bool,
    /// `quakeOffset`: the quakes' eye offset the last update that got to the view merged
    /// (`Camera_GetQuakeOffset`).
    pub quake_offset: Vec3,
    /// Not fields in the C: what the last update's `View_LookAt` added to the eye and the at
    /// (the quakes' `atOffset` and `eyeOffset`, which are equal), and to the fovy
    /// (`CAM_BINANG_TO_DEG(fovOffset)`); zero when no quake applied, the setting is
    /// `CAM_SET_TURN_AROUND`, or the update stopped before the view (`shaken_view`).
    pub view_offset: Vec3,
    pub view_fov_offset: f32,
}

impl GameCamera {
    /// `Camera_Init` + `Camera_InitDataUsingPlayer` (+ `func_80057FC4` picking NORMAL0 for a
    /// room with `behaviorType1` 0, and `Camera_CopyDataToRegs` setting `animState` 0).
    pub fn new(d: &CameraData, p: &PlayerView) -> GameCamera {
        let h = p.height();
        let yaw = p.shape_yaw.wrapping_sub(0x7FFF);
        let at = p.pos + Vec3::Y * h;
        let off = VecSphGeo { r: 180.0, pitch: 0x71C, yaw };
        let eye_next = sph_geo_add(at, off);
        GameCamera {
            eye: eye_next,
            at,
            eye_next,
            fov: 60.0,
            roll: 0,
            dist: 180.0,
            input_dir: [0x71C, p.shape_yaw, 0],
            cam_dir: [0x71C, p.shape_yaw, 0],
            up: Vec3::Y,
            scene_id: 0,
            link_adult: p.adult,
            player_pos: p.pos,
            player_rot_y: p.shape_yaw,
            xz_speed: 0.0,
            speed_ratio: 0.0,
            player_ground_y: 0.0,
            floor_norm: Vec3::Y,
            player_floor_poly: None,
            pos_offset: Vec3::new(0.0, h, 0.0),
            at_lerp_step_scale: 1.0,
            yaw_update_rate_inv: 10.0,
            pitch_update_rate_inv: d.oreg(R_CAM_PITCH_UPDATE_RATE_INV) as f32,
            r_update_rate_inv: 10.0,
            xz_offset_update_rate: d.oreg_s(2),
            y_offset_update_rate: d.oreg_s(3),
            fov_update_rate: d.oreg_s(4),
            anim_state: 0,
            mode: CAM_MODE_NORMAL,
            // func_80057FC4 for a room with behaviorType1 0 (Camera_Init has FREE0).
            setting: CAM_SET_NORMAL0,
            prev_setting: CAM_SET_NORMAL0,
            bg_cam_index: -1,
            prev_bg_cam_index: -1,
            next_bg_cam_index: -1,
            // func_80057FC4: Camera_ChangeDoorCam(camera, NULL, -99, 0, 0, 18, 10).
            door_params: DoorParams { door_actor: None, bg_cam_index: -99, timer1: 0, timer2: 18, timer3: 10 },
            timer: -1,
            data2: 0,
            data3: 0,
            behavior_flags: 0,
            // Camera_Init: 0x4000; Camera_InitDataUsingPlayer: |= 4. (Play_Init's Camera_OverwriteStateFlags
            // is `play_init_settings`.)
            state_flags: 0x4000 | 4,
            param_flags: 0,
            target: None,
            target_pos: Vec3::ZERO,
            player_pos_delta: Vec3::ZERO,
            // Camera_InitDataUsingPlayer, for the main camera.
            interface_flags: 0xB200u16 as i16,
            view_unk_124: 0,
            interface_alpha: 0,
            interface_alpha_change: None,
            player_write: None,
            player_freeze: None,
            sfx: Vec::new(),
            // Play_Init: Camera_ChangeStatus(&mainCamera, CAM_STAT_ACTIVE).
            status: CAM_STAT_ACTIVE,
            cam_id: CAM_ID_MAIN,
            uid: 0,
            has_player: true,
            cs_at_points: Vec::new(),
            cs_eye_points: Vec::new(),
            parent_cam_id: CAM_ID_MAIN,
            child_cam_id: CAM_ID_MAIN,
            cs_id: 0x7FFF,
            data1: 0,
            cs_info: OnePointCsInfo::default(),
            one_point_cam_data: OnePointCamData::default(),
            requests: Vec::new(),
            demo1: Demo1::default(),
            uniq9: Uniq9::default(),
            demo9: Demo9::default(),
            demo6: Demo6::default(),
            jump1_ro: Jump1Ro::default(),
            jump1_rw: Jump1Rw::default(),
            jump2_ro: Jump2Ro::default(),
            jump2_rw: Jump2Rw::default(),
            jump3_ro: Jump3Ro::default(),
            jump3_rw: Jump3Rw::default(),
            water_y_pos: 0.0,
            water_cam_setting: 0,
            bg_cam_index_before_underwater: 0,
            water_quake_index: 0,
            water_distortion_timer: 0,
            distortion_flags: 0,
            uniq1_ro: Uniq1Ro::default(),
            uniq1_rw: Uniq1Rw::default(),
            ro: Norm1Ro::default(),
            rw: Norm1Rw::default(),
            norm3_ro: Norm3Ro::default(),
            norm3_rw: Norm3Rw::default(),
            norm2_ro: Norm2Ro::default(),
            norm2_rw: Norm2Rw::default(),
            para1_ro: Para1Ro::default(),
            para1_rw: Para1Rw::default(),
            keep1_ro: Keep1Ro::default(),
            keep1_rw: Keep1Rw::default(),
            batt1_ro: Batt1Ro::default(),
            batt1_rw: Batt1Rw::default(),
            batt4_ro: Batt4Ro::default(),
            batt4_rw: Batt4Rw::default(),
            keep3_ro: Keep3Ro::default(),
            keep3_rw: Keep3Rw::default(),
            keep0: Keep0::default(),
            keep4_ro: Keep4Ro::default(),
            keep4_rw: Keep4Rw::default(),
            demo3: Demo3::default(),
            subj4: Subj4::default(),
            subj3: Subj3::default(),
            fixd: FixedData::default(),
            spec5: Special5::default(),
            spec4_initial_timer: 0,
            spec7_index: 0,
            spec6: Special6::default(),
            uniq: UniqueData::default(),
            update_direction: false,
            oob_timer: 0,
            floor_y_near: 0.0,
            floor_y_far: 0.0,
            far_col_chk: ColChk::default(),
            at_eye_col_chk: ColChk::default(),
            eye_at_col_chk: ColChk::default(),
            new_eye_col_chk: ColChk::default(),
            view_cut: false,
            quake_offset: Vec3::ZERO,
            view_offset: Vec3::ZERO,
            view_fov_offset: 0.0,
        }
    }

    /// The view this camera's last update set (`View_LookAt`'s eye and at, and the fovy):
    /// its eye, at and fov with the quakes' offsets.
    pub fn shaken_view(&self) -> CamView {
        let (eye, at) = (self.eye + self.view_offset, self.at + self.view_offset);
        CamView { eye, at, fov: self.fov + self.view_fov_offset, up: view_up(eye, at, self.up) }
    }

    /// `Camera_Init` for a sub camera (`Play_CreateSubCamera`): no player, eye and at at the
    /// origin, `CAM_SET_FREE0`, `CAM_STAT_CUT` until made active.
    pub fn init_sub(d: &CameraData, g: &mut CameraGlobals, cam_id: i16) -> GameCamera {
        let origin = PlayerView { pos: Vec3::ZERO, shape_yaw: 0, shape_pitch: 0, world_yaw: 0, adult: false, run_speed_limit: 0, gravity: 0.0, climbing: false, state1: 0, state2: 0, iron_boots: false, focus_pos: Vec3::ZERO, focus_rot: [0; 3], ride: None };
        let mut c = GameCamera::new(d, &origin);
        let uid = g.camera_init();
        c.eye = Vec3::ZERO;
        c.at = Vec3::ZERO;
        c.eye_next = Vec3::ZERO;
        c.dist = 0.0;
        c.input_dir = [0, 0x3FFF, 0];
        c.cam_dir = c.input_dir;
        c.player_pos = Vec3::ZERO;
        c.player_rot_y = 0;
        c.pos_offset = Vec3::ZERO;
        c.mode = 0;
        c.setting = CAM_SET_FREE0;
        c.prev_setting = CAM_SET_FREE0;
        c.door_params = DoorParams::default();
        c.state_flags = 0x4000;
        c.status = CAM_STAT_CUT;
        c.cam_id = cam_id;
        c.uid = uid;
        c.has_player = false;
        c
    }

    /// `Camera_ChangeStatus` (the `R_CAM_DATA` copy only feeds the debug register editor).
    pub fn change_status(&mut self, status: i16) -> i16 {
        self.status = status;
        self.status
    }

    /// `playerPosRot`: the position and shape yaw of Player as this camera last saw him.
    pub fn main_player_pos_rot(&self) -> (Vec3, i16) {
        (self.player_pos, self.player_rot_y)
    }

    /// `animState`.
    pub fn anim_state(&self) -> i16 {
        self.anim_state
    }

    /// `Camera_ResetAnim`.
    pub fn reset_anim(&mut self) {
        self.anim_state = 0;
    }

    /// `Camera_SetCSParams`: the cutscene's at and eye points (`data0`, `data1`), and whether
    /// they're relative to Player (`data2`), who then becomes the camera's player.
    pub fn set_cs_params(&mut self, at: Vec<crate::cutscene::CutsceneCameraPoint>, eye: Vec<crate::cutscene::CutsceneCameraPoint>, player: &PlayerView, relative_to_player: i16) {
        self.cs_at_points = at;
        self.cs_eye_points = eye;
        self.data2 = relative_to_player;
        if self.data2 != 0 {
            self.has_player = true;
            self.player_pos = player.pos;
            self.player_rot_y = player.shape_yaw;
            self.next_bg_cam_index = -1;
            self.xz_speed = 0.0;
            self.speed_ratio = 0.0;
        }
    }

    /// `Play_SetCameraAtEye`: `Camera_SetViewParam` 1 (at) and 2 (eye and eyeNext), the distance,
    /// the offset from Player (`camera->player`'s position, if any), and `atLERPStepScale` 0.01.
    pub fn set_at_eye(&mut self, at: Vec3, eye: Vec3, player_pos: Vec3) {
        self.param_flags &= !(0x10 | 0x8 | 0x1);
        self.at = at;
        self.param_flags |= 1;
        self.eye = eye;
        self.eye_next = eye;
        self.param_flags |= 2;
        self.dist = at.distance(eye);
        self.pos_offset = if self.has_player { at - player_pos } else { Vec3::ZERO };
        self.at_lerp_step_scale = 0.01;
        self.view_cut = true;
    }

    /// `Play_SetCameraAtEyeUp`: `Play_SetCameraAtEye`'s, and `Camera_SetViewParam(CAM_VIEW_UP)`:
    /// the up the next update's view takes instead of its own (King Dodongo's intro tilts it).
    pub fn set_at_eye_up(&mut self, at: Vec3, eye: Vec3, up: Vec3, player_pos: Vec3) {
        self.set_at_eye(at, eye, player_pos);
        self.up = up;
        self.param_flags |= CAM_VIEW_UP;
    }

    /// `Camera_SetViewParam(camera, 0x20, &fov)`.
    pub fn set_fov(&mut self, fov: f32) {
        self.fov = fov;
        self.param_flags |= 0x20;
    }

    /// `Camera_SetViewParam(camera, 0x40, &roll)`: the roll in degrees.
    pub fn set_roll_deg(&mut self, roll: f32) {
        self.roll = cam_deg_to_binang(roll);
        self.param_flags |= 0x40;
    }

    /// `Camera_Copy(this, src)`: `src`'s at, eye, fov and roll, with the distance and offset
    /// from this camera's player.
    pub fn copy_from(&mut self, d: &CameraData, src: &GameCamera, player_pos: Vec3) {
        self.pos_offset = Vec3::ZERO;
        self.at_lerp_step_scale = 0.1;
        self.at = src.at;
        self.eye = src.eye;
        self.eye_next = src.eye;
        self.view_cut = true;
        self.dist = self.at.distance(self.eye);
        self.fov = src.fov;
        self.roll = src.roll;
        self.func_80043b60(d);
        if self.has_player {
            // Actor_GetWorld(&playerPosRot, &player->actor).
            self.player_pos = player_pos;
            self.pos_offset = self.at - self.player_pos;
            self.dist = self.player_pos.distance(self.eye);
            self.xz_offset_update_rate = 1.0;
            self.y_offset_update_rate = 1.0;
        }
    }

    /// `Camera_Copy(this, src)` from `src`'s at, eye, fov and roll as they were (a camera function
    /// copying itself to another camera mid-update: `CamRequest::CopyTo`).
    pub fn copy_from_values(&mut self, d: &CameraData, at: Vec3, eye: Vec3, fov: f32, roll: i16, player_pos: Vec3) {
        self.pos_offset = Vec3::ZERO;
        self.at_lerp_step_scale = 0.1;
        self.at = at;
        self.eye = eye;
        self.eye_next = eye;
        self.view_cut = true;
        self.dist = self.at.distance(self.eye);
        self.fov = fov;
        self.roll = roll;
        self.func_80043b60(d);
        if self.has_player {
            self.player_pos = player_pos;
            self.pos_offset = self.at - self.player_pos;
            self.dist = self.player_pos.distance(self.eye);
            self.xz_offset_update_rate = 1.0;
            self.y_offset_update_rate = 1.0;
        }
    }

    /// `Camera_InitDataUsingPlayer` for a camera given Player (`Play_InitCameraDataUsingPlayer`): behind him at 180,
    /// following him from now on. Returns what it sets `sCameraInterfaceField` to (0xB200 for the
    /// main camera, 0 for a sub camera). (`camera->bgId`, the water's settings and
    /// `Camera_QRegInit` aren't modelled.)
    pub fn init_player_settings(&mut self, d: &CameraData, p: &PlayerView, is_main: bool, room: CamRoom) -> i16 {
        let h = p.height();
        self.has_player = true;
        self.player_pos = p.pos;
        self.player_rot_y = p.shape_yaw;
        self.dist = 180.0;
        self.input_dir = [0x71C, p.shape_yaw, 0];
        let off = VecSphGeo { r: 180.0, pitch: 0x71C, yaw: p.shape_yaw.wrapping_sub(0x7FFF) };
        self.cam_dir = self.input_dir;
        self.xz_speed = 0.0;
        self.player_pos_delta.y = 0.0;
        self.at = p.pos + Vec3::Y * h;
        self.pos_offset = Vec3::new(0.0, h, 0.0);
        self.eye_next = sph_geo_add(self.at, off);
        self.eye = self.eye_next;
        self.view_cut = true;
        self.roll = 0;
        self.up = Vec3::Y;
        self.state_flags |= 4;
        if is_main {
            self.func_80057fc4(room);
        } else {
            // func_80057FC4 for a camera that isn't the main one.
            self.setting = CAM_SET_FREE0;
            self.prev_setting = CAM_SET_FREE0;
            self.state_flags &= !0x4;
        }
        self.behavior_flags = 0;
        self.param_flags = 0;
        self.next_bg_cam_index = -1;
        self.at_lerp_step_scale = 1.0;
        self.copy_data_to_regs();
        let _ = d;
        if is_main { 0xB200u16 as i16 } else { 0 }
    }

    /// `OnePointCutscene_SetCsCamPoints`: `Camera_Demo9`'s splines, what they're relative to and
    /// how long they run.
    pub fn set_cs_cam_points(&mut self, action_parameters: i16, init_timer: i16, at_points: Option<usize>, eye_points: Option<usize>) {
        self.one_point_cam_data = OnePointCamData { at_points, eye_points, action_parameters, init_timer };
    }

    /// `Camera_Demo1` (`CAM_SET_CS_0`): the eye and at along a cutscene's splines
    /// (`func_800BB2B4`), relative to Player when `data2` says so (`Camera_RotateAroundPoint`
    /// by his world yaw).
    ///
    /// The eye's and at's splines share one keyframe and frame counter (`rwData`), each call
    /// stepping it: the scripts give the eye's points `nextPointFrame` 0, so only the at's
    /// points pace it.
    fn demo1(&mut self, d: &CameraData, p: &PlayerView) {
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.demo1.interface_flags = d.value(self.cur(), 0);
        }
        self.interface_flags = self.demo1.interface_flags;
        if self.anim_state == 0 {
            self.demo1.keyframe = 0;
            self.demo1.cur_frame = 0.0;
            self.anim_state += 1;
            // The splines start again: the view cuts to their first points.
            self.view_cut = true;
        }
        if self.anim_state == 1 {
            let (mut keyframe, mut cur_frame, mut fov) = (self.demo1.keyframe, self.demo1.cur_frame, self.fov);
            let eye_points = std::mem::take(&mut self.cs_eye_points);
            let at_points = std::mem::take(&mut self.cs_at_points);
            // @bug (game): with `||`, when the eye's spline ends the at's isn't evaluated, and
            // `csAtUpdate` is whatever the stack held. The port keeps the last one; no script of
            // the ported scenes ends that way (the eye's points never advance the spline).
            let (eye_done, eye_upd) = func_800bb2b4(&eye_points, &mut keyframe, &mut cur_frame, &mut fov);
            let (done, at_upd) = if eye_done { (true, None) } else { func_800bb2b4(&at_points, &mut keyframe, &mut cur_frame, &mut fov) };
            self.cs_eye_points = eye_points;
            self.cs_at_points = at_points;
            self.demo1.keyframe = keyframe;
            self.demo1.cur_frame = cur_frame;
            self.fov = fov;
            if done {
                self.anim_state += 1;
            }
            // Each call that doesn't return early writes its position and the roll; what isn't
            // written keeps the last value (the stack slot's).
            if let Some((v, r)) = eye_upd {
                self.demo1.eye_update = v;
                self.demo1.roll = r;
            }
            if let Some((v, r)) = at_upd {
                self.demo1.at_update = v;
                self.demo1.roll = r;
            }
            let (eye_update, at_update, new_roll) = (self.demo1.eye_update, self.demo1.at_update, self.demo1.roll);
            if self.data2 != 0 {
                if self.has_player {
                    // Actor_GetWorld: the position and the world rotation.
                    let rotate = |pos: Vec3| {
                        let mut s = vec3_to_sph_geo(pos);
                        s.yaw = s.yaw.wrapping_add(p.world_yaw);
                        sph_geo_add(p.pos, s)
                    };
                    self.eye_next = rotate(eye_update);
                    self.at = rotate(at_update);
                } else {
                    log::warn!("camera: spline demo: owner dead");
                }
            } else {
                self.eye_next = eye_update;
                self.at = at_update;
            }
            self.eye = self.eye_next;
            self.roll = (new_roll * 256.0) as i16;
            self.dist = self.at.distance(self.eye);
        }
    }

    /// `Camera_Unique9` (`CAM_SET_CS_C`): a one-point cutscene's keyframes
    /// (`ONEPOINT_CS_INFO(camera)`), each with its targets for the at and the eye (fixed, from
    /// the view, from the camera, around the target or an actor's focus), its fov and roll, and
    /// how the camera moves to them over the keyframe's timer (`actionFlags & 0x1F`). Past the
    /// last keyframe a sub camera's timer goes to 0, and `Camera_Finish` ends it.
    fn unique9(&mut self, d: &CameraData, f: &CamFrame, op: &mut crate::onepoint::OnePointStatics, letterbox: &mut Letterbox) {
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.uniq9.interface_flags = d.value(self.cur(), 0);
        }
        self.interface_flags = self.uniq9.interface_flags;
        // Actor_GetWorld(&playerPosRot, &camera->player->actor).
        let Some(pl) = f.player_actor_info else { return };
        let player_pos_rot = (pl.world_pos, pl.world_rot);
        let swimming = f.player.state1 & PLAYER_STATE1_27 != 0 && !f.player.iron_boots;
        if self.anim_state == 0 {
            self.anim_state += 1;
            self.uniq9.cur_key_frame_idx = -1;
            self.uniq9.key_frame_timer = 1;
            self.uniq9.unk_38 = 0;
            self.uniq9.player_pos = player_pos_rot.0;
            self.at_lerp_step_scale = 0.0;
            self.func_80043b60(d);
        }
        if self.uniq9.unk_38 == 0 && self.uniq9.key_frame_timer > 0 {
            self.uniq9.key_frame_timer -= 1;
        }
        if self.uniq9.key_frame_timer == 0 {
            self.uniq9.is_new_key_frame = true;
            self.uniq9.cur_key_frame_idx += 1;
            if (self.uniq9.cur_key_frame_idx as i32) < self.cs_info.key_frame_cnt {
                let Some(kfs) = self.cs_info.key_frames else { return };
                let r = KeyFramesRef { table: kfs.table, start: kfs.start + self.uniq9.cur_key_frame_idx as usize };
                self.uniq9.cur_key_frame = Some(r);
                let kf = op.key_frame(r);
                self.uniq9.key_frame_timer = kf.timer_init;
                if kf.init_field != 0xFF {
                    if kf.init_field & 0xF0 == 0x80 {
                        op.d_8011d3ac = (kf.init_field & 0xF) as i32;
                    } else if kf.init_field & 0xF0 == 0xC0 {
                        self.update_interface_flags(0xF000 | ((kf.init_field as u16 & 0xF) << 8), letterbox);
                    } else if swimming {
                        log::debug!("camera: demo: player demo set WAIT");
                        self.requests.push(CamRequest::PlayerCsMode { actor: self.target, mode: 8, door: false });
                    } else {
                        log::debug!("camera: demo: player demo set {}", kf.init_field);
                        self.requests.push(CamRequest::PlayerCsMode { actor: self.target, mode: kf.init_field, door: false });
                    }
                }
            } else {
                // Through all the keyframes.
                if self.cam_id != CAM_ID_MAIN {
                    self.timer = 0;
                }
                return;
            }
        } else {
            self.uniq9.is_new_key_frame = false;
        }
        let Some(cur) = self.uniq9.cur_key_frame else { return };
        let kf = op.key_frame(cur);
        let new_kf = self.uniq9.is_new_key_frame;
        let target = f.target.filter(|t| t.alive);
        // A keyframe's init as a VecSphGeo: pitch and yaw in degrees and the radius (0x80), or a
        // vector.
        let init_sph = |flag: bool, v: Vec3| if flag { VecSphGeo { pitch: cam_deg_to_binang(v.x), yaw: cam_deg_to_binang(v.y), r: v.z } } else { vec3_to_sph_geo(v) };

        let at_init_flags = kf.init_flags & 0xFF;
        if at_init_flags == 1 {
            self.uniq9.at_target = kf.at_target_init;
        } else if at_init_flags == 2 {
            if new_kf {
                self.uniq9.at_target = f.view.at + kf.at_target_init;
            }
        } else if at_init_flags == 3 {
            if new_kf {
                self.uniq9.at_target = self.at + kf.at_target_init;
            }
        } else if at_init_flags == 4 || at_init_flags == 0x84 {
            if let Some(t) = target {
                let player_head = Vec3::new(player_pos_rot.0.x, pl.focus_pos.y, player_pos_rot.0.z);
                let player_target_offset = diff_to_sph_geo(t.focus_pos, player_head);
                let mut sph = init_sph(at_init_flags & 0x80 != 0, kf.at_target_init);
                sph.yaw = sph.yaw.wrapping_add(player_target_offset.yaw);
                sph.pitch = sph.pitch.wrapping_add(player_target_offset.pitch);
                self.uniq9.at_target = sph_geo_add(t.focus_pos, sph);
            } else {
                if self.target.is_none() {
                    log::warn!("camera: warning: demo C: actor is not valid");
                }
                self.target = None;
                self.uniq9.at_target = self.at;
            }
        } else if at_init_flags & 0x6060 != 0 {
            if at_init_flags & 4 == 0 || new_kf {
                let focus = if at_init_flags & 0x2020 != 0 {
                    Some(pl)
                } else if target.is_some() {
                    target
                } else {
                    self.target = None;
                    None
                };
                if let Some(a) = focus {
                    let (pos, rot) = match at_init_flags & 0xF {
                        1 => (a.focus_pos, a.focus_rot),
                        2 => (a.world_pos, a.world_rot),
                        _ => (a.world_pos, a.shape_rot),
                    };
                    let mut sph = init_sph(at_init_flags & 0x80 != 0, kf.at_target_init);
                    sph.yaw = sph.yaw.wrapping_add(rot[1]);
                    sph.pitch = sph.pitch.wrapping_sub(rot[0]);
                    self.uniq9.at_target = sph_geo_add(pos, sph);
                } else {
                    if self.target.is_none() {
                        log::warn!("camera: warning: demo C: actor is not valid");
                    }
                    self.uniq9.at_target = self.at;
                }
            }
        } else {
            self.uniq9.at_target = self.at;
        }

        let eye_init_flags = kf.init_flags & 0xFF00u16 as i16;
        let s = |v: u16| v as i16;
        if eye_init_flags == 0x100 {
            self.uniq9.eye_target = kf.eye_target_init;
        } else if eye_init_flags == 0x200 {
            if new_kf {
                self.uniq9.eye_target = f.view.eye + kf.eye_target_init;
            }
        } else if eye_init_flags == 0x300 {
            if new_kf {
                self.uniq9.eye_target = self.eye_next + kf.eye_target_init;
            }
        } else if eye_init_flags == 0x400 || eye_init_flags == s(0x8400) || eye_init_flags == 0x500 || eye_init_flags == s(0x8500) {
            if let Some(t) = target {
                let player_head = Vec3::new(player_pos_rot.0.x, pl.focus_pos.y, player_pos_rot.0.z);
                let player_target_offset = diff_to_sph_geo(t.focus_pos, player_head);
                let eye_look_at_pos = if eye_init_flags == 0x400 || eye_init_flags == s(0x8400) { t.focus_pos } else { self.uniq9.at_target };
                let mut sph = init_sph(eye_init_flags & s(0x8080) != 0, kf.eye_target_init);
                sph.yaw = sph.yaw.wrapping_add(player_target_offset.yaw);
                sph.pitch = sph.pitch.wrapping_add(player_target_offset.pitch);
                self.uniq9.eye_target = sph_geo_add(eye_look_at_pos, sph);
            } else {
                if self.target.is_none() {
                    log::warn!("camera: warning: demo C: actor is not valid");
                }
                self.target = None;
                self.uniq9.eye_target = self.eye_next;
            }
        } else if eye_init_flags & 0x6060 != 0 {
            if eye_init_flags & 0x400 == 0 || new_kf {
                let focus = if eye_init_flags & 0x2020 != 0 {
                    Some(pl)
                } else if target.is_some() {
                    target
                } else {
                    self.target = None;
                    None
                };
                if let Some(a) = focus {
                    let (pos, rot) = match eye_init_flags & 0xF00 {
                        0x100 => (a.focus_pos, a.focus_rot),
                        0x200 => (a.world_pos, a.world_rot),
                        _ => (a.world_pos, a.shape_rot),
                    };
                    let mut sph = init_sph(eye_init_flags & s(0x8080) != 0, kf.eye_target_init);
                    sph.yaw = sph.yaw.wrapping_add(rot[1]);
                    sph.pitch = sph.pitch.wrapping_sub(rot[0]);
                    self.uniq9.eye_target = sph_geo_add(pos, sph);
                } else {
                    if self.target.is_none() {
                        log::warn!("camera: warning: demo C: actor is not valid");
                    }
                    self.target = None;
                    self.uniq9.eye_target = self.eye_next;
                }
            }
        } else {
            self.uniq9.eye_target = self.eye_next;
        }

        if kf.init_flags == 2 {
            self.uniq9.fov_target = f.view.fov;
            self.uniq9.roll_target = 0;
        } else if kf.init_flags == 0 {
            self.uniq9.fov_target = self.fov;
            self.uniq9.roll_target = self.roll;
        } else {
            self.uniq9.fov_target = kf.fov_target_init;
            self.uniq9.roll_target = cam_deg_to_binang(kf.roll_target_init as f32);
        }

        let step = kf.lerp_step_scale;
        let lerpimp = |v0: f32, v1: f32, t: f32| v0 + (v1 - v0) * t;
        let u = self.uniq9;
        // case 1 and 2 set the eye, then fall into 9 and 10 (the at, fov and roll by the
        // keyframe's timer); 4 and 3 into 11 and 12 (by the step scale).
        let mut lerp_at_by_timer = false;
        let mut lerp_at_by_step = false;
        match kf.action_flags & 0x1F {
            15 => {
                // A static copy to the at, eye, fov and roll.
                self.at = u.at_target;
                self.eye_next = u.eye_target;
                self.fov = u.fov_target;
                self.roll = u.roll_target;
                self.state_flags |= 0x400;
            }
            21 => {
                if self.uniq9.unk_38 == 0 {
                    self.uniq9.unk_38 = 1;
                } else if self.state_flags & 8 != 0 {
                    self.uniq9.unk_38 = 0;
                    self.state_flags &= !8;
                }
                self.at = u.at_target;
                self.eye_next = u.eye_target;
                self.fov = u.fov_target;
                self.roll = u.roll_target;
            }
            16 => {
                if self.uniq9.unk_38 == 0 {
                    self.uniq9.unk_38 = 1;
                } else if self.state_flags & 8 != 0 {
                    self.uniq9.unk_38 = 0;
                }
                self.at = u.at_target;
                self.eye_next = u.eye_target;
                self.fov = u.fov_target;
                self.roll = u.roll_target;
            }
            a @ (1 | 2) => {
                let inv = 1.0 / u.key_frame_timer as f32;
                let eye_target = if a == 1 {
                    // The eye along the spherical coordinates.
                    let cur = diff_to_sph_geo(self.at, self.eye_next);
                    let tgt = diff_to_sph_geo(u.at_target, u.eye_target);
                    self.uniq9.at_eye_offset_target = tgt;
                    let sph = VecSphGeo {
                        r: lerpimp(cur.r, tgt.r, inv),
                        pitch: (cur.pitch as f32 + tgt.pitch.wrapping_sub(cur.pitch) as f32 * inv) as i32 as i16,
                        yaw: (cur.yaw as f32 + tgt.yaw.wrapping_sub(cur.yaw) as f32 * inv) as i32 as i16,
                    };
                    sph_geo_add(self.at, sph)
                } else {
                    Vec3::new(lerpimp(self.eye_next.x, u.eye_target.x, inv), lerpimp(self.eye_next.y, u.eye_target.y, inv), lerpimp(self.eye_next.z, u.eye_target.z, inv))
                };
                self.eye_next.x = lerp_floor_f(eye_target.x, self.eye_next.x, step, 1.0);
                self.eye_next.y = lerp_floor_f(eye_target.y, self.eye_next.y, step, 1.0);
                self.eye_next.z = lerp_floor_f(eye_target.z, self.eye_next.z, step, 1.0);
                lerp_at_by_timer = true;
            }
            9 | 10 => lerp_at_by_timer = true,
            4 => {
                // The eye by the step scale, along the spherical coordinates.
                let cur = diff_to_sph_geo(self.at, self.eye_next);
                let tgt = diff_to_sph_geo(u.at_target, u.eye_target);
                self.uniq9.at_eye_offset_target = tgt;
                let sph = VecSphGeo { r: lerp_ceil_f(tgt.r, cur.r, step, 0.1), pitch: lerp_ceil_s(tgt.pitch, cur.pitch, step, 1), yaw: lerp_ceil_s(tgt.yaw, cur.yaw, step, 1) };
                self.eye_next = sph_geo_add(self.at, sph);
                lerp_at_by_step = true;
            }
            3 => {
                self.eye_next.x = lerp_ceil_f(u.eye_target.x, self.eye_next.x, step, 1.0);
                self.eye_next.y = lerp_ceil_f(u.eye_target.y, self.eye_next.y, step, 1.0);
                self.eye_next.z = lerp_ceil_f(u.eye_target.z, self.eye_next.z, step, 1.0);
                lerp_at_by_step = true;
            }
            11 | 12 => lerp_at_by_step = true,
            13 => {
                // The at, turning round the eye's yaw (eyeTargetInit.y degrees a frame).
                self.at.x = lerp_ceil_f(u.at_target.x, self.at.x, step, 1.0);
                self.at.y += self.player_pos_delta.y * step;
                self.at.z = lerp_ceil_f(u.at_target.z, self.at.z, step, 1.0);
                let mut sph = diff_to_sph_geo(self.at, self.eye_next);
                sph.yaw = sph.yaw.wrapping_add(cam_deg_to_binang(kf.eye_target_init.y));
                // 0x3A98: about 82.4 degrees.
                if sph.pitch >= 0x3A99 {
                    sph.pitch = 0x3A98;
                }
                if sph.pitch < -0x3A98 {
                    sph.pitch = -0x3A98;
                }
                let sp_b4 = sph.r;
                if !(sp_b4 < kf.eye_target_init.z) {
                    sph.r = lerp_ceil_f(kf.eye_target_init.z, sp_b4, step, 1.0);
                }
                self.eye_next = sph_geo_add(self.at, sph);
                // F32_LERPIMPINV(fov, fovTargetInit, keyFrameTimer).
                self.fov = lerp_ceil_f(self.fov + (kf.fov_target_init - self.fov) / u.key_frame_timer as f32, self.fov, step, 1.0);
                self.roll = lerp_ceil_s(u.roll_target, self.roll, step, 1);
            }
            24 => {
                // The keyframe index from the roll's target.
                self.uniq9.cur_key_frame_idx = u.roll_target;
            }
            a => {
                let cam_idx = if self.parent_cam_id <= CAM_ID_NONE { CAM_ID_MAIN } else { self.parent_cam_id };
                if a == 19 {
                    // The parent camera (or the main one) back to its NORMAL mode, then 18.
                    self.requests.push(CamRequest::ChangeModeFlags { cam: cam_idx, mode: CAM_MODE_NORMAL, flags: 1 });
                }
                if a == 19 || a == 18 {
                    // This camera copied to the parent (or the main one).
                    self.eye = self.eye_next;
                    self.requests.push(CamRequest::CopyTo { dest: cam_idx, at: self.at, eye: self.eye, fov: self.fov, roll: self.roll });
                }
                if self.cam_id != CAM_ID_MAIN {
                    self.timer = 0;
                }
            }
        }
        if lerp_at_by_timer {
            let inv = 1.0 / u.key_frame_timer as f32;
            let at_target = Vec3::new(lerpimp(self.at.x, u.at_target.x, inv), lerpimp(self.at.y, u.at_target.y, inv), lerpimp(self.at.z, u.at_target.z, inv));
            self.at.x = lerp_floor_f(at_target.x, self.at.x, step, 1.0);
            self.at.y = lerp_floor_f(at_target.y, self.at.y, step, 1.0);
            self.at.z = lerp_floor_f(at_target.z, self.at.z, step, 1.0);
            self.fov = lerp_floor_f(lerpimp(self.fov, u.fov_target, inv), self.fov, step, 0.01);
            // BINANG_LERPIMPINV(roll, rollTarget, keyFrameTimer) (the C divides by the timer,
            // which is at least 1 here).
            let roll_target = if u.key_frame_timer != 0 { binang_lerpimpinv(self.roll, u.roll_target, u.key_frame_timer) } else { self.roll };
            self.roll = lerp_floor_s(roll_target, self.roll, step, 0xA);
        }
        if lerp_at_by_step {
            self.at.x = lerp_ceil_f(u.at_target.x, self.at.x, step, 1.0);
            self.at.y = lerp_ceil_f(u.at_target.y, self.at.y, step, 1.0);
            self.at.z = lerp_ceil_f(u.at_target.z, self.at.z, step, 1.0);
            self.fov = lerp_ceil_f(u.fov_target, self.fov, step, 1.0);
            self.roll = lerp_ceil_s(u.roll_target, self.roll, step, 1);
        }

        self.eye = self.eye_next;
        if kf.action_flags & 0x80 != 0 {
            let at = self.at;
            Self::bg_check(f.col, at, &mut self.eye);
        }
        if kf.action_flags & 0x40 != 0 {
            // Player held where he was.
            let pp = self.uniq9.player_pos;
            self.requests.push(CamRequest::PlayerPos { x: pp.x, z: pp.z, y: swimming.then_some(pp.y) });
        } else {
            self.uniq9.player_pos = player_pos_rot.0;
        }
        if self.uniq9.unk_38 == 0 && self.timer > 0 {
            self.timer -= 1;
        }
        if self.has_player {
            self.pos_offset = self.at - self.player_pos;
        }
        self.dist = self.at.distance(self.eye);
    }

    /// `Camera_Demo9` (`CAM_SET_CS_3`): a one-point cutscene's splines
    /// (`onePointCamData`), relative to the main camera's Player (1), this camera's player (4)
    /// or its target (8), for `initTimer` frames; then the timer goes to 0 and the finishing
    /// action runs (0x1000 copies the camera to the main one, 0x2000 starts 1020).
    fn demo9(&mut self, d: &CameraData, f: &CamFrame, op: &crate::onepoint::OnePointStatics) {
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.demo9.interface_flags = d.value(self.cur(), 0);
        }
        self.interface_flags = self.demo9.interface_flags;
        let mut state = self.anim_state;
        if state == 0 {
            self.demo9.keyframe = 0;
            self.demo9.finish_action = 0;
            self.demo9.cur_frame = 0.0;
            self.anim_state += 1;
            self.demo9.do_lerp_at = false;
            let finish_action = self.one_point_cam_data.action_parameters as i32 & 0xF000;
            if finish_action != 0 {
                self.demo9.finish_action = finish_action;
                // The finishing action's bits cleared.
                self.one_point_cam_data.action_parameters &= 0xFFF;
            }
            self.demo9.anim_timer = self.one_point_cam_data.init_timer;
            state = 1;
        }
        if state == 1 {
            if self.demo9.anim_timer > 0 {
                let eye_points = op.points_of(self.one_point_cam_data.eye_points);
                let at_points = op.points_of(self.one_point_cam_data.at_points);
                let (mut keyframe, mut cur_frame, mut fov) = (self.demo9.keyframe, self.demo9.cur_frame, self.fov);
                let (eye_done, eye_upd) = func_800bb2b4(eye_points, &mut keyframe, &mut cur_frame, &mut fov);
                let (done, at_upd) = if eye_done { (true, None) } else { func_800bb2b4(at_points, &mut keyframe, &mut cur_frame, &mut fov) };
                self.demo9.keyframe = keyframe;
                self.demo9.cur_frame = cur_frame;
                self.fov = fov;
                if done {
                    self.anim_state = 2;
                }
                // What a call that doesn't return early writes; the rest keeps its last value.
                if let Some((v, r)) = eye_upd {
                    self.demo9.eye_update = v;
                    self.demo9.roll = r;
                }
                if let Some((v, r)) = at_upd {
                    self.demo9.at_update = v;
                    self.demo9.roll = r;
                }
                let (eye_update, at_update) = (self.demo9.eye_update, self.demo9.at_update);
                // Camera_RotateAroundPoint: the point turned by the yaw and moved to the position.
                let rotate = |pos: Vec3, yaw: i16, v: Vec3| {
                    let mut s = vec3_to_sph_geo(v);
                    s.yaw = s.yaw.wrapping_add(yaw);
                    sph_geo_add(pos, s)
                };
                let (new_eye, new_at) = match self.one_point_cam_data.action_parameters {
                    1 => {
                        // Around the main camera's Player.
                        let (pos, yaw) = f.main_player_pos_rot;
                        (rotate(pos, yaw, eye_update), rotate(pos, yaw, at_update))
                    }
                    4 => match f.player_actor_info.filter(|_| self.has_player) {
                        // Around this camera's player (Actor_GetWorld).
                        Some(p) => (rotate(p.world_pos, p.world_rot[1], eye_update), rotate(p.world_pos, p.world_rot[1], at_update)),
                        None => (self.eye, self.at),
                    },
                    8 => match f.target.filter(|t| t.alive) {
                        // Around this camera's target.
                        Some(t) => (rotate(t.world_pos, t.world_rot[1], eye_update), rotate(t.world_pos, t.world_rot[1], at_update)),
                        None => {
                            self.target = None;
                            (self.eye, self.at)
                        }
                    },
                    _ => (eye_update, at_update),
                };
                self.eye_next = new_eye;
                self.eye = self.eye_next;
                if self.demo9.do_lerp_at {
                    lerp_ceil_vec3(new_at, &mut self.at, 0.5, 0.5, 0.1);
                } else {
                    self.at = new_at;
                    self.demo9.do_lerp_at = true;
                }
                self.roll = (self.demo9.roll * 256.0) as i32 as i16;
                self.demo9.anim_timer -= 1;
                return;
            }
            state = 3;
        }
        match state {
            3 => {
                // The cutscene is over: what comes next.
                self.timer = 0;
                match self.demo9.finish_action {
                    0x1000 => {
                        // This camera copied to the main one.
                        self.requests.push(CamRequest::CopyTo { dest: CAM_ID_MAIN, at: self.at, eye: self.eye, fov: self.fov, roll: self.roll });
                    }
                    0x2000 => {
                        // 1020, the dramatic return to Link.
                        let init_timer = self.one_point_cam_data.init_timer;
                        let timer = if init_timer < 50 { 5 } else { init_timer / 5 };
                        self.requests.push(CamRequest::OnePointInit { cs_id: 1020, timer, parent: self.parent_cam_id });
                    }
                    _ => {}
                }
            }
            2 => {
                // Waiting for the timer once the splines are over.
                self.demo9.anim_timer -= 1;
                if self.demo9.anim_timer < 0 {
                    self.anim_state += 1;
                }
            }
            _ => {}
        }
    }

    /// `Camera_Demo5` (`CAM_SET_CS_ATTENTION`): an attention cutscene picks its keyframes by
    /// where the target is (Player himself, close to Player, near the eye, on screen, a door, or
    /// anything else), lengthens the timer by the return's keyframes when it's the main camera's
    /// child, plays its sound (`data1`) unless one played within 50 frames, holds Player (a
    /// cutscene mode about the target), then becomes `CAM_SET_CS_C` and runs `Camera_Unique9`.
    fn demo5(&mut self, d: &CameraData, f: &CamFrame, op: &mut crate::onepoint::OnePointStatics, rand: &mut crate::play::Rand, letterbox: &mut Letterbox) {
        use crate::actor_ctx::{ACTORCAT_DOOR, ACTORCAT_PLAYER};
        let Some(pl) = f.player_actor_info else { return };
        // Actor_GetFocus(&playerhead, &camera->player->actor).
        let (player_head, player_head_rot) = (pl.focus_pos, pl.focus_rot);
        self.interface_flags = 0x3200;
        let Some(t) = f.target.filter(|t| t.alive) else {
            if self.target.is_none() {
                log::warn!("camera: warning: attention: target is not valid, stop!");
            }
            self.target = None;
            return;
        };
        // Actor_GetFocus(&camera->targetPosRot, camera->target).
        self.target_pos = t.focus_pos;
        let player_target_geo = diff_to_sph_geo(self.target_pos, self.player_pos);
        op.d_8011d3ac = t.category as i32;
        let (sx, sy) = t.screen_pos;
        let eye_target_dist = self.target_pos.distance(self.eye);
        let eye_player_geo = diff_to_sph_geo(player_head, self.eye_next);
        let mut sp4a = eye_player_geo.yaw.wrapping_sub(player_target_geo.yaw);
        let child = self.parent_cam_id != CAM_ID_MAIN;
        let on_screen = (0x15..0x12C).contains(&sx) && (0x29..0xC8).contains(&sy);
        let set = |c: &mut GameCamera, op: &crate::onepoint::OnePointStatics, table: usize| {
            c.cs_info.key_frames = Some(KeyFramesRef { table, start: 0 });
            c.cs_info.key_frame_cnt = op.len(table);
        };
        if t.category == ACTORCAT_PLAYER {
            // The target is Player.
            if eye_player_geo.r > 30.0 {
                let k = op.table("D_8011D6AC");
                op.kf(k, 1).timer_init = self.timer - 1;
                op.kf(k, 1).at_target_init.z = rand.zero_one() * 10.0;
                op.kf(k, 1).eye_target_init.x = rand.zero_one() * 10.0;
                set(self, op, k);
                if child {
                    self.cs_info.key_frame_cnt -= 1;
                } else {
                    self.timer += op.kf(k, 2).timer_init;
                }
            } else {
                let k = op.table("D_8011D724");
                op.kf(k, 1).eye_target_init.x = rand.zero_one() * 10.0;
                op.kf(k, 1).timer_init = self.timer - 1;
                set(self, op, k);
                if child {
                    self.cs_info.key_frame_cnt -= 1;
                } else {
                    self.timer += op.kf(k, 2).timer_init;
                }
            }
        } else if player_target_geo.r < 30.0 {
            // The target is within 30 of Player.
            let k = op.table("D_8011D79C");
            set(self, op, k);
            if !(sx >= 0x15 && sx < 0x12C && sy >= 0x29 && sy < 0xC8) {
                let r = op.kf(k, 0);
                r.action_flags = 0x41;
                r.at_target_init.y = -30.0;
                r.at_target_init.x = 0.0;
                r.at_target_init.z = 0.0;
                r.eye_target_init.y = 0.0;
                r.eye_target_init.x = 10.0;
                r.eye_target_init.z = -50.0;
            }
            op.kf(k, 1).timer_init = self.timer - 1;
            if child {
                self.cs_info.key_frame_cnt -= 2;
            } else {
                self.timer += op.kf(k, 2).timer_init + op.kf(k, 3).timer_init;
            }
        } else if eye_target_dist < 300.0 && eye_player_geo.r < 30.0 {
            // The target within 300 of the eye, and Player within 30 of it.
            let k = op.table("D_8011D83C");
            op.kf(k, 0).timer_init = self.timer;
            set(self, op, k);
            if child {
                self.cs_info.key_frame_cnt -= 1;
            } else {
                self.timer += op.kf(k, 1).timer_init;
            }
        } else if eye_target_dist < 700.0 && (sp4a as i32).abs() < 0x36B0 {
            // The target within 700 of the eye, and less than about 76.9 degrees from Player.
            if on_screen && eye_player_geo.r > 30.0 {
                let k = op.table("D_8011D88C");
                op.kf(k, 0).timer_init = self.timer;
                set(self, op, k);
                if child {
                    self.cs_info.key_frame_cnt -= 1;
                } else {
                    self.timer += op.kf(k, 1).timer_init;
                }
            } else {
                let k = op.table("D_8011D8DC");
                op.kf(k, 0).at_target_init.z = eye_target_dist * 0.6;
                op.kf(k, 0).eye_target_init.z = eye_target_dist + 50.0;
                op.kf(k, 0).eye_target_init.x = rand.zero_one() * 10.0;
                if eye_player_geo.yaw.wrapping_sub(player_target_geo.yaw) > 0 {
                    let r = op.kf(k, 0);
                    r.at_target_init.x = -r.at_target_init.x;
                    r.eye_target_init.x = -r.eye_target_init.x;
                    r.roll_target_init = r.roll_target_init.wrapping_neg();
                }
                op.kf(k, 0).timer_init = self.timer;
                op.kf(k, 1).timer_init = (eye_target_dist * 0.005) as i32 as i16 + 8;
                set(self, op, k);
                if child {
                    self.cs_info.key_frame_cnt -= 2;
                } else {
                    self.timer += op.kf(k, 1).timer_init + op.kf(k, 2).timer_init;
                }
            }
        } else if t.category == ACTORCAT_DOOR {
            // The target is a door.
            let k = op.table("D_8011D954");
            op.kf(k, 0).timer_init = self.timer - 5;
            // sp4A = 0, then func_800C0D34's yaw.
            sp4a = match t.door_yaw {
                Some(y) => y,
                None => {
                    log::debug!("camera: attention demo: this door is dummy door!");
                    if (player_target_geo.yaw as i32 - t.shape_rot[1] as i32).abs() >= 0x4000 { t.shape_rot[1] } else { t.shape_rot[1].wrapping_sub(0x7FFF) }
                }
            };
            let y = if t.shape_rot[1] == sp4a { 180.0 } else { 0.0 };
            op.kf(k, 0).at_target_init.y = y;
            op.kf(k, 0).eye_target_init.y = y;
            op.kf(k, 1).at_target_init.y = y;
            let sp90 = (if player_target_geo.yaw.wrapping_sub(sp4a) < 0 { 20.0 } else { -20.0 }) * rand.zero_one();
            op.kf(k, 0).eye_target_init.y += sp90;
            let temp_v0 = (rand.zero_one() * (sp90 * -0.2)) as i32;
            op.kf(k, 1).roll_target_init = temp_v0 as i16;
            op.kf(k, 0).roll_target_init = temp_v0 as i16;
            let mut target_head = t.focus_pos;
            target_head.x += 50.0 * sin_s(sp4a.wrapping_sub(0x7FFF));
            target_head.z += 50.0 * cos_s(sp4a.wrapping_sub(0x7FFF));
            if Self::bg_check(f.col, player_head, &mut target_head) {
                op.kf(k, 1).action_flags = 0xC1;
                op.kf(k, 2).action_flags = 0x8F;
            } else {
                op.kf(k, 2).timer_init = (eye_target_dist * 0.004) as i32 as i16 + 6;
            }
            set(self, op, k);
            if child {
                self.cs_info.key_frame_cnt -= 2;
            } else {
                self.timer += op.kf(k, 2).timer_init + op.kf(k, 3).timer_init;
            }
        } else {
            let k = op.table("D_8011D9F4");
            if player_target_geo.r < 200.0 {
                op.kf(k, 0).eye_target_init.z = player_target_geo.r;
                op.kf(k, 0).at_target_init.z = player_target_geo.r * 0.25;
            }
            if player_target_geo.r < 400.0 {
                op.kf(k, 0).eye_target_init.x = rand.zero_one() * 25.0;
            }
            op.kf(k, 0).timer_init = self.timer;
            let mut target_head = t.focus_pos;
            if Self::bg_check(f.col, player_head, &mut target_head) {
                op.kf(k, 1).timer_init = 4;
                op.kf(k, 1).action_flags = 0x8F;
            } else {
                let tt = (eye_target_dist * 0.005) as i32 as i16;
                op.kf(k, 1).timer_init = tt + 8;
            }
            set(self, op, k);
            if child {
                if f.frames & 1 != 0 {
                    for i in 0..2 {
                        let r = op.kf(k, i);
                        r.roll_target_init = r.roll_target_init.wrapping_neg();
                    }
                }
                self.cs_info.key_frame_cnt -= 2;
            } else {
                self.timer += op.kf(k, 1).timer_init + op.kf(k, 2).timer_init;
                op.kf(k, 0).roll_target_init = 0;
                op.kf(k, 1).roll_target_init = 0;
            }
        }

        let frames = f.frames as i32;
        let frames_diff = op.demo5_prev_sfx_frame.wrapping_sub(frames);
        if !(-50..=50).contains(&frames_diff) {
            self.sfx.push(CamSfx::Sfx(self.data1));
        }
        op.demo5_prev_sfx_frame = frames;

        if f.player.state1 & PLAYER_STATE1_27 != 0 && !f.player.iron_boots {
            // Swimming: the environment frozen around Player.
            self.requests.push(CamRequest::PlayerFreeze { timer: self.timer });
        } else {
            let _ = player_head_rot[1].wrapping_sub(player_target_geo.yaw);
            if t.category == ACTORCAT_PLAYER {
                let frames_diff = frames.wrapping_sub(op.demo5_prev_action12_frame);
                let mode = if f.player.state1 & PLAYER_STATE1_CARRYING_ACTOR != 0 {
                    // Holding something over his head.
                    8
                } else if frames_diff.abs() > 3000 {
                    12
                } else {
                    69
                };
                self.requests.push(CamRequest::PlayerCsMode { actor: self.target, mode, door: true });
            } else {
                self.requests.push(CamRequest::PlayerCsMode { actor: self.target, mode: 1, door: true });
            }
        }
        op.demo5_prev_action12_frame = frames;
        self.change_setting_flags(d, crate::onepoint::CAM_SET_CS_C, 4 | 1);
        self.unique9(d, f, op, letterbox);
    }

    /// `Camera_Demo6` (`CAM_SET_FOREST_DEFEAT_POE`): a Poe sister beaten: 200 from her a little
    /// round from Link, looking at her; past 55 frames Link is let go (`PLAYER_CSACTION_8`) and it
    /// turns after her flame, past 70 its fov closes in, past 90 it's done. The C reads its
    /// `interfaceField` and never uses it: the letterbox stays as the last camera had it. She's gone
    /// before it's done (about its 87th frame): the target is read at its start and at 55 only.
    fn demo6(&mut self, f: &CamFrame) {
        if self.anim_state == 0 {
            let Some(t) = f.target else { return };
            self.demo6.anim_timer = 0;
            self.fov = 60.0;
            self.at = Vec3::new(t.world_pos.x, t.world_pos.y + 20.0, t.world_pos.z);
            // mainCam->playerPosRot.pos.
            let yaw = camera_xz_angle(t.world_pos, f.main_player_pos_rot.0).wrapping_add(0x7D0);
            self.eye_next = sph_geo_add(self.at, VecSphGeo { r: 200.0, pitch: -0x3E8, yaw });
            self.eye = self.eye_next;
            self.anim_state = 1;
            self.view_cut = true;
        }
        // stateTimers: 55, 70, 90, each state falling through to the next.
        if self.anim_state == 1 && self.demo6.anim_timer > 55 {
            self.requests.push(CamRequest::PlayerCsMode { actor: f.player_actor, mode: 8, door: true });
            self.demo6.at_target = f.target.map_or(self.at, |t| Vec3::new(t.world_pos.x, t.world_pos.y - 20.0, t.world_pos.z));
            self.anim_state = 2;
        }
        if self.anim_state == 2 {
            lerp_ceil_vec3(self.demo6.at_target, &mut self.at, 0.1, 0.1, 8.0);
            if self.demo6.anim_timer > 70 {
                self.anim_state = 3;
            }
        }
        if self.anim_state == 3 {
            self.fov = lerp_ceil_f(50.0, self.fov, 0.2, 0.01);
            if self.demo6.anim_timer > 90 {
                self.timer = 0;
                return;
            }
        }
        self.demo6.anim_timer += 1;
    }

    /// `Camera_LERPClampDist`: the distance eased into `[min, max]`, `rUpdateRateInv` eased
    /// towards `OREG(6)` outside it and 1 inside.
    fn lerp_clamp_dist(&mut self, d: &CameraData, dist: f32, min: f32, max: f32) -> f32 {
        let (dist_target, r_target) = if dist < min {
            (min, d.oreg(6) as f32)
        } else if dist > max {
            (max, d.oreg(6) as f32)
        } else {
            (dist, 1.0)
        };
        self.r_update_rate_inv = lerp_ceil_f(r_target, self.r_update_rate_inv, d.oreg_s(25), 0.1);
        lerp_ceil_f(dist_target, self.dist, 1.0 / self.r_update_rate_inv, 0.2)
    }

    /// `Camera_Jump1` (JUMP, FREEFALL): the at follows Player in the air (`func_800458D4`, against
    /// the height he left the ground at), the eye keeps its distance within `[distMin, distMax]`
    /// and swings behind him (`Camera_CalcDefaultYaw`), its height eased; round walls
    /// (`func_80046E20`) while active.
    fn jump1(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let y_normal = Self::y_normal(d, player_height);
            let v = |i: usize| d.value(self.cur(), i) as f32;
            self.jump1_ro = Jump1Ro {
                at_y_offset: v(0) * 0.01 * player_height * y_normal,
                dist_min: v(1) * 0.01 * player_height * y_normal,
                dist_max: v(2) * 0.01 * player_height * y_normal,
                yaw_update_rate_target: v(3),
                max_yaw_update: v(4) * 0.01,
                at_lerp_scale_max: v(6) * 0.01,
                interface_flags: d.value(self.cur(), 7),
            };
        }
        let ro = self.jump1_ro;
        // (Actor_GetFocus(&playerhead): never used.)
        let eye_at_offset = diff_to_sph_geo(self.at, self.eye);
        let eye_next_at_offset = diff_to_sph_geo(self.at, self.eye_next);
        self.interface_flags = ro.interface_flags;
        if matches!(self.anim_state, 0 | 10 | 20) {
            let rw = &mut self.jump1_rw;
            rw.swing.unk_16 = 0;
            rw.swing.unk_18 = 0;
            rw.swing.at_eye_poly = None;
            rw.unk_20.pitch = 0;
            rw.unk_20.yaw = 0xC8;
            rw.swing.swing_update_rate_timer = 0;
            rw.swing.swing_update_rate = ro.yaw_update_rate_target;
            rw.unk_1c = self.player_pos.y - self.player_pos_delta.y;
            rw.unk_20.r = eye_at_offset.r;
            self.pos_offset.y -= self.player_pos_delta.y;
            self.xz_offset_update_rate = 1.0 / 10000.0;
            self.anim_state += 1;
        }
        let timer = self.jump1_rw.swing.swing_update_rate_timer;
        if timer != 0 {
            self.yaw_update_rate_inv = lerp_ceil_f(ro.yaw_update_rate_target + timer as f32, self.yaw_update_rate_inv, d.oreg_s(26), 0.1);
            self.pitch_update_rate_inv = lerp_ceil_f(d.oreg(R_CAM_PITCH_UPDATE_RATE_INV) as f32 + timer as f32, self.pitch_update_rate_inv, d.oreg_s(26), 0.1);
            self.jump1_rw.swing.swing_update_rate_timer -= 1;
        } else {
            self.yaw_update_rate_inv = lerp_ceil_f(ro.yaw_update_rate_target, self.yaw_update_rate_inv, d.oreg_s(26), 0.1);
            self.pitch_update_rate_inv = lerp_ceil_f(d.oreg(R_CAM_PITCH_UPDATE_RATE_INV) as f32, self.pitch_update_rate_inv, d.oreg_s(26), 0.1);
        }
        self.xz_offset_update_rate = lerp_ceil_f(d.oreg_s(2), self.xz_offset_update_rate, d.oreg_s(25), 0.1);
        self.y_offset_update_rate = lerp_ceil_f(d.oreg_s(3), self.y_offset_update_rate, d.oreg_s(26), 0.1);
        // @bug (game): eased from yOffsetUpdateRate, not fovUpdateRate.
        self.fov_update_rate = lerp_ceil_f(d.oreg_s(4), self.y_offset_update_rate, 0.05, 0.1);
        let unk_1c = self.jump1_rw.unk_1c;
        self.func_800458d4(d, p, &eye_next_at_offset, ro.at_y_offset, unk_1c, false);

        let mut eye_diff_sph = eye_at_offset;
        let eye_diff_target = diff_to_sph_geo(self.at, self.eye);
        eye_diff_sph.r = lerp_ceil_f(eye_diff_target.r, eye_at_offset.r, d.oreg_s(29), 1.0);
        eye_diff_sph.pitch = lerp_ceil_s(eye_diff_target.pitch, eye_at_offset.pitch, d.oreg_s(29), 0xA);
        let swing = self.jump1_rw.swing;
        if swing.unk_18 != 0 {
            eye_diff_sph.yaw = lerp_ceil_s(swing.unk_16, eye_next_at_offset.yaw, 1.0 / self.yaw_update_rate_inv, 0xA);
            eye_diff_sph.pitch = lerp_ceil_s(swing.unk_14, eye_next_at_offset.pitch, 1.0 / self.yaw_update_rate_inv, 0xA);
        } else {
            eye_diff_sph.yaw = self.calc_default_yaw(d, eye_next_at_offset.yaw, self.player_rot_y, ro.max_yaw_update, 0.0);
        }
        // The distance clamped to [distMin, distMax], the pitch to [R_CAM_MIN_PITCH_2,
        // R_CAM_MAX_PITCH].
        if eye_diff_sph.r < ro.dist_min {
            eye_diff_sph.r = ro.dist_min;
        } else if eye_diff_sph.r > ro.dist_max {
            eye_diff_sph.r = ro.dist_max;
        }
        if eye_diff_sph.pitch > d.oreg(R_CAM_MAX_PITCH) {
            eye_diff_sph.pitch = d.oreg(R_CAM_MAX_PITCH);
        } else if eye_diff_sph.pitch < d.oreg(R_CAM_MIN_PITCH_2) {
            eye_diff_sph.pitch = d.oreg(R_CAM_MIN_PITCH_2);
        }
        let new_eye = sph_geo_add(self.at, eye_diff_sph);
        self.eye_next.x = new_eye.x;
        self.eye_next.z = new_eye.z;
        self.eye_next.y += (new_eye.y - self.eye_next.y) * d.oreg_s(31);
        if self.status == CAM_STAT_ACTIVE && ro.interface_flags & 0x10 == 0 {
            let mut spa4 = 0.0;
            let mut swing = self.jump1_rw.swing;
            self.swing_anim(d, col, &eye_diff_sph, ro.dist_min, ro.yaw_update_rate_target, &mut spa4, &mut swing);
            self.jump1_rw.swing = swing;
            if ro.interface_flags & 4 != 0 {
                self.input_dir = [eye_at_offset.pitch.wrapping_neg(), eye_at_offset.yaw.wrapping_sub(0x7FFF), 0];
            } else {
                let s = diff_to_sph_geo(self.eye, self.at);
                self.input_dir = [s.pitch, s.yaw, 0];
            }
            if swing.unk_18 != 0 {
                let y = self.input_dir[1];
                let target = (y as i32 + swing.unk_16.wrapping_sub(0x7FFF).wrapping_sub(y) as i32) as i16;
                self.input_dir[1] = lerp_ceil_s(target, y, 1.0 - 0.99 * spa4, 0xA);
            }
        } else {
            self.jump1_rw.swing.swing_update_rate = ro.yaw_update_rate_target;
            self.jump1_rw.swing.unk_18 = 0;
            self.update_direction = false;
            self.eye = self.eye_next;
        }
        self.dist = self.at.distance(self.eye);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, ro.at_lerp_scale_max);
    }

    /// `Camera_Jump2` (CLIMB, CLIMBZ: ladders and vines): the at above Player
    /// (`Camera_CalcAtDefault`), the eye turning behind him over `R_CAM_DEFAULT_ANIM_TIME`, then
    /// kept within `yawAdj` of behind him; level near the ground or the top of the climb, pitch
    /// within about 60 degrees; out of walls by a level check.
    fn jump2(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let y_normal = Self::y_normal(d, player_height);
            let v = |i: usize| d.value(self.cur(), i) as f32;
            let at_y = (if self.player_pos_delta.y > 0.0 { -10.0 } else { 10.0 }) + v(0);
            self.jump2_ro = Jump2Ro {
                at_y_offset: at_y * 0.01 * player_height * y_normal,
                min_dist: v(1) * 0.01 * player_height * y_normal,
                max_dist: v(2) * 0.01 * player_height * y_normal,
                min_max_dist_factor: v(3) * 0.01,
                yaw_upd_rate_target: v(4),
                xz_upd_rate_target: v(5) * 0.01,
                fov_target: v(6),
                at_lerp_step_scale: v(7) * 0.01,
                interface_flags: d.value(self.cur(), 8),
            };
        }
        let ro = self.jump2_ro;
        let at_to_eye_next_dir = diff_to_sph_geo(self.at, self.eye_next);
        self.interface_flags = ro.interface_flags;
        if matches!(self.anim_state, 0 | 10 | 20) {
            // Camera_GetFloorY: 80 above Player.
            let floor = col.entity_raycast_down(self.player_pos + Vec3::Y * 80.0).0;
            let rw = &mut self.jump2_rw;
            rw.floor_y = floor;
            rw.yaw_target = at_to_eye_next_dir.yaw;
            rw.init_yaw_diff = 0;
            if rw.floor_y == bgcheck::BGCHECK_Y_MIN {
                log::debug!("camera: climb: no floor");
                rw.on_floor = -1;
                rw.floor_y = self.player_pos.y - 1000.0;
            } else if self.player_pos.y - rw.floor_y < player_height {
                // Player within his height of the floor.
                rw.on_floor = 1;
            } else {
                rw.on_floor = -1;
            }
            let yaw_diff = self.player_rot_y.wrapping_sub(0x7FFF).wrapping_sub(at_to_eye_next_dir.yaw);
            rw.init_yaw_diff = (((yaw_diff as i32 / d.oreg(R_CAM_DEFAULT_ANIM_TIME) as i32) / 4) * 3) as i16;
            rw.yaw_adj = if ro.interface_flags & 2 != 0 { 0xA } else { 0x2710 };
            self.player_pos -= self.player_pos_delta;
            self.jump2_rw.anim_timer = d.oreg(R_CAM_DEFAULT_ANIM_TIME);
            self.anim_state += 1;
            self.at_lerp_step_scale = ro.at_lerp_step_scale;
        }
        let sp90 = d.oreg_s(25) * self.speed_ratio;
        let sp8c = d.oreg_s(26) * self.speed_ratio;
        self.yaw_update_rate_inv = lerp_ceil_f(ro.yaw_upd_rate_target, self.yaw_update_rate_inv, sp90, 0.1);
        self.xz_offset_update_rate = lerp_ceil_f(ro.xz_upd_rate_target, self.xz_offset_update_rate, sp90, 0.1);
        self.y_offset_update_rate = lerp_ceil_f(d.oreg_s(3), self.y_offset_update_rate, sp8c, 0.1);
        // @bug (game): eased from yOffsetUpdateRate, not fovUpdateRate.
        self.fov_update_rate = lerp_ceil_f(d.oreg_s(4), self.y_offset_update_rate, self.speed_ratio * 0.05, 0.1);
        self.r_update_rate_inv = d.oreg(27) as f32;
        self.calc_at_default(d, &at_to_eye_next_dir, ro.at_y_offset, false, p);
        let mut adj = diff_to_sph_geo(self.at, self.eye);
        let max = ro.max_dist + ro.max_dist * ro.min_max_dist_factor;
        let min = ro.min_dist - ro.min_dist * ro.min_max_dist_factor;
        if adj.r > max {
            adj.r = max;
        } else if adj.r < min {
            adj.r = min;
        }
        let behind = self.player_rot_y.wrapping_sub(0x7FFF);
        let yaw_diff = behind.wrapping_sub(adj.yaw);
        if self.jump2_rw.anim_timer != 0 {
            self.jump2_rw.yaw_target = behind;
            self.jump2_rw.anim_timer -= 1;
            adj.yaw = lerp_ceil_s(self.jump2_rw.yaw_target, at_to_eye_next_dir.yaw, 0.5, 0xA);
        } else if (self.jump2_rw.yaw_adj as i32) < (yaw_diff as i32).abs() {
            let yaw_adj = self.jump2_rw.yaw_adj;
            let target = if yaw_diff < 0 { behind.wrapping_add(yaw_adj) } else { behind.wrapping_sub(yaw_adj) };
            adj.yaw = lerp_floor_s(target, at_to_eye_next_dir.yaw, 0.1, 0xA);
        } else {
            adj.yaw = lerp_ceil_s(adj.yaw, at_to_eye_next_dir.yaw, 0.25, 0xA);
        }
        // The floor at the top of the climb: 25 ahead of Player, 2.2 times his height up
        // (Camera_GetFloorYNorm).
        let top = Vec3::new(self.player_pos.x + sin_s(self.player_rot_y) * 25.0, self.player_pos.y + player_height * 2.2, self.player_pos.z + cos_s(self.player_rot_y) * 25.0);
        let top_y = col.entity_raycast_down(top).0;
        if (top_y != bgcheck::BGCHECK_Y_MIN && self.player_pos.y < top_y) || self.player_pos.y - self.jump2_rw.floor_y < player_height {
            // The top of the climb within 2.2 heights, or Player within his height of the ground.
            self.pitch_update_rate_inv = lerp_ceil_f(20.0, self.pitch_update_rate_inv, d.oreg_s(26), 0.1);
            self.r_update_rate_inv = lerp_ceil_f(20.0, self.r_update_rate_inv, d.oreg_s(26), 0.1);
            adj.pitch = lerp_ceil_s(0x1F4, at_to_eye_next_dir.pitch, 1.0 / self.pitch_update_rate_inv, 0xA);
        } else {
            self.pitch_update_rate_inv = 100.0;
            self.r_update_rate_inv = 100.0;
        }
        // The pitch within about 60 degrees.
        adj.pitch = adj.pitch.clamp(-0x2AF8, 0x2AF8);
        self.eye_next = sph_geo_add(self.at, adj);
        let mut chk = ColChk { pos: self.eye_next, ..Default::default() };
        if Self::bg_check_info(col, self.at, &mut chk) != 0 {
            // A wall between the at and the eye: level, is there one too?
            let first = chk.pos;
            chk.pos = sph_geo_add(self.at, VecSphGeo { r: adj.r, pitch: 0, yaw: adj.yaw });
            if Self::bg_check_info(col, self.at, &mut chk) != 0 {
                self.eye = first;
            } else {
                adj.pitch = lerp_ceil_s(0, adj.pitch, 0.2, 0xA);
                self.eye = sph_geo_add(self.at, adj);
                let at = self.at;
                Self::bg_check(col, at, &mut self.eye);
            }
        } else {
            self.eye = self.eye_next;
        }
        self.dist = adj.r;
        self.fov = lerp_ceil_f(ro.fov_target, self.fov, self.fov_update_rate, 1.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
    }

    /// `Camera_Jump3` (`NORMAL3`: swimming): `Camera_Normal1`'s follow with its swing round walls,
    /// on the NORMAL mode's data, or AIM_BOOMERANG's once the eye is more than `OREG(45)` under the
    /// water (back to NORMAL within `OREG(44)`); off the ground (10 or more) with his head 50 or
    /// more from the surface the pitch holds (`pitchUpdateRateInv` 100).
    fn jump3(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView) {
        let player_height = p.height();
        let playerhead = p.focus_pos;
        let mut mode_switch = false;
        if (self.water_y_pos - self.eye.y) < d.oreg(44) as f32 || self.anim_state == 0 {
            if self.jump3_rw.mode != CAM_MODE_NORMAL {
                self.jump3_rw.mode = CAM_MODE_NORMAL;
                mode_switch = true;
            }
        } else if (self.water_y_pos - self.eye.y) > d.oreg(45) as f32 && self.jump3_rw.mode != CAM_MODE_AIM_BOOMERANG {
            self.jump3_rw.mode = CAM_MODE_AIM_BOOMERANG;
            mode_switch = true;
        }
        let eye_at_offset = diff_to_sph_geo(self.at, self.eye);
        let eye_next_at_offset = diff_to_sph_geo(self.at, self.eye_next);
        // RELOAD_PARAMS, or the mode switched (R_RELOAD_CAM_PARAMS is 0).
        if matches!(self.anim_state, 0 | 10 | 20) || mode_switch {
            let key = (self.setting, self.jump3_rw.mode);
            let v = |i: usize| d.value(key, i) as f32;
            let y_normal = Self::y_normal(d, player_height);
            let t2 = (player_height * 0.01) * y_normal;
            self.jump3_ro = Jump3Ro {
                y_offset: v(0) * t2,
                dist_min: v(1) * t2,
                dist_max: v(2) * t2,
                pitch_target: cam_deg_to_binang(v(3)),
                swing_update_rate: v(4),
                unk_10: v(5),
                unk_14: v(6) * 0.01,
                fov_target: v(7),
                unk_1c: v(8) * 0.01,
                interface_field: d.value(key, 9),
            };
        }
        let ro = self.jump3_ro;
        self.interface_flags = ro.interface_field;
        match self.anim_state {
            0 | 10 | 20 | 25 => {
                let rw = &mut self.jump3_rw;
                rw.swing.at_eye_poly = None;
                rw.unk_1c = self.player_ground_y;
                rw.swing.unk_16 = 0;
                rw.swing.unk_14 = 0;
                rw.swing.unk_18 = 0;
                rw.anim_timer = 10;
                rw.swing.swing_update_rate = ro.swing_update_rate;
                self.anim_state += 1;
                rw.swing.swing_update_rate_timer = 0;
            }
            _ => {
                if self.jump3_rw.anim_timer != 0 {
                    self.jump3_rw.anim_timer -= 1;
                }
            }
        }
        let spc4 = d.oreg_s(25) * self.speed_ratio;
        let spc0 = self.speed_ratio * d.oreg_s(26);
        let mut spbc = if self.jump3_rw.swing.unk_18 != 0 { d.oreg_s(25) } else { spc4 };
        if self.jump3_rw.swing.swing_update_rate_timer != 0 {
            let t = self.jump3_rw.swing.swing_update_rate_timer as f32 * 2.0;
            self.yaw_update_rate_inv = lerp_ceil_f(self.jump3_rw.swing.swing_update_rate + t, self.yaw_update_rate_inv, spc4, 0.1);
            self.pitch_update_rate_inv = lerp_ceil_f(t + 40.0, self.pitch_update_rate_inv, spc0, 0.1);
            self.jump3_rw.swing.swing_update_rate_timer -= 1;
        } else {
            self.yaw_update_rate_inv = lerp_ceil_f(self.jump3_rw.swing.swing_update_rate, self.yaw_update_rate_inv, spbc, 0.1);
            self.pitch_update_rate_inv = lerp_ceil_f(40.0, self.pitch_update_rate_inv, spc0, 0.1);
        }
        self.xz_offset_update_rate = lerp_ceil_f(d.oreg_s(2), self.xz_offset_update_rate, spc4, 0.1);
        self.y_offset_update_rate = lerp_ceil_f(d.oreg_s(3), self.y_offset_update_rate, spc0, 0.1);
        // @bug (game): eased from yOffsetUpdateRate, not fovUpdateRate.
        self.fov_update_rate = lerp_ceil_f(d.oreg_s(4), self.y_offset_update_rate, self.speed_ratio * 0.05, 0.1);
        // (calcSlopeYAdj is the interface field, as an s16.)
        self.calc_at_default(d, &eye_next_at_offset, ro.y_offset, ro.interface_field != 0, p);
        let mut eye_diff_geo = diff_to_sph_geo(self.at, self.eye_next);
        self.dist = self.clamp_dist(d, eye_diff_geo.r, ro.dist_min, ro.dist_max, self.jump3_rw.anim_timer);
        eye_diff_geo.r = self.dist;
        let phi_f0 = (self.player_pos.y - self.player_ground_y).abs();
        if !(phi_f0 < 10.0) {
            let phi_f2 = (playerhead.y - self.water_y_pos).abs();
            if !(phi_f2 < 50.0) {
                self.pitch_update_rate_inv = 100.0;
            }
        }
        if self.jump3_rw.swing.unk_18 != 0 {
            eye_diff_geo.yaw = lerp_ceil_s(self.jump3_rw.swing.unk_16, eye_next_at_offset.yaw, 1.0 / self.yaw_update_rate_inv, 0xA);
            eye_diff_geo.pitch = lerp_ceil_s(self.jump3_rw.swing.unk_14, eye_next_at_offset.pitch, 1.0 / self.yaw_update_rate_inv, 0xA);
        } else {
            eye_diff_geo.yaw = self.calc_default_yaw(d, eye_next_at_offset.yaw, self.player_rot_y, ro.unk_14, 0.0);
            eye_diff_geo.pitch = self.calc_default_pitch(d, eye_next_at_offset.pitch, ro.pitch_target, 0);
        }
        // CAM_MAX_PITCH, CAM_MIN_PITCH_1 (R_CAM_MIN_PITCH_1: OREG(34)).
        if eye_diff_geo.pitch > d.oreg(R_CAM_MAX_PITCH) {
            eye_diff_geo.pitch = d.oreg(R_CAM_MAX_PITCH);
        }
        if eye_diff_geo.pitch < d.oreg(34) {
            eye_diff_geo.pitch = d.oreg(34);
        }
        self.eye_next = sph_geo_add(self.at, eye_diff_geo);
        if self.status == CAM_STAT_ACTIVE && ro.interface_field & JUMP3_FLAG_4 == 0 {
            let mut anim = self.jump3_rw.swing;
            self.swing_anim(d, col, &eye_diff_geo, ro.dist_min, ro.swing_update_rate, &mut spbc, &mut anim);
            self.jump3_rw.swing = anim;
            if ro.interface_field & JUMP3_FLAG_2 != 0 {
                self.input_dir = [eye_at_offset.pitch.wrapping_neg(), eye_at_offset.yaw.wrapping_sub(0x7FFF), 0];
            } else {
                let e = diff_to_sph_geo(self.eye, self.at);
                self.input_dir = [e.pitch, e.yaw, 0];
            }
            if self.jump3_rw.swing.unk_18 != 0 {
                let target = self.input_dir[1].wrapping_add(self.jump3_rw.swing.unk_16.wrapping_sub(0x7FFF).wrapping_sub(self.input_dir[1]));
                self.input_dir[1] = lerp_ceil_s(target, self.input_dir[1], 1.0 - 0.99 * spbc, 0xA);
            }
        } else {
            self.jump3_rw.swing.swing_update_rate = ro.swing_update_rate;
            self.jump3_rw.swing.unk_18 = 0;
            self.update_direction = false;
            self.eye = self.eye_next;
        }
        self.fov = lerp_ceil_f(ro.fov_target, self.fov, self.fov_update_rate, 1.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, ro.unk_1c);
    }

    /// `Camera_UpdateWater`'s settings (the main camera's, and only with
    /// `CAM_STATE_CHECK_WATER`, outside settings flagged 0x40000000): diving from the surface
    /// (`PLAYER_STATE2_11`) `PIVOT_WATER_SURFACE`, back to the water's setting after; swimming
    /// (`PLAYER_STATE1_27`) in a water box, its bg camera (`NORMAL3` for a box without one), the
    /// surface kept in `waterYPos`; leaving the water, the bg camera from before, or the room's.
    /// The eye under the water (`Camera_GetWaterSurface`): `waterYPos`; going under, the water box's
    /// lights (`Environment_EnableUnderwaterLights`) and 80 frames of the strong distortion; every
    /// frame there the muffled sound (`Audio_SetExtraFilter(0x20)`), the water's sway (a
    /// `QUAKE_TYPE_5` quake, renewed with 10 frames left: speed 550, 1 and 1 up and across, 180 of
    /// fov, 1000 frames) and the distortion's kind (strong, then the fishing pond's or the weak).
    /// Out of it: the lights back, the quake off, no distortion, the sound clear (0, every frame).
    fn update_water(&mut self, d: &CameraData, f: &CamFrame, quake: &mut crate::quake::QuakeStatics, rand: &mut crate::play::Rand) {
        if self.state_flags & CAM_STATE_CHECK_WATER == 0 || d.setting_flags(self.setting) & 0x4000_0000 != 0 {
            return;
        }
        let p = &f.player;
        let col = f.col;
        // Process player diving in water.
        if self.state_flags & CAM_STATE_PLAYER_IN_WATER != 0 {
            if p.state2 & PLAYER_STATE2_11 != 0 {
                self.change_setting_flags(d, CAM_SET_PIVOT_WATER_SURFACE, CAM_REQUEST_SETTING_PRESERVE_BG_CAM_INDEX | CAM_REQUEST_SETTING_IGNORE_PRIORITY);
                self.state_flags |= CAM_STATE_PLAYER_DIVING;
            } else if self.state_flags & CAM_STATE_PLAYER_DIVING != 0 {
                let s = self.water_cam_setting;
                self.change_setting_flags(d, s, CAM_REQUEST_SETTING_PRESERVE_BG_CAM_INDEX | CAM_REQUEST_SETTING_IGNORE_PRIORITY);
                self.state_flags &= !CAM_STATE_PLAYER_DIVING;
            }
        }
        // Process player swimming in water (`Camera_GetWaterBoxBgCamIndex`: -1 not in a box or
        // not swimming, -2 a box without a bg camera; `@bug (game)`: index 0 counts as none).
        if self.state_flags & CAM_STATE_PLAYER_DIVING == 0 {
            let (water_bg_cam_index, water_y) = match water_surface_all_hack(f, p.pos.x, p.pos.z, p.pos.y) {
                Some((y, idx)) if p.state1 & PLAYER_STATE1_27 != 0 => {
                    if idx == 0 || bg_cam_setting(col, idx as i32) <= CAM_SET_NONE { (-2, y) } else { (idx as i32, y) }
                }
                _ => (-1, bgcheck::BGCHECK_Y_MIN),
            };
            if water_bg_cam_index == -2 {
                if self.state_flags & CAM_STATE_PLAYER_IN_WATER == 0 {
                    self.state_flags |= CAM_STATE_PLAYER_IN_WATER;
                    self.water_y_pos = water_y;
                    self.bg_cam_index_before_underwater = self.bg_cam_index;
                    self.water_quake_index = -1;
                }
                if self.player_ground_y != self.player_pos.y {
                    // (camera->bgId set to the scene's for the request and back: the port keeps no bgId.)
                    self.change_setting_flags(d, CAM_SET_NORMAL3, CAM_REQUEST_SETTING_IGNORE_PRIORITY);
                    self.water_cam_setting = self.setting;
                    self.bg_cam_index = -2;
                }
            } else if water_bg_cam_index != -1 {
                if self.state_flags & CAM_STATE_PLAYER_IN_WATER == 0 {
                    self.state_flags |= CAM_STATE_PLAYER_IN_WATER;
                    self.water_y_pos = water_y;
                    self.bg_cam_index_before_underwater = self.bg_cam_index;
                    self.water_quake_index = -1;
                }
                if self.player_ground_y != self.player_pos.y {
                    self.change_bg_cam_index(d, col, water_bg_cam_index);
                    self.water_cam_setting = self.setting;
                }
            } else if self.state_flags & CAM_STATE_PLAYER_IN_WATER != 0 {
                log::debug!("camera: water: off");
                self.state_flags &= !CAM_STATE_PLAYER_IN_WATER;
                if self.bg_cam_index_before_underwater < 0 {
                    self.func_80057fc4(f.room);
                    self.bg_cam_index = -1;
                } else {
                    let i = self.bg_cam_index_before_underwater as i32;
                    self.change_bg_cam_index(d, col, i);
                }
            }
        }
        // Process camera in water (Camera_GetWaterSurface at the eye, its y Player's to start).
        match water_light_all_hack(f, self.eye.x, self.eye.z, p.pos.y).filter(|&(y, _)| self.eye.y <= y) {
            Some((water_y, lights_index)) => {
                self.water_y_pos = water_y;
                if self.state_flags & CAM_STATE_CAMERA_IN_WATER == 0 {
                    self.state_flags |= CAM_STATE_CAMERA_IN_WATER;
                    log::debug!("kankyo changed water, sound on");
                    self.requests.push(CamRequest::UnderwaterLights(Some(lights_index)));
                    self.water_distortion_timer = 80;
                }
                self.requests.push(CamRequest::ExtraFilter(0x20));
                // (PREG(81), a debug register, is 0.)
                if self.water_quake_index == -1 || quake.quake_get_time_left(self.water_quake_index) == 10 {
                    let quake_index = quake.quake_request(self.cam_id, crate::quake::QUAKE_TYPE_5, rand);
                    self.water_quake_index = quake_index;
                    if quake_index != 0 {
                        quake.quake_set_speed(quake_index, 550);
                        quake.quake_set_perturbations(quake_index, 1, 1, 180, 0);
                        quake.quake_set_duration(quake_index, 1000);
                    }
                }
                if self.water_distortion_timer > 0 {
                    self.water_distortion_timer -= 1;
                    self.distortion_flags |= DISTORTION_UNDERWATER_STRONG;
                } else if f.scene_id == SCENE_FISHING_POND {
                    self.distortion_flags |= DISTORTION_UNDERWATER_FISHING;
                } else {
                    self.distortion_flags |= DISTORTION_UNDERWATER_WEAK;
                }
            }
            None => {
                if self.state_flags & CAM_STATE_CAMERA_IN_WATER != 0 {
                    self.state_flags &= !CAM_STATE_CAMERA_IN_WATER;
                    log::debug!("kankyo changed water off, sound off");
                    self.requests.push(CamRequest::UnderwaterLights(None));
                    if self.water_quake_index != 0 {
                        quake.quake_remove_request(self.water_quake_index);
                    }
                    self.water_distortion_timer = 0;
                    self.distortion_flags = 0;
                }
                self.requests.push(CamRequest::ExtraFilter(0));
            }
        }
    }

    /// `Camera_UpdateHotRoom`: the hot room's distortion in a `ROOM_ENV_HOT` room.
    fn update_hot_room(&mut self, f: &CamFrame) {
        self.distortion_flags &= !DISTORTION_HOT_ROOM;
        if f.room.env_type == ROOM_ENV_HOT {
            self.distortion_flags |= DISTORTION_HOT_ROOM;
        }
    }

    /// `Camera_UpdateDistortion`: for the strongest kind flagged, the view's scale swaying on two
    /// phases (`depthPhase`, `screenPlanePhase`: statics stepping by the kind's degrees a frame),
    /// by an amount (the strong one fading with `waterDistortionTimer`; the weak one by the eye's
    /// depth under the surface, at most 150, and the camera's speed) at a speed; the fishing pond's
    /// none. The orientation is always 0 (each term times 0.0f). With no flag, once, cleared.
    fn update_distortion(&mut self, g: &mut CameraGlobals) {
        if self.distortion_flags != 0 {
            let (depth_phase_step, screen_plane_phase_step, x_scale, y_scale, z_scale, speed, scale_factor, speed_factor);
            if self.distortion_flags & DISTORTION_UNDERWATER_MEDIUM != 0 {
                (depth_phase_step, screen_plane_phase_step) = (0.0, 170.0);
                (x_scale, y_scale, z_scale) = (-0.01, 0.01, 0.0);
                speed = 0.6;
                scale_factor = self.water_distortion_timer as f32 / 60.0;
                speed_factor = 1.0;
            } else if self.distortion_flags & DISTORTION_UNDERWATER_STRONG != 0 {
                (depth_phase_step, screen_plane_phase_step) = (248.0, -90.0);
                (x_scale, y_scale, z_scale) = (-0.3, 0.3, 0.2);
                speed = 0.2;
                scale_factor = self.water_distortion_timer as f32 / 80.0;
                speed_factor = 1.0;
            } else if self.distortion_flags & DISTORTION_UNDERWATER_WEAK != 0 {
                (depth_phase_step, screen_plane_phase_step) = (359.2, -18.5);
                (x_scale, y_scale, z_scale) = (0.09, 0.09, 0.01);
                speed = 0.08;
                let depth = self.water_y_pos - self.eye.y;
                scale_factor = (if depth > 150.0 { 1.0 } else { depth / 150.0 }) * 0.45 + self.speed_ratio * 0.45;
                speed_factor = scale_factor;
            } else if self.distortion_flags & DISTORTION_HOT_ROOM != 0 {
                // A small mirage-like sway.
                (depth_phase_step, screen_plane_phase_step) = (0.0, 150.0);
                (x_scale, y_scale, z_scale) = (-0.01, 0.01, 0.01);
                speed = 0.6;
                speed_factor = 1.0;
                scale_factor = 1.0;
            } else {
                // DISTORTION_UNDERWATER_FISHING.
                return;
            }
            g.depth_phase = g.depth_phase.wrapping_add(cam_deg_to_binang(depth_phase_step));
            g.screen_plane_phase = g.screen_plane_phase.wrapping_add(cam_deg_to_binang(screen_plane_phase_step));
            let (dp, sp) = (g.depth_phase, g.screen_plane_phase);
            let orientation = Vec3::new(eng_math::cos_s(dp) * 0.0, eng_math::sin_s(dp) * 0.0, eng_math::sin_s(sp) * 0.0);
            let scale = Vec3::new(eng_math::sin_s(sp) * (x_scale * scale_factor) + 1.0, eng_math::cos_s(sp) * (y_scale * scale_factor) + 1.0, eng_math::cos_s(dp) * (z_scale * scale_factor) + 1.0);
            self.requests.push(CamRequest::ViewDistortion { orientation, scale, speed: speed * speed_factor });
            self.state_flags |= CAM_STATE_DISTORTION;
        } else if self.state_flags & CAM_STATE_DISTORTION != 0 {
            self.requests.push(CamRequest::ViewClearDistortion);
            self.state_flags &= !CAM_STATE_DISTORTION;
        }
    }


    /// `Camera_Unique1` (HANG, HANGZ: hanging from a ledge): the at above Player
    /// (`Camera_CalcAtDefault` with the slope), the eye at `pitchTarget`, turning over
    /// `R_CAM_DEFAULT_ANIM_TIME` towards his waist's side when it's far off (`yawTargetAdj`).
    fn unique1(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, waist: Vec3) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let y_normal = Self::y_normal(d, player_height);
            let v = |i: usize| d.value(self.cur(), i) as f32;
            self.uniq1_ro = Uniq1Ro {
                y_offset: v(0) * 0.01 * player_height * y_normal,
                dist_min: v(1) * 0.01 * player_height * y_normal,
                dist_max: v(2) * 0.01 * player_height * y_normal,
                pitch_target: cam_deg_to_binang(v(3)),
                fov_target: v(4),
                at_lerp_scale_max: v(5) * 0.01,
                interface_flags: d.value(self.cur(), 6),
            };
        }
        let ro = self.uniq1_ro;
        self.update_direction = true;
        let eye_at_offset = diff_to_sph_geo(self.at, self.eye);
        let eye_next_at_offset = diff_to_sph_geo(self.at, self.eye_next);
        self.interface_flags = ro.interface_flags;
        if self.anim_state == 0 {
            self.pos_offset.y -= self.player_pos_delta.y;
            self.uniq1_rw.yaw_target = eye_next_at_offset.yaw;
            self.uniq1_rw.unk_00 = 0.0;
            let waist_offset = diff_to_sph_geo(self.player_pos, waist);
            self.uniq1_rw.timer = d.oreg(R_CAM_DEFAULT_ANIM_TIME);
            let diff = waist_offset.yaw.wrapping_sub(eye_at_offset.yaw);
            self.uniq1_rw.yaw_target_adj = if (diff as i32).abs() < 0x3A98 { 0 } else { (((diff as i32 / self.uniq1_rw.timer as i32) / 4) * 3) as i16 };
            self.anim_state += 1;
        }
        // (Actor_GetFocus(&playerhead): never used.)
        self.yaw_update_rate_inv = lerp_ceil_f(100.0, self.yaw_update_rate_inv, d.oreg(25) as f32 * 0.01, 0.1);
        self.pitch_update_rate_inv = lerp_ceil_f(100.0, self.pitch_update_rate_inv, d.oreg(25) as f32 * 0.01, 0.1);
        self.xz_offset_update_rate = lerp_ceil_f(0.005, self.xz_offset_update_rate, d.oreg(25) as f32 * 0.01, 0.01);
        self.y_offset_update_rate = lerp_ceil_f(0.01, self.y_offset_update_rate, d.oreg(26) as f32 * 0.01, 0.01);
        self.fov_update_rate = lerp_ceil_f(d.oreg(4) as f32 * 0.01, self.fov_update_rate, 0.05, 0.1);
        self.calc_at_default(d, &eye_next_at_offset, ro.y_offset, true, p);
        let mut sp8c = diff_to_sph_geo(self.at, self.eye_next);
        // The distance eased into [distMin, distMax] is the camera's; the eye stays at sp8C's.
        self.dist = self.lerp_clamp_dist(d, sp8c.r, ro.dist_min, ro.dist_max);
        sp8c.pitch = lerp_ceil_s(ro.pitch_target, eye_next_at_offset.pitch, 1.0 / self.pitch_update_rate_inv, 0xA);
        let max_pitch = d.oreg(R_CAM_MAX_PITCH);
        if sp8c.pitch > max_pitch {
            sp8c.pitch = max_pitch;
        }
        if sp8c.pitch < max_pitch.wrapping_neg() {
            sp8c.pitch = max_pitch.wrapping_neg();
        }
        if self.uniq1_rw.timer != 0 {
            self.uniq1_rw.yaw_target = self.uniq1_rw.yaw_target.wrapping_add(self.uniq1_rw.yaw_target_adj);
            self.uniq1_rw.timer -= 1;
        }
        sp8c.yaw = lerp_floor_s(self.uniq1_rw.yaw_target, eye_next_at_offset.yaw, 0.5, 0x2710);
        self.eye_next = sph_geo_add(self.at, sp8c);
        self.eye = self.eye_next;
        let at = self.at;
        Self::bg_check(col, at, &mut self.eye);
        self.fov = lerp_ceil_f(ro.fov_target, self.fov, self.fov_update_rate, 1.0);
        self.roll = 0;
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, ro.at_lerp_scale_max);
    }

    /// `Camera_GetInputDirYaw`.
    pub fn input_dir_yaw(&self) -> i16 {
        self.input_dir[1]
    }

    /// `Camera_SetViewParam(camera, 8, actor)`: the actor KEEPON and BATTLE look at.
    pub fn set_target(&mut self, actor: ActorHandle) {
        self.target = Some(actor);
        self.param_flags &= !(0x10 | 0x8 | 0x1);
        self.param_flags |= 8;
    }

    /// `Camera_RequestMode`: `Camera_RequestModeImpl(camera, mode, 0)`.
    pub fn change_mode(&mut self, d: &CameraData, mode: i16) -> i32 {
        self.change_mode_flags(d, mode, 0)
    }

    /// `Camera_RequestModeImpl`. Returns -1 when the request is refused or changes nothing,
    /// `0x80000000 | mode` for a change; the active camera's change has its sound
    /// (`CamSfx::ModeChange`), and first person refused the error's.
    pub fn change_mode_flags(&mut self, d: &CameraData, mode: i16, flags: u8) -> i32 {
        if self.state_flags & 0x20 != 0 && flags == 0 {
            self.behavior_flags |= 0x20;
            return -1;
        }
        if (d.setting_flags(self.setting) & 0x3FFF_FFFF) & (1u32 << mode) == 0 {
            if mode == CAM_MODE_FIRST_PERSON {
                // "camera: error sound".
                self.sfx.push(CamSfx::Error);
            }
            if self.mode != CAM_MODE_NORMAL {
                self.mode = CAM_MODE_NORMAL;
                self.copy_data_to_regs();
                self.set_new_mode_state_flags();
                return (0xC000_0000u32 | mode as u32) as i32;
            }
            self.behavior_flags |= 0x20 | 2;
            return 0;
        }
        if mode == self.mode && flags == 0 {
            self.behavior_flags |= 0x20 | 2;
            return -1;
        }
        self.behavior_flags |= 0x20 | 2;
        self.copy_data_to_regs();
        let mut mode_change_flags = match mode {
            CAM_MODE_FIRST_PERSON => 0x20,
            CAM_MODE_Z_TARGET_UNFRIENDLY => 4,
            // (4 for the boomerang, ACTOR_EN_BOOM, in the C: Player never focuses on it.)
            CAM_MODE_Z_TARGET_FRIENDLY if self.target.is_some() => 8,
            CAM_MODE_Z_PARALLEL | CAM_MODE_TALK | CAM_MODE_Z_AIM | CAM_MODE_Z_LEDGE_HANG | CAM_MODE_PUSH_PULL => 2,
            _ => 0,
        };
        match self.mode {
            CAM_MODE_FIRST_PERSON => {
                if mode_change_flags & 0x20 != 0 {
                    self.anim_state = 10;
                }
            }
            CAM_MODE_Z_PARALLEL => {
                if mode_change_flags & 0x10 != 0 {
                    self.anim_state = 10;
                }
                mode_change_flags |= 1;
            }
            CAM_MODE_CHARGE => mode_change_flags |= 1,
            CAM_MODE_Z_TARGET_FRIENDLY => {
                if mode_change_flags & 8 != 0 {
                    self.anim_state = 10;
                }
                mode_change_flags |= 1;
            }
            CAM_MODE_Z_TARGET_UNFRIENDLY => {
                if mode_change_flags & 4 != 0 {
                    self.anim_state = 10;
                }
                mode_change_flags |= 1;
            }
            CAM_MODE_Z_AIM | CAM_MODE_Z_LEDGE_HANG | CAM_MODE_PUSH_PULL => mode_change_flags |= 1,
            CAM_MODE_NORMAL => {
                if mode_change_flags & 0x10 != 0 {
                    self.anim_state = 10;
                }
            }
            _ => {}
        }
        mode_change_flags &= !0x10;
        log::info!("[camera] mode {} -> {mode} (status {}, sound flags {mode_change_flags:#x})", self.mode, self.status);
        if self.status == CAM_STAT_ACTIVE && matches!(mode_change_flags, 1 | 2 | 4 | 8) {
            self.sfx.push(CamSfx::ModeChange(mode_change_flags as u8));
        }
        self.set_new_mode_state_flags();
        self.mode = mode;
        (0x8000_0000u32 | mode as u32) as i32
    }

    /// `Camera_CopyDataToRegs`: the `PREG` copy only feeds the debug register editor.
    fn copy_data_to_regs(&mut self) {
        self.anim_state = 0;
    }

    /// `Camera_SetNewModeStateFlags`.
    fn set_new_mode_state_flags(&mut self) {
        self.state_flags |= 0xC;
        self.state_flags &= !(0x1000 | 0x8);
    }

    /// `Camera_CheckValidMode`: 0 if the setting has no such mode, -1 if it's the current one.
    pub fn check_valid_mode(&self, d: &CameraData, mode: i16) -> i32 {
        if d.setting_flags(self.setting) & (1u32 << mode) == 0 {
            0
        } else if mode == self.mode {
            -1
        } else {
            (0x8000_0000u32 | mode as u32) as i32
        }
    }

    /// `Play_Init`'s part of the main camera's start: `Camera_OverwriteStateFlags(&mainCamera, 0xFF)` (which
    /// among other bits enables the floor's bg cameras, bit 1), then `Camera_InitDataUsingPlayer`'
    /// `stateFlags |= 4` and `func_80057FC4` for the first room.
    pub fn play_init_settings(&mut self, room: CamRoom) {
        self.state_flags = 0xFF;
        self.state_flags |= 4;
        self.func_80057fc4(room);
        self.copy_data_to_regs();
    }

    /// `func_80057FC4`: the main camera's setting for the room: `FREE0` in a prerendered room
    /// (the bg camera from the spawn or the viewpoint follows), else `DUNGEON0` for
    /// `ROOM_TYPE_DUNGEON` and `NORMAL0` for the rest (keeping the door parameters of
    /// `Camera_ChangeDoorCam(camera, NULL, -99, 0, 0, 18, 10)`).
    pub fn func_80057fc4(&mut self, room: CamRoom) {
        if room.image {
            self.setting = CAM_SET_FREE0;
            self.prev_setting = CAM_SET_FREE0;
            self.state_flags &= !0x4;
            return;
        }
        self.door_params = DoorParams { door_actor: None, bg_cam_index: -99, timer1: 0, timer2: 18, timer3: 10 };
        self.copy_data_to_regs();
        match room.behavior_type1 {
            1 => {
                self.setting = CAM_SET_DUNGEON0;
                self.prev_setting = CAM_SET_DUNGEON0;
            }
            0 => {
                self.setting = CAM_SET_NORMAL0;
                self.prev_setting = CAM_SET_NORMAL0;
            }
            _ => {
                self.setting = CAM_SET_NORMAL0;
                self.prev_setting = CAM_SET_NORMAL0;
                self.state_flags |= 4;
            }
        }
    }

    /// `Camera_RequestSettingImpl`. Returns the setting, or -1 (already it), -2 (a change of
    /// higher priority happened this frame), -5 (the meadow maze's bird's-eye settings refused
    /// to an adult), -99 (not a setting).
    pub fn change_setting_flags(&mut self, d: &CameraData, setting: i16, flags: i16) -> i16 {
        let priority = |s: i16| (d.setting_flags(s) & 0x0F00_0000) >> 24;
        if self.behavior_flags & 1 != 0 && priority(self.setting) >= priority(setting) {
            self.behavior_flags |= 0x10;
            return -2;
        }
        // The Sacred Forest Meadow maze's overhead camera is a child's: an adult keeps his.
        if (setting == CAM_SET_MEADOW_BIRDS_EYE || setting == CAM_SET_MEADOW_UNUSED) && self.link_adult && self.scene_id == SCENE_SACRED_FOREST_MEADOW {
            self.behavior_flags |= 0x10;
            return -5;
        }
        if setting == CAM_SET_NONE || setting >= CAM_SET_MAX {
            return -99;
        }
        if setting == self.setting && flags & 1 == 0 {
            self.behavior_flags |= 0x10;
            if flags & 2 == 0 {
                self.behavior_flags |= 1;
            }
            return -1;
        }
        self.behavior_flags |= 0x10;
        if flags & 2 == 0 {
            self.behavior_flags |= 1;
        }
        self.state_flags |= 0xC;
        self.state_flags &= !0x1008;
        if d.setting_flags(self.setting) & 0x4000_0000 == 0 {
            self.prev_setting = self.setting;
        }
        if flags & 8 != 0 {
            self.bg_cam_index = self.prev_bg_cam_index;
            self.prev_bg_cam_index = -1;
        } else if flags & 4 == 0 {
            if d.setting_flags(self.setting) & 0x4000_0000 == 0 {
                self.prev_bg_cam_index = self.bg_cam_index;
            }
            self.bg_cam_index = -1;
        }
        self.setting = setting;
        // (0x80000000 | mode) is negative: only the "no such mode, already NORMAL" 0 copies.
        if self.change_mode_flags(d, self.mode, 1) >= 0 {
            self.copy_data_to_regs();
        }
        setting
    }

    /// `Camera_RequestSetting`.
    pub fn change_setting(&mut self, d: &CameraData, setting: i16) -> i16 {
        self.change_setting_flags(d, setting, 0)
    }

    /// `Camera_RequestBgCam`: the bg camera's setting, keeping the index. At most once a
    /// frame (`behaviorFlags & 0x40`).
    pub fn change_bg_cam_index(&mut self, d: &CameraData, col: &CollisionContext, bg_cam_index: i32) -> i32 {
        if bg_cam_index == -1 || bg_cam_index == self.bg_cam_index as i32 {
            self.behavior_flags |= 0x40;
            return -1;
        }
        if self.behavior_flags & 0x40 == 0 {
            let new_setting = bg_cam_setting(col, bg_cam_index);
            self.behavior_flags |= 0x40;
            let ok = self.change_setting_flags(d, new_setting, 5) >= 0;
            if ok || d.setting_flags(self.setting) & 0x8000_0000 != 0 {
                self.bg_cam_index = bg_cam_index as i16;
                self.behavior_flags |= 4;
                self.copy_data_to_regs();
            }
            return (0x8000_0000u32 | bg_cam_index as u32) as i32;
        }
        // @bug (game): the C falls off the end without a return value; no caller reads it.
        0
    }

    /// `Camera_ChangeDoorCam`: `bg_cam_index` -99 only stores the door's parameters, -1 uses
    /// `CAM_SET_DOORC`, anything else that bg camera's setting.
    #[allow(clippy::too_many_arguments)]
    pub fn change_door_cam(&mut self, d: &CameraData, col: &CollisionContext, door: Option<ActorHandle>, bg_cam_index: i16, timer1: i16, timer2: i16, timer3: i16) -> i32 {
        if self.setting == CAM_SET_CS_ATTENTION || self.setting == CAM_SET_DOORC {
            return 0;
        }
        self.door_params = DoorParams { door_actor: door, bg_cam_index, timer1, timer2, timer3 };
        if bg_cam_index == -99 {
            self.copy_data_to_regs();
            return -99;
        }
        if bg_cam_index == -1 {
            self.change_setting(d, CAM_SET_DOORC);
        } else {
            let setting = bg_cam_setting(col, bg_cam_index as i32);
            self.behavior_flags |= 0x40;
            if self.change_setting(d, setting) >= 0 {
                self.bg_cam_index = bg_cam_index;
                self.behavior_flags |= 4;
            }
        }
        self.copy_data_to_regs();
        -1
    }

    /// `Camera_SetFinishedFlag`'s write to this camera (`CAM_STATE_EXTERNAL_FINISHED`: a door or exit
    /// camera told Player is through, a one-point cutscene that its hold is over); the whole
    /// function is `PlayState::camera_set_finished_flag`.
    pub fn set_finished_flag(&mut self) {
        self.state_flags |= 0x8;
    }

    /// `Camera_SetCameraData(camera, 4 | 8, ...)`: `data2` and `data3`.
    pub fn set_camera_data(&mut self, flags: i16, data2: i16, data3: i16) {
        if flags & 4 != 0 {
            self.data2 = data2;
        }
        if flags & 8 != 0 {
            self.data3 = data3;
        }
    }

    /// `Camera_GetBgCamFuncData`: the current bg camera's data.
    fn bg_cam_data(&self, col: &CollisionContext) -> BgCamFuncData {
        bg_cam_func_data(col, self.bg_cam_index as i32).unwrap_or_default()
    }

    /// `(setting, mode)`: the key of the current mode's data.
    fn cur(&self) -> (i16, i16) {
        (self.setting, self.mode)
    }

    /// `Camera_Update`, with `Camera_UpdateInterface`'s letterbox target at the end: `g` is the
    /// state every camera shares (`CameraGlobals`), `quake` the quakes' requests.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, d: &CameraData, f: &CamFrame, letterbox: &mut Letterbox, g: &mut CameraGlobals, op: &mut crate::onepoint::OnePointStatics, rand: &mut crate::play::Rand, quake: &mut crate::quake::QuakeStatics) {
        self.interface_flags = g.interface_flags;
        self.interface_alpha = g.interface_alpha;
        self.oob_timer = g.oob_timer;
        self.scene_id = f.scene_id;
        self.link_adult = f.player.adult;
        self.update_inner(d, f, letterbox, g, op, rand, quake);
        g.interface_flags = self.interface_flags;
        g.interface_alpha = self.interface_alpha;
        g.oob_timer = self.oob_timer;
    }

    #[allow(clippy::too_many_arguments)]
    fn update_inner(&mut self, d: &CameraData, f: &CamFrame, letterbox: &mut Letterbox, g: &mut CameraGlobals, op: &mut crate::onepoint::OnePointStatics, rand: &mut crate::play::Rand, quake: &mut crate::quake::QuakeStatics) {
        let (col, p, frames) = (f.col, &f.player, f.frames);
        // (Set again below when the update gets as far as the view.)
        self.view_offset = Vec3::ZERO;
        self.view_fov_offset = 0.0;
        if self.status == CAM_STAT_CUT {
            return;
        }
        self.update_direction = false;
        if self.has_player {
            self.update_player(d, f, quake, rand);
        }
        if self.status == CAM_STAT_WAIT {
            return;
        }
        self.behavior_flags = 0;
        self.state_flags &= !(0x400 | 0x20);
        self.state_flags |= 0x10;
        if self.oob_timer < 200 {
            // sCameraFunctions[sCameraSettings[setting].cameraModes[mode].funcIdx]. A mode
            // without data runs the setting's NORMAL function, else Normal1 on NORMAL0's NORMAL
            // data.
            let func = |m: i16| d.mode(self.setting, m).map(|m| m.func.as_str()).filter(|f| PORTED.contains(f));
            match func(self.mode).or_else(|| func(CAM_MODE_NORMAL)) {
                Some("CAM_FUNC_NORM1") => {
                    let key = if d.mode(self.setting, self.mode).is_some_and(|m| m.func == "CAM_FUNC_NORM1") { self.cur() } else { (self.setting, CAM_MODE_NORMAL) };
                    self.normal1(d, col, p, key, frames, f.health, rand)
                }
                Some("CAM_FUNC_PARA1") => self.parallel1(d, col, p, frames, f.skybox_disabled),
                Some("CAM_FUNC_KEEP1") => self.keep_on1(d, col, p, f.target_focus, f.skybox_disabled),
                Some("CAM_FUNC_KEEP3") => self.keep_on3(d, col, p, f),
                Some("CAM_FUNC_KEEP0") => self.keep_on0(d, col, f.target_focus),
                Some("CAM_FUNC_FIXD1") => self.fixed1(d, col, p),
                Some("CAM_FUNC_FIXD2") => self.fixed2(d, col, p),
                Some("CAM_FUNC_FIXD3") => self.fixed3(d, col),
                Some("CAM_FUNC_FIXD4") => self.fixed4(d, col, p),
                Some("CAM_FUNC_DATA4") => self.data4(d, col, p, f.shelves.map(|s| s.0)),
                Some("CAM_FUNC_UNIQ0") => self.unique0(d, col, p, &f.input),
                Some("CAM_FUNC_UNIQ2") => self.unique2(d, col, p),
                Some("CAM_FUNC_UNIQ3") => self.unique3(d, col, p, &f.input),
                Some("CAM_FUNC_UNIQ6") => self.unique6(d, p),
                Some("CAM_FUNC_UNIQ7") => self.unique7(d, col),
                Some("CAM_FUNC_SPEC9") => self.special9(d, col, p, f.door, frames, &f.input),
                Some("CAM_FUNC_KEEP4") => self.keep_on4(d, col, p, f),
                Some("CAM_FUNC_DEMO3") => self.demo3(d, col, p, frames, &f.input),
                Some("CAM_FUNC_SUBJ4") => {
                    self.subj4(d, col, p);
                }
                Some("CAM_FUNC_SUBJ3") => {
                    self.subj3(d, col, p, f.skybox_disabled);
                }
                Some("CAM_FUNC_DEMO1") => self.demo1(d, p),
                Some("CAM_FUNC_UNIQ9") => self.unique9(d, f, op, letterbox),
                Some("CAM_FUNC_DEMO9") => self.demo9(d, f, op),
                Some("CAM_FUNC_DEMO5") => self.demo5(d, f, op, rand, letterbox),
                Some("CAM_FUNC_DEMO6") => self.demo6(f),
                Some("CAM_FUNC_JUMP1") => self.jump1(d, col, p),
                Some("CAM_FUNC_JUMP2") => self.jump2(d, col, p),
                Some("CAM_FUNC_JUMP3") => self.jump3(d, col, p),
                Some("CAM_FUNC_UNIQ1") => self.unique1(d, col, p, f.player_waist),
                Some("CAM_FUNC_BATT1") => self.battle1(d, col, p, f),
                Some("CAM_FUNC_BATT4") => self.battle4(d, p),
                Some("CAM_FUNC_NORM3") => self.normal3(d, col, p, frames),
                Some("CAM_FUNC_NORM2") => self.normal2(d, col, p, f.skybox_disabled),
                Some("CAM_FUNC_PARA3") => self.parallel3(d),
                Some("CAM_FUNC_SPEC6") => self.special6(d, col),
                Some("CAM_FUNC_SPEC0") => self.special0(d, f.target.as_ref()),
                Some("CAM_FUNC_SPEC4") => self.special4(col, f.target.as_ref()),
                Some("CAM_FUNC_SPEC7") => self.special7(p),
                Some("CAM_FUNC_SPEC5") => self.special5(d, col, p, f.target.as_ref(), rand),
                _ => self.normal1(d, col, p, (CAM_SET_NORMAL0, CAM_MODE_NORMAL), frames, f.health, rand),
            }
        } else if self.has_player {
            let e = diff_to_sph_geo(self.at, self.eye);
            self.calc_at_default(d, &e, 0.0, false, p);
        }

        if self.status == CAM_STAT_ACTIVE {
            // (gameMode is GAMEMODE_NORMAL.) After a Camera_Init, the main camera's first three
            // updates hold the interface at 0x3200; a running transition holds it at 0xF200 and
            // a cutscene at 0x3200.
            if g.scene_init_letterbox_timer != 0 && self.cam_id == CAM_ID_MAIN {
                g.scene_init_letterbox_timer -= 1;
                self.interface_flags = 0x3200;
            } else if f.transitioning {
                self.interface_flags = 0xF200u16 as i16;
            } else if f.cs_active {
                self.interface_flags = 0x3200;
            }
            self.update_interface(letterbox);
        }
        if self.status == CAM_STAT_UNK3 {
            return;
        }

        // Quake_Update, with this camera's eye and at as its mode function left them, and the
        // view (View_LookAt) shaken by the quakes on it, unless the setting is TURN_AROUND.
        // (Hyrule Field's View_SetScale isn't modelled.)
        let mut cams = f.cameras;
        if let Some(c) = usize::try_from(self.cam_id).ok().and_then(|i| cams.get_mut(i)) {
            *c = Some((self.eye, self.at));
        }
        let mut cam_shake = crate::quake::ShakeInfo::default();
        let num_quakes_applied = quake.quake_update(self.cam_id, &cams, rand, &mut cam_shake);
        let angle;
        let view_up;
        if num_quakes_applied != 0 && self.setting != CAM_SET_TURN_AROUND {
            let view_at = self.at + cam_shake.at_offset;
            let view_eye = self.eye + cam_shake.eye_offset;
            angle = diff_to_sph_geo(view_eye, view_at);
            view_up = calc_up(angle.pitch.wrapping_add(cam_shake.up_pitch_offset), angle.yaw.wrapping_add(cam_shake.up_yaw_offset), self.roll);
            self.view_offset = cam_shake.eye_offset;
            self.view_fov_offset = cam_binang_to_deg(cam_shake.fov_offset);
        } else {
            angle = diff_to_sph_geo(self.eye, self.at);
            view_up = calc_up(angle.pitch, angle.yaw, self.roll);
        }
        // CAM_VIEW_UP (Play_SetCameraAtEyeUp): the up set takes the view's place, once.
        if self.param_flags & CAM_VIEW_UP != 0 {
            self.param_flags &= !CAM_VIEW_UP;
        } else {
            self.up = view_up;
        }
        self.quake_offset = cam_shake.eye_offset;
        self.update_distortion(g);
        self.cam_dir = [angle.pitch, angle.yaw, 0];
        if !self.update_direction {
            self.input_dir = [angle.pitch, angle.yaw, 0];
        }
        // The debug ROM's D-Right ends a camera with a timer (a one-point cutscene's).
        if self.timer != -1 && f.input.press.held(eng_input::pad::BTN_DRIGHT) {
            self.timer = 0;
        }
    }

    /// `Camera_Update`'s part for a camera with a player (`camera->player != NULL`): his speed
    /// and floor, and the floor's bg camera.
    fn update_player(&mut self, d: &CameraData, f: &CamFrame, quake: &mut crate::quake::QuakeStatics, rand: &mut crate::play::Rand) {
        let (col, p) = (f.col, &f.player);
        let cur = p.pos;
        self.xz_speed = dist_xz(cur, self.player_pos);
        // func_8002DCE4: 8 riding, 0.6 of R_RUN_SPEED_LIMIT / 100 swimming, else all of it.
        let speed_limit = if p.state1 & PLAYER_STATE1_23 != 0 {
            8.0
        } else if p.state1 & PLAYER_STATE1_27 != 0 {
            p.run_speed_limit as f32 / 100.0 * 0.6
        } else {
            p.run_speed_limit as f32 / 100.0
        };
        self.speed_ratio = clamp_max_dist(self.xz_speed / (speed_limit * d.oreg_s(8)), 1.0);
        self.player_pos_delta = cur - self.player_pos;
        let pos = cur + Vec3::Y * p.height();
        // BgCheck_EntityRaycastDown5.
        let (ground, poly) = col.entity_raycast_down(pos);
        if ground != bgcheck::BGCHECK_Y_MIN {
            self.oob_timer = 0;
            self.floor_norm = poly.map(|id| col.poly_normal(id)).unwrap_or(Vec3::Y);
            self.player_ground_y = ground;
            self.player_floor_poly = poly;
        } else {
            self.oob_timer += 1;
            self.floor_norm = Vec3::Y;
        }
        self.player_pos = cur;
        self.player_rot_y = p.shape_yaw;

        if self.oob_timer < 200 {
            if self.status == CAM_STAT_ACTIVE {
                self.update_water(d, f, quake, rand);
                self.update_hot_room(f);
            }
            if self.state_flags & 4 == 0 {
                self.next_bg_cam_index = -1;
            }
            // The floor's bg camera: not while Player swims (CAM_STATE_PLAYER_IN_WATER) unless
            // in the iron boots, nor while he dives.
            if self.state_flags & 1 != 0
                && self.state_flags & 4 != 0
                && self.state_flags & 0x400 == 0
                && (self.state_flags & CAM_STATE_PLAYER_IN_WATER == 0 || p.iron_boots)
                && self.state_flags & CAM_STATE_PLAYER_DIVING == 0
                && ground != bgcheck::BGCHECK_Y_MIN
                && let Some(id) = poly
            {
                // Camera_GetBgCamIndex: -1 when the index's setting is CAM_SET_NONE. Only a
                // scene floor's index is taken (a DynaPoly's names its own actor's list).
                use crate::surface::SurfaceType;
                let idx = col.bg_cam_index(id) as i32;
                if id.is_scene() && bg_cam_setting(col, idx) != CAM_SET_NONE {
                    self.next_bg_cam_index = idx as i16;
                }
            }
            // (Not while Link browses a shop in a place that has no cameras for it.)
            if self.next_bg_cam_index != -1 && f.shelves.is_none_or(|s| s.1) && (cur.y - ground).abs() < 2.0 && (self.state_flags & CAM_STATE_PLAYER_IN_WATER == 0 || p.iron_boots) {
                let next = self.next_bg_cam_index as i32;
                self.change_bg_cam_index(d, col, next);
                self.next_bg_cam_index = -1;
            }
        }
    }

    /// `Camera_UpdateInterface(sCameraInterfaceField)`: `flags & 0x7000` picks the letterbox's
    /// size (`sCameraLetterboxSize`), `0x8000` sets it at once, all of `0xF000` set leaves it
    /// alone; `flags & 0x0F00` is the interface's alpha type (0 is 50), all set leaves it alone,
    /// and a new one is `Interface_ChangeHudVisibilityMode`'s (`interface_alpha_change`).
    fn update_interface(&mut self, letterbox: &mut Letterbox) {
        self.update_interface_flags(self.interface_flags as u16, letterbox);
    }

    /// `Camera_UpdateInterface(flags)` with flags other than `sCameraInterfaceField`
    /// (`Camera_Unique9`'s keyframes' `0xCX`).
    fn update_interface_flags(&mut self, flags: u16, letterbox: &mut Letterbox) {
        if flags & 0xF000 != 0xF000 {
            let size = match flags & 0x7000 {
                0x1000 => 26,
                0x2000 => 27,
                0x3000 => 32,
                _ => 0,
            };
            if flags & 0x8000 != 0 {
                letterbox.set_size(size);
            } else {
                letterbox.set_size_target(size);
            }
        }
        if flags & 0x0F00 != 0x0F00 {
            let mut interface_alpha = (flags & 0x0F00) >> 8;
            if interface_alpha == 0 {
                interface_alpha = 0x32;
            }
            if interface_alpha != self.interface_alpha {
                self.interface_alpha = interface_alpha;
                self.interface_alpha_change = Some(interface_alpha);
            }
        }
    }

    // ---- bgcheck ----------------------------------------------------------------------

    /// `Camera_BGCheckInfo`: returns 0 when nothing is between `from` and `to.pos`.
    fn bg_check_info(col: &CollisionContext, from: Vec3, to: &mut ColChk) -> i32 {
        let mut off = diff_to_sph_geo(from, to.pos);
        off.r += 8.0;
        let to_point = sph_geo_add(from, off);
        // BgCheck_CameraLineTest1(.., chkWall 1, chkFloor 1, chkCeil 1, chkOneFace -1, ..): dyna included.
        let bcc = bgcheck::CHECK_WALL | bgcheck::CHECK_FLOOR | bgcheck::CHECK_CEILING | bgcheck::CHECK_ONE_FACE | bgcheck::CHECK_DYNA;
        let new_pos;
        match col.check_line(bgcheck::IGNORE_CAMERA, bgcheck::IGNORE_NONE, from, to_point, 1.0, bcc) {
            Some((hit, poly)) => {
                new_pos = hit;
                to.poly = Some(poly);
            }
            None => {
                let n = -dist_normalize(from, to.pos);
                to.norm = n;
                let mut np = to.pos;
                np.y += 5.0;
                // BgCheck_CameraRaycastDown2.
                let (fy, fpoly) = col.raycast_down(np, bgcheck::IGNORE_CAMERA, bgcheck::DOWN_CHECK_WALLS | bgcheck::DOWN_CHECK_FLOORS, 1.0);
                if to.pos.y - fy > 5.0 || fpoly.is_none() {
                    to.pos += n;
                    return 0;
                }
                to.poly = fpoly;
                np.y = fy + 1.0;
                new_pos = np;
            }
        }
        to.norm = to.poly.map(|id| col.poly_normal(id)).unwrap_or(Vec3::Y);
        to.pos = to.norm + new_pos;
        BGCHECK_SCENE + 1
    }

    /// `func_80043F94`: `Camera_BGCheckInfo` for the scenes with the skybox disabled, where a
    /// wall the line meets (a poly no flatter than a floor's 0.5, no steeper a ceiling's -0.8)
    /// sets the point down where the line crosses Player's floor's plane, if it does, else just
    /// short of the old point. Returns 0 when nothing is between `from` and `to.pos`.
    fn func_80043f94(&self, col: &CollisionContext, from: Vec3, to: &mut ColChk) -> i32 {
        let mut from_to_geo = diff_to_sph_geo(from, to.pos);
        from_to_geo.r += 8.0;
        let to_pos = sph_geo_add(from, from_to_geo);
        let bcc = bgcheck::CHECK_WALL | bgcheck::CHECK_FLOOR | bgcheck::CHECK_CEILING | bgcheck::CHECK_ONE_FACE | bgcheck::CHECK_DYNA;
        let mut to_new_pos;
        match col.check_line(bgcheck::IGNORE_CAMERA, bgcheck::IGNORE_NONE, from, to_pos, 1.0, bcc) {
            Some((hit, poly)) => {
                to_new_pos = hit;
                to.poly = Some(poly);
            }
            None => {
                let n = -dist_normalize(from, to.pos);
                to.norm = n;
                to_new_pos = to.pos;
                to_new_pos.y += 5.0;
                // BgCheck_CameraRaycastDown2.
                let (floor_y, floor_poly) = col.raycast_down(to_new_pos, bgcheck::IGNORE_CAMERA, bgcheck::DOWN_CHECK_WALLS | bgcheck::DOWN_CHECK_FLOORS, 1.0);
                if to.pos.y - floor_y > 5.0 || floor_poly.is_none() {
                    // Not on the ground or below it.
                    to.pos += n;
                    return 0;
                }
                // Touching the ground: 1 above it.
                to.poly = floor_poly;
                to_new_pos.y = floor_y + 1.0;
            }
        }
        to.norm = to.poly.map(|id| col.poly_normal(id)).unwrap_or(Vec3::Y);
        if to.norm.y > 0.5 || to.norm.y < -0.8 {
            to.pos = to.norm + to_new_pos;
        } else if let Some(fp) = self.player_floor_poly {
            let floor = col.poly(fp);
            let n = col.poly_normal(fp);
            let (crosses, at) = eng_collision::math3d::line_seg_vs_plane(n.x, n.y, n.z, floor.dist as f32, from, to_pos, true);
            if crosses {
                // The line from -> to touches the poly Player is on.
                to.norm = n;
                to.poly = Some(fp);
                to.pos = to.norm + at;
            } else {
                let n = -dist_normalize(from, to.pos);
                to.norm = n;
                to.pos += n;
                return 0;
            }
        }
        1
    }

    /// `Camera_BGCheck`.
    pub fn bg_check(col: &CollisionContext, from: Vec3, to: &mut Vec3) -> bool {
        let mut c = ColChk { pos: *to, ..Default::default() };
        let r = Self::bg_check_info(col, from, &mut c);
        *to = c.pos;
        r != 0
    }

    /// `Camera_GetFloorYLayer`.
    fn floor_y_layer(&self, col: &CollisionContext, pos: &mut Vec3) -> f32 {
        let mut floor_y = bgcheck::BGCHECK_Y_MIN;
        for _ in 0..3 {
            let (fy, poly) = col.raycast_down(*pos, bgcheck::IGNORE_CAMERA, bgcheck::DOWN_CHECK_WALLS | bgcheck::DOWN_CHECK_FLOORS, 1.0);
            floor_y = fy;
            let Some(poly) = poly.filter(|_| fy != bgcheck::BGCHECK_Y_MIN) else {
                floor_y = bgcheck::BGCHECK_Y_MIN;
                break;
            };
            if self.player_ground_y < fy && !(col.poly_normal(poly).y > 0.5) {
                floor_y = bgcheck::BGCHECK_Y_MIN;
                break;
            } else if col.floor_type(poly) == 1 {
                // FLOOR_TYPE_1: not solid for the camera, look below.
                pos.y = fy - 10.0;
                continue;
            } else {
                break;
            }
        }
        floor_y
    }

    /// `Camera_BGCheckCorner` (`func_800427B4` → `Math3D_PlaneVsLineSegClosestPoint`).
    fn bg_check_corner(col: &CollisionContext, a: Vec3, b: Vec3, ca: &ColChk, cb: &ColChk) -> Vec3 {
        let plane = |c: &ColChk| c.poly.map(|id| (col.poly_normal(id), col.poly(id).dist as f32));
        if let (Some((na, da)), Some((nb, db))) = (plane(ca), plane(cb))
            && let Some((point, dir)) = plane_vs_plane_line(na, da, nb, db)
            && let Some(p) = line_vs_line_closest(point, dir * 100.0 + point, a, b)
        {
            return p;
        }
        ca.pos
    }

    // ---- Camera_Normal1 helpers --------------------------------------------------------

    /// `Camera_GetPitchAdjFromFloorHeightDiffs`.
    fn pitch_adj_from_floor(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, view_yaw: i16, init: bool, frames: u32) -> i16 {
        let (fx, fz) = (sin_s(view_yaw), cos_s(view_yaw));
        let h = p.height();
        let check_y = d.oreg_s(R_CAM_PITCH_FLOOR_CHECK_OFFSET_Y_FAC) * h;
        let mut near_dist = d.oreg_s(R_CAM_PITCH_FLOOR_CHECK_NEAR_DIST_FAC) * h;
        let mut far_dist = d.oreg_s(R_CAM_PITCH_FLOOR_CHECK_FAR_DIST_FAC) * h;
        let player = Vec3::new(self.player_pos.x, self.player_ground_y + check_y, self.player_pos.z);
        let mut near = Vec3::new(player.x + near_dist * fx, player.y, player.z + near_dist * fz);
        if init || frames % 2 == 0 {
            self.far_col_chk.pos = Vec3::new(player.x + far_dist * fx, player.y, player.z + far_dist * fz);
            Self::bg_check_info(col, player, &mut self.far_col_chk);
            if init {
                self.floor_y_near = self.player_ground_y;
                self.floor_y_far = self.player_ground_y;
            }
        } else {
            far_dist = dist_xz(player, self.far_col_chk.pos);
            self.far_col_chk.pos += self.far_col_chk.norm * 5.0;
            let mut far_pos = self.far_col_chk.pos;
            if near_dist > far_dist {
                near_dist = far_dist;
                let y = self.floor_y_layer(col, &mut far_pos);
                self.floor_y_near = y;
                self.floor_y_far = y;
            } else {
                self.floor_y_near = self.floor_y_layer(col, &mut near);
                self.floor_y_far = self.floor_y_layer(col, &mut far_pos);
            }
            self.far_col_chk.pos = far_pos;
            if self.floor_y_near == bgcheck::BGCHECK_Y_MIN {
                self.floor_y_near = self.player_ground_y;
            }
            if self.floor_y_far == bgcheck::BGCHECK_Y_MIN {
                self.floor_y_far = self.floor_y_near;
            }
        }
        let w = d.oreg_s(R_CAM_PITCH_FLOOR_CHECK_NEAR_WEIGHT);
        let near_diff = w * (self.floor_y_near - self.player_ground_y);
        let far_diff = (1.0 - w) * (self.floor_y_far - self.player_ground_y);
        let pn = cam_deg_to_binang(rad_to_deg(f_atan2f(near_diff, near_dist)));
        let pf = cam_deg_to_binang(rad_to_deg(f_atan2f(far_diff, far_dist)));
        pn.wrapping_add(pf)
    }

    /// `Camera_CalcAtDefault`.
    fn calc_at_default(&mut self, d: &CameraData, eye_at_dir: &VecSphGeo, extra_y: f32, calc_slope: bool, p: &PlayerView) {
        let h = p.height();
        let mut target = Vec3::new(0.0, h + extra_y, 0.0);
        if calc_slope {
            target.y -= clamp_max_dist(calc_slope_y_adj(self.floor_norm, self.player_rot_y, eye_at_dir.yaw, d.oreg(9) as f32), h);
        }
        let mut off = self.pos_offset;
        lerp_ceil_vec3(target, &mut off, self.y_offset_update_rate, self.xz_offset_update_rate, 0.1);
        self.pos_offset = off;
        let at_target = self.player_pos + self.pos_offset;
        let mut at = self.at;
        lerp_ceil_vec3(at_target, &mut at, self.at_lerp_step_scale, self.at_lerp_step_scale, 0.2);
        self.at = at;
    }

    /// `Camera_ClampDist`.
    fn clamp_dist(&mut self, d: &CameraData, dist: f32, min: f32, max: f32, timer: i16) -> f32 {
        let o6 = d.oreg(6) as f32;
        let (target, r_target) = if dist < min {
            (min, if timer != 0 { o6 * 0.5 } else { o6 })
        } else if max < dist {
            (max, if timer != 0 { o6 * 0.5 } else { o6 })
        } else {
            (dist, if timer != 0 { o6 } else { 1.0 })
        };
        self.r_update_rate_inv = lerp_ceil_f(r_target, self.r_update_rate_inv, d.oreg_s(25), 0.1);
        lerp_ceil_f(target, self.dist, 1.0 / self.r_update_rate_inv, 0.2)
    }

    /// `Camera_CalcDefaultPitch`.
    fn calc_default_pitch(&self, d: &CameraData, cur: i16, target: i16, slope: i16) -> i16 {
        let abs_cur = (cur as i32).abs() as i16;
        let phi = if slope > 0 { (cos_s(slope) * slope as f32) as i16 } else { slope };
        let target = target.wrapping_sub(phi);
        let step = if ((target as i32).abs() as i16) < abs_cur {
            (1.0 / self.pitch_update_rate_inv) * 3.0
        } else {
            let t = abs_cur as f32 * (1.0 / d.oreg(R_CAM_MAX_PITCH) as f32);
            (1.0 / self.pitch_update_rate_inv) * interpolate_curve(0.8, 1.0 - t)
        };
        lerp_ceil_s(target, cur, step, 0xA)
    }

    /// `Camera_CalcDefaultYaw`.
    fn calc_default_yaw(&self, d: &CameraData, cur: i16, target: i16, arg3: f32, accel: f32) -> i16 {
        let ang_delta = target.wrapping_sub(cur.wrapping_sub(0x7FFF));
        let speed_t = if self.xz_speed > 0.001 {
            // COLPOLY_GET_NORMAL((s16)(angDelta - 0x7FFF)).
            ang_delta.wrapping_sub(0x7FFF) as f32 * (1.0 / 32767.0)
        } else {
            d.oreg_s(48)
        };
        let upd = interpolate_curve(arg3, speed_t);
        let velocity = (upd + (1.0 - upd) * accel).max(0.0);
        let vel_factor = interpolate_curve(0.5, self.speed_ratio);
        let rate = 1.0 / self.yaw_update_rate_inv;
        cur.wrapping_add((ang_delta as f32 * velocity * vel_factor * rate) as i32 as i16)
    }

    /// `func_80045508`: what lies between `at` and `eyeNext`.
    fn col_between(&mut self, col: &CollisionContext, diff: &VecSphGeo, check_eye: bool) -> i32 {
        // The C passes the static CamColChks, so fields a check doesn't write carry over.
        let mut eye_chk = self.at_eye_col_chk;
        eye_chk.pos = self.eye_next;
        let mut at_chk = self.eye_at_col_chk;
        let mut ret = 0;
        let at_eye_bg = Self::bg_check_info(col, self.at, &mut eye_chk);
        if at_eye_bg != 0 {
            at_chk.pos = self.at;
            eye_chk.sph_norm = vec3_to_sph_geo(eye_chk.norm);
            if eye_chk.sph_norm.pitch >= 0x2EE1 {
                eye_chk.sph_norm.yaw = diff.yaw;
            }
            let eye_at_bg = Self::bg_check_info(col, self.eye_next, &mut at_chk);
            let early = if eye_at_bg == 0 {
                if check_eye {
                    at_chk.pos = self.at;
                    let eye = self.eye;
                    if Self::bg_check_info(col, eye, &mut at_chk) == 0 || eye_chk.poly == at_chk.poly { Some(3) } else { None }
                } else {
                    Some(3)
                }
            } else if eye_chk.poly == at_chk.poly {
                Some(3)
            } else {
                None
            };
            if let Some(r) = early {
                self.at_eye_col_chk = eye_chk;
                self.eye_at_col_chk = at_chk;
                return r;
            }
            at_chk.sph_norm = vec3_to_sph_geo(at_chk.norm);
            if at_chk.sph_norm.pitch >= 0x2EE1 {
                at_chk.sph_norm.yaw = diff.yaw.wrapping_sub(0x7FFF);
            }
            ret = if at_eye_bg != eye_at_bg {
                3
            } else {
                let c = math3d_cos(eye_chk.norm, at_chk.norm);
                if c < -0.5 {
                    6
                } else if c > 0.5 {
                    3
                } else {
                    2
                }
            };
        }
        self.at_eye_col_chk = eye_chk;
        self.eye_at_col_chk = at_chk;
        ret
    }

    /// `func_80046E20` with `Camera_Normal1`'s `SwingAnimation`.
    fn swing(&mut self, d: &CameraData, col: &CollisionContext, adj: &VecSphGeo, min_dist: f32, arg3: f32, arg4: &mut f32) {
        let mut anim = self.rw.swing;
        self.swing_anim(d, col, adj, min_dist, arg3, arg4, &mut anim);
        self.rw.swing = anim;
    }

    /// `func_80046E20`: slide the eye round walls between it and `at`, with a mode function's
    /// `SwingAnimation`.
    #[allow(clippy::too_many_arguments)]
    fn swing_anim(&mut self, d: &CameraData, col: &CollisionContext, adj: &VecSphGeo, min_dist: f32, arg3: f32, arg4: &mut f32, anim: &mut Swing) {
        let kind = self.col_between(col, adj, anim.unk_18 == 0);
        let mut fallthrough = false;
        match kind {
            1 | 2 => {
                let (ae, ea) = (self.at_eye_col_chk, self.eye_at_col_chk);
                anim.collision_close_point = Self::bg_check_corner(col, self.at, self.eye_next, &ae, &ea);
                let peek = anim.collision_close_point + (ae.norm + ea.norm);
                let t = (self.at - ae.pos).length();
                *arg4 = if t > min_dist { 1.0 } else { t / min_dist };
                anim.swing_update_rate = d.oreg_s(10);
                anim.unk_18 = 1;
                anim.at_eye_poly = ea.poly;
                let mut ne = diff_to_sph_geo(self.at, peek);
                ne.r = adj.r;
                self.eye = sph_geo_add(self.at, ne);
                self.new_eye_col_chk.pos = self.eye;
                let mut nc = self.new_eye_col_chk;
                let hit = Self::bg_check_info(col, self.at, &mut nc);
                self.new_eye_col_chk = nc;
                if hit == 0 {
                    ne.yaw = ne.yaw.wrapping_add(adj.yaw.wrapping_sub(ne.yaw) >> 1);
                    ne.pitch = ne.pitch.wrapping_add(adj.pitch.wrapping_sub(ne.pitch) >> 1);
                    self.eye = sph_geo_add(self.at, ne);
                    if ae.sph_norm.pitch < 0x2AA8 {
                        anim.unk_16 = ne.yaw;
                        anim.unk_14 = ne.pitch;
                    } else {
                        anim.unk_16 = adj.yaw;
                        anim.unk_14 = adj.pitch;
                    }
                    let peek = anim.collision_close_point - (ae.norm + ea.norm);
                    let mut ne = diff_to_sph_geo(self.at, peek);
                    ne.r = adj.r;
                    self.eye_next = sph_geo_add(self.at, ne);
                } else {
                    self.eye = self.new_eye_col_chk.pos;
                    self.at_eye_col_chk = self.new_eye_col_chk;
                    fallthrough = true;
                }
            }
            3 | 6 => fallthrough = true,
            _ => {
                if anim.unk_18 != 0 {
                    anim.swing_update_rate_timer = d.oreg(52);
                    self.eye_next = self.eye;
                    anim.unk_18 = 0;
                }
                anim.swing_update_rate = arg3;
                anim.at_eye_poly = None;
                self.eye = self.at_eye_col_chk.pos + self.at_eye_col_chk.norm;
            }
        }
        if fallthrough {
            if anim.unk_18 != 0 {
                anim.swing_update_rate_timer = d.oreg(52);
                anim.unk_18 = 0;
                self.eye_next = self.eye;
            }
            let ae = self.at_eye_col_chk;
            let t = (self.at - ae.pos).length();
            *arg4 = if t > min_dist { 1.0 } else { t / min_dist };
            anim.swing_update_rate = *arg4 * arg3;
            self.eye = ae.pos + ae.norm * 1.0;
            anim.at_eye_poly = None;
            if t < d.oreg(21) as f32 {
                let s = VecSphGeo {
                    yaw: adj.yaw,
                    pitch: (sin_s(ae.sph_norm.pitch.wrapping_add(0x3FFF)) * 16380.0) as i16,
                    r: (d.oreg(21) as f32 - t) * d.oreg_s(22),
                };
                self.eye = sph_geo_add(self.eye, s);
            }
        }
    }

    /// `Camera_Normal1`, reading the values of `data_mode` (a setting and a mode).
    #[allow(clippy::too_many_arguments)]
    fn normal1(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, data_mode: (i16, i16), frames: u32, health: i16, rand: &mut crate::play::Rand) {
        let rate = 0.1f32;
        let player_height = p.height();
        // RELOAD_PARAMS: animState 0, 10 or 20.
        if matches!(self.anim_state, 0 | 10 | 20) {
            let v: [f32; 10] = std::array::from_fn(|i| d.value(data_mode, i) as f32);
            let y_normal = 1.0 + d.oreg_s(R_CAM_YOFFSET_NORM) - d.oreg_s(R_CAM_YOFFSET_NORM) * (68.0 / player_height);
            let sp94 = y_normal * (player_height * 0.01);
            self.ro = Norm1Ro {
                y_offset: v[0] * sp94,
                dist_min: v[1] * sp94,
                dist_max: v[2] * sp94,
                pitch_target: cam_deg_to_binang(v[3]),
                unk_0c: v[4],
                unk_10: v[5],
                unk_14: v[6] * 0.01,
                fov_target: v[7],
                at_lerp_scale_max: v[8] * 0.01,
                interface_flags: d.value(data_mode, 9),
            };
        }
        let ro = self.ro;
        self.interface_flags = ro.interface_flags;
        let at_eye_geo = diff_to_sph_geo(self.at, self.eye);
        let at_eye_next_geo = diff_to_sph_geo(self.at, self.eye_next);

        if matches!(self.anim_state, 20 | 0 | 10 | 25) {
            if self.anim_state == 20 {
                self.yaw_update_rate_inv = d.oreg(27) as f32;
                self.pitch_update_rate_inv = d.oreg(27) as f32;
            }
            let rw = &mut self.rw;
            rw.swing.at_eye_poly = None;
            rw.slope_pitch_adj = 0;
            rw.unk_28 = 0xA;
            rw.swing.unk_16 = 0;
            rw.swing.unk_14 = 0;
            rw.swing.unk_18 = 0;
            rw.swing.swing_update_rate = ro.unk_0c;
            rw.y_offset = self.player_pos.y;
            rw.unk_20 = self.xz_speed;
            rw.swing.swing_update_rate_timer = 0;
            rw.swing_yaw_target = at_eye_geo.yaw;
            rw.start_swing_timer = d.oreg(50) + d.oreg(51);
        }
        self.anim_state = 1;
        self.update_direction = true;

        if self.rw.unk_28 != 0 {
            self.rw.unk_28 -= 1;
        }
        if self.xz_speed > 0.001 {
            self.rw.start_swing_timer = d.oreg(50) + d.oreg(51);
        } else if self.rw.start_swing_timer > 0 {
            if self.rw.start_swing_timer > d.oreg(50) {
                let a = self.player_rot_y.wrapping_sub(0x7FFF).wrapping_sub(at_eye_geo.yaw);
                self.rw.swing_yaw_target = at_eye_geo.yaw.wrapping_add(a / self.rw.start_swing_timer);
            }
            self.rw.start_swing_timer -= 1;
        }

        let spa0 = self.speed_ratio * d.oreg_s(25);
        let mut sp9c = self.speed_ratio * d.oreg_s(26);
        let mut sp98 = if self.rw.swing.unk_18 != 0 { d.oreg_s(25) } else { spa0 };
        let mut sp94 = (self.xz_speed - self.rw.unk_20) * 0.333333;
        if sp94 > 1.0 {
            sp94 = 1.0;
        }
        // As shipped: `if (sp94 > -1.0f) sp94 = -1.0f;`, so sp94 is at most -1.
        if sp94 > -1.0 {
            sp94 = -1.0;
        }
        self.rw.unk_20 = self.xz_speed;

        let pitch_default = d.oreg(R_CAM_PITCH_UPDATE_RATE_INV) as f32;
        if self.rw.swing.swing_update_rate_timer != 0 {
            let t = self.rw.swing.swing_update_rate_timer as f32 * 2.0;
            self.yaw_update_rate_inv = lerp_ceil_f(self.rw.swing.swing_update_rate + t, self.yaw_update_rate_inv, sp98, rate);
            self.pitch_update_rate_inv = lerp_ceil_f(pitch_default + t, self.pitch_update_rate_inv, sp9c, rate);
            self.rw.swing.swing_update_rate_timer -= 1;
        } else {
            let s = self.rw.swing.swing_update_rate;
            self.yaw_update_rate_inv = lerp_ceil_f(s - (d.oreg(49) as f32 * 0.01) * s * sp94, self.yaw_update_rate_inv, sp98, rate);
            self.pitch_update_rate_inv = lerp_ceil_f(pitch_default, self.pitch_update_rate_inv, sp9c, rate);
        }
        self.pitch_update_rate_inv = lerp_ceil_f(pitch_default, self.pitch_update_rate_inv, sp9c, rate);
        self.xz_offset_update_rate = lerp_ceil_f(d.oreg_s(2), self.xz_offset_update_rate, spa0, rate);
        self.y_offset_update_rate = lerp_ceil_f(d.oreg_s(3), self.y_offset_update_rate, sp9c, rate);
        // As shipped: the fov rate lerps from yOffsetUpdateRate.
        self.fov_update_rate = lerp_ceil_f(d.oreg_s(4), self.y_offset_update_rate, self.speed_ratio * 0.05, rate);

        if ro.interface_flags & 1 != 0 {
            let t = self.pitch_adj_from_floor(d, col, p, at_eye_geo.yaw.wrapping_sub(0x7FFF), false, frames);
            sp9c = ((1.0 / ro.unk_10) * 0.5) * (1.0 - self.speed_ratio);
            self.rw.slope_pitch_adj = lerp_ceil_s(t, self.rw.slope_pitch_adj, ((1.0 / ro.unk_10) * 0.5) + sp9c, 0xF);
        } else {
            self.rw.slope_pitch_adj = 0;
            if self.player_ground_y == self.player_pos.y {
                self.rw.y_offset = self.player_pos.y;
            }
        }

        let y_off = if self.rw.swing.unk_18 != 0 && ro.y_offset > -40.0 {
            let s = sin_s(self.rw.swing.unk_14);
            -40.0 * s + ro.y_offset * (1.0 - s)
        } else {
            ro.y_offset
        };
        // NORMAL1_FLAG_7. (NORMAL1_FLAG_5, func_80045B08, is in no setting's data.)
        if ro.interface_flags & 0x80 != 0 {
            let y_target = self.rw.y_offset;
            self.func_800458d4(d, p, &at_eye_next_geo, y_off, y_target, ro.interface_flags & 1 != 0);
        } else {
            self.calc_at_default(d, &at_eye_next_geo, y_off, ro.interface_flags & 1 != 0, p);
        }

        let mut adj = diff_to_sph_geo(self.at, self.eye_next);
        self.dist = self.clamp_dist(d, adj.r, ro.dist_min, ro.dist_max, self.rw.unk_28);
        adj.r = self.dist;

        if self.rw.start_swing_timer <= 0 {
            adj.pitch = at_eye_next_geo.pitch;
            adj.yaw = lerp_ceil_s(self.rw.swing_yaw_target, at_eye_next_geo.yaw, 1.0 / self.yaw_update_rate_inv, 0xA);
        } else if self.rw.swing.unk_18 != 0 {
            adj.yaw = lerp_ceil_s(self.rw.swing.unk_16, at_eye_next_geo.yaw, 1.0 / self.yaw_update_rate_inv, 0xA);
            adj.pitch = lerp_ceil_s(self.rw.swing.unk_14, at_eye_next_geo.pitch, 1.0 / self.yaw_update_rate_inv, 0xA);
        } else {
            // Rotate yaw to follow Player.
            adj.yaw = self.calc_default_yaw(d, at_eye_next_geo.yaw, self.player_rot_y, ro.unk_14, sp94);
            adj.pitch = self.calc_default_pitch(d, at_eye_next_geo.pitch, ro.pitch_target, self.rw.slope_pitch_adj);
        }
        // 79.65 to -85 degrees.
        adj.pitch = adj.pitch.clamp(-0x3C8C, 0x38A4);

        self.eye_next = sph_geo_add(self.at, adj);
        // CAM_STAT_ACTIVE and not interfaceFlags & 0x10.
        if ro.interface_flags & 0x10 == 0 {
            self.rw.swing_yaw_target = self.player_rot_y.wrapping_sub(0x7FFF);
            if self.rw.start_swing_timer > 0 {
                let (min, u0c) = (ro.dist_min, ro.unk_0c);
                self.swing(d, col, &adj, min, u0c, &mut sp98);
            } else {
                let mut sp88 = self.eye_next;
                self.rw.swing.swing_update_rate = ro.unk_0c * 2.0;
                self.yaw_update_rate_inv = ro.unk_0c * 2.0;
                if Self::bg_check(col, self.at, &mut sp88) {
                    self.rw.swing_yaw_target = at_eye_next_geo.yaw;
                    self.rw.start_swing_timer = -1;
                } else {
                    self.eye = self.eye_next;
                }
                self.rw.swing.unk_18 = 0;
            }
            if self.rw.swing.unk_18 != 0 {
                let target = self.input_dir[1].wrapping_add(self.rw.swing.unk_16.wrapping_sub(0x7FFF).wrapping_sub(self.input_dir[1]));
                self.input_dir[1] = lerp_ceil_s(target, self.input_dir[1], 1.0 - 0.99 * sp98, 0xA);
            }
            if ro.interface_flags & 4 != 0 {
                self.input_dir = [at_eye_geo.pitch.wrapping_neg(), at_eye_geo.yaw.wrapping_sub(0x7FFF), 0];
            } else {
                let e = diff_to_sph_geo(self.eye, self.at);
                self.input_dir = [e.pitch, e.yaw, 0];
            }
            // Crit wiggle.
            if health <= 16 && frames % 256 == 0 {
                let wiggle_adj = (rand.zero_one() * 10000.0) as i32 as i16;
                self.input_dir[1] = wiggle_adj.wrapping_add(self.input_dir[1]);
            }
        } else {
            self.rw.swing.swing_update_rate = ro.unk_0c;
            self.rw.swing.unk_18 = 0;
            self.update_direction = false;
            self.eye = self.eye_next;
        }

        let scale = if health <= 16 { 0.8 } else { 1.0 };
        self.fov = lerp_ceil_f(ro.fov_target * scale, self.fov, self.fov_update_rate, 1.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, ro.at_lerp_scale_max);
    }

    /// `Camera_Normal2` (`CAM_SET_TOWER_CLIMB`'s normal and jump modes: the climbs round a tower,
    /// Kokiri Forest's and Zora's Domain's): the eye kept within `unk_1C` (or the bg camera's own
    /// yaw) of the line from the bg camera's point through the at.
    fn normal2(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, skybox_disabled: bool) {
        let player_height = p.height();
        let y_normal = Self::y_normal(d, player_height);
        if matches!(self.anim_state, 0 | 10 | 20) {
            let k = self.cur();
            let v = |i: usize| d.value(k, i) as f32;
            self.norm2_ro = Norm2Ro {
                unk_00: v(0) * 0.01 * player_height * y_normal,
                unk_04: v(1) * 0.01 * player_height * y_normal,
                unk_08: v(2) * 0.01 * player_height * y_normal,
                unk_1c: cam_deg_to_binang(v(3)),
                unk_0c: v(4),
                unk_14: v(6),
                unk_18: v(7) * 0.01,
                interface_field: d.value(k, 8),
            };
        }
        let ro = self.norm2_ro;
        let flags = ro.interface_field;
        self.interface_flags = flags;
        if matches!(self.anim_state, 0 | 10 | 20 | 25) {
            let bg = self.bg_cam_data(col);
            let rw = &mut self.norm2_rw;
            rw.unk_00 = bg.pos_f();
            rw.unk_20 = bg.rot[0];
            rw.unk_22 = bg.rot[1];
            rw.unk_24 = self.player_pos.y;
            rw.unk_1c = match bg.fov {
                -1 => ro.unk_14,
                fov if fov > 360 => fov as f32 * 0.01,
                fov => fov as f32,
            };
            rw.unk_28 = if bg.flags == -1 { 0 } else { bg.flags };
            // NORMAL2_FLAG_2.
            if flags & 4 != 0 {
                rw.unk_0c = sph_geo_to_vec3(VecSphGeo { r: 100.0, pitch: rw.unk_20, yaw: rw.unk_22.wrapping_add(0x3FFF) });
            }
            self.anim_state = 1;
            self.yaw_update_rate_inv = 50.0;
        } else if self.player_ground_y == self.player_pos.y {
            self.norm2_rw.unk_24 = self.player_pos.y;
        }
        let at_to_eye_dir = diff_to_sph_geo(self.at, self.eye);
        let at_to_eye_next_dir = diff_to_sph_geo(self.at, self.eye_next);

        self.speed_ratio *= 0.5;
        let spa4 = d.oreg_s(25) * self.speed_ratio;
        let spa0 = d.oreg_s(26) * self.speed_ratio;
        self.yaw_update_rate_inv = lerp_ceil_f(ro.unk_0c, self.yaw_update_rate_inv * self.speed_ratio, d.oreg_s(25), 0.1);
        self.pitch_update_rate_inv = lerp_ceil_f(d.oreg(R_CAM_PITCH_UPDATE_RATE_INV) as f32, self.pitch_update_rate_inv, spa0, 0.1);
        self.xz_offset_update_rate = lerp_ceil_f(d.oreg_s(2), self.xz_offset_update_rate, spa4, 0.1);
        self.y_offset_update_rate = lerp_ceil_f(d.oreg_s(3), self.y_offset_update_rate, spa0, 0.1);
        // As shipped: the fov rate lerps from yOffsetUpdateRate.
        self.fov_update_rate = lerp_ceil_f(d.oreg_s(4), self.y_offset_update_rate, self.speed_ratio * 0.05, 0.1);

        // NORMAL2_FLAG_7.
        if flags & 0x80 == 0 {
            self.calc_at_default(d, &at_to_eye_next_dir, ro.unk_00, flags & 1 != 0, p);
        } else {
            let y_target = self.norm2_rw.unk_24;
            self.func_800458d4(d, p, &at_to_eye_next_dir, ro.unk_00, y_target, flags & 1 != 0);
        }

        let rw = &mut self.norm2_rw;
        if flags & 4 != 0 {
            rw.unk_00.x = self.player_pos.x + rw.unk_0c.x;
            rw.unk_00.z = self.player_pos.z + rw.unk_0c.z;
        }
        rw.unk_00.y = self.player_pos.y;
        let rw = *rw;
        let sp88 = diff_to_sph_geo(rw.unk_00, self.at);
        let sp90 = diff_to_sph_geo(self.at, self.eye_next);

        let phi_a1 = if rw.unk_28 & 2 != 0 { rw.unk_22 } else { ro.unk_1c };
        let phi_a0 = sp90.yaw.wrapping_sub(sp88.yaw);
        let abs = (phi_a0 as i32).abs();
        let mut adj = if (phi_a1 < 0x4000 && abs > phi_a1 as i32) || (phi_a1 >= 0x4000 && abs < phi_a1 as i32) {
            let target = (if phi_a0 < 0 { phi_a1.wrapping_neg() } else { phi_a1 }).wrapping_add(sp88.yaw);
            let yaw = lerp_ceil_s(target, at_to_eye_dir.yaw, (1.0 / self.yaw_update_rate_inv) * self.speed_ratio, 0xA);
            let pitch = if rw.unk_28 & 1 != 0 { self.calc_default_pitch(d, at_to_eye_next_dir.pitch, rw.unk_20, 0) } else { at_to_eye_dir.pitch };
            VecSphGeo { r: sp90.r, pitch, yaw }
        } else {
            sp90
        };
        self.dist = self.clamp_dist(d, sp90.r, ro.unk_04, ro.unk_08, 0);
        adj.r = self.dist;
        if rw.unk_28 & 1 == 0 {
            if adj.pitch >= 0xE39 {
                adj.pitch = adj.pitch.wrapping_add(0xE38i16.wrapping_sub(adj.pitch) >> 2);
            }
            if adj.pitch < 0 {
                adj.pitch = adj.pitch.wrapping_add((-0x38Ei16).wrapping_sub(adj.pitch) >> 2);
            }
        }
        self.eye_next = sph_geo_add(self.at, adj);
        if self.status == CAM_STAT_ACTIVE {
            // NORMAL2_FLAG_4.
            self.bg_check_by_skybox(col, skybox_disabled, flags & 0x10 != 0);
        }
        self.fov = lerp_ceil_f(rw.unk_1c, self.fov, self.fov_update_rate, 1.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, ro.unk_18);
    }

    /// `Camera_Normal2`'s and `Camera_Parallel1`'s end: the eye out to `eyeNext` as far as the bg
    /// allows, `Camera_BGCheckInfo` with the skybox shown (or the mode's `FLAG_4`), else
    /// `func_80043F94` with the stick then read against the eye's own direction.
    fn bg_check_by_skybox(&mut self, col: &CollisionContext, skybox_disabled: bool, flag_4: bool) {
        let mut c = ColChk { pos: self.eye_next, ..Default::default() };
        if !skybox_disabled || flag_4 {
            Self::bg_check_info(col, self.at, &mut c);
            self.eye = c.pos;
        } else {
            self.func_80043f94(col, self.at, &mut c);
            self.eye = c.pos;
            let e = diff_to_sph_geo(self.eye, self.at);
            self.input_dir = [e.pitch, e.yaw, 0];
        }
    }

    /// `Camera_Parallel3` (`CAM_SET_FOREST_BIRDS_EYE`'s talk mode): the camera stays where it is.
    fn parallel3(&mut self, d: &CameraData) {
        let interface_field = d.value(self.cur(), 0);
        self.interface_flags = interface_field;
        // PARALLEL3_FLAG_0: CAM_STATE_BLOCK_BG; PARALLEL3_FLAG_1: CAM_STATE_CAM_FUNC_FINISH.
        if interface_field & 1 != 0 {
            self.state_flags |= 0x400;
        }
        if interface_field & 2 != 0 {
            self.state_flags |= 0x10;
        }
        // @bug (game): no return value (unused).
    }

    // ---- Camera_Normal3 (riding Epona) ---------------------------------------------------

    /// `Camera_CalcAtForHorse`: `at` follows the horse (`rideActor`: 49 lower while it jumps, the
    /// at's step then eased to 0.4) at Player's height (`Player_GetHeight`, riding) plus
    /// `y_offset`, the slope taken off; `y_pos_offset` follows the horse's height.
    fn calc_at_for_horse(&mut self, d: &CameraData, eye_at_dir: &VecSphGeo, y_offset: f32, y_pos_offset: &mut f32, calc_slope: bool, p: &PlayerView) {
        let player_height = p.height();
        // (A NULL rideActor would crash the C: not riding, the default.)
        let Some(ride) = p.ride else {
            self.calc_at_default(d, eye_at_dir, y_offset, calc_slope, p);
            return;
        };
        let mut horse = ride.pos;
        if ride.jumping {
            horse.y -= 49.0;
            *y_pos_offset = lerp_ceil_f(horse.y, *y_pos_offset, 0.1, 0.2);
            self.at_lerp_step_scale = lerp_ceil_f(0.4, self.at_lerp_step_scale, 0.2, 0.02);
        } else {
            *y_pos_offset = lerp_ceil_f(horse.y, *y_pos_offset, 0.5, 0.2);
        }
        let mut target = Vec3::new(0.0, player_height + y_offset, 0.0);
        if calc_slope {
            target.y -= calc_slope_y_adj(self.floor_norm, self.player_rot_y, eye_at_dir.yaw, d.oreg(9) as f32);
        }
        let mut off = self.pos_offset;
        lerp_ceil_vec3(target, &mut off, self.y_offset_update_rate, self.xz_offset_update_rate, 0.1);
        self.pos_offset = off;
        let at_target = horse + self.pos_offset;
        let mut at = self.at;
        lerp_ceil_vec3(at_target, &mut at, self.at_lerp_step_scale, self.at_lerp_step_scale, 0.2);
        self.at = at;
    }

    /// `Camera_Normal3` (`CAM_SET_HORSE`'s normal and Z-parallel modes): behind the horse at the
    /// setting's distance and pitch (less the floor's pitch ahead), its yaw following the horse's
    /// by the speed, swung round walls (`func_80046E20`).
    fn normal3(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, frames: u32) {
        let player_height = p.height();
        // RELOAD_PARAMS: animState 0, 10 or 20.
        if matches!(self.anim_state, 0 | 10 | 20) {
            let k = self.cur();
            let v = |i: usize| d.value(k, i) as f32;
            // CAM_DATA_SCALED(playerHeight).
            let s = player_height * 0.01;
            self.norm3_ro = Norm3Ro {
                y_offset: v(0) * s,
                dist_min: v(1) * s,
                dist_max: v(2) * s,
                pitch_target: cam_deg_to_binang(v(3)),
                yaw_update_speed: v(4),
                unk_10: v(5),
                fov_target: v(6),
                max_at_lerp_scale: v(7) * 0.01,
                interface_field: d.value(k, 8),
            };
        }
        let ro = self.norm3_ro;
        let sp7c = diff_to_sph_geo(self.at, self.eye);
        let sp74 = diff_to_sph_geo(self.at, self.eye_next);
        self.update_direction = true;
        self.interface_flags = ro.interface_field;
        if matches!(self.anim_state, 0 | 10 | 20 | 25) {
            let anim_time = d.oreg(R_CAM_DEFAULT_ANIM_TIME);
            let rw = &mut self.norm3_rw;
            rw.swing.at_eye_poly = None;
            rw.cur_pitch = 0;
            rw.unk_1c = 0.0;
            rw.unk_20 = self.player_ground_y;
            rw.swing.unk_16 = 0;
            rw.swing.unk_14 = 0;
            rw.swing.unk_18 = 0;
            rw.swing.swing_update_rate = ro.yaw_update_speed;
            // (s16)((s16)(rot.y - 0x7FFF) - sp7C.yaw) * (1.0f / CAM_DEFAULT_ANIM_TIME).
            rw.yaw_upd_amt = (self.player_rot_y.wrapping_sub(0x7FFF).wrapping_sub(sp7c.yaw) as f32 * (1.0 / anim_time as f32)) as i32 as i16;
            rw.dist_timer = 10;
            rw.yaw_timer = anim_time;
            self.anim_state = 1;
            rw.swing.swing_update_rate_timer = 0;
        }
        if self.norm3_rw.dist_timer != 0 {
            self.norm3_rw.dist_timer -= 1;
        }
        // CAM_UPDATE_RATE_STEP_SCALE_XZ, _Y.
        let sp98 = d.oreg_s(25) * self.speed_ratio;
        let mut sp94 = d.oreg_s(26) * self.speed_ratio;
        let pitch_inv = d.oreg(R_CAM_PITCH_UPDATE_RATE_INV) as f32;
        if self.norm3_rw.swing.swing_update_rate_timer != 0 {
            let t = (self.norm3_rw.swing.swing_update_rate_timer as i32 * 2) as f32;
            self.yaw_update_rate_inv = lerp_ceil_f(ro.yaw_update_speed + t, self.yaw_update_rate_inv, sp98, 0.1);
            self.pitch_update_rate_inv = lerp_ceil_f(pitch_inv + t, self.pitch_update_rate_inv, sp94, 0.1);
            self.norm3_rw.swing.swing_update_rate_timer -= 1;
        } else {
            self.yaw_update_rate_inv = lerp_ceil_f(ro.yaw_update_speed, self.yaw_update_rate_inv, sp98, 0.1);
            self.pitch_update_rate_inv = lerp_ceil_f(pitch_inv, self.pitch_update_rate_inv, sp94, 0.1);
        }
        self.xz_offset_update_rate = lerp_ceil_f(d.oreg_s(2), self.xz_offset_update_rate, sp98, 0.1);
        self.y_offset_update_rate = lerp_ceil_f(d.oreg_s(3), self.y_offset_update_rate, sp94, 0.1);
        self.fov_update_rate = lerp_ceil_f(d.oreg_s(4), self.fov_update_rate, sp94, 0.1);

        let t2 = self.pitch_adj_from_floor(d, col, p, sp7c.yaw.wrapping_sub(0x7FFF), true, frames);
        sp94 = (1.0 / ro.unk_10) * 0.5;
        let temp_f0 = ((1.0 / ro.unk_10) * 0.5) * (1.0 - self.speed_ratio);
        self.norm3_rw.cur_pitch = lerp_ceil_s(t2, self.norm3_rw.cur_pitch, sp94 + temp_f0, 0xF);

        let mut unk_20 = self.norm3_rw.unk_20;
        self.calc_at_for_horse(d, &sp74, ro.y_offset, &mut unk_20, true, p);
        self.norm3_rw.unk_20 = unk_20;
        let sp90 = (ro.dist_max + ro.dist_min) * 0.5;
        let mut sp84 = diff_to_sph_geo(self.at, self.eye_next);
        let r = self.clamp_dist(d, sp84.r, ro.dist_min, ro.dist_max, self.norm3_rw.dist_timer);
        self.dist = r;
        sp84.r = r;
        if self.xz_speed > 0.001 {
            sp84.r += (sp90 - sp84.r) * 0.002;
        }
        let phi_a0 = ro.pitch_target.wrapping_sub(self.norm3_rw.cur_pitch);
        sp84.pitch = lerp_ceil_s(phi_a0, sp74.pitch, 1.0 / self.pitch_update_rate_inv, 0xA);
        let (max_pitch, min_pitch) = (d.oreg(R_CAM_MAX_PITCH), d.oreg(R_CAM_MIN_PITCH_1));
        if sp84.pitch > max_pitch {
            sp84.pitch = max_pitch;
        }
        if sp84.pitch < min_pitch {
            sp84.pitch = min_pitch;
        }

        let mut phi_a0 = self.player_rot_y.wrapping_sub(sp74.yaw.wrapping_sub(0x7FFF));
        if (phi_a0 as i32).abs() > 0x2AF8 {
            phi_a0 = if phi_a0 > 0 { 0x2AF8 } else { -0x2AF8 };
        }
        let half = 0.5f32;
        let s = half + (self.speed_ratio * (1.0 - half));
        let sp98 = (s * phi_a0 as f32) / self.yaw_update_rate_inv;
        sp84.yaw = if sp98.abs() > 150.0 * (1.0 - self.speed_ratio) { (sp74.yaw as f32 + sp98) as i32 as i16 } else { sp74.yaw };
        if self.norm3_rw.yaw_timer > 0 {
            sp84.yaw = sp84.yaw.wrapping_add(self.norm3_rw.yaw_upd_amt);
            self.norm3_rw.yaw_timer -= 1;
        }
        self.eye_next = sph_geo_add(self.at, sp84);
        if self.status == CAM_STAT_ACTIVE {
            let mut sp8c = 0.0;
            let mut anim = self.norm3_rw.swing;
            self.swing_anim(d, col, &sp84, ro.dist_min, ro.yaw_update_speed, &mut sp8c, &mut anim);
            self.norm3_rw.swing = anim;
        } else {
            self.eye = self.eye_next;
        }
        self.fov = lerp_ceil_f(ro.fov_target, self.fov, self.fov_update_rate, 1.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, ro.max_at_lerp_scale);
    }

    /// `Camera_ClampLERPScale`.
    fn clamp_lerp_scale(&self, d: &CameraData, max: f32) -> f32 {
        let min = d.oreg_s(R_CAM_AT_LERP_STEP_SCALE_MIN);
        if self.at_lerp_step_scale < min {
            min
        } else if self.at_lerp_step_scale >= max {
            max
        } else {
            d.oreg_s(R_CAM_AT_LERP_STEP_SCALE_FAC) * self.at_lerp_step_scale
        }
    }

    // ---- Camera_Parallel1 and Camera_KeepOn1 ---------------------------------------------

    /// The at-calculations' ground test: `playerGroundY == pos.y`, `gravity > -0.1`, or
    /// climbing (`PLAYER_STATE1_21`).
    fn player_grounded(&self, p: &PlayerView) -> bool {
        self.player_ground_y == self.player_pos.y || p.gravity > -0.1 || p.climbing
    }

    /// The off-ground branch shared by `Camera_CalcAtForParallel` and `Camera_CalcAtForLockOn`
    /// with `PREG(75)` 0 (or without `CAM_LOCKON_AT_FLAG_OFF_GROUND`): keep Player within `fov * 0.4` of the view
    /// axis, moving `y_target` by what's left over. Returns the height to take off the offset.
    fn off_ground_fov_adj(&self, y_target: &mut f32) -> f32 {
        let mut dy = self.player_pos.y - *y_target;
        let dist = dist_xz(self.at, self.eye);
        let a = deg_to_rad(self.fov * 0.4);
        let t = (a.sin() / a.cos()) * dist;
        if t < dy {
            *y_target += dy - t;
            dy = t;
        } else if dy < -t {
            *y_target += dy + t;
            dy = -t;
        }
        dy
    }

    /// The other off-ground branch (`func_800458D4`, `PREG(75)`, `CAM_LOCKON_AT_FLAG_OFF_GROUND`): the height
    /// difference scaled down outside `OREG(32)`..`OREG(33)` degrees of pitch.
    fn off_ground_pitch_adj(&self, d: &CameraData, y_target: f32) -> f32 {
        let dy = self.player_pos.y - y_target;
        let angle = f_atan2f(dy, dist_xz(self.at, self.eye));
        let (hi, lo) = (deg_to_rad(d.oreg(32) as f32), deg_to_rad(d.oreg(33) as f32));
        let f = if angle > hi {
            1.0 - (angle - hi).sin()
        } else if angle < lo {
            1.0 - (lo - angle).sin()
        } else {
            1.0
        };
        dy * f
    }

    /// `Camera_CalcAtForParallel`.
    fn calc_at_for_parallel(&mut self, d: &CameraData, p: &PlayerView, y_offset: f32, y_target: &mut f32) {
        let mut target = Vec3::new(0.0, p.height() + y_offset, 0.0);
        if self.player_grounded(p) {
            *y_target = lerp_ceil_f(self.player_pos.y, *y_target, d.oreg_s(43), 0.1);
            target.y -= self.player_pos.y - *y_target;
            let mut off = self.pos_offset;
            lerp_ceil_vec3(target, &mut off, self.y_offset_update_rate, self.xz_offset_update_rate, 0.1);
            self.pos_offset = off;
        } else {
            target.y -= self.off_ground_fov_adj(y_target);
            let mut off = self.pos_offset;
            lerp_ceil_vec3(target, &mut off, d.oreg_s(29), d.oreg_s(30), 0.1);
            self.pos_offset = off;
            self.y_offset_update_rate = d.oreg_s(29);
            self.xz_offset_update_rate = d.oreg_s(30);
        }
        let at_target = self.player_pos + self.pos_offset;
        let mut at = self.at;
        lerp_ceil_vec3(at_target, &mut at, self.at_lerp_step_scale, self.at_lerp_step_scale, 0.2);
        self.at = at;
    }

    /// `func_800458D4`: the at for Parallel1 in the air.
    fn func_800458d4(&mut self, d: &CameraData, p: &PlayerView, eye_at_dir: &VecSphGeo, y_offset: f32, y_target: f32, slope: bool) {
        let mut target = Vec3::new(0.0, p.height() + y_offset, 0.0);
        if slope {
            target.y -= calc_slope_y_adj(self.floor_norm, self.player_rot_y, eye_at_dir.yaw, d.oreg(9) as f32);
        }
        target.y -= self.off_ground_pitch_adj(d, y_target);
        let mut off = self.pos_offset;
        lerp_ceil_vec3(target, &mut off, d.oreg_s(29), d.oreg_s(30), 0.1);
        self.pos_offset = off;
        let at_target = self.player_pos + self.pos_offset;
        let mut at = self.at;
        lerp_ceil_vec3(at_target, &mut at, self.at_lerp_step_scale, self.at_lerp_step_scale, 0.2);
        self.at = at;
    }

    /// `Camera_Parallel1`: the camera swings behind Player over `R_CAM_DEFAULT_ANIM_TIME`
    /// frames (`animTimer`, refusing mode changes meanwhile), then holds `distTarget` and
    /// `pitchTarget` there. Only then does it set `sCameraInterfaceField` (the letterbox).
    fn parallel1(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, frames: u32, skybox_disabled: bool) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let v = |i: usize| d.value(self.cur(), i) as f32;
            let y_normal = 1.0 + d.oreg_s(R_CAM_YOFFSET_NORM) - d.oreg_s(R_CAM_YOFFSET_NORM) * (68.0 / player_height);
            self.para1_ro = Para1Ro {
                y_offset: v(0) * 0.01 * player_height * y_normal,
                dist_target: v(1) * 0.01 * player_height * y_normal,
                pitch_target: cam_deg_to_binang(v(2)),
                yaw_target: cam_deg_to_binang(v(3)),
                unk_08: v(4),
                unk_0c: v(5),
                fov_target: v(6),
                unk_14: v(7) * 0.01,
                interface_flags: d.value(self.cur(), 8),
                unk_18: v(9) * 0.01 * player_height * y_normal,
                unk_1c: v(10) * 0.01,
            };
        }
        let ro = self.para1_ro;
        let flags = ro.interface_flags;
        let at_to_eye = diff_to_sph_geo(self.at, self.eye);
        let at_to_eye_next = diff_to_sph_geo(self.at, self.eye_next);

        if matches!(self.anim_state, 0 | 10 | 20 | 25) {
            let rw = &mut self.para1_rw;
            rw.unk_16 = 0;
            rw.unk_10 = 0;
            rw.anim_timer = if flags & 4 != 0 { 20 } else { d.oreg(R_CAM_DEFAULT_ANIM_TIME) };
            rw.unk_00_x = 0.0;
            rw.y_target = self.player_pos.y - self.player_pos_delta.y;
            self.anim_state += 1;
        }
        let behind = self.player_rot_y.wrapping_sub(0x7FFF);
        if self.para1_rw.anim_timer != 0 {
            self.para1_rw.yaw_target = if flags & 2 != 0 {
                // roData->yawTarget degrees from behind Player.
                behind.wrapping_add(ro.yaw_target)
            } else if flags & 4 != 0 {
                ro.yaw_target
            } else {
                at_to_eye_next.yaw
            };
        } else {
            if flags & 0x20 != 0 {
                self.para1_rw.yaw_target = behind.wrapping_add(ro.yaw_target);
            }
            self.interface_flags = flags;
        }
        self.para1_rw.pitch_target = ro.pitch_target;
        if self.anim_state == 21 {
            self.para1_rw.unk_16 = 1;
            self.anim_state = 1;
        } else if self.anim_state == 11 {
            self.anim_state = 1;
        }

        let spb8 = d.oreg_s(25) * self.speed_ratio;
        let spb4 = d.oreg_s(26) * self.speed_ratio;
        self.r_update_rate_inv = lerp_ceil_f(d.oreg(6) as f32, self.r_update_rate_inv, spb8, 0.1);
        self.yaw_update_rate_inv = lerp_ceil_f(ro.unk_08, self.yaw_update_rate_inv, spb8, 0.1);
        self.pitch_update_rate_inv = lerp_ceil_f(2.0, self.pitch_update_rate_inv, spb4, 0.1);
        self.xz_offset_update_rate = lerp_ceil_f(d.oreg_s(2), self.xz_offset_update_rate, spb8, 0.1);
        self.y_offset_update_rate = lerp_ceil_f(d.oreg_s(3), self.y_offset_update_rate, spb4, 0.1);
        self.fov_update_rate = lerp_ceil_f(d.oreg_s(4), self.fov_update_rate, self.speed_ratio * 0.05, 0.1);

        if flags & 1 != 0 {
            let t = self.pitch_adj_from_floor(d, col, p, at_to_eye.yaw.wrapping_sub(0x7FFF), true, frames);
            let a = (1.0 / ro.unk_0c) * 0.3;
            let b = ((1.0 / ro.unk_0c) * 0.7) * (1.0 - self.speed_ratio);
            self.para1_rw.unk_10 = lerp_ceil_s(t, self.para1_rw.unk_10, a + b, 0xF);
        } else {
            self.para1_rw.unk_10 = 0;
        }

        let off_ground = !self.player_grounded(p);
        if !off_ground {
            self.para1_rw.y_target = self.player_pos.y;
        }
        let mut y_target = self.para1_rw.y_target;
        if flags & 0x80 == 0 && !off_ground {
            self.calc_at_for_parallel(d, p, ro.y_offset, &mut y_target);
        } else {
            self.func_800458d4(d, p, &at_to_eye_next, ro.unk_18, y_target, flags & 1 != 0);
        }
        self.para1_rw.y_target = y_target;

        let mut spa8;
        let rw = &mut self.para1_rw;
        if rw.anim_timer != 0 {
            self.state_flags |= 0x20;
            let tangle = (((rw.anim_timer as i32 + 1) * rw.anim_timer as i32) >> 1) as i16;
            let step = (rw.yaw_target.wrapping_sub(at_to_eye.yaw) / tangle) as i32 * rw.anim_timer as i32;
            spa8 = VecSphGeo { yaw: (at_to_eye.yaw as i32 + step) as i16, pitch: at_to_eye.pitch, r: at_to_eye.r };
            rw.anim_timer -= 1;
        } else {
            rw.unk_16 = 0;
            self.dist = lerp_ceil_f(ro.dist_target, self.dist, 1.0 / self.r_update_rate_inv, 2.0);
            spa8 = diff_to_sph_geo(self.at, self.eye_next);
            spa8.r = self.dist;
            spa8.yaw = lerp_ceil_s(rw.yaw_target, at_to_eye_next.yaw, if flags & 0x40 != 0 { 0.6 } else { 0.8 }, 0xA);
            let pitch = if flags & 1 != 0 { rw.pitch_target.wrapping_sub(rw.unk_10) } else { rw.pitch_target };
            spa8.pitch = lerp_ceil_s(pitch, at_to_eye_next.pitch, 1.0 / self.pitch_update_rate_inv, 4);
            if spa8.pitch > d.oreg(R_CAM_MAX_PITCH) {
                spa8.pitch = d.oreg(R_CAM_MAX_PITCH);
            }
            if spa8.pitch < d.oreg(R_CAM_MIN_PITCH_1) {
                spa8.pitch = d.oreg(R_CAM_MIN_PITCH_1);
            }
        }
        self.eye_next = sph_geo_add(self.at, spa8);
        // CAM_STAT_ACTIVE; PARALLEL1_FLAG_4.
        self.bg_check_by_skybox(col, skybox_disabled, flags & 0x10 != 0);
        self.fov = lerp_ceil_f(ro.fov_target, self.fov, self.fov_update_rate, 1.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, if off_ground { ro.unk_1c } else { ro.unk_14 });
        // @bug (game): Camera_Parallel1 doesn't return a value; Camera_Update ignores it.
    }

    /// `Camera_CalcAtForLockOn`: `at` between Player's head and the target. Returns
    /// `outPlayerToTargetDir`.
    #[allow(clippy::too_many_arguments)]
    fn calc_at_for_lock_on(&mut self, d: &CameraData, p: &PlayerView, target_pos: Vec3, y_offset: f32, distance: f32, y_pos_offset: &mut f32, flags: i16) -> VecSphGeo {
        let h = p.height();
        let mut tmp0 = Vec3::new(0.0, h + y_offset, 0.0);
        // Player's head.
        let head = self.player_pos + Vec3::Y * h;
        let out = diff_to_sph_geo(head, target_pos);
        let mut dir = out;
        if distance < dir.r {
            dir.r *= d.oreg_s(38);
        } else {
            // Player's height off the ground, over his height.
            let t = clamp_max_dist((self.player_pos.y - self.player_ground_y) / h, 1.0);
            dir.r = (dir.r * d.oreg_s(39)) - (((d.oreg_s(39) - d.oreg_s(38)) * dir.r) * (dir.r / distance));
            dir.r -= (dir.r * t) * t;
        }
        if flags & 0x80 != 0 {
            dir.r *= 0.2;
            self.xz_offset_update_rate = 0.01;
            self.y_offset_update_rate = 0.01;
        }
        tmp0 += sph_geo_to_vec3(dir);
        let mut off = self.pos_offset;
        if self.player_grounded(p) {
            *y_pos_offset = lerp_ceil_f(self.player_pos.y, *y_pos_offset, d.oreg_s(43), 0.1);
            tmp0.y -= self.player_pos.y - *y_pos_offset;
            lerp_ceil_vec3(tmp0, &mut off, self.y_offset_update_rate, self.xz_offset_update_rate, 0.1);
        } else {
            tmp0.y -= if flags & 0x80 == 0 { self.off_ground_fov_adj(y_pos_offset) } else { self.off_ground_pitch_adj(d, *y_pos_offset) };
            lerp_ceil_vec3(tmp0, &mut off, d.oreg_s(29), d.oreg_s(30), 0.1);
            self.y_offset_update_rate = d.oreg_s(29);
            self.xz_offset_update_rate = d.oreg_s(30);
        }
        self.pos_offset = off;
        let at_target = self.player_pos + self.pos_offset;
        let mut at = self.at;
        lerp_ceil_vec3(at_target, &mut at, self.at_lerp_step_scale, self.at_lerp_step_scale, 0.2);
        self.at = at;
        out
    }

    /// `Camera_KeepOn1`: locked on to a non-enemy, the camera frames Player and the target
    /// (`camera->target`, whose focus is `target_focus`), swinging round over
    /// `R_CAM_DEFAULT_ANIM_TIME` frames after `OREG(24)` still ones.
    fn keep_on1(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, target_focus: Option<Vec3>, skybox_disabled: bool) {
        let mut sp88 = false;
        let mut player_height = p.height();
        let Some(focus) = target_focus.filter(|_| self.target.is_some()) else {
            // "keepon: target is not valid, change parallel".
            self.target = None;
            self.change_mode(d, CAM_MODE_Z_PARALLEL);
            return;
        };
        let reload = matches!(self.anim_state, 0 | 10 | 20);
        if reload {
            let v = |i: usize| d.value(self.cur(), i) as f32;
            let y_normal = 1.0 + d.oreg_s(R_CAM_YOFFSET_NORM) - d.oreg_s(R_CAM_YOFFSET_NORM) * (68.0 / player_height);
            self.keep1_ro = Keep1Ro {
                unk_00: v(0) * 0.01 * player_height * y_normal,
                unk_04: v(1),
                unk_08: v(2),
                unk_0c: v(3),
                unk_10: v(4),
                unk_14: v(5),
                unk_18: v(6),
                unk_1c: v(7) * 0.01,
                unk_20: v(8),
                unk_24: v(9) * 0.01,
                interface_flags: d.value(self.cur(), 10),
                unk_28: v(11) * 0.01 * player_height * y_normal,
                unk_2c: v(12) * 0.01,
            };
        }
        let ro = self.keep1_ro;
        player_height += ro.unk_00;
        let spc0 = diff_to_sph_geo(self.at, self.eye);
        let spb8 = diff_to_sph_geo(self.at, self.eye_next);
        self.interface_flags = ro.interface_flags;
        if reload {
            self.anim_state += 1;
            let rw = &mut self.keep1_rw;
            rw.unk_10 = 0;
            rw.unk_04 = 0.0;
            rw.unk_0c = self.target;
            rw.unk_16 = d.oreg(R_CAM_DEFAULT_ANIM_TIME) + d.oreg(24);
            rw.unk_12 = spc0.yaw;
            rw.unk_14 = spc0.pitch;
            rw.unk_00 = spc0.r;
            rw.unk_08 = self.player_pos.y - self.player_pos_delta.y;
        }
        // CAM_STAT_ACTIVE.
        self.update_direction = true;
        self.input_dir = [spc0.pitch.wrapping_neg(), spc0.yaw.wrapping_sub(0x7FFF), 0];

        let mut sp104 = ro.unk_04;
        let mut sp84 = 1.0f32;
        // Uninitialised in the C on the default path, which Player never takes (it sets the
        // target, and paramFlags 8, whenever it asks for KEEPON).
        let mut sp80 = false;
        let mut spc8 = VecSphGeo::default();
        match self.param_flags & 0x18 {
            flags @ (8 | 0x10) => {
                if flags == 8 {
                    // Player's interactRangeActor being the target (60 in front of Player's
                    // focus) isn't modelled; the C then overwrites it with the target's focus.
                    self.target_pos = focus;
                    if self.keep1_rw.unk_0c != self.target {
                        self.keep1_rw.unk_0c = self.target;
                        self.at_lerp_step_scale = 0.0;
                    }
                    self.xz_offset_update_rate = lerp_ceil_f(1.0, self.xz_offset_update_rate, d.oreg_s(25) * self.speed_ratio, 0.1);
                    self.y_offset_update_rate = lerp_ceil_f(1.0, self.y_offset_update_rate, d.oreg_s(26) * self.speed_ratio, 0.1);
                    self.fov_update_rate = lerp_ceil_f(d.oreg_s(4), self.fov_update_rate, self.speed_ratio * 0.05, 0.1);
                } else {
                    self.keep1_rw.unk_0c = None;
                }
                if self.player_grounded(p) {
                    self.keep1_rw.unk_08 = self.player_pos.y;
                    sp80 = false;
                } else {
                    sp80 = true;
                }
                let mut y = self.keep1_rw.unk_08;
                let (y_off, fl) = if sp80 { (ro.unk_28, 0x80 | ro.interface_flags) } else { (ro.unk_00, ro.interface_flags) };
                self.calc_at_for_lock_on(d, p, self.target_pos, y_off, sp104, &mut y, fl);
                self.keep1_rw.unk_08 = y;
                let head = self.player_pos + Vec3::Y * player_height;
                spc8 = diff_to_sph_geo(head, self.target_pos);
                sp84 = if spc8.r > sp104 { 1.0 } else { spc8.r / sp104 };
            }
            _ => {
                self.at = self.player_pos + Vec3::Y * player_height;
                self.keep1_rw.unk_0c = None;
            }
        }
        let mut spd8 = diff_to_sph_geo(self.at, self.eye_next);
        let mut spe8;
        if spd8.r < ro.unk_04 {
            sp104 = ro.unk_04;
            spe8 = d.oreg(6) as f32;
        } else if ro.unk_08 < spd8.r {
            sp104 = ro.unk_08;
            spe8 = d.oreg(6) as f32;
        } else {
            sp104 = spd8.r;
            spe8 = 1.0;
        }
        self.r_update_rate_inv = lerp_ceil_f(spe8, self.r_update_rate_inv, d.oreg_s(25), 0.1);
        self.dist = lerp_ceil_f(sp104, self.dist, 1.0 / self.r_update_rate_inv, 0.2);
        spe8 = self.dist;
        let mut spd0 = diff_to_sph_geo(self.at, self.target_pos);
        spd0.r = spe8 - ((if spd0.r <= spe8 { spd0.r } else { spe8 }) * 0.5);
        let spec = ro.unk_0c + ((ro.unk_10 - ro.unk_0c) * (1.1 - sp84));
        let spf0 = d.oreg(13) as f32 + spec;
        self.dist = lerp_ceil_f(spe8, self.dist, d.oreg_s(11), 2.0);
        spd8.r = self.dist;
        spd8.yaw = spb8.yaw;
        let spe2 = spd0.yaw.wrapping_sub(spb8.yaw.wrapping_sub(0x7FFF));
        let rw = &mut self.keep1_rw;
        if rw.unk_16 != 0 {
            if rw.unk_16 >= d.oreg(24) {
                let sp82 = rw.unk_16 - d.oreg(24);
                let yaw = spc8.yaw;
                spc8 = diff_to_sph_geo(self.at, self.eye);
                spc8.yaw = yaw.wrapping_sub(0x7FFF);
                let t2 = 1.0 / d.oreg(R_CAM_DEFAULT_ANIM_TIME) as f32;
                let dr = (rw.unk_00 - spc8.r) * t2;
                let dyaw = (rw.unk_12.wrapping_sub(spc8.yaw) as f32 * t2) as i32 as i16;
                let dpitch = (rw.unk_14.wrapping_sub(spc8.pitch) as f32 * t2) as i32 as i16;
                spd8.r = lerp_ceil_f(spc8.r + (dr * sp82 as f32), spc0.r, d.oreg_s(28), 1.0);
                spd8.yaw = lerp_ceil_s((spc8.yaw as i32 + dyaw as i32 * sp82 as i32) as i16, spc0.yaw, d.oreg_s(28), 0xA);
                spd8.pitch = lerp_ceil_s((spc8.pitch as i32 + dpitch as i32 * sp82 as i32) as i16, spc0.pitch, d.oreg_s(28), 0xA);
            } else {
                sp88 = true;
            }
            rw.unk_16 -= 1;
        } else if (spe2 as i32).abs() > cam_deg_to_binang(spec) as i32 {
            let spf4 = cam_binang_to_deg(spe2);
            let t2 = spec + (spf0 - spec) * (clamp_max_dist(spd0.r, spd8.r) / spd8.r);
            let temp_f12_2 = (t2 * t2 - 2.0) / (t2 - 360.0);
            let t1 = (temp_f12_2 * spf4) + (2.0 - (360.0 * temp_f12_2));
            let temp_f14 = spf4 * spf4 / t1;
            let spe0 = if spe2 >= 0 { cam_deg_to_binang(temp_f14) } else { cam_deg_to_binang(temp_f14).wrapping_neg() };
            spd8.yaw = spb8.yaw.wrapping_sub(0x7FFF).wrapping_add(spe0).wrapping_sub(0x7FFF);
        } else {
            let spf4 = (1.0 - self.speed_ratio) * 0.02;
            let spe0 = if spe2 >= 0 { cam_deg_to_binang(spec) } else { cam_deg_to_binang(spec).wrapping_neg() };
            spd8.yaw = spb8.yaw.wrapping_sub(((spe0 as i32 - spe2 as i32) as f32 * spf4) as i32 as i16);
        }

        if !sp88 {
            let mut pitch = cam_deg_to_binang(ro.unk_14 + ((ro.unk_18 - ro.unk_14) * sp84));
            pitch = pitch.wrapping_sub((spc8.pitch as f32 * (0.5 + (sp84 * 0.5))) as i32 as i16);
            pitch = pitch.wrapping_add((spd0.pitch as f32 * ro.unk_1c) as i32 as i16);
            pitch = pitch.clamp(-0x3200, 0x3200);
            spd8.pitch = lerp_ceil_s(pitch, spb8.pitch, d.oreg_s(12), 0xA);
            self.eye_next = sph_geo_add(self.at, spd8);
            // CAM_STAT_ACTIVE; KEEPON1_FLAG_0, KEEPON1_FLAG_1.
            let mut c = ColChk { pos: self.eye_next, ..Default::default() };
            if !skybox_disabled || ro.interface_flags & 1 != 0 {
                Self::bg_check_info(col, self.at, &mut c);
            } else if ro.interface_flags & 2 != 0 {
                self.func_80043f94(col, self.at, &mut c);
            } else {
                c.pos -= dist_normalize(self.at, c.pos);
            }
            self.eye = c.pos;
            // Camera_Vec3fTranslateByUnitVector(eye, eye, eye→at, OREG(1)).
            self.eye += dist_normalize(self.eye, self.at) * d.oreg(1) as f32;
        }
        self.fov = lerp_ceil_f(ro.unk_20, self.fov, self.fov_update_rate, 1.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, if sp80 { ro.unk_2c } else { ro.unk_24 });
    }

    /// `Camera_Battle4` (`CAM_MODE_CHARGE`: charging a spin attack, not locked on): for 50 frames
    /// the eye holds where it is from the at (which follows Player, `Camera_CalcAtDefault`), then
    /// eases (`lerpUpdateRate`) to `rTarget` away at `pitchTarget`, the view to `fovTarget`.
    fn battle4(&mut self, d: &CameraData, p: &PlayerView) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let y_normal = 1.0 + d.oreg_s(R_CAM_YOFFSET_NORM) - d.oreg_s(R_CAM_YOFFSET_NORM) * (68.0 / player_height);
            let v = |i: usize| d.value(self.cur(), i);
            self.batt4_ro = Batt4Ro {
                y_offset: v(0) as f32 * 0.01 * player_height * y_normal,
                r_target: v(1) as f32 * 0.01 * player_height * y_normal,
                pitch_target: cam_deg_to_binang(v(2) as f32),
                lerp_update_rate: v(3) as f32 * 0.01,
                fov_target: v(4) as f32,
                at_lerp_target: v(5) as f32 * 0.01,
                interface_field: v(6),
            };
        }
        let ro = self.batt4_ro;
        let eye_at_offset = diff_to_sph_geo(self.at, self.eye);
        let eye_next_at_offset = diff_to_sph_geo(self.at, self.eye_next);
        self.interface_flags = ro.interface_field;
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.batt4_rw.anim_timer = 50;
            self.anim_state += 1;
        }
        // CAM_UPDATE_RATE_STEP_SCALE_XZ (OREG(25)), CAM_Y_OFFSET_UPDATE_RATE (OREG(3)),
        // CAM_UPDATE_RATE_STEP_SCALE_Y (OREG(26)).
        self.yaw_update_rate_inv = lerp_ceil_f(ro.lerp_update_rate, self.yaw_update_rate_inv, d.oreg_s(25) * self.speed_ratio, 0.1);
        self.r_update_rate_inv = 1000.0;
        self.pitch_update_rate_inv = 1000.0;
        self.xz_offset_update_rate = lerp_ceil_f(0.025, self.xz_offset_update_rate, d.oreg_s(25), 0.1);
        self.y_offset_update_rate = lerp_ceil_f(d.oreg_s(3), self.y_offset_update_rate, d.oreg_s(26) * self.speed_ratio, 0.1);
        self.fov_update_rate = 0.0001;
        self.calc_at_default(d, &eye_next_at_offset, ro.y_offset, true, p);
        let mut eye_next_offset = eye_at_offset;
        if self.batt4_rw.anim_timer != 0 {
            self.batt4_rw.anim_timer -= 1;
        } else {
            eye_next_offset.pitch = lerp_ceil_s(ro.pitch_target, eye_at_offset.pitch, ro.lerp_update_rate, 2);
            eye_next_offset.r = lerp_ceil_f(ro.r_target, eye_at_offset.r, ro.lerp_update_rate, 0.001);
        }
        self.eye_next = sph_geo_add(self.at, eye_next_offset);
        self.eye = self.eye_next;
        self.dist = eye_next_offset.r;
        self.fov = lerp_ceil_f(ro.fov_target, self.fov, ro.lerp_update_rate, 1.0);
        self.roll = 0;
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, ro.at_lerp_target);
    }

    /// `Camera_Battle1` (BATTLE, `CAM_MODE_Z_TARGET_UNFRIENDLY`): locked on to an enemy, the
    /// camera frames Player and the target from behind him, swinging round to keep the enemy
    /// within `swingYaw` of the view (more the closer it is), its pitch between the swing
    /// pitches by the distance, leaning (`roll`) as Player moves and narrowing the view as the
    /// enemy comes near (and more with the sword out or with a heart or less). Charging a spin
    /// attack holds it, then backs it off to 250. With no target (or a killed one) it asks for
    /// Z_PARALLEL.
    fn battle1(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, f: &CamFrame) {
        let mut skip_eye_at_calc = false;
        let mut player_height = p.height();
        let reload = matches!(self.anim_state, 0 | 10 | 20);
        if reload {
            let v = |i: usize| d.value(self.cur(), i) as f32;
            let y_normal = 1.0 + d.oreg_s(R_CAM_YOFFSET_NORM) - d.oreg_s(R_CAM_YOFFSET_NORM) * (68.0 / player_height);
            self.batt1_ro = Batt1Ro {
                y_offset: v(0) * 0.01 * player_height * y_normal,
                distance: v(1),
                swing_yaw_initial: v(2),
                swing_yaw_final: v(3),
                swing_pitch_initial: v(4),
                swing_pitch_final: v(5),
                swing_pitch_adj: v(6) * 0.01,
                fov: v(7),
                at_lerp_scale_on_ground: v(8) * 0.01,
                interface_field: d.value(self.cur(), 9),
                y_offset_off_ground: v(10) * 0.01 * player_height * y_normal,
                at_lerp_scale_off_ground: v(11) * 0.01,
            };
            self.batt1_rw.charge_timer = 40;
            self.batt1_rw.unk_10 = d.oreg_s(12);
        }
        let ro = self.batt1_ro;
        let mut distance = ro.distance;
        let mut sp7c = ro.swing_pitch_initial;
        let mut sp78 = ro.swing_pitch_final;
        let mut fov = ro.fov;
        let rw = &mut self.batt1_rw;
        if p.state1 & PLAYER_STATE1_CHARGING_SPIN_ATTACK != 0 {
            // Charging the sword.
            rw.unk_10 = lerp_ceil_f(d.oreg_s(12) * (1.0 - 0.5), rw.unk_10, d.oreg_s(25), 0.1);
            self.xz_offset_update_rate = lerp_ceil_f(0.2, self.xz_offset_update_rate, d.oreg_s(25), 0.1);
            self.y_offset_update_rate = lerp_ceil_f(0.2, self.y_offset_update_rate, d.oreg_s(25), 0.1);
            if rw.charge_timer > -20 {
                rw.charge_timer -= 1;
            } else {
                distance = 250.0;
                sp7c = 50.0;
                sp78 = 40.0;
                fov = 60.0;
            }
        } else if rw.charge_timer < 0 {
            distance = 250.0;
            sp7c = 50.0;
            sp78 = 40.0;
            fov = 60.0;
            rw.charge_timer += 1;
        } else {
            rw.charge_timer = 40;
            rw.unk_10 = lerp_ceil_f(d.oreg_s(12), rw.unk_10, d.oreg_s(25), 0.1);
            let target = d.oreg_s(R_CAM_BATTLE1_XYZ_OFFSET_UPDATE_RATE_TARGET);
            self.xz_offset_update_rate = lerp_ceil_f(target, self.xz_offset_update_rate, d.oreg_s(25) * self.speed_ratio, 0.1);
            self.y_offset_update_rate = lerp_ceil_f(target, self.y_offset_update_rate, d.oreg_s(26) * self.speed_ratio, 0.1);
        }
        self.fov_update_rate = lerp_ceil_f(d.oreg_s(4), self.fov_update_rate, self.speed_ratio * 0.05, 0.1);
        player_height += ro.y_offset;
        let at_to_eye_dir = diff_to_sph_geo(self.at, self.eye);
        let at_to_eye_next_dir = diff_to_sph_geo(self.at, self.eye_next);
        let Some(focus) = f.target_focus.filter(|_| self.target.is_some()) else {
            // "camera: warning: battle: target is not valid, change parallel".
            self.target = None;
            self.change_mode(d, CAM_MODE_Z_PARALLEL);
            return;
        };
        self.interface_flags = ro.interface_field;
        if reload {
            let rw = &mut self.batt1_rw;
            rw.unk_14 = 0;
            rw.roll = 0.0;
            rw.target = self.target;
            self.anim_state += 1;
            // (The debug ROM's check that the target's id is above 0: never Player.)
            rw.anim_timer = d.oreg(R_CAM_DEFAULT_ANIM_TIME) + d.oreg(24);
            rw.initial_eye_to_at_yaw = at_to_eye_dir.yaw;
            rw.initial_eye_to_at_pitch = at_to_eye_dir.pitch;
            rw.initial_eye_to_at_dist = at_to_eye_dir.r;
            rw.y_pos_offset = self.player_pos.y - self.player_pos_delta.y;
        }
        let active = self.status == CAM_STAT_ACTIVE;
        if active {
            self.update_direction = true;
            self.input_dir = [at_to_eye_dir.pitch.wrapping_neg(), at_to_eye_dir.yaw.wrapping_sub(0x7FFF), 0];
        }
        let is_off_ground = if self.player_grounded(p) {
            self.batt1_rw.y_pos_offset = self.player_pos.y;
            false
        } else {
            true
        };
        if self.batt1_rw.anim_timer == 0 {
            self.at_lerp_step_scale = self.clamp_lerp_scale(d, if is_off_ground { ro.at_lerp_scale_off_ground } else { ro.at_lerp_scale_on_ground });
        }
        self.target_pos = focus;
        if self.batt1_rw.target != self.target {
            // "camera: battle: change target".
            self.anim_state = 0;
            return;
        }
        // CAM_LOCKON_AT_FLAG_CALC_SLOPE_Y_ADJ (1) is passed, but PREG(76) is 0, so no slope
        // adjustment.
        let (y_off, flags) = if is_off_ground { (ro.y_offset_off_ground, 0x80 | 1 | ro.interface_field) } else { (ro.y_offset, 1 | ro.interface_field) };
        let mut y = self.batt1_rw.y_pos_offset;
        let mut player_to_target_dir = self.calc_at_for_lock_on(d, p, self.target_pos, y_off, distance, &mut y, flags);
        self.batt1_rw.y_pos_offset = y;
        let mut tmp_ang2 = player_to_target_dir.yaw;
        let player_head = self.player_pos + Vec3::Y * player_height;
        player_to_target_dir = diff_to_sph_geo(player_head, self.target_pos);
        let dist_ratio = if player_to_target_dir.r > distance { 1.0 } else { player_to_target_dir.r / distance };
        let target_pos = self.target_pos;
        let mut at_to_target_dir = diff_to_sph_geo(self.at, target_pos);
        at_to_target_dir.r = distance - ((if at_to_target_dir.r <= distance { at_to_target_dir.r } else { distance }) * 0.5);
        let swing_angle = ro.swing_yaw_initial + ((ro.swing_yaw_final - ro.swing_yaw_initial) * (1.1 - dist_ratio));
        let spf8 = swing_angle + d.oreg(13) as f32;
        self.dist = lerp_ceil_f(distance, self.dist, d.oreg_s(11), 2.0);
        let mut spb4 = VecSphGeo { r: self.dist, yaw: at_to_eye_next_dir.yaw, pitch: 0 };
        let mut tmp_ang1 = at_to_target_dir.yaw.wrapping_sub(at_to_eye_next_dir.yaw.wrapping_sub(0x7FFF));
        let rw = &mut self.batt1_rw;
        if rw.anim_timer != 0 {
            if rw.anim_timer >= d.oreg(24) {
                let sp86 = rw.anim_timer - d.oreg(24);
                player_to_target_dir = diff_to_sph_geo(self.at, self.eye);
                player_to_target_dir.yaw = tmp_ang2.wrapping_sub(0x7FFF);
                let var2 = 1.0 / d.oreg(R_CAM_DEFAULT_ANIM_TIME) as f32;
                let var3 = (rw.initial_eye_to_at_dist - player_to_target_dir.r) * var2;
                tmp_ang1 = (rw.initial_eye_to_at_yaw.wrapping_sub(player_to_target_dir.yaw) as f32 * var2) as i32 as i16;
                tmp_ang2 = (rw.initial_eye_to_at_pitch.wrapping_sub(player_to_target_dir.pitch) as f32 * var2) as i32 as i16;
                spb4.r = lerp_ceil_f(player_to_target_dir.r + (var3 * sp86 as f32), at_to_eye_dir.r, d.oreg_s(28), 1.0);
                spb4.yaw = lerp_ceil_s((player_to_target_dir.yaw as i32 + tmp_ang1 as i32 * sp86 as i32) as i16, at_to_eye_dir.yaw, d.oreg_s(28), 0xA);
                spb4.pitch = lerp_ceil_s((player_to_target_dir.pitch as i32 + tmp_ang2 as i32 * sp86 as i32) as i16, at_to_eye_dir.pitch, d.oreg_s(28), 0xA);
            } else {
                skip_eye_at_calc = true;
            }
            rw.anim_timer -= 1;
        } else if (tmp_ang1 as i32).abs() > cam_deg_to_binang(swing_angle) as i32 {
            let spfc = cam_binang_to_deg(tmp_ang1);
            let temp_f2_2 = swing_angle + (spf8 - swing_angle) * (clamp_max_dist(at_to_target_dir.r, spb4.r) / spb4.r);
            let temp_f12_2 = ((temp_f2_2 * temp_f2_2) - 2.0) / (temp_f2_2 - 360.0);
            let var2 = (temp_f12_2 * spfc) + (2.0 - (360.0 * temp_f12_2));
            let temp_f14 = spfc * spfc / var2;
            tmp_ang2 = if tmp_ang1 >= 0 { cam_deg_to_binang(temp_f14) } else { cam_deg_to_binang(temp_f14).wrapping_neg() };
            spb4.yaw = at_to_eye_next_dir.yaw.wrapping_sub(0x7FFF).wrapping_add(tmp_ang2).wrapping_sub(0x7FFF);
        } else {
            let spfc = (1.0 - self.speed_ratio) * 0.05;
            tmp_ang2 = if tmp_ang1 >= 0 { cam_deg_to_binang(swing_angle) } else { cam_deg_to_binang(swing_angle).wrapping_neg() };
            spb4.yaw = at_to_eye_next_dir.yaw.wrapping_sub(((tmp_ang2 as i32 - tmp_ang1 as i32) as f32 * spfc) as i32 as i16);
        }

        if !skip_eye_at_calc {
            let var3 = at_to_target_dir.pitch as f32 * ro.swing_pitch_adj;
            // F32_LERPIMP(sp7C, sp78, distRatio).
            let var2 = sp7c + (sp78 - sp7c) * dist_ratio;
            tmp_ang1 = cam_deg_to_binang(var2).wrapping_sub((player_to_target_dir.pitch as f32 * ((1.0 - 0.5) + dist_ratio * (1.0 - 0.5))) as i32 as i16);
            tmp_ang1 = tmp_ang1.wrapping_add(var3 as i32 as i16);
            tmp_ang1 = tmp_ang1.clamp(-0x2AA8, 0x2AA8);
            spb4.pitch = lerp_ceil_s(tmp_ang1, at_to_eye_next_dir.pitch, self.batt1_rw.unk_10, 0xA);
            self.eye_next = sph_geo_add(self.at, spb4);
            let mut c = ColChk { pos: self.eye_next, ..Default::default() };
            if active {
                if !f.skybox_disabled || ro.interface_field & BATTLE1_FLAG_0 != 0 {
                    Self::bg_check_info(col, self.at, &mut c);
                } else if ro.interface_field & BATTLE1_FLAG_1 != 0 {
                    self.func_80043f94(col, self.at, &mut c);
                } else {
                    c.pos -= dist_normalize(self.at, c.pos);
                }
                self.eye = c.pos;
            } else {
                self.eye = self.eye_next;
            }
        }
        let rw = &mut self.batt1_rw;
        rw.roll += ((d.oreg(R_CAM_BATTLE1_ROLL_TARGET_BASE) as f32 * self.speed_ratio * (1.0 - dist_ratio)) - rw.roll) * d.oreg_s(R_CAM_BATTLE1_ROLL_STEP_SCALE);
        self.roll = cam_deg_to_binang(rw.roll);
        let scale = if f.player_melee_weapon_active || f.health <= 0x10 { 0.8 } else { 1.0 };
        self.fov = lerp_ceil_f(scale * (fov - ((fov * 0.05) * dist_ratio)), self.fov, self.fov_update_rate, 1.0);
        // @bug (game): no return value (unused).
    }

    /// `Camera_KeepOn3` (TALK in the normal settings): over `initTimer` frames the camera
    /// swings to frame Player and the one talking, from the side the eye already is on, trying
    /// other angles while the line to the new eye is blocked (by the scene or another actor's
    /// OC collider). It holds there until Player is through (`Camera_SetFinishedFlag`) and moves or
    /// presses a button.
    ///
    /// Its first frame asks for another `Camera_Update` after `Play_Draw` (`view.unk_124`),
    /// where the swing is set up.
    fn keep_on3(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, f: &CamFrame) {
        let mut player_height = p.height();
        let Some(focus) = f.target_focus.filter(|_| self.target.is_some()) else {
            // "talk: target is not valid, change parallel".
            self.target = None;
            self.change_mode(d, CAM_MODE_Z_PARALLEL);
            return;
        };
        let reload = matches!(self.anim_state, 0 | 10 | 20);
        if reload {
            if self.view_unk_124 == 0 {
                self.state_flags |= 0x20;
                // camera->camId | 0x50: the main camera.
                self.view_unk_124 = 0x50;
                return;
            }
            self.state_flags &= !0x20;
        }
        self.state_flags &= !0x10;
        if reload {
            let v = |i: usize| d.value(self.cur(), i) as f32;
            let y_normal = 1.0 + d.oreg_s(R_CAM_YOFFSET_NORM) - d.oreg_s(R_CAM_YOFFSET_NORM) * (68.0 / player_height);
            self.keep3_ro = Keep3Ro {
                y_offset: v(0) * 0.01 * player_height * y_normal,
                min_dist: v(1),
                max_dist: v(2),
                swing_yaw_initial: v(3),
                swing_yaw_final: v(4),
                swing_pitch_initial: v(5),
                swing_pitch_final: v(6),
                swing_pitch_adj: v(7) * 0.01,
                fov_target: v(8),
                at_lerp_scale_max: v(9) * 0.01,
                init_timer: d.value(self.cur(), 10),
                flags: d.value(self.cur(), 11),
            };
        }
        let ro = self.keep3_ro;
        player_height += ro.y_offset;
        let at_to_eye_next_dir = diff_to_sph_geo(self.at, self.eye_next);
        self.target_pos = focus;
        let player_head = self.player_pos + Vec3::Y * player_height;
        let mut target_to_player_dir = diff_to_sph_geo(player_head, self.target_pos);
        self.interface_flags = ro.flags;
        if reload {
            self.anim_state += 1;
            let rw = &mut self.keep3_rw;
            rw.target = self.target;
            let temp_f0 = if ro.max_dist < target_to_player_dir.r { 1.0 } else { target_to_player_dir.r / ro.max_dist };
            rw.anim_timer = ro.init_timer;
            let sp_bc = ((1.0 - temp_f0) * target_to_player_dir.r) / rw.anim_timer as f32;
            let lerp = |a: f32, b: f32| a + (b - a) * temp_f0;
            let mut adj = VecSphGeo::default();
            let swing = lerp(ro.swing_pitch_initial, ro.swing_pitch_final);
            adj.pitch = cam_deg_to_binang(swing).wrapping_add((-(target_to_player_dir.pitch as f32 * ro.swing_pitch_adj)) as i32 as i16);
            let swing = cam_deg_to_binang(lerp(ro.swing_yaw_initial, ro.swing_yaw_final));
            let rel = target_to_player_dir.yaw.wrapping_sub(at_to_eye_next_dir.yaw);
            let behind = target_to_player_dir.yaw.wrapping_sub(0x7FFF);
            adj.yaw = if ro.flags & 0x10 != 0 {
                if rel < 0 { target_to_player_dir.yaw.wrapping_add(swing) } else { target_to_player_dir.yaw.wrapping_sub(swing) }
            } else if ro.flags & 0x20 != 0 {
                if rel < 0 { behind.wrapping_sub(swing) } else { behind.wrapping_add(swing) }
            } else if (rel as i32).abs() < 0x3FFF {
                if rel < 0 { target_to_player_dir.yaw.wrapping_add(swing) } else { target_to_player_dir.yaw.wrapping_sub(swing) }
            } else if rel < 0 {
                behind.wrapping_sub(swing)
            } else {
                behind.wrapping_add(swing)
            };
            let prev_target_player_dist = target_to_player_dir.r;
            target_to_player_dir.r = (sp_bc * 0.6) + (prev_target_player_dist * (1.0 - 0.6));
            let (sp80, sp82) = (adj.yaw, adj.pitch);
            rw.at_target = sph_geo_add(player_head, target_to_player_dir);
            target_to_player_dir.r = prev_target_player_dist;
            adj.r = ro.min_dist + (target_to_player_dir.r * (1.0 - 0.5)) - at_to_eye_next_dir.r + at_to_eye_next_dir.r;
            let at_target = rw.at_target;
            let mut line_b = sph_geo_add(at_target, adj);
            if ro.flags & 0x80 == 0 {
                let exclusions = [self.target, f.player_actor];
                for i in 0..S_CAM_CHECK_AROUND_OFFSETS_YAW.len() {
                    if !f.oc_lines.line_oc_check(at_target, line_b, &exclusions) && !Self::bg_check(col, at_target, &mut line_b) {
                        break;
                    }
                    adj.yaw = sp80.wrapping_add(S_CAM_CHECK_AROUND_OFFSETS_YAW[i] as i16);
                    adj.pitch = sp82.wrapping_add(S_CAM_CHECK_AROUND_OFFSETS_PITCH[i] as i16);
                    line_b = sph_geo_add(at_target, adj);
                }
            }
            self.state_flags &= !0xC;
            let rw = &mut self.keep3_rw;
            let pad = (((rw.anim_timer as i32 + 1) * rw.anim_timer as i32) >> 1) as f32;
            rw.eye_to_at_target.y = adj.yaw.wrapping_sub(at_to_eye_next_dir.yaw) as f32 / pad;
            rw.eye_to_at_target.z = adj.pitch.wrapping_sub(at_to_eye_next_dir.pitch) as f32 / pad;
            rw.eye_to_at_target.x = (adj.r - at_to_eye_next_dir.r) / pad;
            return;
        }
        if self.keep3_rw.anim_timer != 0 {
            let rw = self.keep3_rw;
            let t = rw.anim_timer as f32;
            self.at += (rw.at_target - self.at) / t;
            let adj = VecSphGeo {
                r: ((rw.eye_to_at_target.x * t) + at_to_eye_next_dir.r) + 1.0,
                yaw: at_to_eye_next_dir.yaw.wrapping_add((rw.eye_to_at_target.y * t) as i32 as i16),
                pitch: at_to_eye_next_dir.pitch.wrapping_add((rw.eye_to_at_target.z * t) as i32 as i16),
            };
            self.eye_next = sph_geo_add(self.at, adj);
            self.eye = self.eye_next;
            self.fov = lerp_ceil_f(ro.fov_target, self.fov, 0.5, 1.0);
            self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
            self.at_lerp_step_scale = self.clamp_lerp_scale(d, ro.at_lerp_scale_max);
            let mut eye = self.eye;
            Self::bg_check(col, self.at, &mut eye);
            self.eye = eye;
            self.keep3_rw.anim_timer -= 1;
        } else {
            self.state_flags |= 0x410;
        }
        if self.state_flags & 8 != 0 {
            self.interface_flags = 0;
            self.func_80043b60(d);
            self.at_lerp_step_scale = 0.0;
            use eng_input::pad::*;
            let pressed = [BTN_A, BTN_B, BTN_CLEFT, BTN_CDOWN, BTN_CUP, BTN_CRIGHT, BTN_R, BTN_Z].iter().any(|&b| f.input.press.held(b));
            if self.xz_speed > 0.001 || pressed {
                self.state_flags |= 4;
                self.state_flags &= !8;
            }
        }
    }

    /// `Camera_KeepOn0` (TALK in the prerendered rooms): the eye stays at the bg camera, and
    /// over `timerInit` frames `at` turns towards the one talking while the view narrows by
    /// `fovScale`.
    fn keep_on0(&mut self, d: &CameraData, col: &CollisionContext, target_focus: Option<Vec3>) {
        self.state_flags &= !0x10;
        if matches!(self.anim_state, 0 | 10 | 20) {
            let cur = self.cur();
            let v = |i: usize| d.value(cur, i);
            self.keep0.fov_scale = v(0) as f32 * 0.01;
            self.keep0.yaw_scale = v(1) as f32 * 0.01;
            self.keep0.timer_init = v(2);
            self.keep0.interface_flags = v(3);
        }
        let b = self.bg_cam_data(col);
        self.eye_next = b.pos_f();
        self.eye = self.eye_next;
        let fov = if b.fov == -1 { 6000 } else { b.fov };
        let Some(focus) = target_focus.filter(|_| self.target.is_some()) else {
            // "talk: target is not valid, change normal camera".
            self.target = None;
            self.change_mode(d, CAM_MODE_NORMAL);
            return;
        };
        self.target_pos = focus;
        let mut eye_at_offset = diff_to_sph_geo(self.eye, self.at);
        let eye_target_pos_offset = diff_to_sph_geo(self.eye, self.target_pos);
        self.interface_flags = self.keep0.interface_flags;
        if self.anim_state == 0 {
            self.anim_state += 1;
            // CAM_DATA_SCALED.
            self.fov = fov as f32 * 0.01;
            self.roll = 0;
            self.at_lerp_step_scale = 0.0;
            self.keep0.anim_timer = self.keep0.timer_init;
            self.keep0.fov_target = self.fov - (self.fov * self.keep0.fov_scale);
        }
        if self.keep0.anim_timer != 0 {
            let step = (eye_target_pos_offset.yaw.wrapping_sub(eye_at_offset.yaw) / self.keep0.anim_timer) as f32 * self.keep0.yaw_scale;
            eye_at_offset.yaw = (eye_at_offset.yaw as f32 + step) as i32 as i16;
            self.at = sph_geo_add(self.eye, eye_at_offset);
            self.keep0.anim_timer -= 1;
        } else {
            self.state_flags |= 0x400 | 0x10;
        }
        self.fov = lerp_ceil_f(self.keep0.fov_target, self.fov, 0.5, 10.0);
    }

    /// `Camera_KeepOn4` (`CAM_SET_TURN_AROUND`, "ITEM2"): the camera turns in front of Player to
    /// look at him holding an item up. `data2` (`Camera_SetCameraData`) is the kind of item and
    /// adjusts the data (9 for `Player_Action_8084E6D4`'s get-item). Over `initTimer` frames the eye swings
    /// from where it was to the chosen pitch and yaw around Player's head (retrying other angles
    /// when a collider or a wall is in the way), then holds until Player is done (`stateFlags & 8`,
    /// `Camera_SetFinishedFlag`) and the previous setting or bg camera comes back.
    fn keep_on4(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, f: &CamFrame) {
        let reload = matches!(self.anim_state, 0 | 10 | 20);
        if reload {
            if self.view_unk_124 == 0 {
                self.state_flags |= 0x20;
                self.state_flags &= !(0x4 | 0x2);
                self.view_unk_124 = 0x50;
                return;
            }
            self.keep4_rw.item_type = self.data2;
            self.state_flags &= !0x20;
        }
        if self.keep4_rw.item_type != self.data2 {
            // "camera: item: item type changed".
            self.anim_state = 20;
            self.state_flags |= 0x20;
            self.state_flags &= !(0x4 | 0x2);
            self.view_unk_124 = 0x50;
            return;
        }
        let player_height = p.height();
        self.state_flags &= !0x10;
        if reload {
            let t = -0.5f32;
            let y_normal = 1.0 + t - (68.0 / player_height * t);
            let cur = self.cur();
            let v = |i: usize| d.value(cur, i) as f32;
            let mut ro = Keep4Ro {
                y_offset: v(0) * 0.01 * player_height * y_normal,
                eye_dist: v(1) * 0.01 * player_height * y_normal,
                pitch_target: v(2),
                yaw_target: v(3),
                at_offset_player_forwards: v(4),
                fov_target: v(5),
                interface_field: d.value(cur, 6),
                unk_14: v(7) * 0.01,
                init_timer: d.value(cur, 8),
            };
            match self.data2 {
                1 => {
                    ro.y_offset = player_height * -0.6 * y_normal;
                    ro.eye_dist = player_height * 2.0 * y_normal;
                    ro.pitch_target = 10.0;
                }
                2 | 3 => {
                    ro.pitch_target = -20.0;
                    ro.fov_target = 80.0;
                }
                4 => {
                    ro.y_offset = player_height * -0.2 * y_normal;
                    ro.pitch_target = 25.0;
                }
                8 => {
                    ro.y_offset = player_height * -0.2 * y_normal;
                    ro.eye_dist = player_height * 0.8 * y_normal;
                    ro.pitch_target = 50.0;
                    ro.fov_target = 70.0;
                }
                9 => {
                    ro.y_offset = player_height * 0.1 * y_normal;
                    ro.eye_dist = player_height * 0.5 * y_normal;
                    ro.pitch_target = -20.0;
                    ro.yaw_target = 0.0;
                    ro.interface_field = 0x2540;
                }
                5 => {
                    ro.y_offset = player_height * -0.4 * y_normal;
                    ro.pitch_target = -10.0;
                    ro.yaw_target = 45.0;
                    ro.interface_field = 0x2002;
                }
                10 => {
                    ro.y_offset = player_height * -0.5 * y_normal;
                    ro.eye_dist = player_height * 1.5 * y_normal;
                    ro.pitch_target = -15.0;
                    ro.yaw_target = 175.0;
                    ro.fov_target = 70.0;
                    ro.interface_field = 0x2202;
                    ro.init_timer = 0x3C;
                }
                12 => {
                    ro.y_offset = player_height * -0.6 * y_normal;
                    ro.eye_dist = player_height * 1.6 * y_normal;
                    ro.pitch_target = -2.0;
                    ro.yaw_target = 120.0;
                    // PLAYER_STATE1_27: swimming.
                    ro.at_offset_player_forwards = if p.state1 & (1 << 27) != 0 { 0.0 } else { 20.0 };
                    ro.interface_field = 0x3212;
                    ro.init_timer = 0x1E;
                    ro.fov_target = 50.0;
                }
                0x5A => {
                    ro.y_offset = player_height * -0.3 * y_normal;
                    ro.fov_target = 45.0;
                    ro.interface_field = 0x2F02;
                }
                0x5B => {
                    ro.y_offset = player_height * -0.1 * y_normal;
                    ro.eye_dist = player_height * 1.5 * y_normal;
                    ro.pitch_target = -3.0;
                    ro.yaw_target = 10.0;
                    ro.fov_target = 55.0;
                    ro.interface_field = 0x2F08;
                }
                0x51 => {
                    ro.y_offset = player_height * -0.3 * y_normal;
                    ro.eye_dist = player_height * 1.5 * y_normal;
                    ro.pitch_target = 2.0;
                    ro.yaw_target = 20.0;
                    ro.at_offset_player_forwards = 20.0;
                    ro.interface_field = 0x2280;
                    ro.init_timer = 0x1E;
                    ro.fov_target = 45.0;
                }
                11 => {
                    ro.y_offset = player_height * -0.19 * y_normal;
                    ro.eye_dist = player_height * 0.7 * y_normal;
                    ro.yaw_target = 130.0;
                    ro.at_offset_player_forwards = 10.0;
                    ro.interface_field = 0x2522;
                }
                _ => {}
            }
            self.keep4_ro = ro;
        }
        let ro = self.keep4_ro;
        self.update_direction = true;
        self.interface_flags = ro.interface_field;
        let spa8 = diff_to_sph_geo(self.at, self.eye_next);
        let mut at_target = self.player_pos + Vec3::Y * player_height;
        // BgCheck_CameraRaycastDown2.
        let (ground, _) = col.raycast_down(at_target, bgcheck::IGNORE_CAMERA, bgcheck::DOWN_CHECK_WALLS | bgcheck::DOWN_CHECK_FLOORS, 1.0);
        if ground > ro.y_offset + at_target.y {
            at_target.y = ground + 10.0;
        } else {
            at_target.y += ro.y_offset;
        }
        let mut spb8 = VecSphGeo::default();
        match self.anim_state {
            0 | 20 => {
                let mut exclusions = vec![f.player_actor];
                self.func_80043abc(d);
                self.state_flags &= !(0x4 | 0x2);
                self.keep4_rw.anim_timer = ro.init_timer;
                self.keep4_rw.unk_08 = self.player_pos.y - self.player_pos_delta.y;
                let behind = self.player_rot_y.wrapping_sub(0x7FFF);
                let (spa2, spa0);
                if ro.interface_field & 2 != 0 {
                    spa2 = cam_deg_to_binang(ro.pitch_target);
                    let turn = cam_deg_to_binang(ro.yaw_target);
                    spa0 = if behind.wrapping_sub(spa8.yaw) > 0 { behind.wrapping_add(turn) } else { behind.wrapping_sub(turn) };
                } else if ro.interface_field & 4 != 0 {
                    spa2 = cam_deg_to_binang(ro.pitch_target);
                    spa0 = cam_deg_to_binang(ro.yaw_target);
                } else if ro.interface_field & 8 != 0
                    && let Some((_, rot)) = f.target_pos_rot.filter(|_| self.target.is_some())
                {
                    spa2 = cam_deg_to_binang(ro.pitch_target).wrapping_sub(rot[0]);
                    let tb = rot[1].wrapping_sub(0x7FFF);
                    let turn = cam_deg_to_binang(ro.yaw_target);
                    spa0 = if tb.wrapping_sub(spa8.yaw) > 0 { tb.wrapping_add(turn) } else { tb.wrapping_sub(turn) };
                    exclusions.push(self.target);
                } else if ro.interface_field & 0x80 != 0
                    && let Some((pos, _)) = f.target_pos_rot.filter(|_| self.target.is_some())
                {
                    spa2 = cam_deg_to_binang(ro.pitch_target);
                    // Camera_XZAngle(&target, &playerPos).
                    let sp9e = cam_deg_to_binang(rad_to_deg(f_atan2f(self.player_pos.x - pos.x, self.player_pos.z - pos.z)));
                    let turn = cam_deg_to_binang(ro.yaw_target);
                    spa0 = if sp9e.wrapping_sub(spa8.yaw) > 0 { sp9e.wrapping_add(turn) } else { sp9e.wrapping_sub(turn) };
                    exclusions.push(self.target);
                } else if ro.interface_field & 0x40 != 0 {
                    spa2 = cam_deg_to_binang(ro.pitch_target);
                    spa0 = spa8.yaw;
                } else {
                    spa2 = spa8.pitch;
                    spa0 = spa8.yaw;
                }
                spb8 = VecSphGeo { r: ro.eye_dist, pitch: spa2, yaw: spa0 };
                let mut eye_candidate = sph_geo_add(at_target, spb8);
                if ro.interface_field & 1 == 0 {
                    for i in 0..S_CAM_CHECK_AROUND_OFFSETS_YAW.len() {
                        if !f.oc_lines.line_oc_check(at_target, eye_candidate, &exclusions) && !Self::bg_check(col, at_target, &mut eye_candidate) {
                            break;
                        }
                        spb8.yaw = (S_CAM_CHECK_AROUND_OFFSETS_YAW[i] as i16).wrapping_add(spa0);
                        spb8.pitch = (S_CAM_CHECK_AROUND_OFFSETS_PITCH[i] as i16).wrapping_add(spa2);
                        eye_candidate = sph_geo_add(at_target, spb8);
                    }
                }
                let rw = &mut self.keep4_rw;
                rw.at_to_eye_target_step_pitch = spb8.pitch.wrapping_sub(spa8.pitch) as f32 / rw.anim_timer as f32;
                rw.at_to_eye_target_step_yaw = spb8.yaw.wrapping_sub(spa8.yaw) as f32 / rw.anim_timer as f32;
                rw.at_to_eye_target_yaw = spa8.yaw;
                rw.at_to_eye_target_pitch = spa8.pitch;
                self.anim_state += 1;
                rw.unk_12 = 1;
            }
            10 => self.keep4_rw.unk_08 = self.player_pos.y - self.player_pos_delta.y,
            _ => {}
        }
        self.xz_offset_update_rate = 0.25;
        self.y_offset_update_rate = 0.25;
        self.at_lerp_step_scale = 0.75;
        let mut at = self.at;
        lerp_ceil_vec3(at_target, &mut at, 0.5, 0.5, 0.2);
        self.at = at;
        if ro.at_offset_player_forwards != 0.0 {
            spb8 = VecSphGeo { r: ro.at_offset_player_forwards, pitch: 0, yaw: self.player_rot_y };
            self.at = sph_geo_add(self.at, spb8);
        }
        self.at_lerp_step_scale = 0.0;
        self.dist = lerp_ceil_f(ro.eye_dist, self.dist, 0.25, 2.0);
        spb8.r = self.dist;
        if self.keep4_rw.anim_timer != 0 {
            self.state_flags |= 0x20;
            let rw = &mut self.keep4_rw;
            rw.at_to_eye_target_yaw = rw.at_to_eye_target_yaw.wrapping_add(rw.at_to_eye_target_step_yaw as i32 as i16);
            rw.at_to_eye_target_pitch = rw.at_to_eye_target_pitch.wrapping_add(rw.at_to_eye_target_step_pitch as i32 as i16);
            rw.anim_timer -= 1;
        } else if ro.interface_field & 0x10 != 0 {
            self.state_flags |= 0x400 | 0x10;
            self.state_flags |= 0x4 | 0x2;
            self.state_flags &= !8;
            if self.timer > 0 {
                self.timer -= 1;
            }
        } else {
            self.state_flags |= 0x400 | 0x10;
            if self.state_flags & 8 != 0 || ro.interface_field & 0x80 != 0 {
                self.interface_flags = 0;
                self.state_flags |= 0x4 | 0x2;
                self.state_flags &= !8;
                self.restore_setting(d, col);
            }
        }
        spb8.yaw = lerp_ceil_s(self.keep4_rw.at_to_eye_target_yaw, spa8.yaw, ro.unk_14, 4);
        spb8.pitch = lerp_ceil_s(self.keep4_rw.at_to_eye_target_pitch, spa8.pitch, ro.unk_14, 4);
        self.eye_next = sph_geo_add(self.at, spb8);
        self.eye = self.eye_next;
        let mut eye = self.eye;
        Self::bg_check(col, self.at, &mut eye);
        self.eye = eye;
        self.fov = lerp_ceil_f(ro.fov_target, self.fov, self.fov_update_rate, 1.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
    }

    /// The end of an item or chest camera: back to the setting before
    /// (`Camera_RequestSettingImpl(prevSetting, 2)`), or to the bg camera before.
    fn restore_setting(&mut self, d: &CameraData, col: &CollisionContext) {
        if self.prev_bg_cam_index < 0 {
            let prev = self.prev_setting;
            self.change_setting_flags(d, prev, 2);
        } else {
            let prev = self.prev_bg_cam_index as i32;
            self.change_bg_cam_index(d, col, prev);
            self.prev_bg_cam_index = -1;
        }
    }

    /// `Camera_Demo3` (`CAM_SET_SLOW_CHEST_CS`, "ITEM0"): a big chest opening on a major item.
    /// From where Player stands, the camera circles in from one side (the side picked by the
    /// frame's parity, the other if a wall is there) through `D_8011D658` / `D_8011D678`'s
    /// four key frames (frames 2, 148, 159, 168), holds, and 60 frames after the last (or on a
    /// press, once Player is done) pulls back 80 and gives the setting back.
    fn demo3(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, frames: u32, input: &Input) {
        let y_offset = p.height();
        self.state_flags &= !0x10;
        if matches!(self.anim_state, 0 | 10 | 20) {
            let cur = self.cur();
            self.demo3.fov = d.value(cur, 0) as f32;
            // unk_04 (unused), then the interface flags.
            self.demo3.interface_flags = d.value(cur, 2);
        }
        let eye_at_offset = diff_to_sph_geo(self.at, self.eye);
        self.interface_flags = self.demo3.interface_flags;
        let rot_y = self.player_rot_y;
        let mut eye_offset = VecSphGeo::default();
        let mut skip_update_eye = false;
        let lerp_f = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let lerp_s = |a: i16, b: i16, t: f32| a.wrapping_add((b.wrapping_sub(a) as f32 * t) as i32 as i16);
        match self.anim_state {
            0 => {
                self.state_flags &= !(0x8 | 0x4);
                self.func_80043b60(d);
                self.fov = self.demo3.fov;
                self.roll = 0;
                self.demo3.anim_frame = 0;
                let mut initial_at = self.player_pos;
                if self.player_ground_y != bgcheck::BGCHECK_Y_MIN {
                    initial_at.y = self.player_ground_y;
                }
                self.demo3.initial_at = initial_at;
                let mut angle = rot_y;
                let sp68 = Vec3::new(initial_at.x + sin_s(angle) * 40.0, initial_at.y + 40.0, initial_at.z + cos_s(angle) * 40.0);
                if frames & 1 != 0 {
                    angle = angle.wrapping_sub(0x3FFF);
                    self.demo3.yaw_dir = 1;
                } else {
                    angle = angle.wrapping_add(0x3FFF);
                    self.demo3.yaw_dir = -1;
                }
                let mut sp74 = Vec3::new(sp68.x + D_8011D658[1].r * sin_s(angle), initial_at.y + 5.0, sp68.z + D_8011D658[1].r * cos_s(angle));
                if Self::bg_check(col, sp68, &mut sp74) {
                    self.demo3.yaw_dir = -self.demo3.yaw_dir;
                }
                let mut at_offset = vec3_to_sph_geo(D_8011D678[0]);
                at_offset.yaw = at_offset.yaw.wrapping_add(rot_y);
                self.at = sph_geo_add(initial_at, at_offset);
                eye_offset = VecSphGeo { r: D_8011D658[0].r, pitch: D_8011D658[0].pitch, yaw: D_8011D658[0].yaw.wrapping_mul(self.demo3.yaw_dir).wrapping_add(rot_y) };
                self.demo3.unk_0c = 1.0;
            }
            1 | 2 | 3 => {
                let (k, t) = match self.anim_state {
                    1 => (0, (self.demo3.anim_frame - 2) as f32 * (1.0 / 146.0)),
                    2 => (1, (self.demo3.anim_frame - 0x94) as f32 * 0.1),
                    _ => (2, (self.demo3.anim_frame - 0x9F) as f32 * (1.0 / 9.0)),
                };
                let (a, bb) = (D_8011D678[k], D_8011D678[k + 1]);
                let mut sp5c = Vec3::new(lerp_f(a.x, bb.x, t), 0.0, lerp_f(a.z, bb.z, t));
                sp5c.y = match self.anim_state {
                    1 => lerp_f(a.y, bb.y, t),
                    2 => lerp_f(a.y - y_offset, bb.y, t) + y_offset,
                    _ => lerp_f(a.y, bb.y, t) + y_offset,
                };
                let mut at_offset = vec3_to_sph_geo(sp5c);
                at_offset.yaw = at_offset.yaw.wrapping_mul(self.demo3.yaw_dir).wrapping_add(rot_y);
                self.at = sph_geo_add(self.demo3.initial_at, at_offset);
                let (e0, e1) = (D_8011D658[k], D_8011D658[k + 1]);
                let r = lerp_f(e0.r, e1.r, t);
                let pitch = lerp_s(e0.pitch, e1.pitch, t);
                let yaw = lerp_s(e0.yaw, e1.yaw, t);
                eye_offset = VecSphGeo { r, pitch, yaw: yaw.wrapping_mul(self.demo3.yaw_dir).wrapping_add(rot_y) };
                self.demo3.unk_0c += match self.anim_state {
                    1 => -(1.0 / 365.0),
                    2 => -0.04,
                    _ => 4.0 / 45.0,
                };
            }
            30 | 10 | 20 => {
                if self.anim_state == 30 {
                    self.state_flags |= 0x400;
                    if self.state_flags & 8 != 0 {
                        self.anim_state = 4;
                    }
                }
                skip_update_eye = true;
            }
            4 => {
                eye_offset = VecSphGeo { r: 80.0, pitch: 0, yaw: eye_at_offset.yaw };
                self.demo3.unk_0c = 0.1;
                self.interface_flags = 0x3400;
                let pressed = Self::any_button_pressed(input);
                if !((self.demo3.anim_frame < 0 || self.xz_speed > 0.001 || pressed) && self.state_flags & 8 != 0) {
                    skip_update_eye = true;
                } else {
                    self.demo3_end(d, col);
                    skip_update_eye = true;
                }
            }
            _ => {
                self.demo3_end(d, col);
                skip_update_eye = true;
            }
        }
        self.demo3.anim_frame = self.demo3.anim_frame.wrapping_add(1);
        self.anim_state = match self.demo3.anim_frame {
            1 => 10,
            2 => 1,
            148 => 2,
            158 => 20,
            159 => 3,
            168 => 30,
            228 => 4,
            _ => self.anim_state,
        };
        if !skip_update_eye {
            let t = self.demo3.unk_0c;
            eye_offset.r = lerp_ceil_f(eye_offset.r, eye_at_offset.r, t, 2.0);
            eye_offset.pitch = lerp_ceil_s(eye_offset.pitch, eye_at_offset.pitch, t, 0xA);
            eye_offset.yaw = lerp_ceil_s(eye_offset.yaw, eye_at_offset.yaw, t, 0xA);
            self.eye_next = sph_geo_add(self.at, eye_offset);
            self.eye = self.eye_next;
        }
        self.dist = self.at.distance(self.eye);
        self.at_lerp_step_scale = 0.1;
        self.pos_offset = self.at - self.player_pos;
    }

    /// `Camera_Demo3`'s default case: done; the setting before comes back.
    fn demo3_end(&mut self, d: &CameraData, col: &CollisionContext) {
        self.state_flags |= 0x14;
        self.state_flags &= !8;
        self.restore_setting(d, col);
        self.interface_flags = 0;
    }

    // ---- The fixed, data, unique and special cameras ----------------------------------------

    /// `func_80043ABC`.
    fn func_80043abc(&mut self, d: &CameraData) {
        self.yaw_update_rate_inv = 100.0;
        self.pitch_update_rate_inv = d.oreg(R_CAM_PITCH_UPDATE_RATE_INV) as f32;
        self.r_update_rate_inv = d.oreg(6) as f32;
        self.xz_offset_update_rate = d.oreg_s(2);
        self.y_offset_update_rate = d.oreg_s(3);
        self.fov_update_rate = d.oreg_s(4);
    }

    /// `func_80043B60`.
    fn func_80043b60(&mut self, d: &CameraData) {
        self.r_update_rate_inv = d.oreg(27) as f32;
        self.yaw_update_rate_inv = d.oreg(27) as f32;
        self.pitch_update_rate_inv = d.oreg(27) as f32;
        self.xz_offset_update_rate = 0.001;
        self.y_offset_update_rate = 0.001;
        self.fov_update_rate = 0.001;
    }

    /// `1 + R_CAM_YOFFSET_NORM - R_CAM_YOFFSET_NORM * (68 / playerHeight)`, the modes'
    /// `yNormal`.
    fn y_normal(d: &CameraData, player_height: f32) -> f32 {
        1.0 + d.oreg_s(R_CAM_YOFFSET_NORM) - d.oreg_s(R_CAM_YOFFSET_NORM) * (68.0 / player_height)
    }

    /// The pressed buttons the button-ended modes check (A, B, the C buttons, R, Z).
    fn any_button_pressed(input: &Input) -> bool {
        use eng_input::pad::{BTN_A, BTN_B, BTN_CDOWN, BTN_CUP, BTN_R, BTN_Z};
        [BTN_A, BTN_B, BTN_CLEFT, BTN_CDOWN, BTN_CUP, BTN_CRIGHT, BTN_R, BTN_Z].iter().any(|&b| input.press.held(b))
    }

    /// `Camera_CheckOOB`: whether a poly is between `from` and `to` with `from` behind it.
    fn check_oob(col: &CollisionContext, from: Vec3, to: Vec3) -> bool {
        // BgCheck_CameraLineTest1(.., chkWall 1, chkFloor 1, chkCeil 1, chkOneFace 0, ..).
        let bcc = bgcheck::CHECK_WALL | bgcheck::CHECK_FLOOR | bgcheck::CHECK_CEILING | bgcheck::CHECK_DYNA;
        match col.check_line(bgcheck::IGNORE_CAMERA, bgcheck::IGNORE_NONE, from, to, 1.0, bcc) {
            // CollisionPoly_GetPointDistanceFromPlane.
            Some((_, poly)) => bgcheck::dist_plane_to_pos(col.poly_normal(poly), col.poly(poly).dist as f32, from) < 0.0,
            None => false,
        }
    }

    /// `Camera_GetBgCamFuncDataUnderPlayer`: the Vec3s data of the bg camera the floor below
    /// Player names (`BgCheck_EntityRaycastDown3` from Player's height), with its count; `None`
    /// for no floor, or a floor with no data. Only the scene's floors: a DynaPoly's floor names
    /// its own actor's list, which no ported actor has.
    fn bg_cam_func_data_under_player(col: &CollisionContext, p: &PlayerView) -> Option<Vec<[i16; 3]>> {
        use crate::surface::SurfaceType;
        let (y, poly) = col.entity_raycast_down(p.pos + Vec3::Y * p.height());
        let poly = poly.filter(|id| y != bgcheck::BGCHECK_Y_MIN && id.is_scene())?;
        let cam = col.header.bg_cams.get(col.bg_cam_index(poly) as usize)?;
        (!cam.data.is_empty()).then(|| cam.data.clone())
    }

    /// `Camera_Subj4` (`CAM_SET_CRAWLSPACE`): the crawlspace's subjective camera. Its first
    /// call each frame only asks for the second one at the end of `Play_Draw` (`view.unk_124`)
    /// and keeps the frame's `xzSpeed`. The second eases in over 10 frames, then, while Player
    /// moves (`xzSpeed` ≥ 0.5), puts the eye on the crawlspace's line at Player, bobbing and
    /// swaying with the crawl, and moves Player: onto the line, to the ground, facing along it
    /// (`player_write`). The bg camera's points: the second is one end, the second to last the
    /// other. Returns the C's value. Each sway's turn is a crawl's step (`CamSfx::Crawl`).
    fn subj4(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView) -> bool {
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.subj4.interface_flags = d.value(self.cur(), 0);
        }
        if self.view_unk_124 == 0 {
            // camera->camId | 0x50: the main camera.
            self.view_unk_124 = 0x50;
            self.subj4.xz_speed = self.xz_speed;
            return true;
        }
        // Actor_GetWorldPosShapeRot(&sp6C, &camera->player->actor).
        let (sp6c_pos, sp6c_rot_x, sp6c_rot_y) = (p.pos, p.shape_pitch, p.shape_yaw);
        let mut sp5c = diff_to_sph_geo(self.at, self.eye);
        self.interface_flags = self.subj4.interface_flags;
        if self.anim_state == 0 {
            let Some(points) = Self::bg_cam_func_data_under_player(col, p).filter(|v| v.len() >= 3) else {
                // The C reads through a NULL pointer here.
                log::warn!("Camera_Subj4: no crawlspace points under Player");
                return false;
            };
            let v = |i: usize| Vec3::new(points[i][0] as f32, points[i][1] as f32, points[i][2] as f32);
            let s = &mut self.subj4;
            s.line_point = v(1);
            let sp98 = v(points.len() - 2);
            // 0x238C ~ 50 degrees.
            let mut sp64 = VecSphGeo { r: 10.0, pitch: 0x238C, yaw: camera_xz_angle(sp98, s.line_point) };
            let sp88 = self.player_pos.distance(s.line_point);
            if self.player_pos.distance(sp98) < sp88 {
                s.line_dir = s.line_point - sp98;
                s.line_point = sp98;
            } else {
                s.line_dir = sp98 - s.line_point;
                sp64.yaw = sp64.yaw.wrapping_sub(0x7FFF);
            }
            s.forward_yaw = sp64.yaw;
            s.zoom_timer = 0xA;
            s.eye_lerp_phase = 0;
            s.is_sfx_off = false;
            s.eye_lerp = 0.0;
            self.anim_state += 1;
        }
        let s = self.subj4;
        if s.zoom_timer != 0 {
            let sp64 = VecSphGeo { r: 10.0, pitch: 0x238C, yaw: s.forward_yaw };
            let sp8c = sph_geo_add(sp6c_pos, sp64);
            let sp88 = s.zoom_timer as f32 + 1.0;
            self.at.x += (sp8c.x - self.at.x) / sp88;
            self.at.y += (sp8c.y - self.at.y) / sp88;
            self.at.z += (sp8c.z - self.at.z) / sp88;
            sp5c.r -= sp5c.r / sp88;
            sp5c.yaw = binang_lerpimpinv(sp5c.yaw, sp6c_rot_y.wrapping_sub(0x7FFF), s.zoom_timer);
            sp5c.pitch = binang_lerpimpinv(sp5c.pitch, sp6c_rot_x, s.zoom_timer);
            self.eye_next = sph_geo_add(self.at, sp5c);
            self.eye = self.eye_next;
            self.subj4.zoom_timer -= 1;
            return false;
        } else if s.xz_speed < 0.5 {
            return false;
        }
        self.eye_next = eng_collision::math3d::line_closest_to_point(s.line_point, s.line_dir, sp6c_pos);
        self.at = self.eye_next + s.line_dir;
        self.eye = self.eye_next;
        let sp64 = VecSphGeo { r: 5.0, pitch: 0x238C, yaw: s.forward_yaw };
        let sp98 = sph_geo_add(self.eye_next, sp64);
        let s = &mut self.subj4;
        s.eye_lerp_phase = s.eye_lerp_phase.wrapping_add(0xBB8);
        let t = cos_s(s.eye_lerp_phase);
        self.eye.x += (sp98.x - self.eye.x) * t.abs();
        self.eye.y += (sp98.y - self.eye.y) * t.abs();
        self.eye.z += (sp98.z - self.eye.z) * t.abs();
        if s.eye_lerp < t && !s.is_sfx_off {
            s.is_sfx_off = true;
            self.sfx.push(CamSfx::Crawl);
        } else if s.eye_lerp > t {
            s.is_sfx_off = false;
        }
        s.eye_lerp = t;
        self.player_write = Some((Vec3::new(self.eye_next.x, self.player_ground_y, self.eye_next.z), sp64.yaw));
        let temp_f16 = (240.0 * t) * (s.xz_speed * 0.416667);
        let temp_a0 = (temp_f16 + s.forward_yaw as f32) as i32 as i16;
        self.at = Vec3::new(self.eye.x + sin_s(temp_a0) * 10.0, self.eye.y, self.eye.z + cos_s(temp_a0) * 10.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
        true
    }

    /// `Camera_Subj3` (`CAM_MODE_FIRST_PERSON`, `_AIM_ADULT`, `_AIM_CHILD`, `_Z_AIM`,
    /// `_AIM_BOOMERANG`): first person. Its first call each frame only asks for the second one
    /// at the end of `Play_Draw` (`view.unk_124`). The second eases over `CAM_DEFAULT_ANIM_TIME`
    /// frames from where the eye was to behind Player's focus (`at` towards the focus raised by
    /// `eyeNextYOffset`, the eye's distance, yaw and pitch stepped by `CAM_GLOBAL_28`, the eye
    /// checked against the walls), then holds `at` at the data's offset turned by the focus's
    /// pitch and yaw, `eyeNext` `eyeNextDist` behind it and the eye `eyeDist` behind it. The fov
    /// steps to the data's. Returns the C's value.
    fn subj3(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, skybox_disabled: bool) -> bool {
        // sp60 = Actor_GetFocus(&camera->player->actor).
        let (sp60_pos, sp60_rot) = (p.focus_pos, p.focus_rot);
        let player_height = p.height();
        if self.view_unk_124 == 0 {
            // camera->camId | 0x50: the main camera.
            self.view_unk_124 = 0x50;
            return true;
        }
        self.func_80043abc(d);
        // (Camera_CopyPREGToModeValues: the debug registers hold the mode's values.)
        let key = self.cur();
        let v = |i: usize| d.value(key, i);
        // GET_NEXT_SCALED_RO_DATA: the value * 0.01.
        let eye_next_y_offset = v(0) as f32 * 0.01 * player_height;
        let eye_dist = v(1) as f32;
        let eye_next_dist = v(2) as f32;
        // (roData->unk_0C = v(3): unused.)
        let mut at_offset = Vec3::new(v(4) as f32 * 0.1, v(5) as f32 * 0.1, v(6) as f32 * 0.1);
        let fov_target = v(7) as f32;
        let interface_field = v(8);
        let sp84 = VecSphGeo { r: eye_next_dist, yaw: sp60_rot[1].wrapping_sub(0x7FFF), pitch: sp60_rot[0] };
        let mut sp98 = sp60_pos;
        sp98.y += eye_next_y_offset;
        // (sp8C = Camera_AddVecGeoToVec3f(&sp98, &sp84): unused.)
        let mut sp7c = diff_to_sph_geo(self.at, self.eye);
        self.interface_flags = interface_field;
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.subj3 = Subj3 { r: sp7c.r, yaw: sp7c.yaw, pitch: sp7c.pitch, anim_timer: d.oreg(R_CAM_DEFAULT_ANIM_TIME) };
            self.dist = eye_next_dist;
            self.anim_state += 1;
            self.r_update_rate_inv = 1.0;
            self.dist = eye_next_dist;
        }
        let rw = self.subj3;
        if rw.anim_timer != 0 {
            let t = 1.0 / rw.anim_timer as f32;
            // F32_LERPIMP(at, sp98, t).
            self.at.x += (sp98.x - self.at.x) * t;
            self.at.y += (sp98.y - self.at.y) * t;
            self.at.z += (sp98.z - self.at.z) * t;
            let t = 1.0 / d.oreg(R_CAM_DEFAULT_ANIM_TIME) as f32;
            let sp58 = (rw.r - sp84.r) * t;
            // (s16)(tGeo.yaw - sp84.yaw) * temp, truncated into an s16.
            let sp52 = (rw.yaw.wrapping_sub(sp84.yaw) as f32 * t) as i32 as i16;
            let sp50 = (rw.pitch.wrapping_sub(sp84.pitch) as f32 * t) as i32 as i16;
            let cam_global_28 = d.oreg(28) as f32 * 0.01;
            sp7c.r = lerp_ceil_f(sp84.r + sp58 * rw.anim_timer as f32, sp7c.r, cam_global_28, 1.0);
            sp7c.yaw = lerp_ceil_s((sp84.yaw as i32 + sp52 as i32 * rw.anim_timer as i32) as i16, sp7c.yaw, cam_global_28, 0xA);
            sp7c.pitch = lerp_ceil_s((sp84.pitch as i32 + sp50 as i32 * rw.anim_timer as i32) as i16, sp7c.pitch, cam_global_28, 0xA);
            self.eye_next = sph_geo_add(self.at, sp7c);
            self.eye = self.eye_next;
            self.subj3.anim_timer -= 1;
            let mut c = ColChk { pos: self.eye, ..Default::default() };
            if !skybox_disabled {
                // Camera_BGCheck.
                Self::bg_check_info(col, self.at, &mut c);
            } else {
                // func_80044340.
                self.func_80043f94(col, self.at, &mut c);
            }
            self.eye = c.pos;
        } else {
            let (sp58, t) = (sin_s(sp60_rot[0].wrapping_neg()), cos_s(sp60_rot[0].wrapping_neg()));
            let sp98 = Vec3::new(at_offset.x, at_offset.y * t - at_offset.z * sp58, at_offset.y * sp58 + at_offset.z * t);
            let yaw = sp60_rot[1].wrapping_sub(0x7FFF);
            let (sp58, t) = (sin_s(yaw), cos_s(yaw));
            at_offset = Vec3::new(sp98.z * sp58 + sp98.x * t, sp98.y, sp98.z * t - sp98.x * sp58);
            self.at = at_offset + sp60_pos;
            let mut geo = VecSphGeo { r: eye_next_dist, yaw, pitch: sp60_rot[0] };
            self.eye_next = sph_geo_add(self.at, geo);
            geo.r = eye_dist;
            self.eye = sph_geo_add(self.at, geo);
        }
        self.pos_offset = self.at - self.player_pos;
        self.fov = lerp_ceil_f(fov_target, self.fov, 0.25, 1.0);
        self.roll = 0;
        self.at_lerp_step_scale = 0.0;
        true
    }

    /// `Camera_Special6` (`PREREND_SIDE_SCROLL`, the guards' courtyard): the eye on the bg camera's
    /// plane, halfway along x to Player and a fifth of his climb up; `at` 100 ahead along the bg
    /// camera's rotation. A new bg camera (a new "screen") freezes Player 12 frames
    /// (`player_freeze`) while the eye eases over to it, the HUD down to the hearts.
    /// `Camera_Special0` (`CAM_SET_PIVOT_VERTICAL`'s, one-point 3100's): the eye stays where it was
    /// put, the at eases to the target's focus (`Camera_LERPCeilVec3f`, `lerpAtScale` across and up,
    /// 0.1 off). With no target, or one killed, it lets go of it.
    fn special0(&mut self, d: &CameraData, target: Option<&CamActor>) {
        let key = self.cur();
        // GET_NEXT_SCALED_RO_DATA, GET_NEXT_RO_DATA (the same each frame).
        let lerp_at_scale = d.value(key, 0) as f32 * 0.01;
        self.interface_flags = d.value(key, 1);
        if self.anim_state == 0 {
            self.anim_state += 1;
        }
        let Some(t) = target.filter(|t| t.alive) else {
            if target.is_none() {
                log::warn!("camera: warning: circle: target is not valid, stop!");
            }
            self.target = None;
            return;
        };
        self.target_pos = t.focus_pos;
        lerp_ceil_vec3(t.focus_pos, &mut self.at, lerp_at_scale, lerp_at_scale, 0.1);
        self.pos_offset = self.at - self.player_pos;
        self.dist = self.at.distance(self.eye);
        self.xz_speed = 0.0;
        if self.timer > 0 {
            self.timer -= 1;
        }
    }

    /// `Camera_GetFloorY`: the floor under 80 above `pos` (`Camera_GetFloorYNorm`).
    fn floor_y(col: &CollisionContext, pos: Vec3) -> f32 {
        col.raycast_down(pos + Vec3::Y * 80.0, bgcheck::IGNORE_CAMERA, bgcheck::DOWN_CHECK_WALLS | bgcheck::DOWN_CHECK_FLOORS, 1.0).0
    }

    /// `Camera_Special4` (`CAM_SET_FIRE_STAIRCASE`, one-point 3310's): 15 frames where it was, the
    /// fov opening from 40 towards 80; then 780 behind the target and 5.5 degrees off, 20 over the
    /// floor, looking 150 under it, tilted.
    fn special4(&mut self, col: &CollisionContext, target: Option<&CamActor>) {
        if self.anim_state == 0 {
            // CAM_INTERFACE_FIELD(CAM_LETTERBOX_LARGE, CAM_HUD_VISIBILITY_NOTHING_ALT, 0).
            self.interface_flags = 0x3200;
            self.fov = 40.0;
            self.anim_state += 1;
            self.spec4_initial_timer = self.timer;
        }
        self.fov = lerp_ceil_f(80.0, self.fov, 1.0 / self.timer as f32, 0.1);
        if self.spec4_initial_timer - self.timer < 0xF {
            self.timer -= 1;
            return;
        }
        self.roll = -0x1F4;
        if let Some(t) = target {
            self.at = t.world_pos - Vec3::Y * 150.0;
            let yaw = t.world_rot[1].wrapping_sub(0x7FFF).wrapping_add(0x3E8);
            self.eye.x = (sin_s(yaw) * 780.0) + self.at.x;
            self.eye.z = (cos_s(yaw) * 780.0) + self.at.z;
            self.eye_next = Vec3::new(self.eye.x, self.at.y, self.eye.z);
            self.eye.y = t.world_pos.y;
            self.eye.y = Self::floor_y(col, self.eye) + 20.0;
        }
        self.timer -= 1;
    }

    /// `Camera_Special7` (`CAM_SET_ELEVATOR_PLATFORM`): the eye at one of two points for the
    /// platform Link's on (the Fire Temple's three, told by where he is; the Spirit Temple's),
    /// changing where the at passes its height; the at after Link; on the way up to that the fov
    /// opens from 60 to 80 and it tilts.
    fn special7(&mut self, p: &PlayerView) {
        /// `SCENE_SPIRIT_TEMPLE`.
        const SCENE_SPIRIT_TEMPLE: u16 = 6;
        /// `sCamElevatorPlatformLowerEyePoints`, `...UpperEyePoints`, `...TogglePosY`,
        /// `...FovRollParam`, `...Rolls`: the lower floor's (Bg_Hidan_Rock), the east tower's
        /// (Bg_Hidan_Fslift), the west tower's (Bg_Hidan_Syoku), the Spirit Temple's entrance's.
        const LOWER: [Vec3; 4] = [Vec3::new(3050.0, 700.0, 0.0), Vec3::new(1755.0, 3415.0, -380.0), Vec3::new(-3120.0, 3160.0, 245.0), Vec3::new(0.0, -10.0, 240.0)];
        const UPPER: [Vec3; 4] = [Vec3::new(3160.0, 2150.0, 0.0), Vec3::new(1515.0, 4130.0, -835.0), Vec3::new(-3040.0, 4135.0, 230.0), Vec3::new(-50.0, 600.0, -75.0)];
        const TOGGLE_Y: [f32; 4] = [1570.0, 3680.0, 3700.0, 395.0];
        const FOV_ROLL_PARAM: [f32; 4] = [320.0, 320.0, 320.0, 0.0];
        const ROLLS: [i16; 4] = [-2000, -1000, 0, 0];
        if self.anim_state == 0 {
            self.spec7_index = if self.scene_id == SCENE_SPIRIT_TEMPLE {
                3
            } else if self.player_pos.x < 1500.0 {
                2
            } else if self.player_pos.y < 3000.0 {
                0
            } else {
                1
            };
            self.anim_state += 1;
            self.roll = 0;
        }
        let i = self.spec7_index;
        if self.at.y < TOGGLE_Y[i] {
            lerp_ceil_vec3(self.player_pos - Vec3::Y * 20.0, &mut self.at, 0.4, 0.4, 0.1);
            self.eye = LOWER[i];
            let k = (self.player_pos.y - FOV_ROLL_PARAM[i]) / (TOGGLE_Y[i] - FOV_ROLL_PARAM[i]);
            self.roll = (ROLLS[i] as f32 * k) as i16;
            self.fov = 60.0 + (20.0 * k);
        } else {
            lerp_ceil_vec3(self.player_pos + Vec3::Y * p.height(), &mut self.at, 0.4, 0.4, 0.1);
            self.roll = 0;
            self.eye = UPPER[i];
            self.fov = 70.0;
        }
        self.eye_next = self.eye;
        self.dist = self.at.distance(self.eye);
        self.at_lerp_step_scale = 0.0;
        self.pos_offset = self.at - self.player_pos;
    }

    /// `Camera_Special5` (`CAM_MODE_HOOKSHOT_FLY`: Link pulled by the hookshot): the eye stays
    /// where it was for `timerInit` frames, then, if the hook (the camera's target) is farther
    /// from Link than `minDistForRot`, jumps once to a point `eyeDist` from the hook, behind Link
    /// and off to the side away from the wall the hook is in (a random 30 to 45 degrees), at
    /// `pitch`. The at follows Link (`Camera_CalcAtDefault`). The `_ALT` data (NORMAL0's) reads
    /// its values in this order too: its timer is 45, its pitch 60 (`camera.h`'s note).
    fn special5(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, target: Option<&CamActor>, rand: &mut crate::play::Rand) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let y_normal = Self::y_normal(d, player_height);
            let key = self.cur();
            let v = |i: usize| d.value(key, i);
            let s = &mut self.spec5;
            s.y_offset = v(0) as f32 * 0.01 * player_height * y_normal;
            s.eye_dist = v(1) as f32;
            s.min_dist_for_rot = v(2) as f32;
            s.timer_init = v(3);
            // CAM_DEG_TO_BINANG.
            s.pitch = (v(4) as f32 * (32768.0 / 180.0)) as i32 as i16;
            s.fov_target = v(5) as f32;
            s.at_max_lerp_scale = v(6) as f32 * 0.01;
            s.interface_field = v(7);
        }
        // (sp64, the at to the eye: never used.)
        let sp5c = diff_to_sph_geo(self.at, self.eye_next);
        // Actor_GetWorld(camera->target): the hook.
        let spa8 = target.map(|t| t.world_pos).unwrap_or_default();
        self.interface_flags = self.spec5.interface_field;
        if self.anim_state == 0 {
            self.anim_state += 1;
            self.spec5.anim_timer = self.spec5.timer_init;
        }
        if self.spec5.anim_timer > 0 {
            self.spec5.anim_timer -= 1;
        } else if self.spec5.anim_timer == 0 {
            let Some(_) = target.filter(|t| t.alive) else {
                self.target = None;
                return;
            };
            self.spec5.anim_timer -= 1;
            if self.spec5.min_dist_for_rot < spa8.distance(p.pos) {
                // playerPosRot: Link's position and shape rotation.
                let sp6c = VecSphGeo { r: 20.0, pitch: p.shape_pitch.wrapping_neg(), yaw: p.shape_yaw };
                let mut sp7c = ColChk { pos: sph_geo_add(spa8, sp6c), ..Default::default() };
                Self::bg_check_info(col, self.at, &mut sp7c);
                let sp6c = vec3_to_sph_geo(sp7c.norm);
                let spa4 = p.shape_yaw.wrapping_sub(sp6c.yaw);
                let r = rand.zero_one();
                let side = (0x1553i32 + (r * 2730.0) as i16 as i32) as i16;
                let yaw = p.shape_yaw.wrapping_sub(0x7FFF).wrapping_add(if spa4 < 0 { side.wrapping_neg() } else { side });
                let sp74 = VecSphGeo { r: self.spec5.eye_dist, pitch: self.spec5.pitch, yaw };
                self.eye_next = sph_geo_add(spa8, sp74);
                self.eye = self.eye_next;
                let mut eye = self.eye;
                Self::bg_check(col, spa8, &mut eye);
                self.eye = eye;
            }
        }
        self.calc_at_default(d, &sp5c, self.spec5.y_offset, false, p);
        // CAM_FOV_UPDATE_RATE: CAM_DATA_SCALED(R_CAM_FOV_UPDATE_RATE) on the debug ROM.
        self.fov = lerp_ceil_f(self.spec5.fov_target, self.fov, self.at_lerp_step_scale * d.oreg_s(4), 1.0);
        self.roll = lerp_ceil_s(0, self.roll, 0.5, 0xA);
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, self.spec5.at_max_lerp_scale);
    }

    fn special6(&mut self, d: &CameraData, col: &CollisionContext) {
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.spec6.interface_field = d.value(self.cur(), 0);
        }
        let b = self.bg_cam_data(col);
        let bg_cam_pos = b.pos_f();
        let bg_cam_rot = b.rot;
        let mut fov = b.fov;
        if fov == -1 {
            fov = 6000;
        }
        if fov <= 360 {
            fov = fov.wrapping_mul(100);
        }
        self.interface_flags = self.spec6.interface_field;
        // CAM_HUD_VISIBILITY_MASK, CAM_HUD_VISIBILITY(CAM_HUD_VISIBILITY_HEARTS_FORCE = 3), CAM_HUD_VISIBILITY_ALL.
        const HUD_MASK: u16 = 0x0F00;
        const HUD_HEARTS_FORCE: u16 = 3 << 8;
        if self.eye_next != bg_cam_pos || self.anim_state == 0 {
            // A new screen.
            self.player_freeze = Some(12);
            self.interface_flags = ((self.interface_flags as u16 & !HUD_MASK) | HUD_HEARTS_FORCE) as i16;
            self.spec6.initial_player_y = self.player_pos.y;
            self.spec6.anim_timer = 12;
            self.eye_next = bg_cam_pos;
            if self.anim_state == 0 {
                self.anim_state += 1;
            }
        }
        let at_offset = VecSphGeo { r: 100.0, yaw: bg_cam_rot[1], pitch: bg_cam_rot[0].wrapping_neg() };
        let mut eye_pos_calc = self.eye_next;
        eye_pos_calc.x += (self.player_pos.x - eye_pos_calc.x) * 0.5;
        eye_pos_calc.y += (self.player_pos.y - self.spec6.initial_player_y) * 0.2;
        if self.spec6.anim_timer > 0 {
            // Between screens.
            let timer_f = self.spec6.anim_timer as f32;
            let mut eye_anim = eye_pos_calc;
            eye_anim.y = lerp_ceil_f(eye_pos_calc.y, self.eye.y, 0.5, 0.01);
            let at_anim = sph_geo_add(eye_anim, at_offset);
            let timer_divisor = 1.0 / timer_f;
            self.eye += (eye_anim - self.eye) * timer_divisor;
            self.at += (at_anim - self.at) * timer_divisor;
            // CAM_DATA_SCALED(fov).
            self.fov += (fov as f32 * 0.01 - self.fov) / self.spec6.anim_timer as f32;
            self.spec6.anim_timer -= 1;
        } else {
            // Following Player along x.
            self.interface_flags = (self.interface_flags as u16 & !HUD_MASK) as i16;
            // The lerp reads the eye just set, so it lands on eyePosCalc.y.
            self.eye = eye_pos_calc;
            self.eye.y = lerp_ceil_f(eye_pos_calc.y, self.eye.y, 0.5, 0.01);
            self.at = sph_geo_add(self.eye, at_offset);
        }
    }

    /// `Camera_Fixed1`: the eye eases to the bg camera's position and turns from there towards
    /// the bg camera's rotation; `at` is set along that turn (the market's balcony views).
    fn fixed1(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let key = self.cur();
            let v = |i: usize| d.value(key, i);
            let b = self.bg_cam_data(col);
            let f = &mut self.fixd;
            f.fixd1_eye_pos_target = b.pos_f();
            f.fixd1_eye_rot_target = b.rot;
            f.fixd1_rw_fov = b.fov;
            // GET_NEXT_SCALED_RO_DATA, GET_NEXT_RO_DATA.
            f.fixd1_unk_00 = v(0) as f32 * 0.01 * player_height;
            f.fixd1_lerp_step = v(1) as f32 * 0.01;
            f.fixd1_fov = v(2) as f32;
            f.fixd1_interface_field = v(3);
        }
        let f = &mut self.fixd;
        if f.fixd1_rw_fov == -1 {
            f.fixd1_rw_fov = (f.fixd1_fov * 100.0) as i16;
        } else if f.fixd1_rw_fov <= 360 {
            f.fixd1_rw_fov = f.fixd1_rw_fov.wrapping_mul(100);
        }
        self.interface_flags = self.fixd.fixd1_interface_field;
        if self.anim_state == 0 {
            self.anim_state += 1;
            self.func_80043b60(d);
            if self.fixd.fixd1_rw_fov != -1 {
                // CAM_DATA_SCALED.
                self.fixd.fixd1_fov = self.fixd.fixd1_rw_fov as f32 * 0.01;
            }
        }
        let f = self.fixd;
        let eye_at_offset = diff_to_sph_geo(self.eye, self.at);
        let mut eye = self.eye;
        lerp_ceil_vec3(f.fixd1_eye_pos_target, &mut eye, 0.1, 0.1, 0.2);
        self.eye = eye;
        let adjusted_pos = self.player_pos + Vec3::new(0.0, player_height, 0.0);
        self.dist = adjusted_pos.distance(self.eye);
        let eye_offset = VecSphGeo {
            r: self.dist,
            pitch: lerp_ceil_s(f.fixd1_eye_rot_target[0].wrapping_neg(), eye_at_offset.pitch, f.fixd1_lerp_step, 5),
            yaw: lerp_ceil_s(f.fixd1_eye_rot_target[1], eye_at_offset.yaw, f.fixd1_lerp_step, 5),
        };
        self.at = sph_geo_add(self.eye, eye_offset);
        self.eye_next = self.eye;
        self.fov = lerp_ceil_f(f.fixd1_fov, self.fov, f.fixd1_lerp_step, 0.01);
        self.roll = 0;
        self.at_lerp_step_scale = 0.0;
        self.pos_offset = self.at - self.player_pos;
    }

    /// `Camera_Fixed2`: the eye eases to the bg camera's position, `at` follows Player
    /// (`PIVOT_CRAWLSPACE`).
    fn fixed2(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let key = self.cur();
            let v = |i: usize| d.value(key, i);
            let y_normal = Self::y_normal(d, player_height);
            let f = &mut self.fixd;
            f.fixd2_y_offset = (v(0) as f32 * 0.01 * player_height) * y_normal;
            f.fixd2_eye_step_scale = v(1) as f32 * 0.01;
            f.fixd2_pos_step_scale = v(2) as f32 * 0.01;
            f.fixd2_fov = v(3) as f32;
            f.fixd2_interface_flags = v(4);
            f.fixd2_rw_fov = (f.fixd2_fov * 100.0) as i16;
            match bg_cam_func_data(col, self.bg_cam_index as i32) {
                Some(b) => {
                    f.fixd2_eye = b.pos_f();
                    if b.fov != -1 {
                        f.fixd2_rw_fov = b.fov;
                    }
                }
                None => f.fixd2_eye = self.eye,
            }
            if f.fixd2_rw_fov <= 360 {
                f.fixd2_rw_fov = f.fixd2_rw_fov.wrapping_mul(100);
            }
        }
        let f = self.fixd;
        self.interface_flags = f.fixd2_interface_flags;
        let pos_offset_target = Vec3::new(0.0, f.fixd2_y_offset + player_height, 0.0);
        let mut off = self.pos_offset;
        lerp_ceil_vec3(pos_offset_target, &mut off, f.fixd2_pos_step_scale, f.fixd2_pos_step_scale, 0.1);
        self.pos_offset = off;
        let at_target = self.player_pos + self.pos_offset;
        if self.anim_state == 0 {
            self.anim_state += 1;
            self.func_80043b60(d);
            if f.fixd2_interface_flags & 1 == 0 {
                self.eye = f.fixd2_eye;
                self.eye_next = f.fixd2_eye;
                self.at = at_target;
            }
        }
        let mut at = self.at;
        lerp_ceil_vec3(at_target, &mut at, f.fixd2_pos_step_scale, f.fixd2_pos_step_scale, 10.0);
        self.at = at;
        let mut eye_next = self.eye_next;
        lerp_ceil_vec3(f.fixd2_eye, &mut eye_next, f.fixd2_eye_step_scale, f.fixd2_eye_step_scale, 0.1);
        self.eye_next = eye_next;
        self.eye = self.eye_next;
        self.dist = self.at.distance(self.eye);
        self.roll = 0;
        self.xz_speed = 0.0;
        self.fov = f.fixd2_rw_fov as f32 * 0.01;
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, 1.0);
        self.pos_offset = self.at - self.player_pos;
    }

    /// `Camera_Fixed3` (`PREREND_FIXED`): the eye at the bg camera's position, looking along its
    /// rotation; nothing moves. `R_CAM_DATA(CAM_DATA_FOV)` is only a copy of the fov (the debug
    /// register editor aside).
    fn fixed3(&mut self, d: &CameraData, col: &CollisionContext) {
        let b = self.bg_cam_data(col);
        if matches!(self.anim_state, 0 | 10 | 20) {
            let flags = d.value(self.cur(), 0);
            let f = &mut self.fixd;
            f.fixd3_interface_flags = flags;
            self.eye_next = b.pos_f();
            self.eye = self.eye_next;
            self.view_cut = true;
            f.fixd3_rot = b.rot;
            f.fixd3_fov = b.fov;
            f.fixd3_room_image_override_bg_cam_index = b.flags;
            if f.fixd3_fov == -1 {
                f.fixd3_fov = 6000;
            }
            if f.fixd3_fov <= 360 {
                f.fixd3_fov = f.fixd3_fov.wrapping_mul(100);
            }
        }
        if self.anim_state == 0 {
            self.fixd.fixd3_upd_dir_timer = 5;
            self.anim_state += 1;
        }
        let f = &mut self.fixd;
        if b.flags != f.fixd3_room_image_override_bg_cam_index {
            // "camera: position change".
            f.fixd3_room_image_override_bg_cam_index = b.flags;
            f.fixd3_upd_dir_timer = 5;
        }
        if f.fixd3_upd_dir_timer > 0 {
            f.fixd3_upd_dir_timer -= 1;
            self.update_direction = true;
        } else {
            self.update_direction = false;
        }
        let at_sph = VecSphGeo { r: 150.0, yaw: f.fixd3_rot[1], pitch: f.fixd3_rot[0].wrapping_neg() };
        self.at = sph_geo_add(self.eye, at_sph);
        self.interface_flags = f.fixd3_interface_flags;
        self.roll = 0;
        self.fov = f.fixd3_fov as f32 * 0.01;
        self.at_lerp_step_scale = 0.0;
    }

    /// `Camera_Fixed4` (`PIVOT_IN_FRONT`): the eye eases to the bg camera's position and `at`
    /// turns to follow Player.
    fn fixed4(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let key = self.cur();
            let v = |i: usize| d.value(key, i);
            let y_normal = Self::y_normal(d, player_height);
            let f = &mut self.fixd;
            f.fixd4_y_offset = v(0) as f32 * 0.01 * player_height * y_normal;
            f.fixd4_speed_to_eye_pos = v(1) as f32 * 0.01;
            f.fixd4_follow_speed = v(2) as f32 * 0.01;
            f.fixd4_fov = v(3) as f32;
            f.fixd4_interface_flags = v(4);
            f.fixd4_eye_target = bg_cam_func_data(col, self.bg_cam_index as i32).map(|b| b.pos_f()).unwrap_or(self.eye);
        }
        self.interface_flags = self.fixd.fixd4_interface_flags;
        if self.anim_state == 0 {
            self.anim_state += 1;
            if self.fixd.fixd4_interface_flags & 4 == 0 {
                self.func_80043b60(d);
            }
            self.fixd.fixd4_rw_follow_speed = self.fixd.fixd4_follow_speed;
        }
        let f = self.fixd;
        self.eye_next += (f.fixd4_eye_target - self.eye_next) * f.fixd4_speed_to_eye_pos;
        self.eye = self.eye_next;
        let pos_offset_target = Vec3::new(0.0, f.fixd4_y_offset + player_height, 0.0);
        let mut off = self.pos_offset;
        lerp_ceil_vec3(pos_offset_target, &mut off, 0.1, 0.1, 0.1);
        self.pos_offset = off;
        let player_with_offset = self.player_pos + self.pos_offset;
        let at_target = self.at + (player_with_offset - self.at) * 0.5;
        let mut at_eye_next = diff_to_sph_geo(self.eye_next, self.at);
        let at_target_eye_next = diff_to_sph_geo(self.eye_next, at_target);
        at_eye_next.r += (at_target_eye_next.r - at_eye_next.r) * f.fixd4_rw_follow_speed;
        at_eye_next.pitch = lerp_ceil_s(at_target_eye_next.pitch, at_eye_next.pitch, f.fixd4_rw_follow_speed * self.speed_ratio, 0xA);
        at_eye_next.yaw = lerp_ceil_s(at_target_eye_next.yaw, at_eye_next.yaw, f.fixd4_rw_follow_speed * self.speed_ratio, 0xA);
        self.at = sph_geo_add(self.eye_next, at_eye_next);
        self.dist = self.at.distance(self.eye);
        self.roll = 0;
        self.fov = f.fixd4_fov;
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, 1.0);
    }

    /// `Camera_Data4` (`PIVOT_SHOP_BROWSING`): the eye at the bg camera, `at` along the eye's
    /// rotation plus `data2` / `data3` degrees when its flags say so. It's a shop's `shelves` it's at,
    /// if one says where.
    fn data4(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, shelves: Option<BgCamFuncData>) {
        let player_height = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            let key = self.cur();
            let v = |i: usize| d.value(key, i);
            let y_normal = Self::y_normal(d, player_height);
            let b = shelves.unwrap_or_else(|| self.bg_cam_data(col));
            let f = &mut self.fixd;
            f.data4_y_offset = v(0) as f32 * 0.01 * player_height * y_normal;
            f.data4_fov = v(1) as f32;
            f.data4_interface_flags = v(2);
            f.data4_eye_pos = b.pos_f();
            f.data4_eye_rot = b.rot;
            f.data4_rw_fov = b.fov;
            if b.fov != -1 {
                f.data4_fov = if f.data4_rw_fov <= 360 { f.data4_rw_fov as f32 } else { f.data4_rw_fov as f32 * 0.01 };
            }
            f.data4_flags = b.flags;
            self.eye = f.data4_eye_pos;
        }
        let f = self.fixd;
        self.interface_flags = f.data4_interface_flags;
        if self.anim_state == 0 {
            self.anim_state += 1;
            self.func_80043b60(d);
        }
        let eye_next_at = diff_to_sph_geo(self.at, self.eye_next);
        self.calc_at_default(d, &eye_next_at, f.data4_y_offset, false, p);
        let eye_at = diff_to_sph_geo(self.eye, self.at);
        let at_offset = VecSphGeo {
            r: eye_at.r,
            yaw: if f.data4_flags & 1 != 0 { cam_deg_to_binang(self.data2 as f32).wrapping_add(f.data4_eye_rot[1]) } else { eye_at.yaw },
            pitch: if f.data4_flags & 2 != 0 { cam_deg_to_binang(self.data3 as f32).wrapping_add(f.data4_eye_rot[0]) } else { eye_at.pitch },
        };
        self.at = sph_geo_add(self.eye, at_offset);
        let look_at = self.player_pos + Vec3::Y * player_height;
        self.dist = look_at.distance(self.eye);
        self.roll = 0;
        self.xz_speed = 0.0;
        self.fov = f.data4_fov;
        self.at_lerp_step_scale = 0.0;
    }

    /// `Camera_Unique0` (`START1`): the eye at the bg camera, `at` where its line of sight
    /// passes Player, until Player moves (or a button is pressed) after its timer; then back
    /// to the previous setting.
    fn unique0(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, input: &Input) {
        let y_offset = p.height();
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.uniq.uniq0_interface_flags = d.value(self.cur(), 0);
        }
        let player_with_offset = self.player_pos + Vec3::Y * y_offset;
        self.interface_flags = self.uniq.uniq0_interface_flags;
        if self.anim_state == 0 {
            self.func_80043b60(d);
            self.state_flags &= !4;
            let b = self.bg_cam_data(col);
            self.uniq.uniq0_eye_point = b.pos_f();
            self.eye = self.uniq.uniq0_eye_point;
            self.eye_next = self.eye;
            if b.fov != -1 {
                self.fov = if b.fov <= 360 { b.fov as f32 } else { b.fov as f32 * 0.01 };
            }
            // bgCamFuncData->timer, else the door parameters' timers.
            self.uniq.uniq0_anim_timer = if b.flags == -1 { self.door_params.timer1.wrapping_add(self.door_params.timer2) } else { b.flags };
            let at_player = VecSphGeo { r: player_with_offset.distance(self.eye), yaw: b.rot[1], pitch: b.rot[0].wrapping_neg() };
            self.uniq.uniq0_eye_dir = sph_geo_to_vec3(at_player);
            self.at = eng_collision::math3d::line_closest_to_point(self.uniq.uniq0_eye_point, self.uniq.uniq0_eye_dir, self.player_pos);
            self.uniq.uniq0_inital_pos = self.player_pos;
            self.anim_state += 1;
        }
        let cutscene = p.state1 & PLAYER_STATE1_29 != 0;
        if cutscene {
            self.uniq.uniq0_inital_pos = self.player_pos;
        }
        let leave = |s: &mut Self| {
            s.dist = s.at.distance(s.eye);
            s.pos_offset = s.at - s.player_pos;
            s.at_lerp_step_scale = 0.0;
        };
        if self.uniq.uniq0_interface_flags & 1 != 0 {
            if self.uniq.uniq0_anim_timer > 0 {
                self.uniq.uniq0_anim_timer -= 1;
                self.uniq.uniq0_inital_pos = self.player_pos;
            } else if !cutscene && (dist_xz(self.player_pos, self.uniq.uniq0_inital_pos) >= 10.0 || Self::any_button_pressed(input)) {
                leave(self);
                self.state_flags |= 4;
                let prev = self.prev_setting;
                self.change_setting_flags(d, prev, 2);
            }
        } else {
            if self.uniq.uniq0_anim_timer > 0 {
                self.uniq.uniq0_anim_timer -= 1;
                if self.uniq.uniq0_anim_timer == 0 {
                    self.interface_flags = 0;
                }
            } else {
                self.uniq.uniq0_inital_pos = self.player_pos;
            }
            if !cutscene && (0.001 < self.xz_speed || Self::any_button_pressed(input)) {
                leave(self);
                let prev = self.prev_setting;
                self.change_setting_flags(d, prev, 2);
                self.state_flags |= 4;
            }
        }
    }

    /// `Camera_Unique2` (`SCENE_TRANSITION`, and hanging): `at` follows Player, the eye keeps
    /// `distTarget` away.
    fn unique2(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView) {
        let player_height = p.height();
        let eye_at = diff_to_sph_geo(self.at, self.eye);
        if matches!(self.anim_state, 0 | 10 | 20) {
            let key = self.cur();
            let v = |i: usize| d.value(key, i);
            let y_normal = Self::y_normal(d, player_height);
            let u = &mut self.uniq;
            u.uniq2_y_offset = v(0) as f32 * 0.01 * player_height * y_normal;
            u.uniq2_dist_target = v(1) as f32;
            u.uniq2_fov_target = v(2) as f32;
            u.uniq2_interface_flags = v(3);
        }
        let u = self.uniq;
        self.interface_flags = u.uniq2_interface_flags;
        if self.anim_state == 0 || self.uniq.uniq2_unk_04 != u.uniq2_interface_flags {
            self.uniq.uniq2_unk_04 = u.uniq2_interface_flags;
        }
        if self.anim_state == 0 {
            self.anim_state = 1;
            self.func_80043b60(d);
            self.uniq.uniq2_unk_00 = 200.0;
            if u.uniq2_interface_flags & 0x10 != 0 {
                self.state_flags &= !4;
            }
        }
        let player_pos = self.player_pos;
        let rate = if u.uniq2_interface_flags & 1 != 0 { 1.0 } else { self.speed_ratio };
        self.at.x += (player_pos.x - self.at.x) * (rate * 0.6);
        self.at.y += ((player_pos.y + player_height + u.uniq2_y_offset) - self.at.y) * 0.4;
        self.at.z += (player_pos.z - self.at.z) * (rate * 0.6);
        // unk_00: unused.
        self.uniq.uniq2_unk_00 += (2.0 - self.uniq.uniq2_unk_00) * 0.05;
        if u.uniq2_interface_flags & 1 != 0 {
            let mut eye_offset = diff_to_sph_geo(self.at, self.eye_next);
            eye_offset.r = u.uniq2_dist_target;
            let target = sph_geo_add(self.at, eye_offset);
            let mut eye = self.eye;
            lerp_ceil_vec3(target, &mut eye, 0.25, 0.25, 0.2);
            self.eye = eye;
        } else if u.uniq2_interface_flags & 2 != 0 {
            if dist_xz(self.at, self.eye_next) < u.uniq2_dist_target {
                let mut eye_offset = diff_to_sph_geo(self.at, self.eye_next);
                eye_offset.yaw = lerp_ceil_s(eye_offset.yaw, eye_at.yaw, 0.1, 0xA);
                eye_offset.r = u.uniq2_dist_target;
                eye_offset.pitch = 0;
                self.eye = sph_geo_add(self.at, eye_offset);
                self.eye.y = self.eye_next.y;
            } else {
                let mut eye = self.eye;
                lerp_ceil_vec3(self.eye_next, &mut eye, 0.25, 0.25, 0.2);
                self.eye = eye;
            }
        }
        let mut eye = self.eye;
        Self::bg_check(col, self.at, &mut eye);
        self.eye = eye;
        self.dist = self.at.distance(self.eye);
        self.roll = 0;
        self.fov = lerp_ceil_f(u.uniq2_fov_target, self.fov, 0.2, 0.1);
        self.at_lerp_step_scale = self.clamp_lerp_scale(d, 1.0);
    }

    /// `Camera_Unique3` (`DOOR0`): the bg camera's view while the door parameters' timers run,
    /// then back to the previous setting once Player is through (`stateFlags & 8`) and moves.
    fn unique3(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, input: &Input) {
        let player_height = p.height();
        self.state_flags &= !0x10;
        if matches!(self.anim_state, 0 | 10 | 20) {
            let key = self.cur();
            let v = |i: usize| d.value(key, i);
            let y_normal = Self::y_normal(d, player_height);
            let u = &mut self.uniq;
            u.uniq3_y_offset = v(0) as f32 * 0.01 * player_height * y_normal;
            u.uniq3_fov = v(1) as f32;
            u.uniq3_interface_flags = v(2);
        }
        let u = self.uniq;
        self.interface_flags = u.uniq3_interface_flags;
        let mut state = self.anim_state;
        // The C's switch falls through from each case into the next.
        if state == 0 {
            self.func_80043b60(d);
            self.state_flags &= !(0x8 | 0x4);
            self.uniq.uniq3_initial_fov = self.fov;
            self.uniq.uniq3_initial_dist = self.at.distance(self.eye);
            self.anim_state += 1;
            state = 1;
        }
        if state == 1 {
            let t = self.door_params.timer1;
            self.door_params.timer1 = t.wrapping_sub(1);
            if t > 0 {
                return;
            }
            let b = self.bg_cam_data(col);
            self.eye_next = b.pos_f();
            self.eye = self.eye_next;
            self.at = sph_geo_add(self.eye, VecSphGeo { r: 100.0, yaw: b.rot[1], pitch: b.rot[0].wrapping_neg() });
            self.anim_state += 1;
            state = 2;
        }
        if state == 2 {
            if u.uniq3_interface_flags & 4 != 0 {
                self.at = self.player_pos + Vec3::Y * (player_height + u.uniq3_y_offset);
            }
            let t = self.door_params.timer2;
            self.door_params.timer2 = t.wrapping_sub(1);
            if t > 0 {
                return;
            }
            self.anim_state += 1;
            state = 3;
        }
        if state == 3 {
            self.state_flags |= 0x400 | 0x10;
            if self.state_flags & 8 == 0 {
                return;
            }
            self.anim_state += 1;
            state = 4;
        }
        if state == 4 {
            if u.uniq3_interface_flags & 2 != 0 {
                self.state_flags |= 4;
                self.state_flags &= !8;
                self.change_setting_flags(d, CAM_SET_PIVOT_IN_FRONT, 2);
                return;
            }
            self.door_params.timer3 = 5;
            if !(self.xz_speed > 0.001 || Self::any_button_pressed(input)) {
                return;
            }
            self.anim_state += 1;
            state = 5;
        }
        if state == 5 {
            self.fov = lerp_ceil_f(self.uniq.uniq3_initial_fov, self.fov, 0.4, 0.1);
            let mut sp60 = diff_to_sph_geo(self.at, self.eye);
            sp60.r = lerp_ceil_f(100.0, sp60.r, 0.4, 0.1);
            self.eye_next = sph_geo_add(self.at, sp60);
            self.eye = self.eye_next;
            let t = self.door_params.timer3;
            self.door_params.timer3 = t.wrapping_sub(1);
            if t > 0 {
                return;
            }
            self.anim_state += 1;
        }
        // default:
        self.state_flags |= 4;
        self.state_flags &= !8;
        self.fov = u.uniq3_fov;
        let prev = self.prev_setting;
        self.change_setting_flags(d, prev, 2);
        self.at_lerp_step_scale = 0.0;
        self.pos_offset = self.at - self.player_pos;
    }

    /// `Camera_Unique6` (`FREE0`): nothing moves the eye or `at` (actors set them with
    /// `Camera_SetViewParam`); only the distance and offset follow Player.
    fn unique6(&mut self, d: &CameraData, p: &PlayerView) {
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.uniq.uniq6_interface_flags = d.value(self.cur(), 0);
        }
        self.interface_flags = self.uniq.uniq6_interface_flags;
        if self.anim_state == 0 {
            self.anim_state += 1;
            self.func_80043abc(d);
        }
        let head = self.player_pos + Vec3::Y * p.height();
        self.dist = head.distance(self.eye);
        self.pos_offset = self.at - self.player_pos;
        if self.uniq.uniq6_interface_flags & 1 != 0 && self.timer > 0 {
            self.timer -= 1;
        }
    }

    /// `Camera_Unique7` (`PREREND_PIVOT`): the eye at the bg camera's position, turning to
    /// look at Player.
    fn unique7(&mut self, d: &CameraData, col: &CollisionContext) {
        if matches!(self.anim_state, 0 | 10 | 20) {
            self.uniq.uniq7_fov = d.value(self.cur(), 0) as f32;
            self.uniq.uniq7_interface_flags = d.value(self.cur(), 1);
        }
        let b = self.bg_cam_data(col);
        self.eye_next = b.pos_f();
        self.eye = self.eye_next;
        let mut player_pos_eye_offset = diff_to_sph_geo(self.eye, self.player_pos);
        // The fov is set to 60 below whatever this gives.
        let mut fov = b.fov;
        if fov == -1 {
            fov = (self.uniq.uniq7_fov * 100.0) as i16;
        }
        if fov <= 360 {
            fov = fov.wrapping_mul(100);
        }
        self.interface_flags = self.uniq.uniq7_interface_flags;
        if self.anim_state == 0 {
            self.anim_state += 1;
            self.fov = fov as f32 * 0.01;
            self.at_lerp_step_scale = 0.0;
            self.roll = 0;
            self.uniq.uniq7_unk_00_x = player_pos_eye_offset.yaw;
        }
        self.fov = 60.0;
        // 0x7D0 ~ 10.98 degrees; rwData->unk_00.x is never read.
        self.uniq.uniq7_unk_00_x = lerp_floor_s(player_pos_eye_offset.yaw, self.uniq.uniq7_unk_00_x, 0.4, 0x7D0);
        player_pos_eye_offset.pitch = (b.rot[0].wrapping_neg() as f32 * cos_s(player_pos_eye_offset.yaw.wrapping_sub(b.rot[1]))) as i16;
        self.at = sph_geo_add(self.eye, player_pos_eye_offset);
        self.state_flags |= 0x400;
    }

    /// `Camera_Special9` (`DOORC`): through a door. The eye jumps to one side of the door (or
    /// the bg camera) after `timer1`, follows Player through for `timer2` and `timer3`, then
    /// returns to the previous setting once Player moves or a button is pressed.
    fn special9(&mut self, d: &CameraData, col: &CollisionContext, p: &PlayerView, door: Option<(Vec3, [i16; 3])>, frames: u32, input: &Input) {
        let player_y_offset = p.height();
        self.state_flags &= !0x10;
        let y_normal = Self::y_normal(d, player_y_offset);
        if matches!(self.anim_state, 0 | 10 | 20) {
            let key = self.cur();
            let v = |i: usize| d.value(key, i);
            let u = &mut self.uniq;
            u.spec9_y_offset = v(0) as f32 * 0.01 * player_y_offset * y_normal;
            u.spec9_unk_04 = v(1) as f32;
            u.spec9_interface_flags = v(2);
        }
        let u = self.uniq;
        // The door's position and shape rotation, else Player's raised by the offset, pitch 0.
        let (_adj_pos, adj_rot) = match door.filter(|_| self.door_params.door_actor.is_some()) {
            Some((pos, rot)) => (pos, rot),
            None => (self.player_pos + Vec3::Y * (player_y_offset + u.spec9_y_offset), [0, self.player_rot_y, 0]),
        };
        let at_eye_offset_geo = diff_to_sph_geo(self.at, self.eye);
        self.interface_flags = u.spec9_interface_flags;
        let mut state = self.anim_state;
        if state == 0 {
            self.state_flags &= !(0x4 | 0x2);
            self.anim_state += 1;
            // ABS on the int difference of the two s16 yaws.
            self.uniq.spec9_target_yaw = if (self.player_rot_y as i32 - adj_rot[1] as i32).abs() >= 0x4000 { adj_rot[1].wrapping_sub(0x7FFF) } else { adj_rot[1] };
            state = 1;
        }
        if state == 1 {
            self.door_params.timer1 = self.door_params.timer1.wrapping_sub(1);
            if self.door_params.timer1 > 0 {
                return self.special9_end(player_y_offset);
            }
            self.anim_state += 1;
            if u.spec9_interface_flags & 1 != 0 {
                let b = self.bg_cam_data(col);
                self.eye_next = b.pos_f();
                self.eye = self.eye_next;
            } else {
                // 0xE38 ~ 20 degrees, 0xAAA ~ 15 degrees.
                let mut yaw: i16 = if frames & 1 != 0 { 0xAAA } else { -0xAAA };
                let mut eye_adjustment = VecSphGeo { pitch: 0xE38, yaw: self.uniq.spec9_target_yaw.wrapping_add(yaw), r: 200.0 * y_normal };
                self.eye_next = sph_geo_add(self.at, eye_adjustment);
                self.eye = self.eye_next;
                if Self::check_oob(col, self.eye, self.player_pos) {
                    yaw = yaw.wrapping_neg();
                    eye_adjustment.yaw = self.uniq.spec9_target_yaw.wrapping_add(yaw);
                    self.eye_next = sph_geo_add(self.at, eye_adjustment);
                    self.eye = self.eye_next;
                }
            }
            state = 2;
        }
        if state == 2 {
            let sp_ac = self.player_pos + Vec3::Y * (player_y_offset + u.spec9_y_offset);
            let mut at = self.at;
            lerp_ceil_vec3(sp_ac, &mut at, 0.25, 0.25, 0.1);
            self.at = at;
            self.door_params.timer2 = self.door_params.timer2.wrapping_sub(1);
            if self.door_params.timer2 > 0 {
                return self.special9_end(player_y_offset);
            }
            self.anim_state += 1;
            self.uniq.spec9_target_yaw = self.uniq.spec9_target_yaw.wrapping_sub(0x7FFF);
            state = 3;
        }
        if state == 3 {
            let sp_ac = self.player_pos + Vec3::Y * (player_y_offset + u.spec9_y_offset);
            let mut at = self.at;
            lerp_ceil_vec3(sp_ac, &mut at, 0.5, 0.5, 0.1);
            self.at = at;
            let eye_adjustment = VecSphGeo {
                pitch: lerp_ceil_s(0xAAA, at_eye_offset_geo.pitch, 0.3, 0xA),
                yaw: lerp_ceil_s(self.uniq.spec9_target_yaw, at_eye_offset_geo.yaw, 0.3, 0xA),
                r: lerp_ceil_f(60.0, at_eye_offset_geo.r, 0.3, 1.0),
            };
            self.eye_next = sph_geo_add(self.at, eye_adjustment);
            self.eye = self.eye_next;
            self.door_params.timer3 = self.door_params.timer3.wrapping_sub(1);
            if self.door_params.timer3 > 0 {
                return self.special9_end(player_y_offset);
            }
            self.anim_state += 1;
            state = 4;
        }
        if state == 4 {
            self.anim_state += 1;
        }
        // default:
        self.state_flags |= 0x400 | 0x10;
        self.interface_flags = 0;
        if self.xz_speed > 0.001 || Self::any_button_pressed(input) || u.spec9_interface_flags & 0x8 != 0 {
            let prev = self.prev_setting;
            self.change_setting_flags(d, prev, 2);
            self.state_flags |= 0x4 | 0x2;
        }
        self.special9_end(player_y_offset);
    }

    /// The end of `Camera_Special9`, after its switch.
    fn special9_end(&mut self, player_y_offset: f32) {
        let head = self.player_pos + Vec3::Y * player_y_offset;
        self.dist = head.distance(self.eye);
        self.pos_offset = self.at - self.player_pos;
    }

    /// Normal1's distance limits for this Player (read-only data after a reload).
    pub fn dist_limits(&self) -> (f32, f32) {
        (self.ro.dist_min, self.ro.dist_max)
    }
}

/// `Camera_CalcSlopeYAdj`.
fn calc_slope_y_adj(floor_norm: Vec3, player_y_rot: i16, eye_at_yaw: i16, adj: f32) -> f32 {
    let s = vec3_to_sph_geo(floor_norm);
    let tmp = cos_s(s.pitch) * cos_s(player_y_rot.wrapping_sub(s.yaw));
    (tmp.abs() * adj) * cos_s(player_y_rot.wrapping_sub(eye_at_yaw))
}

/// `Camera_CalcUpFromPitchYawRoll`.
pub fn calc_up(pitch: i16, yaw: i16, roll: i16) -> Vec3 {
    let (sp, cp, sy, cy) = (sin_s(pitch), cos_s(pitch), sin_s(yaw), cos_s(yaw));
    let (sr, cr) = (sin_s(roll.wrapping_neg()), cos_s(roll.wrapping_neg()));
    let u = Vec3::new(cp * sy, sp, cp * cy);
    let r1 = Vec3::new((1.0 - u.x * u.x) * cr + u.x * u.x, u.x * u.y * (1.0 - cr) - u.z * sr, u.z * u.x * (1.0 - cr) + u.y * sr);
    let r2 = Vec3::new(u.x * u.y * (1.0 - cr) + u.z * sr, (1.0 - u.y * u.y) * cr + u.y * u.y, u.y * u.z * (1.0 - cr) - u.x * sr);
    let r3 = Vec3::new(u.z * u.x * (1.0 - cr) - u.y * sr, u.y * u.z * (1.0 - cr) + u.x * sr, (1.0 - u.z * u.z) * cr + u.z * u.z);
    let base = Vec3::new(-sp * sy, cp, -sp * cy);
    Vec3::new(base.dot(r1), base.dot(r2), base.dot(r3))
}

// ---------------------------------------------------------------------------------------------
// The spikes' follow camera (not a game camera; F3 in the sandbox)
// ---------------------------------------------------------------------------------------------

/// Simple third-person follow camera, rotated with C-left / C-right.
#[derive(Debug, Clone, Copy)]
pub struct FollowCamera {
    /// Point the camera looks at.
    pub at: Vec3,
    /// Orbit yaw: direction from `at` to the eye, radians (0 = eye on +z side).
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    /// Height of the look-at point above Player's feet.
    pub height: f32,
}

impl FollowCamera {
    pub fn behind(pos: Vec3, facing: i16, adult: bool) -> FollowCamera {
        let height = if adult { 45.0 } else { 30.0 };
        // Eye behind Player: opposite the facing direction.
        let yaw = binang_to_rad(facing) + std::f32::consts::PI;
        FollowCamera { at: pos + Vec3::Y * height, yaw, pitch: 0.28, distance: if adult { 260.0 } else { 200.0 }, height }
    }

    pub fn eye(&self) -> Vec3 {
        let dir = Vec3::new(self.pitch.cos() * self.yaw.sin(), self.pitch.sin(), self.pitch.cos() * self.yaw.cos());
        self.at + dir * self.distance
    }

    /// `Camera_GetInputDirYaw`: `inputDir.y = atEyeGeo.yaw - 0x7FFF`, i.e. the yaw the
    /// camera looks along.
    pub fn input_dir_yaw(&self) -> i16 {
        rad_to_binang(self.yaw).wrapping_sub(0x7FFF)
    }

    /// One game frame: C-left/right orbit at 6° per frame, the look-at point follows Player
    /// with lag, and the orbit drifts behind Player while running.
    pub fn update(&mut self, input: &Input, player_pos: Vec3, player_facing: i16, speed: f32) {
        let step = 6f32.to_radians();
        if input.cur.held(BTN_CLEFT) {
            self.yaw += step;
        }
        if input.cur.held(BTN_CRIGHT) {
            self.yaw -= step;
        }
        let target = player_pos + Vec3::Y * self.height;
        self.at += (target - self.at) * 0.35;
        if speed > 1.0 && !input.cur.held(BTN_CLEFT) && !input.cur.held(BTN_CRIGHT) {
            let behind = binang_to_rad(player_facing) + std::f32::consts::PI;
            let mut d = (behind - self.yaw) % std::f32::consts::TAU;
            if d > std::f32::consts::PI {
                d -= std::f32::consts::TAU;
            } else if d < -std::f32::consts::PI {
                d += std::f32::consts::TAU;
            }
            // Only swing when Player runs roughly away from or across the view, not at it.
            if d.abs() < 2.4 {
                self.yaw += d * 0.02 * (speed / 6.0).min(1.0);
            }
        }
        self.yaw %= std::f32::consts::TAU;
    }
}

/// Which camera drives Player and the view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraKind {
    /// `z_camera.c` (`Camera_Normal1`).
    Game,
    /// Spike 03's follow camera (C-left / C-right orbit).
    Follow,
}

/// The view a camera produced this frame.
#[derive(Debug, Clone, Copy)]
pub struct CamView {
    pub eye: Vec3,
    pub at: Vec3,
    /// Vertical field of view, degrees.
    pub fov: f32,
    /// `View_LookAt`'s up (`Camera_Update`'s `viewUp`): the world's Y unless the view is rolled
    /// (`view_up`).
    pub up: Vec3,
}

impl CamView {
    /// A view from `eye` to `at` with the world's Y up.
    pub fn new(eye: Vec3, at: Vec3, fov: f32) -> CamView {
        CamView { eye, at, fov, up: Vec3::Y }
    }

    /// `View_LookAt`'s viewing matrix (`guLookAt`).
    pub fn look_at(&self) -> glam::Mat4 {
        glam::camera::rh::view::look_at_mat4(self.eye, self.at, self.up)
    }
}

/// `up` as the view from `eye` to `at` uses it (`guLookAt`): the world's Y when `up` lies in the
/// vertical plane through the view on its upper side, which gives the same viewing matrix
/// (`guLookAt` takes only the side vector, the view's direction across `up`, from it), else `up`
/// itself: a roll (a camera's `roll`, a quake's up yaw, `Play_SetCameraAtEyeUp`). Kept as Y in the
/// first case so the matrix is the one every view had before the up was modelled.
///
/// "In the plane" is within `VIEW_UP_ROLL_EPSILON`: `Camera_Update` makes its up from the eye-at
/// angles as binary angles (`OLib_Vec3fDiffToVecGeo`), so the up of a view that doesn't roll sits
/// a hair off that plane, a roll of a few thousandths of a degree the game draws too and no one
/// sees; kept as Y.
pub fn view_up(eye: Vec3, at: Vec3, up: Vec3) -> Vec3 {
    let dir = (at - eye).normalize_or_zero();
    let side = dir.cross(Vec3::Y);
    if side.length_squared() < 1e-8 || up.length_squared() < 1e-8 {
        return Vec3::Y;
    }
    let up_n = up.normalize();
    if up_n.dot(side.normalize()).abs() < VIEW_UP_ROLL_EPSILON && up_n.y > 0.0 { Vec3::Y } else { up }
}

/// The sine of the largest roll `view_up` keeps as no roll: 0.1°.
pub const VIEW_UP_ROLL_EPSILON: f32 = 0.001_745;

#[cfg(test)]
mod tests;
