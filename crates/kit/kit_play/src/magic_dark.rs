//! `Magic_Dark` (`ovl_Magic_Dark/z_magic_dark.c`): Nayru's Love, which Player's casting spawns
//! (`Player_SpawnMagicSpell`), and Player again whenever the shield has to come back: in a new
//! scene (`Player_Init`) and after a song's effect (`PLAYER_STATE3_RESTORE_NAYRUS_LOVE`).
//!
//! - **The orb** (`MagicDark_OrbUpdate`, with `gSaveContext.nayrusLoveTimer` 0): a ball of light
//!   grows between Link's hands for 35 frames as the world darkens (`MagicDark_DimLighting`: the fog
//!   black and near, not in a boss's room), rises with them, sinks to his waist, shrinking, and the
//!   light comes back.
//! - **The diamond** (`MagicDark_DiamondUpdate`): a blue crystal round him, turning 0x3E8 a frame
//!   against the camera, for 1200 frames counted in `nayrusLoveTimer` (outside the actor, so it goes
//!   on from scene to scene). Link's `invincibilityTimer` is held at -100: nothing hurts him. From
//!   1100 it flickers, `NA_SE_PL_MAGIC_SOUL_FLASH` instead of `_NORMAL`; from 1180 it fades. At 1200
//!   the timer is 0, he can be hurt again, and it's gone (a game over sets 2000, which ends it).
//! - Its destroy is `Magic_Reset` only once the spell is over, so the meter stays busy
//!   (`MAGIC_STATE_METER_FLASH_1`) and no other magic can be used under it. A correct song ends the
//!   actor, not the timer: `@bug (game)`, with a warp song the shield then doesn't come back, "whether
//!   the player warps away or not", until the next scene.
//!
//! The whole overlay is ported.
//!
//! Params: none (Player spawns it, with 0).
//! Flags: none. (`gSaveContext.nayrusLoveTimer`, outside the save.)

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{cos_s, sin_s, smooth_step_to_f};
use glam::{Mat4, Vec3};
use kit_world::actor::Actor;
use kit_world::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile, PLAYER_BODYPART_WAIST, PlayerIface};
use kit_world::actor_schema::ActorSchema;
use kit_world::audio::sfx::{NA_SE_PL_MAGIC_SOUL_BALL, NA_SE_PL_MAGIC_SOUL_FLASH, NA_SE_PL_MAGIC_SOUL_NORMAL, SFX_FLAG};
use kit_world::pack::{BakeSegment, MeshBake, keys};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::scene_table::gfx_two_tex_scroll;
use kit_world::sys_matrix::binang_to_rad;

use crate::arrow_elements::{FLAGS, song_effect_out};
use crate::oceff_wipe::{SEG_COLOR, SEG_SCROLL, wipe_bake};

/// `ACTOR_MAGIC_DARK` (`actor_table.h`: 0x00F4).
pub const ACTOR_MAGIC_DARK: i16 = 0x00F4;

/// `Magic_Dark_Profile`.
pub const PROFILE: ActorProfile = ActorProfile { id: ACTOR_MAGIC_DARK, name: "Magic_Dark", category: ACTORCAT_ITEMACTION, flags: FLAGS, object: "gameplay_keep", schema: &SCHEMA };

/// Magic_Dark's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[], flags: &[], todo: false, objects: &[], texts: &[] };

/// `PLAYER_BODYPART_L_HAND`, `_R_HAND` (`player.h`).
const PLAYER_BODYPART_L_HAND: usize = 12;
const PLAYER_BODYPART_R_HAND: usize = 15;
/// `ROOM_TYPE_BOSS` (`room.h`).
const ROOM_TYPE_BOSS: u8 = 5;

const BAKE_DIAMOND: &str = "Magic_Dark/diamond";
const BAKE_ORB: &str = "Magic_Dark/orb";

/// `MagicDark_DiamondDraw`'s and `MagicDark_OrbDraw`'s lists, each after `Gfx_SetupDL_25Xlu` (the
/// bake's start) and its colours.
pub fn bakes() -> Vec<MeshBake> {
    vec![
        // gDPSetPrimColor(0, 0, 170, 255, 255, alpha), gDPSetEnvColor(0, 100, 255, 128).
        wipe_bake(BAKE_DIAMOND, "ovl_Magic_Dark", vec![(SEG_COLOR, BakeSegment::DynamicColor { env: true, prim: true })], &["sDiamondMaterialDL"], &["sDiamondModelDL"], scroll(0)),
        // gDPSetPrimColor(0, 0x80, 170, 255, 255, 255), gDPSetEnvColor(0, 150, 255, 255).
        MeshBake {
            name: BAKE_ORB.into(),
            object: "gameplay_keep".into(),
            segments: vec![(SEG_COLOR, BakeSegment::Commands(vec![(0xFA00_0080, 0xAAFF_FFFF), (0xFB00_0000, 0x0096_FFFF), (0xDF00_0000, 0)]))],
            prelude: vec![SEG_COLOR],
            body: kit_world::pack::BakeBody::DLists(vec![("gameplay_keep".into(), "gEffFlash1DL".into())]),
        },
    ]
}

