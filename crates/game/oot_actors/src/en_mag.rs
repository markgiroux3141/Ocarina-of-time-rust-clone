//! `En_Mag` (`ovl_En_Mag/z_en_mag.c`): the title screen's manager and its logo.
//!
//! Hyrule Field's title layer (`CS_INDEX_3`) places it. The title cutscene's flag 3 fades the logo
//! in: the flames behind it, then the shield and the name, the copyright line, and "PRESS START"
//! blinking under them; its flag 4 fades it all out before the demo that follows. Start, A or B
//! during the fade puts the whole logo up at once; once it has been up for 20 frames, they ask for
//! the file select (`gameMode` `GAMEMODE_FILE_SELECT`, a fade to black) and fade the logo out.
//!
//! Drawn in `OVERLAY_DISP`: over the scene, its fades and the letterbox. The shield is point
//! sampled (`Gfx_SetupDL_56Ptr`), six rows a rectangle, as the C draws it.
//!
//! Ported whole for this ROM (`PLATFORM_GC`, `OOT_PAL`, not `OOT_MQ`). Not ported: "NO
//! CONTROLLER" (`fileNum` 0xFEDC: the port always has one).
//!
//! The original's: Hyrule Field's title layer, 0x0000.
//!
//! Params: unused.
//! Flags: reads the cutscene's flags 3 (fade in) and 4 (fade out).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use eng_input::pad::{BTN_A, BTN_B, BTN_START};
use oot_game::actor::{ACTOR_FLAG_DRAW_CULLING_DISABLED, ACTOR_FLAG_UPDATE_CULLING_DISABLED, Actor};
use oot_game::actor_ctx::{ACTORCAT_PROP, ActorImpl, ActorProfile};
use oot_game::actor_schema::{ActorSchema, Field, Flag, FlagUse, Kind};
use oot_game::audio::sfx::NA_SE_SY_PIECE_OF_HEART;
use oot_game::gbi::{Dl, G_IM_FMT_I, G_IM_FMT_IA, G_IM_FMT_RGBA, G_IM_SIZ_4B, G_IM_SIZ_8B, G_IM_SIZ_32B, G_TX_CLAMP, G_TX_WRAP, ac, cc_ab, cc_c, cc_d, setup_dl};
use oot_game::pack::{MeshBake, keys};
use oot_game::play::{DrawOut, PlayState, RenderState, ViewInfo};
use oot_game::save::GAMEMODE_FILE_SELECT;
use oot_game::sprite::{Load, Quad, SEG_COLOR, SEG_TILE, Sprite, SpriteBake, TexSrc, Tile1, rect_transform};
use oot_game::transition::{TRANS_TRIGGER_START, TRANS_TYPE_FADE_BLACK};

use crate::bg_mori::actor_base;

/// `ACTOR_EN_MAG` (`actor_table.h`: 0x0171).
pub const ACTOR_EN_MAG: i16 = 0x0171;
const OBJECT: &str = "object_mag";

/// `En_Mag_Profile`.
pub const PROFILE: ActorProfile =
    ActorProfile { id: ACTOR_EN_MAG, name: "En_Mag", category: ACTORCAT_PROP, flags: ACTOR_FLAG_UPDATE_CULLING_DISABLED | ACTOR_FLAG_DRAW_CULLING_DISABLED, object: OBJECT, schema: &SCHEMA };

/// The placement's 0x0000: never read.
pub const UNUSED: Field = Field::whole("params", Kind::Unused, "never read");

/// En_Mag's configuration (docs/adr/0066-the-actor-schema.md).
pub const SCHEMA: ActorSchema = ActorSchema {
    fields: &[UNUSED],
    flags: &[
        FlagUse::new(Flag::Other("CutsceneFlags_Get(play, 3)")).reads().note("the title cutscene fades the logo in"),
        FlagUse::new(Flag::Other("CutsceneFlags_Get(play, 4)")).reads().note("the title cutscene fades the logo out"),
    ],
    todo: false,
    objects: &[],
    texts: &[],
};

