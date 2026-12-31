//! A project's places, made ready to enter: each one's shape read, its light, sky, music and echo
//! taken from the place of the original it's like, and its records layered over the asset pack.
//!
//! Places and entrances are numbered from `FIRST_PLACE` and `FIRST_ENTRANCE`, past every number the
//! original has, so nothing left in the kit that asks for one of the original's places by its number
//! ever finds it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result, bail, ensure};
use eng_asset::MemSource;
use glam::Vec3;
use kit_project::conversation::original_text;
use kit_project::{Age, Asset, Board, CLEARED, CREATURE, Catalogue, Color, DEFAULT_SPAWN, Kind, NewGame, OWN, OWN_MODELS, Place, Problem, Project, SCRIPT, Value, nearest, room_of};

use crate::afar;
use crate::audio::{NA_BGM_NO_MUSIC, NATURE_ID_NONE};
use crate::creature;
use crate::env::FAR;
use crate::facts::Facts;
use crate::item::GetItemEntry;
use crate::conversation::{TALKED, Talk, line_message, talk_of};
use crate::object_ctx::{OBJECT_GAMEPLAY_KEEP, OBJECT_LINK_BOY, OBJECT_LINK_CHILD};
use crate::pack::{GamePack, keys};
use crate::flames::Flame;
use crate::place_model::{self, CLOCK_SPEED, Model, ROOM_ENV_HOT};
use crate::play_scene::{EXIT_NOWHERE, GameAssets};
use crate::save::SaveContext;
use crate::scene::{ActorEntry, EntranceInfo, EnvLightSettings, LayerData, Path as Walk, RoomData, SceneData, SceneEntry, SceneTable, SoundSettings, SkyboxSettings, Spawn};
use crate::skybox::{SKYBOX_CUTSCENE_MAP, SKYBOX_NONE, SKYBOX_NORMAL_SKY, SKYBOX_OVERCAST_SUNSET, SKYBOX_UNSET_1D};
use crate::message::{TEXTBOX_POS_BOTTOM, TEXTBOX_TYPE_BLACK, TEXTBOX_TYPE_BLUE, TEXTBOX_TYPE_WOODEN};
use crate::message_text::{FIRST_NEW_TEXT_ID, SceneTexts, TextOverride};
use crate::own_items::{FIRST_ITEM_TEXT_ID, HeldUp, ICON, ITEM_OWN, MOST, OwnItem};
use crate::shop::{self, Good, SOLD};
use crate::spawn::Overlays;
use crate::things::{Script, Thing, message};
use crate::transition::TRANS_TYPE_FADE_BLACK;

/// The first place's id (`play.scene_id`), and the first entrance's index.
pub const FIRST_PLACE: u16 = 0x100;
pub const FIRST_ENTRANCE: u16 = 0x1000;

/// What a place is like when neither it nor its model says: Kokiri Forest.
pub const DEFAULT_LIKE: &str = "spot04";

/// An entrance has a row for each game layer: child by day and by night, adult by day and by night.
const LAYERS: usize = 4;

/// `PLAYER_PARAMS(PLAYER_START_MODE_IDLE, PLAYER_START_BG_CAM_DEFAULT)`: Link standing there.
const STANDING: i16 = 0x0DFF;
/// `PLAYER_START_MODE_MOVE_FORWARD`: walking in.
const WALKING_IN: i16 = 0x0FFF;
/// `PLAYER_START_MODE_BLUE_WARP`: coming down out of the air.
pub(crate) const BY_BLUE_WARP: i16 = 0x02FF;

/// The draw config of a place: that of the original's it has the shape of, or its own model's, which
/// makes its water flow.
fn draw_config(of: Option<&str>, model: Option<&Model>) -> String {
    match (of, model) {
        (Some(o), _) => o.to_string(),
        (None, Some(m)) if !m.scrolls.is_empty() => crate::scene_table::own_scrolls_name(&m.scrolls),
        _ => "SDC_DEFAULT".to_string(),
    }
}

/// The scene file a place goes by among the pack's records (`GamePack::scene` wants them to end so).
fn file_of(place: &str) -> String {
    format!("place_{place}_scene")
}

/// How a model of the project's own is drawn, where it isn't simply solid and still.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OwnLook {
    pub solid: bool,
    /// It has parts one sees through: the mesh `see_through` names.
    pub through: bool,
    /// `scene_table::own_scrolls_name` of what flows in it.
    pub scrolls: String,
    /// What burns or smokes on it.
    pub flames: Vec<Flame>,
}

/// What a place of the project's own has that no scene of the original's has.
#[derive(Debug, Clone, Default)]
pub struct OwnPlace {
    /// Its fires and what smokes.
    pub flames: Vec<Flame>,
    /// Its trees.
    pub copies: Vec<crate::copies::Copies>,
    /// The view wavers as in the original's hot places (`Camera_UpdateHotRoom`), whether or not Link
    /// can stay there.
    pub shimmers: bool,
}

/// The name of the see-through parts of the project's model `name`.
pub fn see_through(name: &str) -> String {
    format!("{name}~through")
}

/// A project ready to play.
pub struct World {
    pub assets: Arc<GameAssets>,
    /// The places' records, layered over the pack.
    pub records: MemSource,
    /// What's wrong with the project. A place whose model can't be read is left out.
    pub problems: Vec<Problem>,
    /// Worth knowing, not wrong: what a model has that places don't use.
    pub notes: Vec<Problem>,
    entrances: BTreeMap<(String, String), u16>,
    /// The places by number, from `FIRST_PLACE`.
    places: Vec<String>,
}

