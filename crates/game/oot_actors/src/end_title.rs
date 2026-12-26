//! `End_Title` (`ovl_End_Title/z_end_title.c`): the credits' last words, over everything (`OVERLAY_DISP`).
//!
//! - **1, the Temple of Time** (its layer 5, `gTempleOfTimeCreditsCs`; `EndTitle_DrawNintendoLogo`):
//!   "presented by Nintendo", in black, fading in from the script's frame 1101 (3 a frame).
//! - **Any other, the courtyard** (its layer 4, 0xFFFF, `gZeldasCourtyardTheEndCs`;
//!   `EndTitle_DrawFull`): the Triforce on Link's left hand, and "The Legend of Zelda" (from frame 811),
//!   "Ocarina of Time" (851) and "The End" (891), black edged with orange, to about four fifths.
//!
//! The alphas step as it's drawn. The whole overlay is ported (the 60 Hz constants: this ROM's a GameCube
//! one).
//!
//! Params: `params` whole: 1, or any other, as above.
//! Flags: none.

use eng_gfx::{DrawCmd, DrawParams, MeshKey};
use glam::{Mat4, Vec3};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_ITEMACTION, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Kind};
use oot_game::gbi::{Dl, G_IM_FMT_IA, G_IM_SIZ_8B, G_TX_WRAP, ac, cc_ab, cc_c, cc_d, setup_dl};
use oot_game::pack::{BakeBody, MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::sprite::{Load, Quad, Sprite, SpriteBake, TexSrc};

use crate::bg_mori::actor_base;
use crate::player::Player;

/// `ACTOR_END_TITLE` (`actor_table.h`: 0x017F).
pub const ACTOR_END_TITLE: i16 = 0x017F;
const OVERLAY: &str = "ovl_End_Title";

/// `End_Title_Profile`.
pub const PROFILE: ActorProfile = ActorProfile {
    id: ACTOR_END_TITLE,
    name: "End_Title",
    category: ACTORCAT_ITEMACTION,
    flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED,
    object: "gameplay_keep",
    schema: &SCHEMA,
};

/// `EndTitle_Init`.
pub const TYPE: Field = Field::whole("params", Kind::Named(&[(-1, "the courtyard: \"The End\", the game's name and the Triforce"), (1, "the Temple of Time: \"presented by Nintendo\"")]), "which words; any but 1 is as -1");

/// End_Title's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema { fields: &[TYPE], flags: &[], todo: false, objects: &[], texts: &[] };

/// A picture: its texture, and the rectangle it's drawn in (left, top, right, bottom).
type Picture = (&'static str, [u32; 4]);
/// `EndTitle_DrawFull`'s, in its order: "The End", "The Legend of Zelda", "Ocarina of Time".
const FULL: [Picture; 3] = [("sTheEndTex", [120, 90, 200, 113]), ("sTheLegendOfZeldaTex", [100, 160, 220, 183]), ("sOcarinaOfTimeTex", [104, 177, 216, 192])];
/// `sPresentedByNintendoDL`'s.
const NINTENDO: [Picture; 3] = [("sNintendoLeftTex", [97, 90, 160, 137]), ("sNintendoRightTex", [160, 90, 223, 137]), ("sPresentedByTex", [113, 80, 208, 95])];
/// The textures' sizes (`ovl_End_Title.xml`).
const SIZES: [(&str, u32, u32); 6] =
    [("sTheEndTex", 80, 24), ("sTheLegendOfZeldaTex", 120, 24), ("sOcarinaOfTimeTex", 112, 16), ("sNintendoLeftTex", 64, 48), ("sNintendoRightTex", 64, 48), ("sPresentedByTex", 96, 16)];
/// Their `gDPSetEnvColor`s.
const FULL_ENV: [u8; 4] = [255, 120, 30, 0];
const NINTENDO_ENV: [u8; 4] = [200, 230, 225, 255];

/// `sTriforceDL`.
pub const BAKE_TRIFORCE: &str = "End_Title/triforce";

fn bake_name(tex: &str) -> String {
    format!("End_Title/{tex}")
}

/// `Gfx_SetupDL_64`, `G_RM_PASS`, `G_RM_XLU_SURF2`, then `PRIMITIVE, ENVIRONMENT, TEXEL0, ENVIRONMENT,
/// TEXEL0, 0, PRIMITIVE, 0` and the pass (`sPresentedByNintendoDL`'s own are the same).
fn setup() -> Dl {
    let mut d = setup_dl::setup_dl_64();
    // (The setup turns gSPTexture off, which a texture rectangle ignores; the bake's quad doesn't.)
    d.texture_on(true);
    d.render_mode(0x0C08_0000, 0x0010_4240);
    let c0 = [cc_ab::PRIMITIVE, cc_ab::ENVIRONMENT, cc_c::TEXEL0, cc_d::ENVIRONMENT, ac::TEXEL0, ac::ZERO, ac::PRIMITIVE, ac::ZERO];
    let c1 = [cc_ab::ZERO, cc_ab::ZERO, cc_c::ZERO, cc_d::COMBINED, ac::ZERO, ac::ZERO, ac::ZERO, ac::COMBINED];
    d.combine_lerp(c0, c1);
    d
}

pub fn bakes() -> Vec<MeshBake> {
    let mut v = vec![MeshBake { name: BAKE_TRIFORCE.into(), object: OVERLAY.into(), segments: Vec::new(), prelude: Vec::new(), body: BakeBody::DLists(vec![(OVERLAY.into(), "sTriforceDL".into())]) }];
    for (tex, rect) in FULL.into_iter().chain(NINTENDO) {
        let (_, w, h) = SIZES.into_iter().find(|s| s.0 == tex).expect("a texture of the overlay");
        v.push(
            SpriteBake {
                name: bake_name(tex),
                tex: TexSrc::Symbol { file: OVERLAY.into(), symbol: tex.into() },
                load: Load::new(G_IM_FMT_IA, G_IM_SIZ_8B, w, h, G_TX_WRAP),
                setup: setup(),
                prim: true,
                env: true,
                // A texel a pixel: the rectangles leave the last row (and the logo's last column) out.
                quad: Quad::Rect { s: rect[2] - rect[0], t: rect[3] - rect[1] },
            }
            .mesh_bake(),
        );
    }
    v
}

pub struct EndTitle {
    pub actor: Actor,
    pub end_alpha: u8,
    pub tloz_alpha: u8,
    pub oot_alpha: u8,
    /// `player->mf_9E0` as this frame drew him.
    player_mf: Mat4,
}

impl EndTitle {
    /// `EndTitle_Init`.
    pub fn init(actor: Actor, _play: &mut PlayState) -> Box<dyn ActorImpl> {
        Box::new(EndTitle { actor, end_alpha: 0, tloz_alpha: 0, oot_alpha: 0, player_mf: Mat4::IDENTITY })
    }

    fn is_nintendo(&self) -> bool {
        TYPE.get(self.actor.params) == 1
    }
}

impl ActorImpl for EndTitle {
    actor_base!();

    /// `EndTitle_Update`: nothing.
    fn update(&mut self, _play: &mut PlayState) {}

    /// The draws' own steps.
    fn draw_update(&mut self, play: &mut PlayState) {
        let frame = play.cs_ctx.frames;
        if self.is_nintendo() {
            if frame > 1100 && self.end_alpha < 255 {
                self.end_alpha += 3;
            }
            return;
        }
        if let Some(p) = play.player.and_then(|h| play.actors.downcast::<Player>(h)) {
            self.player_mf = p.mf_9e0;
        }
        for (alpha, from, step) in [(&mut self.end_alpha, 890, 7), (&mut self.tloz_alpha, 810, 15), (&mut self.oot_alpha, 850, 15)] {
            if frame > from && *alpha < 200 {
                *alpha += step;
            }
        }
    }

    /// `EndTitle_DrawFull`, `EndTitle_DrawNintendoLogo`.
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let (pictures, env, alphas) = if self.is_nintendo() {
            (NINTENDO, NINTENDO_ENV, [self.end_alpha; 3])
        } else {
            let m = self.player_mf * Mat4::from_translation(Vec3::new(0.0, 150.0, 170.0)) * Mat4::from_scale(Vec3::splat(0.13)) * Mat4::from_rotation_x(0xBB8 as f32 * (std::f32::consts::PI / 0x8000 as f32));
            out.xlu.push(DrawCmd { mesh: MeshKey::named(keys::bake(BAKE_TRIFORCE)), transform: m, bones: Vec::new(), params: DrawParams::default() });
            (FULL, FULL_ENV, [self.end_alpha, self.tloz_alpha, self.oot_alpha])
        };
        for ((tex, r), alpha) in pictures.into_iter().zip(alphas) {
            if alpha != 0 {
                let [x0, y0, x1, y1] = r.map(|v| v as f32);
                out.overlay_2d.push(Sprite::rect(bake_name(tex), x0, y0, x1, y1, Some([0, 0, 0, alpha]), Some(env)).draw_cmd());
            }
        }
    }
}