/// `EnMagGlobalState` (`z_en_mag.h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MagState {
    Initial,
    FadeIn,
    Display,
    FadeOut,
    PostDisplay,
}

// The registers `EnMag_Init` sets, constant from there on.
/// `YREG(1)`: the font's scale, in hundredths.
const FONT_SCALE: i16 = 63;
/// `YREG(4)` to `YREG(6)`: "PRESS START"'s colour.
const PRESS_START_COLOR: [u8; 3] = [255, 30, 30];
/// `YREG(7)` to `YREG(10)`: its x, a letter's advance, the space's, and its y over 171.
const PRESS_START_X: i16 = 119;
const PRESS_START_ADVANCE: i16 = 7;
const PRESS_START_SPACE: i16 = 5;
const PRESS_START_Y: i16 = 3;
/// `VREG(5)`, `VREG(6)`: the logo's and the subtitle's fade-in steps.
const MAIN_ALPHA_STEP: f32 = 6.0;
const SUB_ALPHA_STEP: f32 = 2.0;

/// `pressStartFontIndices`: the ordered font's letters (its order is `FILENAME_UPPERCASE`'s).
const PRESS_START: &[u8; 10] = b"PRESSSTART";
/// `effectMaskTextures`.
const EFFECT_MASKS: [&str; 9] = [
    "gTitleEffectMask00Tex",
    "gTitleEffectMask01Tex",
    "gTitleEffectMask02Tex",
    "gTitleEffectMask10Tex",
    "gTitleEffectMask11Tex",
    "gTitleEffectMask12Tex",
    "gTitleEffectMask20Tex",
    "gTitleEffectMask21Tex",
    "gTitleEffectMask22Tex",
];

/// `EnMag`.
#[derive(Debug, Clone)]
pub struct EnMag {
    pub actor: Actor,
    pub effect_scroll: i16,
    pub effect_prim_color: [f32; 3],
    pub effect_env_color: [f32; 3],
    pub effect_prim_lod_frac: f32,
    pub effect_alpha: f32,
    pub main_alpha: f32,
    pub sub_alpha: f32,
    pub copyright_alpha: f32,
    pub copyright_alpha_step: i16,
    pub fade_out_alpha_step: i16,
    pub effect_fade_in_timer: i16,
    pub effect_fade_in_state: i16,
    pub global_state: MagState,
    /// `sDelayTimer`: how long the logo stands before Start asks for the file select. (A static
    /// of the overlay, as the next three: each title loads it anew.)
    pub delay_timer: i16,
    /// `EnMag_DrawInner`'s `textAlpha`, `textFadeDirection` and `textFadeTimer`: "PRESS START"'s
    /// blink.
    pub text_alpha: i16,
    pub text_fade_direction: i16,
    pub text_fade_timer: i16,
}

/// The colours the whole flame has (`!OOT_MQ`): the prim colour, and the env's red and green (its
/// blue stays 0).
const EFFECT_PRIM: [f32; 3] = [255.0, 255.0, 170.0];
const EFFECT_ENV: [f32; 2] = [255.0, 100.0];

impl EnMag {
    /// `EnMag_Init`.
    pub fn init(actor: Actor, play: &mut PlayState) -> Box<dyn ActorImpl> {
        let mut this = EnMag {
            actor,
            effect_scroll: 0,
            effect_prim_color: [0.0, 100.0, 170.0],
            effect_env_color: [0.0, 100.0, 0.0],
            effect_prim_lod_frac: 0.0,
            effect_alpha: 0.0,
            main_alpha: 0.0,
            sub_alpha: 0.0,
            copyright_alpha: 0.0,
            copyright_alpha_step: 6,
            fade_out_alpha_step: 10,
            effect_fade_in_timer: 40,
            effect_fade_in_state: 0,
            global_state: MagState::Initial,
            delay_timer: 0,
            text_alpha: 0,
            text_fade_direction: 0,
            text_fade_timer: 0,
        };
        // A demo left by a button (Cutscene's terminator): the logo is up at once.
        if play.save.force_rising_button_alphas != 0 {
            play.save.force_rising_button_alphas = 0;
            this.display_at_once(play);
        }
        Box::new(this)
    }

