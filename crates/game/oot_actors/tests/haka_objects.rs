//! GAME-17 against the C: the Shadow Temple's and the Bottom of the Well's set pieces (`ovl_Bg_Haka_*`,
//! `ovl_Bg_Spot01_Idosoko`), as the original places them (`ootx scene-info --scene HAKAdan`,
//! `HAKAdanCH`).
//!
//! Link enters at `ENTR_SHADOW_TEMPLE_0` on a `shadow-temple` save, or at `ENTR_BOTTOM_OF_THE_WELL_0`
//! on a `well-lens` one, and the room changes to the one tested. Most tests run one actor's update
//! alone (`Actor_UpdateAll`'s call), with the switches and hits set for it: nothing is walked or
//! fought. Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_collision::dyna::{BG_ACTOR_MAX, DYNA_INTERACT_PLAYER_ON_TOP};
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::bg_haka_gate::{self as gate, BgHakaGate};
use oot_actors::bg_haka_huta::{self as huta, BgHakaHuta};
use oot_actors::bg_haka_megane::{self as megane, BgHakaMegane};
use oot_actors::bg_haka_meganebg::{self as meganebg, BgHakaMeganeBG};
use oot_actors::bg_haka_ship::{self as ship, BgHakaShip};
use oot_actors::bg_haka_trap::{self as trap, BgHakaTrap};
use oot_actors::bg_haka_tubo::BgHakaTubo;
use oot_actors::bg_haka_water::BgHakaWater;
use oot_actors::bg_haka_zou::{self as zou, BgHakaZou};
use oot_actors::bg_spot01_idosoko::BgSpot01Idosoko;
use oot_actors::en_firefly::EnFirefly;
use oot_actors::en_item00::EnItem00;
use oot_actors::en_rd::EnRd;
use oot_actors::player::Player;
use oot_game::actor::{ACTOR_FLAG_REACT_TO_LENS, BGCHECKFLAG_CRUSHED, BGCHECKFLAG_GROUND_TOUCH};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::collision_check::AC_HIT;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// `PLAYER_STATE2_4`: Link has hold of what he pushes.
const STATE2_4: u32 = 1 << 4;

fn assets() -> Option<Arc<GameAssets>> {
    Some(oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables"))
}

/// Link in at `entrance` on a `preset` save, the sound log on, the switches `flags` set, put at `link`
/// in room `room`.
fn enter(a: &Arc<GameAssets>, entrance: &str, preset: &str, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset(preset).unwrap();
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    for &f in flags {
        w.flags.set_switch(f);
    }
    link_at(&mut w, link);
    if w.room_ctx.cur.num != room {
        assert!(w.room_request(room));
        idle(&mut w, 1);
        link_at(&mut w, link);
        w.room_change_done();
    }
    assert_eq!(w.room_ctx.cur.num, room);
    // The room's objects in, then its actors.
    for _ in 0..3 {
        link_at(&mut w, link);
        idle(&mut w, 1);
    }
    w
}
fn temple(a: &Arc<GameAssets>, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    enter(a, "ENTR_SHADOW_TEMPLE_0", "shadow-temple", room, flags, link)
}
fn well(a: &Arc<GameAssets>, room: i8, flags: &[i32], link: Vec3) -> PlayState {
    enter(a, "ENTR_BOTTOM_OF_THE_WELL_0", "well-lens", room, flags, link)
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}
fn all<T: ActorImpl + 'static>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().iter().copied().filter(|&h| w.actors.downcast::<T>(h).is_some() && w.actors.actor(h).is_some_and(|a| !a.killed)).collect()
}
/// The one placed at `x`, `z` (its init may move it, or its home, in y).
fn at<T: ActorImpl + 'static>(w: &PlayState, x: f32, z: f32) -> ActorHandle {
    all::<T>(w).into_iter().find(|&h| w.actors.actor(h).is_some_and(|a| (a.home_pos.x, a.home_pos.z) == (x, z))).unwrap_or_else(|| panic!("nothing at {x}, {z}"))
}
fn get<T: ActorImpl + 'static>(w: &PlayState, h: ActorHandle) -> &T {
    w.actors.downcast::<T>(h).expect("its type")
}
fn get_mut<T: ActorImpl + 'static>(w: &mut PlayState, h: ActorHandle) -> &mut T {
    w.actors.downcast_mut::<T>(h).expect("its type")
}
fn pos(w: &PlayState, h: ActorHandle) -> Vec3 {
    w.actors.actor(h).unwrap().world_pos
}
fn killed(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.actor(h).is_none_or(|a| a.killed)
}

