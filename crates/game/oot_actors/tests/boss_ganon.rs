//! Ganondorf against the C (`z_boss_ganon.c`), in his room (SCENE_GANONDORF_BOSS) with
//! `spirit-medallion`, and the tower's outside after it; his floor's tiles (`z_bg_ganon_otyuka.c`)
//! and his organ (`z_en_ganon_organ.c`). No fight is scripted: each case sets an action, puts Link
//! where the case needs him and runs a few frames; the intro and the death, cutscenes, run whole.
//!
//! Expected values are worked out from the C in the comments. His timers count down after his
//! action: set to n by one update, they're read as n - 1 by the next.

mod common;

use std::sync::Arc;

use common::*;
use eng_gfx::DrawCmd;
use eng_input::pad::{BTN_A, PadState};
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::arms_hook::ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER;
use oot_actors::bg_ganon_otyuka::{
    BgGanonOtyuka, FLASH_GROW, FLASH_SHRINK, OTYUKA_SIDE_EAST, OTYUKA_SIDE_SOUTH, PARAMS_DRAWS_ALL,
};
use oot_actors::boss_ganon::*;
use oot_actors::boss_ganon_cs::ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0;
use oot_actors::boss_ganon_effects::*;
use oot_actors::en_ganon_mant::EnGanonMant;
use oot_actors::en_ganon_organ::EnGanonOrgan;
use oot_actors::player::Player;
use oot_game::actor::*;
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::audio::bgm::start_seq;
use oot_game::audio::sfx::*;
use oot_game::audio::{NA_BGM_GANONDORF_BOSS, SEQ_PLAYER_BGM_MAIN};
use oot_game::collision_check as cc;
use oot_game::item::{EQUIP_VALUE_SHIELD_HYLIAN, EQUIP_VALUE_SHIELD_MIRROR};
use oot_game::pack::keys;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

/// `DMG_*` (`collision_check.h`).
const DMG_HOOKSHOT: u32 = 1 << 7;
const DMG_SLASH_MASTER: u32 = 1 << 9;
const DMG_ARROW_NORMAL: u32 = 1 << 5;
const DMG_ARROW_LIGHT: u32 = 1 << 13;
const DMG_SHIELD: u32 = 1 << 20;

/// On the floor by the wall, away from the middle and from him.
const FAR: Vec3 = Vec3::new(0.0, 0.0, 400.0);

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// A frame of a cutscene, A pressed on every eighth.
fn talk(w: &mut PlayState, n: usize) {
    let pad = PadState { button: if n % 8 == 0 { BTN_A } else { 0 }, ..PadState::default() };
    w.tick_with(scripted_input(PadState::default(), pad));
}

fn enter_at(a: &Arc<GameAssets>, entrance: &str, change: impl FnOnce(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("spirit-medallion").unwrap();
    change(&mut save);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    let mut w = PlayState::play_init_with(a.clone(), data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init");
    idle(&mut w, 3);
    w
}

/// His room as an adult, the sounds logged; `change` to the save first.
fn enter(a: &Arc<GameAssets>, change: impl FnOnce(&mut SaveContext)) -> PlayState {
    enter_at(a, "ENTR_GANONDORF_BOSS_0", change)
}

fn find<T: ActorImpl>(w: &PlayState, pick: impl Fn(&T) -> bool) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| !a.killed) && w.actors.downcast::<T>(h).is_some_and(&pick)).collect()
}

fn him(w: &PlayState) -> ActorHandle {
    find::<BossGanon>(w, |g| g.role == Role::Dorf)[0]
}

fn balls(w: &PlayState, role: Role) -> Vec<ActorHandle> {
    find::<BossGanon>(w, |g| g.role == role)
}

#[track_caller]
fn g(w: &PlayState, h: ActorHandle) -> &BossGanon {
    w.actors.downcast(h).unwrap()
}

#[track_caller]
fn g_mut(w: &mut PlayState, h: ActorHandle) -> &mut BossGanon {
    w.actors.downcast_mut(h).unwrap()
}

/// `f` with him out of the arena and `play` beside him, as his update has it.
fn with<R>(w: &mut PlayState, h: ActorHandle, f: impl FnOnce(&mut BossGanon, &mut PlayState) -> R) -> R {
    let mut a = w.actors.take(h).expect("in the arena");
    w.cur_actor = Some(h);
    let r = f(a.as_any_mut().downcast_mut().unwrap(), w);
    w.cur_actor = None;
    w.actors.put_back(h, a);
    r
}