    /// The whole logo up (`EnMag_Init`'s and `EnMag_Update`'s shared block).
    fn display_at_once(&mut self, play: &mut PlayState) {
        self.main_alpha = 210.0;
        self.sub_alpha = 255.0;
        self.copyright_alpha = 255.0;
        self.effect_prim_lod_frac = 128.0;
        self.effect_alpha = 255.0;
        self.effect_prim_color = EFFECT_PRIM;
        self.effect_env_color[0] = EFFECT_ENV[0];
        self.effect_env_color[1] = EFFECT_ENV[1];
        self.global_state = MagState::Display;
        self.delay_timer = 20;
        play.save.trans_fade_duration = 1;
        play.save.trans_wipe_speed = 255;
    }

    /// `EnMag_Update`'s `MAG_STATE_FADE_IN`.
    fn fade_in(&mut self) {
        if self.effect_fade_in_state == 0 {
            self.effect_alpha += 6.375;
            self.effect_prim_lod_frac += 0.8;
            self.effect_prim_color[0] += 6.375;
            self.effect_prim_color[1] += 3.875;
            self.effect_prim_color[2] += 2.125;
            self.effect_env_color[0] += 6.375;
            self.effect_env_color[1] += 3.875;
            self.effect_fade_in_timer -= 1;
            if self.effect_fade_in_timer == 0 {
                self.effect_prim_lod_frac = 32.0;
                self.effect_alpha = 255.0;
                self.effect_prim_color = [255.0; 3];
                self.effect_env_color[0] = 255.0;
                self.effect_env_color[1] = 255.0;
                self.effect_fade_in_timer = 40;
                self.effect_fade_in_state = 1;
            }
        } else if self.effect_fade_in_state == 1 {
            self.effect_prim_color[2] -= 2.125;
            self.effect_env_color[1] -= 3.875;
            self.effect_prim_lod_frac += 2.4;
            self.effect_fade_in_timer -= 1;
            if self.effect_fade_in_timer == 0 {
                self.effect_prim_lod_frac = 128.0;
                self.effect_prim_color[2] = 170.0;
                self.effect_env_color[1] = 100.0;
                self.effect_fade_in_timer = 32;
                self.effect_fade_in_state = 2;
            }
        }
        if self.effect_alpha > 160.0 {
            self.main_alpha = (self.main_alpha + MAIN_ALPHA_STEP).min(210.0);
            if self.main_alpha >= 210.0 {
                self.sub_alpha = (self.sub_alpha + SUB_ALPHA_STEP).min(255.0);
                if self.sub_alpha >= 200.0 {
                    self.copyright_alpha += self.copyright_alpha_step as f32;
                    if self.copyright_alpha >= 255.0 {
                        self.copyright_alpha = 255.0;
                        self.global_state = MagState::Display;
                        self.delay_timer = 20;
                    }
                }
            }
        }
    }

    /// `EnMag_Update`'s `MAG_STATE_FADE_OUT`.
    fn fade_out(&mut self) {
        let step = self.fade_out_alpha_step as f32;
        self.effect_alpha = (self.effect_alpha - step).max(0.0);
        self.main_alpha = (self.main_alpha - step).max(0.0);
        self.sub_alpha = (self.sub_alpha - step).max(0.0);
        self.copyright_alpha -= self.copyright_alpha_step as f32;
        if self.copyright_alpha < 0.0 {
            self.copyright_alpha = 0.0;
            self.global_state = MagState::PostDisplay;
        }
    }

    /// What `EnMag_DrawInner` moves each frame: the flames' scroll, "PRESS START"'s alpha and its
    /// timer.
    fn draw_update(&mut self) {
        self.effect_scroll = self.effect_scroll.wrapping_sub(2);
        self.text_alpha = (self.text_fade_timer * 10).min(255);
        if self.text_fade_direction != 0 {
            self.text_fade_timer -= 1;
            if self.text_fade_timer == 0 {
                self.text_fade_direction = 0;
            }
        } else {
            self.text_fade_timer += 1;
            if self.text_fade_timer >= 26 {
                self.text_fade_direction = 1;
            }
        }
    }
}

