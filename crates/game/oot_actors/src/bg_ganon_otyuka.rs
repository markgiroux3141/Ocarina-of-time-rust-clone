//! `Bg_Ganon_Otyuka` (`ovl_Bg_Ganon_Otyuka/z_bg_ganon_otyuka.c`): the tiles of the floor Ganondorf is
//! fought on, 120 a side, which fall.
//!
//! - One falls when `Boss_Ganon` says so (`isFalling`: his pound's wave, his ball's burst, a bomb), or
//!   under the hammer within 70 of Link. As it starts (`WaitToFall`) it shows the sides of the tiles it
//!   leaves, and marks its own sides that have nothing by them (`unwalledSides`), where the light
//!   flashes up out of the gap. Twenty frames it sinks, slowly; then drops, turning towards where the
//!   floor's still up, to 750 under, and is gone: with dust and a quake if Link's down there too.
//! - The one of params 0x23, under the floor's middle, does nothing but draw them all, itself too; the
//!   others have no draw of their own.
//! - While one flashes, `Boss_Ganon` lights the room.
//!
//! **@bug (game)**: the draw looks for a `Boss_Ganon` of params 0 in a cutscene (`unk_198`) to draw
//! the tiles up to 2000 behind the camera, not 30; he's placed with params 0xFFFF, so it never finds
//! him, and tiles at the camera's back go missing at the picture's edge.
//!
//! The whole overlay is ported.
//!
//! Placed in Ganondorf's room (`ganon_boss`), 44 of params 0 and one of 0x23.
//!
//! **Params**: 0x23 the one that draws the floor; any other a tile. **Flags**: none.

use std::f32::consts::PI;

use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{approach_f, approach_zero_f};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_BOSS, ACTORCAT_PROP, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::audio::sfx::*;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::scene_table::gfx_two_tex_scroll;

use crate::bg_hidan::dyna_base;
use crate::bg_mori::{actor_base, player_pos, set_bg_actor};
use crate::boss_ganon::{ACTOR_BOSS_GANON, BossGanon, OBJECT};
use crate::boss_tw::binang_to_rad_alt;
use crate::boss_tw_draw::{Tint, cmd};

/// `ACTOR_BG_GANON_OTYUKA` (`actor_table.h`).
pub const ACTOR_BG_GANON_OTYUKA: i16 = 0x0106;
const OVERLAY: &str = "ovl_Bg_Ganon_Otyuka";

/// `Bg_Ganon_Otyuka_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_BG_GANON_OTYUKA,
    name: "Bg_Ganon_Otyuka",
    category: ACTORCAT_PROP,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: OBJECT,
    schema: &SCHEMA,
};

/// The one that draws them.
pub const PARAMS_DRAWS_ALL: i16 = 0x23;

/// `actor.params`.
pub const TYPE: Field = Field::whole("params", Kind::Named(&[(0, "a tile, drawn by the other kind"), (PARAMS_DRAWS_ALL as i32, "draws every tile; doesn't fall")]), "one of 0x23 is needed for any to show");

/// Bg_Ganon_Otyuka's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// `OTYUKA_SIDE_*`.
pub const OTYUKA_SIDE_EAST: u8 = 1 << 0;
pub const OTYUKA_SIDE_WEST: u8 = 1 << 1;
pub const OTYUKA_SIDE_SOUTH: u8 = 1 << 2;
pub const OTYUKA_SIDE_NORTH: u8 = 1 << 3;
pub const OTYUKA_SIDE_ALL: u8 = OTYUKA_SIDE_EAST | OTYUKA_SIDE_WEST | OTYUKA_SIDE_SOUTH | OTYUKA_SIDE_NORTH;

/// `FlashState`.
pub const FLASH_NONE: u8 = 0;
pub const FLASH_GROW: u8 = 1;
pub const FLASH_SHRINK: u8 = 2;

