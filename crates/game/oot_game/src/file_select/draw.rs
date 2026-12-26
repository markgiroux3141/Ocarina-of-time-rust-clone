//! `z_file_choose.c`'s draws: the window, the files and the buttons in it, a file's details, the
//! labels; and the file select's textures and bakes.
//!
//! The window is drawn in the menu's own view (`FileSelect_SetView(0, 0, 64)`), turned on its x axis
//! for the name entry and the options, which are on its other side. Every quad covers its whole
//! texture, as the pause menu's do (`crate::kaleido::gfx`).
//!
//! `FileSelect_Main`'s last draws are screen rectangles: the controls' label ([`controls_draw_cmd`])
//! and the black over the screen (`FileSelectState::screen_fill_alpha`).

use eng_gfx::{DrawCmd, DrawParams, MeshKey, SegmentValues};
use glam::{Mat4, Vec3};

use super::*;
use crate::gbi::{G_IM_FMT_I, G_IM_FMT_IA, G_IM_FMT_RGBA, G_IM_SIZ_4B, G_IM_SIZ_8B, G_IM_SIZ_16B, G_IM_SIZ_32B, G_TX_WRAP};
use crate::item::{QUEST_GORON_RUBY, QUEST_KOKIRI_EMERALD, QUEST_ZORA_SAPPHIRE};
use crate::kaleido::gfx::{Cc, KTex};
use crate::pack::{MeshBake, keys};
use crate::sprite::{Load, Quad, SEG_COLOR, SpriteBake, TexSrc};