/// `h`'s update alone, as the arena runs it.
fn update(w: &mut PlayState, h: ActorHandle) {
    with(w, h, |d, w| ActorImpl::update(d, w));
}

/// The frames until `f` (fails after `max`), A pressed every eighth.
#[track_caller]
fn until(w: &mut PlayState, max: usize, f: impl Fn(&PlayState) -> bool) -> usize {
    for n in 0..=max {
        if f(w) {
            return n;
        }
        talk(w, n);
    }
    panic!("not after {max} frames");
}

/// A second try, the intro over: him in the air, Link by the wall and unhurt.
fn fight(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let mut w = enter(a, |s| {
        (s.health_capacity, s.health) = (0x140, 0x140);
        s.set_event_chk_inf(EVENTCHKINF_BEGAN_GANONDORF_BATTLE);
    });
    let h = him(&w);
    until(&mut w, 600, |w| g(w, h).cs_state == 0);
    assert_eq!(g(&w, h).action, Action::Wait);
    w.place_player(FAR, -0x8000);
    // The camera's back on Link and the balls know where he is.
    idle(&mut w, 1);
    (w, h)
}

fn zelda(w: &mut PlayState) -> Option<&oot_actors::en_zl3::EnZl3> {
    let h = st(w).zelda?;
    w.actors.downcast(h)
}
fn strike(w: &mut PlayState, h: ActorHandle, dmg_flags: u32) {
    let e = cc::HitElem {
        elem: cc::ElemRef { col: cc::ColliderRef { actor: w.player.unwrap(), id: 0 }, elem: 0 },
        at_dmg_info: cc::ColliderElementDamageInfoAT { dmg_flags, hit_special_effect: cc::HIT_SPECIAL_EFFECT_NONE, damage: 1 },
        ac_dmg_info: Default::default(),
        elem_material: 0,
    };
    let x = g_mut(w, h);
    x.collider.base.ac_flags |= cc::AC_HIT;
    x.collider.info.ac_hit_elem = Some(e);
    update(w, h);
}

fn player(w: &PlayState) -> &Player {
    w.actors.downcast(w.player.unwrap()).unwrap()
}

fn effects(w: &mut PlayState, ty: u8) -> usize {
    st(w).effects.iter().filter(|e| e.ty == ty).count()
}

fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}

fn sfx_count(w: &PlayState, from: usize, id: u16) -> usize {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().filter(|&&(_, s, _)| s == id).count()
}

fn bgm_queued(w: &PlayState, id: u16) -> bool {
    let cmd = start_seq(SEQ_PLAYER_BGM_MAIN, 0, id);
    w.audio.log.as_ref().unwrap().seq_cmds.iter().any(|&(_, c)| c == cmd)
}

fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<DrawCmd>, Vec<DrawCmd>) {
    let mut out = DrawOut::default();
    let a = w.actors.get(h).unwrap();
    a.draw(&a.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    (out.opa, out.xlu)
}

fn named(v: &[DrawCmd], bake: &str) -> usize {
    v.iter().filter(|c| c.mesh.name == keys::bake(bake)).count()
}

fn tiles(w: &PlayState) -> Vec<ActorHandle> {
    find::<BgGanonOtyuka>(w, |t| t.actor.params != PARAMS_DRAWS_ALL)
}

fn tile(w: &PlayState, h: ActorHandle) -> &BgGanonOtyuka {
    w.actors.downcast(h).unwrap()
}

/// The tile with its middle at (x, z).
fn tile_at(w: &PlayState, x: f32, z: f32) -> Option<ActorHandle> {
    tiles(w).into_iter().find(|&h| tile(w, h).actor.world_pos.with_y(0.0).distance(Vec3::new(x, 0.0, z)) < 1.0)
}

#[test]
fn he_comes_with_his_cape_and_his_organ() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |_| {});
    let h = him(&w);
    assert!(w.flags.get_switch(SWITCH_BATTLE));
    let d = g(&w, h);
    // BossGanon_Init, then the intro's first state: on the organ, seen from the door.
    assert_eq!((d.actor.col_chk_info.health, d.action, d.cs_state, d.unk_198, d.organ_alpha), (40, Action::IntroCutscene, 1, 1, 255));
    assert_eq!((d.actor.world_pos, d.actor.shape_y_offset), (Vec3::new(0.0, 112.0, -333.0), -7000.0));
    let cape = find::<EnGanonMant>(&w, |_| true);
    assert_eq!(cape.len(), 1);
    assert_eq!((w.actors.actor(cape[0]).unwrap().parent, st(&mut w).cape), (Some(h), Some(cape[0])));
    let organ = find::<EnGanonOrgan>(&w, |_| true);
    assert_eq!(organ.len(), 1);
    assert_eq!(w.actors.actor(organ[0]).unwrap().parent, Some(h));
    // Actor_ChangeCategory puts him before his cape; the organ, spawned by his update, before both.
    assert_eq!(w.actors.category(oot_game::actor_ctx::ACTORCAT_BOSS), [organ[0], h, cape[0]]);
    // sZelda at (0, 220, -150).
    assert_eq!(zelda(&mut w).map(|z| z.actor.world_pos), Some(Vec3::new(0.0, 220.0, -150.0)));
}

