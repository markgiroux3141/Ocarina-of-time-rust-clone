//! Every kind of thing has a picture for the editor, but those there's nothing to see of. Skipped
//! without a current pack (`OOT_DATA_DIR`).

mod common;

use common::{Folder, no_pack};

#[test]
fn everything_that_can_be_seen_has_a_picture() {
    if no_pack() {
        return;
    }
    let f = Folder::new("looks");
    let looks = kit_app::looks::make(&f.0, None, |_, _| {}).unwrap();
    // Dark doorways that show only near Link, spots, sounds, light, soil that's drawn by the ground it's in,
    // what draws what its settings name, and a storm and gusts,
    // which are only weather: gusts begin at rest.
    let unseen = ["passages/", "spots/", "sounds/", "exits/box", "ground/", "scripted/", "lights/", "air/storm", "air/gusts"];
    let nothing: Vec<String> = looks.made.iter().filter(|m| !unseen.iter().any(|u| m.key.prefab.starts_with(u))).filter_map(|m| Some(format!("{}: {}", m.key.prefab, m.nothing.as_ref()?))).collect();
    assert_eq!(nothing, [""; 0]);
}
