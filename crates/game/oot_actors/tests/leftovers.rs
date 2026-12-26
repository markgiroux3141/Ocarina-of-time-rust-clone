//! Pieces that waited for something else to be ported: a void out's damage, the doors a small key
//! opens, a bush ridden through, the weather kept through an exit, the snow, Ganondorf's flames,
//! the footprints on a hot floor, the HUD as a scene ends. Expected values come from the C, worked
//! out in the comments.

mod common;

use std::sync::Arc;

use common::*;
use eng_collision::bgcheck::CollisionContext;
use eng_input::pad::{BTN_A, PadState};
use glam::{Mat4, Vec3};
use oot_actors::PlayExt;
use oot_actors::en_door::{self, EnDoor};
use oot_actors::en_wood02::{ACTOR_EN_WOOD02, EnWood02};
use oot_actors::player::{Action, PLAYER_DOORTYPE_HANDLE};
use oot_game::actor_ctx::{ActorHandle, ActorImpl};
use oot_game::env::*;
use oot_game::play::{DrawOut, PlayState, ViewInfo, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn enter(a: &Arc<GameAssets>, entrance: &str, adult: bool, setup: impl Fn(&mut SaveContext)) -> PlayState {
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, adult, clock_time(10, 0) as u16);
    setup(&mut save);
    let mut w = oot_actors::play_entrance(a.clone(), data().unwrap(), rules().unwrap(), save).expect("Play_Init");
    w.audio.log = Some(Default::default());
    w
}

fn idle(w: &mut PlayState, n: usize) {
    for _ in 0..n {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
}

fn press_a(w: &mut PlayState) {
    w.tick_with(scripted_input(PadState::default(), PadState { button: BTN_A, ..Default::default() }));
}

fn all<T: 'static + ActorImpl>(w: &PlayState) -> Vec<ActorHandle> {
    w.actors.all().into_iter().filter(|&h| w.actors.downcast::<T>(h).is_some()).collect()
}

fn heard(w: &PlayState, id: u16) -> bool {
    w.audio.log.as_ref().unwrap().sfx.iter().any(|&(_, s, _)| s == id)
}

/// What the last frame draws translucent.
fn xlu(w: &PlayState) -> Vec<eng_gfx::DrawCmd> {
    let f = w.current_frame();
    let mut out = DrawOut::default();
    w.draw(&f, &ViewInfo::new(f.view.eye, Mat4::IDENTITY), &mut out);
    out.xlu
}

#[test]
fn a_void_out_costs_a_heart() {
    let Some(a) = assets() else { return };
    // Player_Init with respawnFlag 1 (RESPAWN_MODE_DOWN, Play_TriggerVoidOut): unk_A86 = -2.
    let mut w = enter(&a, "ENTR_DEKU_TREE_0", false, |s| {
        s.respawn_flag = 1;
        s.respawn[0].entrance_index = s.entrance_index;
        s.respawn[0].room_index = 0;
        s.respawn[0].player_params = 0xDFF;
        s.respawn[0].pos = Vec3::new(0.0, 0.0, 400.0);
    });
    assert_eq!((w.player().unk_A86, w.save.health), (-2, 0x30));
    // Player_UpdateCommon: -1, then 1 with NA_SE_OC_REVENGE (0x5806); func_808382DC takes 16 health
    // once Link can be hurt.
    let mut seen = Vec::new();
    while !heard(&w, 0x5806) && seen.len() < 60 {
        seen.push(w.player().unk_A86);
        idle(&mut w, 1);
    }
    seen.dedup();
    assert_eq!(seen, [-2, -1]);
    idle(&mut w, 40);
    assert_eq!((w.player().unk_A86, w.save.health), (0, 0x20));
}

