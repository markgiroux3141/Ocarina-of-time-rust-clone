//! `En_Sda` (`ovl_En_Sda/z_en_sda.c`): a shadow of Link in his own shape, in place of the feet's two
//! ovals. Each frame's draw turns his shadow's alpha to 0 and stamps his body on a 64x64 texture, from
//! above and a little behind: a disc on each body part, then on five points along the way from each to
//! the next one up his body, and 22 more over the shield. The texture goes on a flat quad at his
//! floor's height, always the same way round, farther out the higher he is above it.
//!
//! **@bug (game)**: the alpha never comes back: with the actor gone Link has no shadow at all until his
//! next `ActorShape_Init`. The shadow shows on the frames it's drawn in, over any floor, flat at Link's
//! floor's height even on a slope.
//!
//! Placed nowhere and spawned by nothing. The whole overlay is ported, its debug registers
//! (`BREG(48)` to `(63)`, `KREG(0)`, `(78)` to `(90)`) at the 0 they have.
//!
//! **Params**: `of_parent` (the whole params): 1 the shadow of the actor's `parent`, a Player or Dark
//! Link, without the shield. Any other value: Link's. With 1 and no parent the C reads through NULL and
//! crashes; it logs here and does nothing.
//! **Flags**: none.

use eng_gfx::{DrawCmd, DrawImage, DrawParams, MeshKey, SourceImage};
use eng_math::binang_to_rad;
use glam::Vec3;
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_BOSS, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::gbi::{G_IM_FMT_I, G_IM_SIZ_8B, G_TX_CLAMP, G_TX_NOLOD, G_TX_NOMIRROR, setup_dl};
use oot_game::pack::{BakeBody, BakeSegment, MeshBake, SEGMENT_CALL, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sys_matrix::MtxF;

use crate::bg_mori::actor_base;
use crate::en_torch2::EnTorch2;
use crate::player::{BODYPART_MAX, Player};

/// `ACTOR_EN_SDA` (`actor_table.h`: 0x013A).
pub const ACTOR_EN_SDA: i16 = 0x013A;
/// The overlay's own file: the quad.
const OVERLAY: &str = "ovl_En_Sda";

/// `En_Sda_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_EN_SDA,
    name: "En_Sda",
    category: ACTORCAT_BOSS,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: "gameplay_keep",
    schema: &SCHEMA,
};

/// The whole params: whose shadow.
pub const OF_PARENT: Field = Field::whole("of_parent", Kind::Named(&[(0, "Link's"), (1, "its parent's")]), "whose shadow (any other value: Link's)");

/// En_Sda's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[OF_PARENT], flags: &[], todo: false, objects: &[], texts: &[] };

/// The texture's side (`GRAPH_ALLOC(gfxCtx, 0x1000)`).
pub const SHADOW_SIZE: usize = 0x40;
pub type ShadowTex = [u8; SHADOW_SIZE * SHADOW_SIZE];

/// The discs, a row's half width each: `D_80AFA0DC`, `D_80AFA0E8` (its first seven), `D_80AFA108`.
/// (`D_80AFA0F8` and `D_80AFA120` are for kinds no body part has.)
const DISC_6: [i16; 6] = [1, 2, 3, 3, 2, 1];
const DISC_7: [i16; 7] = [2, 3, 4, 4, 4, 3, 2];
const DISC_12: [i16; 12] = [2, 4, 5, 5, 6, 6, 6, 6, 5, 5, 4, 2];
/// `D_80AFA13C`: the part each one's discs go towards (-1: none).
const NEXT_PART: [i16; 16] = [1, -1, 1, 1, 3, 4, 1, 6, 7, 2, 9, 10, 2, 12, 13, 0];
/// `D_80AFA15C`: each one's disc.
const PART_KINDS: [u8; 16] = [2, 2, 2, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 3];
/// `D_80AFA16C`: Link's `bodyPartsPos` to the overlay's own (-1: left out).
const PART_OF: [i8; BODYPART_MAX] = [2, 9, 10, 11, 12, 13, 14, 0, 15, -1, 3, 4, 5, 6, 7, 8, -1, 1];
/// `D_80AFA180`: the shield's points.
const SHIELD: [[f32; 3]; 22] = [
    [-1.0, 2.0, -0.2],
    [0.0, 2.0, -0.5],
    [1.0, 2.0, -0.2],
    [-2.0, 1.0, -0.5],
    [-1.0, 1.0, -0.2],
    [0.0, 1.0, -0.2],
    [1.0, 1.0, -0.2],
    [2.0, 1.0, -0.5],
    [-2.0, 0.0, -0.5],
    [-1.0, 0.0, -0.2],
    [0.0, 0.0, 0.0],
    [1.0, 0.0, -0.2],
    [2.0, 0.0, -0.5],
    [-2.0, -1.0, -0.5],
    [-1.0, -1.0, -0.2],
    [0.0, -1.0, -0.1],
    [1.0, -1.0, -0.2],
    [2.0, -1.0, -0.5],
    [-1.0, -2.0, -0.2],
    [0.0, -2.0, -0.2],
    [1.0, -2.0, -0.2],
    [0.0, -3.0, -0.5],
];