impl ActorImpl for EnMag {
    actor_base!();

    /// `EnMag_Update`.
    fn update(&mut self, play: &mut PlayState) {
        let press = play.input.press;
        let pressed = press.held(BTN_START) || press.held(BTN_A) || press.held(BTN_B);
        if self.global_state < MagState::Display {
            if pressed {
                play.audio.play_sfx_centered(NA_SE_SY_PIECE_OF_HEART);
                self.display_at_once(play);
            }
        } else if self.delay_timer == 0 {
            if pressed {
                if play.transition.trigger != TRANS_TRIGGER_START {
                    play.audio.set_cutscene_flag(0);
                    play.audio.play_sfx_centered(NA_SE_SY_PIECE_OF_HEART);
                    play.save.game_mode = GAMEMODE_FILE_SELECT;
                    play.transition.trigger = TRANS_TRIGGER_START;
                    play.transition.ty = TRANS_TYPE_FADE_BLACK;
                }
                self.copyright_alpha_step = 15;
                self.fade_out_alpha_step = 25;
                self.global_state = MagState::FadeOut;
            }
        } else {
            self.delay_timer -= 1;
        }

        match self.global_state {
            MagState::FadeIn => self.fade_in(),
            MagState::FadeOut => self.fade_out(),
            _ => {}
        }
        match self.global_state {
            MagState::Initial => {
                if play.flags_get_env(3) {
                    self.effect_fade_in_timer = 40;
                    self.global_state = MagState::FadeIn;
                }
            }
            MagState::Display => {
                if play.flags_get_env(4) {
                    self.global_state = MagState::FadeOut;
                }
            }
            _ => {}
        }
        self.draw_update();
    }

    /// `EnMag_Draw` (`EnMag_DrawInner`).
    fn draw(&self, _rs: &RenderState, _play: &PlayState, _view: &ViewInfo, out: &mut DrawOut) {
        let u = |v: f32| v as i16 as u8;
        // The flames: nine masks over one scrolling texture.
        if self.effect_prim_lod_frac as i16 != 0 {
            let p = self.effect_prim_color.map(u);
            let e = self.effect_env_color.map(u);
            let mut sv = SegmentValues::default();
            sv.prim[SEG_COLOR as usize] = Some([p[0], p[1], p[2], u(self.effect_alpha)]);
            sv.prim_lod_frac[SEG_COLOR as usize] = Some(u(self.effect_prim_lod_frac));
            sv.env[SEG_COLOR as usize] = Some([e[0], e[1], e[2], 255]);
            sv.tiles[SEG_TILE as usize][1] = Some((0, self.effect_scroll as u16 & 0x7F));
            for (k, mask) in EFFECT_MASKS.iter().enumerate() {
                let (x, y) = (64.0 + 64.0 * (k % 3) as f32, 64.0 * (k / 3) as f32);
                out.overlay_2d.push(DrawCmd {
                    mesh: MeshKey::named(keys::bake(&bake_name(mask))),
                    transform: rect_transform(x, y, x + 64.0, y + 64.0),
                    bones: Vec::new(),
                    params: DrawParams { segments: Some(sv.clone()), ..Default::default() },
                });
            }
        }
        let main = u(self.main_alpha);
        let mut rect = |name: String, x: i16, y: i16, w: i16, h: i16, prim: [u8; 4], env: Option<[u8; 4]>| {
            out.overlay_2d.push(Sprite::rect(name, x as f32, y as f32, (x + w) as f32, (y + h) as f32, Some(prim), env).draw_cmd());
        };
        if main != 0 {
            for (i, rows) in logo_rows().enumerate() {
                rect(logo_name(i), 80, 20 + 6 * i as i16, 160, rows as i16, [255, 255, 255, main], None);
            }
            // The names, their shadow first.
            for (d, prim, env) in [(1, [0, 0, 0], [100, 0, 100, 255]), (0, [200, 200, 150], [100, 100, 50, 255])] {
                let prim = [prim[0], prim[1], prim[2], main];
                rect(bake_name("gTitleTheLegendOfTextTex"), 153 + d, 72 + d, 72, 8, prim, Some(env));
                rect(bake_name("gTitleOcarinaOfTimeTMTextTex"), 151 + d, 126 + d, 96, 8, prim, Some(env));
            }
        }
        let c = u(self.copyright_alpha);
        if c != 0 {
            rect(bake_name("gTitleCopyright19982003Tex"), 78, 198, 160, 16, [c; 4], None);
        }
        // "PRESS START", its shadow first.
        if self.copyright_alpha >= 200.0 {
            let text_alpha = self.text_alpha as u8;
            // YREG(2) = 16 * (YREG(1) / 100).
            let size = (16.0 * (FONT_SCALE as f32 / 100.0)) as i16;
            for (d, color) in [(1, [0, 0, 0]), (0, PRESS_START_COLOR)] {
                let mut x = PRESS_START_X + d;
                for (i, &ch) in PRESS_START.iter().enumerate() {
                    rect(glyph_name(ch), x, PRESS_START_Y + 171 + d, size, size, [color[0], color[1], color[2], text_alpha], None);
                    x += PRESS_START_ADVANCE;
                    if i == 4 {
                        x += PRESS_START_SPACE;
                    }
                }
            }
        }
    }
}

