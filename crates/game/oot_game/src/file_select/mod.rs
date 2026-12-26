//! The file select (`ovl_file_choose`: `z_file_choose.c`, `z_file_copy_erase.c`,
//! `z_file_nameset.c`; docs/adr/0101-the-title-screen-and-the-file-select.md): the three files'
//! menu in the sky, copying and erasing, the name entry, the options, a file opened. Its game state
//! is `crate::game_state`'s: a play state with no scene runs [`FileSelect::main`] each frame.
//!
//! - `choose`: the main menu and the file's details; `copy_erase`: those two menus; `nameset`: the
//!   name entry and the options; `draw`: the window and what it shows. `FileSelect_Main` updates and
//!   draws in one call, and so do these: the draw's quads go to `FileSelectState::gfx`
//!   (`crate::kaleido::gfx::KaleidoGfx`, the pause menu's recorder: the C draws both the same way).
//! - The C's debug registers (`XREG`, `VREG`, `WREG`, `ZREG`), which nothing changes here, are the
//!   constants `FileSelect_InitContext` gives them.
//! - English only (`gSaveContext.language`'s other labels aren't in the pack), no 64DD
//!   (`n64ddFlag` 0).
//!
//! **Without the screens** ([`load_game`], [`new_game`]: the game's and the sandbox's `--file N` and
//! `--new-file`, the console's reset): what the title screen and the file select do to the save,
//! around `crate::sram`: the title's `Sram_InitSram`, the file select's `Sram_VerifyAndLoadAllSaves`,
//! then `Sram_InitSave` for a new file and `FileSelect_LoadGame` ([`file_select_load_game`]).
//!
//! **File 1.** In this debug ROM (`DEBUG_FEATURES`) file 1 is the debug save, and opening it goes to
//! the map select (`z_select.c`, not ported). Here file 1 is a file like the others, as in the retail
//! game, unless [`FileSelectState::debug_features`] is set: `--file 1 --entrance X` does, and
//! `X` is then the map select's pick ([`map_select_load_game`]).

mod choose;
mod copy_erase;
pub mod draw;
mod nameset;

use eng_input::pad::Input;

use crate::audio::sfx::*;
use crate::audio::{GameAudio, NA_BGM_FILE_SELECT, SEQ_PLAYER_BGM_MAIN};
use crate::kaleido::gfx::{KaleidoGfx, Vtx};
use crate::save::*;
use crate::sram::*;

/// `MenuMode` (`file_select.h`).
pub const FS_MENU_MODE_INIT: i16 = 0;
pub const FS_MENU_MODE_CONFIG: i16 = 1;
pub const FS_MENU_MODE_SELECT: i16 = 2;

/// `ConfigMode` (`file_select.h`).
pub const CM_FADE_IN_START: i16 = 0;
pub const CM_FADE_IN_END: i16 = 1;
pub const CM_MAIN_MENU: i16 = 2;
pub const CM_SETUP_COPY_SOURCE: i16 = 3;
pub const CM_SELECT_COPY_SOURCE: i16 = 4;
pub const CM_SETUP_COPY_DEST_1: i16 = 5;
pub const CM_SETUP_COPY_DEST_2: i16 = 6;
pub const CM_SELECT_COPY_DEST: i16 = 7;
pub const CM_EXIT_TO_COPY_SOURCE_1: i16 = 8;
pub const CM_EXIT_TO_COPY_SOURCE_2: i16 = 9;
pub const CM_SETUP_COPY_CONFIRM_1: i16 = 10;
pub const CM_SETUP_COPY_CONFIRM_2: i16 = 11;
pub const CM_COPY_CONFIRM: i16 = 12;
pub const CM_RETURN_TO_COPY_DEST: i16 = 13;
pub const CM_COPY_ANIM_1: i16 = 14;
pub const CM_COPY_ANIM_2: i16 = 15;
pub const CM_COPY_ANIM_3: i16 = 16;
pub const CM_COPY_ANIM_4: i16 = 17;
pub const CM_COPY_ANIM_5: i16 = 18;
pub const CM_COPY_RETURN_MAIN: i16 = 19;
pub const CM_SETUP_ERASE_SELECT: i16 = 20;
pub const CM_ERASE_SELECT: i16 = 21;
pub const CM_SETUP_ERASE_CONFIRM_1: i16 = 22;
pub const CM_SETUP_ERASE_CONFIRM_2: i16 = 23;
pub const CM_ERASE_CONFIRM: i16 = 24;
pub const CM_EXIT_TO_ERASE_SELECT_1: i16 = 25;
pub const CM_EXIT_TO_ERASE_SELECT_2: i16 = 26;
pub const CM_ERASE_ANIM_1: i16 = 27;
pub const CM_ERASE_ANIM_2: i16 = 28;
pub const CM_ERASE_ANIM_3: i16 = 29;
pub const CM_EXIT_ERASE_TO_MAIN: i16 = 30;
pub const CM_ROTATE_TO_NAME_ENTRY: i16 = 32;
pub const CM_NAME_ENTRY: i16 = 33;
pub const CM_START_NAME_ENTRY: i16 = 34;
pub const CM_NAME_ENTRY_TO_MAIN: i16 = 35;
pub const CM_MAIN_TO_OPTIONS: i16 = 36;
pub const CM_OPTIONS_MENU: i16 = 37;
pub const CM_START_OPTIONS: i16 = 38;
pub const CM_OPTIONS_TO_MAIN: i16 = 39;
pub const CM_UNUSED_DELAY: i16 = 40;

