//! `z_file_nameset.c`: the name entry (the keyboard, its cursor, the name so far) and the options
//! menu (the sound's and the Z targeting's settings, the brightness check).

use eng_input::pad::{BTN_A, BTN_B, BTN_CLEFT, BTN_CRIGHT, BTN_START};
use glam::{Mat4, Vec3};

use super::draw::{quad_vtx, tex};
use super::*;
use crate::kaleido::gfx::{Cc, KTex};

/// `D_808124C0`: how far right a character of the name is set in its cell, by filename code.
const D_808124C0: [i16; 66] = [
    2, 3, 2, 2, 2, 2, 2, 2, 2, 2, 1, 2, 0, 1, 1, 2, 1, 1, 4, 2, 2, 2, 1, 1, 0, 2, 0, 1, 1, 1, 1, 1, 0, //
    1, 1, 1, 2, 2, 2, 2, 2, 3, 2, 2, 4, 3, 2, 4, 1, 2, 2, 1, 1, 2, 2, 3, 2, 2, 0, 2, 2, 2, 0, 3, 1, 0,
];
/// `D_80812544`: the same by the keyboard's keys.
///
/// @bug (game): it has 64 entries for 65 keys: the last, the space, reads the halfword after it
/// (`sNameLabelTextures`' first pointer's upper half in this ROM). The space is blank, and the cursor
/// takes the same halfword off again, so nothing shows.
const D_80812544: [i16; 65] = [
    1, 2, 0, 1, 1, 2, 1, 1, 4, 2, 2, 2, 1, 1, 0, 2, 0, 1, 1, 1, 1, 1, 0, 1, 1, 1, 2, 2, 2, 2, 2, 3, //
    2, 2, 4, 3, 2, 4, 1, 2, 2, 1, 1, 2, 2, 3, 2, 2, 0, 2, 2, 2, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 3, 0x0103,
];
/// `D_808125EC`, `D_80812604`: the name box's and its characters' places.
const D_808125EC: [i16; 11] = [-0x1E, -0x10, -6, 4, 0xE, 0x18, 0x22, 0x2C, 0x36, -0x10, -0x10];
const D_80812604: [i16; 11] = [0x48, 0x45, 0x45, 0x45, 0x45, 0x45, 0x45, 0x45, 0x45, 0x45, 0x45];

/// `sOptionsMenuHeaders`, `sOptionsMenuSettings` (`LANGUAGE_ENG`).
const S_OPTIONS_MENU_HEADERS: [&str; 4] = ["gFileSelOptionsENGTex", "gFileSelSOUNDENGTex", "gFileSelZTargetingENGTex", "gFileSelCheckBrightnessENGTex"];
const S_OPTIONS_MENU_SETTINGS: [&str; 6] = ["gFileSelStereoENGTex", "gFileSelMonoENGTex", "gFileSelHeadsetENGTex", "gFileSelSurroundENGTex", "gFileSelSwitchENGTex", "gFileSelHoldENGTex"];

/// `SOUND_SETTING_STEREO`, `SOUND_SETTING_SURROUND` (`save.h`).
const SOUND_SETTING_STEREO: u8 = 0;
const SOUND_SETTING_SURROUND: u8 = 3;

