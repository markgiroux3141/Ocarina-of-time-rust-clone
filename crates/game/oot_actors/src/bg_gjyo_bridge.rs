//! `Bg_Gjyo_Bridge` (`ovl_Bg_Gjyo_Bridge/z_bg_gjyo_bridge.c`): the rainbow bridge to Ganon's Castle: a
//! DynaPoly actor of `object_gjyo_objects` (`gRainbowBridgeCol`, `gRainbowBridgeDL`).
//!
//! Neither drawn nor solid until the sages make it: with the Spirit and Shadow Medallions and the Light
//! Arrows, Link at the cliff's edge (x -70 to 300, z 1340 to 1662, above 1340) starts
//! `gRainbowBridgeCs` (`BgGjyoBridge_TriggerCutscene`); its cue 2 on channel 2 brings the bridge and
//! sets `EVENTCHKINF_CREATED_RAINBOW_BRIDGE` (`BgGjyoBridge_SpawnBridge`), with which it's there from
//! then on.
//!
//! The whole overlay is ported.
//!
//! The original's: outside Ganon's Castle, (-197, 1571, 1037).
//!
//! Params: none.
//! Flags: `EVENTCHKINF_CREATED_RAINBOW_BRIDGE` (read, set).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Vec3;
use oot_game::actor::Actor;
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, FlagUse, Kind};
use oot_game::cutscene::{CS_STATE_IDLE, QUEST_MEDALLION_SHADOW, QUEST_MEDALLION_SPIRIT};
use oot_game::event_chk_inf;
use oot_game::item::ITEM_ARROW_LIGHT;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo, actor_draw_matrix};
use oot_game::save::EVENTCHKINF_CREATED_RAINBOW_BRIDGE;
use oot_game::scene_table::{gfx_tex_scroll, gfx_two_tex_scroll};

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, player_pos, set_bg_actor};

/// `ACTOR_BG_GJYO_BRIDGE` (`actor_table.h`: 0x0148).
pub const ACTOR_BG_GJYO_BRIDGE: i16 = 0x0148;
/// `OBJECT_GJYO_OBJECTS`.
pub const OBJECT: &str = "object_gjyo_objects";

/// `Bg_Gjyo_Bridge_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_BG_GJYO_BRIDGE, name: "Bg_Gjyo_Bridge", category: ACTORCAT_PROP, flags: 0, object: OBJECT, schema: &SCHEMA };

pub const UNUSED: Field = Field::whole("params", Kind::Unused, "read by nothing");

/// Bg_Gjyo_Bridge's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[FlagUse::new(event_chk_inf!(EVENTCHKINF_CREATED_RAINBOW_BRIDGE)).reads().sets().note("the bridge is there")],
    todo: false,
    objects: &[],
    texts: &[],
};

const BAKE: &str = "Bg_Gjyo_Bridge/bridge";
const SEG_SCROLL_1: u8 = 0x08;
const SEG_SCROLL_2: u8 = 0x09;

/// The draw's `Gfx_TexScroll(gameplayFrames & 127, gameplayFrames * -3 & 127, 32, 32)` and
/// `Gfx_TwoTexScroll(.., 0, -gameplayFrames & 127, 32, 32, 1, 0, gameplayFrames & 127, 32, 32)`.
fn scrolls(f: u32) -> [Vec<(u32, u32)>; 2] {
    [
        gfx_tex_scroll(f & 127, f.wrapping_mul(-3i32 as u32) & 127, 32, 32),
        gfx_two_tex_scroll(0, 0, f.wrapping_neg() & 127, 32, 32, 1, 0, f & 127, 32, 32),
    ]
}

pub fn bakes() -> Vec<MeshBake> {
    let [a, b] = scrolls(0);
    vec![MeshBake {
        name: BAKE.into(),
        object: OBJECT.into(),
        segments: vec![(SEG_SCROLL_1, BakeSegment::Dynamic(a)), (SEG_SCROLL_2, BakeSegment::Dynamic(b))],
        prelude: Vec::new(),
        body: BakeBody::DLists(vec![(OBJECT.into(), "gRainbowBridgeDL".into())]),
    }]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `func_808787A4`: nothing.
    There,
    TriggerCutscene,
    SpawnBridge,
}

pub struct BgGjyoBridge {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    /// `actor.draw != NULL`.
    pub drawn: bool,
}

impl BgGjyoBridge {
    /// `BgGjyoBridge_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        actor.culling_volume_scale = 800.0;
        actor.scale = Vec3::splat(0.1);
        let bg = set_bg_actor(play, &actor, OBJECT, "gRainbowBridgeCol", 0);
        let there = play.save.get_event_chk_inf(EVENTCHKINF_CREATED_RAINBOW_BRIDGE);
        if !there {
            play.col.dyna.set_collision_disabled(bg, true);
        }
        Box::new(BgGjyoBridge { actor, bg, action: if there { Action::There } else { Action::TriggerCutscene }, drawn: there })
    }

    /// `BgGjyoBridge_TriggerCutscene`.
    fn trigger_cutscene(&mut self, play: &mut PlayState) {
        let p = player_pos(play);
        if play.save.check_quest_item(QUEST_MEDALLION_SPIRIT)
            && play.save.check_quest_item(QUEST_MEDALLION_SHADOW)
            && play.save.inv_content(ITEM_ARROW_LIGHT) == ITEM_ARROW_LIGHT
            && p.x > -70.0
            && p.x < 300.0
            && p.y > 1340.0
            && p.z > 1340.0
            && p.z < 1662.0
            && !play.play_in_cs_mode()
        {
            play.cs_ctx.segment = play.cutscene_script("gRainbowBridgeCs");
            play.save.cutscene_trigger = 1;
            self.action = Action::SpawnBridge;
        }
    }

    /// `BgGjyoBridge_SpawnBridge`.
    fn spawn_bridge(&mut self, play: &mut PlayState) {
        if play.cs_ctx.state != CS_STATE_IDLE && play.cs_ctx.npc_actions[2].is_some_and(|c| c.action == 2) {
            self.drawn = true;
            play.col.dyna.set_collision_disabled(self.bg, false);
            play.save.set_event_chk_inf(EVENTCHKINF_CREATED_RAINBOW_BRIDGE);
        }
    }
}

impl ActorImpl for BgGjyoBridge {
    actor_base!();
    dyna_base!();

    /// `BgGjyoBridge_Update`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::There => {}
            Action::TriggerCutscene => self.trigger_cutscene(play),
            Action::SpawnBridge => self.spawn_bridge(play),
        }
    }

    fn has_draw(&self) -> bool {
        self.drawn
    }

    /// `BgGjyoBridge_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let [a, b] = scrolls(play.gameplay_frames);
        let mut sv = SegmentValues::default();
        sv.read(SEG_SCROLL_1, &a);
        sv.read(SEG_SCROLL_2, &b);
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: actor_draw_matrix(rs), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
}