/// `Gfx_TwoTexScroll(.., gameplayFrames * 2, gameplayFrames * -4, 32, 32, 1, 0, gameplayFrames * -16,
/// 64, 32)` (`gameplayFrames` a `u16`).
fn scroll(frames: u32) -> Vec<(u32, u32)> {
    let f = (frames as u16) as i32;
    gfx_two_tex_scroll(0, (f * 2) as u32, (f * -4) as u32, 32, 32, 1, 0, (f * -16) as u32, 64, 32)
}

pub struct MagicDark {
    pub actor: Actor,
    pub timer: i16,
    pub prim_alpha: u8,
    pub orb_offset: Vec3,
    pub scale: f32,
    /// `actor.update` and `actor.draw`: the diamond's (else the orb's).
    pub diamond: bool,
    /// Where the orb's draw put it (towards the camera), if it drew.
    orb_at: Option<Vec3>,
}

/// `GET_PLAYER(play)`'s body part `i`.
fn body_part(play: &PlayState, i: usize) -> Vec3 {
    play.player.and_then(|h| play.actors.get(h)).and_then(|a| a.as_player()).map_or(Vec3::ZERO, |p| p.body_part(i))
}

/// `player->invincibilityTimer = timer`.
fn set_invincibility(play: &mut PlayState, timer: i8) {
    if let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|a| a.as_player_mut()) {
        PlayerIface::set_invincibility_timer(p, timer);
    }
}

/// `MagicDark_DimLighting`: the fog blacker and nearer with `intensity` (0 to 1).
pub fn dim_lighting(play: &mut PlayState, intensity: f32) {
    if play.room_ctx.cur.behavior_type1 == ROOM_TYPE_BOSS {
        return;
    }
    let intensity = intensity.clamp(0.0, 1.0);
    let fog_scale = if intensity < 0.2 { 0.0 } else { intensity - 0.2 };
    let env = &mut play.env_ctx;
    env.adj_fog_near = ((850.0 - env.light_settings.fog_near_raw as i16 as f32) * fog_scale) as i32 as i16;
    if intensity == 0.0 {
        env.adj_fog_color = [0; 3];
    } else {
        let color_scale = (intensity * 5.0).min(1.0);
        for i in 0..3 {
            env.adj_fog_color[i] = -((env.light_settings.fog_color[i] as f32 * color_scale) as i32 as i16);
        }
    }
}

impl MagicDark {
    /// `MagicDark_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let scale = if !play.save.adult { 0.4 } else { 0.6 };
        let mut this = MagicDark { actor, timer: 0, prim_alpha: 0, orb_offset: Vec3::ZERO, scale, diamond: false, orb_at: None };
        if let Some(p) = play.player.and_then(|h| play.actors.actor(h)) {
            this.actor.world_pos = p.world_pos;
        }
        this.actor.scale = Vec3::ZERO;
        this.actor.room = -1;
        if play.save.nayrus_love_timer != 0 {
            this.setup_diamond();
        } else {
            this.timer = 0;
            play.save.nayrus_love_timer = 0;
        }
        Box::new(this)
    }

    /// The diamond's start (`MagicDark_Init`'s and `MagicDark_OrbUpdate`'s).
    fn setup_diamond(&mut self) {
        self.diamond = true;
        self.actor.scale.x = self.scale * 1.6;
        self.actor.scale.z = self.scale * 1.6;
        self.actor.scale.y = self.scale * 0.8;
        self.timer = 0;
        self.prim_alpha = 0;
    }

    /// `MagicDark_DiamondUpdate`.
    fn diamond_update(&mut self, play: &mut PlayState) {
        let nayrus_love_timer = play.save.nayrus_love_timer;
        // @bug (game): the warp songs too (see the module's docs).
        if song_effect_out(play) {
            self.actor.kill();
            return;
        }
        if nayrus_love_timer >= 1200 {
            set_invincibility(play, 0);
            play.save.nayrus_love_timer = 0;
            self.actor.kill();
            return;
        }
        set_invincibility(play, -100);
        if self.timer < 20 {
            self.actor.scale.x = (1.6 - (self.timer as f32 * 0.03)) * self.scale;
            self.actor.scale.y = ((self.timer as f32 * 0.01) + 0.8) * self.scale;
        } else {
            self.actor.scale.x = self.scale;
            self.actor.scale.y = self.scale;
        }
        self.actor.scale.z = self.actor.scale.x;
        self.actor.scale.x *= 1.3;
        self.actor.scale.z *= 1.3;
        let fade_in = if self.timer < 20 { (self.timer * 12) as u8 } else { 255 };
        if nayrus_love_timer >= 1180 {
            self.prim_alpha = (15595 - nayrus_love_timer as i32 * 13) as u8;
            if nayrus_love_timer & 1 != 0 {
                self.prim_alpha >>= 1;
            }
        } else if nayrus_love_timer >= 1100 {
            self.prim_alpha = (((nayrus_love_timer as i32) << 7) as u8 as i32 + 127) as u8;
        } else {
            self.prim_alpha = 255;
        }
        if self.prim_alpha > fade_in {
            self.prim_alpha = fade_in;
        }
        self.actor.world_rot.y = self.actor.world_rot.y.wrapping_add(0x3E8);
        self.actor.shape_rot.y = self.actor.world_rot.y.wrapping_add(play.cam_dir_yaw());
        self.timer += 1;
        play.save.nayrus_love_timer = nayrus_love_timer + 1;
        self.actor.play_sfx_flagged(if nayrus_love_timer < 1100 { NA_SE_PL_MAGIC_SOUL_NORMAL } else { NA_SE_PL_MAGIC_SOUL_FLASH } - SFX_FLAG);
    }

    /// `MagicDark_OrbUpdate`.
    fn orb_update(&mut self, play: &mut PlayState) {
        self.actor.play_sfx_flagged(NA_SE_PL_MAGIC_SOUL_BALL - SFX_FLAG);
        if self.timer < 35 {
            dim_lighting(play, self.timer as f32 * (1.0 / 45.0));
            smooth_step_to_f(&mut self.actor.scale.x, self.scale * (1.0 / 12.000001), 0.05, 0.01, 0.0001);
            self.actor.scale = Vec3::splat(self.actor.scale.x);
        } else if self.timer < 55 {
            self.actor.scale = Vec3::splat(self.actor.scale.x * 0.9);
            smooth_step_to_f(&mut self.orb_offset.y, body_part(play, PLAYER_BODYPART_WAIST).y, 0.5, 3.0, 1.0);
            if self.timer > 48 {
                dim_lighting(play, (54 - self.timer) as f32 * 0.2);
            }
        } else {
            self.setup_diamond();
        }
        self.timer += 1;
    }
}

