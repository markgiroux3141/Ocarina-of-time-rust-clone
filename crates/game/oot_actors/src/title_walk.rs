//! The `title` script: from the title screen into a new file, by every one of the file select's menus
//! (docs/GAME-14-the-title-screen-and-the-file-select.md). It steers by the file select's state, so
//! each step waits for the menu it needs; everything it does is on the pad.
//!
//! On a blank SRAM: Start twice (the logo shown at once, then on); file 1 named "Li" on the keyboard;
//! the options (the sound to mono); file 1 copied to file 2, file 2 erased; file 1 opened.

use anyhow::{Result, bail};
use eng_input::pad::{BTN_A, BTN_B, BTN_START, PadState};
use oot_game::file_select::*;
use oot_game::play::PlayState;

/// What the pad does next, once the file select is in a mode.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Do {
    /// Wait for this `configMode`, in `FS_MENU_MODE_CONFIG`.
    Config(i16),
    /// Wait for this `selectMode`, in `FS_MENU_MODE_SELECT`.
    Select(i16),
    Press(u16),
    /// The stick pushed for a frame.
    Stick(i8, i8),
    /// Wait for `buttonIndex` (or `confirmButtonIndex`) by pushing the stick down.
    Button(i16),
    Confirm(i16),
    /// Push the stick right to this key.
    Key(i16),
}

use Do::*;

/// The keyboard's keys: thirteen a row, the capitals first.
const KEY_L: i16 = 11;
const KEY_SMALL_I: i16 = 34;

const STEPS: &[Do] = &[
    // File 1, empty: its name.
    Config(CM_MAIN_MENU),
    Press(BTN_A),
    Config(CM_NAME_ENTRY),
    Key(KEY_L),
    Press(BTN_A),
    Stick(0, -80),
    Stick(0, -80),
    Key(KEY_SMALL_I),
    Press(BTN_A),
    // The cursor to "End", and pressed.
    Press(BTN_START),
    Press(BTN_A),
    // The options: the sound's next setting, and back.
    Config(CM_MAIN_MENU),
    Button(FS_BTN_MAIN_OPTIONS),
    Press(BTN_A),
    Config(CM_OPTIONS_MENU),
    Stick(80, 0),
    Press(BTN_B),
    // File 1 copied to file 2.
    Config(CM_MAIN_MENU),
    Button(FS_BTN_MAIN_COPY),
    Press(BTN_A),
    Config(CM_SELECT_COPY_SOURCE),
    Button(0),
    Press(BTN_A),
    Config(CM_SELECT_COPY_DEST),
    Button(1),
    Press(BTN_A),
    Config(CM_COPY_CONFIRM),
    Button(FS_BTN_CONFIRM_YES),
    Press(BTN_A),
    // "File copied" waits for a button.
    Config(CM_COPY_ANIM_4),
    Press(BTN_A),
    // File 2 erased.
    Config(CM_MAIN_MENU),
    Button(FS_BTN_MAIN_ERASE),
    Press(BTN_A),
    Config(CM_ERASE_SELECT),
    Button(1),
    Press(BTN_A),
    Config(CM_ERASE_CONFIRM),
    Button(FS_BTN_CONFIRM_YES),
    Press(BTN_A),
    Config(CM_ERASE_ANIM_2),
    Press(BTN_A),
    // File 1 opened.
    Config(CM_MAIN_MENU),
    Button(0),
    Press(BTN_A),
    Select(SM_CONFIRM_FILE),
    Confirm(FS_BTN_CONFIRM_YES),
    Press(BTN_A),
];

/// The most frames a step may take, and the frames played once the file is open.
const STEP_LIMIT: u32 = 200;
const AFTER: u32 = 60;
/// The title screen's frames before each press.
const TITLE_WAIT: u32 = 40;

#[derive(Debug, Clone, Default)]
pub struct TitleWalk {
    step: usize,
    /// The frames since the step began.
    wait: u32,
    /// The pad was pressed last frame: let go first.
    release: bool,
    /// Whether the file select has been.
    seen: bool,
    presses: u32,
    /// Each step's end, by frame, and the frames so far.
    done: Vec<(usize, u32)>,
    frame: u32,
}

impl TitleWalk {
    /// The next frame's pad, or `None` when done.
    pub fn next(&mut self, w: &PlayState) -> Result<Option<PadState>> {
        self.frame += 1;
        self.wait += 1;
        let idle = PadState::default();
        let Some(fs) = &w.file_select else {
            if !self.seen {
                if self.wait > TITLE_WAIT && self.presses < 2 {
                    self.wait = 0;
                    self.presses += 1;
                    return Ok(Some(PadState { button: BTN_START, ..idle }));
                }
                if self.wait > STEP_LIMIT {
                    bail!("the title screen didn't go on to the file select");
                }
                return Ok(Some(idle));
            }
            if self.step < STEPS.len() {
                bail!("the file select ended at step {} ({:?})", self.step, STEPS[self.step]);
            }
            return Ok((self.wait <= AFTER).then_some(idle));
        };
        self.seen = true;
        if self.release {
            self.release = false;
            return Ok(Some(idle));
        }
        loop {
            let Some(&step) = STEPS.get(self.step) else {
                self.wait = 0;
                return Ok(Some(idle));
            };
            if self.wait > STEP_LIMIT {
                bail!("step {} ({step:?}) stopped at menu mode {}, config mode {}, select mode {}, button {}", self.step, fs.menu_mode, fs.config_mode, fs.select_mode, fs.button_index);
            }
            let push = |x: i8, y: i8| PadState { stick_x: x, stick_y: y, ..idle };
            let (done, pad) = match step {
                Config(m) => (fs.menu_mode == FS_MENU_MODE_CONFIG && fs.config_mode == m, idle),
                Select(m) => (fs.menu_mode == FS_MENU_MODE_SELECT && fs.select_mode == m, idle),
                Button(b) => (fs.button_index == b, push(0, -80)),
                Confirm(b) => (fs.confirm_button_index == b, push(0, -80)),
                Key(k) => (fs.char_index == k, push(80, 0)),
                Press(b) => {
                    self.advance();
                    self.release = true;
                    return Ok(Some(PadState { button: b, ..idle }));
                }
                Stick(x, y) => {
                    self.advance();
                    self.release = true;
                    return Ok(Some(push(x, y)));
                }
            };
            if !done {
                self.release = pad != idle;
                return Ok(Some(pad));
            }
            self.advance();
        }
    }

    fn advance(&mut self) {
        self.done.push((self.step, self.frame));
        self.step += 1;
        self.wait = 0;
    }

    /// Whether every step was done.
    pub fn finished(&self) -> bool {
        self.step == STEPS.len()
    }

    /// The menus' frames, and where the game is.
    pub fn steps(&self, w: &PlayState) -> String {
        let modes: Vec<String> = self.done.iter().filter(|(i, _)| matches!(STEPS[*i], Config(_) | Select(_))).map(|(i, f)| format!("{:?} at frame {f}", STEPS[*i])).collect();
        format!("{}; file {}, entrance {:#x}, {} SRAM writes", modes.join(", "), w.save.file_num + 1, w.save.entrance_index, w.sram.writes)
    }
}
