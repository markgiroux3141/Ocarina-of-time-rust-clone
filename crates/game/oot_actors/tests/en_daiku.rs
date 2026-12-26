//! The captured carpenters (`z_en_daiku.c`) against the C: Ichiro (0x0100, `rot.z` 0x11) in his cell
//! in the Thieves' Hideout's (`gerudoway`) room 2, and the four of them in their tent; an adult on
//! `shadow-medallion`.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::MeshKey;
use eng_input::pad::{BTN_A, PadState};
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_daiku::{self, Action, DaikuAnim, EnDaiku, TalkState};
use oot_actors::en_daiku_kakariko::{INFTABLE_176, INFTABLE_178};
use oot_actors::en_ge3::{EnGe3, PLAYER_CSACTION_7};
use oot_actors::en_geldb::EnGeldB;
use oot_actors::en_mk::EVENTINF_MARATHON_ACTIVE;
use oot_actors::en_mm2::{self, EnMm2, INFTABLE_17F};
use oot_actors::en_toryo::{EVENTCHKINF_CARPENTER_0_RESCUED, EVENTCHKINF_CARPENTER_1_RESCUED, EVENTCHKINF_CARPENTER_2_RESCUED, EVENTCHKINF_CARPENTER_3_RESCUED};
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::message::{HS_MARATHON, MSGMODE_TEXT_AWAIT_INPUT, TEXT_STATE_AWAITING_NEXT, TEXT_STATE_CHOICE, TEXT_STATE_DONE, TEXT_STATE_DONE_HAS_NEXT, TEXT_STATE_EVENT, TEXT_STATE_NONE};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::{SUBTIMER_STATE_OFF, SUBTIMER_STATE_UP_TICK, SaveContext};

const CARPENTERS: [u16; 4] = [EVENTCHKINF_CARPENTER_0_RESCUED, EVENTCHKINF_CARPENTER_1_RESCUED, EVENTCHKINF_CARPENTER_2_RESCUED, EVENTCHKINF_CARPENTER_3_RESCUED];
/// `item.h`.
const QUEST_MEDALLION_SPIRIT: u32 = 3;
/// Ichiro's cell door's switch, and his keeper's.
const DOOR: i32 = 1;
const FIGHT: i32 = 0x11;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn enter(a: &Arc<GameAssets>, entrance: &str, edit: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("shadow-medallion").unwrap();
    edit(&mut save);
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    idle(&mut w, 1);
    // (The hideout's text 0x21C stops everything as Link first comes by: En_Wonder_Talk2.)
    for h in w.actors.all() {
        if w.actors.get(h).is_some_and(|a| a.name() == "En_Wonder_Talk2") {
            w.actors.actor_mut(h).unwrap().kill();
        }
    }
    // (Link's way in, held: the enemies wait too.)
    idle(&mut w, 40);
    w
}

/// The carpenters `rescued` already, and in the hideout.
fn hideout(a: &Arc<GameAssets>, rescued: &[usize]) -> PlayState {
    enter(a, "ENTR_THIEVES_HIDEOUT_0", |s| rescued.iter().for_each(|&i| s.set_event_chk_inf(CARPENTERS[i])))
}

fn all<T: 'static + ActorImpl>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some_and(|a| !a.base().killed)).collect()
}

#[track_caller]
fn daiku(w: &PlayState, h: ActorHandle) -> &EnDaiku {
    w.actors.downcast(h).unwrap()
}