impl World {
    /// Reads every place's model and builds the tables. Fails only without the original's assets;
    /// `problems` says what's wrong with the project.
    pub fn load(mut pack: GamePack, overlays: Overlays, project: &Project) -> Result<World> {
        let records = MemSource::new(pack.header().clone());
        pack.assets.layer(Box::new(records.clone()));
        let original = pack.scene_table()?;
        let mut w = World { assets: Arc::new(GameAssets::load(pack, overlays)?), records, problems: project.check(), notes: Vec::new(), entrances: BTreeMap::new(), places: Vec::new() };
        for name in &project.models {
            if let Err(e) = w.add_model(project, name) {
                w.problems.push(Problem { file: format!("{OWN_MODELS}/{name}/level.json"), what: format!("{e:#}") });
            }
        }
        for name in &project.creatures {
            let file = format!("{OWN_MODELS}/{name}.{CREATURE}");
            match w.add_creature(project, name) {
                Ok(notes) => w.notes.extend(notes.into_iter().map(|what| Problem { file: file.clone(), what })),
                Err(e) => w.problems.push(Problem { file, what: format!("{e:#}") }),
            }
        }
        w.add_items(project)?;
        crate::own_songs::put(&mut w.assets, project, &mut w.problems)?;
        for (id, place) in &project.places {
            if let Err(e) = w.add(project, id, place, &original) {
                let file = if place.original.is_some() { format!("places/{id}/place.json") } else { format!("places/{id}/{}/level.json", place.model) };
                // `check` has said it already if the file isn't there.
                if place.original.is_some() || project.model_folder(id).is_some_and(|m| m.join("level.json").is_file()) {
                    w.problems.push(Problem { file, what: format!("{e:#}") });
                }
            }
        }
        let whole = w.entrances.iter().map(|((p, s), e)| (format!("{p}.{s}"), *e));
        let first = project.places.iter().filter_map(|(id, p)| Some((id.clone(), w.entrance(id, p.first_spawn())?)));
        let ways = whole.chain(first).collect();
        Arc::get_mut(&mut w.assets).context("the tables are in use")?.ways = ways;
        for name in &project.info.start.has {
            if w.starting_item(name).is_none() && !project.info.items.contains_key(name) {
                let all: Vec<String> = crate::item_names::names()[0].iter().map(|n| n.to_string()).chain(project.info.items.keys().cloned()).collect();
                w.problems.push(Problem { file: "project.json".into(), what: format!("start: has: there's no item \"{name}\"{}", nearest(name, all.iter())) });
            }
        }
        let kinds = w.assets.overlays.catalogue();
        w.problems.extend(project.check_things(&kinds));
        let asked: Vec<_> = project.fact_uses(&kinds).into_iter().filter(|f| !f.read_by.is_empty()).filter_map(|f| f.of).collect();
        let cleared: HashMap<_, _> = asked
            .iter()
            .filter(|(_, _, f)| *f == CLEARED)
            .filter_map(|(place, room, f)| Some(((w.number(place)?, room_of(room)? as i8), format!("{place}.{room}.{}", f.name))))
            .collect();
        Arc::get_mut(&mut w.assets).context("the tables are in use")?.cleared = cleared;
        let mut used = BTreeSet::new();
        for (id, place) in &project.places {
            w.lead_out(project, id, place)?;
            w.add_things(project, &kinds, id, place, &mut used)?;
        }
        let unused = project.scripts.keys().filter(|s| !used.contains(*s));
        w.notes.extend(unused.map(|s| Problem { file: format!("scripts/{s}.{SCRIPT}"), what: "no thing has this script".into() }));
        Ok(w)
    }

    /// One of the project's own models, among the original's as `own/<name>`: what's drawn, and its shape.
    fn add_model(&mut self, project: &Project, name: &str) -> Result<()> {
        let folder = project.own_model_folder(name);
        // (`check` has said it if it isn't there)
        if !folder.join("level.json").is_file() {
            return Ok(());
        }
        let m = place_model::read(&folder)?;
        let (opa, xlu) = m.rooms.into_iter().flat_map(|r| r.entries).map(|e| (e.opa, e.xlu)).next().unwrap_or_default();
        // What one sees through goes into the other list, and can be faded.
        let through = xlu.map(place_model::fades);
        let opa = if m.tinted { opa.map(place_model::tinted) } else { opa };
        let look = OwnLook { solid: opa.is_some(), through: through.is_some(), scrolls: crate::scene_table::own_scrolls_name(&m.scrolls), flames: m.flames };
        let burns = !look.flames.is_empty();
        ensure!(look.solid || look.through || burns, "there's nothing to see in it");
        if let Some(t) = &through {
            self.records.put(&keys::mesh(OWN, &see_through(name)), t)?;
        }
        if let Some(d) = opa.or(through) {
            self.records.put(&keys::mesh(OWN, name), &d)?;
        }
        if look.through || burns || !m.scrolls.is_empty() {
            Arc::get_mut(&mut self.assets).context("the tables are in use")?.own_looks.insert(name.into(), look);
        }
        if !m.collision.polys.is_empty() {
            self.records.put(&keys::collision(OWN, name), &m.collision)?;
        }
        Ok(())
    }

    /// One of the project's creatures, `own/<name>` as a model is, with its bones; each of its
    /// movements is `own/<name>_<movement>`. Gives back what of it the game can't do.
    fn add_creature(&mut self, project: &Project, name: &str) -> Result<Vec<String>> {
        let c = creature::read(&project.folder.join(OWN_MODELS).join(format!("{name}.{CREATURE}")))?;
        self.records.put(&keys::mesh(OWN, name), &c.mesh)?;
        for (key, mesh) in afar::keys_of(name).iter().zip(&c.afar.meshes) {
            self.records.put(&key.name, mesh)?;
        }
        Arc::get_mut(&mut self.assets).context("the tables are in use")?.creature_sizes.insert(name.into(), c.afar.size);
        self.records.put(&keys::skeleton(OWN, name), &c.skeleton)?;
        for (m, frames) in &c.moves {
            self.records.put(&keys::anim(OWN, &format!("{name}_{m}")), frames)?;
        }
        Ok(c.notes)
    }

