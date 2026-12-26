//! The Gerudos against the C: the white ones (`z_en_ge1.c`: the fortress's lookouts, the gate's
//! operator, the Training Ground's guard, the archery's host, the gatekeepers of the child's
//! layers), the purple patrols (`z_en_ge2.c`) and the one in red with the membership card
//! (`z_en_ge3.c`), in Gerudo's Fortress (`spot12`) at 10:00 on `shadow-medallion`, its intro seen.
//! Link stands at the entrance, out of everyone's sight, until a case puts him before one of them.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::MeshKey;
use eng_input::pad::{BTN_A, PadState};
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_ge1::{self, ACTOR_EN_GE1, Action as A1, AnimFunc, EnGe1, Ge1Anim};
use oot_actors::en_ge2::{self, ACTOR_EN_GE2, Action as A2, EnGe2, GE2_STATE_CAPTURING, GE2_STATE_KO, Update};
use oot_actors::en_ge3::{ACTOR_EN_GE3, Action as A3, EnGe3, PLAYER_CSACTION_7};
use oot_actors::en_toryo::{EVENTCHKINF_CARPENTER_0_RESCUED, EVENTCHKINF_CARPENTER_1_RESCUED, EVENTCHKINF_CARPENTER_2_RESCUED, EVENTCHKINF_CARPENTER_3_RESCUED};
use oot_actors::player::STATE1_23;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::collision_check::*;
use oot_game::item::{ITEM_BOW, ITEM_GERUDOS_CARD, ITEM_HOOKSHOT, ITEM_MASK_KEATON, ITEM_NONE, UPG_QUIVER, item_give};
use oot_game::message::{HS_HBA, MSGMODE_TEXT_AWAIT_INPUT, TEXT_STATE_AWAITING_NEXT, TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_DONE_HAS_NEXT, TEXT_STATE_EVENT, TEXT_STATE_NONE};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;
use oot_game::transition::TRANS_TRIGGER_START;

/// `EVENTCHKINF_B3`: the fortress's intro (`sEntranceCutsceneTable`).
const EVENTCHKINF_B3: u16 = 0xB3;
const CARPENTERS: [u16; 4] = [EVENTCHKINF_CARPENTER_0_RESCUED, EVENTCHKINF_CARPENTER_1_RESCUED, EVENTCHKINF_CARPENTER_2_RESCUED, EVENTCHKINF_CARPENTER_3_RESCUED];
/// The placements (`spot12_scene`'s actor list).
const TRAINING_GUARD: Vec3 = Vec3::new(38.0, 333.0, -1097.0);
const GATE_OPERATOR: Vec3 = Vec3::new(-950.0, 622.0, -3253.0);
const LOOKOUT: Vec3 = Vec3::new(682.0, 602.0, -307.0);
/// 0x0A00, `rot.z` 2, facing west (-0x4000).
const PATROL: Vec3 = Vec3::new(60.0, 333.0, -1428.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// Everyone updates wherever the camera is (it takes a while to come to where Link's put).
fn wake(w: &mut PlayState) {
    for h in w.actors.all() {
        if let Some(a) = w.actors.actor_mut(h) {
            a.flags |= ACTOR_FLAG_UPDATE_CULLING_DISABLED;
        }
    }
}

/// `id` spawned at `pos`, facing +z.
#[track_caller]
fn spawn(w: &mut PlayState, id: i16, pos: Vec3, params: i16) -> ActorHandle {
    let h = w.actor_spawn(id, pos, [0; 3], params).expect("spawned");
    wake(w);
    h
}

/// Link in the Thieves' Hideout's room 2, where `object_geldb` is.
fn hideout(a: &Arc<GameAssets>, edit: impl FnOnce(&mut SaveContext)) -> PlayState {
    enter(a, "ENTR_THIEVES_HIDEOUT_0", true, 10, edit)
}

/// Link in the fortress (its intro seen), `edit` applied to the save; the sounds logged.
fn fortress_as(a: &Arc<GameAssets>, adult: bool, hour: i32, edit: impl FnOnce(&mut SaveContext)) -> PlayState {
    enter(a, "ENTR_GERUDOS_FORTRESS_0", adult, hour, edit)
}

fn enter(a: &Arc<GameAssets>, entrance: &str, adult: bool, hour: i32, edit: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, adult, oot_game::env::clock_time(hour, 0) as u16);
    save.apply_preset("shadow-medallion").unwrap();
    save.set_event_chk_inf(EVENTCHKINF_B3);
    edit(&mut save);
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 30);
    wake(&mut w);
    w
}

fn fortress(a: &Arc<GameAssets>, edit: impl FnOnce(&mut SaveContext)) -> PlayState {
    fortress_as(a, true, 10, edit)
}

