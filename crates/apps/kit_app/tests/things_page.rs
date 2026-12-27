//! `docs/engine/THINGS.md` says what the kit has. To write it again: `KIT_WRITE_DOCS=1`.

#[test]
fn the_page_of_things_is_current() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/engine/THINGS.md");
    let head = "# Things to place\n\nEverything a project can place, as `kit things` prints it (written by the test\n`crates/apps/kit_app/tests/things_page.rs`; change the kit, not this page). How they're written in a place's file is\nin [PROJECT-FORMAT.md](PROJECT-FORMAT.md).\n\n";
    let page = head.to_string() + &kit_app::things_page::page(&kit_play::overlays().catalogue(), None);
    if std::env::var_os("KIT_WRITE_DOCS").is_some() {
        std::fs::write(path, &page).unwrap();
    }
    let there = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
    assert!(there == page, "docs/engine/THINGS.md is out of date: run this test with KIT_WRITE_DOCS=1");
}