/// The actor's update alone (`Actor_UpdateAll`'s call), as the updating actor.
fn update(w: &mut PlayState, h: ActorHandle) {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    a.update(w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
}
fn updates(w: &mut PlayState, h: ActorHandle, n: usize) {
    for _ in 0..n {
        update(w, h);
    }
}
/// Link past his entrance, out of a cutscene's hands (`Player_InCsMode`), kept at `link`.
fn in_hand(w: &mut PlayState, link: Vec3) {
    let mut n = 0;
    while w.player_in_cs_mode() {
        link_at(w, link);
        idle(w, 1);
        n += 1;
        assert!(n < 200, "Link's still in a cutscene");
    }
}
fn link_at(w: &mut PlayState, pos: Vec3) {
    let h = w.player.unwrap();
    w.actors.actor_mut(h).unwrap().world_pos = pos;
}
/// What's drawn: how many in the opaque list, and in the translucent one.
fn drawn(w: &PlayState, h: ActorHandle) -> (usize, usize) {
    let mut out = DrawOut::default();
    let o = w.actors.get(h).unwrap();
    o.draw(&o.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    (out.opa.len(), out.xlu.len())
}
/// `DynaPoly_DisableCollision`'s state of bg actor `bg`.
fn passed_through(w: &PlayState, bg: u16) -> bool {
    w.col.dyna.actors[bg as usize].collision_disabled
}
/// The one-point cutscene running over the main camera.
fn onepoint(w: &PlayState) -> Option<i16> {
    (1..4).filter_map(|i| w.camera(i)).map(|c| c.cs_id).find(|&i| i != 0)
}
fn near(a: f32, b: f32, by: f32) {
    assert!((a - b).abs() < by, "{a} is not {b}");
}

/// The Well's passage in from the entrance.
const WELL_IN: Vec3 = Vec3::new(0.0, 0.0, 600.0);

#[test]
fn a_false_wall_is_solid_until_the_lens_is_on() {
    let Some(a) = assets() else { return };
    // Room 0 (LENS_MODE_HIDE_ACTORS): BgHakaMegane_UpdateState.
    let mut w = well(&a, 0, &[], WELL_IN);
    let h = at::<BgHakaMegane>(&w, 0.0, -740.0);
    let bg = get::<BgHakaMegane>(&w, h).bg;
    assert_ne!(bg, BG_ACTOR_MAX);
    for lens in [false, true, false] {
        w.actors.lens_active = lens;
        update(&mut w, h);
        let o = get::<BgHakaMegane>(&w, h);
        assert_eq!((o.action, o.actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0), (megane::Action::UpdateState, lens));
        assert_eq!(passed_through(&w, bg), lens);
        // The blood over the walls, always translucent.
        assert_eq!(drawn(&w, h), if lens { (0, 2) } else { (1, 1) });
    }
    // The temple's room 3 (LENS_MODE_SHOW_ACTORS): nothing solid (the floor there is the room's),
    // seen only through the Lens.
    let w = temple(&a, 3, &[], Vec3::new(-2300.0, -1363.0, 309.0));
    let h = at::<BgHakaMegane>(&w, -2742.0, 309.0);
    let o = get::<BgHakaMegane>(&w, h);
    assert_eq!((o.action, o.bg), (megane::Action::DoNothing, BG_ACTOR_MAX));
    assert!(w.is_lens_actor(&o.actor) && !o.actor.is_drawn);
    assert_eq!(drawn(&w, h), (0, 1));
}

#[test]
fn the_temple_s_moving_platforms() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 9, &[], Vec3::new(3926.0, -1343.0, 2888.0));
    // The hidden one: 20 frames' rest, then 40 along an eased 320.
    let h = at::<BgHakaMeganeBG>(&w, 2741.0, 1895.0);
    assert!(get::<BgHakaMeganeBG>(&w, h).actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0);
    {
        let o = get_mut::<BgHakaMeganeBG>(&mut w, h);
        (o.action, o.timer, o.actor.world_rot.y) = (meganebg::Action::HiddenIdle, 20, o.actor.shape_rot.y);
        o.actor.world_pos.x = 2741.0;
    }
    updates(&mut w, h, 19);
    assert_eq!(pos(&w, h).x, 2741.0);
    updates(&mut w, h, 2);
    // @bug (game): turned about before it has moved, it starts from the far end: at timer 39,
    // 320 - (sin(1.475 pi) + 1) * 160 = 319.5 along.
    near(pos(&w, h).x, 2741.0 - 319.507, 0.01);
    updates(&mut w, h, 39);
    near(pos(&w, h).x, 2741.0, 0.001);
    updates(&mut w, h, 20 + 20);
    near(pos(&w, h).x, 2741.0 - 160.0, 0.001);
    updates(&mut w, h, 20);
    near(pos(&w, h).x, 2741.0 - 320.0, 0.001);

    // The lift: 640 down, a unit a frame faster up to 20 (210 in 20 frames, 430 in 22 more), 80
    // frames in all; and 120 of 16/3 back up.
    let h = at::<BgHakaMeganeBG>(&w, 3140.0, 3400.0);
    {
        let o = get_mut::<BgHakaMeganeBG>(&mut w, h);
        (o.action, o.timer, o.actor.velocity.y, o.actor.world_pos.y) = (meganebg::Action::ElevatorDrop, 80, 0.0, -1000.0);
    }
    updates(&mut w, h, 20);
    assert_eq!(pos(&w, h).y, -1210.0);
    updates(&mut w, h, 21);
    assert_eq!(pos(&w, h).y, -1630.0);
    update(&mut w, h);
    assert_eq!(pos(&w, h).y, -1640.0);
    updates(&mut w, h, 38);
    let o = get::<BgHakaMeganeBG>(&w, h);
    assert_eq!((o.action, o.timer, o.actor.velocity.y), (meganebg::Action::ElevatorRaise, 120, 0.0));
    updates(&mut w, h, 60);
    near(pos(&w, h).y, -1320.0, 0.05);
    updates(&mut w, h, 60);
    near(pos(&w, h).y, -1000.0, 0.05);
    assert_eq!(get::<BgHakaMeganeBG>(&w, h).action, meganebg::Action::ElevatorDrop);

    // Room 12's under the pots turns 0x180 a frame.
    let mut w = temple(&a, 12, &[], Vec3::new(-5559.0, -1363.0, -1300.0));
    let h = at::<BgHakaMeganeBG>(&w, -5559.0, -1587.0);
    let yaw = get::<BgHakaMeganeBG>(&w, h).actor.shape_rot.y;
    updates(&mut w, h, 10);
    assert_eq!(get::<BgHakaMeganeBG>(&w, h).actor.shape_rot.y, yaw.wrapping_add(0xF00));
}

