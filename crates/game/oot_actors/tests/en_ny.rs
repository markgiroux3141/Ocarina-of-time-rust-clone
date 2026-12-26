//! The Water Temple's Spike against the C (`z_en_ny.c`): out of water in room 19 (its floor at 780)
//! and under it in room 18 (0, 765 deep). No fight is scripted: each case spawns one or sets its
//! state, keeps Link where the case needs him and runs a few frames.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_item00::{ACTOR_EN_ITEM00, ITEM00_ARROWS_SMALL};
use oot_actors::en_ny::{self, Action, EnNy, S_DAMAGE_TABLE, Update};
use oot_game::actor::*;
use oot_game::actor_ctx::{ACTORCAT_ENEMY, ActorHandle, ActorImpl};
use oot_game::audio::sfx::{NA_SE_EN_DODO_M_GND, SFX_FLAG};
use oot_game::collision_check::*;
use oot_game::effect::{EFFECT_SS_BUBBLE, EFFECT_SS_DT_BUBBLE, EFFECT_SS_EN_FIRE};
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

const ID: i16 = en_ny::ACTOR_EN_NY;
const ENTRANCE: &str = "ENTR_WATER_TEMPLE_0";
/// Out of water, and under it: the Spike's place; Link goes along +z of it.
const DRY: (i8, Vec3) = (19, Vec3::new(1460.0, 780.0, 100.0));
const WET: (i8, Vec3) = (18, Vec3::new(1440.0, 0.0, 60.0));

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

/// `n` frames with Link kept at `at`.
fn hold(w: &mut PlayState, n: usize, at: Vec3) {
    for _ in 0..n {
        w.place_player(at, 0);
        idle(w, 1);
    }
}

/// The frames until `f`, Link kept at `at` (fails after `max`).
#[track_caller]
fn until(w: &mut PlayState, max: usize, at: Vec3, f: impl Fn(&PlayState) -> bool) -> usize {
    for n in 0..max {
        if f(w) {
            return n;
        }
        hold(w, 1, at);
    }
    panic!("not after {max} frames");
}

/// Adult Link at `link` in `room` of `entrance`, its actors in.
fn enter(a: &Arc<GameAssets>, entrance: &str, room: i8, link: Vec3) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, true, oot_game::env::clock_time(10, 0) as u16);
    save.apply_preset("fire-medallion").unwrap();
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    idle(&mut w, 2);
    assert!(w.room_request(room));
    idle(&mut w, 1);
    w.room_change_done();
    hold(&mut w, 3, link);
    w
}

