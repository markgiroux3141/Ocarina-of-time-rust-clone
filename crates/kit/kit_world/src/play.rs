//! `PlayState` (`z_play.c`): everything in play, and the frame.
//!
//! ## The frame
//!
//! `PlayState::tick_with` runs one game frame (20 Hz, `R_UPDATE_RATE` 3) in the decomp's order
//! (`Play_Update`, then the state `Play_Draw` leaves behind):
//!
//! 1. The transition (`crate::play_scene`: a scene's fade in or out), `Object_UpdateEntries`,
//!    `gameplayFrames++`, the frame's input, a room load finishing (`Room_ProcessRoomRequest`), and the
//!    collision check over what the actors registered last frame (`CollisionCheck_AT`, `_OC`,
//!    `_Damage`, then `_ClearContext`; `crate::collision_check`).
//! 2. `Actor_UpdateAll`:
//!    - first the room's actor list, if a room just loaded (`numSetupActors`);
//!    - for each category in order (switch, BG, player, explosive, NPC, enemy, prop, item
//!      action, misc, boss, door, chest), each actor newest first: `prevPos`, the distances
//!      and yaw to Player, then its update if it's due (`freezeTimer` 0, `ACTOR_FLAG_UPDATE_CULLING_DISABLED` or
//!      `ACTOR_FLAG_INSIDE_CULLING_VOLUME`), then `CollisionCheck_ResetDamage`. Killed actors are deleted, actors
//!      waiting for their object initialise once it's loaded (and skip this frame), and actors
//!      whose object went are killed.
//!      Player updates in its category, before the later ones, so they see where it went;
//!    - after the BG category, `DynaPoly_UpdateContext`;
//!    - the target context (`Attention_Update`), with `viewProjectionMtxF` from the last drawn
//!      frame;
//!    - `DynaPoly_UpdateBgActorTransforms`.
//! 3. `Message_Update` (`crate::message`), then `Interface_Update` (`crate::interface`: the
//!    buttons' status, the alpha fades, the health and rupee counters, the A button's flip).
//! 4. `AnimTaskQueue_Update`: every actor's queued animation requests (Player's joint copies,
//!    blends and root motion).
//! 5. `Letterbox_Update`, the screen's flash (`transitionFadeFlash`), then the cameras: the
//!    spikes' follow camera, and `Camera_Update` (in the mode Player asked for during its
//!    update), which sets the letterbox's next target and the interface's alpha type
//!    (`Camera_UpdateInterface`).
//! 6. What `Play_Draw` changes: each actor's draw-time state (Player's foot IK writes into its
//!    joint table, so it's done once per game frame, not per rendered frame), the scene draw
//!    config (`Scene_Draw`: this frame's texture scrolls and colours), the view the next
//!    frame's target context reads, a second `Camera_Update` if the camera asked for one
//!    (`view.unk_124`), and what the reticle and the message box draw (`Attention_Draw` in
//!    `Interface_Draw`, then `Message_Draw`).
//! 7. Without a scene from the pack (the test course), the sandbox's void-out: below y −2000,
//!    Player respawns. In a scene Player's own exit and void checks do this.
//! 8. The render state of every actor and the camera is captured for blending.
//! 9. If the transition ended the scene, `Play_Init` for the next entrance replaces this play
//!    state (`PlayState::reinit`).
//!
//! While the game over menu is up (`IS_PAUSED`, `crate::kaleido`), steps 1's collision check and
//! 2 don't run, nor the cameras; its states run in `Message_Update`'s place. While a game over is
//! on otherwise (`crate::game_over`), `GameOver_Update` does. For four frames after an enemy's
//! finishing blow (`actorCtx.freezeFlashTimer`) the actors and cutscenes stop and the screen
//! flashes.
//!
//! The spikes' `World` ran step 3 and the foot IK right after Player's own update, and the
//! target context after the cameras with the new view. Moving them to where the decomp has
//! them changed none of the golden traces or renders, nor any test.
//!
//! ## Rendering
//!
//! - **Blending:** the renderer runs at the display rate and blends between the last two
//!   captured frames (`render_frame`). Each actor's `RenderState` is generic: position,
//!   rotation, scale, an optional joint table, and extra angles, values and switches the
//!   actor's draw function interprets. An actor that teleported (spawned, respawned) isn't
//!   blended.
//! - **Drawing:** `draw` asks every actor for its draws from its blended state, into OPA and
//!   XLU lists (`eng_gfx::DrawLists`), in `Actor_DrawAll` order, then into the overlay the
//!   HUD (`Interface_Draw`, once `Play_Init` has run `Interface_Init`) either side of the
//!   target reticle, and the message box (docs/adr/0017-interface-sprites.md).

use std::sync::Arc;

use eng_collision::bgcheck::CollisionContext;
use eng_gfx::DrawLists;
use eng_input::pad::{Input, PadMgr, PadState};
use glam::{Mat4, Vec3};

use crate::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, ACTOR_FLAG_INSIDE_CULLING_VOLUME, Actor};
use crate::actor_ctx::{ACTORCAT_BG, ACTORCAT_MAX, ActorContext, ActorHandle, ActorImpl};
use crate::camera::{CAM_ID_MAIN, CAM_ID_NONE, CAM_ID_SUB_FIRST, CAM_STAT_ACTIVE, CAM_STAT_UNK100, CamFrame, CamView, CameraGlobals, CameraKind, FollowCamera, GameCamera, NUM_CAMS, PlayerView};
use crate::collision_check::{ColliderShape, CollisionCheckContext};
use crate::data::GameData;
use crate::interface::InterfaceContext;
use crate::letterbox::Letterbox;
use crate::message::{MessageContext, MessageTable, MsgFrame};
use crate::message_text::{LAST_NEW_TEXT_ID, TextOverride};
use crate::object_ctx::ObjectContext;
use crate::play_scene::{GameAssets, SceneState, TransitionState};
use crate::player_lib::PlayerRules;
use crate::room::RoomContext;
use crate::save::SaveContext;
use crate::scene::ActorEntry;
use crate::spawn::{InitLink, SceneFlags, Uninit};
use crate::target::{TargetCtx, TargetFrame};
use crate::transition::TRANS_MODE_OFF;

/// `PLAYER_STATE1_21`: climbing (a ladder or a vine wall).
pub const PLAYER_STATE1_21: u32 = 1 << 21;
/// `PLAYER_STATE1_27`: in water (swimming).
pub const PLAYER_STATE1_27: u32 = 1 << 27;

/// How long Link takes to shut his eyes, and to open them again (`shut_eyes`), in updates.
const LIDS: i16 = 7;

// `PlayerEnvHazard` (`player.h`).
pub const PLAYER_ENV_HAZARD_NONE: u8 = 0;
pub const PLAYER_ENV_HAZARD_HOTROOM: u8 = 1;
pub const PLAYER_ENV_HAZARD_UNDERWATER_FLOOR: u8 = 2;
pub const PLAYER_ENV_HAZARD_SWIMMING: u8 = 3;
pub const PLAYER_ENV_HAZARD_UNDERWATER_FREE: u8 = 4;

/// `VIEWPOINT_*` (`camera.h`): none, the locked bg camera (`BGCAM_INDEX_TOGGLE_LOCKED` + 1)
/// and the pivot one (`BGCAM_INDEX_TOGGLE_PIVOT` + 1).
pub const VIEWPOINT_NONE: u8 = 0;
pub const VIEWPOINT_LOCKED: u8 = 1;
pub const VIEWPOINT_PIVOT: u8 = 2;

/// The draw lists actors submit into.
pub type DrawOut = DrawLists;

/// Meshes the app builds itself rather than loading from the pack.
pub mod builtin {
    /// The sandbox's dummy target: a box 30 wide and 60 high.
    pub const TARGET_BOX: &str = "builtin/target_box";
    /// An actor that isn't ported yet (`spawn::Placeholder`, with `Debug::placeholders`).
    pub const PLACEHOLDER: &str = "builtin/placeholder";
}

/// Where the frame is seen from, for draw code that faces the camera.
#[derive(Debug, Clone, Copy)]
pub struct ViewInfo {
    pub eye: Vec3,
    /// `play->billboardMtxF`: the view's rotation, inverted, so a mesh multiplied by it faces
    /// the camera (the lists that `gSPMatrix` segment 1).
    pub billboard: Mat4,
}

impl ViewInfo {
    /// From the view matrix: `billboardMtxF` is `view.viewing` without its translation,
    /// transposed.
    pub fn new(eye: Vec3, view: Mat4) -> ViewInfo {
        ViewInfo { eye, billboard: Mat4::from_mat3(glam::Mat3::from_mat4(view).transpose()) }
    }
}

/// What the renderer blends between two game frames for one actor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenderState {
    pub pos: Vec3,
    /// Shape rotation.
    pub rot: [i16; 3],
    pub scale: Vec3,
    /// A skeleton's joint table (entry 0 the root translation).
    pub joints: Option<eng_anim::anim::JointTable>,
    /// `shape.yOffset` (model units: `Actor_Draw` adds it times `scale.y`).
    pub y_offset: f32,
    /// Blended the short way round (binary angles).
    pub angles: Vec<i16>,
    /// Blended linearly.
    pub values: Vec<f32>,
    /// Switched halfway.
    pub switches: Vec<u32>,
    /// Don't blend into this state.
    pub teleported: bool,
    /// `colorFilterParams` and `colorFilterTimer` (`Actor_Draw`'s tint), as the frame left them.
    pub color_filter: (u16, u8),
    /// The shape's shadow (`crate::shadow`), when it has one.
    pub shadow: Option<crate::shadow::ShadowRs>,
}

/// `a` to `b` by `t`, the short way round.
fn lerp_angle(a: i16, b: i16, t: f32) -> i16 {
    a.wrapping_add((b.wrapping_sub(a) as f32 * t) as i16)
}

impl RenderState {
    /// Position, shape rotation and scale of an actor.
    pub fn of(a: &Actor) -> RenderState {
        RenderState {
            pos: a.world_pos,
            rot: [a.shape_rot.x, a.shape_rot.y, a.shape_rot.z],
            scale: a.scale,
            y_offset: a.shape_y_offset,
            teleported: a.teleported,
            shadow: (a.shape_shadow_draw != crate::shadow::ShadowDraw::None).then_some(crate::shadow::ShadowRs {
                draw: a.shape_shadow_draw,
                scale: a.shape_shadow_scale,
                alpha: a.shape_shadow_alpha,
                floor_height: a.floor_height,
                floor_poly: a.floor_poly,
                feet_pos: a.shape_feet_pos,
                feet_floor: None,
            }),
            ..Default::default()
        }
    }

    /// Blends towards `next` by `t` in 0..1.
    pub fn lerp(&self, next: &RenderState, t: f32) -> RenderState {
        if next.teleported {
            return next.clone();
        }
        RenderState {
            pos: self.pos.lerp(next.pos, t),
            rot: [0, 1, 2].map(|k| lerp_angle(self.rot[k], next.rot[k], t)),
            scale: self.scale.lerp(next.scale, t),
            y_offset: self.y_offset + (next.y_offset - self.y_offset) * t,
            joints: match (&self.joints, &next.joints) {
                (Some(a), Some(b)) => Some(a.lerp(b, t)),
                (_, b) => b.clone(),
            },
            // Extras of another shape (the actor was an `Uninit` last frame) aren't blended.
            angles: if self.angles.len() == next.angles.len() {
                self.angles.iter().zip(&next.angles).map(|(&a, &b)| lerp_angle(a, b, t)).collect()
            } else {
                next.angles.clone()
            },
            values: if self.values.len() == next.values.len() {
                self.values.iter().zip(&next.values).map(|(&a, &b)| a + (b - a) * t).collect()
            } else {
                next.values.clone()
            },
            switches: if t < 0.5 && self.switches.len() == next.switches.len() { self.switches.clone() } else { next.switches.clone() },
            teleported: false,
            color_filter: next.color_filter,
            shadow: match (&self.shadow, &next.shadow) {
                (Some(a), Some(b)) => Some(a.lerp(b, t)),
                (_, b) => *b,
            },
        }
    }
}

/// The blended state of a frame: every actor's, and the camera's.
#[derive(Debug, Clone)]
pub struct RenderFrame {
    /// In `Actor_DrawAll` order.
    pub actors: Vec<(ActorHandle, RenderState)>,
    /// With the Lens of Truth on, the room's `lensMode` (`crate::lens`), and the actors
    /// `Actor_DrawLensActors` draws.
    pub lens: Option<u8>,
    pub lens_actors: Vec<(ActorHandle, RenderState)>,
    pub view: CamView,
    /// The spike's follow camera, for its own render mode.
    pub follow: FollowCamera,
    /// The letterbox bars' height in rows of the 240-row frame (`Letterbox_GetSize`, blended).
    pub letterbox: f32,
    /// The view cut to this frame's (another camera became active, or the active one was put
    /// somewhere new at once: `GameCamera::view_cut`): it isn't blended from the last frame's.
    pub view_cut: bool,
    /// The time the place's trees have (`crate::copies::Shown::clock`).
    pub copies_clock: f32,
}

impl RenderFrame {
    pub fn lerp(&self, next: &RenderFrame, t: f32) -> RenderFrame {
        let mut follow = self.follow;
        follow.at = self.follow.at.lerp(next.follow.at, t);
        let mut dy = next.follow.yaw - self.follow.yaw;
        if dy > std::f32::consts::PI {
            dy -= std::f32::consts::TAU;
        } else if dy < -std::f32::consts::PI {
            dy += std::f32::consts::TAU;
        }
        follow.yaw = self.follow.yaw + dy * t;
        let blend = |next: &[(ActorHandle, RenderState)]| -> Vec<(ActorHandle, RenderState)> {
            next.iter()
                .map(|(h, b)| match self.actor(*h) {
                    Some(a) => (*h, a.lerp(b, t)),
                    None => (*h, b.clone()),
                })
                .collect()
        };
        RenderFrame {
            actors: blend(&next.actors),
            lens: next.lens,
            lens_actors: blend(&next.lens_actors),
            view: if next.view_cut {
                next.view
            } else {
                CamView {
                    eye: self.view.eye.lerp(next.view.eye, t),
                    at: self.view.at.lerp(next.view.at, t),
                    fov: self.view.fov + (next.view.fov - self.view.fov) * t,
                    up: if self.view.up == next.view.up { next.view.up } else { self.view.up.lerp(next.view.up, t) },
                }
            },
            follow,
            letterbox: self.letterbox + (next.letterbox - self.letterbox) * t,
            view_cut: next.view_cut,
            copies_clock: self.copies_clock + (next.copies_clock - self.copies_clock) * t,
        }
    }

    pub fn actor(&self, h: ActorHandle) -> Option<&RenderState> {
        self.actors.iter().chain(&self.lens_actors).find(|(x, _)| *x == h).map(|(_, r)| r)
    }
}

/// Debug switches.
#[derive(Debug, Clone, Copy)]
pub struct Debug {
    /// Run `func_8008F87C` (foot IK) as `Player_Draw` does.
    pub foot_ik: bool,
    /// Draw a marker where each placeholder (unported actor) is.
    pub placeholders: bool,
}