/// `sSides`, `D_80876A68` (the next tile's place), `sSideCenters`, `sSideAngles`.
const SIDES: [u8; 4] = [OTYUKA_SIDE_EAST, OTYUKA_SIDE_WEST, OTYUKA_SIDE_SOUTH, OTYUKA_SIDE_NORTH];
const NEXT: [Vec3; 4] = [Vec3::new(120.0, 0.0, 0.0), Vec3::new(-120.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 120.0), Vec3::new(0.0, 0.0, -120.0)];
const SIDE_CENTERS: [Vec3; 4] = [Vec3::new(60.0, 0.0, 0.0), Vec3::new(-60.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 60.0), Vec3::new(0.0, 0.0, -60.0)];
const SIDE_ANGLES: [f32; 4] = [PI / 2.0, -PI / 2.0, 0.0, PI];

/// `sDustPrimColor`, `sDustEnvColor`.
const DUST_PRIM: [u8; 4] = [60, 60, 0, 0];
const DUST_ENV: [u8; 4] = [50, 20, 0, 0];

const BAKE_TOP: &str = "Bg_Ganon_Otyuka/top";
const BAKE_BOTTOM: &str = "Bg_Ganon_Otyuka/bottom";
const BAKE_SIDE: &str = "Bg_Ganon_Otyuka/side";
const BAKE_FLASH: &str = "Bg_Ganon_Otyuka/flash";
const SEG_PRIM: u8 = 0x0E;
const SEG_ENV: u8 = 0x0F;

/// `sPlatformMaterialDL` with each of the tile's faces, and the flash.
pub fn bakes() -> Vec<MeshBake> {
    let bake = |name: &str, segments: Vec<(u8, BakeSegment)>, prelude: Vec<u8>, dls: &[&str]| MeshBake {
        name: name.into(),
        object: OBJECT.into(),
        segments,
        prelude,
        body: BakeBody::DLists(dls.iter().map(|s| (OVERLAY.to_string(), s.to_string())).collect()),
    };
    let color = |op: u32| BakeSegment::Dynamic(vec![(op << 24, 0xFFFF_FFFF), (0xDF00_0000, 0)]);
    let scroll = BakeSegment::Dynamic(gfx_two_tex_scroll(0, 0, 0, 32, 64, 1, 0, 0, 32, 64));
    vec![
        bake(BAKE_TOP, vec![], vec![], &["sPlatformMaterialDL", "sPlatformTopDL"]),
        bake(BAKE_BOTTOM, vec![], vec![], &["sPlatformMaterialDL", "sPlatformBottomDL"]),
        bake(BAKE_SIDE, vec![], vec![], &["sPlatformMaterialDL", "sPlatformSideDL"]),
        bake(BAKE_FLASH, vec![(SEG_PRIM, color(0xFA)), (SEG_ENV, color(0xFB)), (8, scroll)], vec![SEG_PRIM, SEG_ENV], &["sFlashDL"]),
    ]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    WaitToFall,
    Fall,
    DoNothing,
}

/// A tile as the one that draws them all finds it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tile {
    pos: Vec3,
    rot: [i16; 2],
    falling: bool,
    /// The camera's over it: the top's the first face drawn.
    under_eye: bool,
    visible_sides: u8,
    /// The sides the light flashes up on, 0 when it's out.
    flash_sides: u8,
    flash_timer: u8,
    flash_y_scale: f32,
    flash_prim: Vec3,
    flash_env: Vec3,
    /// Before the camera, for the tile and for its flash.
    drawn: bool,
}

/// `BgGanonOtyuka`.
pub struct BgGanonOtyuka {
    /// `dyna.actor`, `dyna.bgId`.
    pub actor: Actor,
    pub bg: u16,
    pub action: Action,
    pub drop_timer: i16,
    pub is_falling: bool,
    pub unwalled_sides: u8,
    pub visible_sides: u8,
    pub flash_timer: u8,
    pub flash_state: u8,
    pub flash_y_scale: f32,
    /// `flashPrimColorR`, `G`, `B`, `flashEnvColorR`, `G`, `B`.
    pub flash_prim: Vec3,
    pub flash_env: Vec3,
    /// What it draws, the one of 0x23.
    tiles: Vec<Tile>,
}

