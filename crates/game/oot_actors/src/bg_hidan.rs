//! What the Fire Temple's set pieces (`ovl_Bg_Hidan_*`) share: `object_hidan_objects`, their fires
//! (a texture of eight in turn, after `Gfx_SetupDL(SETUPDL_20)`), the lifts' camera, a push taken
//! back, and the flames' collider.

use eng_collision::dyna::{DYNA_INTERACT_PLAYER_ABOVE, DYNA_INTERACT_PLAYER_ON_TOP};
use eng_gfx::{DrawCmd, MeshKey};
use eng_math::{cos_s, sin_s};
use glam::{Mat4, Vec3};
use oot_game::actor::Actor;
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_DUNGEON0, CAM_SET_ELEVATOR_PLATFORM};
use oot_game::collision_check::*;
use oot_game::gbi::setup_dl;
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, actor_draw_matrix};

/// `OBJECT_HIDAN_OBJECTS` (`object_table.h`: 0x002C).
pub const OBJECT: &str = "object_hidan_objects";

/// `NA_SE_EV_FIRE_PILLAR`, `NA_SE_EV_FIRE_PLATE`, `NA_SE_EV_BLOCK_SHAKE`, `NA_SE_EV_BLOCK_BOUND`,
/// `NA_SE_EV_ELEVATOR_MOVE3` (`environmentbank_table.h`: 0x2833, 0x2834, 0x2838, 0x2835, 0x28B9).
pub const NA_SE_EV_FIRE_PILLAR: u16 = 0x2833;
pub const NA_SE_EV_FIRE_PLATE: u16 = 0x2834;
pub const NA_SE_EV_BLOCK_SHAKE: u16 = 0x2838;
pub const NA_SE_EV_BLOCK_BOUND: u16 = 0x2835;
pub const NA_SE_EV_ELEVATOR_MOVE3: u16 = 0x28B9;

/// The `PLAYER_STATE2_4` (`player.h`): Link pushing or pulling.
const PLAYER_STATE2_4: u32 = 1 << 4;

/// The three fires: `gFireTempleFireballDL` (a billboard, its texture on segment 9),
/// `gFireTempleFireballUpperHalfDL` and `gFireTempleBigVerticalFlameDL` (segment 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fire {
    Fireball,
    FireballUpperHalf,
    BigVerticalFlame,
}

impl Fire {
    /// Its display list, the segment its texture is on, and its textures' name before the number.
    fn def(self) -> (&'static str, u8, &'static str) {
        match self {
            Fire::Fireball => ("gFireTempleFireballDL", 0x09, "gFireTempleFireball"),
            Fire::FireballUpperHalf => ("gFireTempleFireballUpperHalfDL", 0x08, "gFireTempleFireball"),
            Fire::BigVerticalFlame => ("gFireTempleBigVerticalFlameDL", 0x08, "gFireTempleBigVerticalFlame"),
        }
    }

    fn bake_name(self, tex: usize) -> String {
        format!("Bg_Hidan/{}/{tex}", self.def().0)
    }

    /// Its draw with texture `tex` (0 to 7) at `m`: `gSPSegment(seg, texture)`, prim (255, 255, 0,
    /// 150) with LOD fraction 1, env (255, 0, 0, 255), the list.
    pub fn draw(self, out: &mut DrawOut, tex: usize, m: Mat4) {
        out.xlu.push(DrawCmd::new(MeshKey::named(keys::bake(&self.bake_name(tex))), m));
    }
}

/// The fires' segments: `Gfx_SetupDL(SETUPDL_20)`'s list, the colours' (both run first).
const SEG_SETUP: u8 = 0x0D;
const SEG_COLOR: u8 = 0x0E;

/// The fires, one bake a texture.
pub fn bakes() -> Vec<MeshBake> {
    let mut setup = setup_dl::setup_dl_20();
    setup.end();
    // gDPSetPrimColor(0, 1, 255, 255, 0, 150), gDPSetEnvColor(255, 0, 0, 255), gSPEndDisplayList.
    let colors = vec![(0xFA00_0001u32, 0xFFFF_0096u32), (0xFB00_0000, 0xFF00_00FF), (0xDF00_0000, 0)];
    let mut v = Vec::new();
    for fire in [Fire::Fireball, Fire::FireballUpperHalf, Fire::BigVerticalFlame] {
        let (dl, seg, tex) = fire.def();
        for i in 0..8 {
            v.push(MeshBake {
                name: fire.bake_name(i),
                object: OBJECT.into(),
                segments: vec![
                    (0x01, BakeSegment::Bytes(oot_game::effect::identity_mtx())),
                    (SEG_SETUP, BakeSegment::Commands(setup.0.clone())),
                    (SEG_COLOR, BakeSegment::Commands(colors.clone())),
                    (seg, BakeSegment::Texture { file: OBJECT.into(), symbol: format!("{tex}{i}Tex") }),
                ],
                prelude: vec![SEG_SETUP, SEG_COLOR],
                body: BakeBody::DLists(vec![(OBJECT.into(), dl.into())]),
            });
        }
    }
    v
}

/// The matrix a fireball is drawn at (`mf` with a scale and a position, then the list's own
/// billboard, segment 1).
pub fn fireball_matrix(pos: Vec3, scale: f32, billboard: Mat4) -> Mat4 {
    Mat4::from_translation(pos) * Mat4::from_scale(Vec3::splat(scale)) * billboard
}