/// Everything in play: `PlayState`.
pub struct PlayState {
    pub data: Arc<GameData>,
    pub rules: Arc<PlayerRules>,
    /// `colCtx`: the scene's static collision and the DynaPoly meshes.
    pub col: CollisionContext,
    /// `actorCtx`.
    pub actors: ActorContext,
    /// `actorCtx.actorLists[ACTORCAT_PLAYER].head`.
    pub player: Option<ActorHandle>,
    /// `mainCamera` (`cameraPtrs[CAM_ID_MAIN]`).
    pub game_camera: GameCamera,
    /// `cameraPtrs[1..]`: the sub cameras (`subCameras`), made by `Play_CreateSubCamera`.
    pub sub_cameras: [Option<GameCamera>; NUM_CAMS - 1],
    /// `activeCamId`, `nextCamId`.
    pub active_cam_id: i16,
    pub next_cam_id: i16,
    /// Player while his own update has him out of the arena (docs/adr/0007-actor-ownership.md),
    /// as the camera sees him: set while his requests run, which in the C run inside his update
    /// with him in place (`OnePointCutscene_Init` with `&this->actor`, `Play_InitCameraDataUsingPlayer`).
    pub player_out_of_arena: Option<(PlayerView, crate::camera::CamActor)>,
    /// `z_camera.c`'s state every camera shares.
    pub cam_globals: CameraGlobals,
    /// The one-point cutscenes' statics (`crate::onepoint`): code segment statics, carried over
    /// scene changes.
    pub onepoint: crate::onepoint::OnePointStatics,
    /// `z_quake.c`'s request table (`crate::quake`): code segment statics, carried over scene
    /// changes.
    pub quake: crate::quake::QuakeStatics,
    /// `sRumbleMgr`: the controller's rumble (`Rumble_Init`, each game state's own).
    pub rumble: crate::rumble::RumbleMgr,
    /// `play->view`'s eye, at and fovy: what the active camera's last `Camera_Update` set
    /// (`View_LookAt`), which one-point cutscenes start from.
    pub view: crate::camera::CamView,
    /// `shrink_window.c`'s letterbox.
    pub letterbox: Letterbox,
    /// The spikes' follow camera, and which camera drives Player and the view.
    pub follow_camera: FollowCamera,
    /// The main camera starts as `Play_Init`'s does (floors' bg cameras on) even without the
    /// pack's scene: a custom level's.
    pub play_init_camera: bool,
    pub camera_kind: CameraKind,
    /// `actorCtx.targetCtx`.
    pub target_ctx: TargetCtx,
    /// `colChkCtx`: the colliders registered this frame.
    pub col_chk: CollisionCheckContext,
    /// The actor whose update (or draw) is running: the owner of the colliders it registers.
    pub cur_actor: Option<ActorHandle>,
    /// `gameplayFrames`.
    pub gameplay_frames: u32,
    /// `state.input[0]` for this frame, and the pad manager that builds it.
    pub input: Input,
    pub pad: PadMgr,
    pub debug: Debug,
    /// Where Player respawns (the spawn it entered at).
    pub spawn: (Vec3, i16),
    /// Rebuilds Player at `spawn` (set by the content crate, which knows Player).
    pub respawn_player: Option<fn(&mut PlayState)>,
    /// `viewProjectionMtxF`: the view the last frame was drawn with.
    pub view_proj: Mat4,
    /// `play->view`'s distortion (`crate::view`), as the camera and the scene's draw config set it.
    pub view_distortion: crate::view::ViewDistortion,
    /// `gSaveContext`.
    pub save: SaveContext,
    /// The cartridge's SRAM (`Sram_WriteSave` writes the save there): carried from play state
    /// to play state; the apps bind it to a file (docs/adr/0049-saving.md).
    pub sram: crate::sram::Sram,
    /// The pack's tables and the ported actors, when play entered a scene from the pack
    /// (`play_init`). Without them there's no spawning by id and no scene changes.
    pub assets: Option<Arc<GameAssets>>,
    /// The loaded scene (`play->loadedScene`, its header, its rooms), if any.
    pub scene: Option<SceneState>,
    /// `sceneId`, `curSpawn`.
    pub scene_id: u16,
    pub cur_spawn: usize,
    /// `roomCtx`, `objectCtx`.
    pub room_ctx: RoomContext,
    /// What the game has written into the loaded rooms' RAM (`crate::room::RoomRam`).
    pub room_ram: crate::room::RoomRam,
    pub object_ctx: ObjectContext,
    /// Link's object for his age (`Scene_CommandPlayerEntryList`).
    pub link_object_id: i16,
    /// `linkAgeOnLoad` (`LINK_AGE_ADULT` or `LINK_AGE_CHILD`): the age the next scene loads with.
    /// `Scene_CommandPlayerEntryList` sets it to `linkAge`; the cutscene destinations that
    /// change Link's age set it, `Play_Destroy` swaps the equips when it differs
    /// ([`crate::save::SaveContext::inventory_swap_age_equipment`]), and `Player_Destroy` makes it
    /// the save's age (docs/adr/0088-the-age-switch.md).
    pub link_age_on_load: u8,
    /// `setupActorList`: a loaded room's actors, spawned by the next `Actor_UpdateAll`.
    pub setup_actors: Vec<ActorEntry>,
    /// The place's things, and which are there (`crate::things`).
    pub things: Vec<crate::things::Placed>,
    /// What the world remembers (`crate::facts`): carried from place to place.
    pub facts: crate::facts::Facts,
    /// The entrance of the way out Link stands in, if he does.
    pub way_out: Option<u16>,
    /// A double door is making its other half, which makes none.
    pub making_other_half: bool,
    /// `actorCtx.flags`.
    pub flags: SceneFlags,
    /// `transitionTrigger`, `transitionMode`, `transitionType`, `nextEntranceIndex` and the
    /// running transition.
    pub transition: TransitionState,
    /// `R_SCENE_CAM_TYPE` (`SCENE_CAM_TYPE_*`, from the scene's `SCENE_CMD_ID_MISC_SETTINGS`).
    pub scene_cam_type: u8,
    /// `viewpoint` (`VIEWPOINT_*`): which of a fixed-camera scene's first two bg cameras is
    /// in use.
    pub viewpoint: u8,
    /// The camera's setting and bg camera before it browsed a shop's shelves, in a place without a
    /// shop's cameras.
    pub(crate) before_shelves: Option<(i16, i16)>,
    /// Where Link browses a shop's shelves from, and whether the place is a shop with cameras of its own.
    pub shelves: Option<(crate::camera::BgCamFuncData, bool)>,
    /// `bgCoverAlpha`: the vertical room-change planes' screen dimming.
    pub bg_cover_alpha: i16,
    /// `MREG(64)` to `MREG(68)` (debug registers, `gRegEditor`'s): a screen fill on (64 not 0)
    /// in the colour 65 to 67 and the alpha 68, which `Play_Draw` draws after the actors under
    /// `envCtx.fillScreen`'s. King Dodongo's fire breath sets it.
    pub mreg_fill: [i16; 5],
    /// Link has his eyes shut (`shut_eyes`): for how many updates by now, and for how many in all.
    pub(crate) eyes_shut: Option<(i16, i16)>,
    /// `sfxSources` (`z_sfx_source.c`).
    pub sfx_sources: [crate::sfx_source::SfxSource; crate::sfx_source::NUM_SFX_SOURCES],
    /// How many scene changes led here (the renderer reloads its meshes when it changes).
    pub scene_changes: u32,
    /// `sRandInt` (`qrand.c`): the game's random numbers, shared by the actors.
    /// (Player keeps its own sequence, as the spikes did.)
    pub rand: Rand,
    /// `msgCtx`, and the messages it reads (the pack's, when the app has one).
    pub msg_ctx: MessageContext,
    pub messages: Option<Arc<MessageTable>>,
    /// `interfaceCtx`.
    pub interface_ctx: InterfaceContext,
    /// `z_map_exp.c`'s state (`crate::map`): `interfaceCtx`'s map fields, its REGs and statics.
    pub map: crate::map::MapState,
    /// `csCtx` (`crate::cutscene`), and `z_demo.c`'s statics.
    pub cs_ctx: crate::cutscene::CutsceneContext,
    pub demo: crate::cutscene::DemoStatics,
    /// `envFlags` (`CutsceneFlags_Set`): flags cutscenes set for actors.
    pub env_flags: [u16; 20],
    /// `cUpElfMsgs`: which of `sNaviQuestHintFiles` Navi's C-Up texts come from (the scene header's
    /// `SCENE_CMD_ID_SPECIAL_FILES`), `None` for none (`Play_InitScene`).
    pub c_up_elf_msgs: Option<usize>,
    /// `lightCtx`: the actors' point lights (`crate::lights`).
    pub light_ctx: crate::lights::LightContext,
    /// `envCtx` (`crate::env::EnvCtx`) and `z_kankyo.c`'s statics that outlive a scene
    /// (`gWeatherMode`, the lightning).
    pub env_ctx: crate::env::EnvCtx,
    pub env_statics: crate::env::EnvStatics,
    /// `skyboxCtx` (`crate::skybox::SkyboxContext`): `Skybox_Init`'s, its turn and its loads.
    pub skybox_ctx: crate::skybox::SkyboxContext,
    /// The lightning bolts `Environment_DrawLightning` draws this frame, and the lightning's
    /// flash (`Environment_DrawLightningFlash`: its colour and alpha), for the renderer.
    pub lightning_bolts: Vec<crate::env::LightningBolt>,
    pub lightning_flash: Option<[u8; 4]>,
    /// `Environment_DrawRain`'s drops and rings this frame (`crate::weather`).
    pub rain: crate::weather::RainDraw,
    /// The sandstorm's draw this frame (`crate::sandstorm`).
    pub sandstorm: Option<crate::sandstorm::SandstormDraw>,
    /// What `Play_Draw` draws of the environment this frame: the sun and the moon, the skybox
    /// filters, the lens flare (`crate::env_draw`).
    pub env_draw: crate::env_draw::EnvDraw,
    /// `Actor_DrawLensActors` ran this frame, in a room of this `lensMode` (`crate::lens`).
    pub lens_drawn: Option<u8>,
    /// `gVisMonoColor` (`z_play.c`): the screen's monochrome tint (`VisMono`) a cutscene sets.
    pub vis_mono_color: [u8; 4],
    /// `transitionFadeFlash`: the screen's flash (a Deku Nut's), a `TransitionFade` of the flash
    /// type (`TRANS_FADE_TYPE_FLASH`) `Play_Init` makes grey (`RGBA8(160, 160, 160, 255)`),
    /// stepped by `Play_Update` after the letterbox and drawn by `Play_Draw` over the
    /// transition's fade.
    pub transition_fade_flash: crate::transition::TransitionFade,
    /// `R_TRANS_FADE_FLASH_ALPHA_STEP` (`iREG(50)`, `regs.h`): negative starts the flash, then
    /// its alpha's step (`TransitionFade_Update`). A debug register: it outlives the play state
    /// (`reinit` carries it over).
    pub trans_fade_flash_alpha_step: i16,
    /// `shootingGalleryStatus`: 0 outside the shooting gallery's game, its arrows left and one
    /// while it's on (`func_8008EF44`), -10 up to 0 as it ends (Player's `Player_Action_8084FA54`).
    pub shooting_gallery_status: i8,
    /// `bombchuBowlingStatus`: 0 outside the Bombchu Bowling Alley's game, its Bombchus left while
    /// it's on (`En_Bom_Bowl_Man`), -1 with none left.
    pub bombchu_bowling_status: i8,
    /// `haltAllActors`: the actors frozen (`Actor_UpdateAll` skipped).
    pub halt_all_actors: bool,
    /// `pauseCtx`: the pause and game over menus' (`crate::kaleido`).
    pub pause_ctx: crate::kaleido::PauseContext,
    /// `gameOverCtx` (`crate::game_over`), and `z_game_over.c`'s `sGameOverTimer`.
    pub game_over_ctx: crate::game_over::GameOverContext,
    pub game_over_timer: i16,
    /// `actorCtx.titleCtx`: the place name's title card.
    pub title_ctx: crate::title_card::TitleCardContext,
    /// The game's side of the audio (`crate::audio`): its statics are the code segment's, so a
    /// scene change carries them over. A driver hands its `GameOp`s to the audio side after
    /// each frame and gives it the audio side's `AudioView` before the next
    /// (docs/adr/0026-the-games-audio.md).
    pub audio: crate::audio::GameAudio,
    /// Not in the C: an audio side this play state hands each frame to itself, after
    /// `Audio_Update` (headless runs and tests; the window drives its device through
    /// `advance_with`). A scene change carries it over.
    pub audio_side: Option<Box<dyn crate::audio::AudioSide>>,
    /// `sequenceCtx`: the scene's music and ambience (`Scene_CommandSoundSettings`).
    pub sequence_ctx: crate::audio::scene::SceneSequences,
    /// `envCtx.timeSeqState` (`Environment_PlayTimeBasedSequence`).
    pub time_seq_state: u8,
    /// The children each running init spawned (`Actor_SpawnAsChild`), innermost last: they get
    /// the parent's handle once it's in the actor context.
    pub(crate) init_children: Vec<Vec<(ActorHandle, InitLink)>>,
    /// The ported overlays' file-scope statics that instances share (their `.bss`), by
    /// `ACTOR_*` id (`overlay_static`). A play state starts without any, as `Play_Init`'s
    /// fresh overlay loads zero theirs. (An overlay unloads, and its statics reset, when its
    /// last actor goes mid-scene: that isn't modelled.)
    pub overlay_statics: std::collections::HashMap<i16, Box<dyn std::any::Any>>,
    /// The game state this one ends into, at the end of this frame (`crate::game_state`).
    pub(crate) next_state: Option<crate::game_state::NextGameState>,
    /// The player was asked whether to go on after a game over, and said no: this game is over.
    pub given_up: bool,
    /// What scripts got wrong as they ran: the file, the line and what. Each is said once.
    pub troubles: Vec<String>,
    /// The file select, in its state (`crate::game_state`): no scene, no actors, no Player.
    pub file_select: Option<Box<crate::file_select::FileSelectState>>,
    /// Whether a game frame has run since this state was made. `Play_Main` always runs
    /// `Play_Update` before its first `Play_Draw`, but the frontends draw at the display rate
    /// and can present a new state before its first tick.
    pub(crate) updated: bool,
    /// What covers the screen until then, when a transition is due (`screen_fill`): the fill
    /// the previous state ended on (its finished fade-out), or black for a first `Play_Init`.
    pub(crate) pre_update_fill: Option<[u8; 4]>,
    acc: f32,
    prev: Option<RenderFrame>,
    cur: Option<RenderFrame>,
    /// The camera `cur` was captured from.
    captured_cam_id: i16,
    /// Which models the place's trees are shown with.
    copies: crate::copies::Shown,
    /// `sEffectSsInfo`: the soft sprites (`crate::effect`), a fresh table each `Play_Init`.
    pub effect_ss: crate::effect::EffectSsInfo,
    /// Sounds a spawn's reuse of a slot stopped (`EffectSs_Delete`), for `Audio_StopSfxByPos`.
    pub effect_ss_stops: Vec<crate::audio::sfx::SfxPos>,
    /// `sEffectContext`: the sparks and the shield particles.
    pub effect_ctx: crate::effect::EffectContext,
    /// This game frame's effect draws (`Effect_DrawAll`, `EffectSs_DrawAll`), appended after the
    /// actors' by `draw`.
    pub effect_draws: crate::effect::EffectDraws,
    /// Farore's Wind's warp point's light and draws (`crate::farores_wind`).
    pub farores_wind: crate::farores_wind::FaroresWindPointer,
    /// `play->state.frames`: the game state's frames run (`GameState_Update` counts them after
    /// each one).
    pub state_frames: u32,
    /// `play->damagePlayer`: `Player_InflictDamage`, which `Player_Init` sets (the actors' crate
    /// has it); `None` until a Player is spawned.
    pub damage_player: Option<fn(&mut PlayState, i32) -> bool>,
    /// `R_UPDATE_RATE` (`SREG(30)`): the VI retraces a game frame lasts (`graph.c` gives it to
    /// the frame buffer's `updateRate`). 3 in play (20 frames a second); the pause menu sets 2
    /// (30 a second) from Start until it resumes the game (`KaleidoSetup_Update`,
    /// `KaleidoScope_Update`'s `PAUSE_STATE_RESUME_GAMEPLAY`).
    pub r_update_rate: u16,
}

