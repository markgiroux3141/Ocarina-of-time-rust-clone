//! Platforms on the water, water that sinks and platforms that rise: `Bg_Ydan_Hasi`
//! (`ovl_Bg_Ydan_Hasi/z_bg_ydan_hasi.c`), its switch flag a condition.
//!
//! - **Floating** (`gDTSlidingPlatformCol`, 0.15 across): slides 165 each way along its facing over 256
//!   updates and bobs 2 up and down over 50, 20 above the water it's placed on.
//! - **Water** is a sheet that has the place's water it lies in at its height. Once its condition
//!   holds it sinks 47 at 0.5 an update; when it stops, it rises at 1.
//! - **Rising** (`gDTRisingPlatformsCol`, three together): once their condition holds, the camera shows
//!   them come up 120 at 3 an update; when it stops they go back down. They're not to be seen while
//!   they're down; their collision is there all along.
//!
//! In the original each counts how long it stays, with the clock's tick, and then turns its own switch
//! off (600 and 260 updates): here that's the switch's own `lasts`. Its water is always the scene's
//! second, 5 lower than the sheet is placed.

use std::f64::consts::PI;
use std::sync::Arc;

use eng_collision::dyna::{BG_ACTOR_MAX, DYNA_TRANSFORM_POS, ScaleRotPos, srt_matrix};
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s, step_to_f};
use glam::Vec3;
use kit_world::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use kit_project::{Kind, Prefab, Setting};
use kit_world::actor_ctx::{ACTORCAT_BG, ActorImpl};
use kit_world::audio::sfx::SFX_FLAG;
use kit_world::camera::CAM_ID_MAIN;
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use kit_world::scene_table::gfx_two_tex_scroll;
use kit_world::things::{Thing, ThingKind};

use crate::helpers::{set_bg_actor, source};

/// `ACTOR_BG_YDAN_HASI` (`actor_table.h`: 0x0050).
const ACTOR_BG_YDAN_HASI: i16 = 0x0050;
const OBJECT: &str = "object_ydan_objects";
/// `gDTSlidingPlatformCol`, the floating block's.
pub const COLLISION: &str = "gDTSlidingPlatformCol";
/// `gDTRisingPlatformsCol`, the three platforms'.
pub const RISING_COLLISION: &str = "gDTRisingPlatformsCol";
/// `BgYdanHasi_Draw`'s `dLists`, by kind.
pub const DISPLAY_LIST: &str = "gDTSlidingPlatformDL";
pub const WATER_DISPLAY_LIST: &str = "gDTWaterPlaneDL";
pub const RISING_DISPLAY_LIST: &str = "gDTRisingPlatformsDL";

/// `HasiType`.
const HASI_WATER_BLOCK: usize = 0;
const HASI_WATER: usize = 1;
const HASI_THREE_BLOCKS: usize = 2;

const fn kind(name: &'static str, about: &'static str, settings: &'static [Setting], look: usize) -> ThingKind {
    ThingKind {
        prefab: Prefab { name, about, settings, facts: &[], acts: &[] },
        id: ACTOR_BG_YDAN_HASI,
        category: ACTORCAT_BG,
        flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
        object: OBJECT,
        needs: &[],
        look,
        init: BgYdanHasi::init,
    }
}

pub static KINDS: [ThingKind; 3] = [
    kind(
        "platforms/floating",
        "a platform that floats to and fro on the water it's placed in",
        &[
            Setting::new("slides", Kind::Number(0.0, 5000.0, Some(165.0)), "how far it goes each way, along its facing"),
            Setting::new("every", Kind::Number(1.0, 600.0, Some(12.8)), "seconds there and back"),
        ],
        HASI_WATER_BLOCK,
    ),
    kind(
        "platforms/rising",
        "three platforms in a row that come up out of nowhere",
        &[
            Setting::new("rises_when", Kind::When, "they're up while this holds, such as \"switch.on\"").needed(),
            Setting::new("by", Kind::Number(10.0, 5000.0, Some(120.0)), "how far they come up"),
            Setting::new("camera", Kind::YesNo(true), "the camera shows them coming up"),
        ],
        HASI_THREE_BLOCKS,
    ),
    kind(
        "water/sinking",
        "a sheet of water that sinks and comes back, and with it the place's water it lies in",
        &[Setting::new("sinks_when", Kind::When, "it's low while this holds, such as \"switch.on\"").needed(), Setting::new("by", Kind::Number(1.0, 5000.0, Some(47.0)), "how far it sinks")],
        HASI_WATER,
    ),
];