#[test]
fn his_organ_is_solid_till_he_fades_it() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |_| {});
    let h = him(&w);
    let organ = find::<EnGanonOrgan>(&w, |_| true)[0];
    let bakes = |w: &PlayState| (named(&drawn(w, organ).0, "En_Ganon_Organ/organ"), named(&drawn(w, organ).0, "En_Ganon_Organ/organ_fading"));
    assert_eq!(bakes(&w), (1, 0));
    // func_80A280BC, func_80A28148: his alpha in both lists' env colour.
    g_mut(&mut w, h).organ_alpha = 100;
    idle(&mut w, 1);
    assert_eq!(bakes(&w), (0, 1));
    let sv = drawn(&w, organ).0[0].params.segments.clone().unwrap();
    assert_eq!((sv.env[8], sv.env[9]), (Some([25, 20, 0, 100]), Some([0, 0, 0, 100])));
    g_mut(&mut w, h).organ_alpha = 0;
    idle(&mut w, 1);
    assert!(find::<EnGanonOrgan>(&w, |_| true).is_empty());
}

#[test]
fn the_intro_runs_whole_to_the_fight() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |_| {});
    let h = him(&w);
    // sZelda's orders: 0 for her triforce, 1 after it, 2 (she's gone) as he gets up.
    for (state, order) in [(9, 0), (10, 1)] {
        until(&mut w, 1500, |w| g(w, h).cs_state == state);
        assert_eq!(zelda(&mut w).unwrap().unk_3c8, order, "state {state}");
    }
    // Link healed by 0x140 in state 11.
    assert_eq!(w.save.health, w.save.health_capacity);
    until(&mut w, 1500, |w| g(w, h).cs_state == 22);
    assert!(!w.save.get_event_chk_inf(EVENTCHKINF_BEGAN_GANONDORF_BATTLE));
    assert!(!bgm_queued(&w, NA_BGM_GANONDORF_BOSS));
    until(&mut w, 200, |w| g(w, h).cs_state == 0);
    assert!(w.save.get_event_chk_inf(EVENTCHKINF_BEGAN_GANONDORF_BATTLE));
    assert!(bgm_queued(&w, NA_BGM_GANONDORF_BOSS));
    let d = g(&w, h);
    // 254, 5 a frame from the 31st on: 0 by the 82nd, and the organ goes.
    assert_eq!((d.action, d.unk_198, d.organ_alpha, d.actor.shape_y_offset), (Action::Wait, 0, 0, 0.0));
    assert!(find::<EnGanonOrgan>(&w, |_| true).is_empty());
    assert!(zelda(&mut w).is_none());
}

#[test]
fn a_second_try_has_only_the_intros_end() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, |s| s.set_event_chk_inf(EVENTCHKINF_BEGAN_GANONDORF_BATTLE));
    let h = him(&w);
    assert_eq!((g(&w, h).cs_state, g(&w, h).unk_198), (17, 2));
    // No Zelda is spawned.
    assert!(st(&mut w).zelda.is_none());
    until(&mut w, 600, |w| g(w, h).cs_state == 0);
    assert!(st(&mut w).zelda.is_none());
}