impl PlayState {
    /// An empty play state over `col`. Spawn Player (and the rest) with the content crate,
    /// then call `reset_blending`.
    pub fn new(data: Arc<GameData>, rules: Arc<PlayerRules>, col: CollisionContext, spawn: (Vec3, i16), adult: bool) -> PlayState {
        let pv = PlayerView { pos: spawn.0, shape_yaw: spawn.1, shape_pitch: 0, world_yaw: spawn.1, adult, run_speed_limit: data.boot_regs(0, adult, false, false).reg(45), gravity: 0.0, climbing: false, state1: 0, state2: 0, iron_boots: false, focus_pos: Vec3::ZERO, focus_rot: [0; 3], ride: None };
        let game_camera = GameCamera::new(&data.camera, &pv);
        let view = crate::camera::CamView::new(game_camera.eye, game_camera.at, game_camera.fov);
        PlayState {
            follow_camera: FollowCamera::behind(spawn.0, spawn.1, adult),
            play_init_camera: false,
            game_camera,
            sub_cameras: [None, None, None],
            active_cam_id: CAM_ID_MAIN,
            player_out_of_arena: None,
            next_cam_id: CAM_ID_MAIN,
            cam_globals: CameraGlobals::main_init(),
            onepoint: crate::onepoint::OnePointStatics::new(&data.camera.onepoint),
            quake: Default::default(),
            rumble: Default::default(),
            view,
            letterbox: Letterbox::new(),
            camera_kind: CameraKind::Game,
            data,
            rules,
            col,
            actors: ActorContext::default(),
            player: None,
            target_ctx: TargetCtx::new(),
            col_chk: CollisionCheckContext::default(),
            cur_actor: None,
            gameplay_frames: 0,
            input: Input::default(),
            pad: PadMgr::default(),
            debug: Debug { foot_ik: true, placeholders: false },
            spawn,
            respawn_player: None,
            view_proj: Mat4::IDENTITY,
            // View_Init: View_InitDistortion.
            view_distortion: crate::view::ViewDistortion::init(),
            // The spikes' view of a scene (no Play_Init) plays on the map select's file, whose
            // Link has the sword and shield (docs/adr/0019-inventory-and-saves.md).
            save: SaveContext::debug(0, adult, crate::env::clock_time(10, 0) as u16),
            sram: crate::sram::Sram::default(),
            assets: None,
            scene: None,
            scene_id: 0,
            cur_spawn: 0,
            room_ctx: RoomContext::default(),
            room_ram: Default::default(),
            object_ctx: ObjectContext::default(),
            link_object_id: 0,
            link_age_on_load: if adult { crate::save::LINK_AGE_ADULT } else { crate::save::LINK_AGE_CHILD },
            setup_actors: Vec::new(),
            things: Vec::new(),
            facts: Default::default(),
            way_out: None,
            making_other_half: false,
            flags: SceneFlags::default(),
            transition: TransitionState::default(),
            scene_cam_type: crate::scene::SCENE_CAM_TYPE_DEFAULT,
            viewpoint: VIEWPOINT_NONE,
            before_shelves: None,
            shelves: None,
            bg_cover_alpha: 0,
            mreg_fill: [0; 5],
            eyes_shut: None,
            sfx_sources: Default::default(),
            scene_changes: 0,
            rand: Rand::default(),
            msg_ctx: MessageContext::new(),
            cs_ctx: Default::default(),
            demo: Default::default(),
            env_flags: [0; 20],
            c_up_elf_msgs: None,
            light_ctx: Default::default(),
            env_ctx: crate::env::EnvCtx::init(crate::env::LIGHT_MODE_TIME, 0),
            env_statics: Default::default(),
            skybox_ctx: Default::default(),
            lightning_bolts: Vec::new(),
            lightning_flash: None,
            rain: Default::default(),
            sandstorm: None,
            env_draw: Default::default(),
            lens_drawn: None,
            vis_mono_color: [0; 4],
            transition_fade_flash: Default::default(),
            trans_fade_flash_alpha_step: 0,
            shooting_gallery_status: 0,
            bombchu_bowling_status: 0,
            halt_all_actors: false,
            pause_ctx: Default::default(),
            game_over_ctx: Default::default(),
            game_over_timer: 0,
            title_ctx: Default::default(),
            audio: Default::default(),
            audio_side: None,
            sequence_ctx: Default::default(),
            time_seq_state: crate::audio::scene::TIMESEQ_DISABLED,
            init_children: Vec::new(),
            overlay_statics: Default::default(),
            messages: None,
            interface_ctx: InterfaceContext::default(),
            map: Default::default(),
            next_state: None,
            given_up: false,
            troubles: Vec::new(),
            file_select: None,
            updated: false,
            pre_update_fill: Some([0, 0, 0, 255]),
            r_update_rate: crate::play_scene::R_UPDATE_RATE,
            acc: 0.0,
            prev: None,
            cur: None,
            captured_cam_id: CAM_ID_MAIN,
            copies: Default::default(),
            effect_ss: Default::default(),
            effect_ss_stops: Vec::new(),
            effect_ctx: Default::default(),
            effect_draws: Default::default(),
            farores_wind: Default::default(),
            state_frames: 0,
            damage_player: None,
        }
    }

