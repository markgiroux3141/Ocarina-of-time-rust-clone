//! The Megaton Hammer in Link's hands (`z_player.c`: `Player_Action_808502D0`, `func_80842DF4`,
//! `func_80842A28`), in the Fire Temple's first room from `fire-hammer` (on C-Down).
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::{BTN_CDOWN, PadState};
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::player::Action;
use oot_game::audio::sfx::{NA_SE_IT_HAMMER_HIT, NA_SE_IT_HAMMER_SWING};
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

struct Run {
    w: PlayState,
    prev: PadState,
}

impl Run {
    fn new(a: &Arc<GameAssets>) -> Run {
        let e = a.scenes.entrance_index("ENTR_FIRE_TEMPLE_0").unwrap();
        let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
        save.apply_preset("fire-hammer").unwrap();
        let w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
        let mut r = Run { w, prev: PadState::default() };
        for _ in 0..200 {
            r.tick(PadState::default());
        }
        r.w.audio.log = Some(Default::default());
        r
    }
    fn tick(&mut self, p: PadState) {
        self.w.tick_with(scripted_input(self.prev, p));
        self.prev = p;
    }
    fn press(&mut self, button: u16) {
        self.tick(PadState { button, ..Default::default() });
    }
    fn sfx(&self, id: u16) -> usize {
        self.w.audio.log.as_ref().unwrap().sfx.iter().filter(|p| p.1 == id).count()
    }
    /// The hammer in hand (C-Down once), drawn out.
    fn draw_hammer(&mut self) {
        self.press(BTN_CDOWN);
        for _ in 0..30 {
            self.tick(PadState::default());
        }
        let hammer = self.w.data.items.ap("HAMMER");
        assert_eq!(self.w.player().held_item_ap, hammer);
    }
}

#[test]
fn the_hammer_shakes_the_ground_on_its_7th_frame() {
    let Some(a) = assets() else { return };
    let mut r = Run::new(&a);
    r.draw_hammer();
    let forward = r.w.data.items.mwa("HAMMER_FORWARD");
    r.press(BTN_CDOWN);
    let mut struck = None;
    for _ in 0..40 {
        let p = r.w.player();
        if p.action == Action::Attack && r.sfx(NA_SE_IT_HAMMER_HIT) == 1 && struck.is_none() {
            // Player_Action_808502D0: PLAYER_MWA_HAMMER_FORWARD, the frame the animation is on 7;
            // func_80842A28: unk_02 4, the quake (27767, 7, 20).
            assert_eq!(p.melee_weapon_animation, forward);
            struck = Some((p.skel.cur_frame, r.w.actors.unk_02));
        }
        r.tick(PadState::default());
    }
    let (frame, unk_02) = struck.expect("the blow");
    eprintln!("frame {frame} unk_02 {unk_02}");
    assert!((frame - 7.0).abs() < 1.5, "{frame}");
    assert_eq!(unk_02, 4);
    assert_eq!((r.sfx(NA_SE_IT_HAMMER_SWING), r.sfx(NA_SE_IT_HAMMER_HIT)), (1, 1));
    // Actor_UpdateAll counts it down.
    assert_eq!(r.w.actors.unk_02, 0);
}

#[test]
fn a_wall_throws_the_hammer_back() {
    let Some(a) = assets() else { return };
    let mut r = Run::new(&a);
    r.draw_hammer();
    // The nearest wall ahead of Link, walked up to: its line test at the hammer's height.
    let at = r.w.player().actor.world_pos;
    let (mut best, mut yaw) = (f32::MAX, 0i16);
    for i in 0..16 {
        let y = (i * 0x1000) as u16 as i16;
        let dir = Vec3::new(eng_math::sin_s(y), 0.0, eng_math::cos_s(y));
        let from = at + Vec3::Y * 40.0;
        if let Some((hit, _)) = r.w.col.entity_line_test(from, from + dir * 1000.0, true, false, false, true) {
            let d = hit.distance(from);
            if d < best {
                (best, yaw) = (d, y);
            }
        }
    }
    let dir = Vec3::new(eng_math::sin_s(yaw), 0.0, eng_math::cos_s(yaw));
    r.w.place_player(at + dir * (best - 25.0), yaw);
    r.press(BTN_CDOWN);
    let mut rebound = false;
    for _ in 0..40 {
        // func_80842DF4: func_80842A28, func_80842D20 (Player_Action_808505DC, -18).
        rebound |= r.w.player().action == Action::Rebound;
        r.tick(PadState::default());
    }
    assert!(rebound);
    assert_eq!(r.sfx(NA_SE_IT_HAMMER_HIT), 1);
}
