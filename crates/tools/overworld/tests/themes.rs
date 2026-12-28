//! Every built-in theme builds the example levels, and every texture it draws with is in the
//! regions' libraries. Needs the libraries (`overworld kit-textures`, made from the git-ignored
//! extract): skipped without them.

use overworld::textures::Library;
use overworld::theme::BUILTIN;
use overworld::{build, Doc, Theme};
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

#[test]
fn every_builtin_theme_builds_the_examples_with_textures_that_exist() {
    let dirs: Vec<PathBuf> = overworld::kit::REGIONS.iter().map(|r| repo().join("out/overworld/textures").join(r)).filter(|d| d.join("textures.json").exists()).collect();
    let themed: Vec<&str> = BUILTIN.iter().copied().filter(|t| repo().join("out/overworld/textures").join(t).join("textures.json").exists()).collect();
    if themed.len() < BUILTIN.len() {
        eprintln!("skipping: only {} of {} theme libraries made (overworld kit-textures)", themed.len(), BUILTIN.len());
        return;
    }
    let lib = Library::load_all(&dirs).unwrap();
    let examples = repo().join("crates/tools/overworld/examples/sketch");
    let mut bad = vec![];
    for name in BUILTIN {
        // each theme has a region (its label, its library)
        assert!(overworld::kit::REGIONS.contains(&name), "{name}");
        for ex in ["sketch_village.json", "sketch_profiles.json", "sketch_rocks.json", "sketch_sections.json", "sketch_caves.json", "sketch_cavern.json"] {
            let mut doc: Doc = serde_json::from_str(&std::fs::read_to_string(examples.join(ex)).unwrap()).unwrap();
            doc.settings.theme = name.to_string();
            let theme = Theme::for_doc(&doc, None).unwrap();
            assert_eq!(theme.name, name);
            let lvl = build(&doc, &theme).unwrap_or_else(|e| panic!("{name} {ex}: {e}"));
            assert!(!lvl.problems.iter().any(|p| p.contains("has no ceiling")), "{name} {ex}: {:?}", lvl.problems);
            for m in &lvl.mesh.materials {
                for t in std::iter::once(theme.texture_name(m)).chain(theme.overlay_texture(m)) {
                    if lib.rgba(&t).is_none() {
                        bad.push(format!("{name} {ex}: {m} -> {t}"));
                    }
                }
            }
        }
    }
    bad.dedup();
    assert!(bad.is_empty(), "textures not in any library:\n{}", bad.join("\n"));
}

#[test]
fn every_builtin_theme_has_a_ceiling_that_tiles_both_ways() {
    let dirs: Vec<PathBuf> = overworld::kit::REGIONS.iter().map(|r| repo().join("out/overworld/textures").join(r)).filter(|d| d.join("textures.json").exists()).collect();
    if dirs.len() < overworld::kit::REGIONS.len() {
        eprintln!("skipping: the region libraries aren't all made (overworld kit-textures)");
        return;
    }
    let lib = Library::load_all(&dirs).unwrap();
    for name in BUILTIN {
        let theme = Theme::builtin(name).unwrap();
        let c = theme.ceiling.as_ref().unwrap_or_else(|| panic!("{name} has no ceiling"));
        let tex = theme.texture_name(&c.material);
        let info = lib.get(&tex);
        assert!(lib.rgba(&tex).is_some(), "{name}: {tex} isn't in any library");
        let tiles = |w: &str| w == "repeat" || w == "mirror";
        assert!(tiles(&info.wrap_u) && tiles(&info.wrap_v) && info.alpha == "opaque", "{name}: {tex} {info:?}");
    }
}

#[test]
fn every_builtin_theme_has_its_scenes_fog() {
    for name in BUILTIN {
        let theme = Theme::builtin(name).unwrap();
        let f = theme.fog.as_ref().unwrap_or_else(|| panic!("{name} has no fog"));
        let scene = overworld::kit::scene(name).and_then(|s| s.game_scene());
        assert_eq!(Some(f.scene.clone()), scene, "{name}: the fog is another scene's");
        assert!((900..1000).contains(&f.near) && f.far > 1000.0, "{name}: {f:?}");
    }
}

