//! `Demo_Ext` (`ovl_Demo_Ext/z_demo_ext.c`): the dark vortex Nabooru is drawn down into in the desert
//! (`gSpot11`'s layer 5, with Twinrova over it): `object_fhg`'s `gPhantomWarpDL` laid flat, scrolling and
//! turning.
//!
//! The cutscene's actor channel 5 runs it: cue 1 nothing, 2 the vortex at the cue's place, 3 it shrinks
//! and fades over 40 frames and goes.
//!
//! The whole overlay is ported (its `kREG`s, a debug build's, at 0). @bug (game): the scroll's loop runs
//! 3 to 1, so the first texture never moves across.
//!
//! Params: `params` isn't read.
//! Flags: none.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_NPC, ActorImpl, ActorProfile};
use oot_game::actor_schema::ActorSchema;
use oot_game::audio::sfx::{NA_SE_EV_FANTOM_WARP_L, SFX_FLAG};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::scene_table::gfx_two_tex_scroll;
use oot_game::sys_matrix::MtxF;

use crate::bg_mori::actor_base;
use crate::demo_effect::cue_on;

/// `ACTOR_DEMO_EXT` (`actor_table.h`: 0x0118).
pub const ACTOR_DEMO_EXT: i16 = 0x0118;
/// `OBJECT_FHG`.
pub const OBJECT: &str = "object_fhg";

/// `Demo_Ext_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_DEMO_EXT, name: "Demo_Ext", category: ACTORCAT_NPC, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// Demo_Ext's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[], flags: &[], todo: false, objects: &[], texts: &[] };

const BAKE: &str = "Demo_Ext/vortex";
const SEG_COLOR: u8 = 0x0E;
const SEG_SCROLL: u8 = 0x08;
/// `(kREG(35) + 40.0f)`: the frames it takes to go.
const CLOSING: f32 = 40.0;
/// `kREG(19) + 400.0f` and the rest: its size.
const SCALE: Vec3 = Vec3::new(400.0, 100.0, 400.0);

fn scroll(s: [i16; 4]) -> Vec<(u32, u32)> {
    let s = s.map(|v| v as i32 as u32);
    gfx_two_tex_scroll(0, s[0], s[1], 0x40, 0x40, 1, s[2], s[3], 0x40, 0x40)
}

pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![
            // gDPSetPrimColor(.., 0, 128, 140, 80, 140, primAlpha): its LOD fraction 128.
            (SEG_COLOR, BakeSegment::Dynamic(colors(255, 255))),
            (SEG_SCROLL, BakeSegment::Dynamic(scroll([0; 4]))),
        ],
        prelude: vec![SEG_COLOR],
        body: BakeBody::DLists(vec![(OBJECT.into(), "gPhantomWarpDL".into())]),
    }]
}

/// `gDPSetPrimColor(0, 128, 140, 80, 140, prim_alpha)`, `gDPSetEnvColor(90, 50, 95, env_alpha)`.
fn colors(prim_alpha: u8, env_alpha: u8) -> Vec<(u32, u32)> {
    vec![(0xFA00_0080, u32::from_be_bytes([140, 80, 140, prim_alpha])), (0xFB00_0000, u32::from_be_bytes([90, 50, 95, env_alpha])), (0xDF00_0000, 0)]
}

/// `DemoExtAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Wait,
    Maintain,
    Dispell,
}

pub struct DemoExt {
    pub actor: Actor,
    pub action: Action,
    /// `drawMode` `EXT_DRAW_VORTEX`.
    pub drawn: bool,
    pub cue_id: i32,
    pub rotation_pitch: i16,
    pub cur_scroll: [i16; 4],
    pub scroll_incr: [i16; 4],
    pub prim_alpha: u8,
    pub env_alpha: u8,
    pub scale: Vec3,
    pub alpha_timer: f32,
}

impl DemoExt {
    /// `DemoExt_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        Box::new(DemoExt {
            actor,
            action: Action::Wait,
            drawn: false,
            cue_id: 0,
            rotation_pitch: 0,
            cur_scroll: [0; 4],
            scroll_incr: [25, 40, 5, 30],
            prim_alpha: 255,
            env_alpha: 255,
            scale: SCALE,
            alpha_timer: 0.0,
        })
    }

    /// `DemoExt_PlayVortexSFX`.
    fn play_vortex_sfx(&mut self) {
        if self.alpha_timer <= CLOSING - 15.0 {
            self.actor.play_sfx_flagged(NA_SE_EV_FANTOM_WARP_L - SFX_FLAG);
        }
    }

    /// `DemoExt_HandleCues`.
    fn handle_cues(&mut self, play: &PlayState) {
        let Some(cue) = cue_on(play, 5) else { return };
        let id = cue.action as i32;
        if id == self.cue_id {
            return;
        }
        match id {
            1 => (self.action, self.drawn) = (Action::Wait, false),
            2 => {
                // DemoExt_SetupMaintainVortex.
                self.actor.world_pos = Vec3::new(cue.start_pos[0] as f32, cue.start_pos[1] as f32, cue.start_pos[2] as f32);
                self.actor.shape_rot.y = cue.rot[1];
                self.actor.world_rot.y = cue.rot[1];
                (self.action, self.drawn) = (Action::Maintain, true);
            }
            3 => (self.action, self.drawn) = (Action::Dispell, true),
            _ => log::warn!("Demo_Ext: there is no such action ({id})"),
        }
        self.cue_id = id;
    }

    /// `DemoExt_SetScrollAndRotation`.
    fn set_scroll_and_rotation(&mut self) {
        for i in 1..4 {
            self.cur_scroll[i] = self.cur_scroll[i].wrapping_add(self.scroll_incr[i]);
        }
        self.rotation_pitch = self.rotation_pitch.wrapping_add(1000);
    }
}

impl ActorImpl for DemoExt {
    actor_base!();

    /// `DemoExt_Update`: `DemoExt_Wait`, `DemoExt_MaintainVortex`, `DemoExt_DispellVortex`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Wait => self.handle_cues(play),
            Action::Maintain => {
                self.play_vortex_sfx();
                self.set_scroll_and_rotation();
                self.handle_cues(play);
            }
            Action::Dispell => {
                self.play_vortex_sfx();
                self.set_scroll_and_rotation();
                // DemoExt_SetColorsAndScales.
                let shrink = ((CLOSING - self.alpha_timer) / CLOSING).max(0.0);
                self.prim_alpha = (255.0 * shrink) as u8;
                self.env_alpha = (255.0 * shrink) as u8;
                self.scale = SCALE * shrink;
                // DemoExt_FinishClosing.
                self.alpha_timer += 1.0;
                if CLOSING <= self.alpha_timer {
                    self.actor.kill();
                }
            }
        }
    }

    fn has_draw(&self) -> bool {
        self.drawn
    }

    /// `DemoExt_DrawVortex`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let mut m = MtxF::from_mat4(actor_draw_matrix(rs));
        m.scale(self.scale.x, self.scale.y, self.scale.z);
        m.rotate_zyx(0x4000, self.rotation_pitch, 0);
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL, &scroll(self.cur_scroll));
        sv.read(SEG_COLOR, &colors(self.prim_alpha, self.env_alpha));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: m.to_mat4(), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
