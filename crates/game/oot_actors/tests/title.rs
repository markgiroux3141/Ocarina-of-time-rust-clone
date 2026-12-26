//! The title screen, the file select and the game states between them (GAME-14) against the C:
//! `En_Mag` (`z_en_mag.c`), `z_file_choose.c`, `z_file_copy_erase.c`, `z_file_nameset.c`,
//! `z_opening.c`, `Play_Init`'s and the game over's ways to the title.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, BTN_B, BTN_START, PadState};
use oot_actors::en_mag::{EnMag, MagState};
use oot_actors::title_walk::TitleWalk;
use oot_game::audio::GameAudio;
use oot_game::audio::sfx::*;
use oot_game::file_select::*;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::*;
use oot_game::sram::{SAVE_SIZE, SRAM_HEADER_SOUND, SRAM_SLOT_OFFSETS, Sram, slot_occupied};

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

const IDLE: PadState = PadState { button: 0, stick_x: 0, stick_y: 0 };

fn press(button: u16) -> PadState {
    PadState { button, ..IDLE }
}

/// One frame with `pad`, everything let go before it.
fn frame(w: &mut PlayState, pad: PadState) {
    w.tick_with(scripted_input(IDLE, pad));
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        frame(w, IDLE);
    }
}

fn title(a: &Arc<GameAssets>, sram: Sram) -> PlayState {
    let audio = GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    PlayState::title_screen(a.clone(), data().unwrap(), rules().unwrap(), sram, audio).expect("the title screen")
}

/// The file select on `sram`, in its main menu.
fn file_select(a: &Arc<GameAssets>, mut sram: Sram) -> PlayState {
    let mut audio = GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let save = oot_game::game_state::console_logo(&mut sram, &mut audio);
    let mut w = PlayState::file_select_init(a.clone(), data().unwrap(), rules().unwrap(), save, sram, audio);
    until(&mut w, 200, |w| fs(w).config_mode == CM_MAIN_MENU);
    w
}

fn fs(w: &PlayState) -> &FileSelectState {
    w.file_select.as_deref().expect("the file select")
}

/// Idles until `done`; the frames it took.
fn until(w: &mut PlayState, max: usize, done: impl Fn(&PlayState) -> bool) -> usize {
    for i in 0..max {
        if done(w) {
            return i;
        }
        frame(w, IDLE);
    }
    panic!("not in {max} frames");
}

fn find_mag(w: &PlayState) -> Option<&EnMag> {
    w.actors.all().into_iter().find_map(|h| w.actors.downcast::<EnMag>(h))
}

fn mag(w: &PlayState) -> &EnMag {
    find_mag(w).expect("En_Mag")
}

/// The sounds of the frame just run.
fn sfx(w: &PlayState) -> Vec<u16> {
    let now = w.audio.frames;
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|s| s.0 == now).map(|s| s.1).collect()
}

/// An SRAM with files 1 to `n` made ("LINK").
fn with_files(n: usize) -> Sram {
    let mut sram = Sram::default();
    for i in 1..=n {
        new_game(&mut sram, i, None).unwrap();
    }
    sram
}

