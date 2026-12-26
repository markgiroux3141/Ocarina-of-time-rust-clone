//! `Bg_Mori_Idomizu` (`ovl_Bg_Mori_Idomizu/z_bg_mori_idomizu.c`): the water of the Forest Temple's two
//! courtyards and the well between them, of `object_mori_objects` (`gMoriIdomizuWaterDL`, its texture
//! `object_mori_tex`'s).
//!
//! Its three rooms (7, 8, 9: the two courtyards and the well) each place it; the first to load is the
//! one there is (`sIsSpawned`), in no room (`room` -1), always at (119, -1820). It keeps the scene's
//! water boxes 2, 3 and 4 at its height: 184, or drained, -282, by the switch flag. The flag changed:
//! one-point 3240 (70 frames), and 20 frames later the water moves 3.5 a frame
//! (`NA_SE_EV_WATER_LEVEL_DOWN` for 70 frames), from 0 when it comes back. Link out of the three
//! rooms: set to its level at once and gone.
//!
//! The whole overlay is ported.
//!
//! The original's: the Forest Temple: 0x0026 at (1265, 174, -1760), (-1027, 174, -1760) and
//! (119, -282, -1820).
//!
//! Params: `switchFlag` bits 0 to 5 (set: drained).
//! Flags: reads switch flag `switchFlag`.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::step_to_f;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BG, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, ObjectNeed};
use oot_game::audio::sfx::SFX_FLAG;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::pack::{BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_mori::{self, OBJECT, actor_base};

/// `ACTOR_BG_MORI_IDOMIZU` (`actor_table.h`: 0x00E4).
pub const ACTOR_BG_MORI_IDOMIZU: i16 = 0x00E4;
pub const DL: &str = "gMoriIdomizuWaterDL";
const BAKE: &str = "Bg_Mori_Idomizu/water";
const SEG_SCROLL: u8 = 0x09;
const SEG_ENV: u8 = 0x0C;
/// `NA_SE_EV_WATER_LEVEL_DOWN` (`environmentbank_table.h`: 0x285E).
pub const NA_SE_EV_WATER_LEVEL_DOWN: u16 = 0x285E;
/// The water's levels, and the scene's water boxes at it.
pub const WATER_FULL: f32 = 184.0;
pub const WATER_DRAINED: f32 = -282.0;
pub const WATER_BOXES: [usize; 3] = [2, 3, 4];
/// The rooms it's in.
pub const ROOMS: [i8; 3] = [7, 8, 9];
pub const ONEPOINT_WATER: i16 = 3240;

/// `Bg_Mori_Idomizu_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_MORI_IDOMIZU,
    name: "Bg_Mori_Idomizu",
    category: ACTORCAT_BG,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `PARAMS_GET_U(params, 0, 6)`.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set: the water drained (-282), else at 184");

/// Bg_Mori_Idomizu's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG],
    flags: &[FlagUse::new(Flag::Switch("switchFlag")).reads().note("the water's level; one-point 3240 when it changes")],
    todo: false,
    objects: &[ObjectNeed::new(bg_mori::TEX_OBJECT).note("its texture (segment 8)")],
    texts: &[],
};

/// The overlay's static: `sIsSpawned`.
#[derive(Debug, Default)]
pub struct Statics {
    pub is_spawned: bool,
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitForMoriTex,
    Main,
}

pub struct BgMoriIdomizu {
    pub actor: Actor,
    pub action: Action,
    pub target_water_level: f32,
    pub prev_switch_flag_set: bool,
    /// The one there is.
    pub is_loaded: bool,
    pub drain_timer: i16,
    pub mori_tex_object_slot: Option<usize>,
    pub drawn: bool,
}

/// `BgMoriIdomizu_Draw`'s scroll at `gameplayFrames`.
fn water_scroll(frames: u32) -> Vec<(u32, u32)> {
    let f = frames % 128;
    gfx_two_tex_scroll(0, 0x7F - f, f, 0x20, 0x20, 1, f, f, 0x20, 0x20)
}