impl FileSelect<'_> {
    /// `FileSelect_SetKeyboardVtx`: five rows of thirteen keys.
    fn set_keyboard_vtx(&self) -> Vec<Vtx> {
        let mut v = Vec::with_capacity(65 * 4);
        for (k, dx) in D_80812544.iter().enumerate() {
            let (row, col) = ((k / 13) as i16, (k % 13) as i16);
            v.extend(quad_vtx(dx + -0x60 + col * 0x10, 0x26 - row * 0x10, 12, 12, 16, 16));
        }
        v
    }

    /// `FileSelect_SetNameEntryVtx`: the label and the buttons; the name box and the name; and the
    /// vertices (the box, the eight characters, the two cursors).
    fn set_name_entry_vtx(&mut self) -> Vec<Vtx> {
        let (tables, fs) = (self.tables, &mut *self.fs);
        fs.gfx.combine(Cc::PrimEnvTexel);
        fs.gfx.prim_color(255, 255, 255, fs.title_alpha[0]);
        fs.gfx.env_color(0, 0, 0, 0);
        fs.gfx.vertex(&tables.name_entry_vtx, 24, 0);
        fs.gfx.quad(tex("gFileSelNameENGTex"), 0);
        let c = fs.window_color;
        for (i, t) in ["gFileSelBackspaceButtonTex", "gFileSelENDButtonENGTex"].into_iter().enumerate() {
            fs.gfx.prim_color(c[0], c[1], c[2], 255);
            fs.gfx.quad(tex(t), 0x10 + i * 4);
        }
        let name = fs.file_names[fs.button_index as usize];
        let mut v = Vec::with_capacity(44);
        for i in 0..11 {
            let mut x = D_808125EC[i] + fs.name_entry_box_pos_x;
            if (1..9).contains(&i) {
                x += D_808124C0.get(name[i - 1] as usize).copied().unwrap_or(0);
            }
            // The box, eight characters, and the cursors, which FileSelect_DrawNameEntry places.
            v.extend(match i {
                0 => quad_vtx(x, D_80812604[i], 0x6C, 0x10, 108, 16),
                9 | 10 => quad_vtx(x, D_80812604[i], 10, 10, 24, 24),
                _ => quad_vtx(x, D_80812604[i], 10, 10, 16, 16),
            });
        }
        fs.gfx.prim_color(c[0], c[1], c[2], fs.name_entry_box_alpha);
        fs.gfx.vertex(&v, 4, 0);
        fs.gfx.quad(tex("gFileSelNameBoxTex"), 0);
        fs.gfx.combine(Cc::PrimTexelAlpha);
        fs.gfx.vertex(&v[4..], 32, 0);
        fs.gfx.prim_color(255, 255, 255, fs.name_entry_box_alpha);
        for (i, &code) in name.iter().enumerate() {
            fs.draw_character(code as i16, i * 4);
        }
        let w = match fs.kbd_button {
            FS_KBD_BTN_HIRA | FS_KBD_BTN_KATA | FS_KBD_BTN_END => 56,
            FS_KBD_BTN_ENG | FS_KBD_BTN_BACKSPACE => 40,
            _ => 24,
        };
        v[0x29].tc[0] = w * 32;
        v[0x2B].tc[0] = w * 32;
        v
    }

    /// `FileSelect_DrawKeyboard`: the 65 characters, white. (Two cycles between two pages' glyphs by
    /// `charBgAlpha`: 0 in this version, the one page's.)
    fn draw_keyboard(&mut self, keyboard: &[Vtx]) {
        let (tables, fs) = (self.tables, &mut *self.fs);
        fs.gfx.combine(Cc::PrimTexelAlpha);
        fs.gfx.prim_color(255, 255, 255, 255);
        for (k, &code) in tables.char_page_eng.iter().enumerate().take(65) {
            if k % 8 == 0 {
                fs.gfx.vertex(&keyboard[k * 4..], 32, 0);
            }
            fs.draw_character(code, (k % 8) * 4);
        }
    }

    /// The name's character before the cursor taken out: with all eight entered, the last one; else
    /// back one, the rest moving up. Whether there was one (`false`: the cursor was at the start).
    fn delete_character(&mut self) -> bool {
        let fs = &mut *self.fs;
        let name = &mut fs.file_names[fs.button_index as usize];
        let mut there = true;
        if !(fs.new_file_name_char_count == 7 && name[7] != FILENAME_SPACE) {
            fs.new_file_name_char_count -= 1;
            if fs.new_file_name_char_count < 0 {
                fs.new_file_name_char_count = 0;
                there = false;
            }
        }
        if there {
            self.shift_name();
        }
        there
    }

    /// The name from the cursor on moved up by one, a space at its end.
    fn shift_name(&mut self) {
        let fs = &mut *self.fs;
        let name = &mut fs.file_names[fs.button_index as usize];
        for i in fs.new_file_name_char_count as usize..7 {
            name[i] = name[i + 1];
        }
        name[7] = FILENAME_SPACE;
    }

    /// `FileSelect_DrawNameEntry`: the name entry drawn, and its buttons.
    pub(super) fn draw_name_entry(&mut self) {
        let keyboard = self.set_keyboard_vtx();
        let mut v = self.set_name_entry_vtx();
        self.pulsate_cursor();
        let (tables, fs) = (self.tables, &mut *self.fs);
        let place = |v: &mut [Vtx], x: i16, y: i16, w: i16| {
            for (k, vtx) in v.iter_mut().enumerate() {
                vtx.ob[0] = x + if k & 1 != 0 { w } else { 0 };
                vtx.ob[1] = y - if k & 2 != 0 { 24 } else { 0 };
            }
        };
        // The next character's place in the name.
        let at = v[(fs.new_file_name_char_count * 4 + 4) as usize].ob;
        place(&mut v[36..40], at[0] - 6, at[1] + 7, 24);
        // The key or the button the cursor is on.
        let button = |i: i16| tables.name_entry_vtx.get(((i + 1) * 4) as usize).map_or([0; 3], |v| v.ob);
        let highlight = match fs.kbd_button {
            FS_KBD_BTN_HIRA | FS_KBD_BTN_KATA | FS_KBD_BTN_END => {
                let b = button(fs.kbd_x);
                place(&mut v[40..44], b[0] - 4, b[1] + 4, 52);
                "gFileSelMediumButtonHighlightTex"
            }
            FS_KBD_BTN_ENG | FS_KBD_BTN_BACKSPACE => {
                let b = button(fs.kbd_x);
                place(&mut v[40..44], b[0] - 4, b[1] + 4, 40);
                "gFileSelSmallButtonHighlightTex"
            }
            _ => {
                let k = fs.char_index as usize;
                let b = keyboard[k * 4].ob;
                place(&mut v[40..44], b[0] - D_80812544[k] - 6, b[1] + 6, 24);
                "gFileSelCharHighlightTex"
            }
        };
        fs.gfx.vertex(&v[36..], 8, 0);
        fs.gfx.combine(Cc::PrimTexelAlpha);
        let c = fs.highlight_color;
        fs.gfx.prim_color(c[0], c[1], c[2], c[3]);
        fs.gfx.quad(tex("gFileSelCharHighlightTex"), 0);
        fs.gfx.quad(tex(highlight), 4);
        self.draw_keyboard(&keyboard);
        self.fs.gfx.prim_color(255, 255, 255, 255);
        if self.fs.config_mode == CM_NAME_ENTRY {
            self.name_entry_input(&keyboard);
        }
    }

    /// `FileSelect_DrawNameEntry`'s input: Start puts the cursor on "End", B deletes (or leaves, with
    /// nothing before the cursor), A enters the key looked at or presses the button, C-Right and
    /// C-Left move along the name.
    fn name_entry_input(&mut self, keyboard: &[Vtx]) {
        if self.pressed(BTN_START) {
            self.sfx(NA_SE_SY_FSEL_DECIDE_L);
            self.fs.kbd_y = 5;
            self.fs.kbd_x = 4;
            return;
        }
        if self.pressed(BTN_B) {
            if self.delete_character() {
                self.sfx(NA_SE_SY_FSEL_DECIDE_S);
            } else {
                self.fs.config_mode = CM_NAME_ENTRY_TO_MAIN;
            }
            return;
        }
        if self.fs.char_page > FS_CHAR_PAGE_ENG {
            return;
        }
        if self.fs.kbd_y != 5 {
            // The character the cursor is on, in yellow.
            let k = self.fs.char_index as usize;
            let code = self.tables.char_page_eng.get(k).copied().unwrap_or(FILENAME_SPACE as i16);
            let fs = &mut *self.fs;
            fs.gfx.prim_color(255, 255, 0, 255);
            fs.gfx.vertex(&keyboard[k * 4..], 4, 0);
            fs.draw_character(code, 0);
            if self.pressed(BTN_A) {
                self.sfx(NA_SE_SY_FSEL_DECIDE_S);
                let fs = &mut *self.fs;
                fs.file_names[fs.button_index as usize][fs.new_file_name_char_count as usize] = code as u8;
                fs.new_file_name_char_count = (fs.new_file_name_char_count + 1).min(7);
            }
        } else if self.pressed(BTN_A) && self.fs.char_page != self.fs.kbd_button {
            if self.fs.kbd_button == FS_KBD_BTN_BACKSPACE {
                // With the cursor at the start, the first character goes.
                if !self.delete_character() {
                    self.shift_name();
                }
                self.sfx(NA_SE_SY_FSEL_DECIDE_S);
            } else if self.fs.kbd_button == FS_KBD_BTN_END {
                self.end_name_entry();
            }
        }
        if self.pressed(BTN_CRIGHT) {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
            self.fs.new_file_name_char_count = (self.fs.new_file_name_char_count + 1).min(7);
        } else if self.pressed(BTN_CLEFT) {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
            self.fs.new_file_name_char_count = (self.fs.new_file_name_char_count - 1).max(0);
        }
    }

    /// "End": the file made, if its name has more than spaces.
    fn end_name_entry(&mut self) {
        let file = self.fs.button_index as usize;
        if self.fs.file_names[file].iter().all(|&c| c == FILENAME_SPACE) {
            self.sfx(NA_SE_SY_FSEL_ERROR);
            return;
        }
        self.sfx(NA_SE_SY_FSEL_DECIDE_L);
        self.save.file_num = file as i32;
        let day_time = self.save.day_time;
        self.with_sram(sram_init_save);
        self.save.day_time = day_time;
        self.fs.config_mode = CM_NAME_ENTRY_TO_MAIN;
        self.fs.name_box_alpha[file] = 200;
        self.fs.name_alpha[file] = 200;
        self.fs.connector_alpha[file] = 255;
        self.rumble.request(300.0, 180, 20, 100);
    }

    /// The name entry's or the options' things sliding in; whether they're there.
    fn slide_in(&mut self) -> bool {
        let fs = &mut *self.fs;
        fs.name_entry_box_alpha = (fs.name_entry_box_alpha + 25).min(255);
        fs.name_entry_box_pos_x -= 30;
        if fs.name_entry_box_pos_x > 0 {
            return false;
        }
        fs.name_entry_box_pos_x = 0;
        fs.name_entry_box_alpha = 255;
        true
    }

    /// `FileSelect_StartNameEntry`.
    pub(super) fn start_name_entry(&mut self) {
        if self.slide_in() {
            self.fs.kbd_x = 0;
            self.fs.kbd_y = 0;
            self.fs.kbd_button = FS_KBD_BTN_NONE;
            self.fs.config_mode = CM_NAME_ENTRY;
        }
    }

    /// `FileSelect_UpdateKeyboardCursor`: five rows of thirteen keys, and the last row's two buttons,
    /// "Backspace" (3) under the keys 8 and 9, "End" (4) under 10 to 12; the keys left of them go
    /// round to the other end of their column.
    pub(super) fn update_keyboard_cursor(&mut self) {
        self.fs.kbd_button = FS_KBD_BTN_NONE;
        let (x, y) = (self.fs.stick_adj_x, self.fs.stick_adj_y);
        if x.abs() > 30 {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
            let d = if x < 0 { -1 } else { 1 };
            let fs = &mut *self.fs;
            fs.kbd_x += d;
            if fs.kbd_y != 5 {
                fs.char_index += d;
                if !(0..13).contains(&fs.kbd_x) {
                    fs.kbd_x = if d < 0 { 12 } else { 0 };
                    fs.char_index = fs.kbd_y * 13 + fs.kbd_x;
                }
            } else if d < 0 && fs.kbd_x < 3 {
                fs.kbd_x = 4;
            } else if d > 0 && fs.kbd_x >= 5 {
                fs.kbd_x = 3;
            }
        }
        if y.abs() > 30 {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
        }
        let fs = &mut *self.fs;
        if y > 30 {
            fs.kbd_y -= 1;
            if fs.kbd_y < 0 {
                if fs.kbd_x < 8 {
                    fs.kbd_y = 4;
                    fs.char_index = fs.kbd_x + 52;
                } else {
                    fs.kbd_y = 5;
                    fs.char_index += 52;
                    fs.to_last_row();
                }
            } else {
                fs.char_index -= 13;
                if fs.kbd_y == 4 {
                    fs.kbd_x = fs.unk_1cad6[fs.kbd_x as usize];
                    fs.char_index = 52 + fs.kbd_x;
                }
            }
        } else if y < -30 {
            fs.kbd_y += 1;
            if fs.kbd_y >= 6 {
                fs.kbd_y = 0;
                fs.kbd_x = fs.unk_1cad6[fs.kbd_x as usize];
                fs.char_index = fs.kbd_x;
            } else {
                fs.char_index += 13;
                if fs.kbd_y == 5 {
                    if fs.kbd_x < 8 {
                        fs.kbd_y = 0;
                        fs.char_index = fs.kbd_x;
                    } else {
                        fs.to_last_row();
                    }
                }
            }
        }
        if fs.kbd_y == 5 {
            fs.kbd_button = fs.kbd_x;
        }
    }

    /// `FileSelect_StartOptions`.
    pub(super) fn start_options(&mut self) {
        if self.slide_in() {
            self.fs.config_mode = CM_OPTIONS_MENU;
        }
    }

    /// `FileSelect_UpdateOptionsMenu`: left and right change the setting looked at, up, down and A go
    /// to the other, B writes both to the SRAM's header and leaves.
    pub(super) fn update_options_menu(&mut self) {
        if self.pressed(BTN_B) {
            self.sfx(NA_SE_SY_FSEL_DECIDE_L);
            self.fs.config_mode = CM_OPTIONS_TO_MAIN;
            let buff = &mut self.fs.sram_ctx.read_buff;
            buff[SRAM_HEADER_SOUND] = self.save.sound_setting;
            buff[SRAM_HEADER_Z_TARGET] = self.save.z_target_setting;
            sram_write_sram_header(&self.fs.sram_ctx, self.sram);
            self.audio.audio_set_sound_output_mode(self.save.sound_setting as i8);
            return;
        }
        let (x, y) = (self.fs.stick_adj_x, self.fs.stick_adj_y);
        if x.abs() > 30 {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
            if self.fs.selected_setting == FS_SETTING_AUDIO {
                let s = self.save.sound_setting;
                self.save.sound_setting = if x < 0 {
                    if s == SOUND_SETTING_STEREO { SOUND_SETTING_SURROUND } else { s - 1 }
                } else if s + 1 > SOUND_SETTING_SURROUND {
                    SOUND_SETTING_STEREO
                } else {
                    s + 1
                };
            } else {
                self.save.z_target_setting ^= 1;
            }
        }
        if y.abs() > 30 {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
            self.fs.selected_setting ^= 1;
        } else if self.pressed(BTN_A) {
            self.sfx(NA_SE_SY_FSEL_DECIDE_L);
            self.fs.selected_setting ^= 1;
        }
    }

    /// `FileSelect_DrawOptions` (`FileSelect_DrawOptionsImpl`).
    pub(super) fn draw_options(&mut self) {
        let (tables, sound, z_target) = (self.tables, self.save.sound_setting as usize, self.save.z_target_setting as usize);
        let fs = &mut *self.fs;
        fs.options_cursor.pulse();
        let cursor = fs.options_cursor;
        let alpha = fs.title_alpha[0];
        let g = &mut fs.gfx;
        g.vertex(&tables.options_headers_vtx, 32, 0);
        g.combine(Cc::PrimEnvTexel);
        g.prim_color(255, 255, 255, alpha);
        g.env_color(0, 0, 0, 255);
        for (i, t) in S_OPTIONS_MENU_HEADERS.into_iter().enumerate() {
            g.quad(tex(t), i * 4);
        }
        g.vertex(&tables.options_settings_vtx, 32, 0);
        // (The C takes these textures' heights from the headers' table, past its end for the last
        // two: every one is 16.)
        for (i, t) in S_OPTIONS_MENU_SETTINGS.into_iter().enumerate() {
            let (set, looked_at) = if i < 4 { (i == sound, fs.selected_setting == FS_SETTING_AUDIO) } else { (i - 4 == z_target, fs.selected_setting != FS_SETTING_AUDIO) };
            let (prim, env) = match (set, looked_at) {
                (true, true) => (cursor.prim, cursor.env),
                (true, false) => ([255; 3], [0; 3]),
                _ => ([120; 3], [0; 3]),
            };
            g.prim_color(prim[0], prim[1], prim[2], alpha);
            g.env_color(env[0], env[1], env[2], 255);
            g.quad(tex(t), i * 4);
        }
        // The brightness check's two bars.
        for (point, prim, env) in [(24, 55, 40), (28, 30, 0)] {
            g.prim_color(prim, prim, prim, alpha);
            g.env_color(env, env, env, 255);
            g.quad(tex("gFileSelBrightnessCheckTex"), point);
        }
        // The dividers, each a little higher.
        g.prim_color(0, 255, 255, alpha);
        g.env_color(0, 0, 0, 0);
        let window = g.model();
        for (vtx, y) in tables.options_divider_vtx.iter().zip([0.1, 0.2, 0.4]) {
            g.matrix(window * Mat4::from_translation(Vec3::new(0.0, y, 0.0)));
            g.vertex(vtx, 4, 0);
            g.quad(tex("gFileSelOptionsDividerTex"), 0);
        }
        g.matrix(window);
    }
}