/// `NA_SE_EV_ELEVATOR_MOVE`, `NA_SE_EV_WATER_LEVEL_DOWN` (`environmentbank_table.h`: 0x2824,
/// 0x285E).
pub const NA_SE_EV_ELEVATOR_MOVE: u16 = 0x2824;
pub const NA_SE_EV_WATER_LEVEL_DOWN: u16 = 0x285E;

/// The water's bake: `gDTWaterPlaneDL` after `Gfx_SetupDL_25Xlu` (the bake's start), with
/// `Gfx_TwoTexScroll` on segment 8 (docs/adr/0012-actor-bakes.md).
pub const BAKE_WATER: &str = "Bg_Ydan_Hasi/water";
const SEG_SCROLL: u8 = 0x08;

/// `BgYdanHasi_Draw`'s scroll at `gameplayFrames` (a `u32`, so `-frames % 128` is taken
/// unsigned): `Gfx_TwoTexScroll(.., G_TX_RENDERTILE, -frames % 128, frames % 128, 0x20, 0x20, 1,
/// frames % 128, frames % 128, 0x20, 0x20)`.
pub fn water_scroll(gameplay_frames: u32) -> Vec<(u32, u32)> {
    let f = gameplay_frames % 128;
    gfx_two_tex_scroll(0, gameplay_frames.wrapping_neg() % 128, f, 0x20, 0x20, 1, f, f, 0x20, 0x20)
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `BgYdanHasi_UpdateFloatingBlock`.
    Float,
    /// `BgYdanHasi_InitWater`: at its height.
    WaterUp,
    /// `BgYdanHasi_MoveWater`: on its way down, and up.
    WaterSinks,
    WaterRises,
    /// `BgYdanHasi_DecWaterTimer`.
    WaterDown,
    /// `BgYdanHasi_SetupThreeBlocks`.
    BlocksDown,
    /// `BgYdanHasi_UpdateThreeBlocks`: up, or on their way.
    BlocksUp,
    BlocksSink,
}

pub struct BgYdanHasi {
    /// `dyna.actor`: position, `world.rot` = `shape.rot` (from the spawn) and scale.
    pub actor: Actor,
    /// `dyna.bgId` (`BG_ACTOR_MAX` for the water, which sets none: `BGACTOR_NEG_ONE`).
    pub bg: u16,
    pub action: Action,
    thing: Arc<Thing>,
    /// Which of the place's waters it's in.
    water: Option<usize>,
    /// `timer`.
    pub timer: i16,
    /// `dyna.actor.draw` isn't `NULL` (the three platforms are undrawn until they rise).
    pub drawn: bool,
}

/// How far above or below its water a sheet or a platform may be placed.
const NEAR_WATER: f32 = 200.0;