#[test]
fn the_logo_fades_in_by_itself() {
    let Some(a) = assets() else { return };
    let mut w = title(&a, Sram::default());
    // TitleSetup_SetupTitleScreen: the debug save's entrance (Hyrule Field), adult, CS_INDEX_3: layer
    // 4 + 3. Play_Init: TRANS_TYPE_FADE_BLACK_SLOW whatever the entrance says.
    assert_eq!((w.save.game_mode, w.save.adult, w.save.scene_layer, w.scene_id), (GAMEMODE_TITLE_SCREEN, true, 7, 0x51));
    assert_eq!(w.transition.ty, oot_game::transition::TRANS_TYPE_FADE_BLACK_SLOW);
    // (It inits once its object is loaded.)
    until(&mut w, 600, |w| find_mag(w).is_some_and(|m| m.global_state == MagState::FadeIn));
    // From the next update on: effectAlpha 6.375 a frame passes 160 on the 26th (165.75), where
    // mainAlpha starts: 6 a frame to 210 is 35 frames, the 60th. subAlpha starts there, 2 a frame: 200
    // on the 159th. copyrightAlpha starts there, 6 a frame: over 255 after 43, on the 201st.
    idle(&mut w, 25);
    assert_eq!(mag(&w).main_alpha, 0.0);
    idle(&mut w, 1);
    assert_eq!((mag(&w).effect_alpha, mag(&w).main_alpha), (165.75, 6.0));
    idle(&mut w, 34);
    assert_eq!((mag(&w).main_alpha, mag(&w).sub_alpha), (210.0, 2.0));
    idle(&mut w, 140);
    assert_eq!((mag(&w).global_state, mag(&w).copyright_alpha), (MagState::FadeIn, 252.0));
    idle(&mut w, 1);
    let m = mag(&w);
    assert_eq!((m.global_state, m.copyright_alpha, m.delay_timer), (MagState::Display, 255.0, 20));
    // effectPrimLodFrac: 40 frames of 0.8 to 32, 40 of 2.4 to 128.
    assert_eq!((m.effect_prim_lod_frac, m.effect_prim_color[2], m.effect_env_color[1]), (128.0, 170.0, 100.0));
}

#[test]
fn start_shows_the_logo_then_goes_to_the_file_select() {
    let Some(a) = assets() else { return };
    let mut w = title(&a, Sram::default());
    idle(&mut w, 30);
    // The first Start brings the logo up; past frame 20 it doesn't skip Epona's ride (the retail
    // game's conditions: the scene is Hyrule Field).
    frame(&mut w, press(BTN_START));
    assert_eq!((mag(&w).global_state, mag(&w).main_alpha, mag(&w).delay_timer), (MagState::Display, 210.0, 20));
    assert!(sfx(&w).contains(&NA_SE_SY_PIECE_OF_HEART));
    assert_ne!(w.transition.trigger, oot_game::transition::TRANS_TRIGGER_START);
    // Start again while sDelayTimer counts down its 20 frames: nothing.
    idle(&mut w, 19);
    frame(&mut w, press(BTN_START));
    assert_eq!((mag(&w).global_state, mag(&w).delay_timer, w.save.game_mode), (MagState::Display, 0, GAMEMODE_TITLE_SCREEN));
    frame(&mut w, IDLE);
    // B does as well as Start.
    frame(&mut w, press(BTN_B));
    assert_eq!((mag(&w).global_state, w.save.game_mode), (MagState::FadeOut, GAMEMODE_FILE_SELECT));
    assert_eq!(w.transition.ty, oot_game::transition::TRANS_TYPE_FADE_BLACK);
    until(&mut w, 60, |w| w.is_file_select());
    // FileSelect_InitContext: no scene, no Player, 60 frames a second, all black.
    assert!(w.scene.is_none() && w.player.is_none() && w.actors.total() == 0);
    assert_eq!((w.r_update_rate, w.screen_fill()), (1, Some([0, 0, 0, 255])));
}

#[test]
fn a_demo_left_by_a_button_comes_back_to_the_logo() {
    let Some(a) = assets() else { return };
    let mut w = title(&a, Sram::default());
    // The title's script ends by itself (destination 103 or 104: a demo).
    until(&mut w, 2000, |w| w.scene_changes == 1);
    assert_ne!(w.scene_id, 0x51);
    // Its slow fade-in over (transitionTrigger off), and past the script's frame 20.
    until(&mut w, 100, |w| w.transition.trigger == oot_game::transition::TRANS_TRIGGER_OFF && w.cs_ctx.frames > 20);
    // A: titleDemoSkipped, forceRisingButtonAlphas: EnMag_Init shows the logo at once.
    frame(&mut w, press(BTN_A));
    until(&mut w, 200, |w| w.scene_changes == 2);
    until(&mut w, 10, |w| find_mag(w).is_some_and(|m| m.global_state != MagState::Initial));
    assert_eq!(w.scene_id, 0x51);
    assert_eq!((mag(&w).global_state, mag(&w).main_alpha), (MagState::Display, 210.0));
}