const BAKE: &str = "En_Sda/shadow";
/// The texture's segment (the draw's `gDPLoadTextureBlock` of the frame's own buffer).
const SEG_TEX: u8 = 0x08;
const SEG_SETUP: u8 = 0x0D;
const SEG_LOAD: u8 = 0x0C;

/// `func_80AF9C70`'s commands: `Gfx_SetupDL_44Xlu`, prim (0, 0, 0, 50), env 0, the texture, the quad.
pub fn bakes() -> Vec<MeshBake> {
    let mut setup = setup_dl::setup_dl_44();
    setup.prim_color([0, 0, 0, 50]);
    setup.env_color([0; 4]);
    setup.end();
    let mut load = oot_game::gbi::Dl::default();
    let size = SHADOW_SIZE as u32;
    let clamp = G_TX_NOMIRROR | G_TX_CLAMP;
    load.load_texture_block((SEG_TEX as u32) << 24, G_IM_FMT_I, G_IM_SIZ_8B, size, size, 0, clamp, clamp, 6, 6, G_TX_NOLOD, G_TX_NOLOD);
    load.end();
    vec![MeshBake {
        name: BAKE.into(),
        object: "gameplay_keep".into(),
        segments: vec![(SEG_TEX, BakeSegment::Bytes(vec![0; SHADOW_SIZE * SHADOW_SIZE])), (SEG_SETUP, BakeSegment::Commands(setup.0)), (SEG_LOAD, BakeSegment::Commands(load.0))],
        prelude: vec![SEG_SETUP],
        body: BakeBody::DLists(vec![(OVERLAY.into(), "D_80AFA3D8".into()), (SEGMENT_CALL.into(), format!("{SEG_LOAD:x}")), (OVERLAY.into(), "D_80AFA3F8".into())]),
    }]
}

/// One disc at `(x, y)` (`y` the texture's row times 64), `right` its rows' ends short of their half width.
fn stamp(tex: &mut ShadowTex, at: Vec3, disc: &[i16], right: i16) {
    let x = (at.x + 32.0) as i32 as i16;
    let y = ((at.y as i32 as i16 as i32) << 6) as i16;
    let mut row = -(disc.len() as i16 / 2) * 0x40;
    for &half in disc {
        for dx in -half..half - right {
            let (tx, ty) = (x.wrapping_add(dx), y.wrapping_add(row));
            if (0..0x40).contains(&tx) && (0..0x1000).contains(&ty) {
                tex[(tx + ty) as usize] = 255;
            }
        }
        row += 0x40;
    }
}

/// `func_80AF8F60`: the parts' discs, `t` of the way to each one's next (at 0 every part's own).
fn stamp_parts(tex: &mut ShadowTex, mtx: &MtxF, parts: &[Vec3; 16], pos: Vec3, t: f32) {
    for i in 0..16 {
        let next = NEXT_PART[i];
        if t != 0.0 && next < 0 {
            continue;
        }
        let at = if t > 0.0 { parts[i] + (parts[next as usize] - parts[i]) * t } else { parts[i] };
        let mut d = at - pos;
        d.y = d.y + 76.0 + 30.0 - 105.0 + 15.0;
        let d = mtx.mult_vec3f(d);
        match PART_KINDS[i] {
            2 => stamp(tex, d, &DISC_12, 0),
            0 => stamp(tex, d, &DISC_7, 1),
            _ => stamp(tex, d, &DISC_6, 1),
        }
    }
}