/// A closed room with a ledge, a rug and a pool.
fn hall(theme: &str, ledge: &str, rug: &str) -> Doc {
    serde_json::from_value(serde_json::json!({
        "name": "hall",
        "outline": {"nodes": [[-400, -500, 1], [400, -500, 1], [400, 500, 1], [-50, 500, 1], [-400, 500, 1], [-400, 250, 1]], "z": 0, "ceiling": {"kind": "closed", "height": 320}},
        "regions": [
            {"name": "ledge", "nodes": [[-400, 250, 1], [-50, 250, 1], [-50, 500, 1], [-400, 500, 1]], "z": 80, "floor": ledge},
            {"name": "rug", "nodes": [[-120, -150, 1], [120, -150, 1], [120, 100, 1], [-120, 100, 1]], "z": 0, "floor": rug},
            {"name": "pool", "nodes": [[120, 250, 1], [350, 250, 1], [350, 450, 1], [120, 450, 1]], "z": -60, "kind": "water", "surface": -15},
        ],
        "settings": {"theme": theme, "detail": "low", "edges": "hard"},
    }))
    .unwrap()
}

#[test]
fn a_rooms_floors_and_its_walls_trims_are_the_themes() {
    use overworld::carve::Looks;
    let mut doc = hall("forest_temple", "checkers", "spirit_temple:mosaic");
    let theme = Theme::for_doc(&doc, None).unwrap();
    let ws = &theme.wall_styles["wall"];
    let trim = ws.trim.clone().unwrap();
    let trimmed = theme.wall_styles[&trim.style].material.clone();
    let l = build(&doc, &theme).unwrap();
    assert_eq!(l.problems, [""; 0]);
    let made = |z: f64, m: &str| {
        let tris = l.mesh.objects.iter().flat_map(|o| o.tris.iter().zip(&o.mat).map(move |(t, &m)| (m, t.map(|v| o.verts[v][2]))));
        tris.filter(|(n, zs)| l.mesh.materials[*n] == m && zs.iter().all(|x| (x - z).abs() < 0.01)).count()
    };
    assert!(made(0.0, &theme.floor.material) > 0 && made(80.0, &theme.floors["checkers"].material) > 0 && made(0.0, &theme.floors["spirit_temple:mosaic"].material) > 0);

    // carved, it's closed, and its walls are picked with their trims
    let looks = Looks::of(&theme);
    let mut c = overworld::build::carve(&doc, &theme).unwrap().carved.unwrap();
    assert!(c.open().is_empty());
    let south = (0..c.faces.len()).find(|&f| c.normal(f)[1] > 0.99 && c.middle(f)[1] < -499.0 && c.faces[f].material == ws.material).unwrap();
    let whole = c.whole(south, &looks);
    assert_eq!(whole.len(), 2);
    let t = whole[1];
    assert_eq!((c.faces[t].material.as_str(), c.middle(t)[2].round()), (trimmed.as_str(), 320.0 - trim.height / 2.0));
    assert_eq!(c.whole(t, &looks).len(), 2);

    // another theme: what was the old one's floor, wall and ceiling is the new one's, the rest stays
    doc.settings.theme = "well".into();
    let now = Theme::for_doc(&doc, None).unwrap();
    let was = c.clone();
    c.redress(&theme.name, &looks, &Looks::of(&now));
    assert_eq!(c.faces[south].material, now.wall_styles["wall"].material);
    assert_eq!(c.faces[t].material, format!("forest_temple:{trimmed}"));
    let rug = (0..c.faces.len()).filter(|&f| was.faces[f].material.starts_with("spirit_temple:")).collect::<Vec<_>>();
    assert!(!rug.is_empty() && rug.iter().all(|&f| c.faces[f] == was.faces[f]));
    // whose textures all resolve as they did
    for (a, b) in was.faces.iter().zip(&c.faces) {
        assert!(a.material == b.material || b.material.contains(':') || now.textures.contains_key(&b.material), "{}", b.material);
        if b.material.contains(':') {
            assert_eq!(theme.texture_name(&a.material), now.texture_name(&b.material));
        }
    }
}

#[test]
fn a_floor_the_theme_hasnt_got_is_told_of() {
    let doc = hall("fire_temple", "checkers", "ash");
    let l = build(&doc, &Theme::for_doc(&doc, None).unwrap()).unwrap();
    assert!(l.problems.len() == 1 && l.problems[0].contains("checkers"), "{:?}", l.problems);
}