fn rescued(s: &mut SaveContext) {
    for f in CARPENTERS {
        s.set_event_chk_inf(f);
    }
}

#[track_caller]
fn at<T: 'static + ActorImpl>(w: &PlayState, home: Vec3) -> ActorHandle {
    w.actors.all().into_iter().find(|&h| w.actors.downcast::<T>(h).is_some_and(|a| a.base().home_pos == home)).expect("the placement")
}
#[track_caller]
fn ge1(w: &PlayState, h: ActorHandle) -> &EnGe1 {
    w.actors.downcast(h).unwrap()
}
#[track_caller]
fn ge2(w: &PlayState, h: ActorHandle) -> &EnGe2 {
    w.actors.downcast(h).unwrap()
}
#[track_caller]
fn ge3(w: &PlayState, h: ActorHandle) -> &EnGe3 {
    w.actors.downcast(h).unwrap()
}

/// Link `d` from `h`, `turn` round from ahead of it, facing it.
fn put(w: &mut PlayState, h: ActorHandle, d: f32, turn: i16) {
    let b = w.actors.actor(h).unwrap();
    let (p, yaw) = (b.world_pos, b.shape_rot.y.wrapping_add(turn));
    w.place_player(p + Vec3::new(eng_math::sin_s(yaw) * d, 0.0, eng_math::cos_s(yaw) * d), yaw.wrapping_add(-0x8000));
}

/// A till `h`, Link before it, is talked to; then A whenever the box waits (the choice made
/// `choice`), until `done`. The texts shown.
#[track_caller]
fn talk(w: &mut PlayState, h: ActorHandle, choice: u8, done: impl Fn(&PlayState) -> bool) -> Vec<u16> {
    let a = PadState { button: BTN_A, ..Default::default() };
    for _ in 0..30 {
        if w.player().target_actor == Some(h) || w.message_state() != TEXT_STATE_NONE {
            break;
        }
        put(w, h, 50.0, 0);
        idle(w, 1);
    }
    let (mut prev, mut texts, mut pressed_at) = (PadState::default(), Vec::new(), None);
    for _ in 0..1500 {
        let (st, mode) = (w.message_state(), w.msg_ctx.msg_mode);
        if st != TEXT_STATE_NONE && texts.last() != Some(&w.msg_ctx.text_id) {
            texts.push(w.msg_ctx.text_id);
        }
        if !texts.is_empty() && done(w) {
            return texts;
        }
        if pressed_at.is_some_and(|p| p != (st, mode)) {
            pressed_at = None;
        }
        if st == TEXT_STATE_CHOICE {
            w.msg_ctx.choice_index = choice;
        }
        let waits = texts.is_empty() || matches!(st, TEXT_STATE_AWAITING_NEXT | TEXT_STATE_DONE | TEXT_STATE_DONE_HAS_NEXT | TEXT_STATE_CHOICE | TEXT_STATE_EVENT) || mode == MSGMODE_TEXT_AWAIT_INPUT;
        let pad = if waits && prev.button == 0 && pressed_at.is_none() {
            pressed_at = (!texts.is_empty()).then_some((st, mode));
            a
        } else {
            PadState::default()
        };
        w.tick_with(scripted_input(prev, pad));
        prev = pad;
    }
    panic!("the talk didn't end: {texts:x?}");
}

fn closed(w: &PlayState) -> bool {
    w.message_state() == TEXT_STATE_NONE && w.msg_ctx.msg_mode == 0
}

fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}

/// A hit with `dmg_flags` on a cylinder, as the collision check leaves it.
fn hit(w: &PlayState, c: &mut ColliderCylinder, dmg_flags: u32) {
    let elem = ElemRef { col: ColliderRef { actor: w.player.unwrap(), id: 0 }, elem: 0 };
    c.base.ac_flags |= AC_HIT;
    c.info.ac_hit_elem = Some(HitElem { elem, at_dmg_info: ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: 0, damage: 0 }, ac_dmg_info: Default::default(), elem_material: 0 });
}
fn hit_ge2(w: &mut PlayState, h: ActorHandle, dmg_flags: u32) {
    let mut c = ge2(w, h).collider.clone();
    hit(w, &mut c, dmg_flags);
    w.actors.downcast_mut::<EnGe2>(h).unwrap().collider = c;
}

// The Gerudos in white.

