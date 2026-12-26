//! `En_Po_Sisters` (`ovl_En_Po_Sisters/z_en_po_sisters.c`): the Forest Temple's four Poe sisters:
//! Meg (purple, `unk_194` 0), Joelle (red, 1), Beth (blue, 2) and Amy (green, 3). No room places
//! them: the lobby's torches (`Bg_Po_Syokudai`) spawn the four of the intro and Meg, the paintings
//! (`Bg_Po_Event`) Joelle and Beth, the block puzzle Amy, and Meg her three fakes.
//!
//! **The intro** (params bit 12; `ACTORCAT_PROP`): one at each torch, only its flame until Link is
//! free: 50 frames, one-point 3140 at 30 (Meg's); the flame opens in eight (`func_80ADBD38`, 32
//! frames); the sister fades in with her torch, Meg and Joelle after 40 frames, Beth and Amy after
//! 76 (`func_80ADBD8C`), and waits for the other three (`D_80ADD784` 15); the eight flames close on
//! her torch (`func_80ADBEE8`); she turns and flies off (`func_80ADBF58`), Meg setting switch flag
//! 0x1B (the lift sinks) and dimming the lobby (light setting 4), Joelle's laugh at the end.
//!
//! **Joelle, Beth and Amy** appear (`func_80ADB9F0`), Joelle and Beth fly to their room's middle and
//! wait for Link within 240 (`func_80ADBBF4`), Amy starts at once. Then: swaying
//! (`func_80ADA4A8`), wandering within 300 of home (`func_80ADA530`), closing in within 200
//! (`func_80ADA6A0`), spinning up within 160 (`func_80ADA7F0`: hard as metal), spinning at Link
//! (`func_80ADA8C0`: 8 damage), falling back once she hits (`func_80ADA9E8`); hurt
//! (`func_80ADAAA4`), she flees (`func_80ADAC70`) and at a wall vanishes (`func_80ADAD54`; also
//! after 20 frames of being targeted) for 100 frames (`func_80ADAE6C`).
//!
//! **Meg** cries over the lift's place (`func_80ADB2B8`) until Link is within 130; one-point 3180;
//! she and her fakes (`unk_195` 1 to 3) circle out round him (`func_80ADB51C`), and the fight starts
//! (`NA_BGM_MINI_BOSS`): the four at quarter turns round Link (`func_80ADB770`, 300 frames), the
//! real one spinning on her axis first and last (`unk_199` 0x40). Hitting a fake sends it off and
//! turns the ring slower, three and Meg attacks; hitting Meg hurts her and the fakes with her. Then
//! they vanish (`func_80AD9C24`) and come back 100 frames later at another quarter.
//!
//! **Beaten** (10 health): one-point 3190; she burns (`func_80ADAFC0`), her flame rises
//! (`func_80ADB17C`), goes back to her torch and lights it: her switch flag set at the 64th frame,
//! the lobby's light back; Meg clears 0x1B too: the lift rises.
//!
//! **Draw**: `gPoeSistersSkel`, opaque or (fading) translucent, her body, face and hair by sister;
//! her torch at the hand's limb; her trail of flames (`gEffFire1DL`, up to eight) by `unk_234`; and
//! her light. Bakes (docs/adr/0012-actor-bakes.md): the body, and limb 11 apart (its own
//! environment colour).
//!
//! The whole overlay is ported.
//!
//! Params: `switchFlag` bits 0 to 5 (set when she's beaten: her torch lit), `unk_194` bits 8 and 9
//! (the sister), `unk_195` bits 10 and 11 (0 the real one, 1 to 3 one of Meg's fakes), `intro` bit
//! 12 (the lobby's intro). Init keeps only the switch flag in `params`.
//! Flags: sets switch flag `switchFlag` as she's beaten; Meg sets 0x1B at the intro's end and clears
//! it as she's beaten.

use std::sync::Arc;

use eng_anim::skeleton::Skeleton;
use eng_collision::math3d::Cylinder16;
use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_math::{approach_f, binang_to_rad, cos_s, scaled_step_to_s, sin_s, step_to_f, vec3f_yaw};
use glam::{Mat4, Vec3};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ACTORCAT_PROP, ActorHandle, ActorImpl, ActorProfile, audio_play_actor_sfx2, enemy_start_finishing_blow};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind, TextLine};
use oot_game::audio::sfx::{NA_SE_EV_FLAME_IGNITION, NA_SE_EV_TORCH, NA_SE_SY_CORRECT_CHIME, SFX_FLAG};
use oot_game::camera::CAM_ID_MAIN;
use oot_game::collision_check::*;
use oot_game::env::LIGHT_SETTING_OVERRIDE_NONE;
use oot_game::lights::{LightInfo, LightNode};
use oot_game::pack::{BakeBody, BakeSegment, LimbOverride, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::skelanime_std::{ANIMMODE_ONCE, ANIMMODE_ONCE_INTERP, Anim, SkelAnimeStd};

use crate::en_item00::{ITEM00_ARROWS_SMALL, item_drop_collectible, item_drop_collectible_random};
use crate::en_po_field::{FLAME_BAKE, actor_model, flame_scroll, morph_to_loop, morph_to_play_once, play_loop, play_once, setup, to_s16, to_u8};
pub use crate::en_poh::{NA_SE_EN_PO_APPEAR, NA_SE_EN_PO_AWAY, NA_SE_EN_PO_DAMAGE, NA_SE_EN_PO_DEAD2, NA_SE_EN_PO_DISAPPEAR, NA_SE_EN_PO_FLY, NA_SE_EN_PO_LAUGH};
use crate::en_zf::NA_BGM_MINI_BOSS;
use crate::player::Player;

/// `ACTOR_EN_PO_SISTERS` (`actor_table.h`: 0x0091).
pub const ACTOR_EN_PO_SISTERS: i16 = 0x0091;
/// `OBJECT_PO_SISTERS` (`object_table.h`: 0x0099).
pub const OBJECT: &str = "object_po_sisters";

/// `NA_SE_EN_PO_SISTER_DEAD`, `_CRY`, `_ROLL`, `_LAUGH2` (`enemybank_table.h`).
pub const NA_SE_EN_PO_SISTER_DEAD: u16 = 0x3886;
pub const NA_SE_EN_PO_CRY: u16 = 0x38ED;
pub const NA_SE_EN_PO_ROLL: u16 = 0x38EE;
pub const NA_SE_EN_PO_LAUGH2: u16 = 0x38EF;

/// `NAVI_ENEMY_POE_SISTER_MEG` (`actor.h`: 0x50), the other three after it.
pub const NAVI_ENEMY_POE_SISTER_MEG: u8 = 0x50;

/// `ACTOR_FLAG_IGNORE_QUAKE`, `ACTOR_FLAG_CAN_ATTACH_TO_ARROW` (`actor.h`).
const ACTOR_FLAG_IGNORE_QUAKE: u32 = 1 << 12;
use crate::en_bili::{ACTOR_FLAG_ATTACHED_TO_ARROW, ACTOR_FLAG_CAN_ATTACH_TO_ARROW};

/// `PLAYER_MWA_SPIN_ATTACK_1H` (`player.h`: 24).
const PLAYER_MWA_SPIN_ATTACK_1H: usize = 24;

/// `COLLECTIBLE_DROP_RANDOM_PARAMS(COLLECTIBLE_DROP_TABLE_8, false)` (`z_en_item00.h`).
const DROP_TABLE_8: i16 = 8 << 4;

/// The switch flag of the stolen flames, which the lift reads.
pub const STOLEN_FLAMES_FLAG: i32 = 0x1B;
/// The lobby's light setting while the flames are gone.
pub const DARK_LIGHT_SETTING: u8 = 4;

/// The four sisters (`unk_194`).
pub const MEG: u8 = 0;
pub const JOELLE: u8 = 1;
pub const BETH: u8 = 2;
pub const AMY: u8 = 3;

/// `PARAMS_GET_U(params, 0, 6)` (`params &= 0x3F`): her torch's switch flag.
pub const SWITCH_FLAG: Field = Field::params("switchFlag", 0, 6, Kind::SwitchFlag, "set as she's beaten: her torch is lit again");
/// `PARAMS_GET_U(params, 8, 2)`.
pub const SISTER: Field = Field::params("unk_194", 8, 2, Kind::Named(&[(0, "Meg (purple)"), (1, "Joelle (red)"), (2, "Beth (blue)"), (3, "Amy (green)")]), "which sister");
/// `PARAMS_GET_U(params, 10, 2)`.
pub const FAKE: Field = Field::params("unk_195", 10, 2, Kind::Range(0, 3), "0 the sister herself; 1 to 3 one of Meg's fakes (she spawns them)");
/// `PARAMS_GET_NOSHIFT(params, 12, 1)`.
pub const INTRO: Field = Field::params("intro", 12, 1, Kind::Named(&[(0, "the fight"), (1, "the lobby's intro")]), "1: she steals her torch's flame and flies off");

/// En_Po_Sisters' configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[SWITCH_FLAG, SISTER, FAKE, INTRO],
    flags: &[
        FlagUse::new(Flag::Switch("switchFlag")).sets().note("beaten, her flame back in her torch"),
        FlagUse::new(Flag::Switch("0x1B")).sets().clears().note("Meg: set as the intro ends (the lift sinks), cleared as she's beaten (it rises)"),
    ],
    todo: false,
    objects: &[],
    texts: &[
        TextLine::new(0x0650).cond("C-Up while it's targeted").note("Navi: Meg: which one is the real one?"),
        TextLine::new(0x0651).cond("C-Up while it's targeted").note("Navi: Joelle: when she appears"),
        TextLine::new(0x0652).cond("C-Up while it's targeted").note("Navi: Beth: when she appears"),
        TextLine::new(0x0653).cond("C-Up while it's targeted").note("Navi: Amy: when she appears"),
    ],
};

/// `En_Po_Sisters_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_PO_SISTERS,
    name: "En_Po_Sisters",
    category: ACTORCAT_ENEMY,
    flags: ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_HOSTILE | ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_HOOKSHOT_PULLS_ACTOR | ACTOR_FLAG_IGNORE_QUAKE | ACTOR_FLAG_CAN_ATTACH_TO_ARROW,
    object: OBJECT,
    schema: &SCHEMA,
};