fn all(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.actor(h).is_some_and(|a| a.id == ID && !a.killed)).collect()
}
fn sfx_len(w: &PlayState) -> usize {
    w.audio.log.as_ref().unwrap().sfx.len()
}
fn sfx_since(w: &PlayState, from: usize, id: u16) -> bool {
    w.audio.log.as_ref().unwrap().sfx[from..].iter().any(|&(_, s, _)| s == id)
}
fn gone(w: &PlayState, h: ActorHandle) -> bool {
    w.actors.actor(h).is_none_or(|a| a.killed)
}
fn effects(w: &PlayState, ty: u8) -> usize {
    w.effect_ss.table.iter().filter(|e| e.life > -1 && e.ty == ty).count()
}
/// The collectibles lying about, by their kind.
fn drops(w: &PlayState) -> Vec<i16> {
    w.actors.all().into_iter().filter_map(|h| w.actors.actor(h)).filter(|a| a.id == ACTOR_EN_ITEM00 && !a.killed).map(|a| a.params & 0xFF).collect()
}
#[track_caller]
fn ny(w: &PlayState, h: ActorHandle) -> &EnNy {
    w.actors.downcast::<EnNy>(h).unwrap()
}
#[track_caller]
fn ny_mut(w: &mut PlayState, h: ActorHandle) -> &mut EnNy {
    w.actors.downcast_mut::<EnNy>(h).unwrap()
}
/// The opaque and the translucent meshes it draws.
fn drawn(w: &PlayState, h: ActorHandle) -> (Vec<String>, Vec<String>) {
    let mut out = DrawOut::default();
    let b = ny(w, h);
    b.draw(&b.render_state(), w, &ViewInfo::new(Vec3::ZERO, Mat4::IDENTITY), &mut out);
    let names = |v: &[eng_gfx::DrawCmd]| v.iter().map(|c| format!("{:?}", c.mesh)).collect();
    (names(&out.opa), names(&out.xlu))
}
/// One at `at`, the room's own enemies gone, Link at `link`.
fn one(a: &Arc<GameAssets>, room: i8, at: Vec3, link: Vec3, params: i16) -> (PlayState, ActorHandle) {
    let mut w = enter(a, ENTRANCE, room, link);
    // (Spawned first: a cleared room takes no more enemies.)
    let others = w.actors.category(ACTORCAT_ENEMY).to_vec();
    let h = w.actor_spawn(ID, at, [0; 3], params).expect("spawned");
    for h in others {
        w.actors.actor_mut(h).unwrap().kill();
    }
    hold(&mut w, 2, link);
    (w, h)
}
/// A hit by the weapon of bit `bit` of the damage flags at `at`, as the collision check leaves it:
/// the damage and reaction its table gives.
fn hit(w: &mut PlayState, h: ActorHandle, bit: usize, at: Vec3) {
    let elem = ElemRef { col: ColliderRef { actor: w.player.unwrap(), id: 0 }, elem: 0 };
    let entry = S_DAMAGE_TABLE.table[bit];
    let b = ny_mut(w, h);
    b.collider.base.ac_flags |= AC_HIT;
    b.collider.elements[0].info.ac_hit_elem = Some(HitElem { elem, at_dmg_info: ColliderElementDamageInfoAT { dmg_flags: 1 << bit, hit_special_effect: 0, damage: entry & 0xF }, ac_dmg_info: Default::default(), elem_material: 0 });
    b.collider.elements[0].info.ac_dmg_info.hit_pos = [at.x as i16, at.y as i16, at.z as i16];
    b.actor.col_chk_info.damage = entry & 0xF;
    b.actor.col_chk_info.damage_reaction = entry >> 4;
}
/// Stone, all of it, resting on the floor.
fn stone(w: &mut PlayState, h: ActorHandle) {
    let b = ny_mut(w, h);
    (b.action, b.unk_1d4, b.unk_1d8, b.unk_1e0, b.unk_1e8, b.stone_timer) = (Action::Func80ABD11C, 0xFF, 0, 0.25, 0.0, 0x3C);
    b.actor.speed_xz = 0.0;
}


#[test]
fn room_19s_four_roll_at_link() {
    let Some(a) = assets() else { return };
    let p = pack().unwrap();
    for b in en_ny::bakes() {
        assert!(p.bake(&b.name).is_ok(), "{}", b.name);
    }
    let mut w = enter(&a, ENTRANCE, 19, Vec3::new(1460.0, 780.0, 600.0));
    let four = all(&w);
    assert_eq!(four.len(), 4);
    for &h in &four {
        // EnNy_Init: health 2, mass 0, NAVI_ENEMY_SPIKE; metal (unk_1D8), its spikes out (unk_1E0).
        let b = ny(&w, h);
        assert_eq!((b.actor.col_chk_info.health, b.actor.col_chk_info.mass, b.actor.navi_enemy_id), (2, 0, 0x28));
        assert_eq!((b.action, b.unk_1d4, b.unk_1d8, b.unk_1e0), (Action::Move, 0, 0xFF, 1.0));
        // Its middle's 24 x 0.75 + 12 = 30 off the floor; its sphere's 15 x (1.33 x 0.75 + 1) = 29.
        assert_eq!((b.unk_1f0, b.actor.world_pos.y, b.collider.elements[0].dim.world_sphere.radius), (30.0, 810.0, 29));
        let (opa, xlu) = drawn(&w, h);
        assert!(opa.len() == 1 && opa[0].contains(en_ny::BAKE_SPIKE), "{opa:?}");
        assert!(xlu.len() == 2 && xlu[0].contains(en_ny::BAKE_METAL) && xlu[1].contains(en_ny::BAKE_ROCK), "{xlu:?}");
    }
    let from = sfx_len(&w);
    let rot = ny(&w, four[0]).actor.shape_rot.x;
    hold(&mut w, 1, Vec3::new(1460.0, 780.0, 600.0));
    // Rolling: 2.8 a frame (times the cosine of Link's pitch), 2800 round.
    let b = ny(&w, four[0]);
    assert_eq!((b.unk_1e8, b.actor.shape_rot.x), (2.8, rot.wrapping_add(2800)));
    let (dx, dy) = (b.actor.xz_dist_to_player, b.actor.y_dist_to_player);
    assert!((b.actor.speed_xz - 2.8 * dx / dx.hypot(dy)).abs() < 1e-3, "{}", b.actor.speed_xz);
    assert!(sfx_since(&w, from, en_ny::NA_SE_EN_NYU_MOVE - SFX_FLAG));
}