#[test]
fn the_white_ones_start_by_type_and_by_the_carpenters() {
    let Some(a) = assets() else { return };
    // EnGe1_Init, none free: straight hair for types 1, 4 and 0x46; 1 and 0x46 watch in front,
    // 4 senses too.
    let mut w = fortress(&a, |_| {});
    for (home, ty, action) in [(TRAINING_GUARD, 0x46, A1::WatchForPlayerFrontOnly), (GATE_OPERATOR, 1, A1::WatchForPlayerFrontOnly), (LOOKOUT, 4, A1::WatchForAndSensePlayer)] {
        let g = ge1(&w, at::<EnGe1>(&w, home));
        assert_eq!((g.ty(), g.hairstyle, g.action), (ty, en_ge1::GE1_HAIR_STRAIGHT, action));
        assert_eq!((g.actor.scale, g.actor.culling_volume_distance), (Vec3::splat(0.01), 1200.0));
    }
    // The gate guard: spiky; the archery's host: bob, ATTENTION_RANGE_3, and watching too.
    let far = Vec3::new(-842.0, 3.0, 300.0);
    let g = spawn(&mut w, ACTOR_EN_GE1, far, 0);
    assert_eq!((ge1(&w, g).hairstyle, ge1(&w, g).action), (en_ge1::GE1_HAIR_SPIKY, A1::GetReaction_GateGuard));
    let g = spawn(&mut w, ACTOR_EN_GE1, far, 0x45);
    assert_eq!((ge1(&w, g).hairstyle, ge1(&w, g).action, ge1(&w, g).actor.target_mode), (en_ge1::GE1_HAIR_BOB, A1::WatchForPlayerFrontOnly, 3));
    // The valley's: killed for an adult.
    let g = w.actor_spawn(ACTOR_EN_GE1, far, [0; 3], 5);
    assert!(g.ok().is_none_or(|g| w.actors.actor(g).is_none_or(|a| a.killed)));
    // All four free (three aren't enough).
    let w = fortress(&a, |s| CARPENTERS[..3].iter().for_each(|&f| s.set_event_chk_inf(f)));
    assert_eq!(ge1(&w, at::<EnGe1>(&w, LOOKOUT)).action, A1::WatchForAndSensePlayer);
    let mut w = fortress(&a, rescued);
    for (home, action) in [(TRAINING_GUARD, A1::CheckForCard_GTGGuard), (GATE_OPERATOR, A1::CheckGate_GateOp), (LOOKOUT, A1::SetNormalText)] {
        assert_eq!(ge1(&w, at::<EnGe1>(&w, home)).action, action);
    }
    let g = spawn(&mut w, ACTOR_EN_GE1, far, 0x45);
    assert_eq!(ge1(&w, g).action, A1::Wait_Archery);
    // No bow: no host.
    w.save.set_inv_content(ITEM_BOW, ITEM_NONE);
    let g = w.actor_spawn(ACTOR_EN_GE1, far, [0; 3], 0x45);
    assert!(g.ok().is_none_or(|g| w.actors.actor(g).is_none_or(|a| a.killed)));
}

#[test]
fn a_lookout_catches_link_and_he_is_thrown_out() {
    let Some(a) = assets() else { return };
    // Without the hookshot the valley; with it the cell, 18 once he's been there.
    for (hookshot, been, entrance) in [(false, false, 0x1A5), (true, false, 0x3B4), (true, true, 0x5F8)] {
        let mut w = fortress(&a, |s| {
            if !hookshot {
                s.set_inv_content(ITEM_HOOKSHOT, ITEM_NONE);
            }
            if been {
                s.set_event_chk_inf(en_ge1::EVENTCHKINF_GERUDO_CAUGHT_TOWER_FALL);
            }
        });
        let h = at::<EnGe1>(&w, LOOKOUT);
        // Behind her, 60 off: neither in front nor within 50.
        put(&mut w, h, 60.0, -0x8000);
        idle(&mut w, 1);
        assert_eq!(ge1(&w, h).action, A1::WatchForAndSensePlayer);
        // Behind her within 50: sensed. EnGe1_SpotPlayer.
        put(&mut w, h, 45.0, -0x8000);
        idle(&mut w, 1);
        assert_eq!((ge1(&w, h).action, ge1(&w, h).cutscene_timer), (A1::KickPlayer, 30));
        assert_eq!((w.msg_ctx.text_id, sfx(&w, en_ge1::NA_SE_SY_FOUND)), (0x6000, 1));
        idle(&mut w, 1);
        assert_eq!(w.player().cs_mode, en_ge1::PLAYER_CSACTION_95);
        // EnGe1_KickPlayer: 30 down to 0 (29 more now), then out.
        idle(&mut w, 29);
        assert_eq!((ge1(&w, h).cutscene_timer, w.transition.trigger == TRANS_TRIGGER_START), (0, false));
        idle(&mut w, 1);
        assert_eq!(w.transition.next_entrance_index, entrance);
    }
}