#[test]
fn waiting_he_pounds_if_link_is_under_him_else_throws() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    // Link within 110 of the middle: whatever the timer.
    w.place_player(Vec3::new(100.0, 0.0, 100.0), 0);
    with(&mut w, h, |d, w| d.setup_wait(w));
    update(&mut w, h);
    assert_eq!((g(&w, h).action, g(&w, h).unk_1c2), (Action::PoundFloor, 0));
    // Else when the timer's out, the ball while his health is 20 or more.
    w.place_player(FAR, -0x8000);
    with(&mut w, h, |d, w| d.setup_wait(w));
    g_mut(&mut w, h).timers[0] = 2;
    for want in [Action::Wait, Action::Wait, Action::ChargeLightBall] {
        update(&mut w, h);
        assert_eq!(g(&w, h).action, want);
    }
}

#[test]
fn his_pound_brings_the_middle_of_the_floor_down() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    let before = tiles(&w).len();
    with(&mut w, h, |d, _| {
        d.setup_pound_floor();
        d.actor.world_pos = Vec3::new(0.0, 200.0, 0.0);
        d.unk_19a = 0;
    });
    let from = sfx_len(&w);
    until(&mut w, 80, |w| g(w, h).unk_1c2 == 2);
    // At y 60, 10 frames to the next step; unk_19C 35, counted once by this update.
    let d = g(&w, h);
    assert_eq!((d.actor.world_pos.y, d.unk_19c, d.hand_light_ball_scale), (60.0, 34, 0.0));
    assert_eq!(sfx_count(&w, from, NA_SE_EN_GANON_HIT_GND), 1);
    assert_eq!(sfx_count(&w, from, NA_SE_EN_GANON_HIT_GND_IMP), 1);
    // The first ring of dust (35 - 25) takes slot 10 from one of the 80 rays.
    assert_eq!((effects(&mut w, EFF_SHOCKWAVE), effects(&mut w, EFF_LIGHT_RAY), effects(&mut w, EFF_IMPACT_DUST_LIGHT)), (1, 79, 1));
    // The sixteen places -180 to 180 by 120 as unk_19C passes 20: those with a tile there.
    let middle: Vec<ActorHandle> = (0..16).filter_map(|i| tile_at(&w, -180.0 + 120.0 * (i / 4) as f32, -180.0 + 120.0 * (i % 4) as f32)).collect();
    assert_eq!(middle.len(), 12, "the pillar's under the other four");
    until(&mut w, 20, |w| g(w, h).unk_19c < 20);
    assert_eq!(g(&w, h).unk_19a, 1);
    assert!(middle.iter().all(|&t| tile(&w, t).is_falling));
    // They fall, and at most four more by the wave.
    until(&mut w, 200, |w| tiles(w).iter().all(|&t| !tile(w, t).is_falling));
    let left = tiles(&w).len();
    assert!((before - 12 - 4..=before - 12).contains(&left), "{before} to {left}");
    // Up again, and waiting.
    until(&mut w, 120, |w| g(w, h).action == Action::Wait);
}

#[test]
fn a_tile_flashes_sinks_and_drops() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    g_mut(&mut w, h).action = Action::None;
    // A corner's: walls on its two outer sides, a tile on each of the others.
    let (x, z) = tiles(&w).iter().map(|&t| tile(&w, t).actor.world_pos).map(|p| (p.x, p.z)).max_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1))).unwrap();
    let t = tile_at(&w, x, z).unwrap();
    let (by_x, by_z) = (tile_at(&w, x - 120.0, z).unwrap(), tile_at(&w, x, z - 120.0).unwrap());
    let y = tile(&w, t).actor.world_pos.y;
    w.actors.downcast_mut::<BgGanonOtyuka>(t).unwrap().is_falling = true;
    w.place_player(Vec3::new(-300.0, 0.0, -300.0), 0);
    idle(&mut w, 1);
    let f = tile(&w, t);
    // WaitToFall sets 20 and GROW; the same update counts it.
    assert_eq!((f.action, f.drop_timer, f.flash_state, f.flash_timer), (oot_actors::bg_ganon_otyuka::Action::Fall, 19, FLASH_GROW, 1));
    // The tile at -x shows its east (D_80876A68[0] is +x of the neighbour), the one at -z its south.
    assert_eq!((tile(&w, by_x).visible_sides, tile(&w, by_z).visible_sides), (OTYUKA_SIDE_EAST, OTYUKA_SIDE_SOUTH));
    // 0.25 a frame to 2.5.
    idle(&mut w, 10);
    assert_eq!((tile(&w, t).flash_y_scale, tile(&w, t).flash_state), (2.5, FLASH_SHRINK));
    // His light's 1 while one flashes.
    assert_eq!(g(&w, h).env_light_mode, 0, "set and read within his update");
    // Down slowly while dropTimer runs: speed 0.1, 0.2 .. added after the move.
    let down = y - tile(&w, t).actor.world_pos.y;
    assert!((down - 4.5).abs() < 0.01, "0.1 x (0 + 1 + .. + 9), {down}");
    let from = sfx_len(&w);
    until(&mut w, 120, |w| tiles(w).iter().all(|&o| o != t));
    // Link's still up: no dust, no crash.
    assert_eq!(sfx_count(&w, from, NA_SE_EV_BOX_BREAK), 0);
    assert_eq!(sfx_count(&w, from, NA_SE_EV_STONEDOOR_STOP), 1);
}

