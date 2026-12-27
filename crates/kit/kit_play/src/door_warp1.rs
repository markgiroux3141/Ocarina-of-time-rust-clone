//! `Door_Warp1` (`ovl_Door_Warp1/z_door_warp1.c`): the blue warp a boss leaves, as Queen Gohma's
//! (`WARP_DUNGEON_CHILD`), which a project can also put anywhere by itself.
//!
//! It grows in (`DoorWarp1_WarpAppear`: the light rays and the ring to their size,
//! `NA_SE_EV_WARP_HOLE`), then waits (`DoorWarp1_ChildWarpIdle`) until Link stands in it (within 60
//! across and 20 up or down): `NA_SE_EV_LINK_WARP`, one-point 9703 (the camera round him), Link
//! walking to its centre (`PLAYER_CSACTION_10`); then (`DoorWarp1_ChildWarpOut`) he floats up (his
//! gravity 0.1 from 100 frames on), the rays fade and close in on him with its two lights, and 100
//! frames on he's away: the slow white fade, white in.
//!
//! In the original the scene it's in says where it leads and what Link has by it, the first time
//! with a cutscene; here the project does (`leads_to`, `gives`). He comes down where he arrives as
//! he does out there (`Facts::by_blue_warp`).
//!
//! Its draw (`DoorWarp1_DrawWarp`) is `gWarpPortalDL` twice, a ring of 13 vertices at the warp
//! (segment 0x0A's matrix) joined to one raised and widened (segment 9's): the warp, then the
//! light rays; the textures scrolling (`Gfx_TwoTexScroll`). The matrices are the draw's bones, its
//! colours dynamic.

use std::sync::Arc;

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{smooth_step_to_f, step_to_f};
use glam::{Mat4, Vec3};
use kit_project::{Kind, Prefab, Setting};
use kit_world::actor::*;
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorHandle, ActorImpl, audio_play_actor_sfx2};
use kit_world::audio::sfx::*;
use kit_world::camera::CAM_ID_MAIN;
use kit_world::item::*;
use kit_world::lights::{LightInfo, LightNode};
use kit_world::pack::keys;
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::sys_matrix::MtxF;
use kit_world::things::{Thing, ThingKind};

use crate::helpers::ACTOR_DOOR_WARP1;

/// `ITEM_GORON_RUBY` (`item.h`).
const ITEM_GORON_RUBY: u8 = 0x6D;
/// What it can give, by name, with its `ITEM_*`.
const GIFTS: [(&str, u8); 9] = [
    ("kokiris_emerald", ITEM_KOKIRI_EMERALD),
    ("gorons_ruby", ITEM_GORON_RUBY),
    ("zoras_sapphire", ITEM_ZORA_SAPPHIRE),
    ("forest_medallion", ITEM_MEDALLION_FOREST),
    ("fire_medallion", ITEM_MEDALLION_FIRE),
    ("water_medallion", ITEM_MEDALLION_WATER),
    ("spirit_medallion", ITEM_MEDALLION_SPIRIT),
    ("shadow_medallion", ITEM_MEDALLION_SHADOW),
    ("light_medallion", ITEM_MEDALLION_LIGHT),
];
pub const GIVES: Setting = Setting::new(
    "gives",
    Kind::Choice(&["nothing", GIFTS[0].0, GIFTS[1].0, GIFTS[2].0, GIFTS[3].0, GIFTS[4].0, GIFTS[5].0, GIFTS[6].0, GIFTS[7].0, GIFTS[8].0]),
    "what Link has by it: a spiritual stone or a medallion",
);
/// Where it leads, as its own setting or its boss's.
pub const LEADS_TO: &str = "leads_to";

pub static KINDS: [ThingKind; 1] = [ThingKind {
    prefab: Prefab {
        name: "exits/blue_warp",
        about: "the blue light a beaten boss leaves: Link steps into it, floats up, and comes down in another place. A boss leaves one of its own: this is one for anywhere else, \"when\" something has happened",
        settings: &[Setting::new(LEADS_TO, Kind::Way, "where it takes him: a place, or place.spawn").needed(), GIVES],
        facts: &[],
        acts: &[],
    },
    id: ACTOR_DOOR_WARP1,
    category: ACTORCAT_ITEMACTION,
    flags: 0,
    object: "object_warp1",
    needs: &[],
    look: 0,
    init: DoorWarp1::init,
}];