#[test]
fn it_turns_to_stone_rests_and_wakes() {
    let Some(a) = assets() else { return };
    let (room, at) = DRY;
    let (near, far) = (at + Vec3::Z * 120.0, at + Vec3::Z * 400.0);
    let (mut w, h) = one(&a, room, at, far, 0);
    // 180 frames rolling (one gone; the first it wasn't drawn yet, so culled): stoneTimer <= 0:
    // EnNy_SetupTurnToStone.
    assert_eq!(ny(&w, h).stone_timer, 179);
    ny_mut(&mut w, h).stone_timer = 0;
    let from = sfx_len(&w);
    hold(&mut w, 1, far);
    assert_eq!((ny(&w, h).action, ny(&w, h).unk_1e8), (Action::TurnToStone, 0.0));
    assert!(sfx_since(&w, from, en_ny::NA_SE_EN_NYU_HIT_STOP));
    // Its spikes in at once, it falls the 18 its middle's lower by, and lands.
    let down = until(&mut w, 20, far, |w| ny(w, h).action == Action::Func80ABD11C);
    let b = ny(&w, h);
    assert_eq!((b.unk_1e0, b.unk_1f0, b.stone_timer, b.actor.speed_xz), (0.25, 12.0, 0x3C, 0.0));
    assert!(down > 1 && sfx_since(&w, from, NA_SE_EN_DODO_M_GND));
    assert!(drawn(&w, h).0.is_empty());
    // Stone by 0x40 a frame (four), then 60 frames of rest and one to see they're over.
    hold(&mut w, 3, far);
    assert_eq!((ny(&w, h).unk_1d4, ny(&w, h).unk_1d8), (0xC0, 0xFF - 0xC0));
    hold(&mut w, 1, far);
    assert_eq!((ny(&w, h).unk_1d4, ny(&w, h).unk_1d8, ny(&w, h).stone_timer), (0xFF, 0, 0x3B));
    assert_eq!(until(&mut w, 80, far, |w| ny(w, h).action == Action::Func80ABCE50), 60);
    // Link over 160 off: nothing. Within it: metal in four frames, its spikes, rolling.
    hold(&mut w, 5, far);
    assert_eq!(ny(&w, h).action, Action::Func80ABCE50);
    until(&mut w, 3, near, |w| ny(w, h).action == Action::Func80ABCE90);
    assert_eq!(until(&mut w, 8, near, |w| ny(w, h).action == Action::Func80ABCEEC), 4);
    assert_eq!((ny(&w, h).unk_1d4, ny(&w, h).unk_1d8, ny(&w, h).unk_1e0), (0, 0xFF, 0.25));
    hold(&mut w, 1, near);
    assert_eq!((ny(&w, h).action, ny(&w, h).unk_1e0, ny(&w, h).stone_timer), (Action::Move, 1.0, 180));
}