#[test]
fn a_locked_en_door_takes_a_small_key() {
    let Some(a) = assets() else { return };
    // The Bottom of the Well's transition 2: params 0x9B (DOOR_LOCKED, switch 0x1B) at (1140, 0, -1420).
    let mut w = enter(&a, "ENTR_BOTTOM_OF_THE_WELL_0", false, |_| {});
    idle(&mut w, 30);
    let at = Vec3::new(1140.0, 0.0, -1420.0);
    let find = |w: &PlayState| all::<EnDoor>(w).into_iter().find(|&h| w.actors.actor(h).unwrap().world_pos.distance(at) < 1.0);
    for room in 0..8 {
        if find(&w).is_some() {
            break;
        }
        w.room_request(room);
        idle(&mut w, 1);
        w.room_change_done();
        idle(&mut w, 1);
    }
    let h = find(&w).expect("the locked door");
    let door = w.actors.actor(h).unwrap().clone();
    assert_eq!(w.actors.downcast::<EnDoor>(h).unwrap().door_type(), en_door::DOOR_LOCKED);
    // 30 in front of it (its +z), facing it.
    let out = Vec3::new(eng_math::sin_s(door.shape_rot.y), 0.0, eng_math::cos_s(door.shape_rot.y));
    let stand = |w: &mut PlayState, keys: i8| {
        let m = w.save.map_index as usize;
        w.save.inventory.dungeon_keys[m] = keys;
        w.place_player(door.world_pos + out * 30.0, door.shape_rot.y.wrapping_add(-0x8000));
        idle(w, 1);
    };
    // EnDoor_Idle with no key: naviTextId -0x203, no door offered.
    stand(&mut w, 0);
    assert_eq!((w.player().door_type, w.player().navi_text_id), (0, -0x203));
    // With one: PLAYER_DOORTYPE_HANDLE, doorTimer 10; opened, the key's spent and the flag set.
    stand(&mut w, 1);
    assert_eq!((w.player().door_type, w.player().door_timer), (PLAYER_DOORTYPE_HANDLE, 10));
    press_a(&mut w);
    idle(&mut w, 1);
    assert!(w.flags.get_switch(0x1B));
    assert_eq!(w.save.inventory.dungeon_keys[w.save.map_index as usize], 0);
}

#[test]
fn a_bush_rustles_when_ridden_through() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_HYRULE_FIELD_0", true, |_| {});
    idle(&mut w, 30);
    let pos = w.player().actor.world_pos;
    // WOOD_BUSH_GREEN_SMALL (0xB), no drop table (0xFF), 50 from Link.
    let bush = w.actor_spawn(ACTOR_EN_WOOD02, pos + Vec3::Z * 50.0, [0; 3], 0xFF0Bu16 as i16).unwrap();
    let mount = w.spawn_target(pos + Vec3::X * 400.0);
    idle(&mut w, 2);
    let sway = |w: &PlayState| w.actors.downcast::<EnWood02>(bush).unwrap().unk_14c;
    // EnWood02_Update: on foot Link has to be within 20.
    assert_eq!(sway(&w), -1);
    // Riding, within 60 with the ride moving: unk_14C -0x15, NA_SE_EV_TREE_SWING.
    let step = |w: &mut PlayState, speed: f32| {
        w.actors.get_mut(mount).unwrap().base_mut().speed_xz = speed;
        w.player_mut().ride_actor = Some(mount);
        w.player_mut().actor.parent = Some(mount);
        w.player_mut().state1 |= oot_actors::player::STATE1_29;
        idle(w, 1);
    };
    step(&mut w, 0.0);
    assert_eq!(sway(&w), -1);
    step(&mut w, 5.0);
    assert!(sway(&w) < -1, "{}", sway(&w));
}

