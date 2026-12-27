//! `kit looks`: what each kind of thing looks like, for the editor (`kit_world::looks`). Started from
//! the port's captures of its actors (`oot capture-actors`).
//!
//! Each look is made in a play state of its own: a flat floor by day, Link a little way off, the thing
//! put on the middle of it and left alone for half a second. Then its own code, and that of what it
//! brought with it, draws it once more, into one still mesh.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result};
use eng_gfx::{DrawCmd, DrawList, DrawLists, MeshKey};
use eng_input::pad::PadState;
use glam::{Mat4, Vec3};
use kit_play::PlayExt;
use kit_project::conversation::{Conversation, Line};
use kit_project::{Asset, Catalogue, Facing, Kind, Place, Project, Setting};
use kit_world::actor_ctx::ActorHandle;
use kit_world::looks::{Light, Look, LookKey, Looks, Made, WANTED, pack_name};
use kit_world::places::{FIRST_PLACE, World};
use kit_world::play::{PlayState, ViewInfo, scripted_input};

use crate::draw::SceneGfx;
use crate::session;

/// The update a look is taken on, if the thing draws then; else the first it draws on, up to the last.
const TAKEN: usize = 10;
const LAST: usize = 40;

/// The place, and the name of anything a thing has to be given.
const NAME: &str = "look";