    /// The items of the project's own, once its models are there: their rows after the original's, and
    /// their words among the texts every place has.
    fn add_items(&mut self, project: &Project) -> Result<()> {
        let mut wrong = |id: &str, what: String| self.problems.push(Problem { file: "project.json".into(), what: format!("the item \"{id}\": {what}") });
        if let Some((id, _)) = project.info.items.iter().nth(MOST) {
            wrong(id, format!("there can be no more than {MOST} items"));
        }
        let (mut own, mut texts) = (Vec::new(), Vec::new());
        for (i, (id, item)) in project.info.items.iter().take(MOST).enumerate() {
            let bytes = message(&item.words()).unwrap_or_else(|e| {
                wrong(id, format!("says: {}", e.what));
                Vec::new()
            });
            let text = FIRST_ITEM_TEXT_ID + i as u16;
            texts.push(TextOverride { text_id: text, type_pos: TEXTBOX_TYPE_BLUE << 4 | TEXTBOX_POS_BOTTOM, bytes });
            // (`check` has said it if the picture isn't there)
            let icon = item.icon.as_ref().map(|n| project.picture(n)).filter(|p| p.is_file()).and_then(|p| match image::open(&p) {
                Ok(img) => {
                    let img = img.resize_exact(ICON, ICON, image::imageops::FilterType::Triangle).to_rgba8();
                    Some(eng_gfx::DrawImage { width: ICON, height: ICON, rgba: img.into_raw().into() })
                }
                Err(e) => {
                    wrong(id, format!("its icon: {e}"));
                    None
                }
            });
            let entry = GetItemEntry { item_id: ITEM_OWN, gi: 1, ..Default::default() };
            let model = item.model_name().and_then(|m| HeldUp::new(&self.assets.pack, m, item.scale));
            own.push(OwnItem { name: id.clone(), entry, text, model, icon });
        }
        // the project's words for the original's items come after them
        let mut words = Vec::new();
        for (id, says) in &project.info.words {
            let Some(gi) = crate::item_names::given(id) else { continue }; // (`check` has said it)
            let bytes = message(says).unwrap_or_else(|e| {
                self.problems.push(Problem { file: "project.json".into(), what: format!("the words for \"{id}\": {}", e.what) });
                Vec::new()
            });
            let text = FIRST_ITEM_TEXT_ID + (own.len() + words.len()) as u16;
            texts.push(TextOverride { text_id: text, type_pos: TEXTBOX_TYPE_BLUE << 4 | TEXTBOX_POS_BOTTOM, bytes });
            words.push((gi, text));
        }
        let assets = Arc::get_mut(&mut self.assets).context("the tables are in use")?;
        if !texts.is_empty() {
            assets.messages = Arc::new(assets.messages.layered(&texts));
        }
        assets.items.own = own;
        assets.items.words = words;
        Ok(())
    }

    /// Where the numbers in the ground of `place` lead.
    fn lead_out(&mut self, project: &Project, id: &str, place: &Place) -> Result<()> {
        let Some(n) = self.number(id) else { return Ok(()) };
        let mut exits = Vec::new();
        for e in &place.exits {
            let (to, spawn) = e.split_once('.').unwrap_or((e, ""));
            let found = project.places.get(to).map(|p| if spawn.is_empty() { p.first_spawn() } else { spawn }).and_then(|s| self.entrance(to, s));
            if !e.is_empty() && !project.places.contains_key(to) {
                let note = Problem { file: format!("places/{id}/place.json"), what: format!("a way out leads to {to}, which this world hasn't got") };
                if !self.notes.contains(&note) {
                    self.notes.push(note);
                }
            }
            exits.push(found.unwrap_or(EXIT_NOWHERE));
        }
        Arc::get_mut(&mut self.assets).context("the tables are in use")?.exits.insert(n, exits);
        Ok(())
    }

    /// The number of a place that could be read (`play.scene_id`).
    fn number(&self, id: &str) -> Option<u16> {
        self.places.iter().position(|p| p == id).map(|n| FIRST_PLACE + n as u16)
    }