/// Link `d` ahead of `h`, facing it.
fn put(w: &mut PlayState, h: ActorHandle, d: f32) {
    let b = w.actors.actor(h).unwrap();
    let (p, yaw) = (b.world_pos, b.shape_rot.y);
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
        put(w, h, 50.0);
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

/// Ichiro with his keeper beaten and his door open.
fn freed(a: &Arc<GameAssets>, rescued: &[usize]) -> (PlayState, ActorHandle) {
    let mut w = hideout(a, rescued);
    let h = all::<EnDaiku>(&w)[0];
    for g in all::<EnGeldB>(&w) {
        w.actors.actor_mut(g).unwrap().kill();
    }
    idle(&mut w, 4);
    // EnDaiku_Jailed without an En_GeldB: joy, then EnDaiku_WaitFreedom.
    let d = daiku(&w, h);
    assert_eq!((d.action, d.current_anim, d.state_flags & en_daiku::ENDAIKU_STATEFLAG_GERUDODEFEATED != 0), (Action::WaitFreedom, Some(DaikuAnim::Celebrate), true));
    // The door shut: he offers nothing.
    put(&mut w, h, 50.0);
    idle(&mut w, 3);
    assert_ne!(w.player().target_actor, Some(h));
    w.flags.set_switch(DOOR);
    (w, h)
}

#[test]
fn a_carpenter_is_in_his_cell_until_rescued_and_then_in_the_tent() {
    let Some(a) = assets() else { return };
    let w = hideout(&a, &[]);
    let here = all::<EnDaiku>(&w);
    assert_eq!(here.len(), 1);
    let d = daiku(&w, here[0]);
    assert_eq!((d.ty(), d.start_fight_switch_flag, d.actor.shape_rot.z), (0, FIGHT, 0));
    assert_eq!((d.action, d.current_anim, d.talk_state), (Action::Jailed, Some(DaikuAnim::Stand), TalkState::CanTalk));
    assert_eq!((d.actor.target_mode, d.actor.scale), (6, Vec3::splat(0.01)));
    assert!(all::<EnDaiku>(&hideout(&a, &[0])).is_empty());
    // The tent: only the free ones; 1 and 3 sitting, following Link with head and torso alone.
    assert!(all::<EnDaiku>(&enter(&a, "ENTR_CARPENTERS_TENT_0", |_| {})).is_empty());
    let w = enter(&a, "ENTR_CARPENTERS_TENT_0", |s| CARPENTERS[..3].iter().for_each(|&f| s.set_event_chk_inf(f)));
    let mut found: Vec<_> = all::<EnDaiku>(&w).into_iter().map(|h| (daiku(&w, h).ty(), daiku(&w, h).current_anim, daiku(&w, h).state_flags & en_daiku::ENDAIKU_STATEFLAG_TRACK_WITH_FULL_BODY != 0)).collect();
    found.sort_by_key(|f| f.0);
    assert_eq!(found, [(0, Some(DaikuAnim::Shout), true), (1, Some(DaikuAnim::Sit), false), (2, Some(DaikuAnim::Shout), true)]);
}

#[test]
fn his_plea_brings_in_his_keeper() {
    let Some(a) = assets() else { return };
    let mut w = hideout(&a, &[]);
    let h = all::<EnDaiku>(&w)[0];
    let keeper = all::<EnGeldB>(&w)[0];
    let texts = talk(&mut w, h, 0, closed);
    assert_eq!(texts, [0x6007]);
    assert!(w.flags.get_switch(FIGHT));
    // She's dropped in (Link within 300 of her): he's no longer to be talked to.
    w.place_player(Vec3::new(-178.0, 0.0, -2624.0), 0);
    idle(&mut w, 3);
    assert!(!w.actors.downcast::<EnGeldB>(keeper).unwrap().invisible);
    let d = daiku(&w, h);
    assert_ne!(d.state_flags & en_daiku::ENDAIKU_STATEFLAG_GERUDOFIGHTING, 0);
    assert_eq!(d.actor.flags & (ACTOR_FLAG_ATTENTION_ENABLED | ACTOR_FLAG_FRIENDLY), 0);
}

#[test]
fn freed_he_gives_thanks_and_runs_out() {
    let Some(a) = assets() else { return };
    // His thanks by how many are already free.
    for (rescued, text) in [(&[][..], 0x605B), (&[1], 0x605C), (&[1, 2], 0x605D)] {
        let (mut w, h) = freed(&a, rescued);
        let texts = talk(&mut w, h, 0, |w| w.actors.get(h).is_none() || daiku(w, h).talk_state == TalkState::NoTalk);
        assert_eq!(texts, [text]);
        if text != 0x605B {
            continue;
        }
        // EnDaiku_InitEscape: his flag, his camera for 100 frames, 5 a frame along his path.
        idle(&mut w, 2);
        assert!(w.save.get_event_chk_inf(CARPENTERS[0]));
        let d = daiku(&w, h);
        assert_eq!((d.current_anim, d.sub_cam_active), (Some(DaikuAnim::Run), true));
        assert_eq!(d.sub_cam_eye, d.init_pos + Mat4::from_rotation_y(d.actor.world_rot.y as f32 * std::f32::consts::PI / 32768.0).transform_point3(en_daiku::ESCAPE_SUB_CAM_PARAMS[0].0));
        let mut top = 0.0f32;
        let mut n = 0;
        while w.actors.get(h).is_some() {
            top = top.max(daiku(&w, h).actor.speed_xz);
            idle(&mut w, 1);
            n += 1;
            assert!(n < 1000, "never out");
        }
        assert_eq!(top, 5.0);
        // The others aren't free: no Gerudo, and Player let go (PLAYER_CSACTION_7).
        assert!(all::<EnGe3>(&w).is_empty());
        assert!(w.player().cs_mode == PLAYER_CSACTION_7 || w.player().prev_cs_mode == PLAYER_CSACTION_7 || w.player().cs_mode == 0);
    }
}

#[test]
fn the_last_one_leaves_the_gerudo_with_the_card() {
    let Some(a) = assets() else { return };
    let (mut w, h) = freed(&a, &[1, 2, 3]);
    let (home, yaw) = (daiku(&w, h).init_pos, daiku(&w, h).init_rot.y);
    let texts = talk(&mut w, h, 0, |w| w.actors.get(h).is_none() || daiku(w, h).talk_state == TalkState::NoTalk);
    assert_eq!(texts, [0x605E]);
    let mut n = 0;
    while all::<EnGe3>(&w).is_empty() {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 1000, "she never came");
    }
    // D_809E4148 (0, 0, 120) turned by initRot.y, facing back.
    let g = w.actors.actor(all::<EnGe3>(&w)[0]).unwrap();
    let want = home + Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw)) * 120.0;
    assert!((g.home_pos - want).length() < 0.5, "{} for {want}", g.home_pos);
    assert!((g.home_rot.y.wrapping_sub(yaw.wrapping_add(-0x8000))).abs() <= 2);
    assert_eq!(g.params, 2);
}