#[test]
fn one_tile_draws_them_all() {
    let Some(a) = assets() else { return };
    let (mut w, _) = fight(&a);
    idle(&mut w, 1);
    let all = find::<BgGanonOtyuka>(&w, |t| t.actor.params == PARAMS_DRAWS_ALL);
    assert_eq!(all.len(), 1);
    assert!(tiles(&w).iter().all(|&t| !w.actors.get(t).unwrap().has_draw()));
    // The camera's over the floor and under none: each one before it has its top once.
    let seen = find::<BgGanonOtyuka>(&w, |t| t.actor.projected_pos.z > -30.0).len();
    let (opa, xlu) = drawn(&w, all[0]);
    assert!(seen > 20);
    assert_eq!((named(&opa, "Bg_Ganon_Otyuka/top"), named(&opa, "Bg_Ganon_Otyuka/bottom"), xlu.len()), (seen, 0, 0));
}

#[test]
fn the_light_ball_is_thrown_on_the_throws_eleventh_frame() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    with(&mut w, h, |d, _| d.setup_charge_light_ball());
    // 25 frames of charging.
    for n in 0..25 {
        assert_eq!(g(&w, h).action, Action::ChargeLightBall, "{n}");
        update(&mut w, h);
    }
    update(&mut w, h);
    assert_eq!(g(&w, h).action, Action::PlayTennis);
    assert!(balls(&w, Role::LightBall).is_empty());
    let n = (1..20).find(|_| {
        update(&mut w, h);
        !balls(&w, Role::LightBall).is_empty()
    });
    assert_eq!(n, Some(11));
    let b = balls(&w, Role::LightBall)[0];
    assert_eq!((g(&w, b).actor.params, g(&w, b).actor.speed_xz, g(&w, b).actor.parent), (PARAMS_LIGHT_BALL, 12.0, Some(h)));
    // At 30 over Link's feet, 12 a frame, 1.5 times that moved: it reaches him and shocks him.
    let health = w.save.health;
    until(&mut w, 80, |w| g(w, h).unk_2e8 != 0);
    assert_eq!(g(&w, h).unk_508, 4.0);
    // spBA 5: he waits, 125 frames.
    assert_eq!(g(&w, h).action, Action::Wait);
    assert!((120..=125).contains(&g(&w, h).timers[0]));
    // 0x30 of damage, as Link's next update takes it.
    idle(&mut w, 2);
    assert_eq!(w.save.health, health - 0x30);
}

/// A ball in play `at` a place, him in his tennis, ready to swing.
fn ball(w: &mut PlayState, h: ActorHandle, at: Vec3) -> ActorHandle {
    with(w, h, |d, w| {
        d.setup_play_tennis();
        d.unk_1c2 = 1;
        d.actor.world_pos = Vec3::new(0.0, 150.0, 0.0);
        d.unk_1fc = Vec3::new(0.0, 200.0, 0.0);
        w.actor_spawn_as_child(&mut d.actor, ACTOR_BOSS_GANON, at, [0; 3], PARAMS_LIGHT_BALL).unwrap()
    })
}