#[test]
fn a_metal_gate_goes_up_with_its_switch() {
    let Some(a) = assets() else { return };
    let here = Vec3::new(3500.0, -543.0, -946.0);
    let mut w = temple(&a, 6, &[], here);
    let h = at::<BgHakaMeganeBG>(&w, 3768.0, -786.0);
    updates(&mut w, h, 5);
    assert_eq!(pos(&w, h).y, -543.0);
    w.flags.set_switch(1);
    update(&mut w, h);
    // Its speed 2 more a frame: 2 + 4 + .. + 2n = n (n + 1), 100 passed on the 10th.
    updates(&mut w, h, 9);
    assert_eq!((pos(&w, h).y, get::<BgHakaMeganeBG>(&w, h).action), (-453.0, meganebg::Action::GateOpen));
    update(&mut w, h);
    assert_eq!((pos(&w, h).y, get::<BgHakaMeganeBG>(&w, h).action), (-443.0, meganebg::Action::DoNothing));
    // Set already, it's up.
    let w = temple(&a, 6, &[1], here);
    let h = at::<BgHakaMeganeBG>(&w, 3768.0, -786.0);
    assert_eq!((pos(&w, h).y, get::<BgHakaMeganeBG>(&w, h).action), (-443.0, meganebg::Action::DoNothing));
}

#[test]
fn the_riddle_s_skulls_statue_and_floor() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 2, &[], Vec3::new(456.0, -63.0, 55.0));
    let of = |w: &PlayState, ty: i16| all::<BgHakaGate>(w).into_iter().filter(|&h| get::<BgHakaGate>(w, h).ty == ty).collect::<Vec<_>>();
    // Five skulls; the true one is one of the three with |yaw| < 0x4000, and the statue's to look
    // the way it does, about (0x8000).
    let skulls = of(&w, gate::SKULL);
    assert_eq!(skulls.len(), 5);
    let truth: Vec<_> = skulls.iter().copied().filter(|&h| get::<BgHakaGate>(&w, h).action == gate::Action::SkullOfTruth).collect();
    let [truth] = truth[..] else { panic!("{} true skulls", truth.len()) };
    let yaw = get::<BgHakaGate>(&w, truth).actor.shape_rot.y;
    assert!([0, -10923, 10923].contains(&yaw));
    let statics = |w: &mut PlayState| *w.overlay_static::<gate::Statics>(gate::ACTOR_BG_HAKA_GATE);
    assert_eq!(statics(&mut w).skull_of_truth_rot_y, yaw.wrapping_add(i16::MIN));
    // The Lens goes through the others alone.
    w.actors.lens_active = true;
    for &h in &skulls {
        update(&mut w, h);
        assert_eq!(get::<BgHakaGate>(&w, h).actor.flags & ACTOR_FLAG_REACT_TO_LENS != 0, h != truth);
        assert_eq!(drawn(&w, h), if h == truth { (1, 0) } else { (0, 1) });
    }
    w.actors.lens_active = false;

    // The statue pushed, Link at its -x: 60 degrees, a tenth, then two, .. five a frame (10 in
    // four, 590 in 118), him with it.
    let statue = of(&w, gate::STATUE)[0];
    let home = get::<BgHakaGate>(&w, statue).actor.home_pos;
    let link = w.player.unwrap();
    link_at(&mut w, home + Vec3::X * -100.0);
    w.actors.actor_mut(link).unwrap().shape_rot.y = 0;
    w.actors.downcast_mut::<Player>(link).unwrap().state2 |= STATE2_4;
    {
        let o = get_mut::<BgHakaGate>(&mut w, statue);
        (o.actor.yaw_towards_player, o.actor.xz_dist_to_player) = (-0x4000, 100.0);
    }
    let bg = get::<BgHakaGate>(&w, statue).bg;
    w.col.dyna.set_unk_150(bg, 1.0);
    update(&mut w, statue);
    // yawTowardsPlayer - Link's 0 is not above 0: 1, pushed forward: 1.
    let o = get::<BgHakaGate>(&w, statue);
    assert_eq!((o.action, o.timer), (gate::Action::StatueTurn, 1));
    updates(&mut w, statue, 121);
    assert_eq!(get::<BgHakaGate>(&w, statue).action, gate::Action::StatueTurn);
    update(&mut w, statue);
    let o = get::<BgHakaGate>(&w, statue);
    assert_eq!((o.action, o.rot_or_truth, o.timer, o.actor.shape_rot.y), (gate::Action::StatueIdle, 600, 5, 10922));
    assert_eq!(w.actors.downcast::<Player>(link).unwrap().state2 & STATE2_4, 0);
    assert_eq!(w.col.dyna.unk_150(bg), 0.0);
    // From -0x4000 round to -30 degrees.
    let d = pos(&w, link) - home;
    near(d.x, -50.0, 0.1);
    near(d.z, 86.6, 0.1);

    // Off the statue's walk with it wrong: the floor's open for 60 frames, then shut in 4 of
    // 0xC00.
    let floor = of(&w, gate::FLOOR)[0];
    let bg = get::<BgHakaGate>(&w, floor).bg;
    let set = |w: &mut PlayState, yaw: i16| {
        let s = w.overlay_static::<gate::Statics>(gate::ACTOR_BG_HAKA_GATE);
        (s.statue_dist_to_player, s.statue_rot_y) = (100.0, yaw);
    };
    let wrong = yaw.wrapping_add(i16::MIN).wrapping_add(10923);
    set(&mut w, wrong);
    link_at(&mut w, home);
    update(&mut w, floor);
    assert_eq!(get::<BgHakaGate>(&w, floor).action, gate::Action::FloorClosed);
    link_at(&mut w, home + Vec3::new(200.0, 0.0, 200.0));
    update(&mut w, floor);
    assert_eq!(get::<BgHakaGate>(&w, floor).action, gate::Action::FloorOpen);
    assert!(passed_through(&w, bg) && !w.flags.get_switch(0x1B));
    updates(&mut w, floor, 59);
    assert_eq!(get::<BgHakaGate>(&w, floor).rate_or_open, 0x3000);
    updates(&mut w, floor, 3);
    assert!(passed_through(&w, bg));
    update(&mut w, floor);
    assert_eq!((get::<BgHakaGate>(&w, floor).action, passed_through(&w, bg)), (gate::Action::FloorClosed, false));
    // Right: the switch, every skull lit (350 by 20s: 18 frames), the gate up 80 at 1 a frame.
    set(&mut w, yaw.wrapping_add(i16::MIN));
    update(&mut w, floor);
    assert!(w.flags.get_switch(0x1B) && statics(&mut w).puzzle_state == gate::SKULL_OF_TRUTH_FOUND);
    for &h in &skulls {
        updates(&mut w, h, 17);
        assert_eq!(get::<BgHakaGate>(&w, h).flame_scale(), 340);
        update(&mut w, h);
        assert_eq!((get::<BgHakaGate>(&w, h).flame_scale(), drawn(&w, h)), (350, (1, 1)));
    }
    let door = of(&w, gate::GATE)[0];
    let y = pos(&w, door).y;
    updates(&mut w, door, 80);
    assert_eq!((pos(&w, door).y, get::<BgHakaGate>(&w, door).action), (y + 79.0, gate::Action::GateOpen));
    update(&mut w, door);
    assert_eq!((pos(&w, door).y, get::<BgHakaGate>(&w, door).action), (y + 80.0, gate::Action::DoNothing));
    update(&mut w, statue);
    updates(&mut w, statue, 5);
    assert_eq!(get::<BgHakaGate>(&w, statue).action, gate::Action::StatueInactive);
}