/// `func_80AF95C4`: the texture, from `bodyPartsPos`, the shield's matrix (`None`: params 1) and the
/// one's place.
pub fn shadow_texture(body_parts: &[Vec3; BODYPART_MAX], shield_mf: Option<&MtxF>, pos: Vec3) -> Box<ShadowTex> {
    let mut tex = Box::new([0u8; SHADOW_SIZE * SHADOW_SIZE]);
    let mut down = MtxF::IDENTITY;
    down.rotate_x(70.0 / 100.0);
    let mut parts = [Vec3::ZERO; 16];
    for (p, &k) in body_parts.iter().zip(&PART_OF) {
        if k >= 0 {
            parts[k as usize] = *p;
        }
    }
    // The hat's end, a little longer and turned upwards.
    parts[0].y += 3.0;
    parts[15].x = parts[0].x + (parts[15].x - parts[0].x) * 1.2;
    parts[15].y = parts[0].y + (parts[15].y - parts[0].y) * -1.2;
    parts[15].z = parts[0].z + (parts[15].z - parts[0].z) * 1.2;
    for i in 0..6 {
        stamp_parts(&mut tex, &down, &parts, pos, i as f32 / 5.0);
    }
    if let Some(mf) = shield_mf {
        let [x, y, _] = mf.to_yxz_rot_s(false);
        let origin = mf.mult_vec3f(Vec3::ZERO);
        let mut m = MtxF::IDENTITY;
        m.rotate_y(binang_to_rad(y.wrapping_add(0x8000u16 as i16)));
        m.rotate_x(binang_to_rad(x.wrapping_neg()));
        for p in SHIELD {
            let mut d = m.mult_vec3f(p.into()) * 4.0 + origin - pos;
            d.y += 16.0;
            // (The C's outer loop over `j` shares it with the rows' and runs once.)
            stamp(&mut tex, down.mult_vec3f(d), &DISC_7, 1);
        }
    }
    tex
}

pub struct EnSda {
    pub actor: Actor,
    /// The last draw's texture, and the place and the floor it was drawn at.
    shadow_image: Option<DrawImage>,
    shadow_at: [f32; 4],
}

impl EnSda {
    /// `EnSda_Init`: nothing.
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        Box::new(EnSda { actor, shadow_image: None, shadow_at: [0.0; 4] })
    }

    /// Whose shadow it is: `f` with the Player struct.
    fn with_owner<R>(&self, play: &mut PlayState, f: impl FnOnce(&mut Player) -> R) -> Option<R> {
        let of_parent = OF_PARENT.get(self.actor.params) == 1;
        let owner = if of_parent { self.actor.parent } else { play.player };
        let r = match owner {
            Some(h) if play.actors.downcast::<EnTorch2>(h).is_some() => play.actors.downcast_mut::<EnTorch2>(h).map(|t| f(&mut t.player)),
            Some(h) => play.actors.downcast_mut::<Player>(h).map(f),
            None => None,
        };
        if of_parent && r.is_none() {
            log::warn!("En_Sda: params 1 with no Player for a parent (the game crashes)");
        }
        r
    }
}

impl ActorImpl for EnSda {
    actor_base!();

    /// `EnSda_Update`.
    fn update(&mut self, play: &mut PlayState) {
        if let Some(pos) = self.with_owner(play, |p| p.actor.world_pos) {
            self.actor.world_pos = pos;
        }
    }

    /// `EnSda_Draw`'s work: the owner's shadow put out, the texture.
    fn draw_update(&mut self, play: &mut PlayState) {
        let shield = OF_PARENT.get(self.actor.params) != 1;
        let drawn = self.with_owner(play, |p| {
            p.actor.shape_shadow_alpha = 0;
            let mf = shield.then(|| MtxF::from_mat4(p.shield_mf));
            let pos = p.actor.world_pos;
            (shadow_texture(&p.body_parts_pos, mf.as_ref(), pos), [pos.x, pos.y, pos.z, p.actor.floor_height])
        });
        if let Some((tex, at)) = drawn {
            self.shadow_image = Some(DrawImage { width: SHADOW_SIZE as u32, height: SHADOW_SIZE as u32, rgba: tex.iter().flat_map(|&i| [i; 4]).collect::<Vec<u8>>().into() });
            self.shadow_at = at;
        }
    }

    fn render_state(&self) -> RenderState {
        RenderState { values: self.shadow_at.to_vec(), ..RenderState::of(&self.actor) }
    }

    /// `func_80AF9C70`.
    fn draw(&self, rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (Some(image), &[x, y, z, floor]) = (&self.shadow_image, &rs.values[..]) else { return };
        let mut m = MtxF::set_translate(x, floor, z);
        m.translate(2.0, 0.0, ((y - floor) * -5.0 / 10.0) - 20.0);
        m.scale(-250.0 / 1000.0 + 0.6, 1.0, -250.0 / 1000.0 + 0.6);
        let texture_images = vec![SourceImage { source: (SEG_TEX as u32) << 24, image: image.clone() }];
        out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE)), transform: m.to_mat4(), bones: Vec::new(), params: DrawParams { texture_images, ..Default::default() } });
    }
}
