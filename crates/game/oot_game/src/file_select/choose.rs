//! `z_file_choose.c`'s updates: the init mode, the main menu, the window's turns, and the select
//! mode (a file picked, its details, "Yes" or "Quit", the load).

use eng_input::pad::{BTN_A, BTN_B, BTN_START};

use super::*;

impl FileSelect<'_> {
    /// `FileSelect_InitModeUpdate`.
    pub(super) fn init_mode_update(&mut self) {
        self.fs.menu_mode = FS_MENU_MODE_CONFIG;
        self.fs.config_mode = CM_FADE_IN_START;
        self.fs.next_title_label = FS_TITLE_OPEN_FILE;
        self.with_sram(sram_verify_and_load_all_saves);
    }

    /// `FileSelect_FadeInMenuElements`.
    fn fade_in_menu_elements(&mut self) {
        self.fs.title_alpha[0] += VREG_1;
        self.fs.window_alpha += VREG_2;
        for i in 0..3 {
            self.fs.file_button_alpha[i] = self.fs.window_alpha;
            if self.occupied(i) {
                self.fs.name_alpha[i] = self.fs.window_alpha;
                self.fs.name_box_alpha[i] = self.fs.window_alpha;
                self.fs.connector_alpha[i] = (self.fs.connector_alpha[i] + VREG_1).min(255);
            }
        }
        self.set_main_button_alphas(self.fs.window_alpha);
    }

    /// The copy, erase and options buttons' alphas, which the C sets together.
    fn set_main_button_alphas(&mut self, alpha: i16) {
        self.fs.action_button_alpha[FS_BTN_ACTION_COPY] = alpha;
        self.fs.action_button_alpha[FS_BTN_ACTION_ERASE] = alpha;
        self.fs.option_button_alpha = alpha;
    }

    /// `FileSelect_StartFadeIn`.
    fn start_fade_in(&mut self) {
        self.fade_in_menu_elements();
        self.fs.screen_fill_alpha -= 40;
        self.fs.window_pos_x -= 20;
        if self.fs.window_pos_x <= -94 {
            self.fs.window_pos_x = -94;
            self.fs.config_mode = CM_FADE_IN_END;
            self.fs.screen_fill_alpha = 0;
        }
    }

    /// `FileSelect_FinishFadeIn`.
    fn finish_fade_in(&mut self) {
        self.fs.controls_alpha += VREG_1;
        self.fade_in_menu_elements();
        if self.fs.title_alpha[0] >= 255 {
            self.fs.title_alpha[0] = 255;
            self.fs.controls_alpha = 255;
            self.fs.window_alpha = 200;
            self.fs.config_mode = CM_MAIN_MENU;
        }
    }

    /// `FileSelect_UpdateMainMenu`.
    fn update_main_menu(&mut self) {
        let button = self.fs.button_index;
        if self.pressed(BTN_START) || self.pressed(BTN_A) {
            if button <= FS_BTN_MAIN_FILE_3 {
                let file = button as usize;
                if !self.occupied(file) {
                    self.sfx(NA_SE_SY_FSEL_DECIDE_L);
                    let fs = &mut *self.fs;
                    fs.config_mode = CM_ROTATE_TO_NAME_ENTRY;
                    fs.kbd_button = FS_KBD_BTN_NONE;
                    fs.char_page = FS_CHAR_PAGE_ENG;
                    fs.kbd_x = 0;
                    fs.kbd_y = 0;
                    fs.char_index = 0;
                    fs.char_bg_alpha = 0;
                    fs.new_file_name_char_count = 0;
                    fs.name_entry_box_pos_x = 120;
                    fs.name_entry_box_alpha = 0;
                    fs.file_names[file] = [FILENAME_SPACE; 8];
                } else if self.fs.n64dd_flags[file] == self.fs.n64dd_flag as i16 {
                    self.sfx(NA_SE_SY_FSEL_DECIDE_L);
                    self.fs.action_timer = 8;
                    self.fs.select_mode = SM_FADE_MAIN_TO_SELECT;
                    self.fs.selected_file_index = button;
                    self.fs.menu_mode = FS_MENU_MODE_SELECT;
                    self.fs.next_title_label = FS_TITLE_OPEN_FILE;
                } else if self.fs.n64dd_flags[file] == 0 {
                    self.sfx(NA_SE_SY_FSEL_ERROR);
                }
            } else if self.fs.warning_label == FS_WARNING_NONE {
                self.sfx(NA_SE_SY_FSEL_DECIDE_L);
                let fs = &mut *self.fs;
                fs.prev_config_mode = fs.config_mode;
                if button == FS_BTN_MAIN_COPY {
                    fs.config_mode = CM_SETUP_COPY_SOURCE;
                    fs.next_title_label = FS_TITLE_COPY_FROM;
                } else if button == FS_BTN_MAIN_ERASE {
                    fs.config_mode = CM_SETUP_ERASE_SELECT;
                    fs.next_title_label = FS_TITLE_ERASE_FILE;
                } else {
                    fs.config_mode = CM_MAIN_TO_OPTIONS;
                    fs.kbd_button = FS_KBD_BTN_HIRA;
                    fs.kbd_x = 0;
                    fs.kbd_y = 0;
                    fs.char_bg_alpha = 0;
                    fs.new_file_name_char_count = 0;
                    fs.name_entry_box_pos_x = 120;
                }
                fs.action_timer = 8;
            } else {
                self.sfx(NA_SE_SY_FSEL_ERROR);
            }
            return;
        }
        if self.fs.stick_adj_y.abs() > 30 {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
            self.fs.button_index = wrap_index(button, self.fs.stick_adj_y > 30, FS_BTN_MAIN_OPTIONS);
        }
        let occupied = [0, 1, 2].map(|i| self.occupied(i));
        let warning = match self.fs.button_index {
            FS_BTN_MAIN_COPY if occupied == [false; 3] => FS_WARNING_NO_FILE_COPY,
            FS_BTN_MAIN_COPY if occupied == [true; 3] => FS_WARNING_NO_EMPTY_FILES,
            FS_BTN_MAIN_ERASE if occupied == [false; 3] => FS_WARNING_NO_FILE_ERASE,
            _ => FS_WARNING_NONE,
        };
        if warning == FS_WARNING_NONE {
            self.fs.warning_label = FS_WARNING_NONE;
        } else {
            self.warn(warning);
        }
    }

    /// A warning beside the button looked at.
    pub(super) fn warn(&mut self, label: i16) {
        self.fs.warning_label = label;
        self.fs.warning_button_index = self.fs.button_index;
        self.fs.empty_file_text_alpha = 255;
    }

    /// `FileSelect_RotateToNameEntry`, `FileSelect_RotateToOptions` (half a turn, then `next`) and
    /// `FileSelect_RotateToMain` (the other half).
    fn rotate(&mut self, end: f32, rest: f32, next: i16) {
        self.fs.window_rot += VREG_16 as f32;
        if self.fs.window_rot >= end {
            self.fs.window_rot = rest;
            self.fs.config_mode = next;
        }
    }

    /// `FileSelect_PulsateCursor`: the highlight's alpha between 70 and 200, 20 frames a way.
    /// (`DEBUG_FEATURES`: controller 3's D-pad picks the language: the port has one controller.)
    pub(super) fn pulsate_cursor(&mut self) {
        const CURSOR_ALPHA_TARGETS: [i16; 2] = [70, 200];
        let fs = &mut *self.fs;
        let target = CURSOR_ALPHA_TARGETS[fs.highlight_pulse_dir as usize];
        let alpha_step = (fs.highlight_color[3] - target).abs() / fs.xreg35;
        if fs.highlight_color[3] >= target {
            fs.highlight_color[3] -= alpha_step;
        } else {
            fs.highlight_color[3] += alpha_step;
        }
        fs.xreg35 -= 1;
        if fs.xreg35 == 0 {
            fs.highlight_color[3] = target;
            // XREG(36 + highlightPulseDir): 20 both.
            fs.xreg35 = XREG_36;
            fs.highlight_pulse_dir ^= 1;
        }
    }

    /// The highlight as the copy and erase menus leave it: at 70, on its way up.
    pub(super) fn reset_highlight(&mut self) {
        self.fs.highlight_color[3] = 70;
        self.fs.highlight_pulse_dir = 1;
        self.fs.xreg35 = XREG_36;
    }

    /// `FileSelect_ConfigModeUpdate` (`sConfigModeUpdateFuncs`).
    pub(super) fn config_mode_update(&mut self) {
        match self.fs.config_mode {
            CM_FADE_IN_START => self.start_fade_in(),
            CM_FADE_IN_END => self.finish_fade_in(),
            CM_MAIN_MENU => self.update_main_menu(),
            CM_SETUP_COPY_SOURCE => self.setup_copy_source(),
            CM_SELECT_COPY_SOURCE => self.select_copy_source(),
            CM_SETUP_COPY_DEST_1 => self.setup_copy_dest1(),
            CM_SETUP_COPY_DEST_2 => self.setup_copy_dest2(),
            CM_SELECT_COPY_DEST => self.select_copy_dest(),
            CM_EXIT_TO_COPY_SOURCE_1 => self.exit_to_copy_source1(),
            CM_EXIT_TO_COPY_SOURCE_2 => self.exit_to_copy_source2(),
            CM_SETUP_COPY_CONFIRM_1 => self.setup_copy_confirm1(),
            CM_SETUP_COPY_CONFIRM_2 => self.setup_copy_confirm2(),
            CM_COPY_CONFIRM => self.copy_confirm(),
            CM_RETURN_TO_COPY_DEST => self.return_to_copy_dest(),
            CM_COPY_ANIM_1 => self.copy_anim1(),
            CM_COPY_ANIM_2 => self.copy_anim2(),
            CM_COPY_ANIM_3 => self.copy_anim3(),
            CM_COPY_ANIM_4 => self.copy_anim4(),
            CM_COPY_ANIM_5 => self.copy_anim5(),
            CM_COPY_RETURN_MAIN => self.exit_copy_to_main(),
            CM_SETUP_ERASE_SELECT => self.setup_erase_select(),
            CM_ERASE_SELECT => self.erase_select(),
            CM_SETUP_ERASE_CONFIRM_1 => self.setup_erase_confirm1(),
            CM_SETUP_ERASE_CONFIRM_2 => self.setup_erase_confirm2(),
            CM_ERASE_CONFIRM => self.erase_confirm(),
            CM_EXIT_TO_ERASE_SELECT_1 => self.exit_to_erase_select1(),
            CM_EXIT_TO_ERASE_SELECT_2 => self.exit_to_erase_select2(),
            CM_ERASE_ANIM_1 => self.erase_anim1(),
            CM_ERASE_ANIM_2 => self.erase_anim2(),
            CM_ERASE_ANIM_3 => self.erase_anim3(),
            CM_EXIT_ERASE_TO_MAIN => self.exit_erase_to_main(),
            CM_ROTATE_TO_NAME_ENTRY => self.rotate(314.0, 314.0, CM_START_NAME_ENTRY),
            CM_NAME_ENTRY => self.update_keyboard_cursor(),
            CM_START_NAME_ENTRY => self.start_name_entry(),
            CM_NAME_ENTRY_TO_MAIN | CM_OPTIONS_TO_MAIN => self.rotate(628.0, 0.0, CM_MAIN_MENU),
            CM_MAIN_TO_OPTIONS => self.rotate(314.0, 314.0, CM_START_OPTIONS),
            CM_OPTIONS_MENU => self.update_options_menu(),
            CM_START_OPTIONS => self.start_options(),
            // FileSelect_UnusedCM31, FileSelect_UnusedCMDelay: never entered.
            _ => {}
        }
    }

    /// `FileSelect_FadeMainToSelect`.
    fn fade_main_to_select(&mut self) {
        let picked = self.fs.button_index as usize;
        for i in (0..3).filter(|&i| i != picked) {
            self.fs.file_button_alpha[i] -= 25;
            self.set_main_button_alphas(self.fs.file_button_alpha[i]);
            if self.occupied(i) {
                self.fs.name_box_alpha[i] = self.fs.file_button_alpha[i];
                self.fs.name_alpha[i] = self.fs.file_button_alpha[i];
                self.fs.connector_alpha[i] -= 31;
            }
        }
        self.fs.title_alpha[0] -= 31;
        self.fs.title_alpha[1] += 31;
        self.fs.action_timer -= 1;
        if self.fs.action_timer == 0 {
            self.fs.action_timer = 8;
            self.fs.select_mode += 1;
            self.fs.confirm_button_index = FS_BTN_CONFIRM_YES;
        }
    }

    /// `FileSelect_MoveSelectedFileToTop`.
    fn move_selected_file_to_top(&mut self) {
        // The amount to move by to reach the top of the screen.
        const FILE_Y_OFFSETS: [i16; 3] = [0, 16, 32];
        let fs = &mut *self.fs;
        let k = fs.button_index as usize;
        let y_step = (fs.button_y_offsets[k] - FILE_Y_OFFSETS[k]).abs() / fs.action_timer;
        fs.button_y_offsets[k] += y_step;
        fs.action_timer -= 1;
        if fs.action_timer == 0 || fs.button_y_offsets[k] == FILE_Y_OFFSETS[k] {
            fs.button_y_offsets[FS_BTN_SELECT_YES] = -24;
            fs.button_y_offsets[FS_BTN_SELECT_QUIT] = -24;
            fs.action_timer = 8;
            fs.select_mode += 1;
        }
    }

    /// The confirm buttons' alphas: the file's details'.
    fn confirm_buttons_as_file_info(&mut self) {
        let a = self.fs.file_info_alpha[self.fs.button_index as usize];
        self.fs.action_button_alpha[FS_BTN_ACTION_YES] = a;
        self.fs.action_button_alpha[FS_BTN_ACTION_QUIT] = a;
    }

    /// `FileSelect_FadeInFileInfo`.
    fn fade_in_file_info(&mut self) {
        let fs = &mut *self.fs;
        let k = fs.button_index as usize;
        fs.file_info_alpha[k] += 25;
        fs.name_box_alpha[k] = (fs.name_box_alpha[k] - 50).max(0);
        fs.action_timer -= 1;
        if fs.action_timer == 0 {
            fs.file_info_alpha[k] = 200;
            fs.action_timer = 8;
            fs.select_mode += 1;
        }
        self.confirm_buttons_as_file_info();
    }

    /// `FileSelect_ConfirmFile`.
    fn confirm_file(&mut self) {
        if self.pressed(BTN_START) || self.pressed(BTN_A) {
            if self.fs.confirm_button_index == FS_BTN_CONFIRM_YES {
                self.rumble.request(300.0, 180, 20, 100);
                self.sfx(NA_SE_SY_FSEL_DECIDE_L);
                self.fs.select_mode = SM_FADE_OUT;
                self.audio.func_800f6964(0xF);
            } else {
                self.sfx(NA_SE_SY_FSEL_CLOSE);
                self.fs.select_mode += 1;
            }
        } else if self.pressed(BTN_B) {
            self.sfx(NA_SE_SY_FSEL_CLOSE);
            self.fs.select_mode += 1;
        } else if self.fs.stick_adj_y.abs() >= 30 {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
            self.fs.confirm_button_index ^= 1;
        }
    }

    /// `FileSelect_FadeOutFileInfo`.
    fn fade_out_file_info(&mut self) {
        let fs = &mut *self.fs;
        let k = fs.button_index as usize;
        fs.file_info_alpha[k] -= 25;
        fs.name_box_alpha[k] += 25;
        fs.action_timer -= 1;
        if fs.action_timer == 0 {
            fs.button_y_offsets[FS_BTN_SELECT_YES] = 0;
            fs.button_y_offsets[FS_BTN_SELECT_QUIT] = 0;
            fs.name_box_alpha[k] = 200;
            fs.file_info_alpha[k] = 0;
            fs.next_title_label = FS_TITLE_SELECT_FILE;
            fs.action_timer = 8;
            fs.select_mode += 1;
        }
        self.confirm_buttons_as_file_info();
    }

    /// `FileSelect_MoveSelectedFileToSlot`.
    fn move_selected_file_to_slot(&mut self) {
        let k = self.fs.button_index as usize;
        let y_step = self.fs.button_y_offsets[k].abs() / self.fs.action_timer;
        self.fs.button_y_offsets[k] = (self.fs.button_y_offsets[k] - y_step).max(0);
        for i in (0..3).filter(|&i| i != k) {
            self.fs.file_button_alpha[i] = (self.fs.file_button_alpha[i] + 25).min(200);
            self.set_main_button_alphas(self.fs.file_button_alpha[i]);
            if self.occupied(i) {
                self.fs.name_box_alpha[i] = self.fs.file_button_alpha[i];
                self.fs.name_alpha[i] = self.fs.file_button_alpha[i];
                self.fs.connector_alpha[i] += 31;
            }
        }
        let fs = &mut *self.fs;
        fs.title_alpha[0] -= 31;
        fs.title_alpha[1] += 31;
        fs.action_timer -= 1;
        if fs.action_timer == 0 {
            fs.show_next_title();
            fs.action_timer = 8;
            fs.menu_mode = FS_MENU_MODE_CONFIG;
            fs.config_mode = CM_MAIN_MENU;
            fs.next_config_mode = CM_MAIN_MENU;
            fs.select_mode = SM_FADE_MAIN_TO_SELECT;
        }
    }

    /// `FileSelect_FadeOut`.
    fn fade_out(&mut self) {
        self.fs.screen_fill_alpha += VREG_10;
        if self.fs.screen_fill_alpha >= 255 {
            self.fs.screen_fill_alpha = 255;
            self.fs.select_mode += 1;
        }
    }

    /// `FileSelect_LoadGame`: the save loaded, on to `Play_Init`. (This debug ROM's file 1 goes to
    /// the map select; here it plays as the others do, as in the retail game.)
    fn load_game(&mut self) {
        self.sfx(NA_SE_SY_FSEL_DECIDE_L);
        let ctx = std::mem::take(&mut self.fs.sram_ctx);
        file_select_load_game(self.save, &ctx, self.fs.button_index as usize);
        // Sram_OpenSave's scarecrows' songs.
        self.audio.ocarina.sram_open_save_scarecrow_songs(self.save);
        self.fs.sram_ctx = ctx;
        self.fs.running = false;
    }

    /// `FileSelect_SelectModeUpdate` (`sSelectModeUpdateFuncs`).
    pub(super) fn select_mode_update(&mut self) {
        match self.fs.select_mode {
            SM_FADE_MAIN_TO_SELECT => self.fade_main_to_select(),
            SM_MOVE_FILE_TO_TOP => self.move_selected_file_to_top(),
            SM_FADE_IN_FILE_INFO => self.fade_in_file_info(),
            SM_CONFIRM_FILE => self.confirm_file(),
            SM_FADE_OUT_FILE_INFO => self.fade_out_file_info(),
            SM_MOVE_FILE_TO_SLOT => self.move_selected_file_to_slot(),
            SM_FADE_OUT => self.fade_out(),
            _ => self.load_game(),
        }
    }
}