/// `SelectMode` (`file_select.h`); 7 is `SM_LOAD_GAME`.
pub const SM_FADE_MAIN_TO_SELECT: i16 = 0;
pub const SM_MOVE_FILE_TO_TOP: i16 = 1;
pub const SM_FADE_IN_FILE_INFO: i16 = 2;
pub const SM_CONFIRM_FILE: i16 = 3;
pub const SM_FADE_OUT_FILE_INFO: i16 = 4;
pub const SM_MOVE_FILE_TO_SLOT: i16 = 5;
pub const SM_FADE_OUT: i16 = 6;

/// `TitleLabel` (`file_select.h`).
pub const FS_TITLE_SELECT_FILE: i16 = 0;
pub const FS_TITLE_OPEN_FILE: i16 = 1;
pub const FS_TITLE_COPY_FROM: i16 = 2;
pub const FS_TITLE_COPY_TO: i16 = 3;
pub const FS_TITLE_COPY_CONFIRM: i16 = 4;
pub const FS_TITLE_COPY_COMPLETE: i16 = 5;
pub const FS_TITLE_ERASE_FILE: i16 = 6;
pub const FS_TITLE_ERASE_CONFIRM: i16 = 7;
pub const FS_TITLE_ERASE_COMPLETE: i16 = 8;

/// `WarningLabel` (`file_select.h`).
pub const FS_WARNING_NONE: i16 = -1;
pub const FS_WARNING_NO_FILE_COPY: i16 = 0;
pub const FS_WARNING_NO_FILE_ERASE: i16 = 1;
pub const FS_WARNING_NO_EMPTY_FILES: i16 = 2;
pub const FS_WARNING_FILE_EMPTY: i16 = 3;
pub const FS_WARNING_FILE_IN_USE: i16 = 4;

/// `MainMenuButtonIndex`, `CopyMenuButtonIndex`, `EraseMenuButtonIndex`, `ConfirmButtonIndex`
/// (`file_select.h`), as `buttonIndex` and `confirmButtonIndex` hold them.
pub const FS_BTN_MAIN_FILE_3: i16 = 2;
pub const FS_BTN_MAIN_COPY: i16 = 3;
pub const FS_BTN_MAIN_ERASE: i16 = 4;
pub const FS_BTN_MAIN_OPTIONS: i16 = 5;
pub const FS_BTN_COPY_QUIT: i16 = 3;
pub const FS_BTN_ERASE_QUIT: i16 = 3;
pub const FS_BTN_CONFIRM_YES: i16 = 0;
pub const FS_BTN_CONFIRM_QUIT: i16 = 1;
/// `SelectMenuButtonIndex`'s "Yes" and "Quit", in `buttonYOffsets`; `ActionButtonIndex`, in
/// `actionButtonAlpha`.
pub const FS_BTN_SELECT_YES: usize = 3;
pub const FS_BTN_SELECT_QUIT: usize = 4;
pub const FS_BTN_ACTION_COPY: usize = 0;
pub const FS_BTN_ACTION_ERASE: usize = 1;
pub const FS_BTN_ACTION_YES: usize = 2;
pub const FS_BTN_ACTION_QUIT: usize = 3;

