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

/// Any style, and any floor, in any theme's colours: a whole place's, or one by its name. Needs the
/// texture libraries: skipped without them.
#[test]
fn every_theme_wears_anothers_colours() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../out/overworld/textures");
    let dirs: Vec<_> = BUILTIN.iter().map(|n| root.join(n)).filter(|d| d.join("textures.json").exists()).collect();
    if dirs.len() < BUILTIN.len() {
        eprintln!("skipping: no texture libraries in {}", root.display());
        return;
    }
    let lib = overworld::textures::Library::load_all(&dirs).unwrap();
    let mean = |t: &str| {
        let (_, _, px) = lib.rgba(t).unwrap_or_else(|| panic!("{t}"));
        let c: Vec<&[u8]> = px.chunks(4).filter(|c| c[3] > 127).collect();
        [0, 1, 2].map(|k| c.iter().map(|c| c[k] as f64).sum::<f64>() / c.len() as f64)
    };
    let theme = |settings: serde_json::Value, floor: Option<&str>| {
        let doc: Doc = serde_json::from_value(serde_json::json!({"name": "", "outline": {"nodes": [], "floor": floor}, "settings": settings})).unwrap();
        Theme::for_doc(&doc, None).unwrap()
    };
    for (i, name) in BUILTIN.iter().enumerate() {
        let of = BUILTIN[(i + 7) % BUILTIN.len()];
        let (own, worn, its) = (theme(serde_json::json!({"theme": name}), None), theme(serde_json::json!({"theme": name, "colours": of}), None), theme(serde_json::json!({"theme": of}), None));
        let floor = |t: &Theme| t.texture_name(&t.floor.material);
        assert_ne!(floor(&own), floor(&worn));
        let (a, b) = (mean(&floor(&worn)), mean(&floor(&its)));
        assert!((0..3).all(|k| (a[k] - b[k]).abs() < 26.0), "{name} in {of}'s: {a:?} for {b:?}");
        for (style, w) in worn.wall_styles.iter().filter(|(s, _)| !s.contains(':')) {
            let parts = [Some(w.material.clone()), w.edge().map(|a| a.material), w.footing().map(|a| a.material), w.body().map(|b| b.0)];
            for m in parts.into_iter().flatten() {
                assert!(lib.rgba(&worn.texture_name(&m)).is_some(), "{name}:{style} in {of}'s: {}", worn.texture_name(&m));
            }
        }
    }
    // one style and one floor alone, pinned to a theme or not
    let of = "fire_temple";
    let doc: Doc = serde_json::from_value(serde_json::json!({
        "outline": {"nodes": [], "floor": "lon_lon:floor^fire_temple", "wall_foot": "hyrule_castle:cliff^zora_river"},
        "regions": [{"nodes": [], "edge": "brick^fire_temple"}, {"nodes": [], "edge": "brick_plain^fire_temple"}],
        "settings": {"theme": "kakariko"}
    }))
    .unwrap();
    let t = Theme::for_doc(&doc, None).unwrap();
    assert!(t.texture_name(&t.wall_styles["brick^fire_temple"].material).starts_with("kak_brick@in-"));
    assert_eq!(t.texture_name(&t.wall_styles["brick"].material), "kak_brick");
    assert!(t.floors.contains_key("lon_lon:floor^fire_temple") && t.footing("hyrule_castle:cliff^zora_river").is_some());
    let plain = t.texture_name(&t.wall_styles["brick_plain^fire_temple"].material);
    assert!(plain.contains(&format!("@in-{}", "")) && plain.ends_with("@3-30m"), "{plain}");
    assert!(t.style_names().iter().chain(&t.floor_names()).all(|n| !n.contains('^')));
    assert_ne!(t.asked, Theme::for_doc(&Doc { regions: vec![], ..doc.clone() }, None).unwrap().asked);
    if let Ok(out) = std::env::var("COLOURS_OUT") {
        for (n, of) in [("kakariko:cliff", "fire_temple"), ("kakariko:brick", "zora_river"), ("forest_temple:wall", of), ("hyrule_field:cliff", "colossus"), ("kokiri:cliff", "ice_cavern"), ("dm_trail:cliff", "forest_temple"), ("lon_lon:cliff", "shadow_temple"), ("graveyard:cliff", "kokiri")] {
            let Some(w) = t.wall_styles.get(n) else { continue };
            let m = [w.material.clone(), overworld::theme::in_colours(&w.material, Some(of)), Theme::builtin(of).map(|o| o.wall_style(200.0, false).to_string()).map(|s| t.wall_styles[&format!("{of}:{s}")].material.clone()).unwrap()];
            for (k, m) in m.iter().enumerate() {
                std::fs::write(format!("{out}/{}_{of}_{k}.png", n.replace(':', "-")), lib.png(&t.texture_name(m)).unwrap()).unwrap();
            }
        }
    }
}

