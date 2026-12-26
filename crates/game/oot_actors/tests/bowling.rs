//! The Bombchu Bowling Alley against the C: its shopkeeper (`z_en_bom_bowl_man.c`), the walls
//! (`z_bg_bowl_wall.c`), their targets (`z_en_wall_tubo.c`), the hole (`z_en_bom_bowl_pit.c`) and the
//! fence (`z_bg_bom_guard.c`). Expected values are worked out from the C in the comments; Bombchus
//! are put where they'd hit, not thrown.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_A, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::bg_bom_guard::BgBomGuard;
use oot_actors::bg_bowl_wall::{self, BgBowlWall, S_WALL_ROTS, S_WALL_TARGET_POSITIONS};
use oot_actors::en_bom_bowl_man::*;
use oot_actors::en_bom_bowl_pit::{EnBomBowlPit, ITEMGETINF_BOWLING_BOMB_BAG, ITEMGETINF_BOWLING_HEART_PIECE};
use oot_actors::en_bom_chu::{ACTOR_EN_BOM_CHU, EnBomChu};
use oot_actors::en_ex_item::{EXITEM_BOMB_BAG_BOWLING, EXITEM_HEART_PIECE_BOWLING, EXITEM_PURPLE_RUPEE_BOWLING, EnExItem};
use oot_actors::en_syateki_niw::EnSyatekiNiw;
use oot_actors::en_wall_tubo::EnWallTubo;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::camera::{CAM_ID_MAIN, CAM_SET_CHU_BOWLING};
use oot_game::env::clock_time;
use oot_game::message::*;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn tick(w: &mut PlayState, buttons: u16) {
    let press = PadState { button: buttons, ..Default::default() };
    w.tick_with(scripted_input(PadState::default(), press));
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        tick(w, 0);
    }
}

fn all<T: 'static + ActorImpl>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some_and(|a| !a.base().killed)).collect()
}

fn one<T: 'static + ActorImpl>(w: &PlayState) -> &T {
    let v = all::<T>(w);
    assert_eq!(v.len(), 1);
    w.actors.downcast::<T>(v[0]).unwrap()
}

fn girl(w: &mut PlayState) -> &mut EnBomBowlMan {
    let h = all::<EnBomBowlMan>(w)[0];
    w.actors.downcast_mut(h).unwrap()
}

fn wall(w: &PlayState, params: i16) -> &BgBowlWall {
    let h = all::<BgBowlWall>(w).into_iter().find(|&h| w.actors.actor(h).unwrap().params == params).expect("the wall");
    w.actors.downcast(h).unwrap()
}

/// The alley with `town-games`, Link before the counter.
fn alley(setup: impl FnOnce(&mut SaveContext)) -> Option<PlayState> {
    let a = assets()?;
    let e = a.scenes.entrance_index("ENTR_BOMBCHU_BOWLING_ALLEY_0").expect("entrance");
    let mut save = SaveContext::new(e, false, clock_time(10, 0) as u16);
    save.apply_preset("town-games").unwrap();
    setup(&mut save);
    let mut w = oot_actors::play_entrance(a, data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    idle(&mut w, 2);
    to_counter(&mut w);
    Some(w)
}

/// 80 in front of her, facing her.
fn to_counter(w: &mut PlayState) {
    let (pos, yaw) = {
        let a = &girl(w).actor;
        (a.world_pos, a.shape_rot.y)
    };
    let at = pos + Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw)) * 80.0;
    w.place_player(Vec3::new(at.x, 0.0, at.z), yaw.wrapping_add(-0x8000));
    idle(w, 2);
}

/// Through texts until `f` holds (at most `max` frames), A whenever one waits; every text's id.
fn answer_until(w: &mut PlayState, max: usize, what: &str, choice: u8, f: impl Fn(&PlayState) -> bool) -> Vec<u16> {
    let mut texts: Vec<u16> = Vec::new();
    let mut pressed = false;
    for _ in 0..max {
        if f(w) {
            return texts;
        }
        let st = w.message_state();
        if st == TEXT_STATE_CHOICE && !pressed {
            w.msg_ctx.choice_index = choice;
        }
        pressed = !pressed && matches!(st, TEXT_STATE_CHOICE | TEXT_STATE_DONE | TEXT_STATE_DONE_HAS_NEXT | TEXT_STATE_EVENT | TEXT_STATE_AWAITING_NEXT);
        tick(w, if pressed { BTN_A } else { 0 });
        if w.message_state() != TEXT_STATE_NONE && w.msg_ctx.text_id != 0 && texts.last() != Some(&w.msg_ctx.text_id) {
            texts.push(w.msg_ctx.text_id);
        }
    }
    panic!("{what}: not in {max} frames; texts {texts:04X?}, message state {}", w.message_state());
}

fn talk(w: &mut PlayState) {
    tick(w, BTN_A);
    for _ in 0..10 {
        idle(w, 1);
        if w.message_state() != TEXT_STATE_NONE {
            return;
        }
    }
    panic!("no talk; girl {:?}", girl(w).action);
}