#[test]
fn the_weather_is_kept_through_an_exit() {
    let Some(a) = assets() else { return };
    let weather = |retain: bool, mode: u8, entrance: &str| {
        let e = a.scenes.entrance_index(entrance).unwrap();
        let mut save = SaveContext::new(e, true, clock_time(10, 0) as u16);
        save.retain_weather_mode = retain;
        let audio = oot_game::audio::GameAudio::boot(a.audio.clone(), a.audio_tables.clone());
        PlayState::play_init_in_weather(a.clone(), data().unwrap(), rules().unwrap(), save, audio, mode).unwrap()
    };
    // Environment_Init: lightConfig, the sky's config 1, the rain at full (max, cur) and the snow.
    let read = |w: &PlayState| {
        let e = &w.env_ctx;
        let p = |i: usize| e.precipitation[i];
        (e.light_config, e.change_light_next_config, e.skybox_config, p(PRECIP_RAIN_MAX), p(PRECIP_RAIN_CUR), p(PRECIP_SNOW_MAX), p(PRECIP_SNOW_CUR))
    };
    for (mode, want) in [
        (WEATHER_MODE_CLOUDY_CONFIG3, (3, 3, 1, 0, 0, 0, 0)),
        (WEATHER_MODE_CLOUDY_CONFIG2, (2, 2, 1, 0, 0, 0, 0)),
        (WEATHER_MODE_SNOW, (2, 2, 1, 0, 0, 64, 64)),
        (WEATHER_MODE_RAIN, (2, 2, 1, 20, 20, 0, 0)),
        (WEATHER_MODE_HEAVY_RAIN, (4, 4, 1, 30, 30, 0, 0)),
    ] {
        let w = weather(true, mode, "ENTR_HYRULE_FIELD_0");
        assert_eq!(read(&w), want, "weather mode {mode}");
        assert_eq!((w.env_statics.weather_mode, w.save.retain_weather_mode), (mode, false));
    }
    // Not kept (a warp, a void out): clear.
    let w = weather(false, WEATHER_MODE_HEAVY_RAIN, "ENTR_HYRULE_FIELD_0");
    assert_eq!((w.env_ctx.light_config, w.env_ctx.precipitation, w.env_statics.weather_mode), (0, [0; 5], WEATHER_MODE_CLEAR));
}

#[test]
fn the_snow_falls_where_the_weather_says() {
    let Some(a) = assets() else { return };
    // Adult Zora's Domain (layer 2) has the Object_Kankyo of params 3.
    let mut w = enter(&a, "ENTR_ZORAS_DOMAIN_0", true, |_| {});
    let flakes = |w: &PlayState| xlu(w).iter().filter(|c| c.mesh.name.ends_with(oot_actors::object_kankyo::BAKE_SNOW)).count();
    w.env_ctx.precipitation[PRECIP_SNOW_MAX] = 64;
    w.env_ctx.precipitation[PRECIP_SNOW_CUR] = 0;
    // ObjectKankyo_DrawSnow: two more flakes every 16 frames, up to PRECIP_SNOW_MAX.
    for _ in 0..64 {
        idle(&mut w, 1);
        w.env_ctx.precipitation[PRECIP_SNOW_MAX] = 64;
    }
    assert_eq!((w.env_ctx.precipitation[PRECIP_SNOW_CUR], flakes(&w)), (8, 8));
}

#[test]
fn ganondorf_rides_between_flames() {
    let Some(a) = assets() else { return };
    // The cutscene map's layer 5 (cutscene index 0xFFF1): En_Viewer type 5.
    let mut w = enter(&a, "ENTR_CUTSCENE_MAP_0", false, |s| s.cutscene_index = 0xFFF1);
    assert_eq!(w.save.scene_layer, 5);
    // EnViewer_DrawFireEffects: twenty flames (EN_VIEWER's fireEffects), each frame he's drawn.
    let most = (0..200)
        .map(|_| {
            idle(&mut w, 1);
            xlu(&w).iter().filter(|c| c.mesh.name.ends_with(oot_actors::en_viewer::FIRE_BAKE)).count()
        })
        .max();
    assert_eq!(most, Some(20));
}

