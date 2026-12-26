//! GAME-15 milestone 1 against the C: Death Mountain Crater's bombable wall and smoke
//! (`ovl_Bg_Spot17_Bakudankabe`, `ovl_Bg_Spot17_Funen`), and the eruption (`ovl_Efc_Erupc`).

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::bg_spot17_bakudankabe::BgSpot17Bakudankabe;
use oot_actors::bg_spot17_funen::BgSpot17Funen;
use oot_actors::efc_erupc::{ACTOR_EFC_ERUPC, EFFECT_COLORS, EfcErupc, NA_SE_IT_EARTHQUAKE};
use oot_actors::en_bom::{ACTOR_EN_BOM, EnBom};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::sfx::{NA_SE_EV_WALL_BROKEN, NA_SE_SY_CORRECT_CHIME};
use oot_game::cutscene::CsCmdActorCue;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

/// Adult Link in the Goron Tunic at `ENTR_DEATH_MOUNTAIN_CRATER_0` (room 1), the switches `flags` set.
fn crater(a: &Arc<GameAssets>, flags: &[i32]) -> PlayState {
    let e = a.scenes.entrance_index("ENTR_DEATH_MOUNTAIN_CRATER_0").expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("fire-temple").unwrap();
    for &f in flags {
        // SCENE_DEATH_MOUNTAIN_CRATER's, as the save keeps them.
        save.scene_flags[0x61].swch |= 1 << f;
    }
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init")
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}
fn all<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().iter().copied().filter(|&h| w.actors.downcast::<T>(h).is_some() && w.actors.actor(h).is_some_and(|a| !a.killed)).collect()
}
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}
fn sfx(w: &PlayState, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx.iter().filter(|&&(_, s, _)| s == id).count()
}

#[test]
fn a_blast_breaks_the_craters_wall() {
    let Some(a) = assets() else { return };
    let mut w = crater(&a, &[]);
    idle(&mut w, 3);
    let walls = all::<BgSpot17Bakudankabe>(&w);
    assert_eq!(walls.len(), 1);
    let h = walls[0];
    let at = w.actors.actor(h).unwrap().world_pos;
    assert_eq!(at, Vec3::new(1310.0, 1476.0, 1566.0));
    let bomb = w.actor_spawn(ACTOR_EN_BOM, at + Vec3::new(0.0, 5.0, 40.0), [0, 0, 0], 0).unwrap();
    // A bomb that hasn't gone off, and a blast with Link 650 away: nothing.
    w.actors.actor_mut(h).unwrap().xz_dist_to_player = 100.0;
    update(&mut w, h);
    assert!(!w.flags.get_switch(1));
    w.actors.actor_mut(bomb).unwrap().params = 1; // schema: BOMB_EXPLOSION
    w.actors.actor_mut(h).unwrap().xz_dist_to_player = 650.0;
    update(&mut w, h);
    assert!(!w.flags.get_switch(1));
    w.actors.actor_mut(h).unwrap().xz_dist_to_player = 649.0;
    update(&mut w, h);
    assert!(w.flags.get_switch(1) && w.actors.actor(h).unwrap().killed);
    assert_eq!((sfx(&w, NA_SE_EV_WALL_BROKEN), sfx(&w, NA_SE_SY_CORRECT_CHIME)), (1, 1));
    assert!(w.actors.downcast::<EnBom>(bomb).is_some());
}

#[test]
fn the_wall_stays_broken_and_the_smoke_rises() {
    let Some(a) = assets() else { return };
    let mut w = crater(&a, &[1]);
    idle(&mut w, 3);
    assert!(all::<BgSpot17Bakudankabe>(&w).is_empty());
    let smoke = all::<BgSpot17Funen>(&w);
    // Two at each of the two places.
    assert_eq!(smoke.len(), 4);
    assert!(smoke.iter().all(|&h| w.actors.downcast::<BgSpot17Funen>(h).unwrap().drawn));
}

/// `csCtx.actorCues[1]` and `[2]` at these ids.
fn cues(w: &mut PlayState, one: u16, two: u16) {
    w.cs_ctx.state = 1;
    for (i, action) in [(1, one), (2, two)] {
        w.cs_ctx.npc_actions[i] = (action != 0).then(|| CsCmdActorCue { action, ..CsCmdActorCue::read(&[0; 0x30], 0) });
    }
}

#[test]
fn the_eruption_goes_by_its_cues() {
    let Some(a) = assets() else { return };
    let mut w = crater(&a, &[]);
    idle(&mut w, 3);
    w.object_ctx.spawn(0x014D);
    idle(&mut w, 2);
    let at = Vec3::new(0.0, 1000.0, 0.0);
    let h = w.actor_spawn(ACTOR_EFC_ERUPC, at, [0, 0, 0], 0).unwrap();
    let get = |w: &PlayState| {
        let e = w.actors.downcast::<EfcErupc>(h).unwrap();
        (e.unk_14c, e.unk_14e, e.unk_150, e.unk_154)
    };
    // No cues: five sparks a frame, falling back: 255 less 20 a frame, gone on their 13th: 12
    // frames' of them alive.
    for _ in 0..20 {
        update(&mut w, h);
    }
    assert_eq!(get(&w), (0, 0, 0, -100));
    let e = w.actors.downcast::<EfcErupc>(h).unwrap();
    let alive: Vec<_> = e.effects.iter().filter(|e| e.is_active).collect();
    assert_eq!(alive.len(), 60);
    for s in alive {
        assert_eq!((s.accel, s.scale), (Vec3::new(0.0, -10.0, 0.0), 0.08));
        assert_eq!(s.color, EFFECT_COLORS[(s.anim_timer % 4) as usize]);
    }
    // Cue 1 at 2: the lift from -100 to 200 in 30 frames, held till the 65th, then back down; the
    // quake on the 31st.
    cues(&mut w, 2, 0);
    for _ in 0..30 {
        update(&mut w, h);
    }
    assert_eq!((get(&w), sfx(&w, NA_SE_IT_EARTHQUAKE)), ((0, 0, 30, 200), 0));
    update(&mut w, h);
    assert_eq!(sfx(&w, NA_SE_IT_EARTHQUAKE), 1);
    for _ in 0..34 {
        update(&mut w, h);
    }
    assert_eq!(get(&w), (0, 0, 65, 200));
    update(&mut w, h);
    assert_eq!(get(&w), (0, 0, 66, 190));
    // Another id: down alone.
    cues(&mut w, 3, 0);
    update(&mut w, h);
    assert_eq!(get(&w), (0, 0, 66, 180));
    // Cue 2 at 2: EVENTCHKINF_2F; at 3, unk_14E held at 30.
    w.save.clear_event_chk_inf(0x2F);
    cues(&mut w, 0, 2);
    update(&mut w, h);
    assert!(w.save.get_event_chk_inf(0x2F));
    update(&mut w, h);
    assert_eq!(get(&w), (2, 2, 66, 180));
    cues(&mut w, 0, 3);
    update(&mut w, h);
    update(&mut w, h);
    assert_eq!(get(&w), (4, 30, 66, 180));
}