/// Woken and paid, 0x405A read: the game on.
fn start_game(w: &mut PlayState) -> Vec<u16> {
    talk(w);
    answer_until(w, 1200, "the game's start", 0, |w| {
        let g = one::<EnBomBowlMan>(w);
        g.game_start_status == EN_BOM_BOWL_MAN_GAME_START_STATUS_STARTED && g.action == Action::WaitGameEndOrTalk
    })
}

/// A Bombchu, still in hand (it neither moves nor falls), at `pos`.
fn chu_at(w: &mut PlayState, pos: Vec3) -> ActorHandle {
    let ph = w.player.unwrap();
    let h = w.actor_spawn(ACTOR_EN_BOM_CHU, pos, [0; 3], 0).expect("a Bombchu");
    w.actors.actor_mut(h).unwrap().parent = Some(ph);
    h
}

/// Link on the lane's edge (the floor with `CAM_SET_CHU_BOWLING`, z 80 to 150).
fn to_lane(w: &mut PlayState) {
    w.place_player(Vec3::new(0.0, 0.0, 110.0), -0x8000);
    idle(w, 30);
    assert_eq!(w.game_camera.setting, CAM_SET_CHU_BOWLING, "the lane's camera");
}

#[test]
fn the_alley_as_its_placed() {
    let Some(mut w) = alley(|_| ()) else { return };
    assert_eq!(girl(&mut w).action, Action::AsleepWaitTalk);
    assert_eq!(girl(&mut w).eye_tex_index, 2, "asleep, eyes shut");
    // sCuccoPositions, sCuccoScales, sCuccoColliderDims.
    let mut cuccos: Vec<_> = all::<EnSyatekiNiw>(&w).into_iter().map(|h| w.actors.downcast::<EnSyatekiNiw>(h).unwrap()).map(|c| (c.scale, c.collider.dim.radius, c.collider.dim.height)).collect();
    cuccos.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(cuccos, [(0.01, 16, 46), (0.03, 36, 56)]);
    // Each wall with its target: the first's at its top, the second's where its turn takes it.
    let targets = all::<EnWallTubo>(&w);
    assert_eq!(targets.len(), 2);
    for params in [0, 1] {
        let wall = wall(&w, params);
        let i = if params == 0 { 0 } else { (1..4).find(|&i| i == 1 && wall.actor.shape_rot.z == 0 || i > 1 && S_WALL_ROTS[i] == wall.actor.shape_rot.z).expect("one of sWallRots") };
        let t = targets.iter().map(|&h| w.actors.downcast::<EnWallTubo>(h).unwrap()).find(|t| t.actor.params == params).unwrap();
        assert_eq!(t.actor.world_pos, wall.actor.world_pos + S_WALL_TARGET_POSITIONS[i]);
        assert_eq!(t.eff_center_pos, if params == 0 { t.actor.world_pos } else { wall.actor.world_pos });
        assert!(wall.bg < eng_collision::dyna::BG_ACTOR_MAX);
    }
    // No game: the fence is 200 under.
    assert_eq!(one::<BgBomGuard>(&w).actor.world_pos.y, -200.0);
}

#[test]
fn not_open_before_the_gorons_ruby() {
    let Some(mut w) = alley(|s| s.clear_event_chk_inf(EVENTCHKINF_25)) else { return };
    talk(&mut w);
    // Asleep, woken (never 0xBF), closed; from then on 0x7058 alone.
    let texts = answer_until(&mut w, 600, "not open", 0, |w| one::<EnBomBowlMan>(w).action == Action::NotOpenWaitTalk);
    assert_eq!(texts, [0xC0, 0x7058]);
    idle(&mut w, 20);
    talk(&mut w);
    let texts = answer_until(&mut w, 200, "not open again", 0, |w| one::<EnBomBowlMan>(w).action == Action::NotOpenWaitTalk && w.message_state() == TEXT_STATE_NONE);
    assert_eq!(texts, [0x7058]);
    assert_eq!(w.save.rupees, 200);
}