/// The ground that may be grown can be, in every theme that has it, and is what it was but larger. Needs the
/// texture libraries: skipped without them. (`GROWN_OUT=<folder>` keeps each before and after.)
#[test]
fn ground_is_grown_from_the_originals() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../out/overworld/textures");
    let dirs: Vec<_> = BUILTIN.iter().map(|n| root.join(n)).filter(|d| d.join("textures.json").exists()).collect();
    if dirs.len() < BUILTIN.len() {
        eprintln!("skipping: no texture libraries in {}", root.display());
        return;
    }
    let lib = overworld::textures::Library::load_all(&dirs).unwrap();
    let theme = |settings: serde_json::Value| Theme::for_doc(&serde_json::from_value::<Doc>(serde_json::json!({"name": "", "outline": {"nodes": []}, "settings": settings})).unwrap(), None).unwrap();
    let (t, was) = (theme(serde_json::json!({"theme": "deku_tree", "grown": true})), theme(serde_json::json!({"theme": "deku_tree"})));
    assert_ne!(t.asked, was.asked);
    let mut seen = std::collections::BTreeSet::new();
    // (a ceiling's only its own theme's)
    let all: Vec<(Theme, Theme)> = ["colossus", "dodongos_cavern", "dm_trail", "grotto"].iter().map(|n| (theme(serde_json::json!({"theme": n, "grown": true})), theme(serde_json::json!({"theme": n})))).chain([(t.clone(), was.clone())]).collect();
    for (role, n, was) in all.iter().flat_map(|(t, was)| t.textures.iter().map(move |(r, n)| (r, n, was))).filter(|(_, n, _)| n.contains("@grown")) {
        let raw = n.split('@').next().unwrap();
        assert_eq!(n.replacen("@grown", "", 1), was.textures[role], "{role}");
        if !seen.insert(raw.to_string()) {
            continue;
        }
        let (a, b) = (lib.get(raw), lib.get(&format!("{raw}@grown")));
        let (w, h, px) = lib.rgba(&format!("{raw}@grown")).unwrap();
        assert!(a.grows() && (w, h) == (64, 64) && b.cover().iter().zip(&a.size).all(|(c, s)| c * s == 64), "{raw}: {:?} from {:?}", b.cover(), a.size);
        let mean = |px: &[u8]| [0, 1, 2].map(|k| px.chunks(4).map(|c| c[k] as f64).sum::<f64>() / (px.len() / 4) as f64);
        let old = lib.rgba(raw).unwrap().2;
        let (m, o) = (mean(&px), mean(&old));
        assert!((0..3).all(|k| (m[k] - o[k]).abs() < 24.0), "{raw}: {m:?} from {o:?}");
        // every texel is one of the original's
        let has: std::collections::BTreeSet<&[u8]> = old.chunks(4).map(|c| &c[..3]).collect();
        assert!(px.chunks(4).all(|c| has.contains(&c[..3])), "{raw}");
        if let Ok(out) = std::env::var("GROWN_OUT") {
            std::fs::write(format!("{out}/{raw}.0.png"), lib.png(raw).unwrap()).unwrap();
            std::fs::write(format!("{out}/{raw}.1.png"), lib.png(&format!("{raw}@grown")).unwrap()).unwrap();
        }
    }
    assert_eq!(seen.len(), 47, "{seen:?}");
    // twice across: the deku tree's moss is two repeats to a tile, and it's as large there as it was
    let floor = |t: &Theme| lib.get(&t.texture_name(&t.floor.material));
    assert_eq!((floor(&t).uv([1.0, 1.0]), floor(&was).uv([1.0, 1.0])), ([1.0, 1.0], [1.0, 1.0]));
    // in another's colours too
    let c = theme(serde_json::json!({"theme": "deku_tree", "grown": true, "colours": "fire_temple"}));
    let n = c.texture_name(&c.floor.material);
    assert!(n.starts_with("dt_moss@grown@") && n.contains("@in-") && lib.rgba(&n).is_some(), "{n}");
}