#[test]
fn a_rooms_water_is_lit_and_a_wall_goes_on_over_an_opening() {
    // in a closed room the shade is painted on; water that dark couldn't be seen
    let doc = hall("forest_temple", "checkers", "grass");
    let l = build(&doc, &Theme::for_doc(&doc, None).unwrap()).unwrap();
    let water = l.mesh.objects.iter().find(|o| o.name == "water").unwrap();
    assert!(!water.fixed.is_empty() && water.fixed.iter().all(|c| *c == Some([1.0; 3])));

    // a passage into a hill: over the way in the wall goes on as beside it, not from its foot again,
    // where some of the original's have grass
    let hill = |mouth: serde_json::Value| -> Doc {
        serde_json::from_value(serde_json::json!({
            "name": "hill",
            "outline": {"nodes": [[-900, -900, 1], [900, -900, 1], [900, 900, 1], [-900, 900, 1]], "z": 0},
            "regions": [
                {"name": "hill", "nodes": [[-500, 0, 1], [500, 0, 1], [500, 500, 1], [-500, 500, 1]], "z": 300, "edge": "brick"},
                {"name": "way in", "nodes": [[-60, 0, 1], [60, 0, 1], [60, 200, 1], [-60, 200, 1]], "z": 0, "ceiling": mouth},
            ],
            "settings": {"theme": "kakariko", "detail": "low", "edges": "hard"},
        }))
        .unwrap()
    };
    let doc = hill(serde_json::json!({"kind": "closed", "height": 110, "style": "brick"}));
    let theme = Theme::for_doc(&doc, None).unwrap();
    let l = build(&doc, &theme).unwrap();
    // how high up its texture each point of the hill's south side is
    let mut at: Vec<[f64; 3]> = vec![];
    for o in &l.mesh.objects {
        for ((t, uv), &m) in o.tris.iter().zip(&o.uvs).zip(&o.mat) {
            let p = t.map(|v| o.verts[v]);
            if l.mesh.materials[m] == theme.wall_styles["brick"].material && p.iter().all(|p| p[1].abs() < 0.01) {
                at.extend((0..3).map(|k| [p[k][0], p[k][2], uv[k][1]]));
            }
        }
    }
    let over: Vec<f64> = at.iter().filter(|a| a[0].abs() < 60.1 && (a[1] - 110.0).abs() < 0.1).map(|a| a[2]).collect();
    let foot = at.iter().filter(|a| a[1].abs() < 0.1).map(|a| a[2]).fold(f64::MAX, f64::min);
    assert!(!over.is_empty() && over.iter().all(|v| *v > foot + 0.2), "{over:?} over it, {foot} at the foot");
}

/// Every strip and body a theme's walls come apart into can be cut from its texture, and has something
/// in it. Needs the texture libraries (git-ignored ROM data): skipped without them.
#[test]
fn every_wall_comes_apart() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../out/overworld/textures");
    let dirs: Vec<_> = overworld::theme::BUILTIN.iter().map(|n| root.join(n)).filter(|d| d.join("textures.json").exists()).collect();
    if dirs.len() < overworld::theme::BUILTIN.len() {
        eprintln!("skipping: no texture libraries in {}", root.display());
        return;
    }
    let lib = overworld::textures::Library::load_all(&dirs).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for name in overworld::theme::BUILTIN {
        let doc: overworld::Doc = serde_json::from_value(serde_json::json!({"name": "", "outline": {"nodes": []}, "settings": {"theme": name}})).unwrap();
        let th = Theme::for_doc(&doc, None).unwrap();
        for (style, ws) in &th.wall_styles {
            let parts = [ws.edge().map(|a| a.material), ws.footing().map(|a| a.material), ws.body().map(|b| b.0), th.edge(style).map(|a| a.material), th.footing(style).map(|a| a.material)];
            for t in parts.into_iter().flatten().map(|m| th.texture_name(&m)) {
                if !seen.insert(t.clone()) {
                    continue;
                }
                let (w, h, px) = lib.rgba(&t).unwrap_or_else(|| panic!("{name}:{style}: {t}"));
                let info = lib.get(&t);
                let cover = info.cover();
                assert_eq!(px.len(), (w * h * 4) as usize);
                if !t.ends_with("@strip") {
                    assert!(w * h <= 64 * 64 && [w, h] == [info.size[0] * cover[0], info.size[1] * cover[1]], "{t}: {w} x {h}, {info:?}");
                    let there = px.chunks(4).filter(|c| c[3] > 0).count() as f64 / (w * h) as f64;
                    assert!(if t.contains("@body") || t.contains("@laid") { there == 1.0 } else { (0.1..0.95).contains(&there) }, "{t}: {there:.2} of it");
                }
                if let Ok(out) = std::env::var("PARTS_OUT") {
                    std::fs::write(format!("{out}/{}", info.file), lib.png(&t).unwrap()).unwrap();
                }
            }
        }
    }
    assert!(seen.len() > 60, "{}", seen.len());
}