/// `KeyboardButton`, `CharPage` (`file_select.h`).
pub const FS_KBD_BTN_HIRA: i16 = 0;
pub const FS_KBD_BTN_KATA: i16 = 1;
pub const FS_KBD_BTN_ENG: i16 = 2;
pub const FS_KBD_BTN_BACKSPACE: i16 = 3;
pub const FS_KBD_BTN_END: i16 = 4;
pub const FS_KBD_BTN_NONE: i16 = 99;
pub const FS_CHAR_PAGE_ENG: i16 = 2;

/// `SettingIndex` (`file_select.h`): `FS_SETTING_AUDIO`; the other is `FS_SETTING_TARGET`.
pub const FS_SETTING_AUDIO: u8 = 0;

// The registers FileSelect_InitContext sets, by their numbers.
const VREG_1: i16 = 5;
const VREG_2: i16 = 4;
const VREG_10: i16 = 10;
const VREG_16: i16 = 25;
const XREG_36: i16 = 20;
const ZREG_10: i16 = -10;
const ZREG_13: i16 = -700;

/// `ovl_file_choose`'s data the pack holds (`table/file_select`), read from the ROM's overlay.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FileSelectTables {
    /// `gNameEntryVtx`: the "Name?" label, three buttons this version doesn't draw, "Backspace" and
    /// "End".
    pub name_entry_vtx: Vec<Vtx>,
    /// `gOptionsMenuHeadersVtx`, `gOptionsMenuSettingsVtx`.
    pub options_headers_vtx: Vec<Vtx>,
    pub options_settings_vtx: Vec<Vtx>,
    /// `gOptionsDividerSoundVtx`, `gOptionsDividerZTargetVtx`, `gOptionsDividerBrightnessVtx`.
    pub options_divider_vtx: [Vec<Vtx>; 3],
    /// `gCharPageEng`: the keyboard's 65 characters, as filename codes.
    pub char_page_eng: Vec<i16>,
}

/// `FileSelectState` (`file_select_state.h`), with the overlay's statics and registers that move.
#[derive(Debug, Clone, Default)]
pub struct FileSelectState {
    pub sram_ctx: SramContext,
    pub n64dd_flag: u8,
    /// What the menu shows of each file (`FileSelectState::read_slot`).
    pub deaths: [u16; 3],
    pub file_names: [[u8; 8]; 3],
    pub health_capacities: [u16; 3],
    pub quest_items: [u32; 3],
    pub n64dd_flags: [i16; 3],
    pub defense: [i8; 3],
    pub health: [u16; 3],
    pub button_index: i16,
    pub confirm_button_index: i16,
    pub menu_mode: i16,
    pub config_mode: i16,
    pub prev_config_mode: i16,
    pub next_config_mode: i16,
    pub select_mode: i16,
    pub selected_file_index: i16,
    pub file_names_y: [i16; 3],
    pub action_timer: i16,
    pub button_y_offsets: [i16; 6],
    pub copy_dest_file_index: i16,
    pub warning_label: i16,
    pub warning_button_index: i16,
    pub title_label: i16,
    pub next_title_label: i16,
    pub window_color: [i16; 3],
    pub title_alpha: [i16; 2],
    pub window_alpha: i16,
    pub file_button_alpha: [i16; 3],
    pub name_box_alpha: [i16; 3],
    pub name_alpha: [i16; 3],
    pub connector_alpha: [i16; 3],
    pub file_info_alpha: [i16; 3],
    pub action_button_alpha: [i16; 4],
    pub option_button_alpha: i16,
    pub name_entry_box_alpha: i16,
    pub controls_alpha: i16,
    pub empty_file_text_alpha: i16,
    pub highlight_color: [i16; 4],
    pub highlight_pulse_dir: i16,
    pub confirm_button_tex_indices: [i16; 2],
    pub input_timer_x: i16,
    pub input_timer_y: i16,
    pub stick_x_dir: i16,
    pub stick_y_dir: i16,
    pub stick_adj_x: i16,
    pub stick_adj_y: i16,
    pub name_entry_box_pos_x: i16,
    pub window_pos_x: i16,
    pub window_rot: f32,
    pub kbd_button: i16,
    pub char_page: i16,
    pub char_bg_alpha: i16,
    pub char_index: i16,
    pub kbd_x: i16,
    pub kbd_y: i16,
    pub new_file_name_char_count: i16,
    /// The column left on each button of the keyboard's last row, by button.
    pub unk_1cad6: [i16; 5],
    /// `sScreenFillAlpha`: the black over the screen.
    pub screen_fill_alpha: i16,
    /// `XREG(35)`: the frames left of the highlight's pulse.
    pub xreg35: i16,
    /// `sEraseDelayTimer`, and the falling file's speed (`D_80813800`).
    pub erase_delay_timer: i16,
    pub erase_fall_speed: i16,
    /// `sSelectedSetting`.
    pub selected_setting: u8,
    /// `FileSelect_DrawOptionsImpl`'s statics: the setting's colours pulse.
    pub options_cursor: OptionsCursor,
    /// `ZREG(11)`: the sky's turn; and the eye it was drawn from this frame.
    pub zreg11: i16,
    pub sky_eye: [f32; 3],
    /// `state.running`: cleared once a file is loaded.
    pub running: bool,
    /// The debug ROM's file 1 (see the module's notes).
    pub debug_features: bool,
    /// What this frame drew.
    pub gfx: KaleidoGfx,
}

