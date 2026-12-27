//! `z_file_copy_erase.c`: the copy and erase menus.

use eng_input::pad::{BTN_A, BTN_B, BTN_START};

use super::*;

/// `sChooseFileYOffsets`: where the six buttons go while a file to copy or erase is picked.
const CHOOSE_FILE_Y_OFFSETS: [i16; 6] = [-48, -48, -48, -24, -24, 0];
/// `D_8081248C`: where the files go once the source is picked, by the source.
const COPY_DEST_Y_OFFSETS: [[i16; 3]; 3] = [[0, -48, -48], [-64, 16, -48], [-64, -64, 32]];

/// A step of `*v` towards `target` with `timer` steps left, down when at or over it.
fn step_down(v: &mut i16, target: i16, timer: i16) {
    let step = (*v - target).abs() / timer;
    if *v >= target { *v -= step } else { *v += step }
}

/// The same, up when at or under it.
fn step_up(v: &mut i16, target: i16, timer: i16) {
    let step = (*v - target).abs() / timer;
    if *v <= target { *v += step } else { *v -= step }
}

impl FileSelect<'_> {
    /// The first five buttons a step towards `targets`.
    fn step_buttons(&mut self, targets: [i16; 5]) {
        for (i, t) in targets.into_iter().enumerate() {
            step_down(&mut self.fs.button_y_offsets[i], t, self.fs.action_timer);
        }
    }

    fn step_buttons_to_choose(&mut self) {
        let t = CHOOSE_FILE_Y_OFFSETS;
        self.step_buttons([t[0], t[1], t[2], t[3], t[4]]);
    }

    /// The title fades to the next one (31 a frame).
    fn cross_fade_title(&mut self) {
        self.fs.title_alpha[0] -= 31;
        self.fs.title_alpha[1] += 31;
    }

    /// File `i`'s button fades by `d`, its name box and name with it if it holds a save, its
    /// connector by `c`.
    fn fade_file(&mut self, i: usize, d: i16, c: i16) {
        self.fs.file_button_alpha[i] += d;
        if self.occupied(i) {
            self.fs.name_box_alpha[i] = self.fs.file_button_alpha[i];
            self.fs.name_alpha[i] = self.fs.file_button_alpha[i];
            self.fs.connector_alpha[i] += c;
        }
    }

    /// The timer a frame down; whether it ran out.
    fn timer_done(&mut self) -> bool {
        self.fs.action_timer -= 1;
        self.fs.action_timer == 0
    }

    /// "Quit" taken, or B.
    fn quits(&self, quit_button: i16) -> bool {
        (self.fs.button_index == quit_button && self.pressed_any(BTN_A | BTN_START)) || self.pressed(BTN_B)
    }

    /// `FileSelect_SetupCopySource`.
    pub(super) fn setup_copy_source(&mut self) {
        self.step_buttons_to_choose();
        let fs = &mut *self.fs;
        fs.action_button_alpha[FS_BTN_ACTION_COPY] -= 25;
        fs.action_button_alpha[FS_BTN_ACTION_ERASE] -= 25;
        fs.option_button_alpha -= 25;
        fs.action_button_alpha[FS_BTN_ACTION_QUIT] += 25;
        self.cross_fade_title();
        if self.timer_done() {
            let fs = &mut *self.fs;
            fs.action_timer = 8;
            fs.action_button_alpha[FS_BTN_ACTION_COPY] = 0;
            fs.action_button_alpha[FS_BTN_ACTION_ERASE] = 0;
            fs.option_button_alpha = 0;
            fs.action_button_alpha[FS_BTN_ACTION_QUIT] = 200;
            fs.show_next_title();
            fs.button_index = FS_BTN_COPY_QUIT;
            fs.config_mode += 1;
        }
    }

    /// `FileSelect_SelectCopySource`.
    pub(super) fn select_copy_source(&mut self) {
        if self.quits(FS_BTN_COPY_QUIT) {
            self.fs.action_timer = 8;
            self.fs.button_index = FS_BTN_MAIN_COPY;
            self.fs.next_title_label = FS_TITLE_SELECT_FILE;
            self.fs.config_mode = CM_COPY_RETURN_MAIN;
            self.fs.warning_label = FS_WARNING_NONE;
            self.sfx(NA_SE_SY_FSEL_CLOSE);
        } else if self.pressed_any(BTN_A | BTN_START) {
            if self.occupied(self.fs.button_index as usize) {
                self.fs.action_timer = 8;
                self.fs.selected_file_index = self.fs.button_index;
                self.fs.config_mode = CM_SETUP_COPY_DEST_1;
                self.fs.next_title_label = FS_TITLE_COPY_TO;
                self.sfx(NA_SE_SY_FSEL_DECIDE_L);
            } else {
                self.sfx(NA_SE_SY_FSEL_ERROR);
            }
        } else {
            if self.fs.stick_adj_y.abs() >= 30 {
                self.sfx(NA_SE_SY_FSEL_CURSOR);
                self.fs.button_index = wrap_index(self.fs.button_index, self.fs.stick_adj_y >= 30, FS_BTN_COPY_QUIT);
            }
            // @bug (game): nothing clears the warning on "Quit": the last empty file's stays, its
            // alpha back to 0 each frame, so it isn't seen.
            if self.fs.button_index != FS_BTN_COPY_QUIT {
                if !self.occupied(self.fs.button_index as usize) {
                    self.warn(FS_WARNING_FILE_EMPTY);
                } else {
                    self.fs.warning_label = FS_WARNING_NONE;
                }
            }
        }
    }

    /// `FileSelect_SetupCopyDest1`.
    pub(super) fn setup_copy_dest1(&mut self) {
        let k = self.fs.button_index as usize;
        for i in 0..3 {
            step_up(&mut self.fs.button_y_offsets[i], COPY_DEST_Y_OFFSETS[k][i], self.fs.action_timer);
        }
        self.cross_fade_title();
        self.fs.name_box_alpha[k] -= 25;
        if self.timer_done() {
            self.fs.button_y_offsets[k] = COPY_DEST_Y_OFFSETS[k][k];
            self.fs.show_next_title();
            self.fs.action_timer = 8;
            self.fs.config_mode += 1;
        }
    }

    /// `FileSelect_SetupCopyDest2`.
    pub(super) fn setup_copy_dest2(&mut self) {
        let k = self.fs.button_index as usize;
        self.fs.name_box_alpha[k] -= 25;
        self.fs.file_info_alpha[k] += 25;
        if self.timer_done() {
            self.fs.name_box_alpha[k] = 0;
            self.fs.file_info_alpha[k] = 200;
            self.fs.button_index = FS_BTN_COPY_QUIT;
            self.fs.action_timer = 8;
            self.fs.config_mode = CM_SELECT_COPY_DEST;
        }
    }

    /// `FileSelect_SelectCopyDest`.
    pub(super) fn select_copy_dest(&mut self) {
        if self.quits(FS_BTN_COPY_QUIT) {
            self.fs.button_index = self.fs.selected_file_index;
            self.fs.next_title_label = FS_TITLE_COPY_FROM;
            self.fs.action_timer = 8;
            self.fs.config_mode = CM_EXIT_TO_COPY_SOURCE_1;
            self.sfx(NA_SE_SY_FSEL_CLOSE);
        } else if self.pressed_any(BTN_A | BTN_START) {
            if !self.occupied(self.fs.button_index as usize) {
                self.fs.copy_dest_file_index = self.fs.button_index;
                self.fs.next_title_label = FS_TITLE_COPY_CONFIRM;
                self.fs.action_timer = 8;
                self.fs.config_mode = CM_SETUP_COPY_CONFIRM_1;
                self.sfx(NA_SE_SY_FSEL_DECIDE_L);
            } else {
                self.sfx(NA_SE_SY_FSEL_ERROR);
            }
        } else {
            if self.fs.stick_adj_y.abs() >= 30 {
                self.sfx(NA_SE_SY_FSEL_CURSOR);
                let up = self.fs.stick_adj_y >= 30;
                // The source passed over: file 1 going up to "Quit", file 3 going down to it.
                let mut b = wrap_index(self.fs.button_index, up, FS_BTN_COPY_QUIT);
                if b == self.fs.selected_file_index {
                    b = if up { wrap_index(b, true, FS_BTN_COPY_QUIT) } else { b + 1 };
                }
                self.fs.button_index = b;
            }
            if self.fs.button_index != FS_BTN_COPY_QUIT {
                if self.occupied(self.fs.button_index as usize) {
                    self.warn(FS_WARNING_FILE_IN_USE);
                } else {
                    self.fs.warning_label = FS_WARNING_NONE;
                }
            }
        }
    }

    /// `FileSelect_ExitToCopySource1`.
    pub(super) fn exit_to_copy_source1(&mut self) {
        let k = self.fs.button_index as usize;
        self.fs.file_info_alpha[k] -= 25;
        self.fs.name_box_alpha[k] += 25;
        if self.timer_done() {
            self.fs.next_title_label = FS_TITLE_COPY_FROM;
            self.fs.name_box_alpha[k] = 200;
            self.fs.file_info_alpha[k] = 0;
            self.fs.action_timer = 8;
            self.fs.config_mode += 1;
        }
    }

    /// `FileSelect_ExitToCopySource2`.
    pub(super) fn exit_to_copy_source2(&mut self) {
        for (y, t) in self.fs.button_y_offsets.iter_mut().zip(CHOOSE_FILE_Y_OFFSETS).take(3) {
            step_down(y, t, self.fs.action_timer);
        }
        self.cross_fade_title();
        if self.timer_done() {
            self.fs.show_next_title();
            self.fs.button_index = FS_BTN_COPY_QUIT;
            self.fs.config_mode = CM_SELECT_COPY_SOURCE;
        }
    }

    /// `FileSelect_SetupCopyConfirm1`.
    pub(super) fn setup_copy_confirm1(&mut self) {
        /// `D_808124A4`.
        const DEST_Y_OFFSETS: [i16; 4] = [-56, -40, -24, 0];
        self.cross_fade_title();
        let (dest, src) = (self.fs.copy_dest_file_index as usize, self.fs.selected_file_index as usize);
        for i in 0..3 {
            if i != dest && i != src {
                self.fade_file(i, -25, -31);
            } else if i == dest {
                let y = &mut self.fs.button_y_offsets[i];
                *y = (*y + (*y - DEST_Y_OFFSETS[i]).abs() / self.fs.action_timer).min(DEST_Y_OFFSETS[i]);
            }
        }
        if self.timer_done() {
            self.fs.show_next_title();
            self.fs.action_timer = 8;
            self.fs.config_mode += 1;
        }
    }

    /// `FileSelect_SetupCopyConfirm2`.
    pub(super) fn setup_copy_confirm2(&mut self) {
        self.fs.action_button_alpha[FS_BTN_ACTION_YES] += 25;
        if self.timer_done() {
            self.fs.config_mode = CM_COPY_CONFIRM;
            self.fs.button_index = FS_BTN_CONFIRM_QUIT;
        }
    }

    /// Whether the confirm menu is left: "Quit", or B.
    fn confirm_quits(&self) -> bool {
        (self.fs.button_index != FS_BTN_CONFIRM_YES && self.pressed_any(BTN_A | BTN_START)) || self.pressed(BTN_B)
    }

    /// `FileSelect_CopyConfirm`.
    pub(super) fn copy_confirm(&mut self) {
        if self.confirm_quits() {
            self.fs.action_timer = 8;
            self.fs.next_title_label = FS_TITLE_COPY_TO;
            self.fs.config_mode = CM_RETURN_TO_COPY_DEST;
            self.sfx(NA_SE_SY_FSEL_CLOSE);
        } else if self.pressed_any(BTN_A | BTN_START) {
            let day_time = self.save.day_time;
            self.with_sram(sram_copy_save);
            self.save.day_time = day_time;
            let dest = self.fs.copy_dest_file_index as usize;
            self.fs.file_info_alpha[dest] = 0;
            self.fs.name_alpha[dest] = 0;
            self.fs.next_title_label = FS_TITLE_COPY_COMPLETE;
            self.fs.action_timer = 8;
            self.fs.config_mode = CM_COPY_ANIM_1;
            self.rumble.request(300.0, 180, 20, 100);
            self.sfx(NA_SE_SY_FSEL_DECIDE_L);
        } else if self.fs.stick_adj_y.abs() >= 30 {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
            self.fs.button_index ^= 1;
        }
    }

    /// `FileSelect_ReturnToCopyDest`.
    pub(super) fn return_to_copy_dest(&mut self) {
        self.cross_fade_title();
        self.fs.action_button_alpha[FS_BTN_ACTION_YES] -= 25;
        let (dest, src) = (self.fs.copy_dest_file_index as usize, self.fs.selected_file_index as usize);
        for i in 0..3 {
            if i != dest && i != src {
                self.fade_file(i, 25, 31);
            }
            step_up(&mut self.fs.button_y_offsets[i], COPY_DEST_Y_OFFSETS[src][i], self.fs.action_timer);
        }
        if self.timer_done() {
            self.fs.show_next_title();
            self.fs.action_timer = 8;
            self.fs.button_index = FS_BTN_COPY_QUIT;
            self.fs.config_mode = CM_SELECT_COPY_DEST;
        }
    }

    /// `FileSelect_CopyAnim1`.
    pub(super) fn copy_anim1(&mut self) {
        self.fs.title_alpha[0] -= 31;
        self.fs.action_button_alpha[FS_BTN_ACTION_YES] -= 25;
        self.fs.action_button_alpha[FS_BTN_ACTION_QUIT] -= 25;
        if self.timer_done() {
            self.fs.title_alpha[0] = 0;
            self.fs.action_timer = 8;
            self.fs.config_mode += 1;
        }
    }

    /// `FileSelect_CopyAnim2`: the copy slides down out of its source.
    pub(super) fn copy_anim2(&mut self) {
        let dest = self.fs.copy_dest_file_index as usize;
        self.fs.file_info_alpha[dest] += 25;
        self.fs.name_alpha[dest] += 25;
        self.fs.title_alpha[1] += 31;
        let y = &mut self.fs.file_names_y[dest];
        *y = (*y - (*y + 56).abs() / self.fs.action_timer).max(-56);
        if self.timer_done() {
            self.fs.action_timer = 90;
            self.fs.show_next_title();
            self.fs.config_mode += 1;
        }
    }

    /// `FileSelect_CopyAnim3`.
    pub(super) fn copy_anim3(&mut self) {
        if self.fs.action_timer == 75 {
            self.fs.connector_alpha[self.fs.copy_dest_file_index as usize] = 255;
            self.sfx(NA_SE_EV_DIAMOND_SWITCH);
        }
        self.fs.action_timer -= 1;
        if self.fs.action_timer < 74 && (self.pressed_any(BTN_A | BTN_B | BTN_START) || self.fs.action_timer == 0) {
            self.fs.action_timer = 8;
            self.fs.next_title_label = FS_TITLE_SELECT_FILE;
            self.fs.config_mode += 1;
            self.sfx(NA_SE_SY_FSEL_DECIDE_L);
        }
    }

    /// `FileSelect_CopyAnim4`.
    pub(super) fn copy_anim4(&mut self) {
        let (dest, src) = (self.fs.copy_dest_file_index as usize, self.fs.selected_file_index as usize);
        for i in [src, dest] {
            self.fs.file_info_alpha[i] -= 25;
            self.fs.name_box_alpha[i] += 25;
        }
        self.fs.title_alpha[0] -= 31;
        if self.timer_done() {
            self.fs.file_names_y[dest] = 0;
            self.fs.button_y_offsets[3] = 0;
            self.fs.action_timer = 8;
            self.fs.title_alpha[0] = 0;
            self.fs.config_mode += 1;
        }
    }

    /// `FileSelect_CopyAnim5`.
    pub(super) fn copy_anim5(&mut self) {
        self.step_buttons([0; 5]);
        // @bug (game): buttonIndex is the confirm menu's here ("Yes", 0), not a file's: file 1 is
        // left out of the fade back in, and jumps at its end if it was the one faded out.
        let k = self.fs.button_index as usize;
        for i in (0..3).filter(|&i| i != k) {
            self.fade_file(i, 25, 31);
        }
        self.fs.action_button_alpha[FS_BTN_ACTION_COPY] += 25;
        self.fs.action_button_alpha[FS_BTN_ACTION_ERASE] += 25;
        self.fs.option_button_alpha += 25;
        self.fs.title_alpha[1] += 31;
        if self.timer_done() {
            for i in 0..3 {
                let a = if self.occupied(i) { 200 } else { 0 };
                self.fs.file_button_alpha[i] = 200;
                self.fs.name_box_alpha[i] = a;
                self.fs.name_alpha[i] = a;
                self.fs.connector_alpha[i] = if a != 0 { 255 } else { 0 };
            }
            self.fs.file_names_y[self.fs.selected_file_index as usize] = 0;
            self.reset_highlight();
            self.fs.show_next_title();
            self.fs.config_mode = CM_MAIN_MENU;
        }
    }

    /// The options' and the erase button's alphas: the copy button's.
    fn main_buttons_as_copy(&mut self) {
        let a = self.fs.action_button_alpha[FS_BTN_ACTION_COPY];
        self.fs.action_button_alpha[FS_BTN_ACTION_ERASE] = a;
        self.fs.option_button_alpha = a;
    }

    /// `FileSelect_ExitCopyToMain`.
    pub(super) fn exit_copy_to_main(&mut self) {
        self.step_buttons([0; 5]);
        self.fs.action_button_alpha[FS_BTN_ACTION_COPY] += 25;
        self.fs.action_button_alpha[FS_BTN_ACTION_QUIT] -= 25;
        self.cross_fade_title();
        if self.timer_done() {
            self.fs.action_button_alpha[FS_BTN_ACTION_COPY] = 200;
            self.fs.action_button_alpha[FS_BTN_ACTION_QUIT] = 0;
            self.fs.show_next_title();
            self.fs.config_mode = CM_MAIN_MENU;
        }
        self.main_buttons_as_copy();
    }

    /// `FileSelect_SetupEraseSelect`.
    pub(super) fn setup_erase_select(&mut self) {
        self.step_buttons_to_choose();
        let fs = &mut *self.fs;
        fs.action_button_alpha[FS_BTN_ACTION_COPY] -= 50;
        fs.action_button_alpha[FS_BTN_ACTION_ERASE] -= 50;
        fs.option_button_alpha -= 50;
        fs.action_button_alpha[FS_BTN_ACTION_QUIT] += 25;
        if fs.action_button_alpha[FS_BTN_ACTION_COPY] <= 0 {
            fs.action_button_alpha[FS_BTN_ACTION_COPY] = 0;
            fs.action_button_alpha[FS_BTN_ACTION_ERASE] = 0;
            fs.option_button_alpha = 0;
        }
        self.cross_fade_title();
        if self.timer_done() {
            self.reset_highlight();
            let fs = &mut *self.fs;
            fs.action_button_alpha[FS_BTN_ACTION_COPY] = 0;
            fs.action_button_alpha[FS_BTN_ACTION_ERASE] = 0;
            fs.option_button_alpha = 0;
            fs.action_button_alpha[FS_BTN_ACTION_QUIT] = 200;
            fs.show_next_title();
            fs.button_index = FS_BTN_ERASE_QUIT;
            fs.config_mode += 1;
        }
    }

    /// `FileSelect_EraseSelect`.
    pub(super) fn erase_select(&mut self) {
        // (The C tests FS_BTN_COPY_QUIT: 3 too.)
        if self.quits(FS_BTN_COPY_QUIT) {
            self.fs.button_index = FS_BTN_MAIN_ERASE;
            self.fs.action_timer = 8;
            self.fs.next_title_label = FS_TITLE_SELECT_FILE;
            self.fs.config_mode = CM_EXIT_ERASE_TO_MAIN;
            self.fs.warning_label = FS_WARNING_NONE;
            self.sfx(NA_SE_SY_FSEL_CLOSE);
        } else if self.pressed_any(BTN_A | BTN_START) {
            if self.occupied(self.fs.button_index as usize) {
                self.fs.action_timer = 8;
                self.fs.selected_file_index = self.fs.button_index;
                self.fs.config_mode = CM_SETUP_ERASE_CONFIRM_1;
                self.fs.next_title_label = FS_TITLE_ERASE_CONFIRM;
                self.sfx(NA_SE_SY_FSEL_DECIDE_L);
            } else {
                self.sfx(NA_SE_SY_FSEL_ERROR);
            }
        } else {
            if self.fs.stick_adj_y.abs() >= 30 {
                self.sfx(NA_SE_SY_FSEL_CURSOR);
                self.fs.button_index = wrap_index(self.fs.button_index, self.fs.stick_adj_y >= 30, FS_BTN_ERASE_QUIT);
            }
            if self.fs.button_index != FS_BTN_ERASE_QUIT && !self.occupied(self.fs.button_index as usize) {
                self.warn(FS_WARNING_FILE_EMPTY);
            } else {
                self.fs.warning_label = FS_WARNING_NONE;
            }
        }
    }

    /// `FileSelect_SetupEraseConfirm1`.
    pub(super) fn setup_erase_confirm1(&mut self) {
        /// `D_808124AC`.
        const ERASE_Y_OFFSETS: [i16; 3] = [0, 16, 32];
        let k = self.fs.button_index as usize;
        for i in 0..3 {
            if i != k {
                self.fade_file(i, -25, -31);
            } else {
                self.fs.name_box_alpha[i] -= 25;
            }
        }
        self.fs.title_alpha[0] -= 15;
        self.fs.title_alpha[1] += 15;
        step_down(&mut self.fs.button_y_offsets[k], ERASE_Y_OFFSETS[k], self.fs.action_timer);
        if self.timer_done() {
            for i in 0..3 {
                if i != k {
                    self.fs.file_button_alpha[i] = 0;
                    if self.occupied(i) {
                        self.fs.name_box_alpha[i] = 0;
                        self.fs.name_alpha[i] = 0;
                        self.fs.connector_alpha[i] = 0;
                    }
                } else {
                    self.fs.name_box_alpha[i] = 0;
                }
            }
            self.fs.button_y_offsets[k] = ERASE_Y_OFFSETS[k];
            self.fs.action_timer = 8;
            self.fs.config_mode += 1;
        }
    }

    /// `FileSelect_SetupEraseConfirm2`.
    pub(super) fn setup_erase_confirm2(&mut self) {
        let k = self.fs.button_index as usize;
        self.fs.action_button_alpha[FS_BTN_ACTION_YES] += 25;
        self.fs.title_alpha[0] -= 15;
        self.fs.title_alpha[1] += 15;
        self.fs.file_info_alpha[k] += 25;
        if self.timer_done() {
            self.fs.action_timer = 8;
            self.fs.show_next_title();
            self.fs.file_info_alpha[k] = 255;
            self.fs.action_button_alpha[FS_BTN_ACTION_YES] = 200;
            self.fs.button_index = FS_BTN_CONFIRM_QUIT;
            self.fs.config_mode = CM_ERASE_CONFIRM;
        }
    }

    /// `FileSelect_EraseConfirm`.
    pub(super) fn erase_confirm(&mut self) {
        let k = self.fs.selected_file_index as usize;
        if self.confirm_quits() {
            self.fs.button_index = self.fs.selected_file_index;
            self.fs.next_title_label = FS_TITLE_ERASE_FILE;
            self.fs.config_mode = CM_EXIT_TO_ERASE_SELECT_1;
            self.fs.action_timer = 8;
            self.sfx(NA_SE_SY_FSEL_CLOSE);
        } else if self.pressed_any(BTN_A | BTN_START) {
            self.fs.connector_alpha[k] = 0;
            self.fs.n64dd_flags[k] = 0;
            self.sfx(NA_SE_EV_DIAMOND_SWITCH);
            self.fs.action_timer = 8;
            self.fs.config_mode = CM_ERASE_ANIM_1;
            self.fs.next_title_label = FS_TITLE_ERASE_COMPLETE;
            self.rumble.request(200.0, 255, 20, 150);
            self.fs.erase_delay_timer = 15;
        } else if self.fs.stick_adj_y.abs() >= 30 {
            self.sfx(NA_SE_SY_FSEL_CURSOR);
            self.fs.button_index ^= 1;
        }
    }

    /// `FileSelect_ExitToEraseSelect1`.
    pub(super) fn exit_to_erase_select1(&mut self) {
        let k = self.fs.button_index as usize;
        self.fs.file_info_alpha[k] -= 25;
        self.fs.name_box_alpha[k] += 25;
        self.fs.action_button_alpha[FS_BTN_ACTION_YES] -= 25;
        if self.timer_done() {
            self.fs.action_timer = 8;
            self.fs.file_info_alpha[k] = 0;
            self.fs.config_mode += 1;
        }
    }

    /// `FileSelect_ExitToEraseSelect2`.
    pub(super) fn exit_to_erase_select2(&mut self) {
        let k = self.fs.button_index as usize;
        step_down(&mut self.fs.button_y_offsets[k], CHOOSE_FILE_Y_OFFSETS[k], self.fs.action_timer);
        for i in (0..3).filter(|&i| i != k) {
            self.fade_file(i, 25, 31);
        }
        self.cross_fade_title();
        if self.timer_done() {
            self.fs.button_y_offsets[k] = CHOOSE_FILE_Y_OFFSETS[k];
            self.fs.action_timer = 8;
            self.fs.button_index = FS_BTN_ERASE_QUIT;
            self.fs.show_next_title();
            self.fs.config_mode = CM_ERASE_SELECT;
        }
    }

    /// `FileSelect_EraseAnim1`: after a pause, the file falls away and is erased.
    pub(super) fn erase_anim1(&mut self) {
        let k = self.fs.selected_file_index as usize;
        if self.fs.erase_delay_timer != 0 {
            self.fs.erase_delay_timer -= 1;
            if self.fs.erase_delay_timer == 0 {
                self.sfx(NA_SE_OC_ABYSS);
            }
            return;
        }
        if self.fs.action_timer == 8 {
            self.fs.erase_fall_speed = 1;
        }
        // (`actionTimer != 0` always holds here.)
        self.cross_fade_title();
        self.fs.file_info_alpha[k] -= 25;
        self.fs.action_button_alpha[FS_BTN_ACTION_YES] -= 25;
        self.fs.action_button_alpha[FS_BTN_ACTION_QUIT] -= 25;
        self.fs.file_names_y[k] -= self.fs.erase_fall_speed;
        self.fs.erase_fall_speed += 2;
        if self.timer_done() {
            self.with_sram(sram_erase_save);
            self.fs.show_next_title();
            self.fs.connector_alpha[k] = 0;
            self.fs.file_info_alpha[k] = 0;
            self.fs.name_box_alpha[k] = 0;
            self.fs.action_button_alpha[FS_BTN_ACTION_YES] = 0;
            self.fs.action_button_alpha[FS_BTN_ACTION_QUIT] = 0;
            self.fs.config_mode += 1;
            self.fs.action_timer = 90;
        }
    }

    /// `FileSelect_EraseAnim2`.
    pub(super) fn erase_anim2(&mut self) {
        if self.pressed_any(BTN_A | BTN_B | BTN_START) || self.timer_done() {
            self.fs.button_y_offsets[3] = 0;
            self.fs.action_timer = 8;
            self.fs.next_title_label = FS_TITLE_SELECT_FILE;
            self.fs.config_mode += 1;
            self.sfx(NA_SE_SY_FSEL_CLOSE);
        }
    }

    /// `FileSelect_EraseAnim3`.
    pub(super) fn erase_anim3(&mut self) {
        self.step_buttons([0; 5]);
        for i in 0..3 {
            self.fade_file(i, 25, 31);
        }
        let k = self.fs.selected_file_index as usize;
        self.fs.file_button_alpha[k] = self.fs.file_button_alpha[k].min(200);
        self.cross_fade_title();
        if self.timer_done() {
            self.fs.file_names_y[k] = 0;
            self.reset_highlight();
            self.fs.action_button_alpha[FS_BTN_ACTION_COPY] = 200;
            self.fs.action_button_alpha[FS_BTN_ACTION_YES] = 0;
            self.fs.action_button_alpha[FS_BTN_ACTION_QUIT] = 0;
            self.fs.show_next_title();
            self.fs.config_mode = CM_MAIN_MENU;
        }
        self.main_buttons_as_copy();
    }

    /// `FileSelect_ExitEraseToMain`.
    pub(super) fn exit_erase_to_main(&mut self) {
        self.step_buttons([0; 5]);
        let fs = &mut *self.fs;
        fs.action_button_alpha[FS_BTN_ACTION_COPY] += 25;
        fs.action_button_alpha[FS_BTN_ACTION_QUIT] = (fs.action_button_alpha[FS_BTN_ACTION_QUIT] - 50).max(0);
        self.cross_fade_title();
        if self.timer_done() {
            self.reset_highlight();
            self.fs.action_button_alpha[FS_BTN_ACTION_COPY] = 200;
            self.fs.action_button_alpha[FS_BTN_ACTION_QUIT] = 0;
            self.fs.show_next_title();
            self.fs.config_mode = CM_MAIN_MENU;
        }
        self.main_buttons_as_copy();
    }
}