/// `PLAYER_CSACTION_10` (`player.h`): walking to the warp's centre (`unk_450`).
const PLAYER_CSACTION_10: u8 = 10;
/// `sWarpTimerTarget`: how many updates after he's stepped in he's away.
const WARP_TIMER_TARGET: u16 = 100;

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WarpAppear,
    ChildWarpIdle,
    ChildWarpOut,
}

pub struct DoorWarp1 {
    pub actor: Actor,
    thing: Arc<Thing>,
    pub action: Action,
    pub warp_timer: u16,
    pub unk_194: f32,
    pub unk_198: f32,
    pub unk_19c: f32,
    pub light_ray_alpha: f32,
    pub warp_alpha: f32,
    pub scale: i16,
    pub unk_1ae: i16,
    pub unk_1b0: i16,
    pub unk_1b2: i16,
    pub upper_light: Option<LightNode>,
    pub lower_light: Option<LightNode>,
    /// Link is on his way.
    pub gone: bool,
}

impl DoorWarp1 {
    /// `DoorWarp1_Init`, `DoorWarp1_SetupWarp`.
    pub fn init(mut actor: Actor, play: &mut PlayState, thing: Arc<Thing>) -> Box<dyn ActorImpl> {
        // sInitChain: scale 1 (then the update's Actor_SetScale); cullingVolumeDistance 4000,
        // cullingVolumeScale 800, cullingVolumeDownward 4000.
        actor.scale = Vec3::ONE;
        actor.culling_volume_distance = 4000.0;
        actor.culling_volume_scale = 800.0;
        actor.culling_volume_downward = 4000.0;
        actor.shape_init(0.0, kit_world::shadow::ShadowDraw::None, 0.0);
        actor.shape_y_offset = 1.0;
        let p = actor.world_pos;
        let info = LightInfo::point_no_glow(p.x as i16, p.y as i16, p.z as i16, [200, 255, 255], 255);
        let upper_light = play.light_ctx.insert_light(info);
        let lower_light = play.light_ctx.insert_light(info);
        Box::new(DoorWarp1 {
            actor,
            thing,
            action: Action::WarpAppear,
            warp_timer: 0,
            unk_194: 0.3,
            unk_198: 0.3,
            unk_19c: 0.0,
            light_ray_alpha: 0.0,
            warp_alpha: 0.0,
            scale: 0,
            unk_1ae: -140,
            unk_1b0: -80,
            unk_1b2: 0,
            upper_light,
            lower_light,
            gone: false,
        })
    }

    /// `DoorWarp1_WarpAppear`: `NA_SE_EV_WARP_HOLE`, the rays and the warp to 255; the ring grows
    /// (2 a frame to 100), the rays' widths (4 a frame to 120 and 230); then idle.
    fn warp_appear(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
        smooth_step_to_f(&mut self.light_ray_alpha, 255.0, 0.4, 10.0, 0.01);
        smooth_step_to_f(&mut self.warp_alpha, 255.0, 0.4, 10.0, 0.01);
        if self.scale < 100 {
            self.scale += 2;
        }
        if self.unk_1ae < 120 {
            self.unk_1ae += 4;
        }
        if self.unk_1b0 < 230 {
            self.unk_1b0 += 4;
        } else {
            self.action = Action::ChildWarpIdle;
        }
    }

    /// `DoorWarp1_PlayerInRange`: Link within 60 across, and within 20 up or down.
    fn player_in_range(&self, play: &PlayState) -> bool {
        let Some(py) = play.player.and_then(|h| play.actors.actor(h)).map(|p| p.world_pos.y) else { return false };
        self.actor.xz_dist_to_player.abs() < 60.0 && (py - 20.0) < self.actor.world_pos.y && self.actor.world_pos.y < (py + 20.0)
    }

    /// `DoorWarp1_ChildWarpIdle`: Link in it: `NA_SE_EV_LINK_WARP`, one-point 9703 for 999 frames,
    /// his walk to its centre (`PLAYER_CSACTION_10`, `unk_450`).
    fn child_warp_idle(&mut self, play: &mut PlayState) {
        audio_play_actor_sfx2(play, NA_SE_EV_WARP_HOLE - SFX_FLAG);
        if self.thing.way(LEADS_TO).is_some() && self.player_in_range(play) {
            let Some(ph) = play.player else { return };
            // SFX_PLAY_AT_POS(&player->actor.projectedPos, NA_SE_EV_LINK_WARP).
            play.audio.play_sfx_at_pos(SfxPos::Actor(ph), NA_SE_EV_LINK_WARP);
            let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
            play.onepoint_cutscene_init(9703, 999, me, CAM_ID_MAIN);
            let cur = play.cur_actor;
            play.player_set_cs_action_with_halted_actors(cur, PLAYER_CSACTION_10);
            let pos = self.actor.world_pos;
            if let Some(p) = play.actors.downcast_mut::<crate::player::Player>(ph) {
                p.unk_450.x = pos.x;
                p.unk_450.z = pos.z;
            }
            self.unk_1b2 = 1;
            self.action = Action::ChildWarpOut;
        }
    }

