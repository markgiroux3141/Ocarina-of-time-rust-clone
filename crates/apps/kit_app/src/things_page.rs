//! What there is to place, as a page: `kit things`, and `docs/engine/THINGS.md`.

use std::fmt::Write;

use kit_project::{Asset, Board, Catalogue, Kind, Prefab, Setting};

/// The original's models, animations, shapes and sounds with `name` in their names.
pub fn find(pack: &kit_world::pack::GamePack, name: &str) -> anyhow::Result<String> {
    let (mut out, name) = (String::new(), name.to_lowercase());
    let mut list = |title: &str, all: Vec<String>| {
        let found: Vec<String> = all.into_iter().filter(|n| n.to_lowercase().contains(&name)).collect();
        if !found.is_empty() {
            writeln!(out, "{title}:\n  {}", found.join("\n  ")).unwrap();
        }
    };
    let names = |prefix: &str| -> Vec<String> { pack.assets.names(prefix).iter().map(|n| n[prefix.len()..].to_string()).collect() };
    let jointed = names("skel/");
    let still = names("mesh/").into_iter().filter(|n| !jointed.contains(n)).collect();
    list("Models that can be animated", jointed);
    list("Models", still);
    // Link's own aren't for other models.
    list("Animations", names("anim/").into_iter().filter(|n| !n.contains("/gPlayerAnim_")).collect());
    // The places' ground is no use to a thing.
    list("Shapes", names("col/").into_iter().filter(|n| !n.contains("_scene/")).collect());
    list("Sounds", pack.audio_game_tables()?.sfx_names().cloned().collect());
    Ok(out)
}

/// The whole page, or only the prefabs whose name has `only` in it.
pub fn page(kinds: &Catalogue, only: Option<&str>) -> String {
    let mut out = String::new();
    let shown: Vec<&Prefab> = kinds.prefabs.iter().copied().filter(|p| only.is_none_or(|o| p.name.contains(o))).collect();
    // The ones that only look different share their settings.
    for alike in shown.chunk_by(|a, b| a.settings == b.settings && a.facts == b.facts && a.acts == b.acts) {
        prefabs(&mut out, alike);
    }
    if only.is_none() {
        for (title, names) in [("What a chest can hold", &kinds.items), ("What can be dropped", &kinds.drops), ("Mixtures, which something is dropped out of by chance", &kinds.mixes), ("What `has` can ask for", &kinds.has), ("What `wears` can ask for", &kinds.wears)] {
            let names: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
            write!(out, "## {title}\n\n{}\n\n", names.join(", ")).unwrap();
        }
        let sells: Vec<String> = kinds.sells.iter().map(|(n, price)| format!("`{n}`{}", price.map_or(String::new(), |p| format!(" ({p})")))).collect();
        write!(out, "## What a shop can sell, and its price in the original\n\n{}\n\n", sells.join(", ")).unwrap();
    }
    out.truncate(out.trim_end().len());
    out + "\n"
}

fn prefabs(out: &mut String, alike: &[&Prefab]) {
    let p = alike[0];
    let group = p.name.split('/').next().unwrap_or(p.name);
    write!(out, "## {}\n\n", if alike.len() > 1 { capital(group) } else { p.name.into() }).unwrap();
    for p in alike {
        writeln!(out, "- `{}`: {}", p.name, p.about).unwrap();
    }
    out.push('\n');
    for same in p.facts.chunk_by(|a, b| a.about == b.about) {
        match same {
            [f] => write!(out, "Its fact `{}`: {}.\n\n", f.name, f.about).unwrap(),
            [first, .., last] => write!(out, "Its facts `{}` to `{}`: {}.\n\n", first.name, last.name, first.about).unwrap(),
            [] => {}
        }
    }
    for a in p.acts.iter().filter(|a| !a.gesture) {
        write!(out, "Told to `{}`: {}.\n\n", a.name, a.about).unwrap();
    }
    let gestures: Vec<String> = p.acts.iter().filter(|a| a.gesture).map(|a| format!("`{}`, {}", a.name, a.about)).collect();
    if !gestures.is_empty() {
        write!(out, "Gestures for its lines: {}.\n\n", gestures.join("; ")).unwrap();
    }
    if p.settings.is_empty() {
        return;
    }
    out.push_str("| Setting | Takes | Left out | Means |\n|---|---|---|---|\n");
    for s in p.settings {
        let (takes, left_out) = takes(s);
        writeln!(out, "| `{}` | {takes} | {left_out} | {} |", s.name, capital(s.about)).unwrap();
    }
    out.push('\n');
}

/// What a setting's value looks like, and what it is when it's left out.
fn takes(s: &Setting) -> (String, String) {
    let (takes, left_out) = match s.kind {
        Kind::YesNo(b) => ("`true` or `false`".into(), format!("`{b}`")),
        Kind::Number(from, to, n) => (format!("a number from {from} to {to}"), n.map_or("none".into(), |n| n.to_string())),
        Kind::Choice(names) => (names.iter().map(|n| format!("`\"{n}\"`")).collect::<Vec<_>>().join(", "), format!("`\"{}\"`", names[0])),
        Kind::When => ("a condition".into(), "none".into()),
        Kind::Item => ("an item".into(), "nothing".into()),
        Kind::Drop => ("something to drop".into(), "nothing".into()),
        Kind::Loot => ("something to drop, a mixture, or `\"nothing\"`".into(), "something by chance".into()),
        Kind::Text(Board::Talk) => ("words".into(), "nothing".into()),
        Kind::Text(Board::Sign) => ("words on wood".into(), "nothing".into()),
        Kind::Talk => ("a conversation".into(), "nothing".into()),
        Kind::Path => ("one of the place's paths".into(), "none".into()),
        Kind::Spawn => ("one of the place's spawns".into(), "none".into()),
        Kind::Way => ("a place, or `place.spawn`".into(), "nowhere".into()),
        Kind::Script => ("a script".into(), "none".into()),
        Kind::Asset(Asset::Model) => ("a model of the original's".into(), "nothing to see".into()),
        Kind::Asset(Asset::Animation) => ("an animation of the original's".into(), "stands stiff".into()),
        Kind::Asset(Asset::Shape) => ("a shape of the original's".into(), "none".into()),
        Kind::Goods => ("what's sold, spot by spot".into(), "empty shelves".into()),
        Kind::Values => ("names and values of your own".into(), "none".into()),
        Kind::Color(c) => ("a colour".into(), format!("`\"{}\"`", kit_project::Color(c))),
        Kind::Size([w, h, d]) => ("`[width, height, depth]`".into(), format!("`[{w}, {h}, {d}]`")),
    };
    (takes, if s.needed { "needed".into() } else { left_out })
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
