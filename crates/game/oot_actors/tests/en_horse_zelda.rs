//! `En_Horse_Zelda` and `En_Horse_Ganon` against the C (`z_en_horse_zelda.c`, `z_en_horse_ganon.c`):
//! on the spot as they're spawned, and the way round Hyrule Field nothing starts.

mod common;

use common::*;
use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::en_horse_ganon::ACTOR_EN_HORSE_GANON;
use oot_actors::en_horse_zelda::{ACTOR_EN_HORSE_ZELDA, EnHorseCourse};
use oot_game::play::{PlayState, scripted_input};
use oot_game::save::SaveContext;

fn field() -> Option<PlayState> {
    let a = oot_actors::game_assets(oot_game::pack::GamePack::open_default().ok()?).expect("the pack's tables");
    let e = a.scenes.entrance_index("ENTR_HYRULE_FIELD_0").expect("entrance");
    let save = SaveContext::new(e, true, oot_game::env::clock_time(12, 0) as u16);
    let audio = oot_game::audio::GameAudio::boot_logged(a.audio.clone(), a.audio_tables.clone(), true);
    Some(PlayState::play_init_with(a, data().unwrap(), rules().unwrap(), save, audio).expect("Play_Init"))
}

#[test]
fn on_the_spot_then_round_the_field() {
    let Some(mut w) = field() else { return };
    let step = |w: &mut PlayState, n: usize| (0..n).for_each(|_| w.tick_with(scripted_input(PadState::default(), PadState::default())));
    // sHorseFieldPositions[9] and D_80A69248[12]: the same ground, in the west of the field.
    let at = Vec3::new(-1907.0, 200.0, 2978.0);
    for (id, object) in [(ACTOR_EN_HORSE_ZELDA, "object_horse_zelda"), (ACTOR_EN_HORSE_GANON, "object_horse_ganon")] {
        let object = w.assets.as_ref().unwrap().scenes.object_id(object).expect("the object");
        if w.object_ctx.get_index(object).is_none() {
            w.object_ctx.spawn(object);
        }
        step(&mut w, 3);
        let h = w.actor_spawn(id, at, [0, -0x4000, 0], 0).expect("spawned");
        step(&mut w, 40);
        let e = w.actors.downcast::<EnHorseCourse>(h).expect("a horse");
        // Galloping on the spot, down on the ground (gravity -3.5), the head's collider on its limb.
        assert_eq!((e.action, e.actor.speed_xz, e.actor.scale.x), (0, 0.0, 0.0115));
        assert_eq!((e.actor.world_pos.x, e.actor.world_pos.z), (at.x, at.z));
        assert!(e.actor.world_pos.y < 100.0, "{}", e.actor.world_pos.y);
        // Action 1: Zelda's turns but her update takes its speed away; Ganondorf's gets to 7, half a
        // unit a frame, and turns 300 a frame at most (from yaw -0x4000: both first places are the other side).
        w.actors.downcast_mut::<EnHorseCourse>(h).unwrap().action = 1;
        step(&mut w, 1);
        let e = w.actors.downcast::<EnHorseCourse>(h).unwrap();
        assert_eq!(e.actor.world_rot.y, -0x4000 + 300);
        assert_eq!(e.actor.speed_xz, if id == ACTOR_EN_HORSE_GANON { 0.5 } else { 0.0 });
        step(&mut w, 60);
        let e = w.actors.downcast::<EnHorseCourse>(h).unwrap();
        let moved = (e.actor.world_pos - at) * Vec3::new(1.0, 0.0, 1.0);
        if id == ACTOR_EN_HORSE_GANON {
            assert!((6.5..=7.0).contains(&e.actor.speed_xz), "{}", e.actor.speed_xz);
            // func_80A68AC4's gallop loops, so it never ends for func_80A68B20 to pick a pace.
            assert_eq!(e.animation_index, 0);
            assert!(moved.length() > 200.0, "{moved}");
        } else {
            assert_eq!(moved, Vec3::ZERO);
        }
        w.actors.actor_mut(h).unwrap().kill();
        step(&mut w, 2);
    }
}