    /// The statics of overlay `id` (see `overlay_statics`), zeroed (`Default`) on first use.
    pub fn overlay_static<T: Default + 'static>(&mut self, id: i16) -> &mut T {
        self.overlay_statics.entry(id).or_insert_with(|| Box::new(T::default())).downcast_mut::<T>().expect("one statics type per overlay")
    }

    /// Adds an actor (constructed and initialised) to the actor context.
    pub fn spawn(&mut self, actor: Box<dyn ActorImpl>) -> Option<ActorHandle> {
        let is_player = actor.as_player().is_some();
        let h = self.actors.insert(actor)?;
        if is_player {
            self.player = Some(h);
        }
        Some(h)
    }

    /// The player's view for the camera (`Camera_InitDataUsingPlayer`, `Camera_Update`).
    pub fn player_view(&self) -> Option<PlayerView> {
        let h = self.player?;
        match self.actors.get(h) {
            Some(p) => self.player_view_of_impl(p),
            None => self.player_out_of_arena.as_ref().map(|(pv, _)| *pv),
        }
    }

    /// `player_view` for Player given as himself (out of the arena in his own update).
    pub fn player_view_of_impl(&self, p: &dyn ActorImpl) -> Option<PlayerView> {
        let pi = p.as_player()?;
        let adult = pi.adult();
        let a = p.base();
        Some(PlayerView {
            pos: a.world_pos,
            shape_yaw: a.shape_rot.y,
            shape_pitch: a.shape_rot.x,
            world_yaw: a.world_rot.y,
            adult,
            run_speed_limit: pi.boot_reg("REG(45)"),
            gravity: a.gravity,
            climbing: pi.state_flags1() & PLAYER_STATE1_21 != 0,
            state1: pi.state_flags1(),
            state2: pi.state_flags2(),
            iron_boots: pi.current_boots() == crate::actor_ctx::PLAYER_BOOTS_IRON,
            focus_pos: a.focus_pos,
            focus_rot: [a.focus_rot.x, a.focus_rot.y, a.focus_rot.z],
            ride: if pi.state_flags1() & (1 << 23) != 0 {
                pi.ride_actor().and_then(|h| self.actors.get(h)).map(|horse| crate::camera::RideView { pos: horse.base().world_pos, jumping: horse.horse_jumping() })
            } else {
                None
            },
        })
    }

    /// Puts both cameras behind Player (`Camera_Init` and the follow camera's start). In a
    /// scene entered by `Play_Init`, the main camera also gets `Play_Init`'s flags and the
    /// room's setting (`GameCamera::play_init_settings`).
    pub fn reset_cameras(&mut self) {
        if let Some(pv) = self.player_view() {
            self.follow_camera = FollowCamera::behind(pv.pos, pv.shape_yaw, pv.adult);
            self.game_camera = GameCamera::new(&self.data.camera, &pv);
            self.game_camera.scene_id = self.scene_id;
            if self.scene.is_some() && (self.assets.is_some() || self.play_init_camera) {
                let room = self.cam_room();
                self.game_camera.play_init_settings(room);
            }
        }
        self.view_proj = self.camera_view_proj();
    }

    /// `Camera_GetCamDirYaw` of the active camera: where it looks.
    pub fn cam_dir_yaw(&self) -> i16 {
        match self.camera_kind {
            CameraKind::Game => self.active_camera().cam_dir[1],
            CameraKind::Follow => self.follow_camera.input_dir_yaw(),
        }
    }

    /// `Camera_GetInputDirYaw` of the active camera.
    pub fn input_dir_yaw(&self) -> i16 {
        match self.camera_kind {
            CameraKind::Game => self.active_camera().input_dir_yaw(),
            CameraKind::Follow => self.follow_camera.input_dir_yaw(),
        }
    }

    /// `BgCheck_GetWaterSurfaceAllHack` in the current room: Zora's Domain's finite box
    /// (`CollisionContext::special_water_box`, set with the scene), else the water box at x, z. The
    /// surface, if any.
    pub fn bg_check_get_water_surface_all_hack(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        self.col.water_surface_all_hack(x, y, z, self.col.water_room)
    }

    /// `sceneId == SCENE_BOMBCHU_BOWLING_ALLEY && Flags_GetSwitch(play, 0x38)`: the Bombchu Bowling
    /// Alley's game on, its `bombchuBowlingStatus`.
    pub fn bombchu_bowling_game(&self) -> Option<i8> {
        (self.scene_id == crate::timer::SCENE_BOMBCHU_BOWLING_ALLEY && self.flags.get_switch(0x38)).then_some(self.bombchu_bowling_status)
    }

    /// `func_8008EF44` (`z_player_lib.c`): the shooting gallery's game on with `ammo` shots.
    pub fn func_8008ef44(&mut self, ammo: i32) {
        self.shooting_gallery_status = (ammo + 1) as i8;
    }

    /// Switches between the game camera and the follow camera.
    pub fn toggle_camera(&mut self) {
        self.camera_kind = match self.camera_kind {
            CameraKind::Game => CameraKind::Follow,
            CameraKind::Follow => CameraKind::Game,
        };
        self.view_proj = self.camera_view_proj();
        self.reset_blending();
    }

    /// Rebuilds Player at its spawn and puts the cameras behind it.
    pub fn respawn(&mut self) {
        if let Some(f) = self.respawn_player {
            f(self);
        }
        self.reset_cameras();
        self.reset_blending();
    }

    /// Feeds one controller poll (call at the device rate, e.g. every display frame).
    pub fn poll(&mut self, pad: PadState) {
        self.pad.poll(pad);
    }

    /// Runs one game frame with the input accumulated since the last one.
    /// `Actor_SetClosestSecretDistance`: a secret the Stone of Agony feels.
    pub fn actor_set_closest_secret_distance(&mut self, actor: &Actor) {
        let dist_sq = actor.xyz_dist_to_player_sq;
        if let Some(p) = self.player.and_then(|h| self.actors.get_mut(h)).and_then(|p| p.as_player_mut()) {
            p.set_closest_secret(dist_sq);
        }
    }

    pub fn tick(&mut self) {
        let input = self.pad.request();
        self.tick_with(input);
    }

    /// One actor's turn in `Actor_UpdateAll`. `freeze_exception`: while Link plays the ocarina,
    /// the flag an actor needs to update (`freezeExceptionFlag`); otherwise `can_freeze_category`:
    /// Player's state freezes this actor's category (`sCategoryFreezeMasks`), and `exempt` the
    /// actors it doesn't freeze.
    fn update_actor(&mut self, h: ActorHandle, player_pos: Option<Vec3>, freeze_exception: u32, can_freeze_category: bool, exempt: &[Option<ActorHandle>]) {
        let Some(mut a) = self.actors.take(h) else { return };
        let base = a.base_mut();
        if base.world_pos.y < -25000.0 {
            base.world_pos.y = -25000.0;
        }
        base.sfx = 0;
        if let Some(u) = a.as_any_mut().downcast_mut::<Uninit>() {
            // actor->init != NULL: initialise once the object is loaded, and skip this frame.
            if u.actor.obj_bank_index.is_some_and(|b| self.object_ctx.is_loaded(b)) {
                let Ok(u) = a.into_any().downcast::<Uninit>() else { unreachable!() };
                let init = self.run_init(h, u.actor, u.init);
                self.actors.put_back(h, init);
            } else {
                self.actors.put_back(h, a);
            }
            return;
        }
        if base_bank_dropped(a.base(), &self.object_ctx) {
            a.base_mut().kill();
        } else if (freeze_exception != 0 && a.base().flags & freeze_exception == 0) || (freeze_exception == 0 && can_freeze_category && !exempt.contains(&Some(h))) {
            // Frozen by the ocarina, or by Player's state (talking, dead, ...): only the damage is
            // reset.
            a.base_mut().col_chk_info.reset_damage();
            self.actors.put_back(h, a);
            return;
        }
        let base = a.base_mut();
        if base.killed {
            // update == NULL: Actor_Delete (isDrawn isn't tracked, so it goes at once): its
            // sounds stop (Audio_StopSfxByPos(&actor->projectedPos)), then Actor_Destroy.
            self.audio.stop_sfx_by_pos(crate::audio::sfx::SfxPos::Actor(h));
            a.destroy(self);
            self.actors.put_back(h, a);
            self.actor_remove_from_category(h);
            if self.player == Some(h) {
                self.player = None;
            }
            return;
        }
        base.prev_pos = base.world_pos;
        if let Some(pp) = player_pos {
            base.update_distances(pp);
        }
        base.flags &= !crate::actor::ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
        // ACTOR_FLAG_INSIDE_CULLING_VOLUME is the last Actor_DrawAll's culling test.
        let due = if base.freeze_timer > 0 {
            base.freeze_timer -= 1;
            base.freeze_timer == 0
        } else {
            true
        };
        if due && base.flags & (ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_INSIDE_CULLING_VOLUME) != 0 {
            let target = self.player_target();
            base.is_targeted = target == Some(h);
            if base.target_priority != 0 && target.is_none() {
                base.target_priority = 0;
            }
            if base.color_filter_timer != 0 {
                base.color_filter_timer -= 1;
            }
            self.cur_actor = Some(h);
            a.update(self);
            self.cur_actor = None;
            // Actor_UpdateBgCheckInfo's ripples, from the update just run.
            self.spawn_bg_check_ripples(a.base_mut());
            // DynaPoly_UnsetAllInteractFlags.
            if let Some(bg) = a.dyna_bg_id() {
                self.col.dyna.unset_all_interact_flags(bg);
            }
        }
        a.base_mut().col_chk_info.reset_damage();
        self.actors.put_back(h, a);
    }

    /// `CollisionCheck_SetAT` for the running actor's collider `id` (`owner` is its base).
    pub fn collision_check_set_at(&mut self, owner: &Actor, id: u8, c: &mut impl ColliderShape) -> i32 {
        self.col_chk.set_at(self.cur_actor, owner, id, c)
    }

    /// `CollisionCheck_SetAC`.
    pub fn collision_check_set_ac(&mut self, owner: &Actor, id: u8, c: &mut impl ColliderShape) -> i32 {
        self.col_chk.set_ac(self.cur_actor, owner, id, c)
    }

    /// `CollisionCheck_SetOC`.
    pub fn collision_check_set_oc(&mut self, owner: &Actor, id: u8, c: &mut impl ColliderShape) -> i32 {
        self.col_chk.set_oc(self.cur_actor, owner, id, c)
    }

    /// Player's `focusActor`.
    pub fn player_target(&self) -> Option<ActorHandle> {
        self.actors.get(self.player?)?.as_player()?.target()
    }

    /// One game frame with an explicit input (scripted runs and tests).
    pub fn tick_with(&mut self, input: Input) {
        self.audio.frames += 1;
        if self.file_select.is_some() {
            self.file_select_update(input);
            self.prev = self.cur.take();
            self.cur = Some(self.capture());
            self.end_frame();
            return;
        }
        self.update_transition();
        self.object_ctx.update_bank();
        self.input = input;
        // Play_Update: KaleidoSetup_Update, only with no message box and no game over
        // (gameMode GAMEMODE_NORMAL), before the actors.
        if self.save.game_mode == crate::save::GAMEMODE_NORMAL && self.msg_ctx.msg_mode == crate::message::MSGMODE_NONE && self.game_over_ctx.state == crate::game_over::GAMEOVER_INACTIVE {
            self.kaleido_setup_update();
        }
        let is_paused = self.pause_ctx.is_paused();
        if is_paused {
            self.rumble.update_enabled = false;
        }
        if !is_paused {
            self.gameplay_frames += 1;
            self.rumble.update_enabled = true;
            // An enemy's finishing blow (Enemy_StartFinishingBlow)
            // stops the frame for four frames, flashing the screen on the odd ones.
            self.eyes_shut = self.eyes_shut.map(|(t, all)| (t + 1, all)).filter(|(t, all)| t < all);
            let flash = self.actors.freeze_flash_timer;
            if flash != 0 {
                self.actors.freeze_flash_timer -= 1;
            }
            if flash != 0 && flash < 5 {
                let t = self.actors.freeze_flash_timer;
                self.transition.screen_fill = (t > 0 && t % 2 != 0).then_some([150, 150, 150, 80]);
            } else {
                self.room_finish_load();
                let hit_fx = self.col_chk.check(&mut self.actors);
                self.collision_check_hit_fx(hit_fx);
                self.col_chk.clear();
                if !self.halt_all_actors {
                    self.update_all_actors();
                }
                // The cutscene system (z_demo.c): Cutscene_UpdateManual, then Cutscene_UpdateScripted.
                self.update_manual();
                self.update_scripted();
                // The effects (crate::effect): Effect_UpdateAll, then EffectSs_UpdateAll.
                self.effect_update_all();
                self.effect_ss_update_all();
            }
        }
        // (func_80095AA0 for both rooms: no room behaviour is ported.) The viewpoint.
        self.update_viewpoint();
        // The game over menu (KaleidoScopeCall_Update) while paused, else GameOver_Update during
        // a game over, else Message_Update; then Interface_Update.
        if self.pause_ctx.is_paused() {
            self.kaleido_scope_call_update();
        } else if self.game_over_ctx.state != crate::game_over::GAMEOVER_INACTIVE {
            self.game_over_update();
        } else {
            self.with_msg(|m, f| m.update(f));
        }
        self.interface_update();
        // AnimTaskQueue_Update: every actor's queued animation requests.
        for h in self.actors.all() {
            if let Some(a) = self.actors.get_mut(h) {
                a.animation_update();
            }
        }
        // SfxSource_UpdateAll, then Letterbox_Update(R_UPDATE_RATE), the screen's flash, then the
        // cameras (they follow Player).
        self.sfx_source_update_all();
        self.letterbox.update(self.r_update_rate as i32);
        // TransitionFade_Update(&this->transitionFadeFlash, R_UPDATE_RATE).
        let duration = self.save.trans_fade_duration;
        self.transition_fade_flash.update(self.r_update_rate, duration, &mut self.trans_fade_flash_alpha_step);
        if !is_paused {
            if let Some(p) = self.player.and_then(|ph| self.actors.get(ph)) {
                let (pos, facing, speed) = (p.base().world_pos, p.base().shape_rot.y, p.as_player().map(|i| i.speed_xz()).unwrap_or(0.0));
                self.follow_camera.update(&input, pos, facing, speed);
            }
            self.camera_update(input);
        }
        // Environment_Update: its body only with no pause menu (z_kankyo.c: pauseCtx->state
        // PAUSE_STATE_OFF): the rain, the time of day's music, the clock (crate::clock), the
        // lights.
        if !matches!(self.save.game_mode, crate::save::GAMEMODE_NORMAL | crate::save::GAMEMODE_END_CREDITS) {
            self.rumble.clear_requests();
        }
        if self.assets.is_some() && self.pause_ctx.state == crate::kaleido::PAUSE_STATE_OFF {
            // The sky's turn (not while paused: the pause menu's state is off here).
            self.skybox_ctx.turn();
            self.env_ctx.update_rain(self.gameplay_frames);
            self.environment_play_time_based_sequence();
            self.environment_update_clock();
            self.environment_update_lights();
        }
        // Play_Draw: once the pause menu's background is saved (R_PAUSE_BG_PRERENDER_STATE
        // PROCESS on), the saved frame is restored and the scene isn't drawn: none of its
        // draw-time state moves (kaleido: the port redraws the same lists).
        let draw_scene = !self.pause_bg_ready();
        // Play_Draw's sky: Environment_UpdateSkybox for the normal sky and the cutscene map's
        // (the draw is the app's, before the rooms).
        if let Some(assets) = self.assets.clone()
            && draw_scene
        {
            let id = self.skybox_ctx.skybox_id;
            let disabled = self.scene.as_ref().and_then(|s| s.room(self.room_ctx.cur.num)).is_some_and(|r| r.skybox_disabled);
            if id != crate::skybox::SKYBOX_NONE && id != crate::skybox::SKYBOX_UNSET_1D && !disabled && (id == crate::skybox::SKYBOX_NORMAL_SKY || id == crate::skybox::SKYBOX_CUTSCENE_MAP) {
                let skybox_time = self.save.skybox_time;
                self.env_ctx.update_skybox(&assets.env, id, &mut self.skybox_ctx, &mut self.env_statics, disabled, skybox_time);
            }
        }
        // Play_Draw's environment, before the rooms and the actors: the sun and the moon, the
        // skybox filters (crate::env_draw), the lightning's strike and its bolts
        // (Environment_UpdateLightningStrike, Environment_DrawLightning).
        if self.assets.is_some() && draw_scene {
            self.environment_draw_update();
            self.environment_update_lightning_strike();
            let (eye, at) = (self.view.eye, self.view.at);
            self.lightning_bolts = self.env_statics.update_lightning_bolts(eye, at, &mut self.rand);
            // After the rooms and the skybox: Environment_DrawRain.
            self.rain = self.environment_draw_rain();
        }
        // Play_Draw: Actor_DrawAll with the view Play_Draw set up (View_Apply's
        // play->viewProjectionMtxF): each actor's projectedPos and projectedW, its culling test
        // (Actor_CullingCheck), and the draw-time state of those it draws (Player's foot IK).
        // View_Apply: play->viewProjectionMtxF, whatever the pause background's state, its
        // projection distorted (View_StepDistortion: once per Play_Draw).
        self.view_distortion.step();
        let vp = self.camera_view_proj();
        self.view_proj = vp;
        if draw_scene {
            // Scene_Draw comes before Actor_DrawAll: the collapse's configs shake the camera.
            self.scene_shake_collapse();
            for h in self.actors.all() {
                if let Some(mut a) = self.actors.take(h) {
                    // (The culling test first, then `actor->draw != NULL`, as the C.)
                    let drawn = actor_draw_all_cull(a.base_mut(), vp) && a.as_any().downcast_ref::<Uninit>().is_none() && a.has_draw();
                    // The Lens's actors are put aside, and drawn last with it on (crate::lens).
                    let lens = drawn && self.is_lens_actor(a.base());
                    let lens_drawn = lens && self.actors.lens_active;
                    a.base_mut().is_drawn = drawn && !lens;
                    a.base_mut().lens_drawn = lens_drawn;
                    if (drawn && !lens) || lens_drawn {
                        self.cur_actor = Some(h);
                        a.draw_update(self);
                        self.cur_actor = None;
                    }
                    self.actors.put_back(h, a);
                }
            }
            self.flush_effect_ss_stops();
            // The end of Actor_DrawAll: Effect_DrawAll, then EffectSs_DrawAll.
            self.effect_draw_all();
            // Actor_DrawLensActors, then the Lens off with a cutscene on.
            self.lens_drawn = self.actors.lens_active.then_some(self.room_ctx.cur.lens_mode);
            if self.lens_drawn.is_some() && self.play_in_cs_mode() {
                self.actor_disable_lens();
            }
            self.actor_draw_farores_wind_pointer();
            // After Actor_DrawAll: the sun's lens flare (crate::env_draw).
            if self.assets.is_some() {
                self.environment_draw_lens_flares_update();
            }
            // After the screen's fills: Environment_DrawSandstorm.
            self.sandstorm_update();
            let frames = self.gameplay_frames;
            let tree_dead = self.save.get_event_chk_inf(crate::save::EVENTCHKINF_07);
            // EVENTCHKINF_RESTORED_LAKE_HYLIA (save.h: 0x69).
            let restored_lake_hylia = self.save.get_event_chk_inf(0x69);
            // INV_CONTENT(ITEM_COJIRO) == ITEM_COJIRO (item.h: 0x2F).
            let cojiro = self.save.inv_content(0x2F) == 0x2F;
            let (day_time, night) = (self.save.day_time, self.save.night_flag);
            let cur_room = self.room_ctx.cur.num;
            let mut chicken_cry = false;
            let (mut distortion, mut flare) = (None, None);
            if let Some(s) = &mut self.scene {
                s.draw.cur_room = cur_room;
                s.draw.event_chk_inf_07 = tree_dead;
                s.draw.restored_lake_hylia = restored_lake_hylia;
                s.draw.cojiro = cojiro;
                s.draw.day_time = day_time;
                s.draw.night = night;
                s.run_draw_config(frames);
                chicken_cry = std::mem::take(&mut s.draw.chicken_cry);
                distortion = s.draw.distortion;
                flare = s.draw.custom_lens_flare.take();
            }
            // Scene_DrawConfigJabuJabu's View_SetDistortionOrientation, _Scale and _Speed (after
            // this frame's View_StepDistortion, as Scene_Draw comes after View_Apply).
            // (gCustomLensFlareOn stays on until Environment_Init; the C's config runs before this
            // frame's flares, so ours start one frame later.)
            if flare.is_some() {
                self.env_statics.custom_lens_flare = flare;
            }
            if let Some(d) = distortion {
                self.view_distortion.set_orientation(glam::Vec3::from(d.orientation));
                self.view_distortion.set_scale(glam::Vec3::from(d.scale));
                self.view_distortion.set_speed(d.speed);
            }
            // Scene_DrawConfigLostWoods's Player_PlaySfx(GET_PLAYER(play), NA_SE_EV_CHICKEN_CRY_M).
            if chicken_cry && let Some(h) = self.player {
                crate::actor_ctx::audio_play_actor_sfx_at(self, h, crate::audio::sfx::NA_SE_EV_CHICKEN_CRY_M);
            }
        }
        // The end of Play_Draw: a camera that asked for it (view.unk_124) updates again.
        if self.game_camera.view_unk_124 != 0 {
            // Camera_Update(GET_ACTIVE_CAM(this)).
            self.update_camera(self.active_cam_id, input);
            self.game_camera.view_unk_124 = 0;
        }
        // Camera_Finish(GET_ACTIVE_CAM(this)): a one-point cutscene's camera whose timer ran out.
        self.camera_finish(self.active_cam_id);
        // Actor_DrawAll's sounds (Actor_UpdateFlaggedAudio), at the projectedPos its pass set.
        if draw_scene {
            self.actor_draw_all_sfx();
        }
        // Interface_Draw: the Z-target reticle (Attention_Draw) with this frame's view (not
        // with the pause background saving or saved; the saving frame draws no overlay
        // elements).
        let reticle_player = self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player()).map(|pi| crate::target::ReticlePlayer { state1_6: pi.state_flags1() & (1 << 6) != 0, target: pi.target() });
        if let Some(rp) = reticle_player
            && draw_scene
            && self.pause_ctx.bg_prerender_state != crate::kaleido::PAUSE_BG_PRERENDER_SETUP
        {
            crate::target::draw_update(&mut self.target_ctx, &self.actors, self.view_proj, rp);
        }
        // Play_DrawOverlayElements (not on the frame the pause background is saved): the pause
        // menu's draw, then Message_Draw, then GameOver_FadeInLights.
        if !self.kaleido_scope_draw_update() {
            // Interface_Draw's minimap (its L button: crate::map), C-Up prompt and timers
            // (crate::timer), before Message_Draw.
            if self.interface_drawn() {
                self.minimap_draw_update();
                self.interface_draw_c_up_update();
                self.interface_draw_timers();
            }
            self.with_msg(|m, f| m.draw_update(f));
            if self.game_over_ctx.state != crate::game_over::GAMEOVER_INACTIVE {
                self.game_over_fade_in_lights();
            }
        }
        // The sandbox's void-out (a scene from the pack has Player's own).
        if self.assets.is_none() && self.player.and_then(|ph| self.actors.actor(ph)).is_some_and(|a| a.world_pos.y < -2000.0) {
            self.respawn();
            return;
        }
        self.prev = self.cur.take();
        self.cur = Some(self.capture());
        self.end_frame();
    }

    /// The end of a game state's frame (`GameState_Update`, `Graph_Update`): the frames counted, the
    /// audio's update, and the next state's init if this one is done.
    fn end_frame(&mut self) {
        self.updated = true;
        // GameState_Update: gameState->frames++.
        self.state_frames = self.state_frames.wrapping_add(1);
        // Graph_Update: Audio_Update once the game state's frame is done; the frame lasts
        // R_UPDATE_RATE retraces, the audio side's to run (cfb->updateRate).
        self.audio_update();
        self.audio.update_rate = self.r_update_rate;
        // Rumble_Update, on every retrace of the frame.
        for _ in 0..self.r_update_rate.max(1) {
            self.rumble.update();
        }
        if let Some(next) = self.next_state.take() {
            // GameState_Destroy: AudioMgr_StopAllSfx, Audio_Update again, then the next
            // state's init (Play_Init).
            self.audio.audio_mgr_stop_all_sfx();
            self.audio_update();
            self.next_game_state(next);
        }
        if let Some(side) = &mut self.audio_side {
            side.hand_over(&mut self.audio);
        }
    }

    /// `Audio_Update` with the sound effects' positions: an actor's `projectedPos`.
    fn audio_update(&mut self) {
        use crate::audio::sfx::SfxPos;
        // AudioOcarina_ReadControllerInput's PadMgr_RequestPadData: the pad as it is now.
        self.audio.ocarina.pad = crate::audio::ocarina::OcarinaPad::of(&self.input);
        let (actors, sources, effects) = (&self.actors, &self.sfx_sources, &self.effect_ss);
        let farores_wind = self.save.respawn[crate::save::RESPAWN_MODE_TOP].pos;
        self.audio.audio_update_with(&|p| match p {
            SfxPos::Default => Some(Vec3::ZERO),
            SfxPos::Actor(h) => actors.actor(h).map(|a| a.projected_pos),
            SfxPos::Source(i) => sources.get(i as usize).map(|s| s.projected_pos),
            SfxPos::EffectSsPos(i) => effects.table.get(i as usize).map(|e| e.pos),
            SfxPos::EffectSsVec(i) => effects.table.get(i as usize).map(|e| e.vec),
            SfxPos::ActorVec(h, i) => actors.get(h).map(|a| a.sfx_pos(i)),
            SfxPos::FaroresWind => Some(farores_wind),
        });
    }

    /// `Actor_DrawAll`'s sound part: the sound in each actor's `sfx` (`Actor_UpdateFlaggedAudio`),
    /// at the `projectedPos` the draw's culling pass set, then the sounds of the draws.
    fn actor_draw_all_sfx(&mut self) {
        use crate::actor::{ACTOR_FLAG_SFX_ACTOR_POS_2, ACTOR_AUDIO_FLAG_SFX_CENTERED_1, ACTOR_AUDIO_FLAG_SFX_CENTERED_2, ACTOR_FLAG_SFX_TIMER};
        use crate::audio::sfx::{SfxF32, SfxPos, SfxS8, SFX_FLAG};
        for h in self.actors.all() {
            let Some(a) = self.actors.actor_mut(h) else { continue };
            let (sfx, flags, drawn) = (a.sfx, a.flags, a.is_drawn || a.lens_drawn);
            if sfx != 0 {
                // Actor_UpdateFlaggedAudio.
                let au = &mut self.audio;
                if flags & ACTOR_FLAG_SFX_ACTOR_POS_2 != 0 {
                    au.play_sfx_general(sfx, SfxPos::Actor(h), 4, SfxF32::One, SfxF32::One, SfxS8::Zero);
                } else if flags & ACTOR_AUDIO_FLAG_SFX_CENTERED_1 != 0 {
                    au.play_sfx_centered(sfx);
                } else if flags & ACTOR_AUDIO_FLAG_SFX_CENTERED_2 != 0 {
                    au.play_sfx_centered2(sfx);
                } else if flags & ACTOR_FLAG_SFX_TIMER != 0 {
                    au.func_800f4c58(SfxPos::Default, crate::audio::sfx::NA_SE_SY_TIMER - SFX_FLAG, sfx.wrapping_sub(1) as i8 as u8);
                } else {
                    au.play_sfx_at_pos(SfxPos::Actor(h), sfx);
                }
            }
            // The actor's draw, if Actor_DrawAll draws it (isDrawn).
            if drawn && let Some(mut a) = self.actors.take(h) {
                self.cur_actor = Some(h);
                a.draw_sfx(self);
                self.cur_actor = None;
                self.actors.put_back(h, a);
            }
        }
    }

    /// `Play_Update`'s cameras: every camera but the active one (`nextCamId`), then that one,
    /// each through `Camera_Update` (a waiting or cut camera does little).
    fn camera_update(&mut self, input: Input) {
        self.next_cam_id = self.active_cam_id;
        let next = self.next_cam_id;
        for i in 0..NUM_CAMS as i16 {
            if i != next && self.camera(i).is_some() {
                self.update_camera(i, input);
            }
        }
        self.update_camera(next, input);
    }

    /// `Camera_Update` for camera `id`, following Player.
    fn update_camera(&mut self, id: i16, input: Input) {
        let Some(pv) = self.player_view() else { return };
        let Some(cam) = self.camera(id) else { return };
        let (target, door_actor) = (cam.target, cam.door_params.door_actor);
        // Actor_GetFocus(camera->target), unless it was killed (update == NULL).
        let target_focus = target.and_then(|h| self.actors.actor(h)).filter(|a| !a.killed).map(|a| a.focus_pos);
        let door = door_actor.and_then(|h| self.actors.actor(h)).map(|a| (a.world_pos, [a.shape_rot.x, a.shape_rot.y, a.shape_rot.z]));
        let target_pos_rot = target.and_then(|h| self.actors.actor(h)).filter(|a| !a.killed).map(|a| (a.world_pos, [a.shape_rot.x, a.shape_rot.y, a.shape_rot.z]));
        let target_info = target.and_then(|h| self.cam_actor(h));
        let player_actor_info = self.player.and_then(|h| self.cam_actor(h));
        let main_player_pos_rot = self.game_camera.main_player_pos_rot();
        let player_waist = self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player()).map(|p| p.body_part(crate::actor_ctx::PLAYER_BODYPART_WAIST)).unwrap_or(pv.pos);
        let player_melee_weapon_active = self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|p| p.melee_weapon_state() != 0);
        let oc_lines = self.col_chk.oc_lines(&mut self.actors);
        let cameras = std::array::from_fn(|i| self.camera(i as i16).map(|c| (c.eye, c.at)));
        let f = CamFrame {
            shelves: self.shelves,
            col: &self.col,
            player: pv,
            target_focus,
            door,
            transitioning: self.transition.mode != TRANS_MODE_OFF,
            frames: self.gameplay_frames,
            input,
            player_actor: self.player,
            oc_lines: &oc_lines,
            target_pos_rot,
            cs_active: self.cs_ctx.state != crate::cutscene::CS_STATE_IDLE,
            target: target_info,
            player_actor_info,
            view: self.view,
            main_player_pos_rot,
            player_waist,
            player_melee_weapon_active,
            health: self.save.health,
            skybox_disabled: self.scene.as_ref().and_then(|s| s.room(self.room_ctx.cur.num)).is_some_and(|r| r.skybox_disabled),
            cameras,
            scene_id: self.scene_id,
            room: self.cam_room(),
        };
        let cam = if id == CAM_ID_MAIN { Some(&mut self.game_camera) } else { self.sub_cameras.get_mut((id - CAM_ID_SUB_FIRST) as usize).and_then(|c| c.as_mut()) };
        let Some(cam) = cam else { return };
        cam.update(&self.data.camera, &f, &mut self.letterbox, &mut self.cam_globals, &mut self.onepoint, &mut self.rand, &mut self.quake);
        // View_LookAt: an active camera's update sets play->view (with the quakes' shake).
        if cam.status == crate::camera::CAM_STAT_ACTIVE {
            self.view = cam.shaken_view();
        }
        // Camera_Subj4 moves Player (camera->player->actor.world.pos, shape.rot.y), Camera_Special6
        // freezes him (actor.freezeTimer).
        let write = cam.player_write.take();
        let freeze = cam.player_freeze.take();
        // Camera_UpdateInterface's Interface_ChangeHudVisibilityMode.
        let alpha = cam.interface_alpha_change.take();
        if let Some((pos, yaw)) = write
            && let Some(a) = self.player.and_then(|h| self.actors.actor_mut(h))
        {
            a.world_pos = pos;
            a.shape_rot.y = yaw;
        }
        if let Some(timer) = freeze
            && let Some(a) = self.player.and_then(|h| self.actors.actor_mut(h))
        {
            a.freeze_timer = timer;
        }
        if let Some(alpha_type) = alpha {
            crate::interface::change_alpha(&mut self.save, alpha_type);
        }
        self.camera_sfx();
        self.apply_cam_requests(id);
    }

    /// The sounds the cameras asked for (`crate::camera::CamSfx`), played in order as the C
    /// plays them from inside the camera code.
    pub fn camera_sfx(&mut self) {
        use crate::audio::sfx::{NA_SE_SY_ATTENTION_ON, NA_SE_SY_ATTENTION_URGENCY, NA_SE_SY_ERROR, SfxPos};
        use crate::camera::CamSfx;
        let mut all = std::mem::take(&mut self.game_camera.sfx);
        for c in self.sub_cameras.iter_mut().flatten() {
            all.append(&mut c.sfx);
        }
        for s in all {
            match s {
                CamSfx::ModeChange(1) => self.audio.play_sfx_centered(0),
                // ROOM_TYPE_DUNGEON: a dungeon room.
                CamSfx::ModeChange(2) => self.audio.play_sfx_centered(if self.room_ctx.cur.behavior_type1 == 1 { NA_SE_SY_ATTENTION_URGENCY } else { NA_SE_SY_ATTENTION_ON }),
                CamSfx::ModeChange(4) => self.audio.play_sfx_centered(NA_SE_SY_ATTENTION_URGENCY),
                CamSfx::ModeChange(8) => self.audio.play_sfx_centered(NA_SE_SY_ATTENTION_ON),
                CamSfx::ModeChange(_) => {}
                CamSfx::Error => self.audio.play_sfx_centered(NA_SE_SY_ERROR),
                CamSfx::Sfx(id) => self.audio.play_sfx_centered(id),
                CamSfx::Crawl => {
                    let Some(ph) = self.player else { continue };
                    let unk_89e = self.actors.get(ph).and_then(|p| p.as_player()).map(|p| p.unk_89e()).unwrap_or(0);
                    self.audio.func_800f4010(SfxPos::Actor(ph), unk_89e.wrapping_add(0x8B0), 4.0);
                }
            }
        }
    }

    /// `cameraPtrs[id]` (`CAM_ID_NONE`: the active one).
    pub fn camera(&self, id: i16) -> Option<&GameCamera> {
        let id = if id == CAM_ID_NONE { self.active_cam_id } else { id };
        if id == CAM_ID_MAIN { Some(&self.game_camera) } else { self.sub_cameras.get(usize::try_from(id - CAM_ID_SUB_FIRST).ok()?)?.as_ref() }
    }

    pub fn camera_mut(&mut self, id: i16) -> Option<&mut GameCamera> {
        let id = if id == CAM_ID_NONE { self.active_cam_id } else { id };
        if id == CAM_ID_MAIN { Some(&mut self.game_camera) } else { self.sub_cameras.get_mut(usize::try_from(id - CAM_ID_SUB_FIRST).ok()?)?.as_mut() }
    }

    /// `Camera_SetFinishedFlag`: the camera `id` told it's done (`CAM_STATE_EXTERNAL_FINISHED`);
    /// the main camera's also tells the active camera when another is active (a one-point
    /// cutscene's, which holds on it). Returns the camera told last.
    pub fn camera_set_finished_flag(&mut self, id: i16) -> i16 {
        if let Some(c) = self.camera_mut(id) {
            c.set_finished_flag();
        }
        if id == CAM_ID_MAIN && self.active_cam_id != CAM_ID_MAIN {
            let active = self.active_cam_id;
            if let Some(c) = self.camera_mut(active) {
                c.set_finished_flag();
            }
            return active;
        }
        id
    }

    /// `GET_ACTIVE_CAM(play)`.
    pub fn active_camera(&self) -> &GameCamera {
        self.camera(self.active_cam_id).unwrap_or(&self.game_camera)
    }

    /// `Play_CreateSubCamera`: the first free sub camera, through `Camera_Init`; `CAM_ID_NONE`
    /// when all three are taken.
    pub fn create_sub_camera(&mut self) -> i16 {
        let Some(i) = self.sub_cameras.iter().position(|c| c.is_none()) else {
            log::error!("camera control: error: fulled sub camera system area");
            return CAM_ID_NONE;
        };
        let id = i as i16 + CAM_ID_SUB_FIRST;
        self.sub_cameras[i] = Some(GameCamera::init_sub(&self.data.camera, &mut self.cam_globals, id));
        id
    }

    /// `Play_ChangeCameraStatus`: `CAM_STAT_ACTIVE` also makes it the active camera.
    pub fn change_camera_status(&mut self, id: i16, status: i16) -> i16 {
        let id = if id == CAM_ID_NONE { self.active_cam_id } else { id };
        if status == CAM_STAT_ACTIVE {
            self.active_cam_id = id;
        }
        self.camera_mut(id).map(|c| c.change_status(status)).unwrap_or(0)
    }

    /// `Play_ClearCamera`.
    pub fn clear_camera(&mut self, id: i16) {
        let id = if id == CAM_ID_NONE { self.active_cam_id } else { id };
        if id == CAM_ID_MAIN {
            log::error!("camera control: error: never clear camera !!");
            return;
        }
        match self.sub_cameras.get_mut((id - CAM_ID_SUB_FIRST) as usize) {
            Some(c @ Some(_)) => {
                if let Some(cam) = c.as_mut() {
                    cam.change_status(CAM_STAT_UNK100);
                }
                *c = None;
            }
            _ => log::error!("camera control: error: camera No.{id} already cleared"),
        }
    }

    /// `Play_ClearAllSubCameras`.
    pub fn clear_all_sub_cameras(&mut self) {
        for id in CAM_ID_SUB_FIRST..NUM_CAMS as i16 {
            if self.camera(id).is_some() {
                self.clear_camera(id);
            }
        }
        self.active_cam_id = CAM_ID_MAIN;
    }

    /// `Play_RequestCameraSetting`.
    pub fn camera_change_setting(&mut self, id: i16, setting: i16) -> i16 {
        let d = self.data.clone();
        self.camera_mut(id).map(|c| c.change_setting(&d.camera, setting)).unwrap_or(-99)
    }

    /// `Play_SetCameraAtEye`.
    pub fn camera_set_at_eye(&mut self, id: i16, at: Vec3, eye: Vec3) {
        let player_pos = self.player.and_then(|h| self.actors.actor(h)).map(|a| a.world_pos).unwrap_or(Vec3::ZERO);
        if let Some(c) = self.camera_mut(id) {
            c.set_at_eye(at, eye, player_pos);
        }
    }

    /// `Play_SetCameraAtEyeUp`: `Play_SetCameraAtEye`'s, and the up the camera's next view takes
    /// (`CAM_VIEW_UP`).
    pub fn camera_set_at_eye_up(&mut self, id: i16, at: Vec3, eye: Vec3, up: Vec3) {
        let player_pos = self.player.and_then(|h| self.actors.actor(h)).map(|a| a.world_pos).unwrap_or(Vec3::ZERO);
        if let Some(c) = self.camera_mut(id) {
            c.set_at_eye_up(at, eye, up, player_pos);
        }
    }

    /// `Play_SetCameraFov`.
    pub fn camera_set_fov(&mut self, id: i16, fov: f32) {
        if let Some(c) = self.camera_mut(id) {
            c.set_fov(fov);
        }
    }

    /// `Play_CopyCamera`.
    pub fn copy_camera(&mut self, dest: i16, src: i16) {
        let Some(src) = self.camera(src).cloned() else { return };
        let (d, player_pos) = (self.data.clone(), self.player.and_then(|h| self.actors.actor(h)).map(|a| a.world_pos).unwrap_or(Vec3::ZERO));
        if let Some(c) = self.camera_mut(dest) {
            c.copy_from(&d.camera, &src, player_pos);
        }
    }

    /// `Player_GetEnvironmentalHazard` (`z_player_lib.c`): a hot room (`ROOM_ENV_HOT`), under water
    /// (`underwaterTimer` over 80 with the iron boots, or 300 without: on the floor with them, else
    /// free), or swimming (`PLAYER_STATE1_27`), else none. The first time in a hot room without the
    /// Goron Tunic, or under water in the iron boots without the Zora Tunic, Player not in a
    /// cutscene, its text (0x3040, 0x401D) opens once (`envHazardTextTriggerFlags`).
    pub fn player_get_environmental_hazard(&mut self) -> u8 {
        /// `ROOM_ENV_HOT` (`room.h`).
        const ROOM_ENV_HOT: u8 = 3;
        /// `PLAYER_BOOTS_IRON`, `PLAYER_TUNIC_GORON`, `PLAYER_TUNIC_ZORA` (`player.h`).
        const PLAYER_BOOTS_IRON: u8 = 1;
        const PLAYER_TUNIC_GORON: u8 = 1;
        const PLAYER_TUNIC_ZORA: u8 = 2;
        /// `sEnvHazardTextTriggers`, by hazard less one: `ENV_HAZARD_TEXT_TRIGGER_HOTROOM` (1 << 0)
        /// and `_UNDERWATER` (1 << 1), and their texts.
        const TEXT_TRIGGERS: [(u8, u16); 4] = [(1 << 0, 0x3040), (1 << 1, 0x401D), (0, 0x0000), (1 << 1, 0x401D)];
        let Some(p) = self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player()) else { return PLAYER_ENV_HAZARD_NONE };
        let (underwater_timer, boots, tunic, grounded) = p.env_hazard_state();
        let state1 = p.state_flags1();
        let env_hazard = if self.room_ctx.cur.behavior_type2 == ROOM_ENV_HOT {
            PLAYER_ENV_HAZARD_HOTROOM - 1
        } else if underwater_timer > 80 && (boots == PLAYER_BOOTS_IRON || underwater_timer >= 300) {
            if boots == PLAYER_BOOTS_IRON && grounded { PLAYER_ENV_HAZARD_UNDERWATER_FLOOR - 1 } else { PLAYER_ENV_HAZARD_UNDERWATER_FREE - 1 }
        } else if state1 & PLAYER_STATE1_27 != 0 {
            PLAYER_ENV_HAZARD_SWIMMING - 1
        } else {
            return PLAYER_ENV_HAZARD_NONE;
        };
        let (flag, text_id) = TEXT_TRIGGERS[env_hazard as usize];
        if !self.player_in_cs_mode()
            && flag != 0
            && self.save.env_hazard_text_trigger_flags & flag == 0
            && ((env_hazard == PLAYER_ENV_HAZARD_HOTROOM - 1 && tunic != PLAYER_TUNIC_GORON)
                || ((env_hazard == PLAYER_ENV_HAZARD_UNDERWATER_FLOOR - 1 || env_hazard == PLAYER_ENV_HAZARD_UNDERWATER_FREE - 1) && boots == PLAYER_BOOTS_IRON && tunic != PLAYER_TUNIC_ZORA))
        {
            self.start_textbox(text_id, None);
            self.save.env_hazard_text_trigger_flags |= flag;
        }
        env_hazard + 1
    }

    /// Whether `Play_DrawOverlayElements` calls `Interface_Draw`: in `GAMEMODE_NORMAL` (not on the
    /// title screen, nor in the credits).
    fn interface_drawn(&self) -> bool {
        self.interface_ctx.initialised && self.save.game_mode == crate::save::GAMEMODE_NORMAL
    }

    /// The C-Up prompt's step in `Interface_DrawItemButtons`, with what it reads of play. (Its
    /// `Player_GetEnvironmentalHazard` has no text left to open: `Interface_Update` called it.)
    fn interface_draw_c_up_update(&mut self) {
        let shown = !self.pause_ctx.is_paused() && self.cs_ctx.state == crate::cutscene::CS_STATE_IDLE;
        let dimmed = self.interface_ctx.navi_calling && shown && {
            let (state1, state2) = self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player()).map(|pi| (pi.state_flags1(), pi.state_flags2())).unwrap_or((0, 0));
            // PLAYER_STATE2_CRAWLING (1 << 18).
            state1 & PLAYER_STATE1_21 != 0 || self.player_get_environmental_hazard() == PLAYER_ENV_HAZARD_UNDERWATER_FREE || state2 & (1 << 18) != 0
        };
        self.interface_ctx.draw_c_up_update(&self.save, shown, dimmed);
    }

    /// `Interface_Update` with this frame's view of play.
    fn interface_update(&mut self) {
        let (state1, state2) = self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player()).map(|pi| (pi.state_flags1(), pi.state_flags2())).unwrap_or((0, 0));
        let f = crate::interface::IfaceFrame {
            scene_id: self.scene_id,
            msg_none: self.msg_ctx.msg_mode == crate::message::MSGMODE_NONE,
            climbing: state1 & PLAYER_STATE1_21 != 0,
            state2_18: state2 & (1 << 18) != 0,
            shooting_gallery_status: self.shooting_gallery_status,
            bombchu_bowling: self.bombchu_bowling_game(),
            riding: state1 & (1 << 23) != 0,
            in_transition_mode: self.transition.mode != TRANS_MODE_OFF,
            no_transition: self.transition.trigger == crate::transition::TRANS_TRIGGER_OFF && self.transition.mode == TRANS_MODE_OFF,
            // ROOM_TYPE_DUNGEON.
            dungeon_room: self.room_ctx.cur.behavior_type1 == 1,
            in_cs_mode: self.play_in_cs_mode(),
            paused: self.pause_ctx.is_paused(),
            game_over_inactive: self.game_over_ctx.state == crate::game_over::GAMEOVER_INACTIVE,
            env_hazard: PLAYER_ENV_HAZARD_NONE,
            cs_idle: self.cs_ctx.state == crate::cutscene::CS_STATE_IDLE,
            player_in_cs_mode: self.player_in_cs_mode(),
            fill_sfx: self.save.game_mode == crate::save::GAMEMODE_NORMAL && !self.is_cutscene_layer(),
            button_status: ((self.save.minigame_state == 1 || !self.is_cutscene_layer()) && self.save.cutscene_index < 0xFFF0)
                || (self.scene_id == crate::horse::SCENE_LON_LON_RANCH && self.save.scene_layer == 4 && self.save.cutscene_index <= 0xFFF0),
        };
        // Player_GetEnvironmentalHazard, which Interface_Update calls (func_80083108 first, under
        // its message check, then for sEnvHazard every frame): its text opens on its first call,
        // after func_80083108 has read the message box.
        let f = crate::interface::IfaceFrame { env_hazard: if self.interface_ctx.initialised { self.player_get_environmental_hazard() } else { PLAYER_ENV_HAZARD_NONE }, ..f };
        self.interface_ctx.update(&mut self.save, &mut self.audio, &f, &mut self.actors.lens_active);
        // Map_Update, which Interface_Update calls between the HUD's fade and the health
        // accumulator (neither reads the other's state).
        if self.interface_ctx.initialised {
            self.map_update();
            // The end of Interface_Update: the Sun's Song (crate::clock).
            self.interface_update_suns_song();
        }
    }

    /// Runs `f` on the message context with this frame's view of play (nothing without the
    /// messages).
    pub fn with_msg(&mut self, f: impl FnOnce(&mut MessageContext, &mut MsgFrame)) {
        let Some(table) = self.messages.clone() else { return };
        let screen_y = |h: Option<ActorHandle>| h.and_then(|h| self.actors.actor(h)).map(|a| crate::target::actor_screen_pos(self.view_proj, a).1);
        let player_screen_y = screen_y(self.player).unwrap_or(0);
        let talk_actor_screen_y = screen_y(self.msg_ctx.talk_actor);
        let player_pos = self.player_view().map(|v| v.pos).unwrap_or_default();
        let input = self.input;
        let scene_cam_type = self.shop_cam_type();
        let mut frame = MsgFrame {
            table: &table,
            input: &input,
            audio: &mut self.audio,
            save: &mut self.save,
            iface: &mut self.interface_ctx,
            scene_cam_type,
            scene_id: self.scene_id,
            shelves: self.before_shelves.is_some(),
            player_screen_y,
            talk_actor_screen_y,
            cs_idle: self.cs_ctx.state == crate::cutscene::CS_STATE_IDLE,
            active_cam_main: self.active_cam_id == CAM_ID_MAIN,
            player_pos,
            requests: Vec::new(),
        };
        f(&mut self.msg_ctx, &mut frame);
        let requests = std::mem::take(&mut frame.requests);
        drop(frame);
        for r in requests {
            match r {
                crate::message::MsgRequest::Spawn { id, pos, params } => {
                    let _ = self.actor_spawn(id, pos, [0, 0, 0], params);
                }
                crate::message::MsgRequest::NaviText(id) => {
                    let navi = self.player.and_then(|h| self.actors.get_mut(h)).and_then(|p| p.as_player_mut()).and_then(|p| {
                        p.set_navi_text_id(id.into());
                        p.navi_actor()
                    });
                    if let Some(a) = navi.and_then(|h| self.actors.actor_mut(h)) {
                        a.flags |= crate::actor::ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
                    }
                }
            }
        }
    }

    /// `Message_ShouldAdvance`: A, B or C-Up this frame, with the message box's sound.
    pub fn message_should_advance(&mut self) -> bool {
        crate::message::should_advance(&self.input, &mut self.audio)
    }

    /// `Message_StartTextbox`.
    pub fn start_textbox(&mut self, text_id: u16, actor: Option<ActorHandle>) {
        self.with_msg(|m, f| m.start_textbox(f, text_id, actor));
    }

    /// The words of `bytes` in the box: in the one that's open, or a new one.
    pub fn say(&mut self, bytes: Vec<u8>, actor: Option<ActorHandle>, go_on: bool) {
        let Some(m) = &self.messages else { return };
        let type_pos = crate::message::TEXTBOX_TYPE_BLACK << 4;
        self.messages = Some(Arc::new(m.layered(&[TextOverride { text_id: LAST_NEW_TEXT_ID, type_pos, bytes }])));
        if go_on { self.continue_textbox(LAST_NEW_TEXT_ID) } else { self.start_textbox(LAST_NEW_TEXT_ID, actor) }
    }

    /// `Message_ContinueTextbox`.
    pub fn continue_textbox(&mut self, text_id: u16) {
        self.with_msg(|m, f| m.continue_textbox(f, text_id));
    }

    /// `Message_StartOcarina`.
    pub fn message_start_ocarina(&mut self, ocarina_action_id: u16) {
        self.with_msg(|m, f| m.start_ocarina(f, ocarina_action_id));
    }

    /// `Message_StartOcarinaSunsSongDisabled`.
    pub fn message_start_ocarina_suns_song_disabled(&mut self, ocarina_action_id: u16) {
        self.with_msg(|m, f| m.start_ocarina_suns_song_disabled(f, ocarina_action_id));
    }

    /// `Message_UpdateOcarinaMemoryGame`.
    pub fn message_update_ocarina_memory_game(&mut self) {
        self.with_msg(|m, f| m.update_ocarina_memory_game(f));
    }

    /// `Message_GetState(&play->msgCtx)`.
    pub fn message_state(&self) -> u8 {
        self.msg_ctx.get_state()
    }

    /// `Player_InCsMode`.
    pub fn player_in_cs_mode(&self) -> bool {
        self.player_in_blocking_cs_mode() || self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player()).is_some_and(|p| p.in_cs_mode())
    }

    /// `Player_InBlockingCsMode`.
    pub fn player_in_blocking_cs_mode(&self) -> bool {
        let p = self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player());
        self.transition.trigger == crate::transition::TRANS_TRIGGER_START
            || p.is_some_and(|p| p.in_blocking_cs_mode() || (self.save.magic_state != crate::magic::MAGIC_STATE_IDLE && p.spell_in_use()))
    }

    /// `Play_RequestViewpointBgCam`: the viewpoint's bg camera for the active camera.
    pub fn change_viewpoint_bg_cam_index(&mut self) {
        let idx = self.viewpoint as i32 - 1;
        self.game_camera.change_bg_cam_index(&self.data.camera, &self.col, idx);
    }

    /// `Play_SetViewpoint`, with the toggle's sound (not in a shop, nor in a cutscene entered
    /// as one).
    pub fn set_viewpoint(&mut self, viewpoint: u8) {
        use crate::audio::sfx::{NA_SE_SY_CAMERA_ZOOM_DOWN, NA_SE_SY_CAMERA_ZOOM_UP};
        assert!(viewpoint == VIEWPOINT_LOCKED || viewpoint == VIEWPOINT_PIVOT, "point == 1 || point == 2");
        self.viewpoint = viewpoint;
        if self.scene_cam_type != crate::scene::SCENE_CAM_TYPE_FIXED_SHOP_VIEWPOINT && self.save.cutscene_index < 0xFFF0 {
            self.audio.play_sfx_centered(if viewpoint == VIEWPOINT_LOCKED { NA_SE_SY_CAMERA_ZOOM_DOWN } else { NA_SE_SY_CAMERA_ZOOM_UP });
        }
        self.change_viewpoint_bg_cam_index();
    }

    /// `Play_SetShopBrowsingViewpoint` (or, `now`, `Play_SetViewpoint`): Link looks at a shop's shelves,
    /// the camera at `eye`. The original's shops have a camera there; elsewhere the place's gives way
    /// to it, and comes back with `leave_shelves`.
    pub fn browse_shelves(&mut self, eye: Vec3, yaw: i16, now: bool) {
        let shop = self.scene_cam_type == crate::scene::SCENE_CAM_TYPE_FIXED_SHOP_VIEWPOINT;
        let from = crate::camera::BgCamFuncData { pos: eye.to_array().map(|c| c.round() as i16), rot: [0, yaw, 0], fov: -1, flags: -1, unk_10: -1 };
        self.shelves = Some((from, shop));
        if !shop {
            self.before_shelves.get_or_insert((self.game_camera.setting, self.game_camera.bg_cam_index));
        } else if now {
            self.set_viewpoint(VIEWPOINT_PIVOT);
        } else {
            self.viewpoint = VIEWPOINT_PIVOT;
        }
    }

    /// Everything goes dark for `updates`, a third of a second of them at either end for the lids, and all
    /// goes on meanwhile. For what a script wants to change unseen.
    pub fn shut_eyes(&mut self, updates: i16) {
        self.eyes_shut = Some((0, updates.max(2 * LIDS)));
    }

    /// How dark it is for that.
    pub(crate) fn lids(&self) -> Option<[u8; 4]> {
        let (t, all) = self.eyes_shut?;
        Some([0, 0, 0, (t.min(all - t).clamp(0, LIDS) * 255 / LIDS) as u8])
    }

    pub fn leave_shelves(&mut self) {
        self.shelves = None;
        if self.scene_cam_type == crate::scene::SCENE_CAM_TYPE_FIXED_SHOP_VIEWPOINT {
            self.set_viewpoint(VIEWPOINT_LOCKED);
        }
    }

    /// `R_SCENE_CAM_TYPE` as it is while Link browses a shop: a shop's.
    pub fn shop_cam_type(&self) -> u8 {
        if self.shelves.is_some() { crate::scene::SCENE_CAM_TYPE_FIXED_SHOP_VIEWPOINT } else { self.scene_cam_type }
    }

    /// The browsing camera, in a place that hasn't one, or the place's own again: asked for until it's
    /// had, as a camera may refuse.
    fn update_shelves(&mut self) {
        use crate::camera::CAM_SET_PIVOT_SHOP_BROWSING;
        let Some((setting, bg_cam)) = self.before_shelves else { return };
        let browsing = self.shelves.is_some();
        let (wanted, bg_cam) = if browsing { (CAM_SET_PIVOT_SHOP_BROWSING, -1) } else { (setting, bg_cam) };
        if self.game_camera.setting != wanted {
            self.game_camera.change_setting_flags(&self.data.camera, wanted, 5);
        }
        if self.game_camera.setting == wanted {
            self.game_camera.bg_cam_index = bg_cam;
            if !browsing {
                self.before_shelves = None;
            }
        }
    }

    /// `Play_Update`'s viewpoint part: C-Up toggles a house's fixed and pivot cameras (not in a
    /// shop, where it's an error sound, nor in a cutscene), and every frame the viewpoint's bg
    /// camera is asked for.
    fn update_viewpoint(&mut self) {
        self.update_shelves();
        if self.before_shelves.is_some() {
            return;
        }
        if self.viewpoint == VIEWPOINT_NONE {
            return;
        }
        if self.input.press.held(eng_input::pad::BTN_CUP) {
            if self.player_in_cs_mode() {
                // "Changing viewpoint is prohibited during the cutscene".
            } else if self.scene_cam_type == crate::scene::SCENE_CAM_TYPE_FIXED_SHOP_VIEWPOINT {
                self.audio.play_sfx_centered(crate::audio::sfx::NA_SE_SY_ERROR);
            } else {
                self.set_viewpoint(self.viewpoint ^ (VIEWPOINT_LOCKED ^ VIEWPOINT_PIVOT));
            }
        }
        self.change_viewpoint_bg_cam_index();
    }

    /// The loaded scene's title file (`play->loadedScene->titleFile`), empty for none.
    pub fn title_file(&self) -> String {
        self.assets.as_ref().and_then(|a| a.scenes.scene(self.scene_id)).map(|s| s.title_file.clone()).unwrap_or_default()
    }

    /// `Play_CamIsNotFixed`: not a prerendered room, not a fixed-camera scene (the toggle, the
    /// fixed and the market kinds; the shop kind is covered by its rooms), and not the castle
    /// courtyard.
    pub fn cam_is_not_fixed(&self) -> bool {
        use crate::scene::*;
        /// `SCENE_CASTLE_COURTYARD_GUARDS_DAY`.
        const SCENE_CASTLE_COURTYARD_GUARDS_DAY: u16 = 0x45;
        !self.cam_room().image
            && self.scene_cam_type != SCENE_CAM_TYPE_FIXED_TOGGLE_VIEWPOINT
            && self.scene_cam_type != SCENE_CAM_TYPE_FIXED
            && self.scene_cam_type != SCENE_CAM_TYPE_FIXED_MARKET
            && self.scene_id != SCENE_CASTLE_COURTYARD_GUARDS_DAY
    }

    /// What this place has that none of the original's has.
    fn own_place(&self) -> Option<&crate::places::OwnPlace> {
        self.assets.as_ref()?.own_places.get(&self.scene_id)
    }

    /// What `func_80057FC4` reads of the current room, and that the place shimmers.
    pub fn cam_room(&self) -> crate::camera::CamRoom {
        let room = self.scene.as_ref().and_then(|s| s.room(self.room_ctx.cur.num));
        crate::camera::CamRoom { image: room.is_some_and(|r| r.shape == Some(crate::scene::ShapeKind::Image)), behavior_type1: self.room_ctx.cur.behavior_type1, env_type: if self.own_place().is_some_and(|p| p.shimmers) { crate::place_model::ROOM_ENV_HOT } else { self.room_ctx.cur.behavior_type2 } }
    }

    /// The transforms `DynaPoly_AddBgActorToLookup` reads from each bg actor's `DynaPolyActor`
    /// (`world.pos`, `shape.rot`, `scale`, `shape.yOffset`).
    fn sync_dyna_sources(&mut self) {
        for h in self.actors.all() {
            if let Some(a) = self.actors.get(h)
                && let Some(bg) = a.dyna_bg_id()
            {
                let a = a.base();
                self.col.dyna.set_source(
                    bg,
                    eng_collision::dyna::BgActorSource { pos: a.world_pos, shape_rot: [a.shape_rot.x, a.shape_rot.y, a.shape_rot.z], scale: a.scale, shape_y_offset: a.shape_y_offset },
                );
            }
        }
    }

    /// `Actor_UpdateAll`.
    fn update_all_actors(&mut self) {
        self.spawn_setup_actors();
        self.place_things();
        if self.actors.unk_02 != 0 {
            self.actors.unk_02 -= 1;
        }
        // The actors Player's state doesn't freeze: the one it talks to (sp74, unless its text
        // is Navi's, 0x6xx), Navi, what it holds (nothing here) and its children.
        let pi = self.player.and_then(|h| self.actors.get(h)).and_then(|p| p.as_player());
        let player_state1 = pi.map(|p| p.state_flags1()).unwrap_or(0);
        // While Link plays the ocarina (PLAYER_STATE2_USING_OCARINA), only the actors that hear it
        // update (freezeExceptionFlag).
        let freeze_exception = if pi.map(|p| p.state_flags2()).unwrap_or(0) & crate::actor_ctx::PLAYER_STATE2_USING_OCARINA != 0 { crate::actor::ACTOR_FLAG_UPDATE_DURING_OCARINA } else { 0 };
        let talk_actor = pi.and_then(|p| p.talk_target().0);
        let navi = pi.and_then(|p| p.navi_actor());
        let player_text_id = self.player.and_then(|h| self.actors.actor(h)).map(|a| a.text_id).unwrap_or(0);
        let sp74 = (player_state1 & crate::actor_ctx::PLAYER_STATE1_TALKING != 0 && player_text_id & 0xFF00 != 0x600).then_some(talk_actor).flatten();
        let mut exempt = vec![sp74, navi];
        for cat in 0..ACTORCAT_MAX {
            let can_freeze_category = player_state1 & crate::actor_ctx::S_CATEGORY_FREEZE_MASKS[cat] != 0;
            // A snapshot of the list: actors spawned now go to the head and wait for the
            // next frame, as with the decomp's linked lists.
            let mut list = self.actors.category(cat).to_vec();
            let mut i = 0;
            while i < list.len() {
                let h = list[i];
                i += 1;
                // Player updates before the later categories, so they see its new position.
                let player_pos = self.player.and_then(|p| self.actors.actor(p)).map(|a| a.world_pos);
                // actor->parent == &player->actor.
                let child_of_player = self.player.is_some() && self.actors.actor(h).is_some_and(|a| a.parent == self.player);
                exempt.truncate(2);
                if child_of_player {
                    exempt.push(Some(h));
                }
                self.update_actor(h, player_pos, freeze_exception, can_freeze_category, &exempt);
                // An actor that changed its category in its update (Actor_ChangeCategory: to the
                // head of the other list) leaves the loop's `actor = actor->next` in that list:
                // the rest of this category waits for the next frame, and the other list's
                // actors after it update here (with this category's freeze mask), and again in
                // their own category's turn if that's later.
                if let Some(c) = self.actors.actor(h).map(|a| a.category).filter(|&c| c != cat)
                    && let Some(at) = self.actors.category(c).iter().position(|&x| x == h)
                {
                    list = self.actors.category(c)[at + 1..].to_vec();
                    i = 0;
                }
            }
            if cat == ACTORCAT_BG {
                self.sync_dyna_sources();
                self.col.dyna.update_context();
            }
        }
        // Attention_Update with the actor Player keeps targeted, against the last frame's view.
        let player_in_cs_mode = self.player_in_cs_mode();
        if let Some(ph) = self.player
            && let Some(pi) = self.actors.get(ph).and_then(|p| p.as_player())
        {
            let frame = TargetFrame {
                col: &self.col,
                ranges: &self.data.target_ranges,
                player: ph,
                player_target: pi.target(),
                player_timer: pi.target_timer(),
                player_stick_dir: pi.stick_dir(),
                player_shape_yaw: self.actors.actor(ph).map(|a| a.shape_rot.y).unwrap_or(0),
                player_focus: pi.focus(),
                view_proj: self.view_proj,
                view_eye: self.view_eye(),
                player_in_cs_mode,
            };
            crate::target::update(&mut self.target_ctx, &self.actors, &frame, &mut self.audio);
        }
        // TitleCard_Update, then DynaPoly_UpdateBgActorTransforms.
        self.title_ctx.update();
        self.col.dyna.update_prev_transforms();
    }

    /// `play->view.eye` for the active camera.
    fn view_eye(&self) -> Vec3 {
        match self.camera_kind {
            CameraKind::Game => self.active_camera().shaken_view().eye,
            CameraKind::Follow => self.follow_camera.eye(),
        }
    }

    /// `play->viewProjectionMtxF` for the active camera: the game's 320x240 view, `zNear` 10, `zFar`
    /// `lightCtx.zFar` (`View_SetPerspective` in `Play_Draw`; 12800 without a scene).
    pub(crate) fn camera_view_proj(&self) -> Mat4 {
        let (eye, at, fov, up) = match self.camera_kind {
            CameraKind::Game => {
                let v = self.active_camera().shaken_view();
                (v.eye, v.at, v.fov, v.up)
            }
            CameraKind::Follow => (self.follow_camera.eye(), self.follow_camera.at, 50.0, Vec3::Y),
        };
        let z_far = self.scene.as_ref().map_or(12800.0, |s| s.lights.fog_far as f32);
        // View_StepDistortion's turn and scale after the perspective (play->view's projection).
        eng_math::gu_perspective(fov, 4.0 / 3.0, 10.0, z_far) * self.view_distortion.matrix() * glam::camera::rh::view::look_at_mat4(eye, at, up)
    }

    /// The render state of every actor and the camera now.
    fn capture(&mut self) -> RenderFrame {
        let mut actors = Vec::new();
        let mut lens_actors = Vec::new();
        for h in self.actors.all() {
            // Only what Actor_DrawAll drew this frame (isDrawn, or through the Lens).
            if let Some(a) = self.actors.get_mut(h)
                && (a.base().is_drawn || a.base().lens_drawn)
            {
                let lens = a.base().lens_drawn;
                let mut rs = a.render_state();
                rs.color_filter = (a.base().color_filter_params, a.base().color_filter_timer);
                // ActorShadow_DrawFeet's floors, found once a game frame (crate::shadow).
                if let Some(s) = &mut rs.shadow
                    && s.draw == crate::shadow::ShadowDraw::Feet
                {
                    let floors = s.feet_pos.map(|f| crate::shadow::floor_under(&self.col, f + Vec3::Y * 50.0));
                    s.feet_floor = Some(floors);
                    let b = a.base_mut();
                    if b.world_pos.y - b.floor_height < 200.0 {
                        b.shape_feet_floor_flag = crate::shadow::feet_floor_flag(s.feet_pos, [floors[0].0, floors[1].0], b.bg_check_flags);
                    }
                }
                if lens { &mut lens_actors } else { &mut actors }.push((h, rs));
                a.base_mut().teleported = false;
            }
        }
        if let Some(view) = self.file_select_view() {
            // (A turning sky, 60 times a second: no cut.)
            return RenderFrame { actors, lens: None, lens_actors, view, follow: self.follow_camera, letterbox: 0.0, view_cut: false, copies_clock: 0.0 };
        }
        let view = match self.camera_kind {
            CameraKind::Game => self.active_camera().shaken_view(),
            CameraKind::Follow => CamView::new(self.follow_camera.eye(), self.follow_camera.at, 50.0),
        };
        let active = self.active_cam_id;
        let mut view_cut = self.captured_cam_id != active;
        self.captured_cam_id = active;
        for id in CAM_ID_MAIN..NUM_CAMS as i16 {
            if let Some(c) = self.camera_mut(id) {
                view_cut |= c.view_cut && id == active;
                c.view_cut = false;
            }
        }
        let view_cut = view_cut && self.camera_kind == CameraKind::Game;
        let mut copies = std::mem::take(&mut self.copies);
        if let Some(own) = self.own_place() {
            copies.update(&own.copies, view.eye, (view.at - view.eye).normalize_or_zero(), view_cut, self.frame_seconds());
        }
        self.copies = copies;
        RenderFrame { actors, lens: self.lens_drawn, lens_actors, view, follow: self.follow_camera, letterbox: self.letterbox.rows() as f32, view_cut, copies_clock: self.copies.clock }
    }

    /// Starts blending afresh from now (after spawning, respawning or switching cameras).
    pub fn reset_blending(&mut self) {
        self.copies = Default::default();
        let f = self.capture();
        self.prev = Some(f.clone());
        self.cur = Some(f);
    }

    /// Advances real time by `dt` seconds, running as many 20 Hz frames as are due (at most
    /// 5 per call). Returns the number of frames run.
    pub fn advance(&mut self, dt: f32) -> u32 {
        self.advance_with(dt, |_| {}, |_| {})
    }

    /// `advance`, with the audio side's hand-over: `before` runs before each frame (the view
    /// back, `GameAudio::set_view`, as the audio side left it after the last frame's ops), and
    /// `after` after it (its ops, `GameAudio::take_ops`). The view isn't taken right after the
    /// ops: the audio side hasn't run them yet, and a frame reading a view from before them
    /// loses sounds (docs/adr/0026-the-games-audio.md).
    pub fn advance_with(&mut self, dt: f32, mut before: impl FnMut(&mut crate::audio::GameAudio), mut after: impl FnMut(&mut crate::audio::GameAudio)) -> u32 {
        self.acc += dt.min(0.25);
        let mut n = 0;
        // Each frame lasts its R_UPDATE_RATE retraces of 60 Hz (20 Hz in play, 30 in the pause
        // menu).
        while self.acc >= self.frame_seconds() && n < 5 {
            self.acc -= self.frame_seconds();
            before(&mut self.audio);
            self.tick();
            after(&mut self.audio);
            n += 1;
        }
        n
    }

    /// How long the next game frame lasts: `R_UPDATE_RATE` retraces of the 60 Hz VI.
    pub fn frame_seconds(&self) -> f32 {
        self.r_update_rate.max(1) as f32 / 60.0
    }

    /// The render state between the last two game frames.
    pub fn render_frame(&self) -> RenderFrame {
        let t = (self.acc / self.frame_seconds()).clamp(0.0, 1.0);
        match (&self.prev, &self.cur) {
            (Some(p), Some(c)) => p.lerp(c, t),
            (_, Some(c)) => c.clone(),
            _ => RenderFrame { actors: Vec::new(), lens: None, lens_actors: Vec::new(), view: CamView::new(Vec3::ZERO, Vec3::Z, 60.0), follow: self.follow_camera, letterbox: 0.0, view_cut: false, copies_clock: 0.0 },
        }
    }

    /// The last game frame's render state, unblended.
    pub fn current_frame(&self) -> RenderFrame {
        self.cur.clone().unwrap_or_else(|| self.render_frame())
    }

    /// `Actor_Draw` for each of `actors`: its draw, its colour filter's fog, its shape's shadow, the
    /// point lights bound at its place.
    fn draw_actors(&self, actors: &[(ActorHandle, RenderState)], view: &ViewInfo, out: &mut DrawOut) {
        for (h, rs) in actors {
            if let Some(a) = self.actors.get(*h)
                && !a.base().killed
            {
                let (opa, xlu) = (out.opa.len(), out.xlu.len());
                a.draw(rs, self, view, out);
                // Actor_Draw's colour filter: the fog its draws in one list take, unless they set
                // their own.
                if let Some((fog, xlu_list)) = color_filter_fog(rs.color_filter) {
                    let list = if xlu_list { &mut out.xlu[xlu..] } else { &mut out.opa[opa..] };
                    for c in list.iter_mut().filter(|c| c.params.fog.is_none()) {
                        c.params.fog = Some(fog);
                    }
                }
                let at = (a.base().flags & crate::actor::ACTOR_FLAG_IGNORE_POINT_LIGHTS == 0).then_some(rs.pos);
                let bound = self.light_ctx.bind_all(at);
                // Then the shape's shadow (Actor_Draw's shadowDraw), from the actor's lights: the
                // bound point lights, then the environment's two directional lights.
                if let Some(s) = &rs.shadow {
                    let ls = &self.env_ctx.light_settings;
                    let mut feet: Vec<crate::shadow::FootLight> = bound.iter().map(|l| crate::shadow::FootLight { dir: l.dir, color: l.color }).collect();
                    feet.push(crate::shadow::FootLight { dir: ls.light1_dir, color: ls.light1_color });
                    feet.push(crate::shadow::FootLight { dir: ls.light2_dir, color: ls.light2_color });
                    crate::shadow::draw(s, rs.pos, rs.scale, rs.rot[1], &self.col, &feet, &mut out.opa);
                }
                let lights: Vec<eng_gfx::PointLight> = bound.into_iter().map(|l| eng_gfx::PointLight { dir: l.dir, color: l.color }).collect();
                if !lights.is_empty() {
                    for c in out.opa[opa..].iter_mut().chain(out.xlu[xlu..].iter_mut()) {
                        c.params.lights = lights.clone();
                    }
                }
            }
        }
    }

    /// `Actor_DrawAll` (every actor from its render state `frame`), then the target reticle.
    /// `Actor_Draw` binds the light list's point lights at the actor's position
    /// (`Lights_BindAll`; none with `ACTOR_FLAG_IGNORE_POINT_LIGHTS`) for everything the actor draws.
    pub fn draw(&self, frame: &RenderFrame, view: &ViewInfo, out: &mut DrawOut) {
        if self.file_select.is_some() {
            self.file_select_draw(out);
            return;
        }
        // Play_Draw's weather before Actor_DrawAll: the bolts (before the rooms in the C) and
        // the rain.
        crate::weather::draw(&self.rain, &self.lightning_bolts, view, out);
        if let Some(own) = self.own_place() {
            let here = |f: &&crate::flames::Flame| self.room_ctx.drawn().any(|r| r == f.room as i8);
            crate::copies::draw(&own.copies, &self.copies, frame.copies_clock, view, &mut out.opa);
            crate::flames::draw(own.flames.iter().filter(here), Mat4::IDENTITY, self.gameplay_frames, view, &mut out.xlu);
        }
        self.draw_actors(&frame.actors, view, out);
        // The end of Actor_DrawAll: the effects (drawn in the game frame, crate::effect), the Lens
        // of Truth's actors between its mask and its tint (Actor_DrawLensActors), then
        // TitleCard_Draw.
        out.opa.extend(self.effect_draws.opa.iter().cloned());
        out.xlu.extend(self.effect_draws.xlu.iter().cloned());
        if let Some(mode) = frame.lens {
            out.xlu.push(crate::lens::before_actors(mode));
            self.draw_actors(&frame.lens_actors, view, out);
            out.xlu.extend(crate::lens::after_actors(mode));
        }
        // Actor_DrawFaroresWindPointer (run in the game frame).
        out.xlu.extend(self.farores_wind.draws.iter().cloned());
        self.lights_draw_glow(view, out);
        // After Actor_DrawAll: the lens flare (crate::env_draw); and the pixels under the sun and
        // the glowing lights whose depths Environment_GraphCallback reads once the frame is drawn.
        if self.assets.is_some() && !self.pause_bg_ready() {
            self.draw_lens_flares(view, out);
            let [x, y] = self.env_statics.sun_depth_test;
            out.depth_probes = std::iter::once([x as i32, y as i32]).chain(self.glow_probes().iter().map(|p| p.pixel)).collect();
        }
        let draw_scene = !self.pause_bg_ready();
        if draw_scene {
            out.xlu.extend(self.draw_sandstorm());
            let mut title = Vec::new();
            self.title_ctx.draw(&mut title);
            out.overlay_2d.extend(title.iter().map(|s| s.draw_cmd()));
        }
        // Play_DrawOverlayElements: KaleidoScopeCall_Draw (the pause menu's list), then
        // Interface_Draw (the HUD either side of the reticle), then the message box.
        out.pause = self.kaleido_draw_cmds();
        if !out.pause.is_empty() {
            out.pause_view = Some(crate::kaleido::gfx::PAUSE_VIEW);
            out.portrait = self.kaleido_player_portrait();
        }
        // Play_Draw's cover elements: a circle transition (OVERLAY_DISP, after the menu's
        // POLY_OPA_DISP, under the HUD), in the pause pass with its own view; the two never
        // share a frame.
        if let Some(c) = self.circle_draw_cmd() {
            if out.pause.is_empty() {
                out.pause_view = Some(crate::transition::CIRCLE_VIEW);
                out.pause.push(c);
            } else {
                log::warn!("a circle transition under the pause menu: not drawn");
            }
        }
        let hud_pause = self.hud_pause();
        if self.interface_drawn() {
            let mut sprites = Vec::new();
            self.interface_ctx.draw_hud_1(&self.save, &mut sprites);
            self.minimap_draw(&mut sprites);
            out.overlay_2d.extend(sprites.iter().map(|s| s.draw_cmd()));
        }
        if draw_scene && self.save.game_mode == crate::save::GAMEMODE_NORMAL {
            crate::target::draw(&self.target_ctx, &self.actors, self.gameplay_frames, out);
        }
        if self.interface_drawn() {
            let mut sprites = Vec::new();
            self.interface_ctx.draw_hud_2(&self.save, &hud_pause, &mut sprites);
            // The end of Interface_Draw: the timer.
            self.interface_ctx.timers.draw(&self.save, &mut sprites);
            out.overlay_2d.extend(sprites.iter().map(|s| s.draw_cmd()));
        }
        self.msg_ctx.draw(out);
        out.letterbox_rows = frame.letterbox;
        out.distortion = self.view_distortion.matrix();
        // The game's frame is 4:3: its culling (`Actor_CullingVolumeTest` through the 4:3
        // `viewProjectionMtxF`) and its prerendered pictures stop at its edges, so a wider target
        // shows that middle and black beside it (ADR 0059).
        out.pillarbox = true;
        out.noise_seed = self.state_frames;
        // The fills, where Play_Draw draws them (the transition's under the overlay's HUD and
        // message box); over the saved pause background, the ones it was saved with.
        let (env, fade) = match self.pause_ctx.bg_fills {
            Some(f) if !draw_scene => f,
            _ => self.draw_fills(),
        };
        out.opa_fill = env;
        out.xlu_fill = env;
        // VisMono_Draw, after the transition's flash and under the HUD and the message box.
        out.vis_mono = Some(self.vis_mono_color).filter(|c| c[3] > 0);
        // Interface_Draw's black (unk_244, the game over's fade) over the transition's fade.
        // (The C draws it after the HUD, which the game over has hidden by then.)
        let unk_244 = self.interface_ctx.unk_244;
        out.overlay_fill = if unk_244 > 0 { Some(match fade { Some(f) => crate::play_scene::compose_fill(f, [0, 0, 0, unk_244 as u8]), None => [0, 0, 0, unk_244 as u8] }) } else { fade };
    }
}