/// Room 2 of the Well, by its coffins.
const COFFINS: Vec3 = Vec3::new(-1700.0, 0.0, -740.0);

#[test]
fn a_coffin_opens_on_its_switch() {
    let Some(a) = assets() else { return };
    let mut w = well(&a, 2, &[], COFFINS);
    in_hand(&mut w, COFFINS);
    let home = Vec3::new(-1920.0, 40.0, -680.0);
    let h = at::<BgHakaHuta>(&w, home.x, home.z);
    updates(&mut w, h, 3);
    assert_eq!((pos(&w, h), get::<BgHakaHuta>(&w, h).action), (home, huta::Action::SpawnEnemies));
    w.flags.set_switch(0x0E);
    update(&mut w, h);
    // Two Fire Keese (0x02..), 25 to its side, 40 and 80 along, 10 under the lid.
    assert_eq!(onepoint(&w), Some(6001));
    let bats: Vec<_> = all::<EnFirefly>(&w).into_iter().map(|h| w.actors.actor(h).unwrap().home_pos).collect();
    for z in [40.0, 80.0] {
        assert!(bats.contains(&(home + Vec3::new(-25.0, -10.0, z))), "{bats:?}");
    }
    // 25 frames, 4 along; 37, to 24 along at half a unit.
    updates(&mut w, h, 24);
    assert_eq!((pos(&w, h).x, get::<BgHakaHuta>(&w, h).action), (home.x + 4.0, huta::Action::Open));
    update(&mut w, h);
    updates(&mut w, h, 36);
    assert_eq!((pos(&w, h).x, get::<BgHakaHuta>(&w, h).action), (home.x + 22.0, huta::Action::SlideOpen));
    update(&mut w, h);
    assert_eq!(get::<BgHakaHuta>(&w, h).action, huta::Action::Tip);
    updates(&mut w, h, 6);
    // (30, 0, 0) turned 6 * 191 pi / 3750 about (0.03258, 0.3258, -0.9449).
    let tipped = |w: &PlayState, h| {
        assert_eq!(get::<BgHakaHuta>(w, h).action, huta::Action::DoNothing);
        let d = pos(w, h) - home;
        near(d.x, 17.22, 0.05);
        near(d.y, -23.09, 0.05);
        near(d.z, -8.4, 0.05);
        w.actors.actor(h).unwrap().shape_rot
    };
    let rot = tipped(&w, h);
    // Set at its init, it lies there already, and nothing comes out.
    let mut w = well(&a, 2, &[0x0E], COFFINS);
    let h = at::<BgHakaHuta>(&w, home.x, home.z);
    update(&mut w, h);
    assert_eq!(tipped(&w, h), rot);
    assert!(all::<EnFirefly>(&w).is_empty());
    // The third, a Gibdo (0x01..).
    let h = at::<BgHakaHuta>(&w, -2120.0, -680.0);
    in_hand(&mut w, COFFINS);
    let n = all::<EnRd>(&w).len();
    w.flags.set_switch(0x10);
    update(&mut w, h);
    let rds = all::<EnRd>(&w);
    assert_eq!(rds.len(), n + 1);
    assert!(rds.iter().any(|&r| w.actors.actor(r).unwrap().home_pos == Vec3::new(-2145.0, 0.0, -580.0)));
}

