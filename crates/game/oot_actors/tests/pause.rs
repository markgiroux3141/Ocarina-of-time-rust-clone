//! The pause menu (GAME-05 milestone 5b-1): its frame and the item page against the C
//! (`z_kaleido_setup.c`, `z_kaleido_scope_call.c`, `z_kaleido_scope.c`, `z_kaleido_item.c`,
//! `z_parameter.c`'s pause parts). Expected values are worked out from the C in the comments.
//! The REGs are `Regs_InitDataImpl`'s (`z_construct.c`): `R_PAUSE_UI_ANIMS_DURATION` 8, `WREG(4)`
//! 8, `R_PAUSE_BUTTON_LEFT_MOVE_OFFSET_X` 40, `_RIGHT_` -40, `R_PAUSE_STICK_REPEAT_DELAY_FIRST` 10,
//! `R_PAUSE_STICK_REPEAT_DELAY` 2, `WREG(87)` 80, `WREG(90)` 320, `WREG(91)` 40.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, BTN_CLEFT, BTN_CRIGHT, BTN_R, BTN_START, BTN_Z, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::player::Action;
use oot_game::actor_ctx::ACTORCAT_ENEMY;
use oot_game::audio::sfx::*;
use oot_game::camera::CAM_ID_MAIN;
use oot_game::interface::{BTN_DISABLED, BTN_ENABLED, DO_ACTION_SAVE};
use oot_game::item::*;
use oot_game::kaleido::gfx::{KQuad, KTex};
use oot_game::kaleido::*;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn frame(w: &mut PlayState, prev: PadState, cur: PadState) -> PadState {
    w.tick_with(scripted_input(prev, cur));
    cur
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        frame(w, PadState::default(), PadState::default());
    }
}

fn press(w: &mut PlayState, button: u16) {
    frame(w, PadState::default(), PadState { button, ..Default::default() });
}

/// A push of the stick for a frame, then a release (a first push passes the repeat at once).
fn nudge(w: &mut PlayState, x: i8, y: i8) {
    frame(w, PadState::default(), PadState { button: 0, stick_x: x, stick_y: y });
    idle(w, 1);
}

fn sfx_on(w: &PlayState, frame: u32, id: u16) -> bool {
    w.audio.log.as_ref().unwrap().sfx.iter().any(|&(f, s, _)| f == frame && s == id)
}

/// Inside the Deku Tree's room 0 at its spawn with `save` (the sound log on), the room's
/// enemies gone, Link standing with the main camera and the transition over.
fn deku_tree_with(a: &Arc<GameAssets>, save: SaveContext) -> PlayState {
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    idle(&mut w, 20);
    for h in w.actors.category(ACTORCAT_ENEMY).to_vec() {
        if let Some(a) = w.actors.actor_mut(h) {
            a.kill();
        }
    }
    idle(&mut w, 1);
    for _ in 0..600 {
        let p = w.player();
        if w.active_cam_id == CAM_ID_MAIN && p.action == Action::StandingStill && p.grounded() && w.transition.mode == oot_game::transition::TRANS_MODE_OFF && w.letterbox.size == 0 {
            return w;
        }
        idle(&mut w, 1);
    }
    panic!("never settled");
}