#[test]
fn from_the_title_screen_into_a_new_file() {
    let Some(a) = assets() else { return };
    let mut w = title(&a, Sram::default());
    let mut walk = TitleWalk::default();
    let mut prev = IDLE;
    while let Some(pad) = walk.next(&w).unwrap() {
        w.tick_with(scripted_input(prev, pad));
        prev = pad;
    }
    assert!(walk.finished());
    // The filename codes: capitals from 0x0A ("L" 0x15), small letters from 0x24 ("i" 0x2C), 0x3E the
    // space.
    let name = [0x15, 0x2C, 0x3E, 0x3E, 0x3E, 0x3E, 0x3E, 0x3E];
    assert_eq!((w.save.file_num, w.save.player_name, w.save.game_mode), (0, name, GAMEMODE_NORMAL));
    // Sram_InitSave's opening, and FileSelect_LoadGame.
    assert_eq!((w.save.entrance_index, w.save.cutscene_index, w.save.adult), (ENTR_LINKS_HOUSE_0, 0xFFF1, false));
    assert_eq!(w.r_update_rate, 3);
    assert!(w.player.is_some());
    // File 1's slot and its backup, file 2 copied and erased; the sound setting: mono.
    let b = &w.sram.bytes;
    assert_eq!([0, 1, 2].map(|i| slot_occupied(b, i)), [true, false, false]);
    let slot = |i: usize| &b[SRAM_SLOT_OFFSETS[i] as usize..][..SAVE_SIZE];
    assert_eq!(slot(0), slot(3));
    assert_eq!((b[SRAM_HEADER_SOUND], w.save.sound_setting), (1, 1));
    // The next time the console starts, the file loads the same.
    let again = load_game(&mut w.sram.clone(), 1, None).unwrap();
    assert_eq!((again.player_name, again.entrance_index, again.sound_setting), (name, ENTR_LINKS_HOUSE_0, 1));
}

#[test]
fn copy_and_erase_say_why_they_wont() {
    let Some(a) = assets() else { return };
    let down = PadState { stick_y: -80, ..IDLE };
    let to = |w: &mut PlayState, b: i16| {
        while fs(w).button_index != b {
            frame(w, down);
            frame(w, IDLE);
        }
    };
    // No files: neither.
    let mut w = file_select(&a, Sram::default());
    to(&mut w, FS_BTN_MAIN_COPY);
    assert_eq!((fs(&w).warning_label, fs(&w).warning_button_index), (FS_WARNING_NO_FILE_COPY, FS_BTN_MAIN_COPY));
    frame(&mut w, press(BTN_A));
    assert_eq!((fs(&w).config_mode, sfx(&w)), (CM_MAIN_MENU, vec![NA_SE_SY_FSEL_ERROR]));
    to(&mut w, FS_BTN_MAIN_ERASE);
    assert_eq!(fs(&w).warning_label, FS_WARNING_NO_FILE_ERASE);
    to(&mut w, FS_BTN_MAIN_OPTIONS);
    assert_eq!(fs(&w).warning_label, FS_WARNING_NONE);
    // Every file in use: nowhere to copy to, but erasing is there.
    let mut w = file_select(&a, with_files(3));
    to(&mut w, FS_BTN_MAIN_COPY);
    assert_eq!(fs(&w).warning_label, FS_WARNING_NO_EMPTY_FILES);
    to(&mut w, FS_BTN_MAIN_ERASE);
    assert_eq!(fs(&w).warning_label, FS_WARNING_NONE);
    // The cursor wraps: down from the options (5) to file 1, up from there to the options.
    to(&mut w, 0);
    frame(&mut w, PadState { stick_y: 80, ..IDLE });
    assert_eq!(fs(&w).button_index, FS_BTN_MAIN_OPTIONS);
}