#[test]
fn feet_leave_flames_on_a_hot_floor() {
    let Some(d) = data() else { return };
    // The course's slope as FLOOR_TYPE_2 (surface data[0] bits 13 to 17).
    let run_on = |floor_type: u32, not_hot: bool| {
        let mut c = oot_game::course::build();
        for s in &mut c.collision.surface_types {
            s.data[0] = s.data[0] & !(0x1F << 13) | floor_type << 13;
            if not_hot {
                s.data[1] |= 0x0800_0000;
            }
        }
        let mut w = new_world(d.clone(), CollisionContext::new(c.collision), true, Vec3::new(-700.0, 80.0, -300.0), 0x4000);
        run(&mut w, &repeat(stick(0, 0), 20));
        let feet: Vec<Vec3> = w.player().legs.unwrap().iter().filter(|l| l.adjusted).map(|l| Vec3::new(l.ankle.x, l.floor, l.ankle.z)).collect();
        let fires: Vec<_> = w.effect_ss.table.iter().filter(|e| e.life >= 0 && e.ty == oot_game::effect::EFFECT_SS_G_FIRE).cloned().collect();
        (feet, fires)
    };
    let (feet, fires) = run_on(2, false);
    assert!(!feet.is_empty() && !fires.is_empty());
    // At footprintPos (3 below the ankle), its y the floor's plus D_80126068's 5 (sp80); scale 200,
    // 50 a frame along the textures.
    for f in &feet {
        assert!(fires.iter().any(|e| (e.pos.y - f.y).abs() < 1e-3 && e.pos.distance(*f) < 4.0), "{f} {:?}", fires.iter().map(|e| e.pos).collect::<Vec<_>>());
    }
    assert!(fires.iter().all(|e| e.regs[1] == 200 && e.regs[2] == 50 && e.life <= 8));
    // Not on a plain floor, nor where func_80042108 is set.
    assert!(run_on(0, false).1.is_empty());
    assert!(run_on(2, true).1.is_empty());
}

#[test]
fn stepping_back_link_draws_his_sword() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_DEKU_TREE_0", false, |s| {
        s.inventory.equipment |= 1;
        s.equip_from_pause_menu(oot_game::item::EQUIP_TYPE_SWORD, 1);
    });
    idle(&mut w, 60);
    assert_ne!(w.player().held_item_ap, w.data.items.ap("SWORD_KOKIRI"));
    // PLAYER_CSACTION_50: gPlayerAnim_clink_demo_koutai, the sword in hand on frame 10, then
    // gPlayerAnim_clink_demo_koutai_wait.
    assert!(w.player_set_cs_action(None, 50));
    let mut drawn_at = None;
    for n in 0..120 {
        idle(&mut w, 1);
        if drawn_at.is_none() && w.player().held_item_ap == w.data.items.ap("SWORD_KOKIRI") {
            drawn_at = Some((n, w.player().skel.cur_frame));
        }
    }
    let (_, frame) = drawn_at.expect("the sword never drawn");
    assert!((10.0..=11.0).contains(&frame), "{frame}");
    assert_eq!(w.data.anim_name(w.player().skel.animation), "clink_demo_koutai_wait");
    assert_eq!(w.player().action, Action::Cutscene);
}

#[test]
fn the_hud_fades_as_a_scene_ends() {
    let Some(a) = assets() else { return };
    let mut w = enter(&a, "ENTR_KAKARIKO_CENTER_GUEST_HOUSE_0", false, |_| {});
    idle(&mut w, 60);
    assert_eq!(w.interface_ctx.health_alpha, 255);
    // Play_Update's TRANS_MODE_SETUP: Interface_ChangeHudVisibilityMode(HUD_VISIBILITY_NOTHING).
    w.transition.next_entrance_index = a.scenes.entrance_index("ENTR_KAKARIKO_VILLAGE_6").unwrap();
    w.transition.trigger = oot_game::transition::TRANS_TRIGGER_START;
    let changes = w.scene_changes;
    let mut last = 255;
    while w.scene_changes == changes {
        idle(&mut w, 1);
        if w.scene_changes == changes {
            assert!(w.interface_ctx.health_alpha <= last);
            last = w.interface_ctx.health_alpha;
        }
    }
    assert!(last < 100, "{last}");
}