    /// `DoorWarp1_ChildWarpOut`: Link floating up (his gravity 0.1 while he rises slower than 10,
    /// from frame 101); the rays fading; past `sWarpTimerTarget` the way out, the slow white fade,
    /// white in; the warp's widths and its two lights round him, its offset down to 0.
    fn child_warp_out(&mut self, play: &mut PlayState) {
        let Some(ph) = play.player else { return };
        if self.unk_1b2 >= 101 {
            if let Some(p) = play.actors.actor_mut(ph) {
                p.gravity = if p.velocity.y < 10.0 { 0.1 } else { 0.0 };
            }
        } else {
            self.unk_1b2 += 1;
        }
        smooth_step_to_f(&mut self.light_ray_alpha, 0.0, 0.2, 6.0, 0.01);
        self.warp_timer = self.warp_timer.wrapping_add(1);
        if self.warp_timer > WARP_TIMER_TARGET && !self.gone {
            self.gone = true;
            self.leave(play);
        }
        step_to_f(&mut self.unk_194, 2.0, 0.01);
        step_to_f(&mut self.unk_198, 10.0, 0.02);
        self.lights_round_player(play, ph);
        smooth_step_to_f(&mut self.actor.shape_y_offset, 0.0, 0.5, 2.0, 0.1);
    }

    fn leave(&self, play: &mut PlayState) {
        let Some(way) = self.thing.way(LEADS_TO) else { return };
        if let Some(&(_, item)) = self.thing.settings.choice(GIVES.name).checked_sub(1).and_then(|i| GIFTS.get(i)) {
            item_give(&mut play.save, Some(&mut play.audio), item);
        }
        play.facts.by_blue_warp = true;
        play.transition.next_entrance_index = way;
        play.transition.trigger = kit_world::transition::TRANS_TRIGGER_START;
        play.transition.ty = kit_world::transition::TRANS_TYPE_FADE_WHITE_SLOW;
        play.save.next_transition_type = kit_world::transition::TRANS_TYPE_FADE_WHITE;
    }

    /// The warp out's two lights round Link: `Lights_PointNoGlowSetInfo` at
    /// `(s16)player->actor.world.pos +/- 10`, (235, 255, 255), radius 255.
    fn lights_round_player(&self, play: &mut PlayState, ph: ActorHandle) {
        let pp = play.actors.actor(ph).map(|p| p.world_pos).unwrap_or_default();
        // (s16)player->actor.world.pos.x + 10.0f, as the light's s16 coordinates.
        let at = |v: f32, d: f32| ((v as i16) as f32 + d) as i16;
        play.light_ctx.set_info(self.upper_light, LightInfo::point_no_glow(at(pp.x, 10.0), at(pp.y, 10.0), at(pp.z, 10.0), [235, 255, 255], 255));
        play.light_ctx.set_info(self.lower_light, LightInfo::point_no_glow(at(pp.x, -10.0), at(pp.y, -10.0), at(pp.z, -10.0), [235, 255, 255], 255));
    }
}

/// The segments of its bake: the two matrices, the scroll and the colours.
const SEG_SCROLL: u8 = 0x08;
const SEG_COLOR: u8 = 0x0B;
const BAKE_PORTAL: &str = "Door_Warp1/portal";

/// `Gfx_TwoTexScroll(G_TX_RENDERTILE, x, y, 0x100, 0x100, 1, x, y, 0x100, 0x100)`: both tiles
/// scrolled alike.
fn portal_scroll(x: u32, y: i32) -> Vec<(u32, u32)> {
    kit_world::scene_table::gfx_two_tex_scroll(0, x, y as u32, 0x100, 0x100, 1, x, y as u32, 0x100, 0x100)
}