#[test]
fn the_front_watchers_see_a_hundred_ahead() {
    let Some(a) = assets() else { return };
    let mut w = fortress(&a, |_| {});
    let h = at::<EnGe1>(&w, TRAINING_GUARD);
    // Behind her, and 110 ahead: unseen. (EnGe1_WatchForPlayerFrontOnly: 0x4300, < 100.)
    for (d, turn) in [(45.0, -0x8000), (110.0, 0), (80.0, 0x4400)] {
        put(&mut w, h, d, turn);
        idle(&mut w, 1);
        assert_eq!(ge1(&w, h).action, A1::WatchForPlayerFrontOnly, "{d} at {turn:#x}");
    }
    put(&mut w, h, 80.0, 0x4200);
    idle(&mut w, 1);
    assert_eq!(ge1(&w, h).action, A1::KickPlayer);
    // Hit from afar: caught too.
    let mut w = fortress(&a, |_| {});
    let h = at::<EnGe1>(&w, TRAINING_GUARD);
    w.actors.downcast_mut::<EnGe1>(h).unwrap().collider.base.ac_flags |= AC_HIT;
    idle(&mut w, 1);
    assert_eq!(ge1(&w, h).action, A1::KickPlayer);
}

#[test]
fn the_gate_operator_claps_and_the_gate_opens() {
    let Some(a) = assets() else { return };
    let mut w = fortress(&a, rescued);
    let h = at::<EnGe1>(&w, GATE_OPERATOR);
    // Params 0x0301: switch flag 3. 0x6017 (its message goes on to 0x6018: MESSAGE_TEXTID), then the
    // clap (its sound at frames 15 and 19).
    assert!(!w.flags.get_switch(3));
    let texts = talk(&mut w, h, 0, |w| ge1(w, h).action == A1::OpenGate_GateOp);
    assert_eq!(texts, [0x6017, 0x6018]);
    assert_eq!((ge1(&w, h).animation, ge1(&w, h).anim_func), (Ge1Anim::Clap, AnimFunc::StopFidget));
    let mut n = 0;
    while ge1(&w, h).action == A1::OpenGate_GateOp {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 60, "the claps never ended");
    }
    // The switch set, 50 frames, then the idle animation backwards, and 0x6018 from then on.
    assert_eq!((w.flags.get_switch(3), ge1(&w, h).cutscene_timer, sfx(&w, en_ge1::NA_SE_IT_HAND_CLAP)), (true, 50, 2));
    idle(&mut w, 50);
    assert_eq!(ge1(&w, h).action, A1::WaitUntilGateOpened_GateOp);
    idle(&mut w, 1);
    assert_eq!((ge1(&w, h).action, ge1(&w, h).animation), (A1::CheckGate_GateOp, Ge1Anim::Idle));
    let texts = talk(&mut w, h, 0, |w| closed(w) && ge1(w, h).action == A1::CheckGate_GateOp);
    assert_eq!(texts, [0x6018]);
}

#[test]
fn the_training_grounds_guard_takes_ten_rupees() {
    let Some(a) = assets() else { return };
    // QUEST_GERUDOS_CARD had: 0x6014; under 10 rupees 0x6016.
    let with = |rupees: i16| {
        move |s: &mut SaveContext| {
            rescued(s);
            item_give(s, None, ITEM_GERUDOS_CARD);
            s.rupees = rupees;
        }
    };
    let mut w = fortress(&a, with(9));
    let h = at::<EnGe1>(&w, TRAINING_GUARD);
    let texts = talk(&mut w, h, 0, |w| closed(w) && ge1(w, h).action == A1::CheckForCard_GTGGuard);
    assert_eq!((texts, w.save.rupees), (vec![0x6014, 0x6016], 9));
    // "No": back to the offer.
    let texts = talk(&mut w, h, 1, |w| closed(w) && ge1(w, h).action == A1::CheckForCard_GTGGuard);
    assert_eq!(texts, [0x6014]);
    // 10: paid, 0x6015, the claps, switch 0x3A (params 0x3A46), then 0x6001 for good.
    let mut w = fortress(&a, with(10));
    let h = at::<EnGe1>(&w, TRAINING_GUARD);
    let texts = talk(&mut w, h, 0, |w| ge1(w, h).action == A1::SetNormalText);
    assert_eq!(texts, [0x6014, 0x6015]);
    assert!(w.flags.get_switch(0x3A));
    // Rupees_ChangeBy fills the accumulator, taken off a rupee a frame.
    assert_eq!(w.save.rupees, 0);
    let texts = talk(&mut w, h, 0, |w| closed(w) && ge1(w, h).action == A1::SetNormalText);
    assert_eq!(texts, [0x6001]);
}