#[test]
fn a_game_won_and_its_walls() {
    let Some(mut w) = alley(|_| ()) else { return };
    // The bomb bag's turn.
    girl(&mut w).reward_state = 0;
    let texts = start_game(&mut w);
    assert_eq!(texts, [0xC0, 0xBF, 0x18, 0x19, 0x1B, 0x405A]);
    // Rupees_ChangeBy pays them out over the frames.
    idle(&mut w, 40);
    assert_eq!(w.save.rupees, 170);
    assert_eq!(w.bombchu_bowling_status, 10);
    assert!(w.flags.get_switch(GAME_SWITCH_FLAG));
    assert_eq!(w.active_cam_id, CAM_ID_MAIN, "one-point 8010 over");
    assert_eq!(girl(&mut w).reward, EXITEM_BOMB_BAG_BOWLING);
    let pit = one::<EnBomBowlPit>(&w);
    assert_eq!((pit.actor.world_pos, pit.reward, pit.action), (FINAL_TARGET_POS, EXITEM_BOMB_BAG_BOWLING, oot_actors::en_bom_bowl_pit::Action::WaitHit));
    assert_eq!(all::<EnExItem>(&w).len(), 1, "the prize on the counter");

    // The first wall's target: the wall hit, a 60 frame burst, and it falls over backwards.
    to_lane(&mut w);
    let top = wall(&w, 0).eff_center_pos;
    let chu = chu_at(&mut w, top);
    idle(&mut w, 2);
    assert_eq!(girl(&mut w).walls_state, [EN_BOM_BOWL_MAN_WALL_STATE_HIT, EN_BOM_BOWL_MAN_WALL_STATE_STANDING]);
    idle(&mut w, 5);
    assert!(w.actors.downcast::<EnBomChu>(chu).is_none(), "it blew");
    let mut n = 0;
    while girl(&mut w).walls_state[0] != EN_BOM_BOWL_MAN_WALL_STATE_DISAPPEARED {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 200);
    }
    let first = wall(&w, 0);
    assert_eq!(first.actor.world_pos.y, first.home_pos.y - 450.0);
    assert_eq!((first.actor.shape_rot.x, first.action), (0, bg_bowl_wall::Action::WaitReappear));

    // The hole: WINNER!!, the prize out, the bag given (30, or 40 for one with 30).
    let bag = w.save.cur_capacity(oot_game::item::UPG_BOMB_BAG);
    chu_at(&mut w, FINAL_TARGET_POS);
    let texts = answer_until(&mut w, 1200, "the prize", 1, |w| one::<EnBomBowlMan>(w).game_start_status == EN_BOM_BOWL_MAN_GAME_START_STATUS_INACTIVE);
    assert_eq!(texts[0], 0x0F);
    assert!(w.save.get_item_get_inf(ITEMGETINF_BOWLING_BOMB_BAG));
    assert_eq!(w.save.cur_capacity(oot_game::item::UPG_BOMB_BAG), if bag == 30 { 40 } else { 30 });
    assert_eq!(w.bombchu_bowling_status, 0);
    // Another game: yes. The wall's up again; 50 rupees in the bag's turn now.
    girl(&mut w).reward_state = 0;
    let texts = answer_until(&mut w, 1200, "the second game", 0, |w| {
        let g = one::<EnBomBowlMan>(w);
        g.game_start_status == EN_BOM_BOWL_MAN_GAME_START_STATUS_STARTED && g.action == Action::WaitGameEndOrTalk
    });
    // No 0x19 the second time.
    assert_eq!(texts, [0x1A, 0x1B, 0x405A]);
    assert_eq!(one::<EnBomBowlPit>(&w).reward, EXITEM_PURPLE_RUPEE_BOWLING);
    idle(&mut w, 60);
    let first = wall(&w, 0);
    assert_eq!((first.actor.world_pos.y, first.action), (first.home_pos.y, bg_bowl_wall::Action::WaitTargetHit));
    assert_eq!(all::<EnWallTubo>(&w).len(), 2, "a new target");
}

#[test]
fn the_second_wall_sinks() {
    let Some(mut w) = alley(|_| ()) else { return };
    start_game(&mut w);
    to_lane(&mut w);
    let t = *all::<EnWallTubo>(&w).iter().find(|&&h| w.actors.actor(h).unwrap().params == 1).unwrap();
    let pos = w.actors.actor(t).unwrap().world_pos;
    chu_at(&mut w, pos);
    let mut n = 0;
    while girl(&mut w).walls_state[1] != EN_BOM_BOWL_MAN_WALL_STATE_DISAPPEARED {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 200);
    }
    assert_eq!(wall(&w, 1).actor.world_pos.y, wall(&w, 1).home_pos.y - 450.0);
}

#[test]
fn a_game_lost_and_no_more() {
    let Some(mut w) = alley(|_| ()) else { return };
    // The piece of heart's turn (rewardState 3).
    girl(&mut w).reward_state = 3;
    start_game(&mut w);
    assert_eq!(one::<EnBomBowlPit>(&w).reward, EXITEM_HEART_PIECE_BOWLING);
    // The last Bombchu thrown and gone.
    w.bombchu_bowling_status = -1;
    idle(&mut w, 2);
    assert_eq!(girl(&mut w).game_end_status, EN_BOM_BOWL_MAN_GAME_END_STATUS_ENDED_LOST);
    assert_eq!(w.bombchu_bowling_status, 0);
    let texts = answer_until(&mut w, 400, "no", 1, |w| one::<EnBomBowlMan>(w).action == Action::WaitGameEndOrTalk);
    assert_eq!(texts, [0x1A, 0x2D]);
    assert!(!w.flags.get_switch(GAME_SWITCH_FLAG));
    idle(&mut w, 5);
    assert!(all::<EnExItem>(&w).is_empty(), "the counter's cleared");
    assert!(!w.save.get_item_get_inf(ITEMGETINF_BOWLING_HEART_PIECE));
    assert_eq!(w.player().cs_mode, 0, "Link let go");
}