fn preset_save(a: &Arc<GameAssets>, preset: &str) -> SaveContext {
    let e = a.scenes.entrance_index("ENTR_DEKU_TREE_0").expect("entrance");
    let mut save = SaveContext::new(e, false, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    save
}

fn deku_tree(a: &Arc<GameAssets>, preset: &str) -> PlayState {
    deku_tree_with(a, preset_save(a, preset))
}

/// Start, then idle until the menu is open and idle; the states each frame after Start's.
fn open(w: &mut PlayState) -> Vec<u16> {
    press(w, BTN_START);
    let mut states = vec![w.pause_ctx.state];
    while !(w.pause_ctx.state == PAUSE_STATE_MAIN && w.pause_ctx.main_state == PAUSE_MAIN_STATE_IDLE) {
        assert!(states.len() < 100, "the menu never opened: {states:?}");
        idle(w, 1);
        states.push(w.pause_ctx.state);
    }
    states
}

/// How many frames ended in each state, in order.
fn runs(states: &[u16]) -> Vec<(u16, usize)> {
    let mut v: Vec<(u16, usize)> = Vec::new();
    for &s in states {
        match v.last_mut() {
            Some((t, n)) if *t == s => *n += 1,
            _ => v.push((s, 1)),
        }
    }
    v
}

#[test]
fn start_opens_the_menu_frame_by_frame() {
    let Some(a) = assets() else { return };
    let mut w = deku_tree(&a, "deku-tree-slingshot");
    let status = w.save.button_status;
    let start_frame = w.audio.frames + 1;
    press(&mut w, BTN_START);
    let p = &w.pause_ctx;
    // KaleidoSetup_Update: the page right of the last one viewed (the item page's: the map, its
    // eye PAUSE_EYE_DIST * -PAUSE_MAP_X), to scroll left (nextPageMode PAUSE_MAP * 2 + 1);
    // R_UPDATE_RATE 2, func_800F64E0(1): NA_SE_SY_WIN_OPEN.
    assert_eq!((p.page_index, p.eye, p.next_page_mode), (PAUSE_MAP, Vec3::new(-64.0, 0.0, 0.0), 3));
    assert_eq!(w.r_update_rate, 2);
    assert_eq!(w.frame_seconds(), 2.0 / 60.0);
    assert!(sfx_on(&w, start_frame, NA_SE_SY_WIN_OPEN));
    // With no letterbox, KaleidoScopeCall_Update the same frame: the prerender's setup and
    // PAUSE_STATE_WAIT_BG_PRERENDER; Play_Draw saves the frame (PROCESS).
    assert_eq!((p.state, p.bg_prerender_state), (PAUSE_STATE_WAIT_BG_PRERENDER, PAUSE_BG_PRERENDER_PROCESS));
    let mut states = vec![p.state];
    while !(w.pause_ctx.state == PAUSE_STATE_MAIN && w.pause_ctx.main_state == PAUSE_MAIN_STATE_IDLE) {
        idle(&mut w, 1);
        states.push(w.pause_ctx.state);
        let p = &w.pause_ctx;
        if p.state == PAUSE_STATE_OPENING_1 && p.item_page_pitch < 160.0 {
            // Each OPENING_1 update: the pitches 160 / 8 less, the alpha 255 / 16 more.
            let n = (160.0 - p.item_page_pitch) / 20.0;
            assert_eq!(p.alpha as f32, 15.0 * n);
        }
        assert!(states.len() < 40);
    }
    // The prerender's two frames (PROCESS, then READY), PAUSE_STATE_INIT's frame, the 8
    // OPENING_1 updates (the pitches to 0) and OPENING_2's until the scroll's 16th step.
    assert_eq!(runs(&states), vec![(PAUSE_STATE_WAIT_BG_PRERENDER, 2), (PAUSE_STATE_INIT, 1), (PAUSE_STATE_OPENING_1, 8), (PAUSE_STATE_OPENING_2, 8), (PAUSE_STATE_MAIN, 1)]);
    let p = &w.pause_ctx;
    // KaleidoScope_UpdateOpening's end: the item page, alpha 255, the eye 16 steps of (4, 4) on.
    assert_eq!((p.page_index, p.alpha, p.eye), (PAUSE_ITEM, 255, Vec3::new(0.0, 0.0, 64.0)));
    // The info panel 40 / 8 a frame up to 0; START's alpha 31 a frame, then 255; L and R 40 / 8 in.
    assert_eq!((p.info_panel_offset_y, w.interface_ctx.start_alpha), (0, 255));
    assert_eq!((p.regs.button_left_x, p.regs.button_right_x, p.regs.pages_y_origin_2), (-135, 115, 0));
    // gPageSwitchNextButtonStatus[PAUSE_MAP + PAGE_SWITCH_PT_LEFT]: the item page's buttons (A
    // off); B's label "SAVE" (Interface_LoadActionLabelB); the A button's "DECIDE".
    assert_eq!(w.save.button_status, [BTN_ENABLED, BTN_ENABLED, BTN_ENABLED, BTN_ENABLED, BTN_DISABLED]);
    assert!(w.interface_ctx.unk_1fa && w.interface_ctx.do_action_segment[1] == Some(DO_ACTION_SAVE));
    assert_eq!(w.interface_ctx.unk_1f0, oot_game::interface::DO_ACTION_DECIDE);
    // The saved buttons for the resume (sSavedButtonStatus, at PAUSE_STATE_INIT).
    assert_eq!(p.statics.saved_button_status, status);
    // KaleidoSetup_Init left cursorItem PAUSE_ITEM_NONE: the first idle draw pushes the cursor
    // right (stickAdjX 40), from slot 0 (sticks) to the nuts, with NA_SE_SY_CURSOR.
    assert_eq!((p.cursor_point[0], p.cursor_item[0]), (1, ITEM_DEKU_NUT as u16));
    assert!(sfx_on(&w, w.audio.frames, NA_SE_SY_CURSOR));
}

#[test]
fn the_cursor_moves_as_the_c_moves_it() {
    let Some(a) = assets() else { return };
    // Sticks in slot 0, nuts in 1, the slingshot in 6 (the second row's first).
    let mut w = deku_tree(&a, "deku-tree-slingshot");
    open(&mut w);
    let cur = |w: &PlayState| (w.pause_ctx.cursor_point[0], w.pause_ctx.cursor_special_pos);
    assert_eq!(cur(&w), (1, 0));
    // Right from the nuts: along the row, then the next rows from the starting column (1), never
    // column 0: back on the starting row, the right arrow (KaleidoScope_MoveCursorToSpecialPos:
    // NA_SE_SY_DECIDE), the point kept.
    nudge(&mut w, 80, 0);
    assert_eq!(cur(&w), (1, PAUSE_CURSOR_PAGE_RIGHT));
    assert!(sfx_on(&w, w.audio.frames - 1, NA_SE_SY_DECIDE));
    // From the right arrow, left: column by column from the last, top down: the nuts.
    nudge(&mut w, -80, 0);
    assert_eq!(cur(&w), (1, 0));
    // Left to the sticks; left again from column 0: the next rows from column 0 only, so the
    // left arrow.
    nudge(&mut w, -80, 0);
    assert_eq!(cur(&w), (0, 0));
    nudge(&mut w, -80, 0);
    assert_eq!(cur(&w), (0, PAUSE_CURSOR_PAGE_LEFT));
    // From the left arrow, right: column by column from the first, top down: the sticks.
    nudge(&mut w, 80, 0);
    assert_eq!(cur(&w), (0, 0));
    // Down to the slingshot; down again: no item below, the point restored (no wrap).
    nudge(&mut w, 0, -80);
    assert_eq!(cur(&w), (6, 0));
    assert_eq!(w.pause_ctx.cursor_item[0], ITEM_SLINGSHOT as u16);
    nudge(&mut w, 0, -80);
    assert_eq!(cur(&w), (6, 0));
    nudge(&mut w, 0, 80);
    assert_eq!(cur(&w), (0, 0));
}

#[test]
fn a_held_stick_moves_on_its_first_frame_then_after_10_and_every_3() {
    let Some(a) = assets() else { return };
    let mut save = preset_save(&a, "deku-tree-slingshot");
    // The first row full: bombs, the bow, fire arrows, Din's Fire after the sticks and nuts.
    for (slot, item) in [(2, ITEM_BOMB), (3, ITEM_BOW), (4, ITEM_ARROW_FIRE), (5, ITEM_DINS_FIRE)] {
        save.inventory.items[slot] = item;
    }
    let mut w = deku_tree_with(&a, save);
    open(&mut w);
    assert_eq!(w.pause_ctx.cursor_point[0], 1);
    // KaleidoScope_DrawPages' repeat: a first push passes (the timer 10); then each frame the
    // timer less one, the stick zeroed while it's 0 or more; under 0 it passes, the timer 2.
    let right = PadState { button: 0, stick_x: 80, stick_y: 0 };
    let mut moves = Vec::new();
    let mut prev = PadState::default();
    for f in 0..15 {
        let before = w.pause_ctx.cursor_point[0];
        prev = frame(&mut w, prev, right);
        if w.pause_ctx.cursor_point[0] != before {
            moves.push(f);
        }
    }
    assert_eq!(moves, vec![0, 11, 14]);
    assert_eq!(w.pause_ctx.cursor_point[0], 4);
}

#[test]
fn c_right_equips_the_slingshot_its_icon_flying_to_the_button() {
    let Some(a) = assets() else { return };
    let mut w = deku_tree(&a, "deku-tree-slingshot-owned");
    assert_eq!(w.save.equips.button_items[3], ITEM_NONE);
    open(&mut w);
    nudge(&mut w, -80, 0);
    nudge(&mut w, 0, -80);
    assert_eq!(w.pause_ctx.cursor_point[0], 6);
    press(&mut w, BTN_CRIGHT);
    let p = &w.pause_ctx;
    // KaleidoScope_DrawItemSelect: PAUSE_MAIN_STATE_3 from the slot's top left times 10: slot 6
    // is the second row's first, x -96 + 2, y 64 - 6 - 32 - 2 (KaleidoScope_SetVertices).
    assert_eq!((p.main_state, p.equip_target_c_btn, p.equip_target_item, p.equip_target_slot), (PAUSE_MAIN_STATE_3, 2, ITEM_SLINGSHOT as u16, 6));
    assert_eq!((p.equip_anim_x, p.equip_anim_y, p.equip_anim_alpha), (-940, 240, 255));
    assert!(sfx_on(&w, w.audio.frames, NA_SE_SY_DECIDE));
    // KaleidoScope_UpdateItemEquip: each frame |anim - sCButtonPos| / sEquipMoveTimer towards
    // C-Right (1140, 1100): 2080 / 10 = 208 and 860 / 10 = 86, the same each frame after; the
    // icon's size WREG(90) less WREG(87) / sEquipMoveTimer (8 a frame), WREG(87) the same.
    for k in 1..10 {
        idle(&mut w, 1);
        let p = &w.pause_ctx;
        assert_eq!((p.equip_anim_x, p.equip_anim_y), (-940 + 208 * k, 240 + 86 * k), "frame {k}");
        assert_eq!((p.regs.wreg90, p.regs.wreg87), (320 - 8 * k, 80 - 8 * k), "frame {k}");
        assert_eq!(p.main_state, PAUSE_MAIN_STATE_3);
        // Interface_Draw's icon at equipAnim / 10, WREG(90) / 10 across.
        let hud = w.hud_pause();
        assert_eq!(hud.equip.map(|e| (e.x, e.y, e.size)), Some((p.equip_anim_x, p.equip_anim_y, p.regs.wreg90)));
    }
    // The tenth: at the button, the equip; WREG(90) back to 320, WREG(87) to WREG(91) (40, so
    // later equips shrink the icon 4 a frame).
    idle(&mut w, 1);
    let p = &w.pause_ctx;
    assert_eq!((p.equip_anim_x, p.equip_anim_y), (1140, 1100));
    assert_eq!((p.main_state, p.regs.wreg90, p.regs.wreg87), (PAUSE_MAIN_STATE_IDLE, 320, 40));
    assert_eq!((w.save.equips.button_items[3], w.save.equips.c_button_slots[2]), (ITEM_SLINGSHOT, 6));
    // Now C-Left from the slingshot (its slot on C-Right): C-Right gets C-Left's sticks.
    press(&mut w, BTN_CLEFT);
    idle(&mut w, 1);
    assert_eq!(w.pause_ctx.regs.wreg90, 316);
    idle(&mut w, 9);
    let b = w.save.equips.button_items;
    assert_eq!((b[1], b[3]), (ITEM_SLINGSHOT, ITEM_DEKU_STICK));
    assert_eq!(w.save.equips.c_button_slots, [6, SLOT_DEKU_NUT as u8, SLOT_DEKU_STICK as u8]);
}

#[test]
fn a_wrong_age_item_errors_and_its_icon_is_grey() {
    let Some(a) = assets() else { return };
    let mut save = preset_save(&a, "deku-tree-slingshot");
    save.inventory.items[SLOT_BOW] = ITEM_BOW;
    let mut w = deku_tree_with(&a, save);
    open(&mut w);
    // Right from the nuts to the bow (slot 2 empty).
    nudge(&mut w, 80, 0);
    assert_eq!(w.pause_ctx.cursor_point[0], 3);
    // CHECK_AGE_REQ_SLOT(SLOT_BOW) is the adult's: the name in grey, C-Left NA_SE_SY_ERROR.
    assert_eq!(w.pause_ctx.name_color_set, 1);
    press(&mut w, BTN_CLEFT);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_IDLE);
    assert!(sfx_on(&w, w.audio.frames, NA_SE_SY_ERROR));
    assert_eq!(w.save.equips.button_items[1], ITEM_DEKU_STICK);
    // KaleidoScope_GrayOutTextureRGBA32 greyed it at PAUSE_STATE_INIT (!CHECK_AGE_REQ_ITEM).
    let icons: Vec<KTex> = w.pause_ctx.gfx.quads.iter().map(|q| q.tex).filter(|t| matches!(t, KTex::ItemIcon(_) | KTex::ItemIconGray(_))).collect();
    assert!(icons.contains(&KTex::ItemIconGray(ITEM_BOW)) && icons.contains(&KTex::ItemIcon(ITEM_SLINGSHOT)));
}