/// `D_80ADD6F0`, `D_80ADD700`: each sister's flame's primitive colour (and her light's) and
/// environment colour; `Bg_Po_Syokudai`'s `sPrimColors` and `sEnvColors` are the same.
pub const D_80ADD6F0: [[u8; 4]; 4] = [[255, 170, 255, 255], [255, 200, 0, 255], [0, 170, 255, 255], [170, 255, 0, 255]];
pub const D_80ADD700: [[u8; 4]; 4] = [[100, 0, 255, 255], [255, 0, 0, 255], [0, 0, 255, 255], [0, 150, 0, 255]];

/// `sCylinderInit`.
pub const CYLINDER_INIT: ColliderCylinderInit = ColliderCylinderInit {
    base: ColliderInit { col_type: COL_MATERIAL_HIT3, at_flags: AT_ON | AT_TYPE_ENEMY, ac_flags: AC_ON | AC_TYPE_PLAYER, oc_flags1: OC1_ON | OC1_TYPE_ALL, oc_flags2: OC2_TYPE_1, shape: COLSHAPE_CYLINDER },
    info: ColliderElementInit {
        elem_material: ELEM_MATERIAL_UNK0,
        at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 0xFFCF_FFFF, hit_special_effect: HIT_SPECIAL_EFFECT_NONE, damage: 0x08 },
        ac_dmg_info: ColliderElementDamageInfoACInit { dmg_flags: 0x4FC7_FFEA, hit_backlash: HIT_BACKLASH_NONE, defense: 0x00 },
        at_elem_flags: ATELEM_ON | ATELEM_SFX_NORMAL,
        ac_elem_flags: ACELEM_ON | ACELEM_HOOKABLE,
        oc_elem_flags: OCELEM_ON,
    },
    dim: Cylinder16 { radius: 18, height: 60, y_shift: 15, pos: [0, 0, 0] },
};

/// `sColChkInfoInit`.
pub const COL_CHK_INFO_INIT: CollisionCheckInfoInit = CollisionCheckInfoInit { health: 10, cyl_radius: 25, cyl_height: 60, mass: 40 };

/// `sDamageTable`.
pub static S_DAMAGE_TABLE: DamageTable = DamageTable {
    table: [
        dmg_entry(0, 0xF), // Deku nut
        dmg_entry(2, 0x0), // Deku stick
        dmg_entry(1, 0x0), // Slingshot
        dmg_entry(2, 0x0), // Explosive
        dmg_entry(0, 0x0), // Boomerang
        dmg_entry(2, 0x0), // Normal arrow
        dmg_entry(2, 0x0), // Hammer swing
        dmg_entry(2, 0x0), // Hookshot
        dmg_entry(1, 0xE), // Kokiri sword
        dmg_entry(2, 0xE), // Master sword
        dmg_entry(4, 0xE), // Giant's Knife
        dmg_entry(2, 0x0), // Fire arrow
        dmg_entry(2, 0x0), // Ice arrow
        dmg_entry(2, 0x0), // Light arrow
        dmg_entry(2, 0x0), // Unk arrow 1
        dmg_entry(2, 0x0), // Unk arrow 2
        dmg_entry(2, 0x0), // Unk arrow 3
        dmg_entry(0, 0x0), // Fire magic
        dmg_entry(0, 0x0), // Ice magic
        dmg_entry(0, 0x0), // Light magic
        dmg_entry(0, 0x0), // Shield
        dmg_entry(0, 0x0), // Mirror Ray
        dmg_entry(1, 0xE), // Kokiri spin
        dmg_entry(4, 0xE), // Giant spin
        dmg_entry(2, 0xE), // Master spin
        dmg_entry(2, 0xE), // Kokiri jump
        dmg_entry(8, 0xE), // Giant jump
        dmg_entry(4, 0xE), // Master jump
        dmg_entry(0, 0x0), // Unknown 1
        dmg_entry(0, 0x0), // Unblockable
        dmg_entry(4, 0x0), // Hammer jump
        dmg_entry(0, 0x0), // Unknown 2
    ],
};

/// `D_80ADD79C`: the way each flies off at the intro's end.
pub const D_80ADD79C: [i16; 4] = [0xB000u16 as i16, 0xD000u16 as i16, 0x5000, 0x3000];
/// `D_80ADD7A4`: over each one's torch, where her flame comes back.
pub const D_80ADD7A4: [Vec3; 4] = [Vec3::new(-22.0, 337.0, -1704.0), Vec3::new(-431.0, 879.0, -3410.0), Vec3::new(549.0, 879.0, -3410.0), Vec3::new(1717.0, 515.0, -1340.0)];
/// `D_80ADD7BC`: where the intro's last laugh sounds.
pub const D_80ADD7BC: Vec3 = Vec3::new(120.0, 250.0, -1420.0);
/// `D_80ADD7C8`, `D_80ADD7D8`: the bodies and the faces.
const D_80ADD7C8: [&str; 4] = ["gPoeSistersMegBodyDL", "gPoeSistersJoelleBodyDL", "gPoeSistersBethBodyDL", "gPoeSistersAmyBodyDL"];
const D_80ADD7D8: [&str; 4] = ["gPoeSistersMegFaceDL", "gPoeSistersJoelleFaceDL", "gPoeSistersBethFaceDL", "gPoSistersAmyFaceDL"];
/// `D_80ADD7E8`: limb 11's environment colour (the alpha hers).
pub const D_80ADD7E8: [[u8; 3]; 4] = [[80, 0, 100], [80, 15, 0], [0, 70, 50], [70, 70, 0]];
/// `D_80ADD7F8`: the flame's place on limb 8.
const D_80ADD7F8: Vec3 = Vec3::new(1000.0, -1700.0, 0.0);
/// Limb 11's list, which has no name in the decomp.
const LIMB_11_DL: &str = "object_po_sisters_0024A8_DL";

/// The overlay's static: `D_80ADD784`, the intro's sisters that are there (a bit each).
#[derive(Debug, Default)]
pub struct Statics {
    pub d_80add784: i32,
}

pub fn statics(play: &mut PlayState) -> &mut Statics {
    play.overlay_static::<Statics>(ACTOR_EN_PO_SISTERS)
}

// The bakes (docs/adr/0012-actor-bakes.md).

/// `gsSPSegment(0x09)`: the setup (`ACTOR_SETUP_OPA_DL` or `gActorSetupXluDL`), which her lists call.
const SEG_SETUP: u8 = 0x09;
/// The draw's `gDPSetEnvColor`, as a dynamic colour run before the lists.
const SEG_ENV: u8 = 0x0B;
/// `en_po_field::FLAME_BAKE`'s colours and scroll.
const SEG_FLAME_COLORS: u8 = 0x0C;
const SEG_SCROLL: u8 = 0x08;

/// A sister's skeleton but limbs 8 and 11, opaque or translucent.
pub fn body_bake(sister: u8, xlu: bool) -> String {
    format!("En_Po_Sisters/{}_{}", ["meg", "joelle", "beth", "amy"][sister as usize & 3], if xlu { "xlu" } else { "opa" })
}
/// Limb 11.
pub fn limb11_bake(xlu: bool) -> &'static str {
    if xlu { "En_Po_Sisters/limb11_xlu" } else { "En_Po_Sisters/limb11_opa" }
}

/// `gPoSistersTorchDL`, a limb's list, which the pack has no mesh of by itself.
pub const TORCH_BAKE: &str = "En_Po_Sisters/torch";

/// Her bakes. The limbs' lists before the face use only the environment's alpha, so the face's
/// colour (`unk_22E`) runs before them all.
pub fn bakes() -> Vec<MeshBake> {
    let mut v = Vec::new();
    let segments = |xlu: bool| vec![(SEG_ENV, BakeSegment::DynamicColor { env: true, prim: false }), (SEG_SETUP, setup(xlu))];
    for xlu in [false, true] {
        for sister in 0..4u8 {
            let dl = |limb: u8, symbol: &str| LimbOverride { limb: limb - 1, file: OBJECT.into(), symbol: symbol.into() };
            v.push(MeshBake {
                name: body_bake(sister, xlu),
                object: OBJECT.into(),
                segments: segments(xlu),
                prelude: vec![SEG_ENV],
                // EnPoSisters_OverrideLimbDraw.
                body: BakeBody::Skeleton {
                    file: OBJECT.into(),
                    symbol: "gPoeSistersSkel".into(),
                    limbs: vec![dl(8, ""), dl(9, D_80ADD7C8[sister as usize]), dl(10, D_80ADD7D8[sister as usize]), dl(11, "")],
                },
            });
        }
        v.push(MeshBake { name: limb11_bake(xlu).into(), object: OBJECT.into(), segments: segments(xlu), prelude: vec![SEG_ENV], body: BakeBody::DLists(vec![(OBJECT.into(), LIMB_11_DL.into())]) });
    }
    v.push(MeshBake { name: TORCH_BAKE.into(), object: OBJECT.into(), segments: vec![], prelude: vec![], body: BakeBody::DLists(vec![(OBJECT.into(), "gPoSistersTorchDL".into())]) });
    v
}

/// The colours a flame's `gEffFire1DL` is drawn in: `gDPSetPrimColor(0x80, 0x80, prim, alpha)`,
/// `gDPSetEnvColor(env)`.
pub fn flame_colors(prim: [u8; 4], alpha: u8, env: [u8; 4]) -> Vec<(u32, u32)> {
    vec![(0xFA00_8080, u32::from_be_bytes([prim[0], prim[1], prim[2], alpha])), (0xFB00_0000, u32::from_be_bytes(env)), (0xDF00_0000, 0)]
}

/// A flame of `sister`'s (`gEffFire1DL`) at `m`, its scroll `scroll`.
pub fn flame_cmd(sister: usize, alpha: u8, scroll: &[(u32, u32)], m: Mat4) -> DrawCmd {
    let mut sv = SegmentValues::default();
    sv.read(SEG_SCROLL, scroll);
    sv.read(SEG_FLAME_COLORS, &flame_colors(D_80ADD6F0[sister], alpha, D_80ADD700[sister]));
    DrawCmd { mesh: MeshKey::named(keys::bake(FLAME_BAKE)), transform: m, bones: Vec::new(), params: DrawParams { segments: Some(sv), ..Default::default() } }
}