/// Every tile, in the props' order.
fn tiles(play: &PlayState) -> Vec<oot_game::actor_ctx::ActorHandle> {
    play.actors.category(ACTORCAT_PROP).iter().copied().filter(|&h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BG_GANON_OTYUKA)).collect()
}

impl BgGanonOtyuka {
    /// `BgGanonOtyuka_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::ONE;
        let bg = set_bg_actor(play, &actor, OVERLAY, "sCol", 0);
        let action = if TYPE.get(actor.params) != PARAMS_DRAWS_ALL { Action::WaitToFall } else { Action::DoNothing };
        Box::new(BgGanonOtyuka {
            actor,
            bg,
            action,
            drop_timer: 0,
            is_falling: false,
            unwalled_sides: 0,
            visible_sides: 0,
            flash_timer: 0,
            flash_state: FLASH_NONE,
            flash_y_scale: 0.0,
            flash_prim: Vec3::ZERO,
            flash_env: Vec3::ZERO,
            tiles: Vec::new(),
        })
    }

    /// `BgGanonOtyuka_WaitToFall`.
    fn wait_to_fall(&mut self, play: &mut PlayState) {
        if !self.is_falling && !(play.actors.unk_02 != 0 && self.actor.xyz_dist_to_player_sq < 70.0 * 70.0) {
            return;
        }
        let pos = self.actor.world_pos;
        // (This one's out of the list while it updates.)
        let others = tiles(play);
        for (side, next) in SIDES.into_iter().zip(NEXT) {
            for &h in &others {
                let Some(p) = play.actors.downcast_mut::<BgGanonOtyuka>(h) else { continue };
                let d = (p.actor.world_pos - pos + next).abs();
                if d.x < 10.0 && d.y < 10.0 && d.z < 10.0 {
                    p.visible_sides |= side;
                    break;
                }
            }
        }
        for (side, next) in SIDES.into_iter().zip(NEXT) {
            if play.col.sph_vs_first_poly(pos + next, 50.0) {
                self.unwalled_sides |= side;
            }
        }
        self.action = Action::Fall;
        self.is_falling = true;
        self.drop_timer = 20;
        self.flash_state = FLASH_GROW;
        self.flash_timer = 0;
        self.flash_prim = Vec3::splat(255.0);
        self.flash_env = Vec3::new(255.0, 255.0, 0.0);
    }

    /// `BgGanonOtyuka_Fall`.
    fn fall(&mut self, play: &mut PlayState) {
        if self.flash_state == FLASH_GROW {
            approach_f(&mut self.flash_prim.z, 170.0, 1.0, 8.5);
            approach_f(&mut self.flash_env.x, 120.0, 1.0, 13.5);
            approach_f(&mut self.flash_y_scale, 2.5, 1.0, 0.25);
            if self.flash_y_scale == 2.5 {
                self.flash_state = FLASH_SHRINK;
            }
        } else if self.flash_state == FLASH_SHRINK {
            approach_f(&mut self.flash_prim.y, 0.0, 1.0, 25.5);
            approach_f(&mut self.flash_env.x, 0.0, 1.0, 12.0);
            approach_f(&mut self.flash_env.y, 0.0, 1.0, 25.5);
            approach_zero_f(&mut self.flash_y_scale, 1.0, 0.25);
            if self.flash_y_scale == 0.0 {
                self.flash_state = FLASH_NONE;
            }
        }
        let a = &mut self.actor;
        if self.drop_timer != 0 {
            let id = if self.drop_timer == 1 { NA_SE_EV_STONEDOOR_STOP } else { NA_SE_EV_BLOCKSINK - SFX_FLAG };
            audio_play_actor_sfx2(play, id);
            approach_f(&mut a.world_pos.y, -1000.0, 1.0, a.speed_xz);
            approach_f(&mut a.speed_xz, 100.0, 1.0, 0.1);
            return;
        }
        self.flash_y_scale = 0.0;
        approach_f(&mut a.world_pos.y, -1000.0, 1.0, a.speed_xz);
        approach_f(&mut a.speed_xz, 100.0, 1.0, 2.0);
        let turn = (a.speed_xz * 30.0) as i32 as i16;
        if self.unwalled_sides & OTYUKA_SIDE_EAST == 0 {
            a.shape_rot.z = a.shape_rot.z.wrapping_sub(turn);
        }
        if self.unwalled_sides & OTYUKA_SIDE_WEST == 0 {
            a.shape_rot.z = a.shape_rot.z.wrapping_add(turn);
        }
        if self.unwalled_sides & OTYUKA_SIDE_SOUTH == 0 {
            a.shape_rot.x = a.shape_rot.x.wrapping_add(turn);
        }
        if self.unwalled_sides & OTYUKA_SIDE_NORTH == 0 {
            a.shape_rot.x = a.shape_rot.x.wrapping_sub(turn);
        }
        if a.world_pos.y < -750.0 {
            if player_pos(play).y < -400.0 {
                self.break_up(play);
            }
            self.actor.kill();
        }
    }

    /// The dust, the quake and the crash as it lands by Link.
    fn break_up(&mut self, play: &mut PlayState) {
        let at = self.actor.world_pos;
        for _ in 0..30 {
            let x = play.rand.centered_float(150.0) + at.x;
            let y = play.rand.zero_float(60.0) + -750.0;
            let pos = Vec3::new(x, y, play.rand.centered_float(150.0) + at.z);
            let scale = play.rand.zero_float(100.0) as i16 + 250;
            let life = play.rand.zero_float(5.0) as i16 + 15;
            play.with_ss(|s| s.func_8002836c(pos, Vec3::ZERO, Vec3::new(0.0, 0.1, 0.0), DUST_PRIM, DUST_ENV, scale, 5, life));
        }
        play.actor_request_quake(10, 15);
        play.sfx_source_play_sfx_at_fixed_world_pos(at, 40, NA_SE_EV_BOX_BREAK);
    }

    /// This tile, for the draw: `behind` how far behind the camera it's still drawn.
    fn tile(&self, eye: Vec3, behind: f32) -> Tile {
        let z = self.actor.projected_pos.z;
        Tile {
            pos: self.actor.world_pos,
            rot: [self.actor.shape_rot.x, self.actor.shape_rot.z],
            falling: self.is_falling,
            under_eye: eye.y > self.actor.world_pos.y,
            visible_sides: self.visible_sides,
            flash_sides: if z > -30.0 && self.flash_state != FLASH_NONE { self.unwalled_sides } else { 0 },
            flash_timer: self.flash_timer,
            flash_y_scale: self.flash_y_scale,
            flash_prim: self.flash_prim,
            flash_env: self.flash_env,
            drawn: z > behind,
        }
    }
}

