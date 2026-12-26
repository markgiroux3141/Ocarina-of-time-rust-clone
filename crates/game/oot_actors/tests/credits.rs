//! GAME-19 against the C: the credits. Their crowd (`z_demo_ec.c`) at Lon Lon Ranch, and the staff's
//! texts (`Message_OpenText`'s 0x500 to 0x5FF, `sStaffMessageEntryTable`). Expected values are worked
//! out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use oot_actors::demo_ec::{DemoEc, KING_ZORA, MIDO, Mode};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// The ranch as the credits enter it (`gSaveContext.save.cutsceneIndex`).
fn ranch(a: &Arc<GameAssets>, cutscene: u16) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_LON_LON_RANCH_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("castle-escape").unwrap();
    save.cutscene_index = cutscene;
    oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init")
}

#[test]
fn everyone_dances_at_the_ranch() {
    let Some(a) = assets() else { return };
    let mut seen = std::collections::BTreeSet::new();
    for cutscene in 0xFFF3..=0xFFF7 {
        let mut w = ranch(&a, cutscene);
        idle(&mut w, 40);
        let people: Vec<_> = w.actors.all().into_iter().filter_map(|h| w.actors.downcast::<DemoEc>(h)).collect();
        assert!(!people.is_empty(), "{cutscene:#x}: nobody");
        for p in people {
            let who = p.actor.params as i32;
            seen.insert(who);
            // DemoEc_InitCommon ran (the objects were there): the update past 0, its own for the king
            // and Mido, whose eyes begin at 3.
            let want = if matches!(who, KING_ZORA | MIDO) { Mode::Cue } else { Mode::Dance };
            assert_eq!(p.mode, want, "{cutscene:#x}: person {who}");
            // DemoEc_InitGorons: Biggoron 15 times, Medigoron 5 times 0.01.
            let scale = match who {
                32 => 0.15,
                33 => 0.05,
                _ => 0.01,
            };
            assert!((p.actor.scale.x - scale).abs() < 1e-6, "person {who}: {}", p.actor.scale.x);
        }
    }
    // The ranch's layers 7 to 11 place these.
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), (0..=4).chain(9..=34).collect::<Vec<i32>>());
}

#[test]
fn the_staff_roll_is_the_credits_own_table() {
    let Some(a) = assets() else { return };
    let staff = a.messages.staff.as_ref().expect("the staff's messages");
    let ids: Vec<u16> = staff.entries.iter().map(|e| e.text_id).filter(|&t| t != 0xFFFF).collect();
    assert!(!ids.is_empty() && ids.iter().all(|t| (0x500..0x600).contains(t)), "{ids:x?}");
    let mut w = ranch(&a, 0xFFF3);
    idle(&mut w, 1);
    // Message_OpenText: scale 85, lines 6 apart, x 20, YREG(1) 48; the text from the staff's file.
    w.with_msg(|m, f| m.start_textbox(f, ids[0], None));
    assert_eq!((w.msg_ctx.regs.text_char_scale, w.msg_ctx.regs.text_line_spacing, w.msg_ctx.regs.text_init_xpos, w.msg_ctx.regs.yreg_1), (85, 6, 20, 48));
    assert_eq!(w.msg_ctx.font.msg_buf, staff.raw(ids[0]).unwrap());
    // Any other text after it: 75, 12, 65.
    w.with_msg(|m, f| m.start_textbox(f, 0x5048, None));
    assert_eq!((w.msg_ctx.regs.text_char_scale, w.msg_ctx.regs.text_line_spacing, w.msg_ctx.regs.text_init_xpos), (75, 12, 65));
}