/// Makes the looks `folder`'s `wanted.json` asks for that aren't there, and every kind of thing's as
/// it comes. All of them again if they're another pack's or an older `kit`'s. Says how far it is.
pub fn make(folder: &Path, pack: Option<&Path>, mut say: impl FnMut(usize, usize)) -> Result<Looks> {
    let pack = session::open_pack(pack)?;
    let kinds = kit_play::overlays().catalogue();
    let program = std::env::current_exe().and_then(std::fs::metadata).and_then(|m| m.modified()).ok();
    let at = program.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let from = format!("{} {at}", pack_name(pack.header()));

    let mut wanted: Vec<LookKey> = kinds.prefabs.iter().map(|p| LookKey::new(&kinds, p.name, &BTreeMap::new())).collect();
    let asked: Vec<LookKey> = std::fs::read(folder.join(WANTED)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    for k in asked {
        if kinds.prefab(&k.prefab).is_some() && !wanted.contains(&k) {
            wanted.push(k);
        }
    }
    let old = Looks::read(folder).filter(|l| l.from == from).unwrap_or_default();
    // What was made before stays, wanted now or not: an undo asks for it again.
    let mut looks = Looks::new(from, old.light);
    looks.made = old.made;
    wanted.retain(|k| looks.of(k).is_none());
    if wanted.is_empty() {
        return Ok(looks);
    }

    let project = project(folder, &kinds, &wanted)?;
    let world = World::load(pack, kit_play::overlays(), &project)?;
    let gfx = SceneGfx::new(&world.assets.pack)?;
    let mut meshes = HashMap::new();
    let things: BTreeMap<String, Arc<kit_world::things::Thing>> = world.assets.things.get(&FIRST_PLACE).into_iter().flatten().map(|t| (t.name.clone(), t.clone())).collect();
    looks.light = light(&start(&project, &world)?);
    let all = wanted.len();
    for (i, key) in wanted.into_iter().enumerate() {
        let made = match things.get(&format!("{NAME}.{}", id(i))) {
            // Its settings make no sense, which the project's check says.
            None => Err("it isn't set up yet".to_string()),
            Some(t) => quietly(|| {
                let (cmds, play) = drawn(&project, &world, t)?;
                look(&gfx, &play, &mut meshes, &cmds).ok_or_else(|| "it draws nothing".to_string())
            }),
        };
        let nothing = match made {
            Ok(l) => {
                l.write(folder, &key)?;
                None
            }
            Err(why) => Some(why),
        };
        looks.made.push(Made { key, nothing });
        say(i + 1, all);
    }
    looks.write(folder)?;
    Ok(looks)
}

/// What a thing's called here, by its place in the list.
fn id(i: usize) -> String {
    format!("t{i}")
}

/// A project with a flat place, and in it a thing for each look.
fn project(folder: &Path, kinds: &Catalogue, wanted: &[LookKey]) -> Result<Project> {
    let folder = folder.join("world");
    let model = folder.join("places").join(NAME).join("model");
    std::fs::create_dir_all(model.join("textures"))?;
    let floor = serde_json::json!({
        "name": NAME, "scene": "spot04", "game": { "music": "none" }, "surfaces": ["ground"],
        "materials": [{ "name": "ground", "file": "textures/g.png", "wrap_u": "repeat", "wrap_v": "repeat", "alpha": "opaque", "opacity": 1.0, "cull": "back" }],
        "objects": [{ "name": "ground", "verts": [-3000, -3000, 0, 3000, -3000, 0, 3000, 3000, 0, -3000, 3000, 0], "tris": [0, 1, 2, 0, 2, 3],
            "uvs": [0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1], "colors": [], "material": [0, 0], "surface": [0, 0] }]
    });
    let grey = [120u8, 160, 90, 255].repeat(4);
    eng_app::save_png(&model.join("textures/g.png"), 2, 2, &grey)?;
    std::fs::write(model.join("level.json"), floor.to_string())?;
    let mut p = Project::create_empty(&folder, NAME, NAME);
    p.conversations.insert(NAME.into(), Conversation { lines: vec![Line { says: "...".into(), ..Default::default() }] });
    p.scripts.insert(NAME.into(), String::new());
    let mut place = Place { model: "model".into(), ..Default::default() };
    place.paths.insert(NAME.into(), vec![[0.0; 3]]);
    for (i, k) in wanted.iter().enumerate() {
        let mut settings = k.settings.clone();
        for s in kinds.prefab(&k.prefab).map_or(&[][..], |p| p.settings) {
            // Something for whatever it has to have.
            if s.needed && !settings.contains_key(s.name) {
                settings.extend(something(kinds, s).map(|v| (s.name.to_string(), v)));
            }
        }
        // None is there by itself: each is put in a play state of its own.
        place.things.push(kit_project::Thing { id: id(i), prefab: k.prefab.clone(), at: [0.0; 3], facing: Facing(180.0), when: "day and night".parse().ok(), settings });
    }
    p.places.insert(NAME.into(), place);
    Ok(p)
}

fn something(kinds: &Catalogue, s: &Setting) -> Option<serde_json::Value> {
    Some(match s.kind {
        Kind::When => "day and night".into(),
        Kind::Item => (*kinds.items.first()?).into(),
        Kind::Drop | Kind::Loot => (*kinds.drops.first()?).into(),
        Kind::Text(_) => "...".into(),
        Kind::Talk | Kind::Path | Kind::Way | Kind::Script => NAME.into(),
        // A model that isn't chosen yet is nothing to see.
        Kind::Asset(Asset::Model | Asset::Animation | Asset::Shape) => return None,
        Kind::YesNo(b) => b.into(),
        Kind::Number(from, ..) => from.into(),
        Kind::Choice(names) => names[0].into(),
        Kind::Size(d) => serde_json::json!(d),
        Kind::Values => serde_json::json!({}),
    })
}

fn start(project: &Project, world: &World) -> Result<PlayState> {
    let save = world.new_game(&project.info.start).with_context(|| world.problems.iter().map(|p| format!("{p}\n")).collect::<String>())?;
    let mut play = session::enter(world, save)?;
    wait(&mut play);
    play.place_player(Vec3::new(0.0, 0.0, 260.0), -0x8000);
    wait(&mut play);
    Ok(play)
}

fn wait(play: &mut PlayState) {
    play.tick_with(scripted_input(PadState::default(), PadState::default()));
}

fn light(play: &PlayState) -> Light {
    let l = &play.env_ctx.light_settings;
    Light { ambient: l.ambient, dirs: [l.light1_dir, l.light2_dir], colors: [l.light1_color, l.light2_color] }
}

/// What the thing draws, and the play state it's in.
fn drawn(project: &Project, world: &World, t: &Arc<kit_world::things::Thing>) -> Result<(Vec<DrawCmd>, PlayState), String> {
    let mut play = start(project, world).map_err(|e| format!("{e:#}"))?;
    let before: HashSet<_> = play.actors.all().into_iter().collect();
    let me = play.spawn_thing(t, Vec3::ZERO, [0; 3]).map_err(|e| format!("it can't be put there: {e:?}"))?;
    let mut first = None;
    for n in 1..=LAST {
        wait(&mut play);
        if play.actors.get(me).is_none_or(|a| a.base().killed) {
            return Err("it goes away by itself".into());
        }
        let cmds = draws(&play, me, &before);
        if !cmds.is_empty() && (n >= TAKEN || first.is_none()) {
            first = Some(cmds);
            if n >= TAKEN {
                break;
            }
        }
    }
    first.map(|c| (c, play)).ok_or_else(|| "it draws nothing".into())
}

/// What `me` draws as it is now, and what it brought with it. Nothing if it draws nothing itself.
fn draws(play: &PlayState, me: ActorHandle, before: &HashSet<ActorHandle>) -> Vec<DrawCmd> {
    let frame = play.current_frame();
    let view = ViewInfo::new(frame.view.eye, glam::camera::rh::view::look_at_mat4(frame.view.eye, frame.view.at, frame.view.up));
    let mut out = DrawLists::default();
    let others = play.actors.all().into_iter().filter(|h| !before.contains(h) && *h != me);
    for h in std::iter::once(me).chain(others) {
        let Some(a) = play.actors.get(h).filter(|a| !a.base().killed) else { continue };
        let rs = frame.actors.iter().find(|f| f.0 == h).map_or_else(|| a.render_state(), |f| f.1.clone());
        a.draw(&rs, play, &view, &mut out);
        if h == me && out.opa.is_empty() && out.xlu.is_empty() {
            return Vec::new();
        }
    }
    out.opa.into_iter().chain(out.xlu).collect()
}

fn look(gfx: &SceneGfx, play: &PlayState, meshes: &mut HashMap<MeshKey, Option<DrawList>>, cmds: &[DrawCmd]) -> Option<Look> {
    let assets = play.assets.as_deref()?;
    for c in cmds {
        meshes.entry(c.mesh.clone()).or_insert_with(|| gfx.mesh(assets, &c.mesh));
    }
    let found = cmds.iter().filter_map(|c| Some((c, meshes.get(&c.mesh)?.as_ref()?)));
    let mesh = eng_gfx::flatten(found, Mat4::IDENTITY);
    let (lo, hi) = eng_gfx::bounds(&mesh)?;
    Some(Look { mesh, lo: lo.to_array(), hi: hi.to_array() })
}

/// `f`, a panic in it said as why.
fn quietly<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err("its code stopped".into()))
}