/// The water: `gDPSetEnvColor(0, 0, 0, 128)`, its scroll on segment 9.
pub fn bakes() -> Vec<MeshBake> {
    let mut b = bg_mori::bake(BAKE, OBJECT, &[DL], vec![(SEG_SCROLL, BakeSegment::Dynamic(water_scroll(0))), (SEG_ENV, BakeSegment::Commands(vec![(0xFB00_0000, 0x0000_0080), (0xDF00_0000, 0)]))]);
    b.prelude = vec![SEG_ENV];
    vec![b]
}

/// `BgMoriIdomizu_SetWaterLevel`.
fn set_water_level(play: &mut PlayState, water_level: i16) {
    for i in WATER_BOXES {
        if !play.col.set_water_box_surface(i, water_level) {
            log::error!("Bg_Mori_Idomizu: the scene has no waterBoxes[{i}]");
        }
    }
}

impl BgMoriIdomizu {
    /// `BgMoriIdomizu_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = BgMoriIdomizu { actor, action: Action::WaitForMoriTex, target_water_level: 0.0, prev_switch_flag_set: false, is_loaded: false, drain_timer: 0, mori_tex_object_slot: None, drawn: false };
        if play.overlay_static::<Statics>(ACTOR_BG_MORI_IDOMIZU).is_spawned {
            this.actor.kill();
            return Box::new(this);
        }
        this.actor.scale = Vec3::new(1.1, 1.0, 1.0);
        this.actor.world_pos.x = 119.0;
        this.actor.world_pos.z = -1820.0;
        this.prev_switch_flag_set = play.flags.get_switch(this.switch_flag());
        this.actor.world_pos.y = if this.prev_switch_flag_set { WATER_DRAINED } else { WATER_FULL };
        set_water_level(play, this.actor.world_pos.y as i32 as i16);
        this.mori_tex_object_slot = bg_mori::mori_tex_slot(play);
        if this.mori_tex_object_slot.is_none() {
            log::error!("Bg_Mori_Idomizu: Error : Bank danger!");
            this.actor.kill();
            return Box::new(this);
        }
        play.overlay_static::<Statics>(ACTOR_BG_MORI_IDOMIZU).is_spawned = true;
        this.is_loaded = true;
        this.actor.room = -1;
        Box::new(this)
    }

    /// `PARAMS_GET_U(this->actor.params, 0, 6)`.
    pub fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// `BgMoriIdomizu_Main`.
    fn main(&mut self, play: &mut PlayState) {
        let room_num = play.room_ctx.cur.num;
        let switch_flag_set = play.flags.get_switch(self.switch_flag());
        self.target_water_level = if switch_flag_set { WATER_DRAINED } else { WATER_FULL };
        if switch_flag_set != self.prev_switch_flag_set {
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(ONEPOINT_WATER, 70, me, CAM_ID_MAIN);
            self.drain_timer = 90;
            if !switch_flag_set {
                self.actor.world_pos.y = 0.0;
            }
        }
        self.drain_timer = self.drain_timer.wrapping_sub(1);
        if ROOMS.contains(&room_num) {
            if self.drain_timer < 70 {
                step_to_f(&mut self.actor.world_pos.y, self.target_water_level, 3.5);
                set_water_level(play, self.actor.world_pos.y as i32 as i16);
                if self.drain_timer > 0 {
                    play.audio.play_sfx_centered2(NA_SE_EV_WATER_LEVEL_DOWN - SFX_FLAG);
                }
            }
        } else {
            self.actor.world_pos.y = self.target_water_level;
            set_water_level(play, self.actor.world_pos.y as i32 as i16);
            self.actor.kill();
            return;
        }
        self.prev_switch_flag_set = switch_flag_set;
    }
}

impl ActorImpl for BgMoriIdomizu {
    actor_base!();

    /// `BgMoriIdomizu_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            // BgMoriIdomizu_WaitForMoriTex.
            Action::WaitForMoriTex => {
                if self.mori_tex_object_slot.is_some_and(|s| play.object_ctx.is_loaded(s)) {
                    self.action = Action::Main;
                    self.drawn = true;
                }
            }
            Action::Main => self.main(play),
        }
    }

    /// `BgMoriIdomizu_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        if self.is_loaded {
            play.overlay_static::<Statics>(ACTOR_BG_MORI_IDOMIZU).is_spawned = false;
        }
    }

    /// `BgMoriIdomizu_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        if !self.drawn {
            return;
        }
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &water_scroll(play.gameplay_frames));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