#[test]
fn a_struck_ball_goes_back_to_him_and_he_swings() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    let b = ball(&mut w, h, Vec3::new(0.0, 60.0, 350.0));
    // Over 250 from him, a first volley always comes back.
    g_mut(&mut w, h).actor.xyz_dist_to_player_sq = 400.0 * 400.0;
    strike(&mut w, b, DMG_SLASH_MASTER);
    let x = g(&w, b);
    assert_eq!((x.unk_1c2, x.unk_1a4, x.timers[1]), (1, 1, 2));
    // To his chest: -z, up.
    assert_eq!(x.actor.world_rot.y as u16, 0x8000);
    assert!(x.actor.world_rot.x > 0);
    assert_eq!(effects(&mut w, EFF_LIGHT_RAY), 40);
    // Within 170 of it he swings, and 7 frames later it's Link's again.
    g_mut(&mut w, b).actor.world_pos = Vec3::new(0.0, 180.0, 160.0);
    update(&mut w, b);
    assert_eq!((g(&w, b).unk_1c2, g(&w, b).timers[0], g(&w, h).start_volley), (2, 8, true));
    update(&mut w, h);
    assert!(!g(&w, h).start_volley);
    for n in 0..7 {
        assert_eq!(g(&w, b).unk_1c2, 2, "{n}");
        update(&mut w, b);
    }
    assert_eq!(g(&w, b).unk_1c2, 0);
    // Struck by the shield (DMG_SHIELD) it bursts there.
    strike(&mut w, b, DMG_SHIELD);
    assert_eq!((g(&w, b).unk_1a8, g(&w, h).action), (1, Action::Wait));
    let n = (1..20).find(|_| {
        update(&mut w, b);
        w.actors.actor(b).unwrap().killed
    });
    // 255, 30 a frame.
    assert_eq!(n, Some(9));
}

#[test]
fn a_ball_he_misses_stuns_him() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    let b = ball(&mut w, h, Vec3::new(0.0, 200.0, 95.0));
    g_mut(&mut w, b).unk_1c2 = 3;
    // Within 100 he swings at it; within 30 it's in him.
    update(&mut w, b);
    assert_eq!((g(&w, b).unk_1c2, g(&w, h).start_volley), (4, true));
    g_mut(&mut w, b).actor.world_pos = Vec3::new(0.0, 200.0, 25.0);
    update(&mut w, b);
    let d = g(&w, h);
    assert_eq!((d.action, d.timers[0], d.unk_2e6, d.unk_1a6), (Action::HitByLightBall, 70, 80, 15));
    // The sparks by body part: D_808E4C58.
    assert_eq!(d.unk_4e4[1..4], [12, 10, 12]);
    // Left alone he shakes it off.
    until(&mut w, 200, |w| g(w, h).action == Action::Wait);
}

#[test]
fn only_stunned_or_charging_does_the_light_arrow_bring_him_down() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    // Waiting: nothing but the cape blown.
    with(&mut w, h, |d, w| d.setup_wait(w));
    strike(&mut w, h, DMG_ARROW_LIGHT);
    assert_eq!((g(&w, h).action, g(&w, h).actor.col_chk_info.health), (Action::Wait, 40));
    // Stunned: another arrow does nothing, the light arrow brings the ten lights.
    with(&mut w, h, |d, w| d.setup_hit_by_light_ball(w));
    strike(&mut w, h, DMG_ARROW_NORMAL);
    assert_eq!(g(&w, h).action, Action::HitByLightBall);
    strike(&mut w, h, DMG_ARROW_LIGHT);
    assert_eq!((g(&w, h).action, g(&w, h).unk_1c2, g(&w, h).timers[2]), (Action::Vulnerable, 0, 0));
    let mut params: Vec<i16> = balls(&w, Role::LightEnergy).iter().map(|&b| g(&w, b).actor.params).collect();
    params.sort();
    assert_eq!(params, (0xC8..0xD2).collect::<Vec<_>>());
    // Charging the big magic too.
    let (mut w, h) = fight(&a);
    with(&mut w, h, |d, w| d.setup_charge_big_magic(w));
    strike(&mut w, h, DMG_ARROW_LIGHT);
    assert_eq!(g(&w, h).action, Action::Vulnerable);
}

/// Brought down by a light arrow, on the floor (step 4).
fn down(a: &Arc<GameAssets>) -> (PlayState, ActorHandle) {
    let (mut w, h) = fight(a);
    with(&mut w, h, |d, w| d.setup_vulnerable(w));
    until(&mut w, 200, |w| g(w, h).unk_1c2 == 4);
    (w, h)
}