/// `Actor_CullingVolumeTest` (`z_actor.c`): whether `projected` (with `w`) is inside the actor's
/// culling volume: a frustum from the eye to `cullingVolumeDistance`, with a box behind it (`w`
/// clamped to 1), widened by `cullingVolumeScale` and reaching `cullingVolumeDownward` below.
pub fn actor_culling_volume_test(a: &Actor, projected: Vec3, w: f32) -> bool {
    if projected.z > -a.culling_volume_scale && projected.z < a.culling_volume_distance + a.culling_volume_scale {
        let inv_w = if w < 1.0 { 1.0 } else { 1.0 / w };
        if (projected.x.abs() - a.culling_volume_scale) * inv_w < 1.0 && (projected.y + a.culling_volume_downward) * inv_w > -1.0 && (projected.y - a.culling_volume_scale) * inv_w < 1.0 {
            return true;
        }
    }
    false
}

/// `Actor_DrawAll`'s pass over one actor before its draw: `projectedPos` and `projectedW`
/// (`SkinMatrix_Vec3fMtxFMultXYZW` on `viewProjectionMtxF`), `ACTOR_FLAG_INSIDE_CULLING_VOLUME` from
/// `Actor_CullingCheck`. Returns whether it's drawn by its culling (in the volume, or
/// `ACTOR_FLAG_DRAW_CULLING_DISABLED`); the caller checks `init == NULL`.
pub fn actor_draw_all_cull(a: &mut Actor, view_proj: Mat4) -> bool {
    use crate::actor::ACTOR_FLAG_DRAW_CULLING_DISABLED;
    let c = view_proj * a.world_pos.extend(1.0);
    a.projected_pos = c.truncate();
    a.projected_w = c.w;
    if actor_culling_volume_test(a, a.projected_pos, a.projected_w) {
        a.flags |= ACTOR_FLAG_INSIDE_CULLING_VOLUME;
    } else {
        a.flags &= !ACTOR_FLAG_INSIDE_CULLING_VOLUME;
    }
    // Killed (draw == NULL): not drawn.
    !a.killed && a.flags & (ACTOR_FLAG_DRAW_CULLING_DISABLED | ACTOR_FLAG_INSIDE_CULLING_VOLUME) != 0
}