#[test]
fn the_well_s_water_follows_its_switch() {
    let Some(a) = assets() else { return };
    let mut w = well(&a, 0, &[], WELL_IN);
    let h = at::<BgHakaWater>(&w, 0.0, -740.0);
    let boxes = |w: &PlayState| (0..9).map(|i| w.col.water_box_surface(i).unwrap()).collect::<Vec<_>>();
    assert_eq!((pos(&w, h).y, boxes(&w)), (0.0, vec![-8; 9]));
    // Half a unit a frame, 200 down.
    w.flags.set_switch(3);
    update(&mut w, h);
    updates(&mut w, h, 399);
    assert_eq!((pos(&w, h).y, get::<BgHakaWater>(&w, h).changing), (-199.5, true));
    // The ring and the fall both drawn (0.765 and 5.1 of what's left as their alphas).
    assert_eq!(drawn(&w, h), (0, 2));
    update(&mut w, h);
    assert_eq!((pos(&w, h).y, boxes(&w), drawn(&w, h)), (-200.0, vec![-208; 9], (0, 0)));
    // Off, and back on halfway: it turns round.
    w.flags.unset_switch(3);
    updates(&mut w, h, 101);
    assert_eq!((pos(&w, h).y, drawn(&w, h)), (-150.0, (0, 2)));
    w.flags.set_switch(3);
    updates(&mut w, h, 10);
    assert_eq!(pos(&w, h).y, -155.0);
    // Set at its init, it's down.
    let w = well(&a, 0, &[3], WELL_IN);
    assert_eq!(boxes(&w), vec![-208; 9]);
}

/// Room 21, off the boat.
const DOCK: Vec3 = Vec3::new(-2257.0, -1323.0, -900.0);
const SHIP: Vec3 = Vec3::new(4738.0, -1395.0, -2006.0);

#[test]
fn the_ship_sails_to_the_wreck() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 21, &[], SHIP + Vec3::Y * 100.0);
    let h = at::<BgHakaShip>(&w, SHIP.x, SHIP.z);
    let child = w.actors.actor(h).unwrap().child.expect("its child");
    updates(&mut w, h, 10);
    assert_eq!((pos(&w, h), pos(&w, child)), (SHIP, SHIP + Vec3::new(-10.0, 82.0, 0.0)));
    // Eight frames after its switch, the one-point, 130 standing with the bells swinging.
    w.flags.set_switch(0x38);
    updates(&mut w, h, 7);
    assert_eq!(get::<BgHakaShip>(&w, h).action, ship::Action::WaitForSong);
    update(&mut w, h);
    assert_eq!((get::<BgHakaShip>(&w, h).action, onepoint(&w)), (ship::Action::CutsceneStationary, Some(3390)));
    updates(&mut w, h, 130);
    let o = get::<BgHakaShip>(&w, h);
    assert_eq!((o.action, o.counter, o.actor.world_pos), (ship::Action::Move, 50, SHIP));
    // Off along -x, 0.2 a frame faster up to 4; up and down 50 every 50 frames.
    let rot = w.actors.actor(child).unwrap().shape_rot.z;
    updates(&mut w, h, 12);
    let p = pos(&w, h);
    // 0.2 * (1 + .. + 12) = 15.6, times Actor_MoveXZGravity's 1.5; sin(38 pi / 25) * 50.
    near(p.x, SHIP.x - 23.4, 0.01);
    near(p.y, SHIP.y - 49.9, 0.01);
    assert!(w.actors.actor(child).unwrap().shape_rot.z > rot);
    update(&mut w, child);
    near((pos(&w, child) - p).distance(Vec3::new(-10.0, 82.0, 0.0)), 0.0, 0.001);
    updates(&mut w, h, 38);
    near(get::<BgHakaShip>(&w, h).actor.speed_xz, 4.0, 0.001);
    // 7600 out, Link free: "the boat's sinking" (0x5071), stopped.
    let mut w = temple(&a, 21, &[], SHIP + Vec3::Y * 100.0);
    in_hand(&mut w, SHIP + Vec3::Y * 100.0);
    let h = at::<BgHakaShip>(&w, SHIP.x, SHIP.z);
    let child = w.actors.actor(h).unwrap().child.unwrap();
    {
        let o = get_mut::<BgHakaShip>(&mut w, h);
        (o.action, o.counter, o.actor.speed_xz, o.actor.world_pos.x) = (ship::Action::Move, 50, 4.0, SHIP.x - 7601.0);
    }
    update(&mut w, h);
    let o = get::<BgHakaShip>(&w, h);
    assert_eq!((o.action, o.actor.speed_xz, w.msg_ctx.text_id), (ship::Action::SetupCrash, 0.0, 0x5071));
    // 40 frames; 40 shaken (6 down to 3 up); then it falls, Link lost with it from 500 down.
    updates(&mut w, h, 40);
    let o = get::<BgHakaShip>(&w, h);
    assert_eq!((o.action, o.y_offset), (ship::Action::CrashShake, 0));
    update(&mut w, h);
    // 39 % 4 * 3 - 6.
    assert_eq!(pos(&w, h).y, SHIP.y + 3.0);
    updates(&mut w, h, 39);
    assert_eq!(get::<BgHakaShip>(&w, h).action, ship::Action::CrashFall);
    let bg = get::<BgHakaShip>(&w, h).bg;
    w.col.dyna.set_interact_flag(bg, DYNA_INTERACT_PLAYER_ON_TOP);
    let mut n = 0;
    while SHIP.y - pos(&w, h).y <= 500.0 {
        update(&mut w, h);
        assert_eq!(w.save.respawn_flag, 0);
        n += 1;
        assert!(n < 200);
    }
    update(&mut w, h);
    assert_ne!(w.save.respawn_flag, 0);
    get_mut::<BgHakaShip>(&mut w, h).actor.world_pos.y = SHIP.y - 2001.0;
    update(&mut w, h);
    assert!(killed(&w, h) && killed(&w, child));
}

fn hit_by(w: &mut PlayState, h: ActorHandle, by: ActorHandle) {
    let c = &mut get_mut::<BgHakaTubo>(w, h).pot_collider.base;
    c.ac_flags |= AC_HIT;
    c.ac = Some(by);
}