#[test]
fn a_held_stick_repeats_after_ten_frames_then_every_third() {
    let Some(a) = assets() else { return };
    let mut w = file_select(&a, Sram::default());
    let down = PadState { stick_y: -80, ..IDLE };
    // inputTimerY 10, taken down before it's tested: below 0 on the 11th frame after the first; then
    // from 2: every third.
    let mut moved = Vec::new();
    let mut last = fs(&w).button_index;
    for i in 0..20 {
        w.tick_with(scripted_input(if i == 0 { IDLE } else { down }, down));
        if fs(&w).button_index != last {
            last = fs(&w).button_index;
            moved.push(i);
        }
    }
    assert_eq!(moved, [0, 11, 14, 17]);
}

#[test]
fn a_name_of_spaces_isnt_taken_and_b_leaves() {
    let Some(a) = assets() else { return };
    let mut w = file_select(&a, Sram::default());
    frame(&mut w, press(BTN_A));
    // CM_ROTATE_TO_NAME_ENTRY turns the window VREG(16) 25 a frame past 314: 13 frames.
    assert_eq!(until(&mut w, 40, |w| fs(w).config_mode == CM_START_NAME_ENTRY), 13);
    // nameEntryBoxPosX 120, 30 a frame.
    assert_eq!(until(&mut w, 40, |w| fs(w).config_mode == CM_NAME_ENTRY), 4);
    let writes = w.sram.writes;
    // Start: the cursor to "End"; A: all spaces, refused.
    frame(&mut w, press(BTN_START));
    frame(&mut w, IDLE);
    assert_eq!(fs(&w).kbd_button, FS_KBD_BTN_END);
    frame(&mut w, press(BTN_A));
    assert_eq!((fs(&w).config_mode, sfx(&w), w.sram.writes), (CM_NAME_ENTRY, vec![NA_SE_SY_FSEL_ERROR], writes));
    // B with nothing before the cursor: back to the menu, the file still empty.
    frame(&mut w, IDLE);
    frame(&mut w, press(BTN_B));
    until(&mut w, 40, |w| fs(w).config_mode == CM_MAIN_MENU);
    assert!(!slot_occupied(&w.sram.bytes, 0));
}

#[test]
fn the_window_and_its_contents_are_baked() {
    let Some(a) = assets() else { return };
    let w = file_select(&a, with_files(2));
    let cmds = fs(&w).draw_cmds();
    // The window's twenty parts first, the controls' label last, on the screen.
    assert!(cmds.len() > 20 && cmds.last().unwrap().params.screen);
    for c in &cmds {
        assert!(a.pack.assets.try_get::<eng_gfx::DrawList>(&c.mesh.name).unwrap().is_some(), "{} isn't in the pack", c.mesh.name);
    }
}

#[test]
fn no_to_continue_playing_and_the_openings_entrance_go_to_the_title() {
    let Some(a) = assets() else { return };
    let enter = || {
        let save = SaveContext::new(a.scenes.entrance_index("ENTR_KOKIRI_FOREST_0").unwrap(), false, 0x8000);
        let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, Default::default()).unwrap();
        w.sram = with_files(1);
        idle(&mut w, 40);
        w
    };
    let titled = |w: &PlayState| assert_eq!((w.save.game_mode, w.save.scene_layer, w.scene_id, w.save.adult, w.scene_changes), (GAMEMODE_TITLE_SCREEN, 7, 0x51, true, 1));
    // PAUSE_STATE_GAME_OVER_FINISH with promptChoice 4 ("No"), unk_244 10 a frame to 255.
    let mut w = enter();
    w.pause_ctx.state = oot_game::kaleido::PAUSE_STATE_GAME_OVER_FINISH;
    w.pause_ctx.prompt_choice = 4;
    w.interface_ctx.unk_244 = 250;
    frame(&mut w, IDLE);
    titled(&w);
    // The cartridge comes along.
    assert!(slot_occupied(&w.sram.bytes, 0));
    // Play_Init with ENTR_LOAD_OPENING.
    let mut w = enter();
    w.transition.next_entrance_index = ENTR_LOAD_OPENING;
    w.transition.trigger = oot_game::transition::TRANS_TRIGGER_START;
    w.transition.ty = oot_game::transition::TRANS_TYPE_INSTANT;
    until(&mut w, 10, |w| w.scene_changes == 1);
    titled(&w);
}
