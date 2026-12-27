//! Dampé in the original's graveyard: the port's own, and the kit's in the graveyard `kit_convert`
//! makes of it, on the same pad input. Skipped without a current pack (`OOT_DATA_DIR`).

use glam::Vec3;
use kit_compare::things::{Flag, Pair};
use kit_compare::{Ground, Start, pads};
use serde_json::Value;

/// `SCENE_LAYER_CHILD_NIGHT`.
const CHILD_NIGHT: usize = 1;

/// Link at `at`, looking south, does `pad` from 19:00, compared `but` for those.
fn graveyard(at: [f32; 3], all_items: bool, but: &[&'static str], pad: &str) -> Option<kit_compare::Covered> {
    let pack = kit_compare::current_pack()?;
    // INFTABLE_D9: he's made his offer. ITEMGETINF_1C: the piece of heart is dug up.
    let dampe = Pair::new("En_Tk", 0, "dampe", "people/dampe", Value::Null, [0.0; 3]).same(Flag::Inf(0xD9), "talked").same(Flag::ItemGet(0x1C), "treasure_taken");
    let spot = Pair::new("En_It", 0, "dig_spot", "ground/dig_spot", Value::Null, [0.0; 3]);
    let mut ground = Ground::original(&pack, "spot02", CHILD_NIGHT, (Vec3::from(at), 0), 1, vec![dampe, spot]).unwrap();
    ground.but = but.to_vec();
    let start = Start { child: true, all_items, at: None, target: None, items: None, hour: 19, strength: None };
    let (c, d) = kit_compare::run(&pack, &ground, start, &pads::parse(pad)).unwrap();
    assert!(d.is_none(), "{pad}: {}", d.unwrap());
    Some(c)
}

#[test]
fn he_walks_his_round() {
    graveyard([600.0, 180.0, 0.0], true, &[], "n4000");
}

#[test]
fn he_is_talked_to_and_digs_for_nothing() {
    // He starts at (-476, 61, 434), looking north at Link.
    let read = "n40,a1,".repeat(24);
    let Some(c) = graveyard([-476.0, 61.0, 382.0], true, &[], &format!("n20,{read}n200")) else { return };
    assert_eq!((c.facts.get("ground.dampe.talked"), c.facts.get("ground.dampe.found")), (Some(&1), Some(&0)), "{:?}", c.facts);
}

#[test]
fn he_is_turned_down_and_cant_be_paid() {
    let read = "n40,a1,".repeat(8);
    // "No", then again.
    let Some(c) = graveyard([-476.0, 61.0, 382.0], true, &[], &format!("n20,{read}n10,d3,{read}n60")) else { return };
    assert_eq!(c.facts.get("ground.dampe.talked"), Some(&1));
    let c = graveyard([-476.0, 61.0, 382.0], false, &[], &format!("n20,{read}{read}n60")).unwrap();
    assert_eq!((c.facts.get("ground.dampe.talked"), c.facts.get("ground.dampe.found")), (Some(&1), None));
}

#[test]
fn he_digs_up_his_treasure() {
    // Link waits past the spot at (-473, 60, 202), on his way north: he stops within 100 of Link, on
    // it, and Link goes up to him. The prize lands behind him; in the original, anywhere around him.
    let read = "n40,a1,".repeat(17);
    let Some(c) = graveyard([-474.0, 61.0, 122.0], true, &["En_Item00", "effects"], &format!("n1400,u10,{read}n200")) else { return };
    assert_eq!((c.facts.get("ground.dampe.talked"), c.facts.get("ground.dampe.found")), (Some(&1), Some(&1)), "{:?}", c.facts);
}