#[test]
fn a_child_at_the_gate_is_waved_off() {
    let Some(a) = assets() else { return };
    let mut w = fortress_as(&a, false, 10, rescued);
    let p = w.player().actor.world_pos;
    let h = spawn(&mut w, ACTOR_EN_GE1, p + Vec3::new(0.0, 0.0, -150.0), 0);
    // EnGe1_GetReaction_GateGuard: 0x6069 without a mask, and gGerudoWhiteDismissiveAnim.
    talk(&mut w, h, 0, |w| ge1(w, h).action == A1::Talk_GateGuard);
    assert_eq!((w.msg_ctx.text_id, ge1(&w, h).animation, ge1(&w, h).anim_func), (0x6069, Ge1Anim::Dismissive, AnimFunc::CueUpAnimation));
    // MASK_REACTION_SET_GERUDO_WHITE (sMaskReactionSets): the Keaton mask's 0x719D.
    talk(&mut w, h, 0, |w| closed(w) && ge1(w, h).action == A1::GetReaction_GateGuard);
    // (On C-Left, or Player takes it off.)
    w.save.equips.button_items[1] = ITEM_MASK_KEATON;
    w.player_mut().current_mask = 1;
    idle(&mut w, 1);
    assert_eq!(ge1(&w, h).actor.text_id, 0x719D);
}

#[test]
fn back_from_the_ride_the_host_judges_the_score() {
    let Some(a) = assets() else { return };
    // EnGe1_TalkAfterGame_Archery: (score, the heart's won, the quiver's won) -> text, action, the
    // quiver to give.
    let no = A1::TalkNoPrize_Archery;
    let win = A1::TalkWinPrize_Archery;
    for (score, heart, quiver, text, action, gives_quiver) in [
        (999, false, false, 0x6045, no, false),
        (1500, false, false, 0x6046, win, false),
        (1499, true, false, 0x6047, no, false),
        (1500, true, false, 0x6044, win, true),
        (1500, true, true, 0x6047, no, false),
    ] {
        let mut w = fortress(&a, |s| {
            rescued(s);
            s.set_event_inf(en_ge1::EVENTINF_HORSES_08);
            s.minigame_score = score;
            s.high_scores[HS_HBA as usize] = 1200;
            if heart {
                s.set_inf_table(en_ge1::INFTABLE_190);
            }
            if quiver {
                s.set_item_get_inf(en_ge1::ITEMGETINF_0F);
            }
        });
        // (The preset's ride isn't on: she'd be spawned by its scene; here she is by hand.)
        w.save.set_event_inf(en_ge1::EVENTINF_HORSES_08);
        let p = w.player().actor.world_pos;
        let h = spawn(&mut w, ACTOR_EN_GE1, p + Vec3::new(0.0, 0.0, 600.0), 0x45);
        assert_eq!(ge1(&w, h).action, A1::TalkAfterGame_Archery);
        idle(&mut w, 1);
        let g = ge1(&w, h);
        assert_eq!((g.actor.text_id, g.action, g.state_flags & en_ge1::GE1_STATE_GIVE_QUIVER != 0), (text, action, gives_quiver), "{score}");
        assert_ne!(g.actor.flags & ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED, 0);
        assert!(!w.save.get_event_inf(en_ge1::EVENTINF_HORSES_08));
        assert_eq!(w.save.high_scores[HS_HBA as usize], (score as i32).max(1200));
    }
}

#[test]
fn the_archerys_prize_and_its_price() {
    let Some(a) = assets() else { return };
    // Won with the first quiver (30): GI_QUIVER_40 given, ITEMGETINF_0F.
    let mut w = fortress(&a, |s| {
        rescued(s);
        s.minigame_score = 1500;
        s.set_inf_table(en_ge1::INFTABLE_190);
    });
    assert_eq!(w.save.cur_upg_value(UPG_QUIVER), 1);
    w.save.set_event_inf(en_ge1::EVENTINF_HORSES_08);
    let p = w.player().actor.world_pos;
    let h = spawn(&mut w, ACTOR_EN_GE1, p + Vec3::new(0.0, 0.0, -100.0), 0x45);
    talk(&mut w, h, 0, |w| closed(w) && ge1(w, h).action == A1::Wait_Archery);
    assert!(w.save.get_item_get_inf(en_ge1::ITEMGETINF_0F));
    assert_eq!(w.save.cur_upg_value(UPG_QUIVER), 2);
    // On foot: 0x603F. Riding (EnGe1_Wait_Archery reads PLAYER_STATE1_23): her text by what he's
    // done.
    idle(&mut w, 2);
    assert_eq!(ge1(&w, h).actor.text_id, 0x603F);
    // A loss leads on to the offer: 0x6045, 0x6041, yes with 20 rupees: the fortress by its first
    // entrance (0x129), cutscene 0xFFF0, the ride's flag, EVENTCHKINF_68; on foot Player's held
    // (PLAYER_CSACTION_1).
    for rupees in [19, 20] {
        let mut w = fortress(&a, |s| {
            rescued(s);
            s.rupees = rupees;
        });
        w.save.set_event_inf(en_ge1::EVENTINF_HORSES_08);
        let p = w.player().actor.world_pos;
        let h = spawn(&mut w, ACTOR_EN_GE1, p + Vec3::new(0.0, 0.0, -100.0), 0x45);
        assert_eq!(w.player().state1 & STATE1_23, 0);
        if rupees == 19 {
            let texts = talk(&mut w, h, 0, |w| closed(w) && ge1(w, h).action == A1::Wait_Archery);
            assert_eq!(texts, [0x6045, 0x6041, 0x85]);
            assert!(!w.save.get_event_chk_inf(en_ge1::EVENTCHKINF_68));
        } else {
            talk(&mut w, h, 0, |w| ge1(w, h).action == A1::WaitDoNothing);
            assert_eq!((w.transition.next_entrance_index, w.save.next_cutscene_index), (0x129, 0xFFF0));
            assert!(w.save.get_event_inf(en_ge1::EVENTINF_HORSES_08) && w.save.get_event_chk_inf(en_ge1::EVENTCHKINF_68));
        }
    }
}