/// A texture of `title_static` the file select draws: its symbol, format, size, width and height,
/// and the combiner it's drawn under.
pub type TitleTex = (&'static str, u32, u32, u32, u32, Cc);

const fn ia8(s: &'static str, w: u32) -> TitleTex {
    (s, G_IM_FMT_IA, G_IM_SIZ_8B, w, 16, Cc::PrimEnvTexel)
}

const fn ia16(s: &'static str, w: u32, h: u32) -> TitleTex {
    (s, G_IM_FMT_IA, G_IM_SIZ_16B, w, h, Cc::PrimEnvTexel)
}

const fn window(s: &'static str, w: u32) -> TitleTex {
    (s, G_IM_FMT_IA, G_IM_SIZ_16B, w, 32, Cc::ModulateIaPrim)
}

const fn highlight(s: &'static str, w: u32) -> TitleTex {
    (s, G_IM_FMT_I, G_IM_SIZ_8B, w, 24, Cc::PrimTexelAlpha)
}

const fn rgba32(s: &'static str) -> TitleTex {
    (s, G_IM_FMT_RGBA, G_IM_SIZ_32B, 16, 16, Cc::PrimEnvTexel)
}

/// Every one, as the C loads it (`gDPLoadTextureBlock`, wrapped).
pub const TITLE_TEXS: [TitleTex; 78] = [
    window("gFileSelWindow1Tex", 64),
    window("gFileSelWindow2Tex", 64),
    window("gFileSelWindow3Tex", 64),
    window("gFileSelWindow4Tex", 48),
    window("gFileSelWindow5Tex", 64),
    window("gFileSelWindow6Tex", 64),
    window("gFileSelWindow7Tex", 64),
    window("gFileSelWindow8Tex", 48),
    window("gFileSelWindow9Tex", 64),
    window("gFileSelWindow10Tex", 64),
    window("gFileSelWindow11Tex", 64),
    window("gFileSelWindow12Tex", 48),
    window("gFileSelWindow13Tex", 64),
    window("gFileSelWindow14Tex", 64),
    window("gFileSelWindow15Tex", 64),
    window("gFileSelWindow16Tex", 48),
    window("gFileSelWindow17Tex", 64),
    window("gFileSelWindow18Tex", 64),
    window("gFileSelWindow19Tex", 64),
    window("gFileSelWindow20Tex", 48),
    // sTitleLabels, sWarningLabels.
    ia8("gFileSelPleaseSelectAFileENGTex", 128),
    ia8("gFileSelOpenThisFileENGTex", 128),
    ia8("gFileSelCopyWhichFileENGTex", 128),
    ia8("gFileSelCopyToWhichFileENGTex", 128),
    ia8("gFileSelAreYouSureENGTex", 128),
    ia8("gFileSelFileCopiedENGTex", 128),
    ia8("gFileSelEraseWhichFileENGTex", 128),
    ia8("gFileSelAreYouSure2ENGTex", 128),
    ia8("gFileSelFileErasedENGTex", 128),
    ia8("gFileSelNoFileToCopyENGTex", 128),
    ia8("gFileSelNoFileToEraseENGTex", 128),
    ia8("gFileSelNoEmptyFileENGTex", 128),
    ia8("gFileSelFileEmptyENGTex", 128),
    ia8("gFileSelFileInUseENGTex", 128),
    // sFileInfoBoxTextures.
    ia16("gFileSelFileInfoBox1Tex", 36, 56),
    ia16("gFileSelFileInfoBox2Tex", 36, 56),
    ia16("gFileSelFileInfoBox3Tex", 36, 56),
    ia16("gFileSelFileInfoBox4Tex", 36, 56),
    ia16("gFileSelFileInfoBox5Tex", 24, 56),
    // sFileButtonTextures, sActionButtonTextures, sOptionsButtonTextures.
    ia16("gFileSelFile1ButtonENGTex", 64, 16),
    ia16("gFileSelFile2ButtonENGTex", 64, 16),
    ia16("gFileSelFile3ButtonENGTex", 64, 16),
    ia16("gFileSelCopyButtonENGTex", 64, 16),
    ia16("gFileSelEraseButtonENGTex", 64, 16),
    ia16("gFileSelYesButtonENGTex", 64, 16),
    ia16("gFileSelQuitButtonENGTex", 64, 16),
    ia16("gFileSelOptionsButtonENGTex", 64, 16),
    ia16("gFileSelNameBoxTex", 108, 16),
    ia16("gFileSelDISKButtonTex", 44, 16),
    ia8("gFileSelConnectorTex", 24),
    highlight("gFileSelBigButtonHighlightTex", 72),
    // sQuestItemTextures.
    rgba32("gFileSelKokiriEmeraldTex"),
    rgba32("gFileSelGoronRubyTex"),
    rgba32("gFileSelZoraSapphireTex"),
    ia8("gFileSelForestMedallionTex", 16),
    ia8("gFileSelFireMedallionTex", 16),
    ia8("gFileSelWaterMedallionTex", 16),
    ia8("gFileSelSpiritMedallionTex", 16),
    ia8("gFileSelShadowMedallionTex", 16),
    ia8("gFileSelLightMedallionTex", 16),
    // The name entry's.
    ia8("gFileSelNameENGTex", 56),
    ia16("gFileSelBackspaceButtonTex", 28, 16),
    ia16("gFileSelENDButtonENGTex", 44, 16),
    highlight("gFileSelCharHighlightTex", 24),
    highlight("gFileSelMediumButtonHighlightTex", 56),
    highlight("gFileSelSmallButtonHighlightTex", 40),
    // The options'.
    ia8("gFileSelOptionsENGTex", 128),
    ia8("gFileSelSOUNDENGTex", 64),
    ia8("gFileSelZTargetingENGTex", 64),
    ia8("gFileSelCheckBrightnessENGTex", 128),
    ia8("gFileSelStereoENGTex", 48),
    ia8("gFileSelMonoENGTex", 48),
    ia8("gFileSelHeadsetENGTex", 48),
    ia8("gFileSelSurroundENGTex", 48),
    ia8("gFileSelSwitchENGTex", 48),
    ia8("gFileSelHoldENGTex", 48),
    ("gFileSelBrightnessCheckTex", G_IM_FMT_IA, G_IM_SIZ_4B, 96, 16, Cc::PrimEnvTexel),
    ("gFileSelOptionsDividerTex", G_IM_FMT_IA, G_IM_SIZ_4B, 256, 2, Cc::PrimEnvTexel),
    // The name's glyphs aren't `title_static`'s (`KTex::Glyph`), nor the hearts (`KTex::Heart`).
];

/// The texture `symbol` of `title_static`.
pub(super) fn tex(symbol: &'static str) -> KTex {
    KTex::Title(symbol)
}

/// How `KTex::Title(symbol)` is loaded.
pub fn title_tex_load(symbol: &str) -> Load {
    let t = TITLE_TEXS.iter().find(|t| t.0 == symbol).unwrap_or_else(|| panic!("the file select draws no {symbol}"));
    Load::new(t.1, t.2, t.3, t.4, G_TX_WRAP)
}

/// Every texture and combiner the file select draws with.
pub fn bake_list() -> Vec<(KTex, Cc)> {
    let mut v: Vec<(KTex, Cc)> = TITLE_TEXS.iter().map(|t| (KTex::Title(t.0), t.5)).collect();
    v.extend((0..=0x40).map(|c| (KTex::Glyph(c), Cc::PrimTexelAlpha)));
    v.extend((0..2).map(|i| (KTex::Heart(i), Cc::PrimEnvTexel)));
    v
}

/// A quad's four vertices (top left, top right, bottom left, bottom right) from its corner, `w` by
/// `h`, over a texture `tw` by `th`, white.
pub(super) fn quad_vtx(x: i16, y: i16, w: i16, h: i16, tw: i16, th: i16) -> [Vtx; 4] {
    std::array::from_fn(|k| {
        let (r, b) = (k & 1 != 0, k & 2 != 0);
        Vtx { ob: [x + if r { w } else { 0 }, y - if b { h } else { 0 }, 0], tc: [if r { tw * 32 } else { 0 }, if b { th * 32 } else { 0 }], cn: [255; 4] }
    })
}

/// `sFileInfoBoxPartWidths`.
const S_FILE_INFO_BOX_PART_WIDTHS: [i16; 5] = [36, 36, 36, 36, 24];
/// `sWindowContentColors`: blue, and grey (a file of the other kind, with the 64DD or without).
const S_WINDOW_CONTENT_COLORS: [[i16; 3]; 2] = [[100, 150, 255], [100, 100, 100]];
/// `D_80812818`, `D_80812820`, `D_80812828`: the deaths' skull and digits: each one's step to the
/// next, width and height.
const D_80812818: [i16; 4] = [0x1A, 0xA, 0xA, 0xA];
const D_80812820: [i16; 4] = [0x20, 0xC, 0xC, 0xC];
const D_80812828: [i16; 4] = [0x10, 0xC, 0xC, 0xC];
/// `D_80812830`, `D_8081283C`, `D_80812844` (and `D_80812848`): the buttons' vertices, by the
/// cursor's index in the main menu, in the copy and erase menus, and over "Yes" and "Quit".
const D_80812830: [usize; 6] = [0x40, 0x54, 0x68, 0x274, 0x278, 0x27C];
const D_8081283C: [usize; 4] = [0x40, 0x54, 0x68, 0x278];
const D_80812844: [usize; 2] = [0x274, 0x278];
/// `D_8081284C`: each file's name and details.
const D_8081284C: [usize; 3] = [0x7C, 0x124, 0x1CC];
/// `WREG(38)` to `WREG(43)` (`FileSelect_InitContext`): the names' rows and letters.
const WREG_38: i16 = 16;
const WREG_39: i16 = 9;
const WREG_40: i16 = 10;
const WREG_41: i16 = 14;
const WREG_42: i16 = 11;
const WREG_43: i16 = 12;

/// `sQuestItemTextures`, `sQuestItemRed`, `sQuestItemGreen` and `sQuestItemBlue`, `sQuestItemFlags`
/// (`QUEST_MEDALLION_FOREST` to `_LIGHT`: 0 to 5).
const S_QUEST_ITEMS: [(&str, [i16; 3], u32); 9] = [
    ("gFileSelKokiriEmeraldTex", [255, 255, 255], QUEST_KOKIRI_EMERALD),
    ("gFileSelGoronRubyTex", [255, 255, 255], QUEST_GORON_RUBY),
    ("gFileSelZoraSapphireTex", [255, 255, 255], QUEST_ZORA_SAPPHIRE),
    ("gFileSelForestMedallionTex", [0, 255, 0], 0),
    ("gFileSelFireMedallionTex", [255, 60, 0], 1),
    ("gFileSelWaterMedallionTex", [0, 100, 255], 2),
    ("gFileSelSpiritMedallionTex", [255, 130, 0], 3),
    ("gFileSelShadowMedallionTex", [200, 50, 255], 4),
    ("gFileSelLightMedallionTex", [200, 200, 0], 5),
];
/// `sNamePrimColors`; `sHeartPrimColors`, `sHeartEnvColors` (without the double defence, with it).
const S_NAME_PRIM_COLORS: [[i16; 3]; 2] = [[255, 255, 255], [100, 100, 100]];
const S_HEART_PRIM_COLORS: [[i16; 3]; 2] = [[255, 70, 50], [200, 0, 0]];
const S_HEART_ENV_COLORS: [[i16; 3]; 2] = [[50, 40, 60], [255, 255, 255]];

/// `sFileInfoBoxTextures`, `sTitleLabels`, `sWarningLabels`, `sFileButtonTextures`,
/// `sActionButtonTextures` (`LANGUAGE_ENG`).
const S_FILE_INFO_BOX_TEXTURES: [&str; 5] = ["gFileSelFileInfoBox1Tex", "gFileSelFileInfoBox2Tex", "gFileSelFileInfoBox3Tex", "gFileSelFileInfoBox4Tex", "gFileSelFileInfoBox5Tex"];
const S_TITLE_LABELS: [&str; 9] = [
    "gFileSelPleaseSelectAFileENGTex",
    "gFileSelOpenThisFileENGTex",
    "gFileSelCopyWhichFileENGTex",
    "gFileSelCopyToWhichFileENGTex",
    "gFileSelAreYouSureENGTex",
    "gFileSelFileCopiedENGTex",
    "gFileSelEraseWhichFileENGTex",
    "gFileSelAreYouSure2ENGTex",
    "gFileSelFileErasedENGTex",
];
const S_WARNING_LABELS: [&str; 5] = ["gFileSelNoFileToCopyENGTex", "gFileSelNoFileToEraseENGTex", "gFileSelNoEmptyFileENGTex", "gFileSelFileEmptyENGTex", "gFileSelFileInUseENGTex"];
const S_FILE_BUTTON_TEXTURES: [&str; 3] = ["gFileSelFile1ButtonENGTex", "gFileSelFile2ButtonENGTex", "gFileSelFile3ButtonENGTex"];
const S_ACTION_BUTTON_TEXTURES: [&str; 4] = ["gFileSelCopyButtonENGTex", "gFileSelEraseButtonENGTex", "gFileSelYesButtonENGTex", "gFileSelQuitButtonENGTex"];

/// `FileSelect_SplitNumber`.
fn split_number(value: u16) -> [i16; 3] {
    [value / 100, value / 10 % 10, value % 10].map(|d| d as i16)
}

impl FileSelect<'_> {
    /// `FileSelect_SetWindowVtx`: the window's four columns of five parts.
    fn set_window_vtx(&self) -> Vec<Vtx> {
        let mut v = Vec::with_capacity(80);
        for i in 0..4 {
            let w = if i == 3 { 0x30 } else { 0x40 };
            for j in 0..5 {
                v.extend(quad_vtx(self.fs.window_pos_x - 90 + 0x40 * (i + 1), 0x50 - 0x20 * j, w, 0x20, w, 32));
            }
        }
        v
    }

    /// How high file `i`'s name is while its button's row is `row`: with the button, but for the
    /// file being copied to.
    fn name_y(&self, i: usize, row: i16) -> i16 {
        let fs = &*self.fs;
        if fs.config_mode == CM_COPY_ANIM_2 && i as i16 == fs.copy_dest_file_index {
            fs.file_names_y[i] + 0x2C
        } else if matches!(fs.config_mode, CM_COPY_ANIM_3 | CM_COPY_ANIM_4) && i as i16 == fs.copy_dest_file_index {
            fs.button_y_offsets[i] + row
        } else {
            row + fs.button_y_offsets[i] + fs.file_names_y[i]
        }
    }

    /// `FileSelect_SetWindowContentVtx`: 0x288 vertices: the title's label (0), the files' details'
    /// boxes (4), their buttons, name boxes, "Disk" labels and connectors (0x40), their names, deaths,
    /// hearts and quest items (0x7C, 0xA8 each), the action buttons and the options' (0x274), the
    /// highlight (0x280) and the warning's label (0x284).
    pub(super) fn set_window_content_vtx(&self) -> Vec<Vtx> {
        let fs = &*self.fs;
        let mut v: Vec<Vtx> = Vec::with_capacity(0x288);
        // What nothing below places: off the window to the right.
        let unplaced = quad_vtx(0x12C, 0, 16, 16, 16, 16);
        let left = fs.window_pos_x - 6;
        v.extend(quad_vtx(fs.window_pos_x, 0x48, 0x80, 0x10, 128, 16));
        for y in fs.file_names_y {
            let mut x = left;
            for w in S_FILE_INFO_BOX_PART_WIDTHS {
                v.extend(quad_vtx(x, y + 0x2C, w, 0x38, w, 56));
                x += w;
            }
        }
        for i in 0..3 {
            let row = 0x2C - 0x10 * i as i16;
            let y = fs.button_y_offsets[i] + row;
            v.extend(quad_vtx(left, y, 0x40, 0x10, 64, 16));
            v.extend(quad_vtx(left + 0x40, y, 0x6C, 0x10, 108, 16));
            v.extend(quad_vtx(left + 0xA8, self.name_y(i, row), 0x2C, 0x10, 44, 16));
            v.extend(quad_vtx(left + 0x34, y, 0x18, 0x10, 24, 16));
            v.extend(quad_vtx(left + 0x9C, y, 0x18, 0x10, 24, 16));
        }
        for i in 0..3 {
            if !self.occupied(i) {
                v.extend(std::iter::repeat_n(unplaced, 0xA8 / 4).flatten());
                continue;
            }
            let mut y = self.name_y(i, 0x2C - WREG_38 * i as i16) + 2;
            for k in 0..8 {
                v.extend(quad_vtx(fs.window_pos_x - WREG_39 + 0x40 + WREG_41 + WREG_40 * k, y - 3, WREG_42, WREG_43, 16, 16));
            }
            y -= 0x16;
            let mut x = fs.window_pos_x - 14;
            for k in 0..4 {
                v.extend(quad_vtx(x, y, D_80812820[k], D_80812828[k], if k == 0 { 32 } else { 16 }, 16));
                x += D_80812818[k];
            }
            y += 4;
            for k in 0..20 {
                v.extend(quad_vtx(fs.window_pos_x + 63 + 9 * (k % 10), y - 8 * (k / 10), 0xA, 0xA, 16, 16));
            }
            y -= 8 + 0xA;
            for k in 0..10 {
                v.extend(quad_vtx(fs.window_pos_x + 4 + 0x10 * k, y, 0x10, 0x10, 16, 16));
            }
        }
        for i in 0..2 {
            v.extend(quad_vtx(left, fs.button_y_offsets[i + 3] - 0xC - 0x10 * i as i16, 0x40, 0x10, 64, 16));
        }
        v.extend(quad_vtx(left, fs.button_y_offsets[5] - 0x34, 0x40, 0x10, 64, 16));
        let k = fs.button_index as usize;
        let looked_at = match (fs.menu_mode, fs.config_mode) {
            (FS_MENU_MODE_CONFIG, CM_SELECT_COPY_SOURCE | CM_SELECT_COPY_DEST | CM_ERASE_SELECT) => Some(D_8081283C[k]),
            (FS_MENU_MODE_CONFIG, CM_ERASE_CONFIRM | CM_COPY_CONFIRM) => Some(D_80812844[k]),
            (FS_MENU_MODE_CONFIG, CM_MAIN_MENU..) => Some(D_80812830[k]),
            (FS_MENU_MODE_SELECT, _) if fs.select_mode == SM_CONFIRM_FILE => Some(D_80812844[fs.confirm_button_index as usize]),
            _ => None,
        };
        let highlight = match looked_at {
            Some(b) => quad_vtx(fs.window_pos_x - 0xA, v[b].ob[1] + 4, 0x48, 0x18, 72, 24),
            None => unplaced,
        };
        v.extend(highlight);
        let warning_y = v[D_80812830[fs.warning_button_index as usize]].ob[1];
        v.extend(quad_vtx(fs.window_pos_x + 0x3A, warning_y, 0x80, 0x10, 128, 16));
        v
    }

    /// Whether file `i`'s things are blue (0) or grey (1): grey for a file of the other kind.
    fn is_active(&self, i: usize) -> usize {
        (self.fs.n64dd_flag as i16 != self.fs.n64dd_flags[i] && self.fs.name_box_alpha[i] != 0) as usize
    }

    /// `FileSelect_DrawFileInfo`: file `i`'s name; and for the file picked or copied to its deaths,
    /// hearts and quest items.
    fn draw_file_info(&mut self, i: usize, content: &[Vtx]) {
        let name_color = S_NAME_PRIM_COLORS[self.is_active(i)];
        let fs = &mut *self.fs;
        let at = D_8081284C[i];
        fs.gfx.combine(Cc::PrimTexelAlpha);
        if fs.name_alpha[i] != 0 {
            fs.gfx.vertex(&content[at..], 32, 0);
            fs.gfx.prim_color(name_color[0], name_color[1], name_color[2], fs.name_alpha[i]);
            for (k, code) in fs.file_names[i].into_iter().enumerate() {
                fs.draw_character(code as i16, k * 4);
            }
        }
        if i as i16 != fs.selected_file_index && i as i16 != fs.copy_dest_file_index {
            return;
        }
        let alpha = fs.file_info_alpha[i];
        fs.gfx.prim_color(255, 255, 255, alpha);
        fs.gfx.vertex(&content[at + 0x24..], 12, 0);
        for (k, digit) in split_number(fs.deaths[i]).into_iter().enumerate() {
            fs.draw_character(digit, k * 4);
        }
        let heart_type = (fs.defense[i] != 0) as usize;
        let (p, e) = (S_HEART_PRIM_COLORS[heart_type], S_HEART_ENV_COLORS[heart_type]);
        fs.gfx.combine(Cc::PrimEnvTexel);
        fs.gfx.prim_color(p[0], p[1], p[2], alpha);
        fs.gfx.env_color(e[0], e[1], e[2], 255);
        // (A capacity past 20 hearts would run into the quest items' vertices, as the C's would.)
        for k in 0..(fs.health_capacities[i] / 0x10) as usize {
            let Some(vtx) = content.get(at + 0x30 + k * 4..) else { break };
            fs.gfx.vertex(vtx, 4, 0);
            fs.gfx.quad(KTex::Heart(heart_type as u8), 0);
        }
        for (k, (t, c, quest)) in S_QUEST_ITEMS.into_iter().enumerate() {
            if fs.quest_items[i] & (1 << quest) != 0 {
                fs.gfx.vertex(&content[at + 0x80 + k * 4..], 4, 0);
                fs.gfx.prim_color(c[0], c[1], c[2], alpha);
                fs.gfx.env_color(0, 0, 0, 0);
                fs.gfx.quad(tex(t), 0);
            }
        }
    }

    /// `FileSelect_DrawWindowContents`.
    fn draw_window_contents(&mut self, content: &[Vtx]) {
        let fs = &mut *self.fs;
        let window = fs.window_color;
        fs.gfx.combine(Cc::PrimEnvTexel);
        fs.gfx.env_color(0, 0, 0, 0);
        fs.gfx.vertex(content, 4, 0);
        for (label, alpha) in [(fs.title_label, fs.title_alpha[0]), (fs.next_title_label, fs.title_alpha[1])] {
            fs.gfx.prim_color(255, 255, 255, alpha);
            fs.gfx.quad(tex(S_TITLE_LABELS[label as usize]), 0);
        }
        for i in 0..3 {
            fs.gfx.prim_color(window[0], window[1], window[2], fs.file_info_alpha[i]);
            fs.gfx.vertex(&content[4 + i * 20..], 20, 0);
            for (k, t) in S_FILE_INFO_BOX_TEXTURES.into_iter().enumerate() {
                fs.gfx.quad(tex(t), k * 4);
            }
        }
        for i in 0..3 {
            let c = S_WINDOW_CONTENT_COLORS[self.is_active(i)];
            let fs = &mut *self.fs;
            fs.gfx.vertex(&content[0x40 + i * 20..], 20, 0);
            fs.gfx.prim_color(c[0], c[1], c[2], fs.file_button_alpha[i]);
            fs.gfx.quad(tex(S_FILE_BUTTON_TEXTURES[i]), 0);
            fs.gfx.prim_color(c[0], c[1], c[2], fs.name_box_alpha[i]);
            fs.gfx.quad(tex("gFileSelNameBoxTex"), 4);
            let disk = fs.n64dd_flags[i] != 0;
            if disk {
                fs.gfx.prim_color(c[0], c[1], c[2], fs.name_alpha[i]);
                fs.gfx.quad(tex("gFileSelDISKButtonTex"), 8);
            }
            fs.gfx.prim_color(c[0], c[1], c[2], fs.connector_alpha[i]);
            fs.gfx.quad(tex("gFileSelConnectorTex"), 12);
            if disk {
                fs.gfx.quad(tex("gFileSelConnectorTex"), 16);
            }
        }
        for i in 0..3 {
            self.draw_file_info(i, content);
        }
        let fs = &mut *self.fs;
        fs.gfx.combine(Cc::PrimEnvTexel);
        fs.gfx.env_color(0, 0, 0, 0);
        fs.gfx.vertex(&content[0x274..], 20, 0);
        // "Copy" and "Erase", then "Yes" and "Quit" in the same places, then "Options".
        let yes_quit = fs.confirm_button_tex_indices.map(|t| S_ACTION_BUTTON_TEXTURES[t as usize]);
        let buttons = [(S_ACTION_BUTTON_TEXTURES[0], 0), (S_ACTION_BUTTON_TEXTURES[1], 4), (yes_quit[0], 0), (yes_quit[1], 4)];
        for (i, (t, point)) in buttons.into_iter().enumerate() {
            fs.gfx.prim_color(window[0], window[1], window[2], fs.action_button_alpha[i]);
            fs.gfx.quad(tex(t), point);
        }
        fs.gfx.prim_color(window[0], window[1], window[2], fs.option_button_alpha);
        fs.gfx.quad(tex("gFileSelOptionsButtonENGTex"), 8);
        let highlighted = match fs.menu_mode {
            FS_MENU_MODE_CONFIG => matches!(fs.config_mode, CM_MAIN_MENU | CM_SELECT_COPY_SOURCE | CM_SELECT_COPY_DEST | CM_COPY_CONFIRM | CM_ERASE_SELECT | CM_ERASE_CONFIRM),
            _ => fs.select_mode == SM_CONFIRM_FILE,
        };
        if highlighted {
            let c = fs.highlight_color;
            fs.gfx.combine(Cc::PrimTexelAlpha);
            fs.gfx.prim_color(c[0], c[1], c[2], c[3]);
            fs.gfx.quad(tex("gFileSelBigButtonHighlightTex"), 12);
        }
        if fs.warning_label > FS_WARNING_NONE {
            fs.gfx.combine(Cc::PrimEnvTexel);
            fs.gfx.prim_color(255, 255, 255, fs.empty_file_text_alpha);
            fs.gfx.env_color(0, 0, 0, 0);
            fs.gfx.quad(tex(S_WARNING_LABELS[fs.warning_label as usize]), 16);
        }
    }

    /// The window at `rot` on its x axis: the matrix, then `gFileSelWindow1DL` to `3DL`, its twenty
    /// parts column by column.
    fn draw_window(&mut self, rot: f32) {
        let vtx = self.set_window_vtx();
        let fs = &mut *self.fs;
        let c = fs.window_color;
        fs.gfx.combine(Cc::ModulateIaPrim);
        fs.gfx.prim_color(c[0], c[1], c[2], fs.window_alpha);
        fs.gfx.env_color(0, 0, 0, 0);
        fs.gfx.matrix(Mat4::from_translation(Vec3::new(0.0, 0.0, -93.6)) * Mat4::from_scale(Vec3::splat(0.78)) * Mat4::from_rotation_x(rot));
        for part in 0..20 {
            if part % 8 == 0 {
                fs.gfx.vertex(&vtx[part * 4..], 32, 0);
            }
            fs.gfx.quad(tex(TITLE_TEXS[part % 5 * 4 + part / 5].0), part % 8 * 4);
        }
    }

    /// The sky's part of the draws: the eye it's drawn from, turning.
    fn draw_sky(&mut self) {
        let (sin, cos) = (eng_math::sin_s(self.fs.zreg11), eng_math::cos_s(self.fs.zreg11));
        self.fs.sky_eye = [1000.0 * cos - 1000.0 * sin, ZREG_13 as f32, 1000.0 * sin + 1000.0 * cos];
        self.fs.zreg11 = self.fs.zreg11.wrapping_add(ZREG_10);
        // FileSelect_SetView(0, 0, 64).
        self.fs.gfx.set_view(Vec3::new(0.0, 0.0, 64.0));
    }

    /// `FileSelect_ConfigModeDraw`.
    pub(super) fn config_mode_draw(&mut self) {
        self.draw_sky();
        let content = self.set_window_content_vtx();
        let rot = self.fs.window_rot;
        if !matches!(self.fs.config_mode, CM_NAME_ENTRY | CM_START_NAME_ENTRY) {
            self.draw_window(rot / 100.0);
            self.draw_window_contents(&content);
        }
        if (CM_ROTATE_TO_NAME_ENTRY..=CM_NAME_ENTRY_TO_MAIN).contains(&self.fs.config_mode) {
            self.draw_window((rot - 314.0) / 100.0);
            self.draw_name_entry();
        }
        if (CM_MAIN_TO_OPTIONS..=CM_OPTIONS_TO_MAIN).contains(&self.fs.config_mode) {
            self.draw_window((rot - 314.0) / 100.0);
            self.draw_options();
        }
    }

    /// `FileSelect_SelectModeDraw`.
    pub(super) fn select_mode_draw(&mut self) {
        self.draw_sky();
        let content = self.set_window_content_vtx();
        self.draw_window(self.fs.window_rot / 100.0);
        self.draw_window_contents(&content);
    }
}