/// `cursorPrimRed` to `cursorFlashTimer` (`FileSelect_DrawOptionsImpl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptionsCursor {
    pub prim: [i16; 3],
    pub env: [i16; 3],
    pub pulse_dir: usize,
    pub flash_timer: i16,
}

impl Default for OptionsCursor {
    fn default() -> OptionsCursor {
        OptionsCursor { prim: [255; 3], env: [0; 3], pulse_dir: 1, flash_timer: 20 }
    }
}

impl FileSelectState {
    /// The next title label takes the title's place, full.
    fn show_next_title(&mut self) {
        self.title_label = self.next_title_label;
        self.title_alpha = [255, 0];
    }

    /// `FileSelect_Init`: `FileSelect_InitContext` (its fields; the sky is `crate::game_state`'s),
    /// then the audio heap reset and the file select's music, without its harp intro.
    pub fn init(save: &mut SaveContext, sram: &Sram, audio: &mut GameAudio) -> FileSelectState {
        let mut fs = FileSelectState {
            sram_ctx: SramContext::sram_alloc(),
            confirm_button_tex_indices: [2, 3],
            title_label: FS_TITLE_SELECT_FILE,
            next_title_label: FS_TITLE_OPEN_FILE,
            highlight_pulse_dir: 1,
            highlight_color: [155, 255, 255, 70],
            kbd_button: FS_KBD_BTN_NONE,
            window_color: [100, 150, 255],
            window_pos_x: 6,
            action_timer: 8,
            warning_label: FS_WARNING_NONE,
            unk_1cad6: [0, 3, 6, 8, 10],
            screen_fill_alpha: 255,
            xreg35: 20,
            erase_delay_timer: 15,
            running: true,
            ..Default::default()
        };
        save.skybox_time = crate::env::clock_time(0, 0) as u16;
        save.day_time = crate::env::clock_time(0, 0) as u16;
        save.button_status = [crate::interface::BTN_ENABLED; 5];
        sram.read(0, &mut fs.sram_ctx.read_buff);
        save.language = fs.sram_ctx.read_buff[SRAM_HEADER_LANGUAGE];
        if save.language >= LANGUAGE_MAX {
            save.language = LANGUAGE_ENG;
            fs.sram_ctx.read_buff[SRAM_HEADER_LANGUAGE] = save.language;
        }
        // SEQCMD_RESET_AUDIO_HEAP(0, 10).
        audio.queue_seq_cmd((0xF << 28) | 10);
        audio.audio_play_sequence_with_seq_player_io(SEQ_PLAYER_BGM_MAIN, NA_BGM_FILE_SELECT, 0, 7, 1);
        fs
    }
}

/// `FileSelectState` at work: the state, and what the C reaches through the globals.
pub struct FileSelect<'a> {
    pub fs: &'a mut FileSelectState,
    pub save: &'a mut SaveContext,
    pub sram: &'a mut Sram,
    pub audio: &'a mut GameAudio,
    pub rumble: &'a mut crate::rumble::RumbleMgr,
    pub input: Input,
    pub tables: &'a FileSelectTables,
}