    /// The place's things as their settings say, their words among its texts, and the project's
    /// facts. What's wrong with their settings is `check_things`' to say.
    fn add_things(&mut self, project: &Project, kinds: &Catalogue, id: &str, place: &Place, used: &mut BTreeSet<String>) -> Result<()> {
        let Some(n) = self.number(id) else { return Ok(()) };
        let rooms = self.assets.pack.scene(&file_of(id))?.layers[0].rooms.len();
        let mut things = Vec::new();
        let mut words: Vec<TextOverride> = Vec::new();
        for t in &place.things {
            let Some(kind) = self.assets.overlays.kind(&t.prefab) else { continue };
            let mut wrong = false;
            let (when, settings) = project.settings(kinds, id, t, &kind.prefab, &mut |_| wrong = true);
            if wrong {
                // Left out rather than there with half its settings.
                continue;
            }
            let far = t.rooms.iter().find(|r| **r as usize >= rooms);
            if let Some(r) = far {
                let what = if rooms == 1 { "the place has only room 0".into() } else { format!("the place's rooms are 0 to {}", rooms - 1) };
                self.problems.push(Problem { file: format!("places/{id}/place.json"), what: format!("{}: it can't be in room {r}: {what}", t.id) });
                continue;
            }
            let mut of: Vec<i8> = t.rooms.iter().map(|&r| r as i8).collect();
            if rooms == 1 && of.is_empty() {
                of.push(0);
            }
            let mut script = None;
            let mut goods = Vec::new();
            let (mut texts, mut ways, mut talks, mut paths, mut spots) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
            for (&name, v) in &settings.0 {
                match v {
                    Value::Text(s) if original_text(s).is_some_and(|n| self.has_text(n)) => {
                        texts.extend(original_text(s).map(|n| (name, n)));
                    }
                    Value::Text(s) => match message(s) {
                        Ok(bytes) => {
                            let board = kind.prefab.settings.iter().find(|s| s.name == name).map(|s| s.kind);
                            let ty = if board == Some(Kind::Text(Board::Sign)) { TEXTBOX_TYPE_WOODEN } else { TEXTBOX_TYPE_BLACK };
                            let text_id = FIRST_NEW_TEXT_ID + words.len() as u16;
                            words.push(TextOverride { text_id, type_pos: ty << 4, bytes });
                            texts.insert(name, text_id);
                        }
                        Err(e) => self.problems.push(Problem { file: format!("places/{id}/place.json"), what: format!("{}: {name}: {}", t.id, e.what) }),
                    },
                    Value::Talk(c) => {
                        if let Some(talk) = self.talk(project, kinds, id, t, c, &mut words) {
                            talks.insert(name, Arc::new(talk));
                        }
                    }
                    Value::Script(s) => {
                        let values = if let Some(Value::Values(v)) = settings.0.get("values") { v.clone() } else { Default::default() };
                        let of = Script { file: format!("scripts/{s}.{SCRIPT}"), source: project.scripts.get(s).cloned().unwrap_or_default(), values };
                        used.insert(s.clone());
                        match of.read() {
                            Ok(_) => script = Some(Arc::new(of)),
                            Err(e) => {
                                let p = Problem { file: of.file, what: e.to_string() };
                                if !self.problems.contains(&p) {
                                    self.problems.push(p);
                                }
                            }
                        }
                    }
                    Value::Asset { file, name: symbol } => {
                        let of = kind.prefab.settings.iter().find(|s| s.name == name).map(|s| s.kind);
                        let model = settings.asset("model").and_then(|m| m.0);
                        if let Err(e) = self.has_asset(of, file.as_deref().or(model), symbol) {
                            self.problems.push(Problem { file: format!("places/{id}/place.json"), what: format!("{}: {name}: {e}", t.id) });
                        }
                    }
                    Value::Goods(all) => {
                        for (i, g) in all.iter().enumerate() {
                            let made = g.as_ref().map(|g| Good::new(g, &self.assets.items, &self.assets.scenes, &self.assets.messages)).transpose();
                            let made = made.unwrap_or_else(|e| {
                                self.problems.push(Problem { file: format!("places/{id}/place.json"), what: format!("{}: {name}: spot {}: {e}", t.id, i + 1) });
                                None
                            });
                            goods.push(made.map(|(mut g, own)| {
                                g.sold = format!("{id}.{}.{}", t.id, SOLD[i]);
                                if let Some((about, prompt)) = own {
                                    g.text = FIRST_NEW_TEXT_ID + words.len() as u16;
                                    g.prompt = g.text + 1;
                                    words.extend([(g.text, about), (g.prompt, prompt)].map(|(text_id, bytes)| TextOverride { text_id, type_pos: TEXTBOX_TYPE_BLACK << 4, bytes }));
                                }
                                g
                            }));
                        }
                    }
                    Value::Path(p) => {
                        paths.extend(place.paths.keys().position(|k| k == p).map(|i| (name, i)));
                    }
                    Value::Spawn(s) => {
                        spots.extend(place.spawns.get(s).map(|s| (name, (Vec3::from(s.at), s.facing.game_angle()))));
                    }
                    Value::Way { place, spawn } => {
                        // Not there if that place couldn't be read, which has been said.
                        ways.extend(self.entrance(place, spawn).map(|e| (name, e)));
                    }
                    _ => {}
                }
            }
            things.push(Arc::new(Thing { name: format!("{id}.{}", t.id), kind, at: Vec3::from(t.at), yaw: t.facing.game_angle(), when, rooms: of, settings, texts, ways, talks, paths, spots, goods, script }));
        }
        if !words.is_empty() {
            self.records.put(&keys::scene_texts(&file_of(id)), &SceneTexts { texts: words })?;
        }
        let assets = Arc::get_mut(&mut self.assets).context("the tables are in use")?;
        assets.facts.extend(project.info.facts.iter().map(|(n, f)| (n.clone(), *f)));
        for t in &things {
            for f in t.kind.prefab.facts {
                let name = t.fact(f.name);
                if let Ok((name, info)) = project.fact(kinds, id, &name) {
                    assets.facts.insert(name, info);
                }
            }
            // The lines said a first time only last as long as having talked to them does.
            for f in t.talks.values().flat_map(|t| &t.lines).filter_map(|l| l.once.as_ref()) {
                if let Some(info) = assets.facts.get(&t.fact(TALKED)).copied() {
                    assets.facts.insert(t.fact(f), info);
                }
            }
        }
        assets.things.insert(n, things);
        Ok(())
    }

