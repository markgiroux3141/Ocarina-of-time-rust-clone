//! Farore's Wind's warp point (`z_actor.c`): the ball of light where the spell was cast,
//! `func_8002FA60` (`Actor_InitContext`), `Actor_DrawFaroresWindPointer` (the end of
//! `Actor_DrawAll`) and `func_80030488` (`Actor_CleanupContext`).
//!
//! - **The state** is `gSaveContext.respawn[RESPAWN_MODE_TOP]`, its `data` a timer: 0 no point; 1
//!   to 40 growing (the cast sets 1, the ball stays 60 frames more over Link); then, `D_8015BC18`
//!   from 1 to 0, the ball flies in an arc to where Link came into the scene
//!   (`respawn[RESPAWN_MODE_DOWN]`), leaving sparkles, and settles there at 40; over 40 (Link
//!   warped back to it, or the ball let go) it flies to the camera, fading, and is gone. A
//!   negative one (the point let go, `Player_Action_8085063C`) shrinks from -40 to 0.
//! - **The save** has it too (`info.fw`, which the cast fills): a scene's init reads the point from
//!   there, settled.
//! - It lights its surroundings (a point light without a glow, radius 500), drawn or not: `@bug
//!   (game)`, "the light for Farore's Wind will draw in every scene at the same position that it was
//!   originally set".
//! - `@bug (game)`: the ball only shows in the scene entered by the very entrance it was saved with.
//!
//! The C's update is in the draw, once a frame: [`PlayState::actor_draw_farores_wind_pointer`] runs
//! at that point of the game frame and keeps the two flashes' draws for `PlayState::draw`.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};

use crate::lights::{LightInfo, LightNode};
use crate::pack::{BakeBody, BakeSegment, MeshBake, keys};
use crate::play::PlayState;
use crate::save::{RESPAWN_MODE_DOWN, RESPAWN_MODE_TOP};

/// `PLAYER_PARAMS(PLAYER_START_MODE_FARORES_WIND, PLAYER_START_BG_CAM_DEFAULT)`.
pub const FARORES_WIND_PLAYER_PARAMS: i16 = 0x6FF;

/// `gEffFlash1DL` after `Gfx_SetupDL(SETUPDL_25)`, its colours dynamic.
pub const BAKE: &str = "Farores_Wind/flash";
const SEG_COLOR: u8 = 0x0A;

/// The bake.
pub fn bakes() -> Vec<MeshBake> {
    vec![MeshBake {
        name: BAKE.into(),
        object: "gameplay_keep".into(),
        // gDPSetPrimColor(128, 128, 255, 255, 200, alpha), gDPSetEnvColor(100, 200, 0, 255).
        segments: vec![(SEG_COLOR, BakeSegment::Dynamic(vec![(0xFA00_8080, 0xFFFF_C8FF), (0xFB00_0000, 0x64C8_00FF), (0xDF00_0000, 0)]))],
        prelude: vec![SEG_COLOR],
        body: BakeBody::DLists(vec![("gameplay_keep".into(), "gEffFlash1DL".into())]),
    }]
}

/// `z_actor.c`'s "Local data used for Farore's Wind light", and the frame's draws.
#[derive(Debug, Clone, Default)]
pub struct FaroresWindPointer {
    /// `D_8015BC10` (its `LightInfo` `D_8015BC00`).
    pub light_node: Option<LightNode>,
    /// `D_8015BC14`: how long the ball stays over Link once grown.
    pub wait: i32,
    /// `D_8015BC18`: how far it has still to fly (1 to 0).
    pub remaining: f32,
    /// This frame's draws, over the actors'.
    pub draws: Vec<DrawCmd>,
}

impl PlayState {
    /// `func_8002FA60`: the save's point, settled (`data` 40), or none; its light.
    pub fn farores_wind_init(&mut self) {
        let fw = self.save.fw;
        let r = &mut self.save.respawn[RESPAWN_MODE_TOP];
        if fw.set != 0 {
            r.data = 0x28;
            r.pos = Vec3::new(fw.pos[0] as f32, fw.pos[1] as f32, fw.pos[2] as f32);
            r.yaw = fw.yaw as i16;
            r.player_params = fw.player_params as i16;
            r.entrance_index = fw.entrance_index as u16;
            r.room_index = fw.room_index as u8;
            r.temp_swch_flags = fw.temp_swch_flags as u32;
            r.temp_collect_flags = fw.temp_collect_flags as u32;
        } else {
            r.data = 0;
            r.pos = Vec3::ZERO;
        }
        let p = r.pos;
        let info = LightInfo::point_no_glow(p.x as i32 as i16, (p.y + 80.0) as i32 as i16, p.z as i32 as i16, [0xFF, 0xFF, 0xFF], -1);
        let light_node = self.light_ctx.insert_light(info);
        self.farores_wind = FaroresWindPointer { light_node, ..Default::default() };
    }

    /// `func_80030488`.
    pub fn farores_wind_destroy(&mut self) {
        self.light_ctx.remove_light(self.farores_wind.light_node.take());
    }