/// `Actor_Draw`'s colour filter (`colorFilterParams`, `colorFilterTimer`): the colour (grey,
/// red or blue at the filter's intensity), then `func_80026400` (OPA) or `func_80026860` (XLU):
/// `gSPFogPosition(0, 2800 * |cos| + 1700)` over the duration. Returns the fog and whether
/// it's the XLU list's.
pub fn color_filter_fog((params, timer): (u16, u8)) -> Option<(eng_gfx::FogOverride, bool)> {
    use crate::actor::*;
    if timer == 0 {
        return None;
    }
    let intensity = colorfilter_get_colorintensity(params) | 7;
    let mut color = [0u8, 0, 0, 255];
    if params & COLORFILTER_COLORFLAG_GRAY != 0 {
        color = [intensity, intensity, intensity, 255];
    } else if params & COLORFILTER_COLORFLAG_RED != 0 {
        color[0] = intensity;
    } else {
        color[2] = intensity;
    }
    let duration = colorfilter_get_duration(params) as i16;
    // (PLATFORM_GC: a duration of 0 sets no fog.)
    if duration == 0 {
        return None;
    }
    let cos = eng_math::cos_s(((0x4000 / duration) as i32 * timer as i32) as i16);
    let far = (2800.0 * cos.abs()) as i16 as i32 + 1700;
    Some((crate::gbi::sp_fog_position(color, 0, far), params & COLORFILTER_BUFFLAG_XLU != 0))
}