#[test]
fn their_talk_in_the_tent() {
    let Some(a) = assets() else { return };
    // (type, the Spirit Medallion, first text, text after it). 0x6061 and 0x6064 run on into the next
    // ones by themselves (MESSAGE_TEXTID); his own stays the first.
    for (ty, spirit, first, after) in
        [(0, false, 0x605F, 0x605F), (1, false, 0x6061, 0x6062), (2, false, 0x6064, 0x6065), (3, false, 0x6067, 0x6067), (0, true, 0x6060, 0x6060), (1, true, 0x6063, 0x6063), (2, true, 0x6066, 0x6066), (3, true, 0x6068, 0x6068)]
    {
        let mut w = enter(&a, "ENTR_CARPENTERS_TENT_0", |s| {
            CARPENTERS.iter().for_each(|&f| s.set_event_chk_inf(f));
            if spirit {
                s.inventory.quest_items |= 1 << QUEST_MEDALLION_SPIRIT;
            }
        });
        let h = all::<EnDaiku>(&w).into_iter().find(|&h| daiku(&w, h).ty() == ty).unwrap();
        // (They sit within 100 of each other: only him here.)
        for o in all::<EnDaiku>(&w).into_iter().filter(|&o| o != h) {
            w.actors.actor_mut(o).unwrap().kill();
        }
        idle(&mut w, 2);
        let mut want = vec![first];
        want.extend((first != after).then_some(after));
        assert_eq!(talk(&mut w, h, 0, closed), want, "{ty}");
        assert_eq!((w.save.get_inf_table(INFTABLE_176), w.save.get_inf_table(INFTABLE_178)), (first == 0x6061, first == 0x6064));
        idle(&mut w, 2);
        assert_eq!(talk(&mut w, h, 0, closed), [after], "{ty}");
    }
}

#[test]
fn he_is_drawn_as_kakarikos_carpenters() {
    let Some(a) = assets() else { return };
    let w = enter(&a, "ENTR_CARPENTERS_TENT_0", |s| CARPENTERS.iter().for_each(|&f| s.set_event_chk_inf(f)));
    let view = ViewInfo { eye: Vec3::ZERO, billboard: Mat4::IDENTITY };
    for h in all::<EnDaiku>(&w) {
        let d = daiku(&w, h);
        let mut out = DrawOut::default();
        d.draw(&d.render_state(), &w, &view, &mut out);
        let want = [format!("En_Daiku_Kakariko/skel{}", d.ty()), format!("En_Daiku_Kakariko/head{}", d.ty())];
        assert!(want.iter().all(|n| pack().unwrap().bake(n).is_ok()));
        assert_eq!(out.opa.iter().map(|c| c.mesh.clone()).collect::<Vec<_>>(), want.map(|n| MeshKey::named(keys::bake(&n))));
        // targetPosHeadLocal: the focus on his head.
        assert!(d.actor.focus_pos.y > d.actor.world_pos.y + 20.0);
    }
}