/// A step of a menu's cursor: up to the button before, past the first to `last`; down to the next,
/// past `last` to the first.
fn wrap_index(i: i16, up: bool, last: i16) -> i16 {
    if up {
        if i - 1 < 0 { last } else { i - 1 }
    } else if i + 1 > last {
        0
    } else {
        i + 1
    }
}

/// One axis of `FileSelect_Main`'s stick: the frame it's pushed past 30, then after 10 frames held
/// every third one; between them 0.
fn repeat_stick(adj: &mut i16, dir: &mut i16, timer: &mut i16) {
    let d = if *adj < -30 {
        -1
    } else if *adj > 30 {
        1
    } else {
        *dir = 0;
        return;
    };
    if *dir == d {
        *timer -= 1;
        if *timer < 0 {
            *timer = 2;
        } else {
            *adj = 0;
        }
    } else {
        *timer = 10;
        *dir = d;
    }
}

impl FileSelect<'_> {
    /// `SLOT_OCCUPIED(&this->sramCtx, i)`.
    fn occupied(&self, i: usize) -> bool {
        slot_occupied(&self.fs.sram_ctx.read_buff, i)
    }

    /// `CHECK_BTN_ALL(input->press.button, b)`.
    fn pressed(&self, b: u16) -> bool {
        self.input.press.held(b)
    }

    /// `CHECK_BTN_ANY(input->press.button, mask)`.
    fn pressed_any(&self, mask: u16) -> bool {
        self.input.press.button & mask != 0
    }

    /// `SFX_PLAY_CENTERED(id)`.
    fn sfx(&mut self, id: u16) {
        self.audio.play_sfx_centered(id);
    }

    /// One of `z_sram.c`'s functions on `this` and its `sramCtx`.
    fn with_sram(&mut self, f: fn(&mut FileSelectState, &mut SaveContext, &mut SramContext, &mut Sram)) {
        let mut ctx = std::mem::take(&mut self.fs.sram_ctx);
        f(self.fs, self.save, &mut ctx, self.sram);
        self.fs.sram_ctx = ctx;
    }

    /// `FileSelect_Main`: the stick, the highlight's pulse, the mode's update, then its draw.
    pub fn main(&mut self) {
        self.fs.gfx = KaleidoGfx::default();
        self.fs.n64dd_flag = 0;
        self.fs.stick_adj_x = self.input.rel.stick_x as i16;
        self.fs.stick_adj_y = self.input.rel.stick_y as i16;
        let fs = &mut *self.fs;
        repeat_stick(&mut fs.stick_adj_x, &mut fs.stick_x_dir, &mut fs.input_timer_x);
        repeat_stick(&mut fs.stick_adj_y, &mut fs.stick_y_dir, &mut fs.input_timer_y);
        self.fs.empty_file_text_alpha = 0;
        self.pulsate_cursor();
        match self.fs.menu_mode {
            FS_MENU_MODE_INIT => self.init_mode_update(),
            FS_MENU_MODE_CONFIG => self.config_mode_update(),
            _ => self.select_mode_update(),
        }
        match self.fs.menu_mode {
            // FileSelect_InitModeDraw: nothing.
            FS_MENU_MODE_INIT => {}
            FS_MENU_MODE_CONFIG => self.config_mode_draw(),
            _ => self.select_mode_draw(),
        }
    }
}

/// Why a file can't be loaded or made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// Only files 1 to 3 exist.
    NoSuchFile(usize),
    /// The file is empty (`SLOT_OCCUPIED`): the file select would make a new one.
    Empty(usize),
    /// The file holds a save: the file select only names new files in empty ones.
    Occupied(usize),
}

impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileError::NoSuchFile(n) => write!(f, "there is no file {n}: the files are 1, 2 and 3"),
            FileError::Empty(n) => write!(f, "file {n} is empty: make it with --new-file"),
            FileError::Occupied(n) => write!(f, "file {n} holds a save: a new file needs an empty one (ootx sram erase {n})"),
        }
    }
}

impl std::error::Error for FileError {}

/// The name [`new_game`] gives a new file: "LINK" (`FILENAME_UPPERCASE`).
pub const NEW_FILE_NAME: [u8; 8] = [0x15, 0x12, 0x17, 0x14, FILENAME_SPACE, FILENAME_SPACE, FILENAME_SPACE, FILENAME_SPACE];