// The Gerudos in purple.

#[test]
fn a_patrol_walks_her_beat() {
    let Some(a) = assets() else { return };
    let mut w = fortress(&a, |_| {});
    let h = at::<EnGe2>(&w, PATROL);
    // EnGe2_Init: params 0x0A00: walkDuration 100; rot.z 2: yDetectRange (2 + 1) * 40.
    let g = ge2(&w, h);
    assert_eq!((g.walk_duration, g.y_detect_range, g.actor.world_rot.z), (100, 120.0, 0));
    assert_eq!((g.action, g.update, g.walk_direction), (A2::Walk, Update::Guard, -0x4000));
    // 2 a frame (3: `speedRate` is R_UPDATE_RATE's half, 1.5), `walkTimer` up to 100; then about to face the other way (0x4000).
    let (x, t) = (g.actor.world_pos.x, g.walk_timer);
    idle(&mut w, 10);
    let g = ge2(&w, h);
    assert_eq!((g.walk_timer, g.actor.speed_xz), (t + 10, 2.0));
    assert!((g.actor.world_pos.x - (x - 30.0)).abs() < 0.1, "{x} to {}", g.actor.world_pos);
    idle(&mut w, (100 - (t + 10)) as usize + 1);
    let g = ge2(&w, h);
    assert_eq!((g.action, g.walk_direction, g.walk_timer, g.actor.speed_xz), (A2::AboutTurn, 0x4000, 0, 0.0));
    // The looking about once (its last frame), then round by 0x400 at most a frame (half the way
    // left): 0x8000 is 32 frames and some.
    let mut n = 0;
    while ge2(&w, h).action == A2::AboutTurn {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 200);
    }
    assert!(n > 32, "{n}");
    assert_eq!((ge2(&w, h).action, ge2(&w, h).actor.shape_rot.y), (A2::Walk, 0x4000));
}

/// The patrol stood still, looking about (not walking on), with Link `d` off at `turn`.
fn standing_patrol(a: &Arc<GameAssets>, hour: i32, d: f32, turn: i16) -> (PlayState, ActorHandle) {
    let mut w = fortress_as(a, true, hour, |_| {});
    let h = at::<EnGe2>(&w, PATROL);
    put(&mut w, h, d, turn);
    (w, h)
}

#[test]
fn a_patrol_sees_what_is_ahead_and_no_further() {
    let Some(a) = assets() else { return };
    // Ge2_DetectPlayerInUpdate: 0x2000 either side, 375 by day and 187.5 by night.
    for (hour, d, turn, seen) in [(10, 200.0, 0, true), (22, 200.0, 0, false), (22, 170.0, 0, true), (10, 200.0, 0x2400, false), (10, 200.0, -0x8000, false)] {
        let (mut w, h) = standing_patrol(&a, hour, d, turn);
        // (The second frame: his head is where the first drew it.)
        idle(&mut w, 2);
        let g = ge2(&w, h);
        assert_eq!(g.state_flags & GE2_STATE_CAPTURING != 0, seen, "{hour}:00, {d} at {turn:#x}");
        if seen {
            assert_eq!((g.action, g.actor.speed_xz, w.msg_ctx.text_id, sfx(&w, en_ge1::NA_SE_SY_FOUND)), (A2::CaptureTurn, 0.0, 0x6000, 1));
        }
    }
    // Above her by more than 120: unseen.
    let (mut w, h) = standing_patrol(&a, 10, 100.0, 0);
    let p = w.player().actor.world_pos;
    w.place_player(p + Vec3::Y * 200.0, 0);
    idle(&mut w, 1);
    assert_eq!(ge2(&w, h).state_flags & GE2_STATE_CAPTURING, 0);
}