/// A fire statue's fireball `frame` (0 to 3, out from it) of `BgHidanRsekizou_DrawFireball` and
/// `func_8088D9F4`: its size and place, `bend` how far the flame has moved on to the next one's (0 to
/// 1; the last stays).
pub fn statue_fireball(pos: Vec3, frame: i32, bend: f32, sin: f32, cos: f32) -> (Vec3, f32) {
    let n = frame + 1;
    let f = if n != 4 { n as f32 + bend } else { n as f32 };
    let scale = (0.7 * f) + 0.5;
    let r = ((scale * 10.0) * f) + 20.0;
    (Vec3::new((r * sin) + pos.x, (pos.y + 30.0) + (0.7 * f), (r * cos) + pos.z), scale)
}

/// The flames' element: hurting 4 with fire, silent.
pub const fn flame_element(ac_dmg_flags: u32, oc_elem_flags: u8) -> ColliderElementInit {
    ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x2000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_FIRE, damage: 0x04 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: ac_dmg_flags, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NONE,
        ac_elem_flags: ACELEM_NONE,
        oc_elem_flags,
    }
}

/// A hammer's or a blast's target element: only `dmg_flags` hits it.
pub const fn target_element(dmg_flags: u32, ac_elem_flags: u8) -> ColliderElementInit {
    ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0x0000_0000, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x00 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_NONE,
        ac_elem_flags,
        oc_elem_flags: OCELEM_NONE,
    }
}

/// A flame statue's sphere `(model centre)` turned by `yaw` about `home` (`BgHidanRsekizou_Update`,
/// `func_8088CEC0`), truncated to `s16`s.
pub fn turned_center(home: Vec3, center: [i16; 3], sin: f32, cos: f32) -> [i16; 3] {
    let (x, z) = (center[0] as f32, center[2] as f32);
    [(home.x + (cos * x) + (sin * z)) as i16, (home.y as i16).wrapping_add(center[1]), (home.z - (sin * x) + (cos * z)) as i16]
}

/// `DynaPolyActor_IsPlayerOnTop`, `DynaPolyActor_IsPlayerAbove`.
pub fn player_on_top(play: &PlayState, bg: u16) -> bool {
    play.col.dyna.interact_flag(bg, DYNA_INTERACT_PLAYER_ON_TOP)
}
pub fn player_above(play: &PlayState, bg: u16) -> bool {
    play.col.dyna.interact_flag(bg, DYNA_INTERACT_PLAYER_ABOVE)
}

/// The rising platforms' camera: `CAM_SET_ELEVATOR_PLATFORM` while Link stands on it, back to
/// `CAM_SET_DUNGEON0` as he leaves it; `setting` whether he was on it (`CAM_SET_DUNGEON0`) or not
/// (`CAM_SET_NONE`).
pub fn elevator_camera(play: &mut PlayState, bg: u16, setting: &mut i16) {
    if player_on_top(play, bg) {
        if *setting == 0 {
            *setting = CAM_SET_DUNGEON0;
        }
        play.camera_change_setting(CAM_ID_MAIN, CAM_SET_ELEVATOR_PLATFORM);
    } else {
        if *setting != 0 {
            // The C names CAM_SET_DUNGEON0 again rather than the setting it kept.
            play.camera_change_setting(CAM_ID_MAIN, CAM_SET_DUNGEON0);
        }
        *setting = 0;
    }
}

/// `player->stateFlags2 &= ~PLAYER_STATE2_4`: Link let go of what he's pushing.
pub fn release_player(play: &mut PlayState) {
    if let Some(p) = play.player.and_then(|h| play.actors.get_mut(h)).and_then(|p| p.as_player_mut()) {
        p.change_state_flags2(0, PLAYER_STATE2_4);
    }
}

/// The shake before a platform falls: `timer` frames left, 5 to either side along `yaw`, round
/// `home` (the x and z).
pub fn shake_xz(home: Vec3, yaw: i16, timer: i16) -> (f32, f32) {
    let a = yaw.wrapping_add((timer as i32).wrapping_mul(0x4000) as i16);
    (sin_s(a) * 5.0 + home.x, cos_s(a) * 5.0 + home.z)
}

/// `Gfx_DrawDListOpa` of `dl` of the object.
pub fn draw_opa(out: &mut DrawOut, dl: &str, rs: &RenderState) {
    crate::gfx_draw_dlist_opa(out, OBJECT, dl, rs);
}

/// The actor's model matrix now (`Matrix_MultVec3f`'s in a draw).
pub fn model_matrix(a: &Actor) -> Mat4 {
    actor_draw_matrix(&RenderState::of(a))
}

/// A DynaPoly actor's `destroy` and `dyna_bg_id`, for a struct with `bg`.
macro_rules! dyna_base {
    () => {
        /// `DynaPoly_DeleteBgActor` (the colliders: nothing to free).
        fn destroy(&mut self, play: &mut PlayState) {
            play.col.dyna.delete_bg_actor(self.bg);
        }
        fn dyna_bg_id(&self) -> Option<u16> {
            (self.bg != eng_collision::dyna::BG_ACTOR_MAX).then_some(self.bg)
        }
    };
}
pub(crate) use dyna_base;