/// `HUD_VISIBILITY_ALL`, `NEXT_CS_INDEX_NONE` (`save.h`).
const HUD_VISIBILITY_ALL: u16 = 50;
const NEXT_CS_INDEX_NONE: u16 = 0xFFEF;

/// The title screen's and the file select's work on `sram`: the save as `SaveContext_Init` leaves
/// it, `Sram_InitSram`, `Sram_Alloc` and `Sram_VerifyAndLoadAllSaves` (`debug_features`: see the
/// module's notes).
pub fn title_and_file_select(sram: &mut Sram, debug_features: bool) -> (SaveContext, SramContext, FileSelectState) {
    let mut save = SaveContext::blank(0, false, 0);
    let mut sram_ctx = SramContext::sram_alloc();
    sram_init_sram(&mut save, &mut sram_ctx, sram, false);
    let mut file_select = FileSelectState { debug_features, ..Default::default() };
    sram_verify_and_load_all_saves(&mut file_select, &mut save, &mut sram_ctx, sram);
    (save, sram_ctx, file_select)
}

fn check_file(file: usize) -> Result<(), FileError> {
    if !(1..=3).contains(&file) {
        return Err(FileError::NoSuchFile(file));
    }
    Ok(())
}

/// File `file` (1 to 3) loaded from `sram` as the file select loads it; file 1 with
/// `map_select_entrance` as the debug ROM's: through the map select, entering by it.
pub fn load_game(sram: &mut Sram, file: usize, map_select_entrance: Option<u16>) -> Result<SaveContext, FileError> {
    check_file(file)?;
    let (mut save, sram_ctx, _) = title_and_file_select(sram, map_select_entrance.is_some());
    if !slot_occupied(&sram_ctx.read_buff, file - 1) {
        return Err(FileError::Empty(file));
    }
    file_select_load_game(&mut save, &sram_ctx, file - 1);
    if let Some(entrance) = map_select_entrance.filter(|_| file == 1) {
        map_select_load_game(&mut save, entrance);
    }
    Ok(save)
}

/// A new file in the empty file `file` (1 to 3) as the name entry makes it (named "LINK":
/// `gSaveContext.fileNum`, then `Sram_InitSave` with `dayTime` kept round it), then loaded as
/// [`load_game`] loads it.
pub fn new_game(sram: &mut Sram, file: usize, map_select_entrance: Option<u16>) -> Result<SaveContext, FileError> {
    check_file(file)?;
    let (mut save, mut sram_ctx, mut file_select) = title_and_file_select(sram, map_select_entrance.is_some());
    if slot_occupied(&sram_ctx.read_buff, file - 1) {
        return Err(FileError::Occupied(file));
    }
    file_select.button_index = (file - 1) as i16;
    file_select.file_names[file - 1] = NEW_FILE_NAME;
    save.file_num = (file - 1) as i32;
    let day_time = save.day_time;
    sram_init_save(&mut file_select, &mut save, &mut sram_ctx, sram);
    save.day_time = day_time;
    file_select_load_game(&mut save, &sram_ctx, file - 1);
    if let Some(entrance) = map_select_entrance.filter(|_| file == 1) {
        map_select_load_game(&mut save, entrance);
    }
    Ok(save)
}

