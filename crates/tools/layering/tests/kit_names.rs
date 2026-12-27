//! The original's own places, entrances and story in the kit (docs/adr/0109): it has none in the
//! end. The kit began as copies of the port's code, so `crates/kit/names-left.txt` lists how many
//! each file still has. A count that goes up fails; so does one that goes down until the list says
//! so, so it only gets shorter. `KIT_NAMES=write cargo test -p layering --test kit_names` rewrites it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What a name of the original's starts with.
const STARTS: &[&str] = &["SCENE_", "ENTR_", "EVENTCHKINF_", "ITEMGETINF_", "INFTABLE_", "EVENTINF_"];
/// The ones that are only the framework's: a scene's camera, its layers, how many flags it has.
const FRAMEWORK: &[&str] = &["SCENE_CAM_", "SCENE_LAYER_", "SCENE_FLAGS_", "SCENE_CMD_"];

fn kit() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap().join("kit")
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The original's names in `text`'s code (not its comments).
fn names(text: &str) -> usize {
    let code = text.lines().map(|l| l.split("//").next().unwrap_or(""));
    code.flat_map(|l| l.split(|c: char| !c.is_ascii_alphanumeric() && c != '_'))
        .filter(|w| STARTS.iter().any(|s| w.len() > s.len() && w.starts_with(s)) && !FRAMEWORK.iter().any(|f| w.starts_with(f)))
        .count()
}

#[test]
fn the_originals_names_only_get_fewer() {
    let kit = kit();
    let mut files = Vec::new();
    sources(&kit, &mut files);
    let found: BTreeMap<String, usize> =
        files.iter().map(|f| (f.strip_prefix(&kit).unwrap().to_string_lossy().replace('\\', "/"), names(&std::fs::read_to_string(f).unwrap()))).filter(|(_, n)| *n > 0).collect();
    let list = kit.join("names-left.txt");
    if std::env::var("KIT_NAMES").is_ok_and(|v| v == "write") {
        std::fs::write(&list, found.iter().map(|(f, n)| format!("{n} {f}\n")).collect::<String>()).unwrap();
        return;
    }
    let text = std::fs::read_to_string(&list).unwrap();
    let left: BTreeMap<String, usize> = text.lines().filter_map(|l| l.split_once(' ')).map(|(n, f)| (f.to_string(), n.parse().unwrap())).collect();
    for (f, n) in &found {
        let was = left.get(f).copied().unwrap_or(0);
        assert!(*n <= was, "{f} names {n} of the original's places, entrances and story flags; it had {was}. The kit names none: make it a setting");
    }
    assert_eq!(found, left, "fewer than crates/kit/names-left.txt says: rewrite it (KIT_NAMES=write)");
}

#[test]
fn names_are_told_from_the_frameworks() {
    assert_eq!(names("if play.scene_id == SCENE_GRAVEYARD && x { SCENE_CAM_TYPE_FIXED } // SCENE_KAKARIKO\n\"ENTR_LINKS_HOUSE_0\" // ENTR_X"), 2);
}