    /// Whether the original has what a setting of this kind names; if not, what's like it.
    fn has_asset(&self, kind: Option<Kind>, file: Option<&str>, name: &str) -> Result<(), String> {
        let (what, prefix) = match kind {
            Some(Kind::Asset(Asset::Animation)) => ("animation", "anim/"),
            Some(Kind::Asset(Asset::Shape)) => ("shape", "col/"),
            _ => ("model", "mesh/"),
        };
        let file = file.ok_or_else(|| format!("which file is the {what} \"{name}\" in? There's no model to go by"))?;
        let whole = format!("{file}/{name}");
        let pack = &self.assets.pack.assets;
        if pack.contains(&format!("{prefix}{whole}")) {
            return Ok(());
        }
        // One of the world's own that's nothing but a fire has no mesh.
        if file == OWN && prefix == "mesh/" && self.assets.own_looks.contains_key(name) {
            return Ok(());
        }
        let all: Vec<String> = pack.names(prefix).iter().map(|n| n[prefix.len()..].to_string()).collect();
        // In another file, or spelled otherwise.
        let elsewhere = all.iter().find(|n| n.split_once('/').is_some_and(|(_, n)| n == name)).map(|n| format!("; it's {n}"));
        if file == OWN {
            let mine: Vec<String> = all.iter().filter(|n| n.starts_with("own/")).cloned().collect();
            return Err(format!("this world has no {what} \"{whole}\"{}", nearest(&whole, mine.iter())));
        }
        Err(format!("the original has no {what} \"{whole}\"{}", elsewhere.unwrap_or_else(|| nearest(&whole, all.iter()))))
    }

    /// Whether the original has the text `n`.
    fn has_text(&self, n: u16) -> bool {
        self.assets.messages.raw(n).is_some()
    }

    /// The conversation `name` as `thing` says it, its words added to the place's.
    fn talk(&mut self, project: &Project, kinds: &Catalogue, place: &str, thing: &kit_project::Thing, name: &str, words: &mut Vec<TextOverride>) -> Option<Talk> {
        let c = project.conversations.get(name)?;
        let mut wrong = false;
        let when = project.said_by(kinds, place, thing, c, &mut |_| wrong = true);
        if wrong {
            return None;
        }
        let first = FIRST_NEW_TEXT_ID + words.len() as u16;
        // A shopkeeper talks in the shop's own box, which stays open.
        let held = kinds.prefab(&thing.prefab)?.settings.iter().any(|s| s.kind == Kind::Goods);
        let mut say = |i: usize, what: String| self.problems.push(Problem { file: format!("conversations/{name}.json"), what: format!("{}: {what}", c.name(i)) });
        // The original's texts keep their numbers; ours count on from the place's last.
        let mut next = first;
        let mut ids = Vec::new();
        for (i, l) in c.lines.iter().enumerate() {
            if held && (l.gives.is_some() || l.choices.iter().any(|c| c.gives.is_some())) {
                say(i, "a shopkeeper can't give anything as they talk: sell it for 0 rupees, with \"left\": 1".into());
            }
            ids.push(match original_text(&l.says) {
                Some(n) => {
                    if self.assets.messages.raw(n).is_none() {
                        say(i, format!("the original has no text {n:#06x}"));
                    }
                    n
                }
                None => {
                    next += 1;
                    next - 1
                }
            });
        }
        for (i, &text_id) in ids.iter().enumerate() {
            match line_message(c, i, &ids) {
                Ok(Some(bytes)) => words.push(TextOverride { text_id, type_pos: TEXTBOX_TYPE_BLACK << 4, bytes }),
                Ok(None) => {}
                Err(e) => {
                    say(i, e.what);
                    words.push(TextOverride { text_id, type_pos: TEXTBOX_TYPE_BLACK << 4, bytes: message("").unwrap_or_default() });
                }
            }
        }
        Some(talk_of(c, &ids, when, kinds.prefab(&thing.prefab)?.acts, &self.assets.items))
    }

    /// The entrance to `place` at `spawn`.
    pub fn entrance(&self, place: &str, spawn: &str) -> Option<u16> {
        self.entrances.get(&(place.to_string(), spawn.to_string())).copied()
    }

    /// The place and the spawn the entrance `e` leads to.
    pub fn entered_by(&self, e: u16) -> Option<(&str, &str)> {
        let first = e.checked_sub(FIRST_ENTRANCE)? / LAYERS as u16 * LAYERS as u16 + FIRST_ENTRANCE;
        self.entrances.iter().find(|x| *x.1 == first).map(|((p, s), _)| (p.as_str(), s.as_str()))
    }

    /// The place with this number (`play.scene_id`).
    pub fn place(&self, scene_id: u16) -> Option<&str> {
        self.places.get(scene_id.checked_sub(FIRST_PLACE)? as usize).map(String::as_str)
    }

    /// Gives him what he starts with, on him or on the next free C button.
    fn start_with(&self, s: &mut SaveContext, name: &str) -> Result<()> {
        use crate::item::*;
        let Some(item) = self.starting_item(name) else { bail!("start: has: there's no item \"{name}\"") };
        item_give(s, None, item);
        match item {
            ITEM_SWORD_KOKIRI..=ITEM_SWORD_BIGGORON => s.equip_from_pause_menu(EQUIP_TYPE_SWORD, (item - ITEM_SWORD_KOKIRI) as u16 + 1),
            ITEM_SHIELD_DEKU..=ITEM_SHIELD_MIRROR => s.inventory_change_equipment(EQUIP_TYPE_SHIELD, (item - ITEM_SHIELD_DEKU) as u16 + 1),
            ITEM_TUNIC_KOKIRI..=ITEM_TUNIC_ZORA => s.inventory_change_equipment(EQUIP_TYPE_TUNIC, (item - ITEM_TUNIC_KOKIRI) as u16 + 1),
            ITEM_BOOTS_KOKIRI..=ITEM_BOOTS_HOVER => s.inventory_change_equipment(EQUIP_TYPE_BOOTS, (item - ITEM_BOOTS_KOKIRI) as u16 + 1),
            _ => {
                // (a bag comes with what goes in it, and that's what a C button takes)
                let item = if (ITEM_BOMB_BAG_20..=ITEM_BOMB_BAG_40).contains(&item) { ITEM_BOMB } else { item };
                let at = slot(item);
                if let (Some(&there), Some(b)) = (s.inventory.items.get(at), (0..3).find(|&b| s.equips.button_items[b + 1] == ITEM_NONE))
                    && there == item
                    && !s.equips.c_button_slots.contains(&(at as u8))
                {
                    s.equips.button_items[b + 1] = item;
                    s.equips.c_button_slots[b] = at as u8;
                }
            }
        }
        Ok(())
    }