#[test]
fn r_turns_the_page_in_16_frames() {
    let Some(a) = assets() else { return };
    let mut w = deku_tree(&a, "deku-tree-slingshot");
    open(&mut w);
    let f = w.audio.frames + 1;
    press(&mut w, BTN_R);
    let p = &w.pause_ctx;
    // KaleidoScope_SetupPageSwitch(PAGE_SWITCH_PT_RIGHT): nextPageMode PAUSE_ITEM * 2, the
    // cursor on the left arrow, NA_SE_SY_WIN_SCROLL_RIGHT, the map's buttons (the C buttons and
    // A off; B's not set on this version).
    assert_eq!((p.main_state, p.next_page_mode, p.cursor_special_pos), (PAUSE_MAIN_STATE_SWITCHING_PAGE, 0, PAUSE_CURSOR_PAGE_LEFT));
    assert_eq!(p.page_switch_timer, 4);
    assert!(sfx_on(&w, f, NA_SE_SY_WIN_SCROLL_RIGHT));
    assert_eq!(&w.save.button_status[1..], &[BTN_DISABLED; 4]);
    // KaleidoScope_UpdatePageSwitch: 16 steps of the eye (-4, -4), the first on R's own frame
    // (KaleidoScope_HandlePageToggles runs before the update's main state); L and R out 5 a step
    // for 8, then back.
    for k in 1..=16 {
        if k > 1 {
            idle(&mut w, 1);
        }
        let p = &w.pause_ctx;
        if k < 16 {
            assert_eq!(p.eye, Vec3::new(-4.0 * k as f32, 0.0, 64.0 - 4.0 * k as f32), "step {k}");
            let out = if k <= 8 { k } else { 16 - k };
            assert_eq!(p.regs.button_left_x, -135 - 5 * out, "step {k}");
        }
    }
    let p = &w.pause_ctx;
    assert_eq!((p.page_index, p.main_state, p.eye), (PAUSE_MAP, PAUSE_MAIN_STATE_IDLE, Vec3::new(-64.0, 0.0, 0.0)));
    assert_eq!((p.regs.button_left_x, p.regs.button_right_x), (-135, 115));
}

#[test]
fn start_closes_the_menu_and_the_game_resumes() {
    let Some(a) = assets() else { return };
    let mut w = deku_tree(&a, "deku-tree-slingshot");
    let status = w.save.button_status;
    let frames = w.gameplay_frames;
    open(&mut w);
    let f = w.audio.frames + 1;
    press(&mut w, BTN_START);
    // PAUSE_STATE_CLOSING; func_800F64E0(0): NA_SE_SY_WIN_CLOSE (and the unmute) on Start's frame.
    assert_eq!(w.pause_ctx.state, PAUSE_STATE_CLOSING);
    assert!(sfx_on(&w, f, NA_SE_SY_WIN_CLOSE));
    // 8 frames of the pitches 20 up to 160 (the alpha 31 down, then 0), the next one
    // PAUSE_STATE_RESUME_GAMEPLAY, the next PAUSE_STATE_OFF.
    let mut states = Vec::new();
    while w.pause_ctx.is_paused() {
        idle(&mut w, 1);
        states.push(w.pause_ctx.state);
        assert!(states.len() < 20);
    }
    assert_eq!(runs(&states), vec![(PAUSE_STATE_CLOSING, 8), (PAUSE_STATE_RESUME_GAMEPLAY, 1), (PAUSE_STATE_OFF, 1)]);
    // R_UPDATE_RATE 3, the buttons as they were, B's label gone, the background prerender off.
    assert_eq!((w.r_update_rate, w.pause_ctx.bg_prerender_state, w.interface_ctx.start_alpha), (3, PAUSE_BG_PRERENDER_OFF, 0));
    assert_eq!(w.save.button_status, status);
    assert!(!w.interface_ctx.unk_1fa);
    // While paused nothing played (gameplayFrames stopped: from Start's frame, whose
    // KaleidoSetup_Update runs before Play_Update's IS_PAUSED, to the one that resumes).
    assert_eq!(w.gameplay_frames, frames);
}