impl BgYdanHasi {
    /// `BgYdanHasi_Init`: scale 0.1 (`sInitChain`). The water puts the surface at its height; the
    /// block is 0.15 across, 20 above it; the platforms are undrawn with their focus 40 up.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        // ICHAIN_VEC3F_DIV1000(scale, 100).
        actor.scale = Vec3::splat(0.1);
        let look = thing.kind.look;
        let mut this = BgYdanHasi { actor, bg: BG_ACTOR_MAX, action: Action::Float, thing, water: None, timer: 0, drawn: true };
        if look != HASI_THREE_BLOCKS {
            this.water = usize::try_from(play.col.find_water_box(this.actor.world_pos, NEAR_WATER, play.col.water_room)).ok();
            if this.water.is_none() {
                log::warn!("{}: there's no water where it is", this.thing.name);
            }
        }
        match look {
            HASI_WATER => {
                this.action = Action::WaterUp;
                this.set_water_surface(play);
            }
            HASI_WATER_BLOCK => {
                this.actor.scale.z = 0.15;
                this.actor.scale.x = 0.15;
                if let Some(y) = this.water_surface(play) {
                    this.actor.world_pos.y = y + 20.0;
                }
            }
            _ => {
                this.drawn = false;
                this.action = Action::BlocksDown;
                this.actor.set_focus(40.0);
            }
        }
        if look != HASI_WATER {
            this.bg = set_bg_actor(play, &this.actor, OBJECT, if look == HASI_WATER_BLOCK { COLLISION } else { RISING_COLLISION }, DYNA_TRANSFORM_POS);
        }
        Box::new(this)
    }

    /// `waterBox->ySurface`, as the float the C's `f32` arithmetic reads.
    fn water_surface(&self, play: &PlayState) -> Option<f32> {
        play.col.water_box_surface(self.water?).map(f32::from)
    }

    /// `waterBox->ySurface = world.pos.y`, truncated.
    fn set_water_surface(&self, play: &mut PlayState) {
        if let Some(w) = self.water {
            play.col.set_water_box_surface(w, self.actor.world_pos.y as i32 as i16);
        }
    }

    fn by(&self) -> f32 {
        self.thing.settings.number("by").unwrap_or(0.0)
    }

    /// `BgYdanHasi_UpdateFloatingBlock`: to and fro along the facing, 20 above the
    /// water, and ±2 of bobbing over the 50-frame timer.
    fn update_floating_block(&mut self, play: &PlayState) {
        // sinf((gameplayFrames & 0xFF) * (M_PI / 128)) * 165.0f: the product in double.
        let s = &self.thing.settings;
        let period = (s.number("every").unwrap_or(12.8) * 20.0).round().max(2.0) as u32;
        let frames_after_math = (((play.gameplay_frames % period) as f64 * (PI / (period as f64 / 2.0))) as f32).sin() * s.number("slides").unwrap_or(165.0);
        let (home, yaw) = (self.actor.home_pos, self.actor.world_rot.y);
        self.actor.world_pos.x = (sin_s(yaw) * frames_after_math) + home.x;
        self.actor.world_pos.z = (cos_s(yaw) * frames_after_math) + home.z;
        self.actor.world_pos.y = self.water_surface(play).map_or(self.actor.home_pos.y, |y| y + 20.0);
        if self.timer != 0 {
            self.timer -= 1;
        }
        if self.timer == 0 {
            self.timer = 50;
        }
        self.actor.world_pos.y += 2.0 * ((self.timer as f64 * (PI / 25.0)) as f32).sin();
    }

    /// `BgYdanHasi_InitWater`, `BgYdanHasi_MoveWater` and `BgYdanHasi_DecWaterTimer`: down at 0.5 while
    /// its condition holds, back up at 1. The sound each update it moves, and the water with it.
    fn update_water(&mut self, play: &mut PlayState) {
        let low = play.holds(self.thing.settings.when("sinks_when"));
        match self.action {
            // (It sets off an update after.)
            Action::WaterUp => {
                if low {
                    self.action = Action::WaterSinks;
                }
                return;
            }
            Action::WaterDown if low => return,
            Action::WaterDown => {
                self.action = Action::WaterRises;
                return;
            }
            _ => {}
        }
        self.action = if low {
            let bottom = self.actor.home_pos.y - self.by();
            if step_to_f(&mut self.actor.world_pos.y, bottom, 0.5) { Action::WaterDown } else { Action::WaterSinks }
        } else if step_to_f(&mut self.actor.world_pos.y, self.actor.home_pos.y, 1.0) {
            Action::WaterUp
        } else {
            Action::WaterRises
        };
        self.actor.play_sfx_flagged_centered2(NA_SE_EV_WATER_LEVEL_DOWN - SFX_FLAG);
        self.set_water_surface(play);
    }

    /// `BgYdanHasi_SetupThreeBlocks` and `BgYdanHasi_UpdateThreeBlocks`: as their condition starts to
    /// hold, drawn, with one-point cutscene 3040 on them for 30 updates; then up at 3 (the elevator's
    /// sound while they move). When it stops, down at 3, and undrawn once there.
    fn update_three_blocks(&mut self, play: &mut PlayState) {
        let up = play.holds(self.thing.settings.when("rises_when"));
        if self.action == Action::BlocksDown {
            if up {
                self.drawn = true;
                self.action = Action::BlocksUp;
                if self.thing.settings.yes("camera") {
                    let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
                    play.onepoint_cutscene_init(3040, 30, me, CAM_ID_MAIN);
                }
            }
            return;
        }
        self.action = if up { Action::BlocksUp } else { Action::BlocksSink };
        let to = if up { self.actor.home_pos.y + self.by() } else { self.actor.home_pos.y };
        if !step_to_f(&mut self.actor.world_pos.y, to, 3.0) {
            self.actor.play_sfx_flagged_centered2(NA_SE_EV_ELEVATOR_MOVE - SFX_FLAG);
        } else if !up {
            self.drawn = false;
            self.action = Action::BlocksDown;
        }
    }
}