/// `actionFunc`: the decomp has no names for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Swaying on the spot.
    Func80ADA4A8,
    /// Wandering.
    Func80ADA530,
    /// Closing in on Link.
    Func80ADA6A0,
    /// Spinning up.
    Func80ADA7F0,
    /// Spinning at Link.
    Func80ADA8C0,
    /// Back from a hit on him.
    Func80ADA9E8,
    /// Hurt.
    Func80ADAAA4,
    /// Fleeing.
    Func80ADAC70,
    /// Vanishing.
    Func80ADAD54,
    /// Appearing.
    Func80ADAE6C,
    /// Dying.
    Func80ADAFC0,
    /// Her flame back to her torch.
    Func80ADB17C,
    /// Meg crying.
    Func80ADB2B8,
    /// Meg and the fakes gone.
    Func80ADB338,
    /// Meg seen: one-point 3180.
    Func80ADB4B0,
    /// Meg and the fakes parting.
    Func80ADB51C,
    /// The ring round Link.
    Func80ADB770,
    /// Joelle, Beth and Amy fading in.
    Func80ADB9F0,
    /// Joelle and Beth to their place.
    Func80ADBB6C,
    /// Waiting there for Link.
    Func80ADBBF4,
    /// The intro: the flame in the torch.
    Func80ADBC88,
    /// The flame opening.
    Func80ADBD38,
    /// The sister fading in.
    Func80ADBD8C,
    /// The flames closing on her torch.
    Func80ADBEE8,
    /// Flying off.
    Func80ADBF58,
}

impl Action {
    pub fn decomp_name(self) -> String {
        format!("{self:?}").replace("Func80AD", "func_80AD")
    }
}

/// The animations, loaded at init.
#[derive(Debug, Clone, Default)]
struct Anims {
    sway: Option<Anim>,
    float: Option<Anim>,
    attack: Option<Anim>,
    damaged: Option<Anim>,
    flee: Option<Anim>,
    appear: Option<Anim>,
    meg_cry: Option<Anim>,
}

/// `Animation_GetLastFrame`.
fn last_frame(a: &Option<Anim>) -> f32 {
    a.as_ref().map_or(0.0, |a| a.last_frame())
}

/// What she reads of Link (`GET_PLAYER(play)`).
#[derive(Debug, Clone, Copy, Default)]
struct PlayerView {
    pos: Vec3,
    yaw: i16,
    floor_height: f32,
    melee_weapon_state: i8,
    melee_weapon_animation: usize,
}

fn player_view(play: &PlayState) -> PlayerView {
    play.player
        .and_then(|h| play.actors.downcast::<Player>(h))
        .map(|p| PlayerView { pos: p.actor.world_pos, yaw: p.actor.shape_rot.y, floor_height: p.actor.floor_height, melee_weapon_state: p.melee_weapon_state, melee_weapon_animation: p.melee_weapon_animation })
        .unwrap_or_default()
}

/// What a fake reads of the real Meg (`(EnPoSisters*)this->actor.parent`).
#[derive(Debug, Clone, Copy)]
struct RealMeg {
    action: Action,
    pos: Vec3,
    yaw: i16,
    xz_dist_to_player: f32,
}

/// `Actor_WorldDistXZToPoint`.
fn dist_xz(a: Vec3, b: Vec3) -> f32 {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    (dx * dx + dz * dz).sqrt()
}

/// An `s16` angle and an `f32` added, stored back in the `s16`.
fn add_yaw(yaw: &mut i16, d: f32) {
    *yaw = to_s16(*yaw as f32 + d);
}

pub struct EnPoSisters {
    pub actor: Actor,
    pub skel: SkelAnimeStd,
    skeleton: Option<Arc<Skeleton>>,
    anims: Anims,
    pub action: Action,
    /// `actor.draw` isn't NULL (a hidden Meg's or fake's is).
    pub drawn: bool,
    /// The sister: `MEG` to `AMY`.
    pub unk_194: u8,
    /// 0 herself, 1 to 3 one of Meg's fakes.
    pub unk_195: u8,
    /// The bob's phase (32 to 1).
    pub unk_196: u8,
    /// Frames of being targeted left before she vanishes.
    pub unk_197: u8,
    /// How many flames of `unk_234` show.
    pub unk_198: u8,
    /// Flags: 1 she can be hit, 2 she faces where she goes, 4 she vanishes and comes back, 8 she
    /// floats, 0x10 walls stop her, 0x20 the flames trail from her torch, 0x40 she rolls (Meg), 0x80
    /// no torch.
    pub unk_199: u8,
    /// The action's timer.
    pub unk_19a: i16,
    /// Frames hidden left; in Meg's ring, the fakes left to hit (3), then the wait before she
    /// attacks (below 0).
    pub unk_19c: i16,
    /// Her light, the face's environment colour.
    pub unk_22e: [u8; 4],
    /// The flames.
    pub unk_234: [Vec3; 8],
    /// Meg's distance from Link.
    pub unk_294: f32,
    pub light_node: Option<LightNode>,
    /// `lightInfo`: what the node holds.
    pub light_info: LightInfo,
    pub collider: ColliderCylinder,
}

impl EnPoSisters {
    /// `EnPoSisters_Init`.
    pub fn init(mut actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        // sInitChain.
        actor.scale = Vec3::splat(0.007);
        actor.target_arrow_offset = 6000.0;
        // ActorShape_Init(0, ActorShadow_DrawCircle, 50).
        actor.shape_shadow_draw = oot_game::shadow::ShadowDraw::Circle;
        actor.shape_shadow_scale = 50.0;
        // SkelAnime_Init(&gPoeSistersSkel, &gPoeSistersSwayAnim, 12 joints).
        let mut anims = Anims::default();
        let mut skeleton = None;
        if let Some(a) = play.assets.clone() {
            let load = |n: &str| a.animation(OBJECT, n).map_err(|e| log::error!("En_Po_Sisters: {e:#}")).ok();
            anims = Anims {
                sway: load("gPoeSistersSwayAnim"),
                float: load("gPoeSistersFloatAnim"),
                attack: load("gPoeSistersAttackAnim"),
                damaged: load("gPoeSistersDamagedAnim"),
                flee: load("gPoeSistersFleeAnim"),
                appear: load("gPoeSistersAppearDisappearAnim"),
                meg_cry: load("gPoeSistersMegCryAnim"),
            };
            skeleton = a.skeleton(OBJECT, "gPoeSistersSkel").map_err(|e| log::error!("En_Po_Sisters: {e:#}")).ok();
        }
        let limbs = skeleton.as_ref().map_or(11, |s: &Arc<Skeleton>| s.limbs.len());
        let skel = SkelAnimeStd::init_flex(limbs, anims.sway.clone());
        let h = actor.home_pos;
        let light_info = LightInfo::point_glow(to_s16(h.x), to_s16(h.y), to_s16(h.z), [0, 0, 0], 0);
        let light_node = play.light_ctx.insert_light(light_info);
        actor.col_chk_info.set_info(Some(&S_DAMAGE_TABLE), &COL_CHK_INFO_INIT);
        let unk_194 = SISTER.get(actor.params) as u8;
        let unk_195 = FAKE.get(actor.params) as u8;
        let intro = INTRO.get(actor.params) != 0;
        actor.navi_enemy_id = unk_194 + NAVI_ENEMY_POE_SISTER_MEG;
        actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        let mut this = EnPoSisters {
            actor,
            skel,
            skeleton,
            anims,
            action: Action::Func80ADA4A8,
            drawn: true,
            unk_194,
            unk_195,
            unk_196: 32,
            unk_197: 20,
            unk_198: 1,
            unk_199: 0x20,
            unk_19a: 0,
            unk_19c: 0,
            unk_22e: [255, 255, 210, 255],
            unk_234: [Vec3::ZERO; 8],
            unk_294: 110.0,
            light_node,
            light_info,
            collider: ColliderCylinder::new(&CYLINDER_INIT),
        };
        if intro {
            this.func_80ada094(play);
        } else if this.unk_194 == MEG {
            if this.unk_195 == 0 {
                this.collider.base.oc_flags1 = OC1_ON | OC1_TYPE_PLAYER;
                this.func_80ad9aa8(play);
            } else {
                this.actor.flags &= !(ACTOR_FLAG_HOOKSHOT_PULLS_ACTOR | ACTOR_FLAG_CAN_ATTACH_TO_ARROW);
                this.collider.info.elem_material = ELEM_MATERIAL_UNK4;
                this.collider.info.ac_dmg_info.dmg_flags |= DMG_DEKU_NUT;
                this.collider.base.oc_flags1 = OC1_NONE;
                this.func_80ad9c24(play, false);
            }
        } else {
            this.func_80ad9d44(play);
        }
        // schema: only the switch flag stays in the params.
        this.actor.params &= 0x3F;
        Box::new(this)
    }

    /// `actor.params` (after init's `&= 0x3F`): the switch flag.
    pub fn switch_flag(&self) -> i32 {
        SWITCH_FLAG.value(self.actor.params)
    }

    /// Meg herself, for a fake.
    fn real_meg(&self, play: &PlayState) -> Option<RealMeg> {
        let m = play.actors.downcast::<EnPoSisters>(self.actor.parent?)?;
        Some(RealMeg { action: m.action, pos: m.actor.world_pos, yaw: m.actor.shape_rot.y, xz_dist_to_player: m.actor.xz_dist_to_player })
    }

    /// The actor's `lightInfo` written (`Lights_Point*SetInfo` on it).
    fn set_light(&mut self, play: &mut PlayState, info: LightInfo) {
        self.light_info = info;
        play.light_ctx.set_info(self.light_node, info);
    }

    /// `Lights_PointSetColorAndRadius(&this->lightInfo, 0, 0, 0, 0)`.
    fn light_off(&mut self, play: &mut PlayState) {
        let info = LightInfo { color: [0; 3], radius: 0, ..self.light_info };
        self.set_light(play, info);
    }

    /// `OnePointCutscene_Init(play, csId, timer, &this->actor, CAM_ID_MAIN)`.
    fn onepoint(&self, play: &mut PlayState, cs_id: i16, timer: i16) {
        let me = play.cur_actor.map(|h| play.cam_actor_of(h, &self.actor));
        play.onepoint_cutscene_init(cs_id, timer, me, CAM_ID_MAIN);
    }