/// The menu opened and turned to the equipment page (Z from the item page), the cursor from the
/// right arrow onto the page (the stick left).
fn open_equipment(w: &mut PlayState) {
    open(w);
    press(w, BTN_Z);
    turn(w);
    assert_eq!((w.pause_ctx.page_index, w.pause_ctx.cursor_special_pos), (PAUSE_EQUIP, PAUSE_CURSOR_PAGE_RIGHT));
    nudge(w, -80, 0);
}

fn turn(w: &mut PlayState) {
    for _ in 0..20 {
        if w.pause_ctx.main_state == PAUSE_MAIN_STATE_IDLE {
            break;
        }
        idle(w, 1);
    }
    idle(w, 1);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_IDLE);
}

/// An adult with these pieces (`inventory.equipment`) and upgrades.
fn adult(a: &Arc<GameAssets>, equipment: u16, upgrades: &[(usize, u32)]) -> PlayState {
    let mut save = preset_save(a, "castle");
    save.inventory.equipment = equipment;
    save.inventory.upgrades = 0;
    for &(u, v) in upgrades {
        save.inventory_change_upgrade(u, v);
    }
    deku_tree_with(a, save)
}

fn equip_cursor(w: &PlayState) -> (i16, u16) {
    let i = PAUSE_EQUIP as usize;
    (w.pause_ctx.cursor_point[i], w.pause_ctx.cursor_item[i])
}

#[test]
fn a_puts_the_kokiri_sword_on_from_the_equipment_page() {
    use oot_game::kaleido::equipment::PausePlayer;
    let Some(a) = assets() else { return };
    // The Kokiri Sword owned but not worn (what its chest leaves).
    let e = a.scenes.entrance_index("ENTR_DEKU_TREE_0").expect("entrance");
    let mut save = SaveContext::new(e, false, oot_game::env::clock_time(10, 0) as u16);
    item_give(&mut save, None, ITEM_SWORD_KOKIRI);
    assert_eq!(save.cur_equip_value(EQUIP_TYPE_SWORD), 0);
    save.inf_table[oot_game::save::INFTABLE_INDEX_1DX] = 1;
    let mut w = deku_tree_with(&a, save);
    open_equipment(&mut w);
    // From the right arrow, column by column from the top right: a new save's sword, tunic and
    // boots are all in column 1, the sword's row first (point 1).
    assert_eq!(equip_cursor(&w), (1, ITEM_SWORD_KOKIRI as u16));
    // KaleidoScope_SetupPlayerPreRender as the menu opened: Link without it.
    assert_eq!(w.pause_ctx.player_image, Some(PausePlayer { adult: false, sword: 0, shield: 0, tunic: 0, boots: 0, strength: 0, bracelet: false, knife_broken: w.save.sword_health == 0 }));
    let f = w.audio.frames + 1;
    press(&mut w, BTN_A);
    assert!(sfx_on(&w, f, NA_SE_SY_DECIDE));
    assert_eq!(w.save.cur_equip_value(EQUIP_TYPE_SWORD), EQUIP_VALUE_SWORD_KOKIRI);
    assert_eq!((w.save.equips.button_items[0], w.save.inf_table[oot_game::save::INFTABLE_INDEX_1DX]), (ITEM_SWORD_KOKIRI, 0));
    assert_eq!(w.player().current_sword_item_id, ITEM_NONE, "Player_SetEquipmentData runs at the menu's end");
    // sEquipTimer 10: the picture taken again, and 10 draws to the next input.
    assert_eq!(w.pause_ctx.player_image.unwrap().sword, 1);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_EQUIP_CHANGED);
    idle(&mut w, 9);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_EQUIP_CHANGED);
    idle(&mut w, 1);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_IDLE);
    press(&mut w, BTN_START);
    while w.pause_ctx.is_paused() {
        idle(&mut w, 1);
    }
    assert_eq!(w.player().current_sword_item_id, ITEM_SWORD_KOKIRI);
}

#[test]
fn the_equipment_pages_cursor_moves_as_the_c_moves_it() {
    let Some(a) = assets() else { return };
    // Swords 1 and 2, every shield, tunic and boots; a quiver, a bomb bag; no bullet bag.
    let mut w = adult(&a, 0x7773, &[(UPG_QUIVER, 1), (UPG_BOMB_BAG, 2)]);
    open_equipment(&mut w);
    // Column 3 from the top: Biggoron's Sword isn't owned, the Mirror Shield is (point 7,
    // ITEM_SWORD_KOKIRI + 5).
    assert_eq!(equip_cursor(&w), (7, ITEM_SWORD_KOKIRI as u16 + 5));
    nudge(&mut w, 0, 80);
    assert_eq!(equip_cursor(&w).0, 7, "nothing above: it stays");
    // Left along the row to the bomb bag (ITEM_QUIVER_30 + 3 + 2 - 1: the 30's), then onto the
    // left arrow (every row's end passed).
    let mut at = Vec::new();
    for _ in 0..3 {
        nudge(&mut w, -80, 0);
        at.push(equip_cursor(&w).0);
    }
    assert_eq!(at, [6, 5, 4]);
    assert_eq!(equip_cursor(&w).1, ITEM_BOMB_BAG_20 as u16 + 1);
    // @bug (game): up from it the first row is read as the bullet bag, which he hasn't: the
    // quiver above is out of reach.
    nudge(&mut w, 0, 80);
    assert_eq!(equip_cursor(&w).0, 4);
    nudge(&mut w, -80, 0);
    assert_eq!(w.pause_ctx.cursor_special_pos, PAUSE_CURSOR_PAGE_LEFT);
    // From the left arrow, the same: point 4, not 0.
    nudge(&mut w, 80, 0);
    assert_eq!((equip_cursor(&w).0, w.pause_ctx.cursor_special_pos), (4, 0));
    // The Kokiri Sword is a child's: a grey name, and A only complains.
    nudge(&mut w, 80, 0);
    nudge(&mut w, 0, 80);
    assert_eq!((equip_cursor(&w), w.pause_ctx.name_color_set), ((1, ITEM_SWORD_KOKIRI as u16), 1));
    let (worn, f) = (w.save.equips.clone(), w.audio.frames + 1);
    press(&mut w, BTN_A);
    assert!(sfx_on(&w, f, NA_SE_SY_ERROR));
    assert_eq!((w.save.equips.equipment, w.save.equips.button_items, w.pause_ctx.main_state), (worn.equipment, worn.button_items, PAUSE_MAIN_STATE_IDLE));
}