/// Builds the game frame's `Input` from a scripted pad state, holding `prev` for edge
/// detection (what `PadMgr` would produce if polled once per frame).
pub fn scripted_input(prev: PadState, cur: PadState) -> Input {
    let mut p = PadMgr::default();
    p.poll(prev);
    p.request();
    p.poll(cur);
    p.request()
}

/// `Actor_Draw`'s model matrix: translate, rotate by the shape yaw, scale.
pub fn actor_matrix(pos: Vec3, yaw: i16, scale: f32) -> Mat4 {
    Mat4::from_translation(pos) * Mat4::from_rotation_y(eng_math::binang_to_rad(yaw)) * Mat4::from_scale(Vec3::splat(scale))
}

/// `Actor_Draw`'s full model matrix from a render state: `Matrix_SetTranslateRotateYXZ` at the
/// position raised by `shape.yOffset * scale.y`, with the shape rotation (Y, then X, then Z),
/// then `Matrix_Scale`.
pub fn actor_draw_matrix(rs: &RenderState) -> Mat4 {
    let r = |a: i16| eng_math::binang_to_rad(a);
    Mat4::from_translation(rs.pos + Vec3::Y * (rs.y_offset * rs.scale.y))
        * Mat4::from_rotation_y(r(rs.rot[1]))
        * Mat4::from_rotation_x(r(rs.rot[0]))
        * Mat4::from_rotation_z(r(rs.rot[2]))
        * Mat4::from_scale(rs.scale)
}