/// `FileSelect_LoadGame` (`z_file_choose.c`): `fileNum`, `Sram_OpenSave`, `GAMEMODE_NORMAL`
/// (file 1, `DEBUG_FEATURES`: on to the map select; the others to `Play_Init`), then the
/// resets: the respawn, the music, the title card, the event flags, the HUD, the transition and
/// cutscene, every button enabled, the magic to grow back, `naviTimer`, and B's sword.
pub fn file_select_load_game(save: &mut SaveContext, sram_ctx: &SramContext, button_index: usize) {
    // (NA_SE_SY_FSEL_DECIDE_L: the file select's.)
    save.file_num = button_index as i32;
    sram_open_save(save, sram_ctx);
    save.game_mode = GAMEMODE_NORMAL;
    save.respawn[RESPAWN_MODE_DOWN].entrance_index = ENTR_LOAD_OPENING;
    save.respawn_flag = 0;
    save.seq_id = crate::audio::NA_BGM_DISABLED as u8;
    save.nature_ambience_id = crate::audio::NATURE_ID_DISABLED;
    save.show_title_card = true;
    save.dog_params = 0;
    save.timer_state = crate::save::TIMER_STATE_OFF;
    save.sub_timer_state = crate::save::SUBTIMER_STATE_OFF;
    save.event_inf = [0; 4];
    save.prev_hud_visibility_mode = HUD_VISIBILITY_ALL;
    save.nayrus_love_timer = 0;
    save.health_accumulator = 0;
    save.magic_state = crate::magic::MAGIC_STATE_IDLE;
    save.prev_magic_state = crate::magic::MAGIC_STATE_IDLE;
    save.forced_seq_id = crate::audio::NA_BGM_GENERAL_SFX;
    save.skybox_time = crate::env::clock_time(0, 0) as u16;
    save.next_transition_type = TRANS_NEXT_TYPE_DEFAULT;
    save.next_cutscene_index = NEXT_CS_INDEX_NONE;
    save.cutscene_trigger = 0;
    save.chamber_cutscene_num = crate::save::CHAMBER_CS_FOREST;
    save.next_day_time = crate::clock::NEXT_TIME_NONE;
    save.retain_weather_mode = false;
    save.button_status = [crate::interface::BTN_ENABLED; 5];
    save.force_rising_button_alphas = 0;
    save.next_hud_visibility_mode = 0;
    save.hud_visibility_mode = 0;
    save.hud_visibility_mode_timer = 0;
    // magicCapacity 0, magicFillTarget the saved magic: the meter grows back to it.
    save.magic_capacity = 0;
    save.magic_fill_target = save.magic as i16;
    save.magic_level = 0;
    save.magic = 0;
    save.navi_timer = 0;
    if !matches!(save.equips.button_items[0], crate::item::ITEM_SWORD_KOKIRI | crate::item::ITEM_SWORD_MASTER | crate::item::ITEM_SWORD_BIGGORON | crate::item::ITEM_GIANTS_KNIFE) {
        save.equips.button_items[0] = crate::item::ITEM_NONE;
        let sword_equip_value = (crate::item::EQUIP_MASKS[crate::item::EQUIP_TYPE_SWORD] & save.equips.equipment) >> (crate::item::EQUIP_TYPE_SWORD * 4);
        save.equips.equipment &= crate::item::EQUIP_NEG_MASKS[crate::item::EQUIP_TYPE_SWORD];
        // @bug (game): swordEquipValue is 0 with no sword worn (a new file's), and
        // OWNED_EQUIP_FLAG(EQUIP_TYPE_SWORD, -1) reads gBitFlags[-1], the word before the table in
        // `code`: 0 in this ROM (gBitFlags at ROM 0xB9E2C0), and nothing changes.
        if sword_equip_value != 0 {
            save.inventory.equipment ^= crate::item::owned_equip_flag(crate::item::EQUIP_TYPE_SWORD, sword_equip_value - 1);
        }
    }
}

/// `MapSelect_LoadGame` (`z_select.c`) after file 1's load: the save kept (the map select's own
/// file, `fileNum` 0xFF, is `SaveContext::debug`), every button enabled, the HUD's alpha types
/// cleared, the entrance picked, the respawn and the music reset, the title card shown.
pub fn map_select_load_game(save: &mut SaveContext, entrance_index: u16) {
    if save.file_num == 0xFF {
        save.init_debug_save();
        save.magic_level = 0;
        save.magic = 0;
    }
    save.button_status = [crate::interface::BTN_ENABLED; 5];
    save.force_rising_button_alphas = 0;
    save.next_hud_visibility_mode = 0;
    save.hud_visibility_mode = 0;
    save.hud_visibility_mode_timer = 0;
    // (SEQCMD_STOP_SEQUENCE(SEQ_PLAYER_BGM_MAIN, 0): the map select's music; gWeatherMode
    // WEATHER_MODE_CLEAR: a new play state's.)
    save.entrance_index = entrance_index;
    save.respawn_flag = 0;
    save.respawn[RESPAWN_MODE_DOWN].entrance_index = ENTR_LOAD_OPENING;
    save.seq_id = crate::audio::NA_BGM_DISABLED as u8;
    save.nature_ambience_id = crate::audio::NATURE_ID_DISABLED;
    save.show_title_card = true;
}