#[test]
fn biggorons_sword_and_the_knife_go_on_as_the_c_puts_them() {
    let Some(a) = assets() else { return };
    // bgsFlag: the item is ITEM_HEART_PIECE_2 while the cursor's on it, ITEM_SWORD_BIGGORON on B,
    // and swordHealth 8.
    let mut w = adult(&a, 0x1177, &[]);
    (w.save.bgs_flag, w.save.sword_health) = (true, 0);
    open_equipment(&mut w);
    assert_eq!(equip_cursor(&w), (3, ITEM_HEART_PIECE_2 as u16));
    press(&mut w, BTN_A);
    assert_eq!((w.save.cur_equip_value(EQUIP_TYPE_SWORD), w.save.equips.button_items[0], w.save.sword_health), (3, ITEM_SWORD_BIGGORON, 8));
    let link = w.pause_ctx.player_image.unwrap();
    // KaleidoScope_DrawPlayerWork's place for it, gLinkPauseAdultBgsJointTable.
    assert_eq!((link.place(), link.joint_table(), link.model_group()), ((Vec3::new(25.0, -228.0, 60.0), 0.056), 2, "BGS"));

    // EQUIP_INV_SWORD_BROKENGIANTKNIFE (bit 3) without bgsFlag: the broken knife.
    let mut w = adult(&a, 0x117F, &[]);
    (w.save.bgs_flag, w.save.sword_health) = (false, 0);
    open_equipment(&mut w);
    assert_eq!(equip_cursor(&w), (3, ITEM_GIANTS_KNIFE as u16));
    press(&mut w, BTN_A);
    assert_eq!((w.save.cur_equip_value(EQUIP_TYPE_SWORD), w.save.equips.button_items[0], w.save.sword_health), (3, ITEM_GIANTS_KNIFE, 0));
    assert!(w.pause_ctx.player_image.unwrap().knife_broken);

    // Neither: the Giant's Knife whole, ITEM_SWORD_BIGGORON (KOKIRI + 2) on B.
    let mut w = adult(&a, 0x1177, &[]);
    (w.save.bgs_flag, w.save.sword_health) = (false, 8);
    open_equipment(&mut w);
    assert_eq!(equip_cursor(&w), (3, ITEM_SWORD_BIGGORON as u16));
    press(&mut w, BTN_A);
    assert_eq!((w.save.equips.button_items[0], w.save.sword_health), (ITEM_SWORD_BIGGORON, 8));
}

#[test]
fn the_equipment_pages_link_is_drawn_in_what_he_wears() {
    let Some(a) = assets() else { return };
    let Some(pack) = pack() else { return };
    use oot_game::kaleido::equipment::{LINK_PAUSE_JOINT_TABLES, PausePlayer};
    // Every joint table is PLAYER_LIMB_MAX (22) vectors.
    assert_eq!(a.kaleido.link_pause_joint_tables.iter().map(|t| t.len()).collect::<Vec<_>>(), vec![22; LINK_PAUSE_JOINT_TABLES.len()]);
    // Each age in every sword, shield, tunic and boots, and the strengths: every mesh he's drawn
    // with is in the pack.
    for (name, max_sword) in [("deku-tree-slingshot", 3u16), ("castle", 3)] {
        let mut w = deku_tree(&a, name);
        open_equipment(&mut w);
        assert!(w.kaleido_player_portrait().is_some(), "{name}: drawn with the page");
        let adult = w.save.adult;
        let mut seen = std::collections::BTreeSet::new();
        for sword in 0..=max_sword {
            for shield in 0..4 {
                for (tunic, boots, strength) in [(-1, 0, 0), (0, 1, 1), (1, 2, 2), (2, 0, 3)] {
                    for knife_broken in [false, true] {
                        w.pause_ctx.player_image = Some(PausePlayer { adult, sword, shield, tunic, boots, strength, bracelet: strength > 0, knife_broken });
                        for c in w.kaleido_player_portrait().unwrap().cmds {
                            seen.insert(c.mesh.name.clone());
                        }
                    }
                }
            }
        }
        for key in seen {
            assert!(pack.assets.try_get::<eng_gfx::DrawList>(&key).ok().flatten().is_some(), "{key} isn't in the pack");
        }
    }
}

/// Every quest item, `pieces` pieces of heart and `tokens` Gold Skulltulas.
fn quest_save(a: &Arc<GameAssets>, pieces: u32, tokens: i16) -> SaveContext {
    let mut save = preset_save(a, "deku-tree-slingshot");
    save.inventory.quest_items = 0x00FF_FFFF | pieces << QUEST_HEART_PIECE_COUNT;
    save.inventory.gs_tokens = tokens;
    save
}

/// The menu opened and turned to the quest status page (R twice), the cursor on its left arrow.
fn open_quest(w: &mut PlayState) {
    open(w);
    for _ in 0..2 {
        press(w, BTN_R);
        turn(w);
    }
    assert_eq!((w.pause_ctx.page_index, w.pause_ctx.cursor_special_pos), (PAUSE_QUEST, PAUSE_CURSOR_PAGE_LEFT));
}

fn quest_cursor(w: &PlayState) -> (i16, u16) {
    let i = PAUSE_QUEST as usize;
    (w.pause_ctx.cursor_point[i], w.pause_ctx.cursor_item[i])
}

/// The quads of the last draw with this texture: their top left corners, prim colours and textures.
fn quads_of(w: &PlayState, f: impl Fn(KTex) -> bool) -> Vec<([i16; 2], [u8; 4], KTex)> {
    let p = &w.pause_ctx;
    p.gfx.quads.iter().filter(|q| f(q.tex)).map(|q| (q.resolve(&p.cursor_vtx)[0].ob, q.prim, q.tex)).map(|(o, c, t)| ([o[0], o[1]], c, t)).collect()
}

#[test]
fn the_quest_pages_cursor_follows_its_links() {
    let Some(a) = assets() else { return };
    let mut save = quest_save(&a, 0, 7);
    // The Gerudo card not had.
    save.inventory.quest_items &= !(1 << 0x16);
    let mut w = deku_tree_with(&a, save);
    open_quest(&mut w);
    // sCursorPointLinks: onto the Stone of Agony (0x15), then right, right, right, right, down, left.
    nudge(&mut w, 80, 0);
    assert_eq!(quest_cursor(&w), (0x15, ITEM_STONE_OF_AGONY as u16));
    let mut at = Vec::new();
    for (x, y) in [(80, 0), (80, 0), (80, 0), (80, 0), (80, 0), (0, -80), (0, -80), (0, -80), (80, 0)] {
        nudge(&mut w, x, y);
        at.push(quest_cursor(&w));
    }
    assert_eq!(
        at,
        [
            // What Link hasn't, and no pieces of heart: PAUSE_ITEM_NONE.
            (0x16, PAUSE_ITEM_NONE),
            (0x18, PAUSE_ITEM_NONE),
            // The Shadow, Light and Forest Medallions, down to Fire and Water, down to the ruby.
            (4, ITEM_MEDALLION_SHADOW as u16),
            (5, ITEM_MEDALLION_LIGHT as u16),
            (0, ITEM_MEDALLION_FOREST as u16),
            (1, ITEM_MEDALLION_FIRE as u16),
            (2, ITEM_MEDALLION_WATER as u16),
            (0x13, ITEM_KOKIRI_EMERALD as u16 + 1),
            (0x14, ITEM_KOKIRI_EMERALD as u16 + 2),
        ]
    );
    nudge(&mut w, 80, 0);
    assert_eq!(w.pause_ctx.cursor_special_pos, PAUSE_CURSOR_PAGE_RIGHT);
    // From the right arrow: the Forest Medallion.
    nudge(&mut w, -80, 0);
    assert_eq!(quest_cursor(&w), (0, ITEM_MEDALLION_FOREST as u16));
    // Every medallion, stone and the two others had; 7 Gold Skulltulas: one digit, its shadow first,
    // white; no piece of heart.
    assert_eq!(quads_of(&w, |t| matches!(t, KTex::Icon24(_))).len(), 6 + 3 + 2);
    let digits: Vec<_> = quads_of(&w, |t| matches!(t, KTex::CounterDigit(_))).into_iter().map(|(_, c, t)| (c, t)).collect();
    assert_eq!(digits, [([0, 0, 0, 255], KTex::CounterDigit(7)), ([255, 255, 255, 255], KTex::CounterDigit(7))]);
    assert!(quads_of(&w, |t| matches!(t, KTex::HeartPieces(_))).is_empty());
}