/// The Running Man (`z_en_mm2.c`), who sits in the carpenters' tent.
#[test]
fn the_running_mans_race() {
    let Some(a) = assets() else { return };
    // The carpenters not all free: 0x6086 (the shadow-medallion preset frees none).
    let man = |w: &PlayState| all::<EnMm2>(w)[0];
    let w = enter(&a, "ENTR_CARPENTERS_TENT_0", |_| {});
    assert_eq!(w.actors.actor(man(&w)).unwrap().text_id, 0x6086);
    let free = |s: &mut SaveContext| CARPENTERS.iter().for_each(|&f| s.set_event_chk_inf(f));

    // The first time: 158 seconds to beat (0x607D runs on into 0x607E, the choice); no: 0x6080, and
    // from then on 0x607E.
    let mut w = enter(&a, "ENTR_CARPENTERS_TENT_0", free);
    let h = man(&w);
    assert_eq!((w.actors.actor(h).unwrap().text_id, w.save.high_scores[HS_MARATHON as usize]), (0x607D, 158));
    assert_eq!(talk(&mut w, h, 1, closed), [0x607D, 0x607E, 0x6080]);
    assert!(w.save.get_inf_table(INFTABLE_17F));
    idle(&mut w, 2);
    // Yes: 0x607F, the race on, the sub timer counting up from 0 (Interface_SetSubTimer(0)).
    assert_eq!(talk(&mut w, h, 0, closed), [0x607E, 0x607F]);
    idle(&mut w, 1);
    assert!(w.save.get_event_inf(EVENTINF_MARATHON_ACTIVE));
    assert_ne!(w.save.sub_timer_state, SUBTIMER_STATE_OFF);
    assert!(w.save.sub_timer_seconds < 2);
    assert_eq!(w.actors.actor(h).unwrap().text_id, 0x6082);

    // With a better record than his: beaten by a second as he says so, Link's again once he answers.
    let mut w = enter(&a, "ENTR_CARPENTERS_TENT_0", |s| {
        free(s);
        s.set_inf_table(INFTABLE_17F);
        s.high_scores[HS_MARATHON as usize] = 100;
    });
    let h = man(&w);
    assert_eq!(talk(&mut w, h, 1, |w| w.msg_ctx.text_id == 0x607E), [0x6081, 0x607E]);
    assert_eq!(w.save.high_scores[HS_MARATHON as usize], 99);
    let texts = talk(&mut w, h, 1, closed);
    assert_eq!((texts.last(), w.save.high_scores[HS_MARATHON as usize]), (Some(&0x6080), 100));
}

/// The Running Man at the race's end, on the Lost Woods' bridge.
#[test]
fn the_races_end() {
    let Some(a) = assets() else { return };
    let race = |seconds: i16| {
        move |s: &mut SaveContext| {
            s.set_inf_table(INFTABLE_17F);
            s.set_event_inf(EVENTINF_MARATHON_ACTIVE);
            s.high_scores[HS_MARATHON as usize] = 158;
            s.sub_timer_state = SUBTIMER_STATE_UP_TICK;
            s.sub_timer_seconds = seconds;
        }
    };
    // Not racing: not there.
    let none = enter(&a, "ENTR_LOST_WOODS_8", |s| s.set_inf_table(INFTABLE_17F));
    assert!(all::<EnMm2>(&none).is_empty());
    for (seconds, text) in [(150, 0x6085), (200, 0x6084)] {
        let mut w = enter(&a, "ENTR_LOST_WOODS_8", race(seconds));
        let h = all::<EnMm2>(&w)[0];
        // (The clock back to where it was as Link came in.)
        w.save.sub_timer_seconds = seconds;
        assert_eq!(talk(&mut w, h, 0, |w| w.save.sub_timer_state == SUBTIMER_STATE_OFF), [text]);
        assert!(!w.save.get_event_inf(EVENTINF_MARATHON_ACTIVE));
        let record = w.save.high_scores[HS_MARATHON as usize];
        assert_eq!(record < 158, seconds < 158, "{record}");
        // Off at a run, gone after 60 frames.
        assert_eq!(w.actors.downcast::<EnMm2>(h).unwrap().action, en_mm2::Action::RunOff);
        idle(&mut w, 70);
        assert!(!w.actors.exists(h));
    }
}