impl ActorImpl for MagicDark {
    crate::helpers::actor_base!();

    fn update(&mut self, play: &mut PlayState) {
        if self.diamond {
            self.diamond_update(play);
        } else {
            self.orb_update(play);
        }
    }
    /// `MagicDark_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        if play.save.nayrus_love_timer == 0 {
            play.magic_reset();
        }
    }
    /// The draws' own writes: the diamond follows Link's waist (within 2 of its height), the orb
    /// his hands, 300 times its scale towards the camera.
    fn draw_update(&mut self, play: &mut PlayState) {
        if self.diamond {
            let waist = body_part(play, PLAYER_BODYPART_WAIST);
            self.actor.world_pos.x = waist.x;
            self.actor.world_pos.z = waist.z;
            let height_diff = waist.y - self.actor.world_pos.y;
            if height_diff < -2.0 {
                self.actor.world_pos.y = waist.y + 2.0;
            } else if height_diff > 2.0 {
                self.actor.world_pos.y = waist.y - 2.0;
            }
            return;
        }
        self.orb_at = None;
        if self.timer < 32 {
            let mut pos = (body_part(play, PLAYER_BODYPART_L_HAND) + body_part(play, PLAYER_BODYPART_R_HAND)) * 0.5;
            if self.timer > 20 {
                pos.y += (self.timer - 20) as f32 * 1.4;
            }
            self.orb_offset = pos;
        } else if self.timer >= 130 {
            return;
        }
        let [pitch, yaw, _] = play.active_camera().cam_dir;
        let back = self.actor.scale.x * 300.0;
        self.orb_at = Some(self.orb_offset - Vec3::new(back * sin_s(yaw) * cos_s(pitch), back * sin_s(pitch), back * cos_s(yaw) * cos_s(pitch)));
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if let Some(at) = self.orb_at.filter(|_| !self.diamond) {
            rs.pos = at;
        }
        rs.switches = vec![self.diamond as u32, self.prim_alpha as u32, self.orb_at.is_some() as u32];
        rs
    }
    /// `MagicDark_DiamondDraw`, or `MagicDark_OrbDraw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, view: &ViewInfo, out: &mut DrawOut) {
        let &[diamond, prim_alpha, orb] = rs.switches.as_slice() else { return };
        let m = Mat4::from_translation(rs.pos) * Mat4::from_scale(rs.scale);
        if diamond != 0 {
            let mut sv = SegmentValues::default();
            sv.prim[SEG_COLOR as usize] = Some([170, 255, 255, (prim_alpha as f32 * 0.6) as i32 as u8]);
            sv.env[SEG_COLOR as usize] = Some([0, 100, 255, 128]);
            sv.read(SEG_SCROLL, &scroll(play.gameplay_frames));
            let params = DrawParams { segments: Some(sv), ..Default::default() };
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_DIAMOND)), transform: m * Mat4::from_rotation_y(binang_to_rad(rs.rot[1])), bones: Vec::new(), params });
        } else if orb != 0 {
            let roll = (play.state_frames & 0x1F) as f32 * (std::f32::consts::PI / 32.0);
            for r in [roll, -roll] {
                out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_ORB)), transform: m * view.billboard * Mat4::from_rotation_z(r), bones: Vec::new(), params: DrawParams::default() });
            }
        }
    }
}