/// `FileSelect_Main`'s controls' label ("Decide", "Cancel": `gFileSelControlsENGTex`, IA8 144x16),
/// a texture rectangle.
const CONTROLS_BAKE: &str = "file_select/controls";

/// The file select's mesh records: the quads' (with the pause menu's, `crate::kaleido::gfx`) and the
/// controls' label.
pub fn mesh_bakes() -> Vec<MeshBake> {
    let mut setup = crate::gbi::setup_dl::setup_dl_39();
    let l = Cc::PrimEnvTexel.lerp();
    setup.combine_lerp(l, l);
    let controls = SpriteBake {
        name: CONTROLS_BAKE.into(),
        tex: TexSrc::Symbol { file: "title_static".into(), symbol: "gFileSelControlsENGTex".into() },
        load: Load::new(G_IM_FMT_IA, G_IM_SIZ_8B, 144, 16, G_TX_WRAP),
        setup,
        prim: true,
        env: true,
        quad: Quad::Rect { s: 144, t: 16 },
    };
    bake_list().into_iter().map(|(t, c)| crate::kaleido::gfx::sprite_bake(t, c).mesh_bake()).chain([controls.mesh_bake()]).collect()
}

impl FileSelectState {
    /// What this frame drew in the menu's view, in order: the quads, then the controls' label (not
    /// in the options).
    pub fn draw_cmds(&self) -> Vec<DrawCmd> {
        let mut v: Vec<DrawCmd> = self.gfx.quads.iter().map(|q| q.draw_cmd(&[])).collect();
        if self.config_mode <= CM_NAME_ENTRY_TO_MAIN || self.config_mode >= CM_UNUSED_DELAY {
            let mut sv = SegmentValues::default();
            sv.prim[SEG_COLOR as usize] = Some([100, 255, 255, self.controls_alpha as u8]);
            sv.env[SEG_COLOR as usize] = Some([0; 4]);
            v.push(DrawCmd {
                mesh: MeshKey::named(keys::bake(CONTROLS_BAKE)),
                transform: crate::sprite::rect_transform(90.0, 204.0, 234.0, 220.0),
                bones: Vec::new(),
                params: DrawParams { segments: Some(sv), screen: true, ..Default::default() },
            });
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_deaths_digits() {
        assert_eq!(split_number(0), [0, 0, 0]);
        assert_eq!(split_number(7), [0, 0, 7]);
        assert_eq!(split_number(123), [1, 2, 3]);
        // The hundreds aren't split further.
        assert_eq!(split_number(1005), [10, 0, 5]);
    }
}
