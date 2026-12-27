//! What the magic arrows' effects share (`ovl_Arrow_Fire`, `ovl_Arrow_Ice`, `ovl_Arrow_Light`: three
//! overlays with the same code, their colours, scrolls and sounds apart). Each is a magic arrow's
//! child (`En_Arrow`'s, spawned by its update): a teardrop of fire, ice or light round the arrow.
//!
//! - **Drawn back** (`_Charge`): at the arrow, growing to its size over ten frames, humming, until
//!   the arrow has no parent (Player has let it go).
//! - **Flying** (`_Fly`): stretched behind the arrow with how far it is from `unkPos` (which
//!   follows it, a twentieth of the way a frame), fading once the arrow is about to fall (its timer
//!   under 34); on a hit, the burst's sound.
//! - **The burst** (`_Hit`): 32 frames where it hit, swelling with the distance to the camera (so it
//!   looks as big from anywhere: `projectedW` from 50 to 950 gives 10 to 310), tinting the whole
//!   screen as it comes and goes, the arrow left in place by `En_Arrow`.
//! - Gone when the arrow is; its destroy is `Magic_Reset` (the next magic arrow waits for it). A
//!   correct song ends it: `@bug (game)`, warp songs too, though they load no overlay over it.

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::Vec3;
use kit_world::actor::*;
use kit_world::actor_ctx::{ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2};
use kit_world::audio::sfx::SFX_FLAG;
use kit_world::message::{MSGMODE_OCARINA_CORRECT_PLAYBACK, MSGMODE_SONG_PLAYED};
use kit_world::pack::{BakeSegment, MeshBake, keys};
use kit_world::play::{DrawOut, PlayState, RenderState, ViewInfo};
use kit_world::scene_table::gfx_two_tex_scroll;
use kit_world::sys_matrix::{MtxF, binang_to_rad};

use crate::en_arrow::EnArrow;
use crate::oceff_wipe::{SEG_COLOR, SEG_SCROLL, wipe_bake};

/// The profiles' `FLAGS`.
pub const FLAGS: u32 = ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_UPDATE_DURING_OCARINA;

/// `msgMode` with which every magic effect's actor is killed: a song played right, or its effect
/// out (`ACTOROVL_ALLOC_ABSOLUTE`: the songs' effects load over them). `@bug (game)`: the warp songs
/// too, which have none.
pub fn song_effect_out(play: &PlayState) -> bool {
    let m = play.msg_ctx.msg_mode;
    m == MSGMODE_OCARINA_CORRECT_PLAYBACK || m == MSGMODE_SONG_PLAYED
}

/// What tells one element's overlay from the others.
#[derive(Clone, Copy)]
pub struct Element {
    pub profile: &'static ActorProfile,
    /// The overlay's file and the bake of its `sMaterialDL`, scroll and `sModelDL`.
    pub file: &'static str,
    pub bake: &'static str,
    /// `alpha` from the init.
    pub alpha: u8,
    /// `NA_SE_PL_ARROW_CHARGE_*`, `NA_SE_IT_EXPLOSION_*`.
    pub charge_sfx: u16,
    pub explosion_sfx: u16,
    /// `gDPSetPrimColor(0x80, 0x80, ..)`'s and `gDPSetEnvColor`'s.
    pub prim: [u8; 3],
    pub env: [u8; 4],
    /// The screen's tint at its strongest, and its alpha.
    pub tint: [f32; 4],
    /// `Matrix_Scale(.., unk_158 * stretch, ..)`: 4, the ice's 3.
    pub stretch: f32,
    /// `Gfx_TwoTexScroll`'s for `play->state.frames`.
    pub scroll: fn(u32) -> Vec<(u32, u32)>,
}

/// The fire's scroll.
pub fn fire_scroll(f: u32) -> Vec<(u32, u32)> {
    let f10 = f.wrapping_mul(10) % 512;
    gfx_two_tex_scroll(0, 255 - f.wrapping_mul(2) % 256, 0, 64, 32, 1, 255 - f % 256, 511 - f10, 64, 64)
}
/// The ice's.
pub fn ice_scroll(f: u32) -> Vec<(u32, u32)> {
    let f10 = f.wrapping_mul(10) % 512;
    gfx_two_tex_scroll(0, 511 - f.wrapping_mul(5) % 512, 0, 128, 32, 1, 511 - f10, 511 - f10, 4, 16)
}
/// The light's.
pub fn light_scroll(f: u32) -> Vec<(u32, u32)> {
    gfx_two_tex_scroll(0, 511 - f.wrapping_mul(5) % 512, 0, 4, 32, 1, 511 - f.wrapping_mul(10) % 512, 511 - f.wrapping_mul(30) % 512, 8, 16)
}