#[test]
fn its_spikes_cut_link_and_it_stops() {
    let Some(a) = assets() else { return };
    let (room, at) = DRY;
    let far = at + Vec3::Z * 400.0;
    let (mut w, h) = one(&a, room, at, far, 0);
    let health = w.save.health;
    // On him: 8; then it turns to stone (hitPlayer).
    until(&mut w, 5, at + Vec3::Z * 25.0, |w| ny(w, h).action == Action::TurnToStone);
    hold(&mut w, 1, far);
    assert_eq!(health - w.save.health, 8);
    // Off his shield: back at 4 from him.
    let (mut w, h) = one(&a, room, at, far, 0);
    ny_mut(&mut w, h).collider.base.at_flags |= AT_HIT | AT_BOUNCED;
    hold(&mut w, 1, far);
    let b = ny(&w, h);
    assert_eq!((b.hit_player, b.actor.speed_xz, b.actor.world_rot.y), (true, -4.0, b.actor.yaw_towards_player));
    // Stone, it cuts no one (CollisionCheck_SetAT only over 0.25).
    let (mut w, h) = one(&a, room, at, far, 0);
    stone(&mut w, h);
    let health = w.save.health;
    hold(&mut w, 5, at + Vec3::Z * 15.0);
    assert_eq!(w.save.health, health);
}

#[test]
fn under_water_it_swims_up_and_down_to_him() {
    let Some(a) = assets() else { return };
    let (room, at) = WET;
    let link = at + Vec3::new(0.0, 0.0, 300.0);
    let (mut w, h) = one(&a, room, at + Vec3::Y * 200.0, link, 0);
    let from = sfx_len(&w);
    hold(&mut w, 20, link);
    // 2.8 x 0.7 along the line to him; no weight, and no rolling to hear.
    let b = ny(&w, h);
    assert!((b.unk_1e8 - 1.96).abs() < 1e-6 && b.actor.gravity == 0.0);
    let (dx, dy) = (b.actor.xz_dist_to_player, b.actor.y_dist_to_player);
    assert!(dy < -100.0 && (b.unk_1ec - 1.96 * dy / dx.hypot(dy)).abs() < 0.02 && (b.actor.velocity.y - b.unk_1ec).abs() < 0.02, "{} {}", b.unk_1ec, b.actor.velocity.y);
    assert!(!sfx_since(&w, from, en_ny::NA_SE_EN_NYU_MOVE - SFX_FLAG));
    // Turned to stone, it sinks (gravity -0.4), and lands with no thud.
    ny_mut(&mut w, h).stone_timer = 0;
    hold(&mut w, 2, link);
    assert_eq!(ny(&w, h).actor.gravity, -0.4);
    until(&mut w, 100, link, |w| ny(w, h).action == Action::Func80ABD11C);
    assert!(!sfx_since(&w, from, NA_SE_EN_DODO_M_GND));
}

#[test]
fn only_the_stone_can_be_hurt() {
    let Some(a) = assets() else { return };
    let (room, at) = DRY;
    let far = at + Vec3::Z * 400.0;
    // Metal: the Master Sword (bit 9: 2, 0xF) only stops it.
    let (mut w, h) = one(&a, room, at, far, 0);
    hit(&mut w, h, 9, at);
    hold(&mut w, 1, far);
    assert_eq!((ny(&w, h).actor.col_chk_info.health, ny(&w, h).stone_timer, ny(&w, h).action), (2, 0, Action::Move));
    hold(&mut w, 1, far);
    assert_eq!(ny(&w, h).action, Action::TurnToStone);
    // Stone: by the table. Nuts, the stick, the slingshot, the boomerang, the Kokiri Sword (its slash,
    // spin and jump), ice and light magic: nothing but its rest over; the rest kill it.
    for bit in 0..32 {
        let (mut w, h) = one(&a, room, at, far, 0);
        stone(&mut w, h);
        hit(&mut w, h, bit, at);
        hold(&mut w, 1, far);
        let b = ny(&w, h);
        let kills = matches!(bit, 3 | 5 | 6 | 7 | 9..=14 | 17 | 23 | 24 | 26 | 27);
        assert_eq!((b.update == Update::Death, b.actor.col_chk_info.health == 0, b.stone_timer), (kills, kills, 0), "bit {bit}");
        assert_eq!((b.unk_1ca, b.unk_1d0), (if matches!(bit, 11 | 17) { 4 } else { 0 }, bit == 14), "bit {bit}");
        assert_eq!(b.actor.flags & ACTOR_FLAG_ATTENTION_ENABLED == 0, kills);
    }
}