/// The game's random number generator (`qrand.c`, and `z_actor.c`'s float helpers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rand {
    /// `sRandInt`.
    pub state: u32,
}

impl Default for Rand {
    /// `static u32 sRandInt = 1`.
    fn default() -> Rand {
        Rand { state: 1 }
    }
}

impl Rand {
    /// `Rand_Next`.
    pub fn next(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.state
    }
    /// `Rand_ZeroOne`: [0, 1).
    pub fn zero_one(&mut self) -> f32 {
        let s = self.next();
        f32::from_bits((s >> 9) | 0x3F80_0000) - 1.0
    }
    /// `Rand_Centered`: [-0.5, 0.5).
    pub fn centered(&mut self) -> f32 {
        let s = self.next();
        f32::from_bits((s >> 9) | 0x3F80_0000) - 1.5
    }
    /// `Rand_ZeroFloat`.
    pub fn zero_float(&mut self, f: f32) -> f32 {
        self.zero_one() * f
    }
    /// `Rand_CenteredFloat`.
    pub fn centered_float(&mut self, f: f32) -> f32 {
        (self.zero_one() - 0.5) * f
    }
    /// `Rand_S16Offset`.
    pub fn s16_offset(&mut self, base: i16, range: i16) -> i16 {
        ((self.zero_one() * range as f32) as i16).wrapping_add(base)
    }
}

/// `!Object_IsLoaded(&play->objectCtx, actor->objectSlot)` for an initialised actor that
/// spawned by id (actors built directly have no bank).
fn base_bank_dropped(a: &Actor, objects: &ObjectContext) -> bool {
    a.obj_bank_index.is_some_and(|b| !objects.is_loaded(b))
}