    /// `collider.base` as metal (`AC_HARD`), or as flesh again.
    fn set_hard(&mut self, hard: bool) {
        if hard {
            self.collider.base.col_type = COL_MATERIAL_METAL;
            self.collider.base.ac_flags |= AC_HARD;
        } else {
            self.collider.base.col_type = COL_MATERIAL_HIT3;
            self.collider.base.ac_flags &= !AC_HARD;
        }
    }

    /// `func_80AD9240`: the flames in a turning ring round `center`, `radius` up, `radius` squared a
    /// tenth out.
    fn func_80ad9240(&mut self, radius: i32, center: Vec3) {
        let out = (radius * radius) as f32 * 0.1;
        for i in 0..self.unk_198 as usize {
            let a = (self.actor.shape_rot.y as i32 + self.unk_19a as i32 * 0x800 + i as i32 * 0x2000) as i16;
            self.unk_234[i] = Vec3::new(center.x + sin_s(a) * out, center.y + radius as f32, center.z + cos_s(a) * out);
        }
    }

    /// `func_80AD9368`: to swaying.
    fn func_80ad9368(&mut self, play: &mut PlayState) {
        morph_to_loop(&mut self.skel, &self.anims.sway, -3.0);
        self.unk_19a = play.rand.s16_offset(2, 3);
        self.action = Action::Func80ADA4A8;
        self.actor.speed_xz = 0.0;
    }

    /// `func_80AD93C4`: to wandering.
    fn func_80ad93c4(&mut self, play: &mut PlayState) {
        if self.action != Action::Func80ADA6A0 {
            morph_to_loop(&mut self.skel, &self.anims.float, -3.0);
        }
        self.unk_19a = play.rand.s16_offset(0xF, 3);
        self.unk_199 |= 7;
        self.action = Action::Func80ADA530;
    }

    /// `func_80AD943C`: to closing in.
    fn func_80ad943c(&mut self) {
        self.action = Action::Func80ADA6A0;
    }

    /// `func_80AD944C`: to spinning up, hard unless she's invisible.
    fn func_80ad944c(&mut self) {
        if self.unk_22e[3] != 0 {
            self.set_hard(true);
        }
        morph_to_loop(&mut self.skel, &self.anims.attack, -5.0);
        self.actor.speed_xz = 0.0;
        self.unk_19a = to_s16(last_frame(&self.anims.attack) * 3.0 + 3.0);
        self.unk_199 &= !2;
        self.action = Action::Func80ADA7F0;
    }

    /// `func_80AD94E0`: to spinning at Link.
    fn func_80ad94e0(&mut self) {
        self.actor.speed_xz = 5.0;
        if self.unk_194 == MEG {
            self.set_hard(true);
            morph_to_loop(&mut self.skel, &self.anims.attack, -5.0);
        }
        self.unk_19a = 5;
        self.actor.world_rot.y = self.actor.yaw_towards_player;
        self.unk_199 |= 8;
        self.action = Action::Func80ADA8C0;
    }

    /// `func_80AD9568`: she hit something: back from it.
    fn func_80ad9568(&mut self) {
        morph_to_loop(&mut self.skel, &self.anims.float, -3.0);
        self.actor.world_rot.y = self.actor.yaw_towards_player.wrapping_add(i16::MIN);
        if self.unk_194 != MEG {
            self.set_hard(false);
        }
        self.action = Action::Func80ADA9E8;
    }

    /// `func_80AD95D8`: hurt: thrown back, red for 16 frames.
    fn func_80ad95d8(&mut self, play: &PlayState) {
        morph_to_play_once(&mut self.skel, &self.anims.damaged, -3.0);
        if let Some(ac) = self.collider.base.ac.and_then(|h| play.actors.actor(h)) {
            let dmg_flags = self.collider.info.ac_hit_elem.map_or(0, |e| e.at_dmg_info.dmg_flags);
            self.actor.world_rot.y = if dmg_flags & (DMG_ARROW | DMG_SLINGSHOT) != 0 { ac.world_rot.y } else { vec3f_yaw(self.actor.world_pos, ac.world_pos).wrapping_add(i16::MIN) };
        }
        if self.unk_194 != MEG {
            self.actor.speed_xz = 10.0;
        }
        self.unk_199 &= !0xB;
        self.actor.set_color_filter(COLORFILTER_COLORFLAG_RED, 255, COLORFILTER_BUFFLAG_OPA, 16);
        self.action = Action::Func80ADAAA4;
    }

    /// `func_80AD96A4`: to fleeing.
    fn func_80ad96a4(&mut self) {
        morph_to_loop(&mut self.skel, &self.anims.flee, -3.0);
        self.actor.world_rot.y = self.actor.shape_rot.y.wrapping_add(i16::MIN);
        self.unk_19a = 5;
        self.unk_199 |= 0xB;
        self.actor.speed_xz = 5.0;
        self.action = Action::Func80ADAC70;
    }

    /// `Animation_Change(&gPoeSistersAppearDisappearAnim, 1.5f, 0, lastFrame, ANIMMODE_ONCE, -3.0f)`.
    fn change_appear(&mut self) {
        if let Some(a) = self.anims.appear.clone() {
            let last = a.last_frame();
            self.skel.change(a, 1.5, 0.0, last, ANIMMODE_ONCE, -3.0);
        }
    }

    /// `func_80AD9718`: to vanishing.
    fn func_80ad9718(&mut self, play: &mut PlayState) {
        self.change_appear();
        self.actor.speed_xz = 0.0;
        self.unk_19c = 100;
        self.actor.world_rot.y = self.actor.shape_rot.y;
        self.unk_199 &= !5;
        audio_play_actor_sfx2(play, NA_SE_EN_PO_DISAPPEAR);
        audio_play_actor_sfx2(play, NA_SE_EN_PO_LAUGH2);
        self.action = Action::Func80ADAD54;
    }

    /// `func_80AD97C8`: Meg's and the fakes' place: `unk_294` behind their facing from Link: 110,
    /// 170 as he swings (but a spin) or is off the floor; a hurt fake at Meg's distance.
    fn func_80ad97c8(&mut self, play: &PlayState) {
        let player = player_view(play);
        let dist = if self.unk_195 == 0 || self.action != Action::Func80ADAAA4 {
            if (player.melee_weapon_state == 0 || player.melee_weapon_animation >= PLAYER_MWA_SPIN_ATTACK_1H) && player.pos.y - player.floor_height < 1.0 {
                step_to_f(&mut self.unk_294, 110.0, 3.0);
            } else {
                step_to_f(&mut self.unk_294, 170.0, 10.0);
            }
            self.unk_294
        } else {
            self.real_meg(play).map_or(self.unk_294, |m| m.xz_dist_to_player)
        };
        let back = self.actor.shape_rot.y.wrapping_add(i16::MIN);
        self.actor.world_pos.x = sin_s(back) * dist + player.pos.x;
        self.actor.world_pos.z = cos_s(back) * dist + player.pos.z;
    }

    /// `func_80AD98F4`: to appearing (Meg and the fakes round Link).
    fn func_80ad98f4(&mut self, play: &mut PlayState) {
        self.change_appear();
        if self.unk_194 == MEG {
            self.unk_294 = 110.0;
            self.func_80ad97c8(play);
            self.unk_22e[3] = 0;
            self.drawn = true;
        } else {
            self.actor.world_rot.y = self.actor.shape_rot.y;
        }
        self.unk_19a = 15;
        self.actor.speed_xz = 0.0;
        audio_play_actor_sfx2(play, NA_SE_EN_PO_APPEAR);
        self.unk_199 &= !1;
        self.action = Action::Func80ADAE6C;
    }

    /// `func_80AD99D4`: to dying: one-point 3190.
    fn func_80ad99d4(&mut self, play: &mut PlayState) {
        self.unk_19a = 0;
        self.actor.speed_xz = 0.0;
        self.actor.world_pos.y += 42.0;
        self.actor.shape_y_offset = -6000.0;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.unk_199 = 0;
        self.action = Action::Func80ADAFC0;
        self.onepoint(play, 3190, 999);
    }

    /// `func_80AD9A54`: burnt away: a drop, and her flame on its way.
    fn func_80ad9a54(&mut self, play: &mut PlayState) {
        self.unk_19a = 0;
        self.actor.world_pos.y = self.unk_234[0].y;
        item_drop_collectible_random(play, Some(&self.actor), self.actor.world_pos, DROP_TABLE_8);
        self.action = Action::Func80ADB17C;
    }

    /// `func_80AD9AA8`: Meg spawning her fakes (from her init); without all three, no Meg.
    fn func_80ad9aa8(&mut self, play: &mut PlayState) {
        let pos = self.actor.world_pos;
        let fakes = [0x400, 0x800, 0xC00].map(|params| play.actor_spawn(ACTOR_EN_PO_SISTERS, pos, [0; 3], params).ok());
        if fakes.contains(&None) {
            for h in fakes.into_iter().flatten() {
                if let Some(a) = play.actors.actor_mut(h) {
                    a.kill();
                }
            }
            self.actor.kill();
        } else {
            for h in fakes.into_iter().flatten() {
                play.adopt_from_init(h);
            }
            play_loop(&mut self.skel, &self.anims.meg_cry);
            self.unk_198 = 0;
            self.unk_199 = 0xA0;
            self.action = Action::Func80ADB2B8;
        }
    }

    /// `func_80AD9C24`: Meg or a fake gone for 100 frames, with a puff (`play` not NULL in the C).
    fn func_80ad9c24(&mut self, play: &mut PlayState, puff: bool) {
        self.drawn = false;
        self.actor.flags &= !ACTOR_FLAG_ATTENTION_ENABLED;
        self.unk_19c = 100;
        self.unk_199 = 0x20;
        self.set_hard(false);
        if puff {
            let pos = self.actor.world_pos + Vec3::Y * 45.0;
            play.with_ss(|s| s.dead_db_spawn(pos, Vec3::ZERO, Vec3::ZERO, 150, 0, [255, 255, 255, 155], [150, 150, 150], 1, 9, 0));
        }
        self.light_off(play);
        self.action = Action::Func80ADB338;
    }

    /// `func_80AD9D44`: Joelle, Beth or Amy to fading in.
    fn func_80ad9d44(&mut self, play: &mut PlayState) {
        if self.unk_194 == AMY {
            play_once(&mut self.skel, &self.anims.appear);
            audio_play_actor_sfx2(play, NA_SE_EN_PO_APPEAR);
        } else if let Some(a) = self.anims.appear.clone() {
            let last = a.last_frame();
            self.skel.change(a, 0.5, 0.0, last, ANIMMODE_ONCE_INTERP, 0.0);
        }
        self.unk_22e[3] = 0;
        self.unk_199 = 0x20;
        self.action = Action::Func80ADB9F0;
    }