fn bake_name(symbol: &str) -> String {
    format!("en_mag/{symbol}")
}

fn glyph_name(c: u8) -> String {
    format!("en_mag/font/{}", c as char)
}

/// `EnMag_DrawImageRGBA32`'s blocks of the 160x160 shield: 6 rows each (4096 bytes over the
/// row's), the last 4.
fn logo_rows() -> impl Iterator<Item = u32> {
    (0..27).map(|i| if i == 26 { 4 } else { 6 })
}

fn logo_name(i: usize) -> String {
    format!("en_mag/logo/{i}")
}

/// `G_RM_PASS`, and `G_RM_CLD_SURF2`: `IM_RD | CVG_DST_SAVE | FORCE_BL | ZMODE_OPA |
/// GBL_c2(G_BL_CLR_IN, G_BL_A_IN, G_BL_CLR_MEM, G_BL_1MA)`.
const RM_PASS: u32 = 0x0C08_0000;
const RM_CLD_SURF2: u32 = 0x0010_4340;

/// The flames' setup: `Gfx_SetupDL_39Ptr`, two cycles, `TEXEL1, PRIMITIVE, PRIM_LOD_FRAC, TEXEL0,
/// TEXEL1, 1, PRIM_LOD_FRAC, TEXEL0`, then `PRIMITIVE, ENVIRONMENT, COMBINED, ENVIRONMENT, COMBINED,
/// 0, PRIMITIVE, 0`.
fn effect_setup() -> Dl {
    let mut d = setup_dl::setup_dl_39();
    d.cycle_type(1 << 20);
    d.render_mode(RM_PASS, RM_CLD_SURF2);
    // G_ACMUX_PRIM_LOD_FRAC: 6.
    let c0 = [cc_ab::TEXEL1, cc_ab::PRIMITIVE, cc_c::PRIM_LOD_FRAC, cc_d::TEXEL0, ac::TEXEL1, ac::ONE, 6, ac::TEXEL0];
    let c1 = [cc_ab::PRIMITIVE, cc_ab::ENVIRONMENT, cc_c::COMBINED, cc_d::ENVIRONMENT, ac::COMBINED, ac::ZERO, ac::PRIMITIVE, ac::ZERO];
    d.combine_lerp(c0, c1);
    d
}

/// `SETUPDL_56` with its `G_CC_MODULATEIA_PRIM`: 39's, point sampled (`G_TF_POINT`).
fn logo_setup() -> Dl {
    let mut d = setup_dl::setup_dl_39();
    d.othermode_h(12, 2, 0);
    d
}