#[test]
fn a_hundred_skulltulas_are_red_and_the_heart_pieces_pulse() {
    let Some(a) = assets() else { return };
    let mut w = deku_tree_with(&a, quest_save(&a, 3, 100));
    open_quest(&mut w);
    let digits: Vec<_> = quads_of(&w, |t| matches!(t, KTex::CounterDigit(_))).into_iter().skip(3).map(|(_, c, t)| (c, t)).collect();
    let red = [200, 50, 50, 255];
    assert_eq!(digits, [(red, KTex::CounterDigit(1)), (red, KTex::CounterDigit(0)), (red, KTex::CounterDigit(0))]);
    // ITEM_HEART_PIECE_2 - 1 + 3: gHeartPieceIcon3Tex, sHpPrimColors' alpha between 150 and 255.
    let mut alphas = Vec::new();
    for _ in 0..60 {
        idle(&mut w, 1);
        let h = quads_of(&w, |t| matches!(t, KTex::HeartPieces(_)));
        assert_eq!((h.len(), h[0].2, h[0].1[0]), (1, KTex::HeartPieces(2), 255));
        alphas.push(h[0].1[3]);
    }
    assert_eq!((alphas.iter().min(), alphas.iter().max()), (Some(&150), Some(&255)));
}

#[test]
fn a_song_picked_is_heard_and_played_back() {
    use eng_input::pad::{BTN_CDOWN, BTN_CUP};
    use oot_game::audio::ocarina::OCARINA_SONG_LULLABY;
    let Some(a) = assets() else { return };
    let mut w = deku_tree_with(&a, quest_save(&a, 0, 1));
    // The ocarina runs on the audio side's task count.
    w.audio_side = Some(Box::new(oot_game::audio::offline::OfflineAudio::new(&a.pack.audio_data().unwrap(), false)));
    open_quest(&mut w);
    // The Stone of Agony, down to the Gold Skulltulas, down to Zelda's Lullaby (0x0C).
    nudge(&mut w, 80, 0);
    nudge(&mut w, 0, -80);
    nudge(&mut w, 0, -80);
    assert_eq!(quest_cursor(&w), (0x0C, ITEM_SONG_MINUET as u16 + 6));
    assert_eq!((w.pause_ctx.main_state, w.pause_ctx.ocarina_song_idx), (PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG, OCARINA_SONG_LULLABY as i16));
    // Its notes: C-Left (3), C-Up (4), C-Right (2), twice, at R_PAUSE_SONG_OCA_BTN_Y -46, -41, -49,
    // 12 apart from sQuestQuadsX's -98 + 2, yellow at 200.
    let notes = quads_of(&w, |t| matches!(t, KTex::OcarinaBtn(_)));
    let expected: Vec<_> = [(3u8, -46), (4, -41), (2, -49), (3, -46), (4, -41), (2, -49)].iter().enumerate().map(|(i, &(b, y))| ([-96 + 12 * i as i16, y], [255, 255, 50, 200], KTex::OcarinaBtn(b))).collect();
    assert_eq!(notes, expected);
    // The song under the cursor 2 more left and up and 4 more right and down than its neighbours
    // (16 - 4 wide, 24 - 4 high).
    let p = &w.pause_ctx;
    let songs: Vec<_> = p.gfx.quads.iter().filter(|q| q.tex == KTex::SongNote).map(|q| q.resolve(&p.cursor_vtx)).map(|v| (v[1].ob[0] - v[0].ob[0], v[0].ob[1] - v[2].ob[1])).collect();
    assert_eq!((songs.len(), songs[6], songs[7]), (12, (18, 26), (12, 20)));

    // A: 10 frames, then the song (AudioOcarina_SetPlaybackSong), its notes one by one; then Link's
    // turn, every note grey.
    press(&mut w, BTN_A);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_SONG_PLAYBACK_START);
    idle(&mut w, 9);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_SONG_PLAYBACK_START);
    idle(&mut w, 1);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_SONG_PLAYBACK);
    let mut shown = 0;
    for i in 0.. {
        assert!(i < 600, "the song never ended ({shown} notes)");
        idle(&mut w, 1);
        if w.pause_ctx.main_state != PAUSE_MAIN_STATE_SONG_PLAYBACK {
            break;
        }
        let n = quads_of(&w, |t| matches!(t, KTex::OcarinaBtn(_))).len();
        assert!(n == shown || n == shown + 1);
        shown = n;
    }
    assert_eq!(shown, 6);
    idle(&mut w, 2);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_SONG_PROMPT);
    let notes = quads_of(&w, |t| matches!(t, KTex::OcarinaBtn(_)));
    assert!(notes.len() == 6 && notes.iter().all(|n| n.1 == [150, 150, 150, 150]));

    // Link plays it: each note shows over the grey one; the last, NA_SE_SY_TRE_BOX_APPEAR.
    let buttons = w.audio.ocarina.song_buttons(OCARINA_SONG_LULLABY);
    assert_eq!(buttons.num_buttons, 6);
    let mut chimed = false;
    for (i, &b) in buttons.buttons_index.iter().take(6).enumerate() {
        let button = [BTN_A, BTN_CDOWN, BTN_CRIGHT, BTN_CLEFT, BTN_CUP][b as usize];
        let pad = PadState { button, ..Default::default() };
        let mut prev = PadState::default();
        for k in 0..12 {
            prev = frame(&mut w, prev, if k < 8 { pad } else { PadState::default() });
            chimed |= sfx_on(&w, w.audio.frames, NA_SE_SY_TRE_BOX_APPEAR);
        }
        assert_eq!(quads_of(&w, |t| matches!(t, KTex::OcarinaBtn(_))).len(), 6 + i + 1, "note {i}");
    }
    assert!(chimed);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_SONG_PROMPT_DONE);
    // 30 frames on, idle: and with the cursor on the song, ready for A again.
    idle(&mut w, 32);
    assert_eq!(w.pause_ctx.main_state, PAUSE_MAIN_STATE_IDLE_CURSOR_ON_SONG);
    // B from there: the save prompt.
    press(&mut w, eng_input::pad::BTN_B);
    assert_eq!(w.pause_ctx.state, PAUSE_STATE_SAVE_PROMPT);
}