#[test]
fn a_bomb_in_a_skull_jar() {
    let Some(a) = assets() else { return };
    let here = Vec3::new(1489.0, -1323.0, 1300.0);
    let mut w = temple(&a, 14, &[], here);
    let h = at::<BgHakaTubo>(&w, 1489.0, 1083.0);
    let link = w.player.unwrap();
    // 50 out or more: nothing.
    hit_by(&mut w, h, link);
    update(&mut w, h);
    assert_eq!(get::<BgHakaTubo>(&w, h).drop_timer, 0);
    // In it: five frames on, its small key, 200 up, its collectible flag 1.
    let p = pos(&w, h);
    link_at(&mut w, p);
    hit_by(&mut w, h, link);
    update(&mut w, h);
    assert_eq!(drawn(&w, h), (0, 0));
    updates(&mut w, h, 4);
    assert!(all::<EnItem00>(&w).is_empty() && !killed(&w, h));
    update(&mut w, h);
    let [key] = all::<EnItem00>(&w)[..] else { panic!() };
    let i = get::<EnItem00>(&w, key);
    // ITEM00_SMALL_KEY.
    assert_eq!((i.actor.params, i.collectible_flag, i.actor.velocity.y), (0x11, 1, 15.0));
    assert_eq!(i.actor.world_pos, p + Vec3::Y * 200.0);
    assert!(killed(&w, h));

    // Room 12: three turning on 145 round (-5559, -1587); the third to break, nine rupees.
    let mut w = temple(&a, 12, &[], Vec3::new(-5559.0, -1363.0, -1300.0));
    let pots = all::<BgHakaTubo>(&w);
    assert_eq!(pots.len(), 3);
    let link = w.player.unwrap();
    for (n, &h) in pots.iter().enumerate() {
        update(&mut w, h);
        let p = pos(&w, h);
        near((p - Vec3::new(-5559.0, p.y, -1587.0)).length(), 145.0, 0.05);
        link_at(&mut w, p);
        let before = all::<EnItem00>(&w).len();
        hit_by(&mut w, h, link);
        updates(&mut w, h, 6);
        assert!(killed(&w, h));
        let after = all::<EnItem00>(&w).len();
        if n == 2 {
            assert_eq!(after - before, 9);
        } else {
            // One of the drops, or below 0.2 a Fire Keese.
            assert!(after - before <= 1);
        }
    }
}

#[test]
fn the_guillotines() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 8, &[], Vec3::new(4258.0, -1000.0, 1300.0));
    let h = at::<BgHakaTrap>(&w, 4258.0, 1114.0);
    let start = |w: &mut PlayState, h| {
        let o = get_mut::<BgHakaTrap>(w, h);
        (o.action, o.timer, o.actor.velocity.y, o.actor.world_pos.y) = (trap::Action::GuillotineFall, 20, 0.1, -835.0);
    };
    start(&mut w, h);
    // Twice as fast each frame: 0.2 (2^n - 1) down, 185 passed on the 10th.
    updates(&mut w, h, 9);
    near(pos(&w, h).y, -835.0 - 102.2, 0.01);
    update(&mut w, h);
    assert_eq!(pos(&w, h).y, -1020.0);
    updates(&mut w, h, 10);
    assert_eq!((get::<BgHakaTrap>(&w, h).action, get::<BgHakaTrap>(&w, h).timer), (trap::Action::GuillotineLift, 40));
    // To 90 down at 9 while more than 20 are left, then home at 4.5.
    updates(&mut w, h, 19);
    assert_eq!(pos(&w, h).y, -925.0);
    updates(&mut w, h, 20);
    assert_eq!(pos(&w, h).y, -835.0);
    update(&mut w, h);
    assert_eq!(get::<BgHakaTrap>(&w, h).action, trap::Action::GuillotineFall);

    // The fast ones (5): three times, up again in 10 frames at 27.
    let mut w = temple(&a, 9, &[], Vec3::new(3926.0, -1343.0, 2888.0));
    let h = at::<BgHakaTrap>(&w, 3758.0, 2164.0);
    assert!(get::<BgHakaTrap>(&w, h).is_guillotine_fast);
    start(&mut w, h);
    // 0.15 (3^n - 1): 185 passed on the 7th.
    updates(&mut w, h, 6);
    near(pos(&w, h).y, -835.0 - 109.2, 0.01);
    update(&mut w, h);
    assert_eq!(pos(&w, h).y, -1020.0);
    updates(&mut w, h, 13);
    updates(&mut w, h, 6);
    assert_eq!((pos(&w, h).y, get::<BgHakaTrap>(&w, h).action), (-858.0, trap::Action::GuillotineLift));
    updates(&mut w, h, 4);
    assert_eq!((pos(&w, h).y, get::<BgHakaTrap>(&w, h).action), (-835.0, trap::Action::GuillotineFall));
}