/// An element's bake: `Gfx_SetupDL_25Xlu` (the bake's start), the colours (the prim alpha the
/// draw's), `sMaterialDL`, the scroll, `sModelDL`.
pub fn bakes(e: &Element) -> Vec<MeshBake> {
    let [er, eg, eb, ea] = e.env;
    let [r, g, b] = e.prim;
    let colors = vec![(0xFA00_8080, u32::from_be_bytes([r, g, b, 0xFF])), (0xFB00_0000, u32::from_be_bytes([er, eg, eb, ea])), (0xDF00_0000, 0)];
    vec![wipe_bake(e.bake, e.file, vec![(SEG_COLOR, BakeSegment::Dynamic(colors))], &["sMaterialDL"], &["sModelDL"], (e.scroll)(0))]
}

/// `actionFunc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// `_Charge`.
    Charge,
    /// `_Fly`.
    Fly,
    /// `_Hit`.
    Hit,
}

pub struct ArrowElement {
    pub actor: Actor,
    pub element: &'static Element,
    pub action: Action,
    /// `radius`, `timer`, `alpha`.
    pub radius: i16,
    pub timer: u16,
    pub alpha: u8,
    /// `unkPos`: what the stretch is measured from.
    pub unk_pos: Vec3,
    /// `unk_158` (`unk_160`): the stretch along the arrow.
    pub stretch: f32,
    /// `unk_15C` (`unk_164`): the screen's tint, 0 to 1.
    pub tint: f32,
    /// The draw's `transform` (the arrow's place, or its own once `hitFlags & 2`), from the draw.
    draw_at: Option<(Vec3, Rot)>,
}

impl ArrowElement {
    /// `ArrowFire_Init` (and the ice's and the light's).
    pub fn init(actor: Actor, element: &'static Element) -> Box<dyn ActorImpl> {
        let mut this = ArrowElement { actor, element, action: Action::Charge, radius: 0, timer: 0, alpha: element.alpha, unk_pos: Vec3::ZERO, stretch: 1.0, tint: 0.0, draw_at: None };
        // sInitChain: cullingVolumeDistance.
        this.actor.culling_volume_distance = 2000.0;
        this.actor.scale = Vec3::splat(0.01);
        Box::new(this)
    }

    /// `this->actor.parent`, unless it's gone (`arrow == NULL || arrow->actor.update == NULL`).
    fn arrow<'a>(&self, play: &'a PlayState) -> Option<&'a EnArrow> {
        let h: ActorHandle = self.actor.parent?;
        play.actors.get(h)?.as_any().downcast_ref::<EnArrow>().filter(|a| !a.actor.killed)
    }

    /// The arrow's place and turn (every frame until the burst).
    fn follow(&mut self, pos: Vec3, rot: Rot) {
        self.actor.world_pos = pos;
        self.actor.shape_rot = rot;
    }

    /// `ArrowFire_Charge`.
    fn charge(&mut self, play: &PlayState) {
        let Some((pos, rot, held)) = self.arrow(play).map(|a| (a.actor.world_pos, a.actor.shape_rot, a.actor.parent.is_some())) else {
            self.actor.kill();
            return;
        };
        if self.radius < 10 {
            self.radius += 1;
        }
        self.follow(pos, rot);
        self.actor.play_sfx_flagged(self.element.charge_sfx - SFX_FLAG);
        // No parent: Player has let the arrow go.
        if !held {
            self.unk_pos = self.actor.world_pos;
            self.radius = 10;
            self.action = Action::Fly;
            self.alpha = 255;
        }
    }

    /// `ArrowFire_Fly`.
    fn fly(&mut self, play: &mut PlayState) {
        let Some((pos, rot, hit_flags, arrow_timer)) = self.arrow(play).map(|a| (a.actor.world_pos, a.actor.shape_rot, a.hit_flags, a.timer)) else {
            self.actor.kill();
            return;
        };
        self.follow(pos, rot);
        let distance_scaled = self.unk_pos.distance(self.actor.world_pos) * (1.0 / 24.0);
        self.stretch = distance_scaled;
        if distance_scaled < 1.0 {
            self.stretch = 1.0;
        }
        // func_80865ECC.
        let d = self.actor.world_pos - self.unk_pos;
        self.unk_pos += d * 0.05;
        if hit_flags & 1 != 0 {
            audio_play_actor_sfx2(play, self.element.explosion_sfx);
            self.action = Action::Hit;
            self.timer = 32;
            self.alpha = 255;
        } else if arrow_timer < 34 {
            if self.alpha < 35 {
                self.actor.kill();
            } else {
                self.alpha -= 0x19;
            }
        }
    }

    /// `ArrowFire_Hit`.
    fn hit(&mut self) {
        let w = self.actor.projected_w;
        let scale = if w < 50.0 {
            10.0
        } else if 950.0 < w {
            310.0
        } else {
            ((w - 50.0) * (1.0 / 3.0)) + 10.0
        };
        if self.timer != 0 {
            self.timer -= 1;
            if self.timer >= 8 {
                let offset = (self.timer - 8) as f32 * (1.0 / 24.0);
                let offset = offset * offset;
                self.radius = (((1.0 - offset) * scale) + 10.0) as i32 as i16;
                self.stretch += (2.0 - self.stretch) * 0.1;
                if self.timer < 16 {
                    self.alpha = (self.timer as i32 * 0x23 - 0x118) as u8;
                }
            }
        }
        if self.timer >= 9 {
            if self.tint < 1.0 {
                self.tint += 0.25;
            }
        } else if self.tint > 0.0 {
            self.tint -= 0.125;
        }
        if self.timer < 8 {
            self.alpha = 0;
        }
        if self.timer == 0 {
            self.timer = 255;
            self.actor.kill();
        }
    }
}