/// An adult with the Claim Check.
fn claim_check(s: &mut SaveContext) {
    s.adult = true;
    s.inventory.items[SLOT_TRADE_ADULT] = 0x37;
}

/// Kokiri Forest after Saria's greeting, as a child who has met the Deku Tree and has Zelda's letter
/// (EVENTCHKINF_09, EVENTCHKINF_OBTAINED_ZELDAS_LETTER), nowhere else visited.
fn kokiri_forest(a: &Arc<GameAssets>, f: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_KOKIRI_FOREST_0").expect("entrance");
    let mut save = SaveContext::new(e, false, oot_game::env::clock_time(10, 0) as u16);
    after_sarias_greeting(&mut save);
    save.set_event_chk_inf(0x09);
    save.set_event_chk_inf(0x40);
    f(&mut save);
    deku_tree_with(a, save)
}

#[test]
fn the_world_map_shows_where_link_has_been() {
    let Some(a) = assets() else { return };
    let mut w = kokiri_forest(&a, |s| s.set_gs_flags(11, 0x0F));
    // Scene_CommandMiscSettings: SCENE_KOKIRI_FOREST's area is WORLD_MAP_AREA_KOKIRI_FOREST (4), an
    // outdoor scene, so visited. Player_Init leaves infTable[INFTABLE_INDEX_1AX]: not a dungeon.
    assert_eq!((w.save.world_map_area, w.save.world_map_area_data, w.save.inf_table[0x1A]), (4, 1 << 4, 0));
    open(&mut w);
    // The points: the ranch, the market and the field shown (EVENTCHKINF_09, the letter), Death
    // Mountain to go to (the letter), Kokiri Forest shown.
    let mut points = [0u8; 20];
    points[4..8].copy_from_slice(&[1, 1, 1, 2]);
    points[10] = 1;
    assert_eq!(w.pause_ctx.world_map_points, points);
    assert_eq!(w.pause_ctx.trade_quest_marker, oot_game::kaleido::scope::TRADE_QUEST_MARKER_NONE);
    press(&mut w, BTN_R);
    turn(&mut w);
    assert_eq!((w.pause_ctx.page_index, w.pause_ctx.cursor_special_pos), (PAUSE_MAP, PAUSE_CURSOR_PAGE_LEFT));
    // The 15 strips; every cloud but none for Kokiri Forest (it has none: cloudFlagNums); the forest's
    // box (areaBoxPosX 49, areaBoxPosY 7, gWorldMapAreaBox2Tex); its name; no marker.
    assert_eq!(quads_of(&w, |t| matches!(t, KTex::WorldMapImage(_))).len(), 15);
    assert_eq!(quads_of(&w, |t| matches!(t, KTex::WorldMapCloud(_))).len(), 16);
    assert_eq!(quads_of(&w, |t| matches!(t, KTex::WorldMapAreaBox(_))), [([49, 7], [100, 255, 255, 255], KTex::WorldMapAreaBox(2))]);
    assert_eq!(quads_of(&w, |t| matches!(t, KTex::PositionName(_)))[0].2, KTex::PositionName(4));
    assert!(quads_of(&w, |t| t == KTex::WorldMapArrow).is_empty());
    // The dots: (0, 0, 255) shown, Death Mountain's pulsing towards yellow.
    let dots = quads_of(&w, |t| t == KTex::WorldMapDot);
    assert_eq!(dots.len(), 5);
    assert!(dots.iter().enumerate().all(|(i, d)| (d.1 == [0, 0, 255, 255]) == (i != 3)), "{dots:?}");
    // The cursor over the points shown, right along them, then the arrow.
    let world = PAUSE_WORLD_MAP as usize;
    let mut at = Vec::new();
    for i in 0..5 {
        nudge(&mut w, 80, 0);
        let p = &w.pause_ctx;
        at.push(p.cursor_point[world]);
        assert_eq!((p.cursor_item[PAUSE_MAP as usize] as i16, p.cursor_slot[PAUSE_MAP as usize] as i16), (at[i], 31 + at[i]));
        assert_eq!(quads_of(&w, |t| matches!(t, KTex::PointName(_)))[0].2, KTex::PointName(at[i] as u16));
        // Lon Lon Ranch's Gold Skulltulas (gsFlags' area 11) are all found.
        assert_eq!(quads_of(&w, |t| matches!(t, KTex::Icon24("gQuestIconGoldSkulltulaTex"))).len(), (at[i] == 4) as usize);
    }
    assert_eq!(at, [4, 5, 6, 7, 10]);
    nudge(&mut w, 80, 0);
    assert_eq!(w.pause_ctx.cursor_special_pos, PAUSE_CURSOR_PAGE_RIGHT);
    nudge(&mut w, -80, 0);
    assert_eq!(w.pause_ctx.cursor_point[world], 10);
}

#[test]
fn an_adults_trade_item_marks_the_world_map() {
    use oot_game::kaleido::scope::TRADE_QUEST_MARKER_NONE;
    use oot_game::kaleido::world_map::{scene_command_misc_settings, trade_quest_marker, world_map_points};
    let mut s = SaveContext::new(0, true, 0x8000);
    // From the Pocket Egg (0x2D) to the Claim Check (0x37): the point each is taken to.
    let marks: Vec<u8> = (0x2D..=0x37)
        .map(|i| {
            s.inventory.items[SLOT_TRADE_ADULT] = i;
            trade_quest_marker(&s)
        })
        .collect();
    assert_eq!(marks, [8, 8, 9, 8, 9, 2, 7, 11, 3, 7, 7]);
    s.bgs_flag = true;
    assert_eq!(trade_quest_marker(&s), TRADE_QUEST_MARKER_NONE, "Biggoron's Sword had");
    s.inventory.items[SLOT_TRADE_ADULT] = ITEM_NONE;
    assert_eq!(trade_quest_marker(&s), TRADE_QUEST_MARKER_NONE);
    // Drawn: with the Claim Check, the arrow over Death Mountain's point (24, 47), 10 up and
    // bobbing by 3 (sTradeQuestMarkerBobY), pulsing under the page's alpha.
    if let Some(a) = assets() {
        let mut w = kokiri_forest(&a, claim_check);
        open(&mut w);
        press(&mut w, BTN_R);
        turn(&mut w);
        let mut ys = std::collections::BTreeSet::new();
        for _ in 0..40 {
            idle(&mut w, 1);
            let arrow = quads_of(&w, |t| t == KTex::WorldMapArrow);
            assert_eq!((arrow.len(), arrow[0].0[0], arrow[0].1[0], arrow[0].1[2], arrow[0].1[3]), (1, 24, 255, 0, 255));
            ys.insert(arrow[0].0[1]);
        }
        assert_eq!(ys.into_iter().collect::<Vec<_>>(), [54, 57]);
    }
    // A new save: only Kokiri Forest, to go to.
    let mut only_kokiri = [0; 20];
    only_kokiri[10] = 2;
    assert_eq!(world_map_points(&SaveContext::new(0, false, 0x8000)), only_kokiri);
    // An adult's Bazaar (0x2C, the market's area 14) is Kakariko's; indoors, nothing is visited; in a
    // cutscene nor is Hyrule Field (0x51).
    s.world_map_area_data = 0;
    scene_command_misc_settings(&mut s, 0x2C, 14);
    assert_eq!((s.world_map_area, s.world_map_area_data), (1, 0));
    s.cutscene_index = 0xFFF0;
    scene_command_misc_settings(&mut s, 0x51, 0);
    assert_eq!(s.world_map_area_data, 0);
    s.cutscene_index = 0;
    scene_command_misc_settings(&mut s, 0x51, 0);
    assert_eq!(s.world_map_area_data, 1);
}