    /// `func_80AD9DF0`: Meg seeing Link: one-point 3180.
    fn func_80ad9df0(&mut self, play: &mut PlayState) {
        morph_to_play_once(&mut self.skel, &self.anims.appear, -5.0);
        self.unk_198 = 1;
        self.unk_199 &= !0x80;
        self.action = Action::Func80ADB4B0;
        self.onepoint(play, 3180, 156);
    }

    /// `func_80AD9E60`: Meg and the fakes to parting.
    fn func_80ad9e60(&mut self, play: &mut PlayState) {
        morph_to_loop(&mut self.skel, &self.anims.float, -3.0);
        self.unk_19a = to_s16(last_frame(&self.anims.float) * 7.0 + 7.0);
        if self.actor.parent.is_some() {
            if let Some(m) = self.real_meg(play) {
                self.actor.world_pos = m.pos;
                self.actor.shape_rot.y = m.yaw;
            }
        } else {
            self.actor.shape_rot.y = self.actor.yaw_towards_player;
            self.unk_19a += 1;
        }
        if self.unk_195 == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_PO_LAUGH2);
        }
        self.action = Action::Func80ADB51C;
    }

    /// `func_80AD9F1C`: to the ring round Link.
    fn func_80ad9f1c(&mut self) {
        morph_to_loop(&mut self.skel, &self.anims.float, -3.0);
        self.unk_22e[3] = 255;
        self.unk_19a = 300;
        self.unk_19c = 3;
        self.unk_199 |= 9;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::Func80ADB770;
    }

    /// `func_80AD9F90`: Joelle or Beth to her room's middle.
    fn func_80ad9f90(&mut self) {
        self.actor.home_pos.x = if self.unk_194 == JOELLE { -632.0 } else { 752.0 };
        self.actor.home_pos.z = -3440.0;
        play_loop(&mut self.skel, &self.anims.float);
        self.unk_199 |= 0xA;
        self.action = Action::Func80ADBB6C;
        self.actor.speed_xz = 5.0;
    }

    /// `func_80ADA028`: there, waiting for Link.
    fn func_80ada028(&mut self) {
        morph_to_loop(&mut self.skel, &self.anims.sway, -3.0);
        self.unk_22e[3] = 255;
        self.unk_199 |= 0x15;
        self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
        self.action = Action::Func80ADBBF4;
        self.actor.speed_xz = 0.0;
    }

    /// `func_80ADA094`: the intro (from init: the category goes with the actor as it's put in).
    fn func_80ada094(&mut self, play: &mut PlayState) {
        statics(play).d_80add784 = 0;
        self.unk_22e[3] = 0;
        self.unk_199 = 0x80;
        self.unk_19a = 50;
        self.unk_234[0] = self.actor.home_pos;
        self.actor.category = ACTORCAT_PROP;
        self.action = Action::Func80ADBC88;
    }

    /// `func_80ADA10C`: the flame opening in eight.
    fn func_80ada10c(&mut self) {
        self.unk_198 = self.unk_234.len() as u8;
        self.unk_234 = [self.unk_234[0]; 8];
        self.action = Action::Func80ADBD38;
    }

    /// `func_80ADA1B8`: to the sister fading in.
    fn func_80ada1b8(&mut self, play: &mut PlayState) {
        if let Some(a) = self.anims.appear.clone() {
            let last = a.last_frame();
            self.skel.change(a, 0.833, 0.0, last, ANIMMODE_ONCE_INTERP, 0.0);
        }
        self.unk_19a = if self.unk_194 == MEG || self.unk_194 == JOELLE { 40 } else { 76 };
        self.unk_198 = 0;
        statics(play).d_80add784 = 0;
        self.action = Action::Func80ADBD8C;
    }

    /// `func_80ADA25C`: the flames closing on her torch.
    fn func_80ada25c(&mut self) {
        play_loop(&mut self.skel, &self.anims.sway);
        self.unk_198 = 8;
        self.unk_19a = 32;
        self.func_80ad9240(self.unk_19a as i32, self.actor.home_pos);
        self.action = Action::Func80ADBEE8;
    }

    /// `func_80ADA2BC`: to flying off; Meg sets 0x1B.
    fn func_80ada2bc(&mut self, play: &mut PlayState) {
        morph_to_loop(&mut self.skel, &self.anims.float, -3.0);
        self.unk_198 = 0;
        self.unk_199 = 0x28;
        self.unk_19a = 90;
        self.unk_196 = 32;
        self.actor.world_rot.y = D_80ADD79C[self.unk_194 as usize];
        self.actor.home_pos.y = self.actor.world_pos.y;
        if self.unk_194 == MEG {
            play.flags.set_switch(0x1B);
        }
        audio_play_actor_sfx2(play, NA_SE_EV_FLAME_IGNITION);
        self.action = Action::Func80ADBF58;
    }

    /// `func_80ADA35C`: her height: Link's plus 5 (Meg, Amy), 832 (Joelle, Beth), her own in the
    /// intro; bobbing.
    fn func_80ada35c(&mut self, play: &mut PlayState) {
        let target_y = if self.action == Action::Func80ADBF58 {
            self.actor.home_pos.y
        } else if self.unk_194 == MEG || self.unk_194 == AMY {
            player_view(play).pos.y + 5.0
        } else {
            832.0
        };
        approach_f(&mut self.actor.world_pos.y, target_y, 0.5, 3.0);
        if self.unk_196 == 0 {
            self.unk_196 = 32;
        }
        if self.unk_196 != 0 {
            self.unk_196 -= 1;
        }
        self.actor.world_pos.y += (2.0 + 0.5 * play.rand.zero_one()) * sin_s((self.unk_196 as i32 * 0x800) as i16);
        if self.unk_22e[3] == 255 && self.action != Action::Func80ADA8C0 && self.action != Action::Func80ADA7F0 {
            let sfx = if self.action == Action::Func80ADAC70 { NA_SE_EN_PO_AWAY } else { NA_SE_EN_PO_FLY };
            self.actor.play_sfx_flagged(sfx - SFX_FLAG);
        }
    }

    /// `if (Animation_OnFrame(&this->skelAnime, 0.0f) && this->unk_19A != 0) this->unk_19A--`.
    fn count_loops(&mut self) {
        if self.skel.on_frame(0.0) && self.unk_19a != 0 {
            self.unk_19a -= 1;
        }
    }

    fn func_80ada4a8(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.count_loops();
        if self.unk_19a == 0 || self.actor.xz_dist_to_player < 200.0 {
            self.func_80ad93c4(play);
        }
    }

    fn func_80ada530(&mut self, play: &mut PlayState) {
        self.skel.update();
        step_to_f(&mut self.actor.speed_xz, 1.0, 0.2);
        self.count_loops();
        if self.actor.xz_dist_to_player < 200.0 && (self.actor.y_dist_to_player + 5.0).abs() < 30.0 {
            self.func_80ad943c();
        } else if self.unk_19a == 0 && step_to_f(&mut self.actor.speed_xz, 0.0, 0.2) {
            self.func_80ad9368(play);
        }
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 || dist_xz(self.actor.world_pos, self.actor.home_pos) > 300.0 {
            let yaw = vec3f_yaw(self.actor.world_pos, self.actor.home_pos);
            scaled_step_to_s(&mut self.actor.world_rot.y, yaw, 0x71C);
        }
    }

    fn func_80ada6a0(&mut self, play: &mut PlayState) {
        self.skel.update();
        let yaw = self.actor.yaw_towards_player;
        let temp_v0 = yaw.wrapping_sub(player_view(play).yaw);
        step_to_f(&mut self.actor.speed_xz, 2.0, 0.2);
        let target = if temp_v0 > 0x3000 {
            yaw.wrapping_add(0x3000)
        } else if temp_v0 < -0x3000 {
            yaw.wrapping_sub(0x3000)
        } else {
            yaw
        };
        scaled_step_to_s(&mut self.actor.world_rot.y, target, 0x71C);
        if self.actor.xz_dist_to_player < 160.0 && (self.actor.y_dist_to_player + 5.0).abs() < 30.0 {
            self.func_80ad944c();
        } else if self.actor.xz_dist_to_player > 240.0 {
            self.func_80ad93c4(play);
        }
    }

    fn func_80ada7f0(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.unk_19a != 0 {
            self.unk_19a -= 1;
        }
        add_yaw(&mut self.actor.shape_rot.y, 384.0 * ((self.skel.end_frame + 1.0) * 3.0 - self.unk_19a as f32));
        if self.unk_19a == 18 || self.unk_19a == 7 {
            audio_play_actor_sfx2(play, NA_SE_EN_PO_ROLL);
        }
        if self.unk_19a == 0 {
            self.func_80ad94e0();
        }
    }

    fn func_80ada8c0(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.count_loops();
        add_yaw(&mut self.actor.shape_rot.y, (384.0 * self.skel.end_frame) * 3.0);
        if self.unk_19a == 0 && (self.actor.shape_rot.y.wrapping_sub(self.actor.world_rot.y) as i32).abs() < 0x1000 {
            if self.unk_194 != MEG {
                self.set_hard(false);
                self.func_80ad93c4(play);
            } else {
                audio_play_actor_sfx2(play, NA_SE_EN_PO_LAUGH2);
                self.func_80ad9c24(play, true);
            }
        }
        if self.skel.on_frame(1.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_PO_ROLL);
        }
    }

    fn func_80ada9e8(&mut self, play: &mut PlayState) {
        self.skel.update();
        add_yaw(&mut self.actor.shape_rot.y, -((self.actor.speed_xz * 10.0) * 128.0));
        if step_to_f(&mut self.actor.speed_xz, 0.0, 0.1) {
            self.actor.world_rot.y = self.actor.shape_rot.y;
            if self.unk_194 != MEG {
                self.func_80ad93c4(play);
            } else {
                audio_play_actor_sfx2(play, NA_SE_EN_PO_LAUGH2);
                self.func_80ad9c24(play, true);
            }
        }
    }

    fn func_80adaaa4(&mut self, play: &mut PlayState) {
        if self.skel.update() && self.actor.flags & ACTOR_FLAG_ATTACHED_TO_ARROW == 0 {
            if self.actor.col_chk_info.health != 0 {
                if self.unk_194 != MEG {
                    self.func_80ad96a4();
                } else {
                    self.func_80ad9c24(play, self.unk_195 == 0);
                }
            } else {
                self.func_80ad99d4(play);
            }
        }
        if self.unk_195 != 0 {
            if let Some(m) = self.real_meg(play) {
                scaled_step_to_s(&mut self.actor.shape_rot.y, m.yaw, if self.unk_195 == 2 { 0x800 } else { 0x400 });
                self.actor.world_pos.y = m.pos.y;
            }
            self.unk_22e[3] = to_u8(((self.skel.end_frame - self.skel.cur_frame) * 255.0) / self.skel.end_frame);
            self.func_80ad97c8(play);
        } else if self.unk_194 != MEG {
            step_to_f(&mut self.actor.speed_xz, 0.0, 0.5);
        }
    }

    fn func_80adac70(&mut self, play: &mut PlayState) {
        self.skel.update();
        scaled_step_to_s(&mut self.actor.world_rot.y, self.actor.yaw_towards_player.wrapping_add(i16::MIN), 1820);
        self.count_loops();
        if self.actor.bg_check_flags & BGCHECKFLAG_WALL != 0 {
            self.actor.world_rot.y = self.actor.shape_rot.y;
            self.unk_199 |= 2;
            self.func_80ad9718(play);
        } else if self.unk_19a == 0 && 240.0 < self.actor.xz_dist_to_player {
            self.actor.world_rot.y = self.actor.shape_rot.y;
            self.func_80ad93c4(play);
        }
    }

    fn func_80adad54(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.unk_22e[3] = 0;
            self.collider.info.ac_dmg_info.dmg_flags = DMG_MAGIC_ICE | DMG_MAGIC_FIRE | DMG_DEKU_NUT;
            self.func_80ad93c4(play);
        } else {
            let end_frame = self.skel.end_frame as i32 as f32;
            self.unk_22e[3] = to_u8(((end_frame - self.skel.cur_frame) * 255.0) / end_frame);
        }
    }

    fn func_80adae6c(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.unk_22e[3] = 255;
            if self.unk_194 != MEG {
                self.unk_199 |= 1;
                self.collider.info.ac_dmg_info.dmg_flags = DMG_SWORD | DMG_ARROW | DMG_HAMMER | DMG_MAGIC_ICE | DMG_MAGIC_FIRE | DMG_HOOKSHOT | DMG_EXPLOSIVE | DMG_DEKU_STICK;
                if self.unk_19a != 0 {
                    self.unk_19a -= 1;
                }
                if self.unk_19a == 0 {
                    self.unk_197 = 20;
                    self.func_80ad93c4(play);
                }
            } else {
                self.func_80ad9f1c();
            }
        } else {
            self.unk_22e[3] = to_u8((self.skel.cur_frame * 255.0) / self.skel.end_frame);
            if self.unk_194 == MEG {
                self.func_80ad97c8(play);
            }
        }
    }

    fn func_80adafc0(&mut self, play: &mut PlayState) {
        self.unk_19a += 1;
        self.unk_198 = (self.unk_198 + 1).min(8);
        self.shift_flames();
        let a = (self.actor.shape_rot.y as i32 + self.unk_19a as i32 * 0x3000 - 0x4000) as i16;
        let r = 3000.0 * self.actor.scale.x;
        self.unk_234[0].x = sin_s(a) * r + self.actor.world_pos.x;
        self.unk_234[0].z = cos_s(a) * r + self.actor.world_pos.z;
        if self.unk_19a < 8 {
            self.unk_234[0].y = self.unk_234[1].y - 9.0;
        } else {
            self.unk_234[0].y = self.unk_234[1].y + 2.0;
            if self.unk_19a >= 16 {
                if step_to_f(&mut self.actor.scale.x, 0.0, 0.001) {
                    self.func_80ad9a54(play);
                }
                self.actor.scale.z = self.actor.scale.x;
                self.actor.scale.y = self.actor.scale.x;
            }
        }
        if self.unk_19a == 16 {
            audio_play_actor_sfx2(play, NA_SE_EN_PO_DEAD2);
        }
    }

    /// The trail: each flame shown to the one's place before it.
    fn shift_flames(&mut self) {
        for i in (1..self.unk_198 as usize).rev() {
            self.unk_234[i] = self.unk_234[i - 1];
        }
    }

    fn func_80adb17c(&mut self, play: &mut PlayState) {
        self.unk_19a += 1;
        if self.unk_19a == 64 {
            play.flags.set_switch(self.switch_flag());
            play.sfx_source_play_sfx_at_fixed_world_pos(self.actor.world_pos, 30, NA_SE_EV_FLAME_IGNITION);
            if self.unk_194 == MEG {
                play.flags.unset_switch(0x1B);
            }
            play.env_ctx.light_setting_override = LIGHT_SETTING_OVERRIDE_NONE;
            play.audio.play_sfx_centered(NA_SE_SY_CORRECT_CHIME);
            self.actor.kill();
        } else if self.unk_19a < 32 {
            self.func_80ad9240(self.unk_19a as i32, self.actor.world_pos);
        } else {
            self.func_80ad9240(64 - self.unk_19a as i32, self.actor.world_pos);
        }
        if self.unk_19a == 32 {
            self.actor.world_pos = D_80ADD7A4[self.unk_194 as usize];
        }
    }

    fn func_80adb2b8(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.actor.xz_dist_to_player < 130.0 {
            self.func_80ad9df0(play);
        }
        if self.skel.on_frame(0.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_PO_CRY);
        }
        self.actor.shape_rot.y = self.actor.yaw_towards_player;
    }

    fn func_80adb338(&mut self, play: &mut PlayState) {
        let player = player_view(play);
        if self.unk_195 == 0 {
            if dist_xz(player.pos, self.actor.home_pos) < 600.0 {
                if self.unk_19c != 0 {
                    self.unk_19c -= 1;
                }
            } else {
                self.unk_19c = 100;
            }
            if self.unk_19c == 0 {
                self.actor.shape_rot.y = ((4.0 * play.rand.zero_one()) as i32 * 0x4000 + self.actor.yaw_towards_player as i32) as i16;
                self.actor.world_pos.y = player.pos.y + 5.0;
                self.func_80ad98f4(play);
            }
        } else if let Some(m) = self.real_meg(play) {
            match m.action {
                Action::Func80ADB51C => {
                    self.drawn = true;
                    self.func_80ad9e60(play);
                }
                Action::Func80ADAE6C => {
                    self.actor.shape_rot.y = (m.yaw as i32 + self.unk_195 as i32 * 0x4000) as i16;
                    self.actor.world_pos.y = player.pos.y + 5.0;
                    self.func_80ad98f4(play);
                }
                Action::Func80ADAFC0 => self.actor.kill(),
                _ => {}
            }
        }
    }

    fn func_80adb4b0(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.func_80ad9e60(play);
        }
        self.func_80ad97c8(play);
        self.actor.world_pos.y += 1.0;
        self.actor.set_focus(40.0);
    }

    fn func_80adb51c(&mut self, play: &mut PlayState) {
        self.skel.update();
        let half = self.skel.end_frame * 0.5;
        self.unk_22e[3] = to_u8(((half - self.skel.cur_frame).abs() * 255.0) / half);
        if self.unk_19a != 0 {
            self.unk_19a -= 1;
        }
        if self.unk_19a == 0 {
            self.actor.shape_rot.y = (self.actor.shape_rot.y as i32 + 0x4000 * (play.rand.zero_one() * 4.0) as i32) as i16;
            self.actor.world_rot.y = self.actor.shape_rot.y;
            if self.unk_195 == 0 {
                play.audio.func_800f5acc(NA_BGM_MINI_BOSS);
            }
            self.func_80ad9f1c();
        } else {
            self.actor.world_pos.y += 0.1;
            if self.unk_195 != 0 {
                let (phi_v0, mut phi_a2) = match self.unk_19a {
                    91.. => (1, 64),
                    71.. => (0, 64),
                    56.. => (1, 96),
                    41.. => (0, 96),
                    _ => (1, 256),
                };
                if self.unk_195 == 2 {
                    phi_a2 *= 2;
                }
                if let Some(m) = self.real_meg(play) {
                    scaled_step_to_s(&mut self.actor.shape_rot.y, (m.yaw as i32 + (self.unk_195 as i32 * 0x4000) * phi_v0) as i16, phi_a2);
                }
            } else if self.unk_19a == 70 || self.unk_19a == 40 {
                audio_play_actor_sfx2(play, NA_SE_EN_PO_LAUGH2);
            }
        }
        self.func_80ad97c8(play);
        self.actor.set_focus(40.0);
    }

    fn func_80adb770(&mut self, play: &mut PlayState) {
        if self.unk_19a != 0 {
            self.unk_19a -= 1;
        }
        if self.unk_19c > 0 && self.unk_19a >= 16 {
            self.skel.update();
            if self.unk_195 == 0 {
                if (16 - self.unk_196 as i32).abs() < 14 {
                    let speed = (0x580 - self.unk_19c as i32 * 0x180) as f32;
                    add_yaw(&mut self.actor.shape_rot.y, speed * sin_s((self.unk_196 as i32 * 0x800) as i16).abs());
                }
                // (unk_199's 0x40, set below.)
            } else if let Some(m) = self.real_meg(play) {
                self.actor.shape_rot.y = (m.yaw as i32 + self.unk_195 as i32 * 0x4000) as i16;
            }
        }
        if self.unk_195 == 0 {
            if self.unk_19a >= 284 || (self.unk_19a < 31 && self.unk_19a >= 16) {
                self.unk_199 |= 0x40;
            } else {
                self.unk_199 &= !0x40;
            }
        }
        if dist_xz(player_view(play).pos, self.actor.home_pos) > 600.0 {
            self.unk_199 &= !0x40;
            self.func_80ad9c24(play, true);
        } else if self.unk_19a == 0 {
            if self.unk_195 == 0 {
                self.func_80ad94e0();
            } else {
                self.func_80ad9c24(play, true);
            }
        } else if self.unk_195 != 0 {
            if self.real_meg(play).is_some_and(|m| m.action == Action::Func80ADAAA4) {
                self.func_80ad95d8(play);
            }
        } else if self.unk_19c == 0 {
            self.unk_19c = -15;
        } else if self.unk_19c < 0 {
            self.unk_19c += 1;
            if self.unk_19c == 0 {
                self.func_80ad94e0();
            }
        }
        self.func_80ad97c8(play);
    }

    fn func_80adb9f0(&mut self, play: &mut PlayState) {
        if self.skel.update() {
            self.unk_22e[3] = 255;
            if self.unk_194 == AMY {
                self.actor.flags |= ACTOR_FLAG_ATTENTION_ENABLED;
                self.actor.home_pos.x = 1992.0;
                self.actor.home_pos.z = -1440.0;
                self.unk_199 |= 0x18;
                self.func_80ad93c4(play);
            } else {
                self.func_80ad9f90();
            }
        } else {
            let div = self.skel.cur_frame / self.skel.end_frame;
            self.unk_22e[3] = to_u8(255.0 * div);
        }
        if self.unk_194 != AMY && self.skel.on_frame(1.0) {
            audio_play_actor_sfx2(play, NA_SE_EN_PO_APPEAR);
        }
        self.actor.set_focus(40.0);
    }

    fn func_80adbb6c(&mut self) {
        self.skel.update();
        if dist_xz(self.actor.world_pos, self.actor.home_pos) < 10.0 {
            self.func_80ada028();
        } else {
            let yaw = vec3f_yaw(self.actor.world_pos, self.actor.home_pos);
            scaled_step_to_s(&mut self.actor.world_rot.y, yaw, 1820);
        }
    }

    fn func_80adbbf4(&mut self, play: &mut PlayState) {
        self.skel.update();
        scaled_step_to_s(&mut self.actor.world_rot.y, self.actor.yaw_towards_player, 1820);
        if self.actor.xz_dist_to_player < 240.0 && (self.actor.y_dist_to_player + 5.0).abs() < 30.0 {
            self.func_80ad93c4(play);
        }
    }

    fn func_80adbc88(&mut self, play: &mut PlayState) {
        if statics(play).d_80add784 != 0 || !play.player_in_cs_mode() {
            if self.unk_19a != 0 {
                self.unk_19a -= 1;
            }
            if self.unk_19a == 30 {
                if self.unk_194 == MEG {
                    play.onepoint_cutscene_init(3140, 999, None, CAM_ID_MAIN);
                }
                statics(play).d_80add784 = 1;
            }
            if self.unk_19a == 0 {
                self.func_80ada10c();
            }
        }
        self.actor.play_sfx_flagged(NA_SE_EV_TORCH - SFX_FLAG);
    }

    fn func_80adbd38(&mut self, play: &mut PlayState) {
        self.unk_19a += 1;
        self.func_80ad9240(self.unk_19a as i32, self.actor.home_pos);
        if self.unk_19a == 32 {
            self.func_80ada1b8(play);
        }
    }

    fn func_80adbd8c(&mut self, play: &mut PlayState) {
        self.unk_19a -= 1;
        if self.unk_19a == 0 {
            audio_play_actor_sfx2(play, NA_SE_EN_PO_APPEAR);
            self.unk_199 &= !0x80;
        }
        if self.unk_19a <= 0 {
            if self.skel.update() {
                self.unk_22e[3] = 255;
                statics(play).d_80add784 |= 1 << self.unk_194;
            } else {
                self.unk_22e[3] = to_u8((self.skel.cur_frame * 255.0) / self.skel.end_frame);
            }
        }
        if statics(play).d_80add784 == 15 {
            self.func_80ada25c();
        }
    }

    fn func_80adbee8(&mut self, play: &mut PlayState) {
        self.skel.update();
        if self.unk_19a != 0 {
            self.unk_19a -= 1;
        }
        self.func_80ad9240(self.unk_19a as i32, self.actor.home_pos);
        if self.unk_19a == 0 {
            self.func_80ada2bc(play);
        }
    }

    fn func_80adbf58(&mut self, play: &mut PlayState) {
        self.skel.update();
        self.unk_19a -= 1;
        scaled_step_to_s(&mut self.actor.shape_rot.y, self.actor.world_rot.y, 0x500);
        if self.unk_19a == 0 && self.unk_194 == MEG {
            play.env_ctx.light_setting_override = DARK_LIGHT_SETTING;
        }
        if self.unk_19a < 0 {
            step_to_f(&mut self.actor.speed_xz, 5.0, 0.2);
        }
        if self.unk_19a == -70 && self.unk_194 == JOELLE {
            play.sfx_source_play_sfx_at_fixed_world_pos(D_80ADD7BC, 40, NA_SE_EN_PO_LAUGH);
        }
        if self.unk_19a < -120 {
            self.actor.kill();
        }
    }

    /// `func_80ADC034`: 20 frames of being targeted and she vanishes; hidden, she comes back as
    /// `unk_19C` runs out.
    fn func_80adc034(&mut self, play: &mut PlayState) {
        if self.actor.is_targeted && self.unk_22e[3] == 255 {
            if self.unk_197 != 0 {
                self.unk_197 -= 1;
            }
        } else {
            self.unk_197 = 20;
        }
        if self.unk_22e[3] == 0 && self.unk_19c != 0 {
            self.unk_19c -= 1;
        }
        if !matches!(self.action, Action::Func80ADA7F0 | Action::Func80ADA8C0 | Action::Func80ADAAA4) {
            if self.unk_197 == 0 {
                self.func_80ad9718(play);
            } else if self.unk_19c == 0 && self.unk_22e[3] == 0 {
                self.func_80ad98f4(play);
            }
        }
    }

    /// `func_80ADC10C`: what hit her.
    fn func_80adc10c(&mut self, play: &mut PlayState) {
        if self.collider.base.ac_flags & AC_HIT == 0 {
            return;
        }
        self.collider.base.ac_flags &= !AC_HIT;
        let elem = self.collider.info;
        self.actor.set_drop_flag(&elem, true);
        let damage_reaction = self.actor.col_chk_info.damage_reaction;
        if self.unk_195 != 0 {
            if let Some(m) = self.actor.parent.and_then(|h| play.actors.downcast_mut::<EnPoSisters>(h)) {
                m.unk_19c -= 1;
            }
            audio_play_actor_sfx2(play, NA_SE_EN_PO_LAUGH2);
            self.func_80ad9c24(play, true);
            if play.rand.zero_one() < 0.2 {
                item_drop_collectible(play, self.actor.world_pos, ITEM00_ARROWS_SMALL);
            }
        } else if self.collider.base.col_type == COL_MATERIAL_METAL || (damage_reaction == 0 && self.actor.col_chk_info.damage == 0) {
            if self.unk_194 == MEG {
                self.actor.freeze_timer = 0;
            }
        } else if damage_reaction == 0xF {
            self.actor.world_rot.y = self.actor.shape_rot.y;
            self.unk_199 |= 2;
            self.func_80ad98f4(play);
        } else if self.unk_194 == MEG && damage_reaction == 0xE && self.action == Action::Func80ADB770 {
            if self.unk_19c == 0 {
                self.unk_19c = -45;
            }
        } else {
            if self.actor.apply_damage() != 0 {
                audio_play_actor_sfx2(play, NA_SE_EN_PO_DAMAGE);
            } else {
                enemy_start_finishing_blow(play, &self.actor);
                audio_play_actor_sfx2(play, NA_SE_EN_PO_SISTER_DEAD);
            }
            self.func_80ad95d8(play);
        }
    }

    fn run_action(&mut self, play: &mut PlayState) {
        match self.action {
            Action::Func80ADA4A8 => self.func_80ada4a8(play),
            Action::Func80ADA530 => self.func_80ada530(play),
            Action::Func80ADA6A0 => self.func_80ada6a0(play),
            Action::Func80ADA7F0 => self.func_80ada7f0(play),
            Action::Func80ADA8C0 => self.func_80ada8c0(play),
            Action::Func80ADA9E8 => self.func_80ada9e8(play),
            Action::Func80ADAAA4 => self.func_80adaaa4(play),
            Action::Func80ADAC70 => self.func_80adac70(play),
            Action::Func80ADAD54 => self.func_80adad54(play),
            Action::Func80ADAE6C => self.func_80adae6c(play),
            Action::Func80ADAFC0 => self.func_80adafc0(play),
            Action::Func80ADB17C => self.func_80adb17c(play),
            Action::Func80ADB2B8 => self.func_80adb2b8(play),
            Action::Func80ADB338 => self.func_80adb338(play),
            Action::Func80ADB4B0 => self.func_80adb4b0(play),
            Action::Func80ADB51C => self.func_80adb51c(play),
            Action::Func80ADB770 => self.func_80adb770(play),
            Action::Func80ADB9F0 => self.func_80adb9f0(play),
            Action::Func80ADBB6C => self.func_80adbb6c(),
            Action::Func80ADBBF4 => self.func_80adbbf4(play),
            Action::Func80ADBC88 => self.func_80adbc88(play),
            Action::Func80ADBD38 => self.func_80adbd38(play),
            Action::Func80ADBD8C => self.func_80adbd8c(play),
            Action::Func80ADBEE8 => self.func_80adbee8(play),
            Action::Func80ADBF58 => self.func_80adbf58(play),
        }
    }

    /// `func_80ADC55C`: `unk_22E`'s colour: reddening as she attacks, greenish as she flees,
    /// flashing while hurt, else back to (255, 255, 210).
    fn func_80adc55c(&mut self) {
        let hurt_dark = self.actor.color_filter_timer & 2 != 0;
        let up = |v: u8, max: i16| (v as i16 + 5).min(max) as u8;
        let down = |v: u8, min: i16| (v as i16 - 5).max(min) as u8;
        let c = &mut self.unk_22e;
        if self.skel.is("gPoeSistersAttackAnim") {
            c[0] = up(c[0], 255);
            c[1] = down(c[1], 50);
            c[2] = down(c[2], 0);
        } else if self.skel.is("gPoeSistersFleeAnim") {
            c[0] = up(c[0], 80);
            c[1] = up(c[1], 255);
            c[2] = up(c[2], 225);
        } else if self.skel.is("gPoeSistersDamagedAnim") {
            *c = if hurt_dark { [0, 0, 0, c[3]] } else { [80, 255, 225, c[3]] };
        } else {
            c[0] = up(c[0], 255);
            c[1] = up(c[1], 255);
            c[2] = if c[2] > 210 { down(c[2], 210) } else { up(c[2], 210) };
        }
    }

    /// The skeleton posed as `EnPoSisters_Draw` draws it: `EnPoSisters_OverrideLimbDraw` rolls the
    /// root while `unk_199` has 0x40.
    fn pose(&self, skeleton: &Skeleton, joints: &[[i16; 3]]) -> Vec<Mat4> {
        let roll = (self.unk_199 & 0x40 != 0).then(|| self.unk_19a as i32 * 0x1000 - if self.unk_19a >= 284 { 0x11C000 } else { 0xF000 });
        skeleton.pose_override(joints, |limb, _, rot| {
            if limb == 1
                && let Some(r) = roll
            {
                rot[0] = (rot[0] as i32 + r) as i16;
            }
            Mat4::IDENTITY
        })
    }

    /// Burning from the 8th frame: the burning shape in place of every limb.
    fn burning(&self) -> bool {
        self.action == Action::Func80ADAFC0 && self.unk_19a >= 8
    }

    /// `gPoSistersTorchDL` and the trail are at limb 8, its matrix with `model`.
    fn limb8(&self, bones: &[Mat4], model: Mat4) -> Mat4 {
        model * bones.get(7).copied().unwrap_or(Mat4::IDENTITY)
    }
}