    fn starting_item(&self, name: &str) -> Option<u8> {
        if name == "master_sword" {
            return Some(crate::item::ITEM_SWORD_MASTER);
        }
        self.assets.items.get_item(crate::item_names::given(name)?).map(|g| g.item_id)
    }

    /// What the story remembers as a new game starts: the items of the project's own that Link has.
    pub fn new_facts(&self, start: &NewGame) -> Facts {
        let own = start.has.iter().filter(|n| self.assets.items.is_own_name(n));
        Facts::saved(own.map(|n| (crate::own_items::fact(n), 1)).collect())
    }

    /// The save a new game starts with.
    pub fn new_game(&self, start: &NewGame) -> Result<SaveContext> {
        let e = self.entrance(&start.place, &start.spawn).with_context(|| format!("a new game can't start at \"{}\" in \"{}\"", start.spawn, start.place))?;
        let (adult, time) = (start.link == Age::Adult, start.time.game_clock());
        let mut s = if start.all_items { SaveContext::debug(e, adult, time) } else { SaveContext::new(e, adult, time) };
        if start.all_items {
            // (the debug save has 8 keys for every dungeon, and their maps: a locked door here is to be locked)
            s.inventory.dungeon_keys = [-1; 19];
            s.inventory.dungeon_items = [0; 20];
        } else {
            let hearts = start.hearts.clamp(1, 20) as i16 * 0x10;
            (s.health_capacity, s.health) = (hearts, hearts);
        }
        for name in start.has.iter().filter(|n| !self.assets.items.is_own_name(n)) {
            self.start_with(&mut s, name)?;
        }
        // File 2, as the file select made it (`Sram_InitSave`).
        s.file_num = 1;
        s.newf = *b"ZELDAZ";
        Ok(s)
    }

    fn add(&mut self, project: &Project, id: &str, place: &Place, original: &SceneTable) -> Result<()> {
        let file = format!("places/{id}/place.json");
        let of = match place.original.as_deref() {
            Some(o) => Some(like(original, o).with_context(|| format!("original: there's no place \"{o}\"{}", nearest_like(original, o)))?),
            None => None,
        };
        let model = match of {
            Some(_) => None,
            None => Some(place_model::read(&project.model_folder(id).context("no model")?)?),
        };
        self.notes.extend(model.iter().flat_map(|m| &m.notes).map(|n| Problem { file: format!("places/{id}/{}/level.json", place.model), what: n.clone() }));
        let mut scene_of = |what: &str, name: &str| {
            let found = like(original, name);
            if found.is_none() {
                self.problems.push(Problem { file: file.clone(), what: format!("{what}: the original has no place \"{name}\"{}", nearest_like(original, name)) });
            }
            found
        };
        // A place that says what it's like is like that, whatever its model says.
        let said = place.like.as_deref().and_then(|l| scene_of("like", l)).or(of);
        let plays = model.as_ref().filter(|_| said.is_none()).map(|m| m.plays.clone()).unwrap_or_default();
        let theme = model.as_ref().and_then(|m| like(original, m.theme.as_deref()?));
        let default = || like(original, DEFAULT_LIKE).context("the asset pack has no Kokiri Forest");
        let start = match said.or_else(|| like(original, plays.start_from.as_deref()?)).or(theme) {
            Some(s) => s,
            None => default()?,
        };
        let look = match place.light.as_deref().and_then(|l| scene_of("light", l)).or(said).or(theme) {
            Some(s) => s,
            None => default()?,
        };
        let music = match place.music.as_deref().or(plays.music.as_deref()) {
            None => Music::Own,
            Some("none") => Music::None,
            Some(m) => scene_of("music", m).map_or(Music::Own, Music::Of),
        };

        let spawns: Vec<Start> = if place.spawns.is_empty() {
            model.iter().map(|m| Start { name: DEFAULT_SPAWN.into(), at: m.start.0, yaw: m.start.1, walks_in: false, room: 0 }).collect()
        } else {
            place.spawns.iter().map(|(n, s)| Start { name: n.clone(), at: Vec3::from(s.at), yaw: s.facing.game_angle(), walks_in: s.walks_in, room: s.room }).collect()
        };
        for Start { name: n, at, .. } in &spawns {
            if at.abs().max_element() > i16::MAX as f32 {
                self.problems.push(Problem { file: file.clone(), what: format!("the spawn \"{n}\" is too far out: a place reaches {} units from its middle", i16::MAX) });
            }
        }

        let settings = Settings { hot: place.hot.or(plays.hot), sky: place.sky.or(plays.sky), time_passes: place.time_passes.or(plays.clock), sees: place.sees, haze: place.haze };
        let mut objects = Vec::new();
        for t in &place.things {
            let Some(k) = self.assets.overlays.kind(&t.prefab) else { continue };
            // What a shop sells is drawn from its own files.
            let sold = k.prefab.settings.iter().filter(|s| s.kind == Kind::Goods).filter_map(|s| t.settings.get(s.name)?.as_array()).flatten();
            let sold: Vec<String> = sold.filter_map(|g| kit_project::Good::read(g).ok()?).flat_map(|g| shop::objects(&g, &self.assets.items, original)).collect();
            for name in std::iter::once(&k.object).chain(k.needs).copied().chain(sold.iter().map(String::as_str)) {
                let o = original.object_id(name).with_context(|| format!("the asset pack has no {name}"))?;
                if !objects.contains(&o) {
                    objects.push(o);
                }
            }
        }
        let paths: Vec<Walk> = place.paths.values().map(|p| Walk { points: p.iter().map(|q| q.map(|c| c.round() as i16)).collect() }).collect();
        let draw_config = draw_config(of.map(|o| o.draw_config.as_str()), model.as_ref());
        self.write(id, model.as_ref(), &Sources { shape: of, start, look, music }, &spawns, &paths, &objects, settings)?;

        let assets = Arc::get_mut(&mut self.assets).context("the tables are in use")?;
        let t = &mut assets.scenes;
        let scene_id = FIRST_PLACE + t.scenes.len() as u16;
        t.scenes.push(SceneEntry { id: scene_id, file: file_of(id), enum_name: String::new(), draw_config, title_file: String::new() });
        let own = OwnPlace { flames: model.as_ref().map(|m| m.flames.clone()).unwrap_or_default(), copies: model.as_ref().map(|m| m.copies.clone()).unwrap_or_default(), shimmers: place.shimmers == Some(true) };
        assets.own_places.insert(scene_id, own);
        self.places.push(id.into());
        for (i, Start { name, .. }) in spawns.iter().enumerate() {
            let e = FIRST_ENTRANCE as usize + t.entrances.len();
            self.entrances.insert((id.into(), name.clone()), e as u16);
            let row = EntranceInfo {
                name: String::new(),
                scene: scene_id,
                spawn: i as u8,
                continue_bgm: false,
                title_card: false,
                end_trans_type: TRANS_TYPE_FADE_BLACK,
                start_trans_type: TRANS_TYPE_FADE_BLACK,
            };
            t.entrances.extend(std::iter::repeat_n(row, LAYERS));
        }
        // Which buttons work there (a shop's sword, a temple's Farore's Wind).
        let row = assets.interface.restrictions.iter().take_while(|r| r[0] != 0xFF).find(|r| r[0] as u16 == start.id).copied();
        if let Some([_, a, b, c]) = row {
            assets.hud_restrictions.insert(scene_id, [a, b, c]);
        }
        Ok(())
    }