    /// `Actor_DrawFaroresWindPointer`.
    pub fn actor_draw_farores_wind_pointer(&mut self) {
        self.farores_wind.draws.clear();
        let mut params = self.save.respawn[RESPAWN_MODE_TOP].data as i32;
        if params == 0 {
            return;
        }
        let mut y_offset: f32 = if self.save.adult { 80.0 } else { 60.0 };
        let mut ratio: f32 = 1.0;
        let mut alpha: i32 = 255;
        let temp = params - 40;
        if temp < 0 {
            params += 1;
            self.save.respawn[RESPAWN_MODE_TOP].data = params as i8;
            ratio = params.abs() as f32 * 0.025;
            self.farores_wind.wait = 60;
            self.farores_wind.remaining = 1.0;
        } else if self.farores_wind.wait != 0 {
            self.farores_wind.wait -= 1;
        } else if self.farores_wind.remaining > 0.0 {
            self.farores_wind_fly(&mut y_offset);
        } else if temp > 0 {
            let next_ratio = 1.0 - temp as f32 * 0.1;
            let cur_ratio = 1.0 - (temp - 1) as f32 * 0.1;
            if next_ratio > 0.0 {
                let view_eye = self.active_camera().eye;
                let eye = Vec3::new(view_eye.x, view_eye.y - y_offset, view_eye.z);
                let cur_pos = self.save.respawn[RESPAWN_MODE_TOP].pos;
                // Math_Vec3f_DistXYZAndStoreDiff(&eye, curPos, &dist): curPos less eye.
                let dist = cur_pos - eye;
                let mut diff = dist.length();
                diff = (diff * (next_ratio / cur_ratio)) / diff;
                self.save.respawn[RESPAWN_MODE_TOP].pos = eye + dist * diff;
            }
            alpha = 255 - (temp * 30);
            if alpha < 0 {
                self.save.fw.set = 0;
                self.save.respawn[RESPAWN_MODE_TOP].data = 0;
                alpha = 0;
            } else {
                params += 1;
                self.save.respawn[RESPAWN_MODE_TOP].data = params as i8;
            }
            ratio = 1.0 + ((temp as f32) as f64 * 0.2) as f32;
        }
        let light_radius = (500.0 * ratio) as i32 as i16;
        let r = self.save.respawn[RESPAWN_MODE_TOP];
        // @bug (game): only by the entrance it was saved with.
        if self.cs_ctx.state == crate::cutscene::CS_STATE_IDLE && r.entrance_index == self.save.entrance_index && r.room_index as i32 == self.room_ctx.cur.num as i32 {
            let scale = 0.025 * ratio;
            let m = Mat4::from_translation(Vec3::new(r.pos.x, r.pos.y + y_offset, r.pos.z)) * Mat4::from_scale(Vec3::splat(scale)) * self.billboard_mtx();
            // BINANG_TO_RAD_ALT2: the angle not wrapped to 16 signed bits.
            let rad = |b: u32| (b as i32 as f32 * std::f32::consts::PI) / 32768.0;
            let frames = self.gameplay_frames;
            for rot in [frames.wrapping_mul(1500) & 0xFFFF, !(frames.wrapping_mul(1200) & 0xFFFF)] {
                let mut sv = SegmentValues::default();
                sv.prim[SEG_COLOR as usize] = Some([255, 255, 200, alpha as u8]);
                sv.env[SEG_COLOR as usize] = Some([100, 200, 0, 255]);
                self.farores_wind.draws.push(DrawCmd {
                    mesh: MeshKey::named(keys::bake(BAKE)),
                    transform: m * Mat4::from_rotation_z(rad(rot)),
                    bones: Vec::new(),
                    params: DrawParams { segments: Some(sv), ..Default::default() },
                });
            }
        }
        // @bug (game): not in the block above, so the light is in every scene.
        let info = LightInfo::point_no_glow(r.pos.x as i32 as i16, (r.pos.y + y_offset) as i32 as i16, r.pos.z as i32 as i16, [255, 255, 255], light_radius);
        self.light_ctx.set_info(self.farores_wind.light_node, info);
    }

    /// `Actor_DrawFaroresWindPointer`'s flight from over Link to where he came in
    /// (`respawn[RESPAWN_MODE_DOWN]`), rising in an arc (`yOffset`), with a sparkle a frame; there,
    /// the point is `RESPAWN_MODE_DOWN`'s, settled.
    fn farores_wind_fly(&mut self, y_offset: &mut f32) {
        let next_pos = self.save.respawn[RESPAWN_MODE_DOWN].pos;
        let mut cur_pos = self.save.respawn[RESPAWN_MODE_TOP].pos;
        let prev_num = self.farores_wind.remaining;
        // Math_Vec3f_DistXYZAndStoreDiff(nextPos, curPos, &dist): curPos less nextPos.
        let dist = cur_pos - next_pos;
        let diff = dist.length();
        if diff < 20.0 {
            self.farores_wind.remaining = 0.0;
            cur_pos = next_pos;
        } else {
            let mut length = diff * (1.0 / self.farores_wind.remaining);
            let speed = (20.0 / length).max(0.05);
            eng_math::step_to_f(&mut self.farores_wind.remaining, 0.0, speed);
            let factor = (diff * (self.farores_wind.remaining / prev_num)) / diff;
            cur_pos = next_pos + dist * factor;
            length *= 0.5;
            let dx = diff - length;
            *y_offset += (length * length - dx * dx).sqrt() * 0.2;
            log::trace!("-------- DISPLAY Y={y_offset}");
        }
        let effect_pos = Vec3::new(cur_pos.x + self.rand.centered_float(6.0), cur_pos.y + 80.0 + (6.0 * self.rand.zero_one()), cur_pos.z + self.rand.centered_float(6.0));
        self.with_ss(|s| s.kirakira_spawn_dispersed(effect_pos, Vec3::new(0.0, -0.05, 0.0), Vec3::new(0.0, -0.025, 0.0), [255, 255, 255, 0], [100, 200, 0, 0], 1000, 16));
        if self.farores_wind.remaining == 0.0 {
            let mut r = self.save.respawn[RESPAWN_MODE_DOWN];
            r.player_params = FARORES_WIND_PLAYER_PARAMS;
            r.data = 40;
            self.save.respawn[RESPAWN_MODE_TOP] = r;
        }
        self.save.respawn[RESPAWN_MODE_TOP].pos = cur_pos;
    }
}