/// A world's own textures are floors, walls and strips in every theme, by `own:<name>`, and are built with.
#[test]
fn a_worlds_own_textures_are_built_with() {
    use overworld::own::{Drawing, Set, Texture, bring};
    let mut own = Set::default();
    own.put("brick", Texture { across: 120.0, drawn: Some(Drawing::default()), picture: overworld::own::draw(&Drawing::default(), 32), ..Default::default() });
    let long: Vec<u8> = (0..32 * 64u32).flat_map(|i| [(i % 32 * 8) as u8, (i / 32 * 4) as u8, 0, 255]).collect();
    own.put("long", Texture { across: 80.0, surface: "planks".into(), picture: bring(&(32, 64, long), 0), ..Default::default() });
    let tufts: Vec<u8> = (0..32 * 16u32).flat_map(|i| [30, 160, 30, if i / 32 < 6 { 0 } else { 255 }]).collect();
    own.put("tufts", Texture { across: 100.0, picture: bring(&(32, 16, tufts), 0), ..Default::default() });
    let doc: Doc = serde_json::from_value(serde_json::json!({
        "name": "t",
        "outline": {"nodes": [[-600, -600], [600, -600], [600, 600], [-600, 600]], "floor": "own:long", "wall_foot": "own:tufts", "wall_edge": "own:tufts^fire_temple",
            "growth": [{"what": "own:brick", "at": "walls"}], "ceiling": {"kind": "closed", "height": 300, "style": "own:brick^fire_temple"}},
        "regions": [{"name": "r", "nodes": [[-200, -200], [200, -200], [200, 200], [-200, 200]], "z": 100, "edge": "own:brick"}],
        "settings": {"theme": "grotto", "edges": "hard"}
    }))
    .unwrap();
    let t = Theme::for_world(&doc, None, &own).unwrap();
    assert_ne!(t.asked, Theme::for_doc(&doc, None).unwrap().asked);
    assert_eq!((t.floors["own:long"].tile, t.floors["own:long"].surface.as_str(), t.wall_styles["own:long"].band), (160.0, "planks", Some(160.0)));
    assert!(!t.floors.contains_key("own:tufts") && t.foot_names()[1] == "own:tufts", "{:?}", &t.foot_names()[..3]);
    assert!(t.style_names().iter().find(|n| n.contains(':')).unwrap().starts_with("own:"));
    let l = overworld::build(&doc, &t).unwrap();
    assert_eq!(l.problems, [""; 0]);
    // each has a picture, two across for the long one
    let dir = std::env::temp_dir().join(format!("ow_own_built_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let lib = overworld::textures::Library::load(&dir).unwrap().with_own(std::sync::Arc::new(own));
    for m in ["own:long.floor", "own:brick", "own:tufts~strip"] {
        assert!(l.mesh.materials.iter().any(|x| x == m), "{m}: {:?}", l.mesh.materials);
        assert!(lib.rgba(&t.texture_name(m)).is_some(), "{m}");
    }
    assert!(l.mesh.materials.iter().any(|x| x.contains("+own:brick*")));
    let (w, h, _) = lib.rgba(&t.texture_name("own:long.floor")).unwrap();
    assert_eq!((w, h), (64, 64));
    let _ = std::fs::remove_dir_all(&dir);
}
