//! Slippery slopes (`FLOOR_EFFECT_1`): `Player_HandleSlopes` and `Player_Action_SlideOnSlope`, on
//! Death Mountain Trail's bank under Goron City.
//!
//! Expected values are worked out from the C in the comments.

mod common;

use std::sync::Arc;

use eng_input::pad::PadState;
use glam::Vec3;
use oot_actors::PlayExt;
use oot_actors::player::Action;
use oot_game::cutscene::CS_STATE_IDLE;
use oot_game::play::{PlayState, scripted_input};
use oot_game::play_scene::GameAssets;
use oot_game::save::SaveContext;
use oot_game::surface::SurfaceType;

fn assets() -> Option<Arc<GameAssets>> {
    let pack = oot_game::pack::GamePack::open_default().ok()?;
    Some(oot_actors::game_assets(pack).expect("the pack's tables"))
}

fn enter(entrance: &str) -> Option<PlayState> {
    let a = assets()?;
    let e = a.scenes.entrance_index(entrance).expect("entrance");
    let mut save = SaveContext::new(e, false, oot_game::env::clock_time(10, 0) as u16);
    common::after_sarias_greeting(&mut save);
    Some(oot_actors::play_entrance(a, common::data()?, common::rules()?, save).expect("Play_Init"))
}

fn player_at(w: &PlayState) -> (Vec3, Action, f32) {
    let p = w.player();
    (p.actor.world_pos, p.action, p.linear_velocity)
}

#[test]
fn a_steep_bank_slides_link_down_and_lets_him_go_at_its_foot() {
    let Some(mut w) = enter("ENTR_DEATH_MOUNTAIN_TRAIL_0") else { return };
    // The trail's first visit shows the way up: until Link is free.
    for f in 0..2000 {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
        if f > 60 && w.cs_ctx.state == CS_STATE_IDLE && w.player().cs_mode == 0 {
            break;
        }
    }
    let at = Vec3::new(-2460.0, 873.3, 1740.0);
    let (_, poly) = w.col.entity_raycast_down(at + Vec3::Y * 50.0);
    let poly = poly.expect("the bank");
    let n = w.col.poly_normal(poly);
    assert_eq!(w.col.floor_effect(poly), 1);
    // Player_GetSlopeDirection: Math_Atan2S(normal.z, normal.x).
    let down = eng_math::atan2_s(n.z, n.x);
    for up in [false, true] {
        w.place_player(at, if up { down.wrapping_add(i16::MIN) } else { down });
        let (mut slid, mut fastest, mut ended) = (0, 0.0f32, None);
        let mut lowest = at.y;
        for f in 0..200 {
            w.tick_with(scripted_input(PadState::default(), PadState::default()));
            let (pos, action, speed) = player_at(&w);
            lowest = lowest.min(pos.y);
            if f == 0 {
                // Standing still his way counts as 0 (Math_Atan2S(0, 0)): the way down is 0x36F6,
                // within 0x3E80 of it.
                assert_eq!(action, Action::SlideOnSlope);
            }
            if action == Action::SlideOnSlope {
                if slid == 0 {
                    // facingUpSlope: the floor's pitch before him not negative.
                    assert_eq!(w.player().action_var1 != 0, up);
                }
                slid += 1;
                fastest = fastest.max(speed);
                // He turns to the way down the face he's on, or away from it, 2000 a frame.
                if slid == 8 {
                    let q = w.col.poly_normal(w.player().actor.floor_poly.unwrap());
                    let here = eng_math::atan2_s(q.z, q.x);
                    assert_eq!(w.player().actor.shape_rot.y, if up { here.wrapping_add(i16::MIN) } else { here });
                }
            } else if slid > 0 && ended.is_none() {
                ended = Some((f, action));
            }
        }
        // At most 10, and down the bank, off which he falls or stands up.
        assert_eq!(fastest, 10.0, "up {up}: slid {slid}");
        assert!(lowest < at.y - 100.0, "{lowest}");
        assert!(ended.is_some(), "up {up}: still sliding at {:?}", player_at(&w));
    }
}

#[test]
fn going_up_or_across_a_slippery_slope_pushes_link_down_it() {
    let Some(mut w) = enter("ENTR_WATER_TEMPLE_0") else { return };
    // The way down is +x (0x4000): past 0x3E80 from standing still's 0.
    let at = Vec3::new(-2400.0, 420.1, 60.0);
    let (_, poly) = w.col.entity_raycast_down(at + Vec3::Y * 50.0);
    let n = w.col.poly_normal(poly.expect("the slope"));
    assert_eq!(eng_math::atan2_s(n.z, n.x), 0x4000);
    w.place_player(at, -0x4000);
    w.tick_with(scripted_input(PadState::default(), PadState::default()));
    // Math_StepToF(&pushedSpeed, (1 - normal.y) * 40, its square * 0.015), less the same update's
    // 0.5 back to 0 (in the water; 1 out of it).
    let speed = (1.0 - n.y) * 40.0;
    let p = w.player();
    assert_ne!(p.action, Action::SlideOnSlope);
    assert_eq!(p.pushed_yaw, 0x4000);
    assert!((p.pushed_speed - (speed * speed * 0.015 - 0.5)).abs() < 1e-3, "{}", p.pushed_speed);
    // The push moves him down it, and moving down it he slides.
    for _ in 0..5 {
        w.tick_with(scripted_input(PadState::default(), PadState::default()));
    }
    assert_eq!(w.player().action, Action::SlideOnSlope);
}