    /// The place's records: a header for each game layer, and its rooms: its model's, or those of the
    /// original's place whose shape it takes.
    #[allow(clippy::too_many_arguments)]
    fn write(&self, id: &str, model: Option<&Model>, from: &Sources, spawns: &[Start], paths: &[Walk], objects: &[i16], settings: Settings) -> Result<()> {
        let pack = &self.assets.pack;
        let name = file_of(id);
        let start = pack.scene(&from.start.file)?;
        let look = pack.scene(&from.look.file)?;
        let shape = from.shape.map(|s| pack.scene(&s.file)).transpose()?;
        let music = match &from.music {
            Music::Of(m) => Some(pack.scene(&m.file)?),
            _ => None,
        };
        let collision = keys::scene_collision(&name, 0);
        let entries = spawns.iter().map(|s| ActorEntry { id: 0, pos: s.at.round().to_array().map(|c| c as i16), rot: [0, s.yaw, 0], params: if s.walks_in { WALKING_IN } else { STANDING } });
        let entries: Vec<ActorEntry> = entries.collect();
        let rooms = shape.as_ref().map(|o| o.layers[0].rooms.len()).or(model.map(|m| m.rooms.len())).unwrap_or(1);
        let mut layers = Vec::new();
        for l in 0..LAYERS {
            let (_, s) = start.layer(l);
            let (_, k) = look.layer(l);
            let sound = match (&from.music, &music) {
                (_, Some(m)) => m.layer(l).1.sound,
                (Music::None, _) => Some(SoundSettings { spec_id: s.sound.map_or(0, |s| s.spec_id), nature_ambience_id: NATURE_ID_NONE, seq_id: NA_BGM_NO_MUSIC as u8 }),
                _ => s.sound,
            };
            // (An original place's rooms are the same in every layer, but for what stands in them.)
            let of = shape.as_ref().map(|o| &o.layers[0]);
            layers.push(LayerData {
                header_offset: 0,
                collision: of.map_or(&collision, |o| &o.collision).clone(),
                spawns: entries.clone(),
                light_settings: k
                    .light_settings
                    .iter()
                    .map(|l| EnvLightSettings { fog_far: settings.sees.map_or(l.fog_far.min(FAR), |s| s.max(FAR)), fog_color: settings.haze.map_or(l.fog_color, |c| c.0), ..*l })
                    .collect(),
                // (a house's or a shop's painted walls are of its own shape: a place with another goes without)
                skybox: if of.is_none() && !is_sky(k.skybox.skybox_id) { SkyboxSettings { skybox_id: SKYBOX_NONE, ..k.skybox } } else { k.skybox },
                entrances: spawns.iter().enumerate().map(|(i, s)| Spawn { spawn: i as u8, room: if (s.room as usize) < rooms { s.room } else { 0 } }).collect(),
                exits: vec![],
                transition_actors: vec![],
                paths: paths.to_vec(),
                sound,
                // (Navi's reminders tell the original's story, "the Great Deku Tree is waiting": only its own places have them)
                c_up_elf_msg_num: of.map_or(0, |o| o.c_up_elf_msg_num),
                cutscene: None,
                rooms: (0..rooms).map(|r| keys::room(&name, 0, r)).collect(),
                notes: vec![],
                ..of.unwrap_or(s).clone()
            });
        }
        let draw_config = draw_config(shape.as_ref().map(|o| o.draw_config.as_str()), model);
        let scene = SceneData { name: name.clone(), id: FIRST_PLACE + self.assets.scenes.scenes.len() as u16, draw_config, layers };
        self.records.put(&keys::scene(&name), &scene)?;
        if let Some(o) = &shape {
            for (i, key) in o.layers[0].rooms.iter().enumerate() {
                let mut room = pack.room(key)?;
                self.settle(&mut room, o.layers[0].keep_object_id, objects, &settings);
                self.records.put(&keys::room(&name, 0, i), &room)?;
            }
            return Ok(());
        }
        let model = model.context("no model")?;
        let first = start.layers[0].rooms.first().map(|k| pack.room(k)).transpose()?;
        for (n, room) in model.rooms.iter().enumerate() {
            let mut room = RoomData { file: format!("place_{id}_room_{n}"), ..room.clone() };
            if let Some(r) = &first {
                room.behavior = r.behavior;
                room.lens_mode = r.lens_mode;
                room.disable_warp_songs = r.disable_warp_songs;
                room.echo = r.echo;
                room.time = r.time;
                room.wind = r.wind;
                room.skybox_disabled = r.skybox_disabled;
                room.sun_moon_disabled = r.sun_moon_disabled;
            }
            self.settle(&mut room, start.layers[0].keep_object_id, objects, &settings);
            self.records.put(&keys::room(&name, 0, n), &room)?;
        }
        self.records.put(&collision, &model.collision)
    }