#[test]
fn down_he_kneels_seventy_frames_and_gets_up() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    with(&mut w, h, |d, w| d.setup_vulnerable(w));
    until(&mut w, 200, |w| g(w, h).unk_1c2 == 3);
    let d = g(&w, h);
    assert_eq!((d.actor.world_pos.y, d.actor.velocity.y, d.timers[0]), (40.0, 0.0, 69));
    assert_ne!(d.actor.flags & ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER, 0);
    assert!(d.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED != 0);
    // Up when the timer is read 0: 70 updates on.
    let n = until(&mut w, 100, |w| g(w, h).unk_1c2 == 5);
    assert_eq!(n, 70);
    // 80, less the frame's.
    assert_eq!((g(&w, h).unk_2d4, g(&w, h).actor.flags & ACTOR_FLAG_HOOKSHOT_PULLS_PLAYER), (79, 0));
    until(&mut w, 200, |w| g(w, h).action == Action::Wait);
}

#[test]
fn his_health_by_what_strikes_him_down() {
    let Some(a) = assets() else { return };
    let (mut w, h) = down(&a);
    let health = |w: &PlayState| g(w, h).actor.col_chk_info.health;
    // The hookshot only pulls.
    strike(&mut w, h, DMG_HOOKSHOT);
    assert_eq!((health(&w), g(&w, h).action), (40, Action::Vulnerable));
    // The Master Sword's slash: CollisionCheck_GetSwordDamage's 2. The cape's torn.
    strike(&mut w, h, DMG_SLASH_MASTER);
    assert_eq!((health(&w), g(&w, h).action), (38, Action::Damaged));
    let cape = st(&mut w).cape.unwrap();
    assert_eq!(w.actors.downcast::<EnGanonMant>(cape).unwrap().tear_timer, 1);
    // Damaged's over, back to step 4.
    until(&mut w, 60, |w| g(w, h).action == Action::Vulnerable);
    assert_eq!(g(&w, h).unk_1c2, 4);
    // No sword or hammer: 2, but never his last 2.
    strike(&mut w, h, DMG_ARROW_NORMAL);
    assert_eq!(health(&w), 36);
    let (mut w, h) = down(&a);
    g_mut(&mut w, h).actor.col_chk_info.health = 2;
    strike(&mut w, h, DMG_ARROW_NORMAL);
    assert_eq!((g(&w, h).actor.col_chk_info.health, g(&w, h).action), (2, Action::Damaged));
}

#[test]
fn the_light_goes_into_him() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    with(&mut w, h, |d, w| d.setup_vulnerable(w));
    until(&mut w, 80, |w| g(w, h).lens_flare_mode == 1);
    // The first light's burst (params 0xC8): the sparks, the flash, 150 rays.
    let d = g(&w, h);
    assert!((998..=1000).contains(&d.unk_2e6));
    assert_eq!(find::<BossGanon>(&w, |b| b.actor.params == PARAMS_FLASH).len(), 1);
    assert_eq!(effects(&mut w, EFF_LIGHT_RAY), 150);
    until(&mut w, 120, |w| balls(w, Role::LightEnergy).is_empty());
}

#[test]
fn the_big_magic_gathers_and_comes_five_ways() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    with(&mut w, h, |d, w| d.setup_charge_big_magic(w));
    until(&mut w, 200, |w| g(w, h).unk_1c2 == 2);
    // unk_274 is 48 - timer for 47 to 42: six gather, params 0xFA on.
    let mut seen = std::collections::BTreeSet::new();
    let mut n = 0;
    while g(&w, h).unk_1c2 == 2 {
        idle(&mut w, 1);
        seen.extend(balls(&w, Role::BigMagic).iter().map(|&b| g(&w, b).actor.params));
        n += 1;
    }
    assert_eq!(n, 100);
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), (0xFA..0x100).collect::<Vec<_>>());
    until(&mut w, 60, |w| balls(w, Role::BigMagic).iter().any(|&b| g(w, b).actor.params >= PARAMS_BIG_MAGIC));
    let five: Vec<ActorHandle> = find::<BossGanon>(&w, |b| b.actor.params >= PARAMS_BIG_MAGIC && b.actor.params < PARAMS_FLASH);
    assert_eq!(five.len(), 5);
    // Struck by the sword, one goes back past him; it's 0xC.
    let b = five[2];
    strike(&mut w, b, DMG_SLASH_MASTER);
    assert_eq!(g(&w, b).unk_1c2, 0xC);
    // At his chest it stuns him.
    let chest = g(&w, h).unk_1fc;
    let x = g_mut(&mut w, b);
    (x.actor.world_pos, x.unk_1f0) = (chest, chest);
    update(&mut w, b);
    assert_eq!(g(&w, h).action, Action::HitByLightBall);
    // The Mirror Shield turns one back, the Hylian Shield doesn't.
    for (b, shield, turned) in [(five[1], EQUIP_VALUE_SHIELD_HYLIAN, false), (five[3], EQUIP_VALUE_SHIELD_MIRROR, true)] {
        w.actors.downcast_mut::<Player>(w.player.unwrap()).unwrap().current_shield = shield as u8;
        strike(&mut w, b, DMG_SHIELD);
        assert_eq!(g(&w, b).unk_1c2 == 0xC, turned);
    }
}