#[test]
fn start_does_nothing_during_the_scenes_fade_in() {
    let Some(a) = assets() else { return };
    let save = preset_save(&a, "deku-tree-slingshot");
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    idle(&mut w, 1);
    // KaleidoSetup_Update: transitionMode isn't TRANS_MODE_OFF yet.
    assert_ne!(w.transition.mode, oot_game::transition::TRANS_MODE_OFF);
    press(&mut w, BTN_START);
    assert_eq!((w.pause_ctx.state, w.r_update_rate), (PAUSE_STATE_OFF, 3));
}

/// Every quad of a session through the menu: open, the cursor about, an equip, the four pages,
/// closed.
fn session_quads(w: &mut PlayState) -> Vec<(KQuad, Vec<oot_game::kaleido::gfx::Vtx>)> {
    let mut all = Vec::new();
    let grab = |w: &PlayState, all: &mut Vec<_>| {
        for q in &w.pause_ctx.gfx.quads {
            all.push((q.clone(), w.pause_ctx.cursor_vtx.clone()));
        }
    };
    press(w, BTN_START);
    for _ in 0..30 {
        grab(w, &mut all);
        idle(w, 1);
    }
    for (x, y) in [(-80, 0), (0, -80), (80, 0), (80, 0)] {
        nudge(w, x, y);
        grab(w, &mut all);
    }
    nudge(w, -80, 0);
    press(w, BTN_CRIGHT);
    for _ in 0..12 {
        grab(w, &mut all);
        idle(w, 1);
    }
    for _ in 0..4 {
        press(w, BTN_R);
        for _ in 0..20 {
            grab(w, &mut all);
            idle(w, 1);
        }
    }
    press(w, BTN_START);
    for _ in 0..12 {
        grab(w, &mut all);
        idle(w, 1);
    }
    all
}

#[test]
fn every_quad_drawn_is_baked_and_covers_its_whole_texture() {
    let Some(a) = assets() else { return };
    let Some(pack) = pack() else { return };
    let mut save = preset_save(&a, "deku-tree-slingshot-owned");
    save.inventory.items[SLOT_BOW] = ITEM_BOW;
    save.inventory.quest_items = 0x20FF_FFFF;
    save.inventory.gs_tokens = 52;
    let mut w = deku_tree_with(&a, save);
    let mut quads = session_quads(&mut w);
    quads.extend(session_quads(&mut kokiri_forest(&a, claim_check)));
    assert!(quads.len() > 1000);
    let baked = oot_game::kaleido::gfx::bake_list();
    let mut kinds = std::collections::BTreeSet::new();
    for (q, cursor) in &quads {
        assert!(baked.contains(&(q.tex, q.cc)), "{:?} under {:?} isn't baked", q.tex, q.cc);
        kinds.insert((q.tex, q.cc));
        // The recorder's premise: the quad's texture coordinates span its texture (10.5), but for
        // Link's picture, whose strips are its fragments' 32 rows (the last 16: 112 in all).
        let v = q.resolve(cursor);
        if let KTex::PlayerImage(i) = q.tex {
            assert_eq!((v[1].tc[0], v[2].tc[1]), (64 * 32, if i == 3 { 16 } else { 32 } * 32));
            continue;
        }
        let (w, h) = q.tex.size();
        assert_eq!((v[1].tc[0] as u32, v[2].tc[1] as u32), (w * 32, h * 32), "{:?}", q.tex);
    }
    for (t, c) in kinds {
        let key = oot_game::pack::keys::bake(&oot_game::kaleido::gfx::bake_name(t, c));
        assert!(pack.assets.try_get::<eng_gfx::DrawList>(&key).ok().flatten().is_some(), "{key} isn't in the pack");
    }
    // The HUD's pause part: START's label ("Return": DO_ACTION_RETURN), B's ("SAVE").
    for action in [oot_game::interface::DO_ACTION_RETURN, DO_ACTION_SAVE] {
        let key = oot_game::pack::keys::bake(&format!("hud/do_action_rect/{action:02x}"));
        assert!(pack.assets.try_get::<eng_gfx::DrawList>(&key).ok().flatten().is_some(), "{key}");
    }
}

#[test]
fn a_quads_bake_is_a_unit_quad_coloured_vertex_by_vertex() {
    let Some(pack) = pack() else { return };
    use oot_game::kaleido::gfx::{Cc, MESH_ORDER, bake_name};
    // The bake's triangles in the C's quadrangle order (0, 2, 3) and (0, 3, 1) over the unit
    // quad's corners (0, 0), (1, 0), (0, -1), (1, -1): the order DrawParams::vertex_colors follows.
    let key = oot_game::pack::keys::bake(&bake_name(KTex::Cursor(0), Cc::PrimEnvTexel));
    let d = pack.assets.try_get::<eng_gfx::DrawList>(&key).unwrap().unwrap();
    let verts: Vec<[f32; 2]> = d.batches.iter().flat_map(|b| b.vertices.iter().map(|v| [v.pos.x, v.pos.y])).collect();
    let corner = [[0.0, 0.0], [1.0, 0.0], [0.0, -1.0], [1.0, -1.0]];
    assert_eq!(verts, MESH_ORDER.iter().map(|&k| corner[k]).collect::<Vec<_>>());
}

#[test]
fn the_scene_behind_the_menu_stops() {
    let Some(a) = assets() else { return };
    let mut w = deku_tree(&a, "deku-tree-slingshot");
    open(&mut w);
    let draw = |w: &PlayState| {
        let mut out = oot_game::play::DrawOut::default();
        let f = w.current_frame();
        w.draw(&f, &oot_game::play::ViewInfo::new(Vec3::ZERO, glam::Mat4::IDENTITY), &mut out);
        out
    };
    let (gf, time) = (w.gameplay_frames, w.save.day_time);
    let before = draw(&w);
    idle(&mut w, 10);
    let after = draw(&w);
    // Play_Update's actors, effects and cameras stop; Environment_Update's time with them; the
    // scene's lists (Play_Draw doesn't draw it over the saved frame) the same.
    assert_eq!((w.gameplay_frames, w.save.day_time), (gf, time));
    assert_eq!((before.opa, before.xlu), (after.opa, after.xlu));
    // The menu's list, in its own perspective.
    assert!(!after.pause.is_empty());
    assert_eq!(after.pause_view, Some(oot_game::kaleido::gfx::PAUSE_VIEW));
}