/// The names' setup: 39's, no alpha compare, `PRIMITIVE, ENVIRONMENT, TEXEL0, ENVIRONMENT, TEXEL0,
/// 0, PRIMITIVE, 0`. (`G_RM_CLD_SURF` while the alpha is under 100, else `G_RM_XLU_SURF`: they
/// blend alike.)
fn text_setup() -> Dl {
    let mut d = setup_dl::setup_dl_39();
    d.alpha_compare_none();
    let c = [cc_ab::PRIMITIVE, cc_ab::ENVIRONMENT, cc_c::TEXEL0, cc_d::ENVIRONMENT, ac::TEXEL0, ac::ZERO, ac::PRIMITIVE, ac::ZERO];
    d.combine_lerp(c, c);
    d
}

/// The copyright's: 39's with no alpha compare (`G_CC_MODULATEIA_PRIM`).
fn copyright_setup() -> Dl {
    let mut d = setup_dl::setup_dl_39();
    d.alpha_compare_none();
    d
}

/// "PRESS START"'s: the copyright's with `0, 0, 0, PRIMITIVE, TEXEL0, 0, PRIMITIVE, 0`.
fn glyph_setup() -> Dl {
    let mut d = copyright_setup();
    let c = [cc_ab::ZERO, cc_ab::ZERO, cc_c::ZERO, cc_d::PRIMITIVE, ac::TEXEL0, ac::ZERO, ac::PRIMITIVE, ac::ZERO];
    d.combine_lerp(c, c);
    d
}

/// The actor's bakes: the nine flame masks (I4 64x64 on tile 0, the flames, I8 32x32 at TMEM 0x100,
/// on tile 1, `maskt` 5, shifts 1), the shield's blocks, the names, the copyright and the letters.
pub fn bakes() -> Vec<MeshBake> {
    let sym = |s: &str| TexSrc::Symbol { file: OBJECT.into(), symbol: s.into() };
    let sprite = |name: String, tex: TexSrc, load: Load, setup: Dl, env: bool| SpriteBake { name, tex, load, setup, prim: true, env, quad: Quad::Rect { s: load.width, t: load.height } };
    let mut v: Vec<MeshBake> = EFFECT_MASKS
        .iter()
        .map(|m| {
            let flames = Tile1 { tex: sym("gTitleFlameEffectTex"), load: Load { maskt: 5, ..Load::new(G_IM_FMT_I, G_IM_SIZ_8B, 32, 32, G_TX_WRAP) }, tmem: 0x100, prim_lod_frac: 128, shift: [1, 1] };
            sprite(bake_name(m), sym(m), Load::new(G_IM_FMT_I, G_IM_SIZ_4B, 64, 64, G_TX_WRAP), effect_setup(), true).mesh_bake_tile1(Some(&flames))
        })
        .collect();
    // gTitleZeldaShieldLogoTex is the object's first texture (offset 0).
    for (i, rows) in logo_rows().enumerate() {
        let tex = TexSrc::File { file: OBJECT.into(), offset: i as u32 * 160 * 6 * 4 };
        v.push(sprite(logo_name(i), tex, Load::new(G_IM_FMT_RGBA, G_IM_SIZ_32B, 160, rows, G_TX_CLAMP), logo_setup(), false).mesh_bake());
    }
    for (s, w) in [("gTitleTheLegendOfTextTex", 72), ("gTitleOcarinaOfTimeTMTextTex", 96)] {
        v.push(sprite(bake_name(s), sym(s), Load::new(G_IM_FMT_I, G_IM_SIZ_8B, w, 8, G_TX_WRAP), text_setup(), true).mesh_bake());
    }
    let c = "gTitleCopyright19982003Tex";
    v.push(sprite(bake_name(c), sym(c), Load::new(G_IM_FMT_IA, G_IM_SIZ_8B, 160, 16, G_TX_CLAMP), copyright_setup(), false).mesh_bake());
    // (EnMag_DrawCharTexture steps 1024 / 0.63 a pixel: 15.9 of the glyph's 16 texels.)
    for c in *b"PRESTA" {
        let tex = TexSrc::File { file: "nes_font_static".into(), offset: (c - b' ') as u32 * 0x80 };
        v.push(sprite(glyph_name(c), tex, Load::new(G_IM_FMT_I, G_IM_SIZ_4B, 16, 16, G_TX_CLAMP), glyph_setup(), false).mesh_bake());
    }
    v
}