#[test]
fn his_last_blow_and_the_windows() {
    let Some(a) = assets() else { return };
    let (mut w, h) = down(&a);
    g_mut(&mut w, h).actor.col_chk_info.health = 2;
    let from = sfx_len(&w);
    strike(&mut w, h, DMG_SLASH_MASTER);
    let d = g(&w, h);
    assert_eq!((d.action, d.cs_state, d.unk_198, d.actor.col_chk_info.health), (Action::DeathAndTowerCutscene, 0, 1, 0));
    assert_eq!(sfx_count(&w, from, NA_SE_EN_GANON_DEAD), 1);
    idle(&mut w, 1);
    assert_eq!((g(&w, h).cs_state, g(&w, h).actor.world_pos), (1, Vec3::new(0.0, 70.0, -80.0)));
    assert_eq!(player(&w).actor.world_pos.x, -10.0);
    until(&mut w, 1500, |w| g(w, h).cs_state == 9);
    let n = until(&mut w, 300, |w| g(w, h).window_shatter_state == WINDOW_SHATTER_FULL);
    assert_eq!(n, 100);
    // Ten shards a frame, 200 effects at most.
    assert!(effects(&mut w, EFF_WINDOW_SHARD) > 100);
    until(&mut w, 100, |w| w.transition.next_entrance_index == ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0);
    // 180, and the white from 130 on: 51 x 5.
    assert_eq!((g(&w, h).cs_timer, g(&w, h).white_fill_alpha), (180, 255.0));
}

#[test]
fn the_tower_cutscene_ends_with_the_collapse_on() {
    let Some(a) = assets() else { return };
    let mut w = enter_at(&a, "ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0", |s| s.health = 0x10);
    let h = him(&w);
    assert_eq!((g(&w, h).actor.params, g(&w, h).cs_state), (PARAMS_TOWER, 101));
    assert_eq!(w.save.health, w.save.health_capacity);
    assert!(find::<EnGanonOrgan>(&w, |_| true).is_empty());
    assert_eq!(g(&w, h).actor.world_pos, Vec3::new(-472.0, 4172.0, -400.0));
    // sZelda down from the sky, told 3, 8, 4, 5, 6 and 7.
    let mut told = vec![];
    for n in 0..3000 {
        if g(&w, h).cs_state == 109 {
            break;
        }
        talk(&mut w, n);
        let z = zelda(&mut w).unwrap().unk_3c8;
        if told.last() != Some(&z) {
            told.push(z);
        }
    }
    assert_eq!(told, [0, 3, 8, 4, 5, 6, 7]);
    // Down on the roof, and run off to the way down.
    assert_eq!(zelda(&mut w).unwrap().actor.world_pos.y, 4102.0);
    assert!(w.flags.get_switch(SWITCH_COLLAPSE));
    // Another, the switch set: killed by its Init.
    let again = w.actor_spawn(ACTOR_BOSS_GANON, Vec3::ZERO, [0; 3], PARAMS_TOWER);
    assert!(again.is_err() || w.actors.actor(again.unwrap()).unwrap().killed);
}

#[test]
fn his_shadow_is_his_bodys_and_what_he_draws() {
    let Some(a) = assets() else { return };
    let (mut w, h) = fight(&a);
    idle(&mut w, 1);
    let (opa, _) = drawn(&w, h);
    // The skeleton, and the shadow's quad with its own texels, 64 square.
    assert_eq!(named(&opa, "Boss_Ganon/ganondorf") + named(&opa, "Boss_Ganon/ganondorf_open_hand"), 1);
    let shadow: Vec<_> = opa.iter().filter(|c| !c.params.texture_images.is_empty()).collect();
    assert_eq!(shadow.len(), 1);
    let image = &shadow[0].params.texture_images[0].image;
    assert_eq!((image.width, image.height), (64, 64));
    assert!(image.rgba.iter().any(|&b| b != 0));
}