impl ActorImpl for EnPoSisters {
    crate::bg_mori::actor_base!();

    /// `EnPoSisters_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if self.collider.base.at_flags & AT_HIT != 0 {
            self.collider.base.at_flags &= !AT_HIT;
            self.func_80ad9568();
        }
        self.func_80adc10c(play);
        if self.unk_199 & 4 != 0 {
            self.func_80adc034(play);
        }
        self.run_action(play);
        if self.unk_199 & 0x1F == 0 {
            return;
        }
        if self.unk_199 & 8 != 0 {
            self.func_80ada35c(play);
        }
        // Actor_MoveXZGravity.
        self.actor.move_forward();
        if self.unk_199 & 0x10 != 0 {
            self.actor.update_bg_check_info(&play.col, 20.0, 20.0, 0.0, UPDBGCHECKINFO_FLAG_0 | UPDBGCHECKINFO_FLAG_2);
        } else {
            // BgCheck_EntityRaycastDown4.
            let (y, poly) = play.col.entity_raycast_down(self.actor.world_pos + Vec3::Y * 10.0);
            self.actor.floor_height = y;
            self.actor.floor_poly = poly;
        }
        self.collider.update(&self.actor);
        if self.action == Action::Func80ADA8C0 || self.action == Action::Func80ADA7F0 {
            self.unk_198 = (self.unk_198 + 1).min(8);
        } else if self.action != Action::Func80ADAFC0 {
            self.unk_198 = (self.unk_198 as i16 - 1).max(1) as u8;
        }
        if self.action == Action::Func80ADA8C0 {
            self.actor.flags |= ACTOR_FLAG_SFX_FOR_PLAYER_BODY_HIT;
            play.collision_check_set_at(&self.actor, 0, &mut self.collider);
        }
        if self.unk_199 & 1 != 0 {
            play.collision_check_set_ac(&self.actor, 0, &mut self.collider);
        }
        if self.action != Action::Func80ADB338 {
            play.collision_check_set_oc(&self.actor, 0, &mut self.collider);
        }
        self.actor.set_focus(40.0);
        if self.action == Action::Func80ADAC70 {
            self.actor.shape_rot.y = self.actor.world_rot.y.wrapping_add(i16::MIN);
        } else if self.unk_199 & 2 != 0 {
            self.actor.shape_rot.y = self.actor.world_rot.y;
        }
    }

    /// `actor->draw != NULL`.
    fn has_draw(&self) -> bool {
        self.drawn
    }

    /// The draw's changes: `func_80ADC55C`, and `EnPoSisters_PostLimbDraw`'s at limb 8: the trail
    /// from her torch (or, as she comes in the intro, her home at it), and the light, flickering
    /// (`Rand_ZeroOne`).
    fn draw_update(&mut self, play: &mut PlayState) {
        self.func_80adc55c();
        if self.action == Action::Func80ADB2B8 {
            return;
        }
        let Some(skeleton) = self.skeleton.clone() else { return };
        let model = actor_model(&RenderState::of(&self.actor), self.actor.flags, play.game_camera.quake_offset);
        let bones = self.pose(&skeleton, &self.skel.joint_table);
        let flame = self.limb8(&bones, model).transform_point3(D_80ADD7F8);
        if self.unk_199 & 0x20 != 0 {
            self.shift_flames();
            self.unk_234[0] = flame;
        } else if self.action == Action::Func80ADBD8C {
            self.actor.home_pos = flame;
        }
        if self.unk_198 > 0 {
            let color = D_80ADD6F0[self.unk_194 as usize];
            let temp_f2 = play.rand.zero_one() * 0.3 + 0.7;
            let rgb = [0, 1, 2].map(|i| to_u8(color[i] as f32 * temp_f2));
            let p = self.unk_234[0];
            let (x, y, z) = (to_s16(p.x), to_s16(p.y + 15.0), to_s16(p.z));
            let no_glow = matches!(self.action, Action::Func80ADB17C | Action::Func80ADBD38 | Action::Func80ADBEE8);
            self.set_light(play, if no_glow { LightInfo::point_no_glow(x, y, z, rgb, 200) } else { LightInfo::point_glow(x, y, z, rgb, 200) });
        } else {
            self.light_off(play);
        }
    }

    fn render_state(&self) -> RenderState {
        let mut rs = RenderState::of(&self.actor);
        rs.joints = Some(eng_anim::anim::JointTable { rot: self.skel.joint_table.clone(), face: 0 });
        rs
    }

    /// `EnPoSisters_Draw`.
    fn draw(&self, rs: &RenderState, play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(joints), Some(skeleton)) = (&rs.joints, &self.skeleton) else { return };
        let model = actor_model(rs, self.actor.flags, play.game_camera.quake_offset);
        let bones = self.pose(skeleton, &joints.rot);
        let limb = |n: usize| model * bones.get(n - 1).copied().unwrap_or(Mat4::IDENTITY);
        let c = self.unk_22e;
        let xlu = !(c[3] == 255 || c[3] == 0);
        let env = |e: [u8; 4]| {
            let mut sv = SegmentValues::default();
            sv.env[SEG_ENV as usize] = Some(e);
            DrawParams { segments: Some(sv), ..Default::default() }
        };
        let list = if xlu { &mut out.xlu } else { &mut out.opa };
        if self.burning() {
            // EnPoSisters_PostLimbDraw: on limb 9.
            list.push(DrawCmd::new(MeshKey::named(keys::mesh(OBJECT, "gPoSistersBurnDL")), limb(9)));
        } else if c[3] != 0 {
            let hair = D_80ADD7E8[self.unk_194 as usize];
            list.push(DrawCmd { mesh: MeshKey::named(keys::bake(&body_bake(self.unk_194, xlu))), transform: model, bones: bones.clone(), params: env(c) });
            list.push(DrawCmd { mesh: MeshKey::named(keys::bake(limb11_bake(xlu))), transform: limb(11), bones: Vec::new(), params: env([hair[0], hair[1], hair[2], c[3]]) });
        }
        // unk_2F8: limb 8's matrix from this draw (EnPoSisters_PostLimbDraw writes it whenever 0x80
        // is clear: Meg crying, the one time it doesn't, has it set).
        if self.unk_199 & 0x80 == 0 {
            out.opa.push(DrawCmd::new(MeshKey::named(keys::bake(TORCH_BAKE)), self.limb8(&bones, model)));
        }
        let t = self.unk_19a as i32;
        // The alpha of all the flames, or each its own; and their scale.
        let (alpha, scale) = match self.action {
            Action::Func80ADB17C if t < 32 => (Some(((32 - t) * 255) / 32), 0.0056000003),
            Action::Func80ADB17C => (Some((t * 255 - 8160) / 32), 0.0027),
            Action::Func80ADBD38 => (Some(((32 - t) * 255) / 32), 0.0027),
            Action::Func80ADBEE8 => (Some(((32 - t) * 255) / 32), 0.0035),
            Action::Func80ADBC88 => (None, 0.0027),
            _ => (None, rs.scale.x * 0.5),
        };
        // Matrix_RotateZYX(0, (s16)(Camera_GetCamDirYaw() + 0x8000), 0).
        let facing = Mat4::from_rotation_y(binang_to_rad(play.cam_dir_yaw().wrapping_add(i16::MIN)));
        let scroll = flame_scroll(play.gameplay_frames);
        for i in 0..self.unk_198 as usize {
            // The first flame of a trail is at the torch, as this draw poses it.
            let p = if i == 0 && self.unk_199 & 0x20 != 0 { self.limb8(&bones, model).transform_point3(D_80ADD7F8) } else { self.unk_234[i] };
            let scale = if self.action == Action::Func80ADAFC0 { ((t - i as i32) as f32 * 0.025 + 0.5).clamp(0.5, 0.8) * 0.007 } else { scale };
            let alpha = alpha.unwrap_or(-(i as i32) * 31 + 248) as u8;
            out.xlu.push(flame_cmd(self.unk_194 as usize, alpha, &scroll, Mat4::from_translation(p) * facing * Mat4::from_scale(Vec3::splat(scale))));
        }
    }

    /// `EnPoSisters_Destroy`: the light out; Meg (the intro's too) ends the mini-boss music
    /// (`func_800F5B58`: nothing if it isn't on). The overlay's static goes with the last instance.
    fn destroy(&mut self, play: &mut PlayState) {
        play.light_ctx.remove_light(self.light_node.take());
        if self.unk_194 == MEG && self.unk_195 == 0 {
            play.audio.func_800f5b58();
        }
        // Actor_FreeOverlay.
        let is_sister = |h: ActorHandle| play.actors.actor(h).is_some_and(|a| a.id == ACTOR_EN_PO_SISTERS);
        if !play.actors.all().into_iter().any(is_sister) {
            play.overlay_statics.remove(&ACTOR_EN_PO_SISTERS);
        }
    }

    fn collider_mut(&mut self, id: u8) -> Option<ColliderMut<'_>> {
        (id == 0).then_some(ColliderMut::Cylinder(&mut self.collider))
    }
}