#[test]
fn caught_by_a_patrol_link_is_thrown_out() {
    let Some(a) = assets() else { return };
    let (mut w, h) = standing_patrol(&a, 10, 150.0, 0x1000);
    idle(&mut w, 2);
    // EnGe2_CaptureTurn to him (0x1000 off), then the charge at 4 for 50 frames, stopped within 50.
    let mut n = 0;
    while ge2(&w, h).action == A2::CaptureTurn {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 20);
    }
    assert_eq!((ge2(&w, h).action, ge2(&w, h).timer, ge2(&w, h).actor.speed_xz), (A2::CaptureCharge, 50, 4.0));
    idle(&mut w, 40);
    let g = ge2(&w, h);
    assert_eq!((g.action, g.actor.speed_xz, g.timer), (A2::CaptureClose, 0.0, 10));
    assert!(g.actor.xz_dist_to_player < 50.0);
    idle(&mut w, 11);
    // With the hookshot, the first time: ENTR_GERUDOS_FORTRESS_17.
    assert_eq!(w.transition.next_entrance_index, 0x3B4);
}

#[test]
fn a_patrol_turns_to_link_beside_her_and_a_guard_catches_him_at_once() {
    let Some(a) = assets() else { return };
    // Ge2_DetectPlayerInAction: within 50, 2: EnGe2_TurnPlayerSpotted, by 0x600 a frame.
    let (mut w, h) = standing_patrol(&a, 10, 45.0, -0x8000);
    idle(&mut w, 1);
    let g = ge2(&w, h);
    assert_eq!((g.action, g.player_spotted_param, g.actor.speed_xz), (A2::TurnPlayerSpotted, 2, 0.0));
    let yaw = g.actor.shape_rot.y;
    idle(&mut w, 1);
    assert_eq!((ge2(&w, h).actor.shape_rot.y.wrapping_sub(yaw) as i32).abs(), 0x600);
    // GE2_TYPE_STATIONARY (0xFF01): within 100 wherever he is.
    let mut w = fortress(&a, |_| {});
    let p = w.player().actor.world_pos;
    let h = spawn(&mut w, ACTOR_EN_GE2, p + Vec3::new(0.0, 0.0, 90.0), 0xFF01u16 as i16);
    assert_eq!((ge2(&w, h).action, ge2(&w, h).y_detect_range), (A2::Stand, 40.0));
    idle(&mut w, 2);
    assert_ne!(ge2(&w, h).state_flags & GE2_STATE_CAPTURING, 0);
}

#[test]
fn hit_she_falls_and_the_hookshot_stuns_her() {
    let Some(a) = assets() else { return };
    let mut w = fortress(&a, |_| {});
    let h = at::<EnGe2>(&w, PATROL);
    // DMG_HOOKSHOT: the blue filter, 400 & 0xFF = 144 frames; EnGe2_UpdateStunned.
    hit_ge2(&mut w, h, DMG_HOOKSHOT);
    idle(&mut w, 1);
    let g = ge2(&w, h);
    assert_eq!((g.update, g.actor.color_filter_timer), (Update::Stunned, 144));
    // Blind: Link before her.
    put(&mut w, h, 60.0, 0);
    idle(&mut w, 5);
    assert_eq!((ge2(&w, h).update, ge2(&w, h).state_flags & GE2_STATE_CAPTURING), (Update::Stunned, 0));
    // A sword's hit: knocked out, for good, no more to hit or to target; stars once she's down.
    hit_ge2(&mut w, h, DMG_SWORD);
    idle(&mut w, 1);
    let g = ge2(&w, h);
    assert_eq!((g.action, g.update, g.actor.color_filter_timer), (A2::KnockedOut, Update::Guard, 0));
    assert_ne!(g.state_flags & GE2_STATE_KO, 0);
    assert_eq!(sfx(&w, en_ge2::NA_SE_VO_SK_CRASH), 1);
    idle(&mut w, 200);
    let g = ge2(&w, h);
    assert_eq!((g.action, g.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED), (A2::KnockedOut, 0));
    // The carpenters free while she's down: she stays so.
    CARPENTERS.iter().for_each(|&f| w.save.set_event_chk_inf(f));
    idle(&mut w, 1);
    assert_eq!(ge2(&w, h).update, Update::Guard);
    let standing = w.actors.all().into_iter().filter(|&o| o != h).filter_map(|o| w.actors.downcast::<EnGe2>(o)).collect::<Vec<_>>();
    assert!(!standing.is_empty() && standing.iter().all(|g| g.update == Update::Friendly));
}