/// A tile's `values` in the render state, and the bits of its `switches`.
const TILE_LEN: usize = 10;
const FALLING: u32 = 1 << 8;
const UNDER_EYE: u32 = 1 << 9;
const DRAWN: u32 = 1 << 10;

impl ActorImpl for BgGanonOtyuka {
    actor_base!();
    dyna_base!();

    /// `BgGanonOtyuka_Update`; `BgGanonOtyuka_DoNothing`.
    fn update(&mut self, play: &mut PlayState) {
        match self.action {
            Action::WaitToFall => self.wait_to_fall(play),
            Action::Fall => self.fall(play),
            Action::DoNothing => return,
        }
        self.flash_timer = self.flash_timer.wrapping_add(1);
        if self.drop_timer != 0 {
            self.drop_timer -= 1;
        }
    }

    fn has_draw(&self) -> bool {
        TYPE.get(self.actor.params) == PARAMS_DRAWS_ALL
    }

    /// What `BgGanonOtyuka_Draw` reads: every tile.
    fn draw_update(&mut self, play: &mut PlayState) {
        if !self.has_draw() {
            return;
        }
        // @bug (game): the placed one's params are 0xFFFF. schema: another actor's params.
        let dorf = play.actors.category(ACTORCAT_BOSS).iter().filter(|&&h| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_BOSS_GANON && a.params == 0)).find_map(|&h| play.actors.downcast::<BossGanon>(h));
        let behind = if dorf.is_some_and(|d| d.unk_198 != 0) { -2000.0 } else { -30.0 };
        let eye = play.game_camera.eye;
        let mut all = vec![self.tile(eye, behind)];
        all.extend(tiles(play).into_iter().filter_map(|h| play.actors.downcast::<BgGanonOtyuka>(h)).map(|p| p.tile(eye, behind)));
        self.tiles = all;
    }

    fn render_state(&self) -> RenderState {
        let mut r = RenderState::of(&self.actor);
        for t in &self.tiles {
            r.values.extend(t.pos.to_array());
            r.values.push(t.flash_y_scale);
            r.values.extend(t.flash_prim.to_array());
            r.values.extend(t.flash_env.to_array());
            r.angles.extend(t.rot);
            let bits = [(t.falling, FALLING), (t.under_eye, UNDER_EYE), (t.drawn, DRAWN)].iter().filter(|b| b.0).map(|b| b.1).sum::<u32>();
            r.switches.push(bits | t.visible_sides as u32 | (t.flash_sides as u32) << 4 | (t.flash_timer as u32) << 16);
        }
        r
    }

    /// `BgGanonOtyuka_Draw`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        for ((v, rot), &sw) in rs.values.chunks_exact(TILE_LEN).zip(rs.angles.chunks_exact(2)).zip(&rs.switches) {
            let pos = Vec3::new(v[0], v[1], v[2]);
            let side = |i: usize| Mat4::from_translation(SIDE_CENTERS[i]) * Mat4::from_rotation_y(SIDE_ANGLES[i]);
            if sw & DRAWN != 0 {
                let mut push = |bake: &str, m: Mat4| out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(bake)), m));
                let mut m = Mat4::from_translation(pos);
                let (near, far) = if sw & UNDER_EYE != 0 { (BAKE_TOP, BAKE_BOTTOM) } else { (BAKE_BOTTOM, BAKE_TOP) };
                if sw & FALLING != 0 {
                    m *= Mat4::from_rotation_x(binang_to_rad_alt(rot[0])) * Mat4::from_rotation_z(binang_to_rad_alt(rot[1]));
                }
                push(near, m);
                if sw & FALLING != 0 {
                    push(far, m);
                }
                for i in (0..4).filter(|&i| sw & SIDES[i] as u32 != 0) {
                    push(BAKE_SIDE, m * side(i));
                }
            }
            let timer = (sw >> 16) & 0xFF;
            for i in (0..4).filter(|&i| (sw >> 4) & SIDES[i] as u32 != 0) {
                let c = |i: usize| v[i] as i32 as u8;
                let tint = Tint { prim: [c(4), c(5), c(6), 0], env: Some([c(7), c(8), c(9), 128]) };
                let m = Mat4::from_translation(pos.with_y(0.0)) * side(i) * Mat4::from_scale(Vec3::new(0.3, v[3] * 0.3, 0.3));
                out.xlu.push(cmd(BAKE_FLASH, m, tint, &[(8, gfx_two_tex_scroll(0, timer * 4, 0, 32, 64, 1, timer * 4, 0, 32, 64))]));
            }
        }
    }
}