#[test]
fn the_spiked_crushers_start_opposite_ways() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 10, &[], Vec3::new(961.0, -1343.0, 3900.0));
    let two = [at::<BgHakaTrap>(&w, 511.0, 3855.0), at::<BgHakaTrap>(&w, 711.0, 3855.0)];
    let falls = two.map(|h| get::<BgHakaTrap>(&w, h).action == trap::Action::CrusherFall);
    assert_ne!(falls[0], falls[1]);
    let h = two[0];
    {
        let o = get_mut::<BgHakaTrap>(&mut w, h);
        (o.action, o.timer, o.actor.velocity.y, o.actor.world_pos.y) = (trap::Action::CrusherFall, 30, 0.5, -1143.0);
    }
    // 0.8 (1.6^n - 1) / 0.6 down, the floor (or what's on it) 25 deep: 225 in 11 frames.
    updates(&mut w, h, 3);
    near(pos(&w, h).y, -1143.0 - 0.5 * (1.6 + 2.56 + 4.096), 0.001);
    updates(&mut w, h, 26);
    assert_eq!(pos(&w, h).y, -1368.0);
    update(&mut w, h);
    let o = get::<BgHakaTrap>(&w, h);
    assert_eq!((o.action, o.timer, o.spiked_crusher_step_y), (trap::Action::CrusherLift, 30, -1318.0));
    // A tug of 50, then up at 20.
    updates(&mut w, h, 9);
    assert_eq!((pos(&w, h).y, get::<BgHakaTrap>(&w, h).is_spiked_crusher_stationary), (-1318.0, true));
    updates(&mut w, h, 5);
    assert_eq!((pos(&w, h).y, get::<BgHakaTrap>(&w, h).is_spiked_crusher_stationary), (-1218.0, false));
    updates(&mut w, h, 16);
    assert_eq!((pos(&w, h).y, get::<BgHakaTrap>(&w, h).action), (-1143.0, trap::Action::CrusherFall));
}

#[test]
fn the_spiked_walls_close_in_or_burn() {
    let Some(a) = assets() else { return };
    let here = Vec3::new(-4306.0, -1363.0, -2511.0);
    let mut w = temple(&a, 13, &[], here);
    in_hand(&mut w, here);
    // Each one's home is 200 further in.
    let (west, east) = (at::<BgHakaTrap>(&w, -4336.0, -2511.0), at::<BgHakaTrap>(&w, -4276.0, -2511.0));
    let link = w.player.unwrap();
    let crushed = |w: &PlayState| w.actors.actor(link).unwrap().bg_check_flags & BGCHECKFLAG_CRUSHED != 0;
    for h in [west, east] {
        // Half a unit a frame.
        let (x, to) = (pos(&w, h).x, w.actors.actor(h).unwrap().home_pos.x);
        updates(&mut w, h, 2);
        near((pos(&w, h).x - x).abs(), 1.0, 0.001);
        get_mut::<BgHakaTrap>(&mut w, h).actor.world_pos.x = to;
        assert!(!crushed(&w));
        update(&mut w, h);
    }
    assert!(crushed(&w));
    // Fire on one: both stop; it's gone in 20 frames.
    let mut w = temple(&a, 13, &[], here);
    in_hand(&mut w, here);
    let (west, east) = (at::<BgHakaTrap>(&w, -4336.0, -2511.0), at::<BgHakaTrap>(&w, -4276.0, -2511.0));
    get_mut::<BgHakaTrap>(&mut w, west).spikes_collider.base.ac_flags |= AC_HIT;
    update(&mut w, west);
    assert_eq!(get::<BgHakaTrap>(&w, west).action, trap::Action::WallBurn);
    let x = pos(&w, east).x;
    update(&mut w, east);
    assert_eq!(pos(&w, east).x, x);
    updates(&mut w, west, 19);
    assert!(!killed(&w, west));
    update(&mut w, west);
    assert!(killed(&w, west));
    update(&mut w, east);
    assert_eq!(pos(&w, east).x, x - 0.5);
}

#[test]
fn a_fan_blows_link_away() {
    let Some(a) = assets() else { return };
    let mut w = temple(&a, 18, &[], Vec3::new(4388.0, -1363.0, -300.0));
    let h = at::<BgHakaTrap>(&w, 4388.0, 112.0);
    let link = w.player.unwrap();
    let pushed = |w: &PlayState| w.actors.downcast::<Player>(link).unwrap().pushed_speed;
    // Full, 100 frames; Link 100 before it (it faces -z): (400 * 0.06 + 5) * 2 / 3.
    let p = pos(&w, h);
    {
        let o = get_mut::<BgHakaTrap>(&mut w, h);
        (o.action, o.timer, o.actor.world_rot.z) = (trap::Action::FanFullGust, 100, trap::FAN_SPEED);
    }
    link_at(&mut w, p + Vec3::Z * -100.0);
    update(&mut w, h);
    near(pushed(&w), 58.0 / 3.0, 0.01);
    assert_eq!(w.actors.downcast::<Player>(link).unwrap().pushed_yaw, i16::MIN);
    // To its side, or in the Iron Boots: nothing.
    w.actors.downcast_mut::<Player>(link).unwrap().pushed_speed = 0.0;
    link_at(&mut w, p + Vec3::new(71.0, 0.0, -100.0));
    update(&mut w, h);
    link_at(&mut w, p + Vec3::Z * -100.0);
    w.actors.downcast_mut::<Player>(link).unwrap().current_boots = oot_actors::player::PLAYER_BOOTS_IRON as _;
    update(&mut w, h);
    assert_eq!(pushed(&w), 0.0);
    // Then down (timer 1), 40 still, and up again (0).
    updates(&mut w, h, 97);
    let o = get::<BgHakaTrap>(&w, h);
    assert_eq!((o.action, o.timer), (trap::Action::FanToggleGust, 1));
    let mut n = 0;
    while get::<BgHakaTrap>(&w, h).action == trap::Action::FanToggleGust {
        update(&mut w, h);
        n += 1;
        assert!(n < 400);
    }
    let o = get::<BgHakaTrap>(&w, h);
    assert_eq!((o.action, o.timer, o.actor.world_rot.z), (trap::Action::FanIdle, 40, 0));
    updates(&mut w, h, 40);
    assert_eq!((get::<BgHakaTrap>(&w, h).action, get::<BgHakaTrap>(&w, h).timer), (trap::Action::FanToggleGust, 0));
    n = 0;
    while get::<BgHakaTrap>(&w, h).action == trap::Action::FanToggleGust {
        update(&mut w, h);
        n += 1;
        assert!(n < 400);
    }
    let o = get::<BgHakaTrap>(&w, h);
    assert_eq!((o.action, o.timer, o.actor.world_rot.z), (trap::Action::FanFullGust, 100, trap::FAN_SPEED));
}