#[test]
fn once_the_carpenters_are_free_a_patrol_talks() {
    let Some(a) = assets() else { return };
    let mut w = fortress(&a, rescued);
    let h = at::<EnGe2>(&w, PATROL);
    assert_eq!((ge2(&w, h).update, ge2(&w, h).actor.target_mode), (Update::Friendly, 6));
    let texts = talk(&mut w, h, 0, |w| closed(w) && ge2(w, h).update == Update::Friendly);
    // 0x6005; then (GE2_TYPE_PATROLLING) EnGe2_AboutTurn.
    assert_eq!(texts, [0x6005]);
    assert_eq!(ge2(&w, h).state_flags & GE2_STATE_CAPTURING, 0);
    assert_ne!(ge2(&w, h).action, A2::SetActionAfterTalk);
}

// The one in red, and the card.

#[test]
fn the_card_is_given_at_once() {
    let Some(a) = assets() else { return };
    for ge2_giver in [false, true] {
        let mut w = if ge2_giver { fortress(&a, rescued) } else { hideout(&a, rescued) };
        assert!(!w.save.check_quest_item(en_ge1::QUEST_GERUDOS_CARD));
        let p = w.player().actor.world_pos + Vec3::new(0.0, 0.0, -60.0);
        // En_Ge3, or En_Ge2's GE2_TYPE_GERUDO_CARD_GIVER (2).
        let (id, params) = if ge2_giver { (ACTOR_EN_GE2, 2) } else { (ACTOR_EN_GE3, 0) };
        let h = spawn(&mut w, id, p, params);
        if !ge2_giver {
            assert_eq!(ge3(&w, h).action, A3::ForceTalk);
            // EnGe3_ForceTalk's first frame: Player held (PLAYER_CSACTION_7), and the talk offered.
            idle(&mut w, 1);
            assert_eq!((ge3(&w, h).unk_30c & 4, ge3(&w, h).actor.text_id), (4, 0x6004));
            assert!([w.player().cs_mode, w.player().prev_cs_mode].contains(&PLAYER_CSACTION_7) || w.message_state() != TEXT_STATE_NONE);
        }
        // 0x6004, the card (its own text), and then she only answers 0x6005.
        let texts = talk(&mut w, h, 0, |w| closed(w) && w.save.check_quest_item(en_ge1::QUEST_GERUDOS_CARD));
        assert_eq!(texts[0], 0x6004);
        idle(&mut w, 3);
        assert_eq!(w.actors.actor(h).unwrap().text_id, 0x6005);
        assert_eq!(w.actors.actor(h).unwrap().flags & ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED, 0);
        if !ge2_giver {
            assert_eq!((ge3(&w, h).action, ge3(&w, h).not_talking), (A3::WaitLookAtPlayer, true));
        } else {
            assert_eq!((ge2(&w, h).action, ge2(&w, h).update), (A2::WaitLookAtPlayer, Update::Friendly));
        }
    }
}

#[test]
fn they_are_drawn_with_their_eyes_and_hair() {
    let Some(a) = assets() else { return };
    let mut w = fortress(&a, |_| {});
    let (white, purple) = (at::<EnGe1>(&w, LOOKOUT), at::<EnGe2>(&w, PATROL));
    let view = ViewInfo { eye: Vec3::ZERO, billboard: Mat4::IDENTITY };
    let names = |w: &PlayState, h: ActorHandle| {
        let act = w.actors.get(h).unwrap();
        let mut out = DrawOut::default();
        act.draw(&act.render_state(), w, &view, &mut out);
        out.opa.into_iter().map(|c| c.mesh).collect::<Vec<_>>()
    };
    let key = |n: String| {
        assert!(pack().unwrap().bake(&n).is_ok(), "{n}");
        MeshKey::named(keys::bake(&n))
    };
    w.actors.downcast_mut::<EnGe1>(white).unwrap().eye_index = 2;
    w.actors.downcast_mut::<EnGe2>(purple).unwrap().eye_index = 1;
    assert_eq!(names(&w, white), [key("En_Ge1/eye2".into()), key("En_Ge1/hair1".into())]);
    assert_eq!(names(&w, purple), [key(en_ge2::bake_name(1))]);
    let mut w = hideout(&a, |_| {});
    let p = w.player().actor.world_pos;
    let red = spawn(&mut w, ACTOR_EN_GE3, p, 0);
    // The red one: the body without the veil and the swords, and the head.
    assert_eq!(names(&w, red), [key("En_Ge3/body".into()), key("En_Ge3/head0".into())]);
}