impl ActorImpl for BgYdanHasi {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `BgYdanHasi_Update`, and the new transform for `DynaPoly_UpdateContext` (which runs after
    /// the BG category).
    fn update(&mut self, play: &mut PlayState) {
        match self.thing.kind.look {
            HASI_WATER_BLOCK => self.update_floating_block(play),
            HASI_WATER => self.update_water(play),
            _ => self.update_three_blocks(play),
        }
        if self.bg != BG_ACTOR_MAX {
            play.col.dyna.set_source(self.bg, source(&self.actor));
        }
    }

    /// `BgYdanHasi_Destroy`: `DynaPoly_DeleteBgActor` (nothing for the water's
    /// `BGACTOR_NEG_ONE`).
    fn destroy(&mut self, play: &mut PlayState) {
        play.col.dyna.delete_bg_actor(self.bg);
    }

    /// `DynaPolyActor_IsPlayerOnTop` and the like read the interact flags `Actor_UpdateAll`
    /// clears after it.
    fn dyna_bg_id(&self) -> Option<u16> {
        (self.bg != BG_ACTOR_MAX).then_some(self.bg)
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.switches = vec![self.drawn as u32];
        rs
    }

    /// `BgYdanHasi_Draw`: the block's and the platforms' lists with `Gfx_DrawDListOpa` under
    /// `Actor_Draw`'s matrix (the same translate/rotate/scale DynaPoly uses); the water plane
    /// translucent (`Gfx_SetupDL_25Xlu`), its scroll on segment 8. Nothing while `draw` is
    /// `NULL`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if rs.switches.first() != Some(&1) {
            return;
        }
        match self.thing.kind.look {
            HASI_WATER_BLOCK | HASI_THREE_BLOCKS => {
                let dl = if self.thing.kind.look == HASI_WATER_BLOCK { DISPLAY_LIST } else { RISING_DISPLAY_LIST };
                let t = ScaleRotPos { scale: rs.scale, rot: rs.rot, pos: rs.pos };
                out.opa.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, dl)), srt_matrix(&t)));
            }
            _ => {
                let mut sv = SegmentValues::default();
                sv.read(SEG_SCROLL, &water_scroll(play.gameplay_frames));
                out.xlu.push(DrawCmd {
                    mesh: MeshKey::named(keys::bake(BAKE_WATER)),
                    transform: actor_draw_matrix(rs),
                    bones: Vec::new(),
                    params: DrawParams { segments: Some(sv), ..Default::default() },
                });
            }
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