fn bomb(w: &mut PlayState, h: ActorHandle) {
    get_mut::<BgHakaZou>(w, h).collider.base.ac_flags |= AC_HIT;
    update(w, h);
}

#[test]
fn what_bombs_bring_down() {
    let Some(a) = assets() else { return };
    // The Well's rubble: its switch, gone the frame after; set at its init, it isn't there.
    let mut w = well(&a, 0, &[], WELL_IN);
    let h = at::<BgHakaZou>(&w, -200.0, -197.0);
    assert_eq!((drawn(&w, h), get::<BgHakaZou>(&w, h).action), ((1, 0), zou::Action::WaitForHit));
    bomb(&mut w, h);
    assert!(w.flags.get_switch(7) && drawn(&w, h) == (0, 0) && !killed(&w, h));
    update(&mut w, h);
    assert!(killed(&w, h));
    let w = well(&a, 0, &[7], WELL_IN);
    assert_eq!(all::<BgHakaZou>(&w).len(), 1);

    // Room 5's skull wall: nine pieces, 40 apart across it and 55 up.
    let mut w = temple(&a, 5, &[], Vec3::new(3000.0, -543.0, 55.0));
    let h = at::<BgHakaZou>(&w, 3604.0, 55.0);
    bomb(&mut w, h);
    let bits: Vec<_> = all::<BgHakaZou>(&w).into_iter().filter(|&b| b != h).collect();
    assert_eq!(bits.len(), 9);
    let mut at: Vec<_> = bits.iter().map(|&b| (pos(&w, b) - pos(&w, h)).round().to_array().map(|v| v as i32)).collect();
    at.sort();
    let mut want: Vec<_> = [-55, 0, 55].iter().flat_map(|&y| [-40, 0, 40].map(|z| [0, y, z])).collect();
    want.sort();
    assert_eq!(at, want);
    // Each gone in 20 frames, or where it lands slower than 8; faster, it bounces (0.6 of it).
    let b = bits[0];
    update(&mut w, b);
    {
        let o = get_mut::<BgHakaZou>(&mut w, b);
        assert_eq!(o.action, zou::Action::CrumbleSkullWall);
        o.actor.bg_check_flags |= BGCHECKFLAG_GROUND_TOUCH;
        o.actor.velocity.y = -10.0;
    }
    update(&mut w, b);
    // 6, less its gravity 1.
    near(get::<BgHakaZou>(&w, b).actor.velocity.y, 5.0, 0.001);
    get_mut::<BgHakaZou>(&mut w, b).actor.bg_check_flags |= BGCHECKFLAG_GROUND_TOUCH;
    update(&mut w, b);
    assert!(killed(&w, b));
    let b = bits[1];
    updates(&mut w, b, 20);
    assert!(!killed(&w, b));
    update(&mut w, b);
    assert!(killed(&w, b));
}

#[test]
fn the_bird_statue_comes_down() {
    let Some(a) = assets() else { return };
    let home = Vec3::new(-2257.0, -1323.0, -699.0);
    let mut w = temple(&a, 21, &[], DOCK);
    let h = at::<BgHakaZou>(&w, home.x, home.z);
    bomb(&mut w, h);
    assert_eq!((w.flags.get_switch(0x10), onepoint(&w)), (true, Some(3400)));
    updates(&mut w, h, 20);
    assert_eq!((pos(&w, h), get::<BgHakaZou>(&w, h).action), (home, zou::Action::Shear));
    let mut seen = vec![];
    while get::<BgHakaZou>(&w, h).action != zou::Action::DoNothing {
        update(&mut w, h);
        let act = get::<BgHakaZou>(&w, h).action;
        if seen.last() != Some(&act) {
            seen.push(act);
        }
        assert!(seen.len() < 10);
    }
    assert_eq!(seen, [zou::Action::Shear, zou::Action::Topple, zou::Action::Settle, zou::Action::DoNothing]);
    // 80 back and 40 down, on its face; the settling leaves it 14.4 lower (its timer starts odd).
    let o = get::<BgHakaZou>(&w, h);
    assert_eq!((o.actor.world_pos.z, o.actor.shape_rot.x), (home.z - 80.0, -0x4000));
    near(o.actor.world_pos.y, home.y - 54.4, 0.01);
    // Done already: there, 54 down (@bug (game): 0.4 higher than it was left).
    let w = temple(&a, 21, &[0x10], DOCK);
    let h = at::<BgHakaZou>(&w, home.x, home.z);
    let o = get::<BgHakaZou>(&w, h);
    assert_eq!((o.actor.world_pos, o.actor.shape_rot.x, o.action), (home + Vec3::new(0.0, -54.0, -80.0), -0x4000, zou::Action::DoNothing));
}

#[test]
fn the_stone_on_the_well_is_the_adult_s() {
    let Some(a) = assets() else { return };
    let w = enter(&a, "ENTR_KAKARIKO_VILLAGE_0", "shadow-temple", 0, &[], Vec3::new(0.0, 80.0, 1000.0));
    let [h] = all::<BgSpot01Idosoko>(&w)[..] else { panic!() };
    assert_eq!(drawn(&w, h), (1, 0));
    assert!(w.col.dyna.is_bg_actor(get::<BgSpot01Idosoko>(&w, h).bg));
    let w = enter(&a, "ENTR_KAKARIKO_VILLAGE_0", "well", 0, &[], Vec3::new(0.0, 80.0, 1000.0));
    assert!(all::<BgSpot01Idosoko>(&w).is_empty());
}
