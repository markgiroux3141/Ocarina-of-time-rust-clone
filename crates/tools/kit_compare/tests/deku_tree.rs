//! The moving parts of the original's Deku Tree where they are: the port's own, and the kit's in the
//! place `kit_convert` makes of it, its switches' numbers conditions. Skipped without a current pack
//! (`OOT_DATA_DIR`).

use glam::Vec3;
use kit_compare::things::Pair;
use kit_compare::{Covered, Ground, Start, pads};
use serde_json::Value;

const START: Start = Start { child: true, all_items: true, at: None, target: None, items: None, hour: 12, strength: None };

/// What `kit_convert` calls an actor, compared where it stands.
fn part(actor: &'static str, id: &'static str, prefab: &'static str) -> Pair {
    Pair::new(actor, 0, id, prefab, Value::Null, [0.0; 3])
}

/// Link at `at`, turned by `yaw`, in `room` with nothing in it but `parts`, does `pad`. The switches
/// aren't compared: the port's are off again once what they work is back, the kit's as it starts back,
/// with the rumble of it.
fn deku_tree(at: [f32; 3], yaw: i16, room: u8, parts: Vec<Pair>, start: Start, pad: &str) -> Option<Covered> {
    let pack = kit_compare::current_pack()?;
    let mut ground = Ground::original(&pack, "ydan", 0, (Vec3::from(at), yaw), room, parts).unwrap();
    // The water is placed 5 higher in the port, and comes down as it starts.
    ground.but = vec![kit_compare::TICKING, "Obj_Switch", ".shape_feet_pos", ".focus_pos", "quakes and rumble"];
    let (c, d) = kit_compare::run(&pack, &ground, start, &pads::parse(pad)).unwrap();
    assert!(d.is_none(), "{pad}: {}", d.unwrap());
    Some(c)
}

#[test]
fn a_switch_brings_platforms_up_for_a_while() {
    let parts = || vec![part("Bg_Ydan_Hasi", "platforms_2", "platforms/rising"), part("Obj_Switch", "switch_4", "switches/floor")];
    let on = |pad| deku_tree([-739.0, 800.0, -80.0], i16::MIN, 10, parts(), START, pad).map(|c| c.facts["ground.switch_4.on"]);
    if let (Some(during), Some(after)) = (on("n10,u9,n150"), on("n10,u9,n150,d25,n400")) {
        assert_eq!((during, after), (1, 0));
    }
}

#[test]
fn a_switch_under_water_lets_it_sink_for_a_while() {
    let parts = || {
        vec![
            part("Bg_Ydan_Hasi", "platform_2", "platforms/floating"),
            part("Bg_Ydan_Hasi", "water", "water/sinking"),
            part("Bg_Ydan_Maruta", "log", "traps/spiked_log"),
            part("Obj_Switch", "switch_3", "switches/floor"),
        ]
    };
    // On the platform, off it, and back up with the water.
    let on = |pad| deku_tree([-835.0, -1010.0, 1264.0], i16::MIN, 5, parts(), START, pad).map(|c| c.facts["ground.switch_3.on"]);
    if let (Some(during), Some(after)) = (on("n60,u40"), on("n60,u40,n800")) {
        assert_eq!((during, after), (1, 0));
    }
    deku_tree([-835.0, -850.0, 1050.0], 0, 5, parts(), START, "n600");
}

/// Switch 2 lights a torch, and burns the web it stands behind.
#[test]
fn a_switch_lights_a_torch_and_burns_a_web() {
    let parts = vec![
        part("Obj_Switch", "switch", "switches/floor"),
        part("Obj_Syokudai", "torch_5", "torches/golden"),
        part("Obj_Syokudai", "torch", "torches/wooden"),
        part("Bg_Ydan_Sp", "web_3", "webs/wall"),
        part("Bg_Ydan_Sp", "web_4", "webs/floor"),
    ];
    if let Some(c) = deku_tree([-150.0, -800.0, -289.0], i16::MIN, 3, parts, START, "n300") {
        assert_eq!(c.facts.get("ground.web_3.gone"), Some(&1), "{:?}", c.facts);
    }
}

/// Pushed off its ledge, the block stays down there, and Link can pull at it as he likes.
#[test]
fn a_block_stays_where_it_was_pushed_down_to() {
    let block = || vec![part("Obj_Makeoshihiki", "block", "blocks/small")];
    let on = |pad| deku_tree([-680.0, -820.0, -290.0], 0x4000, 3, block(), START, pad).map(|c| c.facts.get("ground.block.settled").copied().unwrap_or(0));
    if let (Some(before), Some(after)) = (on("n5,u20,n5,a1,ua200,n20"), on("n5,u20,n5,a1,ua600,n60,u40,n5,a1,ua60,da60,n40")) {
        assert_eq!((before, after), (0, 1));
    }
}