#[test]
fn it_bursts_into_eight_rocks() {
    let Some(a) = assets() else { return };
    // The wind arrow (14) out of water: small arrows. Din's Fire (17) under it: bubbles, and flames.
    for ((room, at), bit, frames) in [(DRY, 14, 0x10), (WET, 17, 0x1F)] {
        let far = at + Vec3::Z * 300.0;
        let (mut w, h) = one(&a, room, at, far, 0);
        ny_mut(&mut w, h).actor.world_pos.y = at.y + 12.0;
        stone(&mut w, h);
        hold(&mut w, 3, far);
        let (from, items) = (sfx_len(&w), drops(&w).iter().filter(|&&d| d == ITEM00_ARROWS_SMALL).count());
        hit(&mut w, h, bit, at);
        hold(&mut w, 1, far);
        let b = ny(&w, h);
        assert_eq!((b.update, b.action, b.timer, b.actor.shape_shadow_alpha), (Update::Death, Action::SetupDie, 0, 0));
        assert!(b.unk_1f8[..8].iter().all(|p| (*p - b.actor.world_pos).abs().max_element() <= 10.0));
        // EnNy_DrawDeathEffect: eight of the stone's list.
        let (opa, xlu) = drawn(&w, h);
        assert!(opa.len() == 8 && opa.iter().all(|m| m.contains(en_ny::BAKE_DEATH_ROCK)) && xlu.is_empty(), "{opa:?}");
        // Two frames on (EnNy_SetupDie) they're thrown, 4 to 8 up, and the drop's out.
        until(&mut w, 12, far, |w| ny(w, h).action == Action::Die);
        let b = ny(&w, h);
        assert!(b.timer == 0 && b.unk_1f8[8..].iter().all(|v| (4.0..=8.0).contains(&v.y) && v.x.abs() <= 5.0 && v.z.abs() <= 5.0));
        assert!(sfx_since(&w, from, en_ny::NA_SE_EN_NYU_DEAD));
        assert_eq!((effects(&w, EFFECT_SS_DT_BUBBLE) > 0, effects(&w, EFFECT_SS_BUBBLE) > 0), (bit == 17, bit == 17));
        // Dying burnt (unk_1CA from 4): a flame for 2 and 0 (3 - 1, 1 - 1).
        assert_eq!(effects(&w, EFFECT_SS_EN_FIRE) > 0, bit == 17);
        if bit == 14 {
            assert_eq!(drops(&w).iter().filter(|&&d| d == ITEM00_ARROWS_SMALL).count(), items + 1);
        }
        let places = b.unk_1f8;
        hold(&mut w, 1, far);
        assert_eq!(ny(&w, h).unk_1f8[0], places[0] + places[8]);
        assert_eq!(until(&mut w, 40, far, |w| gone(w, h)), frames - 1);
    }
}

#[test]
fn the_dummy_is_a_stone_that_does_nothing() {
    let Some(a) = assets() else { return };
    let (room, at) = DRY;
    let link = at + Vec3::Z * 60.0;
    let (mut w, h) = one(&a, room, at + Vec3::Y * 12.0, link, 1);
    let b = ny(&w, h);
    assert_eq!((b.update, b.unk_1d4, b.unk_1d8, b.unk_1e0), (Update::Unused, 0xFF, 0, 0.25));
    assert_eq!((b.actor.col_chk_info.mass, b.collider.base.col_type), (MASS_IMMOVABLE, COL_MATERIAL_METAL));
    let (health, x, z) = (w.save.health, b.actor.world_pos.x, b.actor.world_pos.z);
    hit(&mut w, h, 9, at);
    hold(&mut w, 30, link);
    let b = ny(&w, h);
    assert_eq!((b.actor.col_chk_info.health, b.actor.world_pos.x, b.actor.world_pos.z, w.save.health), (2, x, z, health));
    assert!(drawn(&w, h).0.is_empty());
}