impl ActorImpl for DoorWarp1 {
    fn name(&self) -> &'static str {
        self.thing.kind.prefab.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }

    /// `DoorWarp1_Update`: its action, then its scale (`scale / 100`).
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WarpAppear => self.warp_appear(play),
            Action::ChildWarpIdle => self.child_warp_idle(play),
            Action::ChildWarpOut => self.child_warp_out(play),
        }
        self.actor.scale = Vec3::splat(self.scale as f32 / 100.0);
    }

    /// `DoorWarp1_Destroy`: its lights out, the room's light adjustments back to 0.
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.upper_light.take());
        play.light_ctx.remove_light(self.lower_light.take());
        for i in 0..3 {
            play.env_ctx.adj_ambient_color[i] = 0;
            play.env_ctx.adj_fog_color[i] = 0;
            play.env_ctx.adj_light1_color[i] = 0;
        }
    }

    /// The draw's change to the warp (`DoorWarp1_DrawWarp`): `unk_19C` turned by
    /// `(s16)(temp_f0 × 15)`, once per game frame.
    fn draw_update(&mut self, _play: &mut PlayState) {
        if !self.actor.killed {
            let temp_f0 = 1.0 - (2.0 - self.unk_194) / 1.7;
            self.unk_19c += (temp_f0 * 15.0) as i16 as f32;
        }
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        r.values = vec![self.unk_194, self.unk_198, self.unk_19c, self.light_ray_alpha, self.warp_alpha];
        r.switches = vec![self.unk_1ae as u16 as u32, self.unk_1b0 as u16 as u32];
        r
    }

    /// `DoorWarp1_DrawWarp`: the warp's ring raised by `unk_194 × 230` and widened by `unk_1AE`,
    /// then, with rays, the rays' raised by `unk_198 × 60` and widened by `unk_1B0`; both from the
    /// warp 1 above its position, their textures scrolling by `play->state.frames` (twice as fast
    /// for the rays) and `unk_19C`, prim and env colours by `temp_f0`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (&[unk_1ae, unk_1b0], &[unk_194, unk_198, unk_19c, ray_alpha, warp_alpha]) = (rs.switches.as_slice(), rs.values.as_slice()) else { return };
        let (unk_1ae, unk_1b0) = (unk_1ae as u16 as i16, unk_1b0 as u16 as i16);
        let sp_ec = play.state_frames.wrapping_mul(10);
        let sp_e8 = if unk_194 >= 1.0 { 0.0 } else { 1.0 - unk_194 };
        let sp_e4 = if unk_198 >= 1.0 { 0.0 } else { 1.0 - unk_198 };
        let temp_f0 = 1.0 - (2.0 - unk_194) / 1.7;
        // Matrix_Translate(world.x, world.y + 1, world.z, MTXMODE_NEW): segment 0x0A.
        let p = rs.pos;
        let base = MtxF::set_translate(p.x, p.y + 1.0, p.z);
        let draw_ring = |out: &mut DrawOut, raise: f32, width: i16, widen: f32, scroll_y: i32, scroll_x: u32, alpha: f32| {
            let mut m = base;
            m.translate(0.0, raise, 0.0);
            let xz = (width as f32 * widen) / 100.0 + 1.0;
            m.scale(xz, 1.0, xz);
            let mut sv = SegmentValues::default();
            sv.read(SEG_SCROLL, &portal_scroll(scroll_x, scroll_y));
            sv.prim[SEG_COLOR as usize] = Some([(255.0 * temp_f0) as u8, 255, 255, alpha as u8]);
            sv.env[SEG_COLOR as usize] = Some([0, (255.0 * temp_f0) as u8, 255, 255]);
            out.xlu.push(DrawCmd {
                mesh: MeshKey::named(keys::bake(BAKE_PORTAL)),
                transform: Mat4::IDENTITY,
                bones: vec![base.to_mat4(), m.to_mat4()],
                params: DrawParams { segments: Some(sv), ..Default::default() },
            });
        };
        // The warp: -((s16)(unk_19C + unk_19C) & 511).
        let y1 = -(((unk_19c + unk_19c) as i32 as i16 as i32) & 511);
        draw_ring(out, unk_194 * 230.0, unk_1ae, sp_e8, y1, sp_ec & 0xFF, warp_alpha);
        if ray_alpha > 0.0 {
            let y2 = -((unk_19c as i32 as i16 as i32) & 511);
            draw_ring(out, unk_198 * 60.0, unk_1b0, sp_e4, y2, sp_ec.wrapping_mul(2) & 0xFF, ray_alpha);
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