impl ActorImpl for ArrowElement {
    fn name(&self) -> &'static str {
        self.element.profile.name
    }
    fn base(&self) -> &Actor {
        &self.actor
    }
    fn base_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
    /// `ArrowFire_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if song_effect_out(play) {
            self.actor.kill();
            return;
        }
        match self.action {
            Action::Charge => self.charge(play),
            Action::Fly => self.fly(play),
            Action::Hit => self.hit(),
        }
    }
    /// `ArrowFire_Destroy`.
    fn destroy(&mut self, play: &mut PlayState) {
        play.magic_reset();
    }
    /// The draw's `transform`.
    fn draw_update(&mut self, play: &mut PlayState) {
        let at = self.arrow(play).map(|a| if a.hit_flags & 2 != 0 { (self.actor.world_pos, self.actor.shape_rot) } else { (a.actor.world_pos, a.actor.shape_rot) });
        self.draw_at = at.filter(|_| self.timer < 255);
    }
    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        if let Some((pos, rot)) = self.draw_at {
            rs.pos = pos;
            rs.rot = [rot.x, rot.y, rot.z];
        }
        rs.values = vec![self.radius as f32, self.stretch, self.tint];
        rs.switches = vec![self.draw_at.is_some() as u32, self.alpha as u32, (self.timer != 0) as u32];
        rs
    }
    /// `ArrowFire_Draw`: the screen's tint, then the teardrop along the arrow (behind its point, but
    /// round the place it hit in the burst).
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (&[radius, stretch, tint], &[1, alpha, bursting]) = (rs.values.as_slice(), rs.switches.as_slice()) else { return };
        let e = self.element;
        if tint > 0.0 {
            // (s32)(40.0f * unk_15C) & 0xFF.
            out.xlu.push(kit_world::env_draw::fill_cmd(e.tint.map(|c| (c * tint) as i32 as u8)));
        }
        let mut m = MtxF::set_translate(rs.pos.x, rs.pos.y, rs.pos.z);
        m.rotate_y(binang_to_rad(rs.rot[1]));
        m.rotate_x(binang_to_rad(rs.rot[0]));
        m.rotate_z(binang_to_rad(rs.rot[2]));
        m.scale(0.01, 0.01, 0.01);
        m.rotate_zyx(0x4000, 0, 0);
        m.translate(0.0, if bursting != 0 { 0.0 } else { 1500.0 }, 0.0);
        m.scale(radius * 0.2, stretch * e.stretch, radius * 0.2);
        m.translate(0.0, -700.0, 0.0);
        let mut sv = SegmentValues::default();
        sv.prim[SEG_COLOR as usize] = Some([e.prim[0], e.prim[1], e.prim[2], alpha as u8]);
        sv.env[SEG_COLOR as usize] = Some(e.env);
        sv.read(SEG_SCROLL, &(e.scroll)(play.state_frames));
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(e.bake)), transform: m.to_mat4(), bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } });
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