impl FileSelectState {
    /// Down to the keyboard's last row from the column the cursor is in, which is kept.
    fn to_last_row(&mut self) {
        let prev = self.kbd_x;
        self.kbd_x = if prev < 10 { 3 } else { 4 };
        self.unk_1cad6[self.kbd_x as usize] = prev;
    }

    /// `FileSelect_DrawCharacter`: the glyph of filename code `code`. (The C draws whatever follows
    /// the font for the codes past it, which no name typed here has: nothing here.)
    pub(super) fn draw_character(&mut self, code: i16, vtx: usize) {
        if let Ok(c @ 0..=0x40) = u8::try_from(code) {
            self.gfx.quad(KTex::Glyph(c), vtx);
        }
    }
}

impl OptionsCursor {
    /// The setting's colours a step on: between white on black and cyan on teal, 20 frames a way.
    fn pulse(&mut self) {
        const PRIM: [[i16; 3]; 2] = [[255, 255, 255], [0, 255, 255]];
        const ENV: [[i16; 3]; 2] = [[0, 0, 0], [0, 150, 150]];
        let (prim, env) = (PRIM[self.pulse_dir], ENV[self.pulse_dir]);
        for (v, target) in self.prim.iter_mut().chain(&mut self.env).zip(prim.into_iter().chain(env)) {
            let step = (*v - target).abs() / self.flash_timer;
            *v += if *v >= target { -step } else { step };
        }
        self.flash_timer -= 1;
        if self.flash_timer == 0 {
            *self = OptionsCursor { prim, env, pulse_dir: self.pulse_dir ^ 1, flash_timer: 20 };
        }
    }
}