    /// `room` with what the place's things need in place of what the original's did, and as the
    /// place says it is.
    fn settle(&self, room: &mut RoomData, keep: Option<i16>, objects: &[i16], settings: &Settings) {
        // Those already there with every place: the two keeps, and Link's own.
        let there = |o: &i16| [OBJECT_GAMEPLAY_KEEP, OBJECT_LINK_BOY, OBJECT_LINK_CHILD].contains(o) || Some(*o) == keep;
        room.objects = objects.iter().copied().filter(|o| !there(o)).collect();
        room.actors.clear();
        match settings.hot {
            Some(true) => room.behavior[1] = ROOM_ENV_HOT,
            Some(false) if room.behavior[1] == ROOM_ENV_HOT => room.behavior[1] = 0,
            _ => {}
        }
        if let Some(sky) = settings.sky {
            room.skybox_disabled = !sky;
        }
        if let Some(passes) = settings.time_passes {
            let [h, m, speed] = room.time.unwrap_or([0xFF, 0xFF, 0]);
            let running = speed != 0 && speed != 0xFF;
            room.time = Some([
                h,
                m,
                if !passes {
                    0
                } else if running {
                    speed
                } else {
                    CLOCK_SPEED
                },
            ]);
        }
    }
}

/// Where Link can start.
struct Start {
    name: String,
    at: Vec3,
    yaw: i16,
    walks_in: bool,
    room: u8,
}

/// The original's places a place takes from.
struct Sources<'a> {
    /// The one whose shape it has.
    shape: Option<&'a SceneEntry>,
    start: &'a SceneEntry,
    look: &'a SceneEntry,
    music: Music<'a>,
}

enum Music<'a> {
    /// The start's.
    Own,
    None,
    Of(&'a SceneEntry),
}

struct Settings {
    hot: Option<bool>,
    sky: Option<bool>,
    time_passes: Option<bool>,
    sees: Option<i16>,
    haze: Option<Color>,
}

/// A place of the original by its scene file (`spot04`) or its name (`kokiri_forest`).
pub fn like<'a>(t: &'a SceneTable, name: &str) -> Option<&'a SceneEntry> {
    t.scenes.iter().find(|s| scene_name(&s.file) == name || place_name(s) == name)
}

/// Whether a skybox is a sky, rather than a room's walls.
fn is_sky(id: u8) -> bool {
    [SKYBOX_NORMAL_SKY, SKYBOX_OVERCAST_SUNSET, SKYBOX_CUTSCENE_MAP, SKYBOX_UNSET_1D].contains(&id)
}

fn nearest_like(t: &SceneTable, name: &str) -> String {
    let names: Vec<String> = t.scenes.iter().flat_map(|s| [scene_name(&s.file).to_string(), place_name(s)]).filter(|n| !n.is_empty()).collect();
    kit_project::nearest(name, names.iter())
}

fn scene_name(file: &str) -> &str {
    file.strip_suffix("_scene").unwrap_or(file)
}

/// What the project calls it: `kokiri_forest`.
pub fn place_name(s: &SceneEntry) -> String {
    s.enum_name.strip_prefix("SCENE_").unwrap_or_default().to_ascii_lowercase()
}

/// When a project last changed: the newest of its files, but for the textures (the builder writes
/// `level.json` last).
pub fn changed(project: &Path) -> Option<std::time::SystemTime> {
    let mut newest = None;
    let mut look = |p: &Path| newest = newest.max(std::fs::metadata(p).and_then(|m| m.modified()).ok());
    look(&project.join("project.json"));
    // The folder too: a conversation taken away changes only that.
    look(&project.join("conversations"));
    for e in std::fs::read_dir(project.join("conversations")).into_iter().flatten().flatten() {
        look(&e.path());
    }
    look(&project.join("scripts"));
    for e in std::fs::read_dir(project.join("scripts")).into_iter().flatten().flatten() {
        look(&e.path());
    }
    for e in std::fs::read_dir(project.join("places")).into_iter().flatten().flatten() {
        look(&e.path().join("place.json"));
        for m in std::fs::read_dir(e.path()).into_iter().flatten().flatten() {
            look(&m.path().join("level.json"));
        }
    }
    newest
}
