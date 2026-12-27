//! The controls the world's panels are made of: choosing something by a part of its name, saying when
//! something holds, and one for each kind of setting a thing can have.

use std::sync::Arc;

use eframe::egui::{self, Color32, Id, RichText, Vec2};
use kit_project::condition::Compare;
use kit_project::{Age, Asset, Board, Condition, FactInfo, Good, HIGHEST_PRICE, Kind, SHELF_SPOTS, Setting, TimeOfDay};
use kit_world::message_text;
use serde_json::Value;

use super::super::icons::Icon;
use super::super::style::{self, ACCENT, BAD, FAINT, MUTED, TEXT, WARN};
use super::super::widgets;
use crate::text_box::TextBoxes;
use crate::world::World;

/// What the original has to name: its models and such as the pack calls them (`skel/…`), and its
/// places by name and by what they're called in a list.
#[derive(Default)]
pub struct Original {
    pub assets: Vec<String>,
    pub places: Vec<(String, String)>,
}

impl Original {
    pub fn read() -> Result<Original, String> {
        let pack = kit_world::pack::GamePack::open_default().map_err(|e| format!("{e:#}"))?;
        let mut assets: Vec<String> = ["skel/", "mesh/", "anim/", "col/"].iter().flat_map(|p| pack.assets.names(p).iter().map(|n| n.to_string()).collect::<Vec<_>>()).collect();
        // Link's own moves aren't for other models, and a place's ground is no use to a thing.
        assets.retain(|n| !(n.contains("/gPlayerAnim_") || n.starts_with("col/") && n.contains("_scene/")));
        assets.sort();
        let table = pack.scene_table().map_err(|e| format!("{e:#}"))?;
        let mut places: Vec<(String, String)> = table
            .scenes
            .iter()
            .filter(|s| !s.file.is_empty())
            .map(|s| {
                let name = s.enum_name.strip_prefix("SCENE_").unwrap_or(s.file.trim_end_matches("_scene")).to_ascii_lowercase();
                let shown = super::marks::title(&name);
                (name, shown)
            })
            .collect();
        places.sort();
        Ok(Original { assets, places })
    }
}

/// Where a control is: what its names are of.
pub struct Here<'a> {
    pub world: &'a World,
    pub original: &'a Original,
    /// The places its short names of facts are looked for in: the one it's in, or for a conversation
    /// those of the people who say it.
    pub places: Vec<&'a str>,
    /// In a conversation, the kinds of those who say it: `me` is any of them.
    pub me: Vec<&'static kit_project::Prefab>,
}

/// Something to choose.
#[derive(Clone)]
pub struct Opt {
    pub value: String,
    pub text: String,
    /// What it is.
    pub about: String,
}

impl Opt {
    pub fn plain(value: &str) -> Opt {
        Opt { value: value.into(), text: value.into(), about: String::new() }
    }
    pub fn about(value: &str, about: impl Into<String>) -> Opt {
        Opt { value: value.into(), text: value.into(), about: about.into() }
    }
    fn of(value: &str, text: &str) -> Opt {
        Opt { value: value.into(), text: text.into(), about: String::new() }
    }
}

pub enum Picked {
    One(String),
    /// None of them: a new one of this name.
    New(String),
}

/// A button showing `shown` that opens a list to choose from, searched by typing. With `make`, what's
/// typed can be made new: what that's called.
pub fn pick(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, shown: &str, faint: bool, w: f32, make: Option<&str>, options: impl FnOnce() -> Vec<Opt>) -> Option<Picked> {
    let id = ui.id().with(("pick", id));
    let text = RichText::new(shown).color(if faint { FAINT } else { TEXT }).size(12.5);
    let r = ui.add(
        egui::Button::new((egui::AtomExt::atom_shrink(text, true), egui::Atom::grow(), RichText::new("⏷").color(MUTED).size(10.0)))
            .min_size(Vec2::new(w, 24.0))
            .wrap_mode(egui::TextWrapMode::Truncate),
    );
    let mut out = None;
    let query_id = id.with("query");
    if r.clicked() {
        ui.data_mut(|d| d.insert_temp(query_id, String::new()));
    }
    egui::Popup::from_toggle_button_response(&r).id(id).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(w.clamp(260.0, 380.0));
        let mut q: String = ui.data(|d| d.get_temp(query_id)).unwrap_or_default();
        let search = widgets::search(ui, &mut q, if make.is_some() { "Search, or name a new one" } else { "Search" });
        if ui.memory(|m| m.focused().is_none()) {
            search.request_focus();
        }
        let words: Vec<String> = q.to_lowercase().split_whitespace().map(str::to_string).collect();
        let mut all = options();
        all.retain(|o| {
            let s = format!("{} {} {}", o.value, o.text, o.about).to_lowercase();
            words.iter().all(|w| s.contains(w))
        });
        // the ones whose own names start so first
        if let Some(w) = words.first() {
            all.sort_by_key(|o| !o.text.to_lowercase().starts_with(w));
        }
        let new = make.map(|what| (what, kit_project::names::as_id(&q))).filter(|(_, n)| !n.is_empty() && !all.iter().any(|o| o.value == *n));
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        if let Some((what, n)) = &new
            && (ui.add(egui::Button::new(RichText::new(format!("+ New {what} \"{n}\"")).color(ACCENT))).clicked() || enter && all.is_empty())
        {
            out = Some(Picked::New(n.clone()));
        }
        if let Some(o) = all.first().filter(|_| enter && !words.is_empty()) {
            out = Some(Picked::One(o.value.clone()));
        }
        if all.is_empty() && new.is_none() {
            widgets::hint(ui, if make.is_some() { "None yet: type a name for a new one." } else { "Nothing matches." });
        }
        let h = 24.0;
        egui::ScrollArea::vertical().max_height(320.0).auto_shrink([false, true]).show_rows(ui, h, all.len(), |ui, rows| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for o in &all[rows] {
                if opt_row(ui, o, h, o.value == shown).clicked() {
                    out = Some(Picked::One(o.value.clone()));
                }
            }
        });
        ui.data_mut(|d| d.insert_temp(query_id, q));
        if out.is_some() {
            ui.close();
        }
    });
    out
}

fn opt_row(ui: &mut egui::Ui, o: &Opt, h: f32, on: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h + 4.0), egui::Sense::click());
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    if resp.hovered() || on {
        p.rect_filled(rect, 5.0, if on { style::soft(ACCENT, 0.14) } else { style::RAISED });
    }
    let g = p.layout_no_wrap(o.text.clone(), egui::FontId::proportional(12.5), if on { ACCENT } else { TEXT });
    let x = rect.left() + 8.0;
    let gw = g.size().x;
    p.galley(egui::pos2(x, rect.center().y - g.size().y / 2.0), g, TEXT);
    p.text(egui::pos2(x + gw + 10.0, rect.center().y), egui::Align2::LEFT_CENTER, &o.about, egui::FontId::proportional(11.5), FAINT);
    if o.about.is_empty() { resp } else { resp.on_hover_text(&o.about) }
}

/// The names of a list, which mean something to a reader as they are.
fn names(list: &[&str]) -> Vec<Opt> {
    list.iter().map(|n| Opt::of(n, &n.replace('_', " "))).collect()
}

/// `Some` once with what `ask` was answered with: for what's only typed until it's let go of.
pub fn name_field(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, name: &str, w: f32) -> Option<String> {
    let id = ui.id().with(("name", id));
    let mut text = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| name.to_string());
    let r = ui.add(
        egui::TextEdit::singleline(&mut text)
            .font(egui::FontId::monospace(12.5))
            .desired_width(w)
            .min_size(Vec2::new(0.0, 24.0))
            .vertical_align(egui::Align::Center)
            .margin(egui::Margin::symmetric(6, 4)),
    );
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, text));
        return None;
    }
    ui.data_mut(|d| d.remove_temp::<String>(id));
    let to = kit_project::names::as_id(&text);
    (r.lost_focus() && !ui.input(|i| i.key_pressed(egui::Key::Escape)) && !to.is_empty() && to != name).then_some(to)
}

// ---- conditions ------------------------------------------------------------------------------------

/// Everything a condition here can ask, each written as a condition.
fn questions(here: &Here) -> Vec<Opt> {
    let w = here.world;
    let mut out: Vec<Opt> = vec![];
    for k in &here.me {
        for f in k.facts {
            let v = format!("me.{}", f.name);
            if !out.iter().any(|o| o.value == v) {
                out.push(Opt::about(&v, format!("whoever says it: {}", f.about)));
            }
        }
    }
    out.extend(w.project.info.facts.keys().map(|f| Opt::about(f, "a fact of the story's")));
    let short = if let [one] = here.places[..] { Some(one) } else { None };
    let mut others = vec![];
    for (id, p) in &w.project.places {
        for t in &p.things {
            for f in w.kinds.prefab(&t.prefab).map_or(&[][..], |k| k.facts) {
                if short == Some(id) {
                    out.push(Opt::about(&format!("{}.{}", t.id, f.name), f.about));
                } else {
                    others.push(Opt::about(&format!("{id}.{}.{}", t.id, f.name), f.about));
                }
            }
        }
    }
    let o = |v: &str, t: &str| Opt { value: v.into(), text: t.into(), about: v.into() };
    out.extend([o("child", "Link is a child"), o("adult", "Link is an adult"), o("day", "It's day"), o("night", "It's night"), o("time from 18:00 to 21:00", "It's between two times")]);
    out.extend(others);
    out.extend(w.kinds.has.iter().map(|i| o(&format!("has {i}"), &format!("Link has {}", i.replace('_', " ")))));
    out.extend(w.kinds.wears.iter().map(|i| o(&format!("wears {i}"), &format!("Link wears {}", i.replace('_', " ")))));
    out
}

/// A question as a reader has it.
fn in_words(c: &Condition) -> String {
    match c {
        Condition::Link(Age::Child) => "Link is a child".into(),
        Condition::Link(Age::Adult) => "Link is an adult".into(),
        Condition::Day => "It's day".into(),
        Condition::Night => "It's night".into(),
        Condition::Time(..) => "It's between".into(),
        Condition::Has(i) => format!("Link has {}", i.replace('_', " ")),
        Condition::Wears(i) => format!("Link wears {}", i.replace('_', " ")),
        Condition::Fact(f, _) => f.clone(),
        c => c.to_string(),
    }
}

pub fn time_field(ui: &mut egui::Ui, t: &mut TimeOfDay) -> egui::Response {
    let mut m = t.minutes();
    let show = |m: f64, _: std::ops::RangeInclusive<usize>| format!("{:02}:{:02}", m as u32 / 60, m as u32 % 60);
    let r = ui.add(egui::DragValue::new(&mut m).range(0..=24 * 60 - 1).speed(3.0).custom_formatter(show).custom_parser(|s| s.trim().parse::<TimeOfDay>().ok().map(|t| t.minutes() as f64)));
    if r.changed() {
        *t = TimeOfDay::new(m / 60, m % 60).unwrap_or_default();
    }
    r
}

/// `v` as a group: one is no group, and none is nothing.
fn grouped(mut v: Vec<Condition>, all: bool) -> Option<Condition> {
    match v.len() {
        0 => None,
        1 => v.pop(),
        _ if all => Some(Condition::All(v)),
        _ => Some(Condition::Any(v)),
    }
}

/// `c`'s parts and whether all of them have to hold, if it's a group.
fn parts(c: Condition) -> Result<(Vec<Condition>, bool), Condition> {
    match c {
        Condition::All(v) => Ok((v, true)),
        Condition::Any(v) => Ok((v, false)),
        c => Err(c),
    }
}

/// One part of a condition, and what's inside it: what it is now, if it's still there.
fn part(ui: &mut egui::Ui, id: Id, here: &Here, c: Condition) -> Option<Condition> {
    let (mut not, inner) = if let Condition::Not(i) = c { (true, *i) } else { (false, c) };
    let mut gone = false;
    let not_chip = |ui: &mut egui::Ui, not: &mut bool| {
        if widgets::chip(ui, "not", None, *not).on_hover_text("Turns it round: it holds when this doesn't").clicked() {
            *not = !*not;
        }
    };
    let inner = match parts(inner) {
        Ok((v, all)) => {
            let frame = egui::Frame::new().stroke(egui::Stroke::new(1.0, style::LINE2)).corner_radius(7.0).inner_margin(6.0);
            let r = frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    not_chip(ui, &mut not);
                    gone = remove(ui);
                });
                group(ui, id, here, v, all)
            });
            r.inner?
        }
        Err(mut one) => {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                not_chip(ui, &mut not);
                // from the right, so that the choice has what the others leave
                let rest = Vec2::new(ui.available_width(), 24.0);
                ui.allocate_ui_with_layout(rest, egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    gone = remove(ui);
                    match &mut one {
                        Condition::Time(a, b) => {
                            time_field(ui, b).on_hover_text("To (over midnight if that's earlier)");
                            time_field(ui, a).on_hover_text("From");
                        }
                        Condition::Fact(_, than) => match than {
                            Some((cmp, n)) => {
                                let mut on = Some(*cmp);
                                ui.add(egui::DragValue::new(n).speed(0.1));
                                egui::ComboBox::from_id_salt(id.with("cmp")).selected_text(cmp.sign()).width(38.0).show_ui(ui, |ui| {
                                    for (k, sign) in Compare::ALL {
                                        ui.selectable_value(&mut on, Some(k), sign);
                                    }
                                    ui.selectable_value(&mut on, None, "isn't 0");
                                });
                                *than = on.map(|c| (c, *n));
                            }
                            None => {
                                if ui.add(egui::Button::new(RichText::new("=").color(FAINT)).min_size(Vec2::splat(20.0))).on_hover_text("Compare it with a number").clicked() {
                                    *than = Some((Compare::AtLeast, 1));
                                }
                            }
                        },
                        _ => {}
                    }
                    let w = ui.available_width().max(60.0);
                    if let Some(Picked::One(s)) = pick(ui, id, &in_words(&one), false, w, None, || questions(here))
                        && let Ok(n) = s.parse()
                    {
                        one = n;
                    }
                });
            });
            one
        }
    };
    (!gone).then(|| if not { Condition::Not(Box::new(inner)) } else { inner })
}

pub fn remove(ui: &mut egui::Ui) -> bool {
    widgets::icon_button(ui, Icon::Trash, 20.0, false).on_hover_text("Take it out").clicked()
}

/// The parts of a group, whether all or any of them have to hold, and one more to add.
fn group(ui: &mut egui::Ui, id: Id, here: &Here, v: Vec<Condition>, mut all: bool) -> Option<Condition> {
    widgets::segmented(ui, &mut all, &[(true, "All of these"), (false, "Any of these")]);
    let mut v: Vec<Condition> = v.into_iter().enumerate().filter_map(|(k, c)| part(ui, id.with(k), here, c)).collect();
    if let Some(Picked::One(s)) = pick(ui, id.with("more"), "+ one more", true, 110.0, None, || questions(here))
        && let Ok(c) = s.parse()
    {
        v.push(c);
    }
    grouped(v, all)
}

/// When something holds: built by choosing, or typed as it's written in the file. `none` is what it
/// means that there's nothing.
pub fn condition(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, here: &Here, c: &mut Option<Condition>, none: &str) {
    let id = ui.id().with(("condition", id));
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        *c = match c.take().map(parts) {
            None => match pick(ui, id, none, true, ui.available_width(), None, || questions(here)) {
                Some(Picked::One(s)) => s.parse().ok(),
                _ => None,
            },
            Some(Ok((v, all))) => group(ui, id, here, v, all),
            Some(Err(one)) => part(ui, id.with(0), here, one).map(|one| {
                let mut more = None;
                ui.horizontal(|ui| {
                    for (word, all) in [("and…", true), ("or…", false)] {
                        if let Some(Picked::One(s)) = pick(ui, id.with(word), word, true, 64.0, None, || questions(here)) {
                            more = s.parse::<Condition>().ok().map(|c| (c, all));
                        }
                    }
                });
                match more {
                    Some((c, all)) => grouped(vec![one.clone(), c], all).unwrap_or(one),
                    None => one,
                }
            }),
        };
        if let Some(now) = c {
            typed(ui, id.with("typed"), here, now);
        }
    });
}

/// A condition as it's written, to type.
fn typed(ui: &mut egui::Ui, id: Id, here: &Here, c: &mut Condition) {
    let mut text = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| c.to_string());
    let r = ui.add(
        egui::TextEdit::multiline(&mut text)
            .id(id.with("edit"))
            .font(egui::FontId::monospace(11.5))
            .desired_rows(1)
            .desired_width(ui.available_width())
            .margin(egui::Margin::symmetric(6, 4))
            .text_color(MUTED),
    );
    let r = r.on_hover_text("As it's written in the file: it can be typed too. and, or, not, ( ), child, adult, day, night, time from 18:00 to 21:00, has bow, wears bunny_hood, gate.open, eggs >= 3");
    if r.has_focus() {
        match text.parse::<Condition>() {
            Ok(n) => *c = n,
            Err(e) => {
                ui.label(RichText::new(e).size(11.5).color(BAD));
            }
        }
        ui.data_mut(|d| d.insert_temp(id, text));
    } else {
        ui.data_mut(|d| d.remove_temp::<String>(id));
    }
    // a fact that isn't there is the one mistake choosing can't make
    let mut names = vec![];
    c.clone().facts_mut(&mut |n| names.push(n.clone()));
    for n in names.iter().filter(|n| !n.starts_with("me.")) {
        if let Some(e) = here.places.iter().find_map(|p| here.world.project.fact(&here.world.kinds, p, n).err()) {
            ui.label(RichText::new(e).size(11.5).color(WARN));
        }
    }
}

// ---- words -----------------------------------------------------------------------------------------

/// The words as the message box shows them, or what's wrong with them.
pub fn boxes(ui: &mut egui::Ui, tb: &mut Option<TextBoxes>, words: Result<Vec<u8>, String>, board: Board) {
    let bytes = match words {
        Ok(b) => b,
        Err(e) => {
            ui.label(RichText::new(format!("The message box can't show it: {e}")).size(11.5).color(BAD));
            return;
        }
    };
    for w in message_text::layout_warnings(&bytes, "Link") {
        ui.label(RichText::new(format!("Too long: {w}")).size(11.5).color(WARN));
    }
    let Some(tb) = tb else { return };
    let drawn = tb.words(bytes, if board == Board::Sign { 1 } else { 0 });
    show_boxes(ui, drawn);
}

/// One of the original's texts.
pub fn original_boxes(ui: &mut egui::Ui, tb: &mut Option<TextBoxes>, text: u16) {
    let Some((tb, table)) = tb.as_mut().and_then(|tb| tb.table.clone().map(|t| (tb, t))) else { return };
    if table.entry(text).is_none() {
        ui.label(RichText::new(format!("The original has no text {text:#06x}")).size(11.5).color(WARN));
        return;
    }
    let key = crate::text_box::boxes_key(&table, &[text]);
    show_boxes(ui, tb.boxes(&table, text, key, 24));
}

fn show_boxes(ui: &mut egui::Ui, drawn: Option<Vec<crate::text_box::Drawn>>) {
    let Some(drawn) = drawn else {
        ui.ctx().request_repaint();
        return;
    };
    let w = ui.available_width().min(300.0);
    for d in &drawn {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, d.size.y * w / d.size.x), egui::Sense::hover());
        ui.painter().image(d.texture, rect, d.uv, Color32::WHITE);
    }
}

/// The codes words can have, for a hint.
pub const CODES: &str = "An empty line starts a new box. {NAME} is the player's name; {COLOR:RED} … {COLOR:DEFAULT} (RED, ADJUSTABLE, BLUE, LIGHTBLUE, PURPLE, YELLOW, BLACK); {ORIGINAL:0x5019} alone is one of the original's texts. Buttons: [A] [B] [C] [Z] [R] [C-Up] …";

pub fn words_field(ui: &mut egui::Ui, text: &mut String, hint: &str) -> egui::Response {
    let rows = text.lines().count().clamp(2, 12);
    ui.add(egui::TextEdit::multiline(text).desired_rows(rows).desired_width(ui.available_width()).hint_text(RichText::new(hint).color(FAINT))).on_hover_text(CODES)
}

// ---- settings --------------------------------------------------------------------------------------

/// Something a control wants done that isn't the thing's own to change.
pub enum Ask {
    /// Opens the conversation, made if there's none of the name.
    Talk(String),
    /// Draws a path for this setting.
    Walk(&'static str),
    /// Opens the script, made if there's none of the name.
    Script(String),
    Place(String),
}

/// The ways into the places there are.
pub fn ways(w: &World) -> Vec<Opt> {
    let mut out = vec![];
    for (id, p) in &w.project.places {
        if p.spawns.is_empty() {
            out.push(Opt::plain(id));
        }
        for s in p.spawns.keys() {
            out.push(Opt::plain(&format!("{id}.{s}")));
        }
    }
    out
}

/// The control for a setting: `v` is what the thing gives it, `None` if it's left out. `all` are the
/// thing's settings.
pub fn setting(ui: &mut egui::Ui, here: &Here, tb: &mut Option<TextBoxes>, s: &Setting, v: &mut Option<Value>, all: &std::collections::BTreeMap<String, Value>) -> Option<Ask> {
    let mut ask = None;
    let w = ui.available_width();
    let text = |v: &Option<Value>| v.as_ref().and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let now = text(v);
    // choosing one of a list, or none of them
    let choose = |ui: &mut egui::Ui, v: &mut Option<Value>, none: &str, w: f32, make: Option<&str>, options: &dyn Fn() -> Vec<Opt>| -> Option<String> {
        let mut new = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let shown = if v.is_some() {
                now.as_str()
            } else if s.needed {
                "choose…"
            } else {
                none
            };
            let clear = v.is_some() && !s.needed;
            match pick(ui, s.name, shown, v.is_none(), w - if clear { 24.0 } else { 0.0 }, make, options) {
                Some(Picked::One(o)) => *v = Some(o.into()),
                Some(Picked::New(n)) => {
                    *v = Some(n.clone().into());
                    new = Some(n);
                }
                None => {}
            }
            if clear && remove(ui) {
                *v = None;
            }
        });
        new
    };
    match s.kind {
        Kind::YesNo(left_out) => {
            let mut on = v.as_ref().and_then(Value::as_bool).unwrap_or(left_out);
            let shown = if on { "yes" } else { "no" };
            if widgets::toggle(ui, &mut on, shown).changed() {
                *v = (on != left_out).then_some(on.into());
            }
        }
        Kind::Number(from, to, left_out) => {
            let mut n = v.as_ref().and_then(Value::as_f64).or(left_out.map(|n| n as f64));
            let was = n;
            ui.horizontal(|ui| {
                if left_out.is_none() {
                    let mut on = n.is_some();
                    let shown = if on { "" } else { "none" };
                    if widgets::toggle(ui, &mut on, shown).changed() {
                        n = on.then_some((from as f64).max(5.0).min(to as f64));
                    }
                }
                if let Some(n) = &mut n {
                    let whole = to - from >= 14.0;
                    let speed = if whole { ((to - from) as f64 / 400.0).clamp(0.05, 2.0) } else { 0.01 };
                    ui.add(egui::DragValue::new(n).range(from..=to).speed(speed).max_decimals(if from < 0.01 && from > 0.0 { 4 } else { 1 }));
                }
            });
            if n != was {
                // whole numbers are written so
                let n = n.map(|n| (n * 10000.0).round() / 10000.0).filter(|n| left_out != Some(*n as f32));
                *v = n.map(|n| if n.fract() == 0.0 { Value::from(n as i64) } else { Value::from(n) });
            }
        }
        Kind::Choice(names) => {
            let mut k = names.iter().position(|n| *n == now).unwrap_or(0);
            let list: Vec<(usize, &str)> = names.iter().copied().enumerate().collect();
            let changed = if names.len() <= 3 {
                widgets::segmented(ui, &mut k, &list)
            } else {
                let was = k;
                egui::ComboBox::from_id_salt(s.name).selected_text(names[k]).width(w).show_ui(ui, |ui| list.iter().for_each(|(i, n)| drop(ui.selectable_value(&mut k, *i, *n))));
                k != was
            };
            if changed {
                *v = (k != 0).then(|| names[k].into());
            }
        }
        Kind::When => {
            let mut c = now.parse::<Condition>().ok();
            if c.is_none() && !now.is_empty() {
                ui.label(RichText::new(format!("\"{now}\" makes no sense")).size(11.5).color(BAD));
            }
            let was = c.clone();
            condition(ui, s.name, here, &mut c, if s.needed { "choose when…" } else { "never by itself" });
            if c != was {
                *v = c.map(|c| c.to_string().into());
            }
        }
        Kind::Item => drop(choose(ui, v, "nothing", w, None, &|| names(&here.world.kinds.items))),
        Kind::Drop => drop(choose(ui, v, "nothing", w, None, &|| names(&here.world.kinds.drops))),
        Kind::Loot => drop(choose(ui, v, "something by chance", w, None, &|| std::iter::once(Opt::plain("nothing")).chain(names(&here.world.kinds.drops)).chain(names(&here.world.kinds.mixes)).collect())),
        Kind::Text(board) => {
            let mut t = now.clone();
            if words_field(ui, &mut t, if s.needed { "Words" } else { "Nothing" }).changed() {
                *v = (!t.is_empty()).then(|| t.clone().into());
            }
            match kit_project::conversation::original_text(&t) {
                Some(n) => original_boxes(ui, tb, n),
                None if !t.is_empty() => boxes(ui, tb, kit_world::things::message(&t).map_err(|e| e.what), board),
                None => {}
            }
        }
        Kind::Talk => {
            let there = here.world.project.conversations.contains_key(&now);
            if let Some(n) = choose(ui, v, "nothing", w, Some("conversation"), &|| here.world.project.conversations.keys().map(|c| Opt::plain(c)).collect()) {
                ask = Some(Ask::Talk(n));
            }
            if v.is_some() && widgets::button(ui, None, if there { "Open the conversation" } else { "Make it" }, Some(w), false).clicked() {
                ask = Some(Ask::Talk(now.clone()));
            }
        }
        Kind::Path => {
            let place = here.world.place();
            choose(ui, v, "none", w, None, &|| place.paths.keys().map(|c| Opt::plain(c)).collect());
            if v.is_none() && widgets::button(ui, Some(Icon::Path), "Draw one", Some(w), false).clicked() {
                ask = Some(Ask::Walk(s.name));
            }
        }
        Kind::Spawn => {
            let place = here.world.place();
            choose(ui, v, "none", w, None, &|| place.spawns.keys().map(|c| Opt::plain(c)).collect());
        }
        Kind::Way => {
            choose(ui, v, "nowhere", w, None, &|| ways(here.world));
            let to = now.split('.').next().unwrap_or_default();
            if here.world.project.places.contains_key(to) && widgets::button(ui, None, &format!("Go to {to}"), Some(w), false).clicked() {
                ask = Some(Ask::Place(to.into()));
            }
        }
        Kind::Color(left_out) => {
            let mut c = now.parse().unwrap_or(kit_project::Color(left_out));
            if ui.color_edit_button_srgb(&mut c.0).changed() {
                *v = (c.0 != left_out).then(|| c.to_string().into());
            }
        }
        Kind::Size(left_out) => {
            let mut size: [f32; 3] = v.as_ref().and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or(left_out);
            let was = size;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (n, p) in size.iter_mut().zip(["w ", "h ", "d "]) {
                    ui.add(egui::DragValue::new(n).prefix(p).range(1.0..=20000.0).speed(2.0).max_decimals(0));
                }
            });
            if size != was {
                *v = (size != left_out).then(|| Value::from(size.map(|n| n.round() as i64).to_vec()));
            }
        }
        Kind::Script => {
            let there = here.world.project.scripts.contains_key(&now);
            if let Some(n) = choose(ui, v, "none", w, Some("script"), &|| here.world.project.scripts.keys().map(|c| Opt::plain(c)).collect()) {
                ask = Some(Ask::Script(n));
            }
            if v.is_some() && widgets::button(ui, None, if there { "Open it in VS Code" } else { "Make it" }, Some(w), false).clicked() {
                ask = Some(Ask::Script(now.clone()));
            }
        }
        Kind::Asset(of) => {
            let file = all.get("model").and_then(Value::as_str).and_then(|m| m.split('/').next()).unwrap_or_default().to_string();
            choose(ui, v, "none", w, None, &|| assets(here.original, of, &file));
        }
        Kind::Values => values(ui, v),
        Kind::Goods => goods(ui, here, tb, v),
    }
    ask
}

fn assets(original: &Original, of: Asset, model: &str) -> Vec<Opt> {
    let mut out: Vec<Opt> = vec![];
    let jointed = |n: &str| original.assets.binary_search_by(|a| a.as_str().cmp(&format!("skel/{n}"))).is_ok();
    for (kind, name) in original.assets.iter().filter_map(|n| n.split_once('/')) {
        match (of, kind) {
            (Asset::Model, "skel") => out.push(Opt::about(name, "can be animated")),
            (Asset::Model, "mesh") if !jointed(name) => out.push(Opt::plain(name)),
            (Asset::Animation, "anim") => out.push(match name.split_once('/') {
                Some((f, a)) if f == model => Opt::about(a, "its model's"),
                _ => Opt::plain(name),
            }),
            (Asset::Shape, "col") => out.push(Opt::plain(name)),
            _ => {}
        }
    }
    out.sort_by_key(|o| of == Asset::Animation && o.about.is_empty());
    out
}

/// Names and values of the project's own, a row each.
fn values(ui: &mut egui::Ui, v: &mut Option<Value>) {
    let mut rows = v.as_ref().and_then(Value::as_object).cloned().unwrap_or_default();
    let was = rows.clone();
    let half = (ui.available_width() - 32.0) / 2.0;
    for (name, value) in was.iter() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if let Some(to) = name_field(ui, ("value", name), name, half).filter(|to| !was.contains_key(to)) {
                rows.remove(name);
                rows.insert(to, value.clone());
            }
            let mut text = value.as_str().map_or_else(|| value.to_string(), str::to_string);
            if ui.add(egui::TextEdit::singleline(&mut text).font(egui::FontId::monospace(12.0)).desired_width(half)).on_hover_text("A number, true or false, or a word").changed() {
                let t = text.trim();
                let plain = serde_json::from_str::<Value>(t).ok().filter(|v| !v.is_string());
                rows.insert(name.clone(), plain.unwrap_or_else(|| text.clone().into()));
            }
            if remove(ui) {
                rows.remove(name);
            }
        });
    }
    if ui.button("+ value").on_hover_text("The script has it as me.values.name").clicked() {
        rows.insert(kit_project::names::free_id("value", |s| was.contains_key(s)), 1.into());
    }
    if rows != was {
        *v = (!rows.is_empty()).then_some(Value::Object(rows));
    }
}

/// A shop's shelves: the two rows as Link sees them, and what's in the spot chosen.
fn goods(ui: &mut egui::Ui, here: &Here, tb: &mut Option<TextBoxes>, v: &mut Option<Value>) {
    let list = v.as_ref().and_then(Value::as_array).cloned().unwrap_or_default();
    let mut spots: Vec<Option<Good>> = vec![];
    for (i, g) in list.iter().enumerate() {
        match Good::read(g) {
            Ok(g) => spots.push(g),
            Err(e) => {
                ui.label(RichText::new(format!("Spot {}: {e}", i + 1)).size(11.5).color(BAD));
                return;
            }
        }
    }
    spots.resize(spots.len().max(SHELF_SPOTS), None);
    let was = spots.clone();
    let id = ui.id().with("spot");
    let mut on: usize = ui.data(|d| d.get_temp(id)).unwrap_or(0);
    let row = SHELF_SPOTS / 2;
    let gap = 4.0;
    let w = (ui.available_width() - gap * (row - 1) as f32) / row as f32;
    for first in [0, row] {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (i, g) in spots.iter().enumerate().skip(first).take(row) {
                let shown = g.as_ref().map_or("–".into(), |g| g.name.clone().unwrap_or_else(|| g.item.replace('_', " ")));
                let text = RichText::new(&shown).size(11.0).color(if g.is_some() { TEXT } else { FAINT });
                let r = ui.add_sized([w, 30.0], egui::Button::new(text).wrap_mode(egui::TextWrapMode::Truncate).selected(on == i));
                if r.on_hover_text(g.as_ref().map_or("Nothing".into(), |g| format!("{shown}, {} rupees", price(here, g)))).clicked() {
                    on = i;
                }
            }
        });
    }
    ui.data_mut(|d| d.insert_temp(id, on));
    ui.push_id(on, |ui| good(ui, here, tb, &mut spots[on]));
    if spots != was {
        while spots.last().is_some_and(Option::is_none) {
            spots.pop();
        }
        *v = (!spots.is_empty()).then(|| spots.iter().map(|g| g.as_ref().map_or(Value::Null, Good::write)).collect());
    }
}

/// One spot on the shelves.
fn good(ui: &mut egui::Ui, here: &Here, tb: &mut Option<TextBoxes>, spot: &mut Option<Good>) {
    let w = ui.available_width();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let shown = spot.as_ref().map_or("nothing in this spot".into(), |g| g.item.replace('_', " "));
        let all = || here.world.kinds.sells.iter().map(|(n, p)| Opt { about: p.map_or(String::new(), |p| format!("{p} rupees")), ..Opt::of(n, &n.replace('_', " ")) }).collect();
        if let Some(Picked::One(item)) = pick(ui, "item", &shown, spot.is_none(), w - if spot.is_some() { 24.0 } else { 0.0 }, None, all) {
            // What no shop of the original's sells has to have a price.
            let price = usual(here, &item).is_none().then_some(20);
            // (The one before it had its own words and price.)
            let (left, when) = spot.take().map(|g| (g.left, g.when)).unwrap_or_default();
            *spot = Some(Good { item, price, left, when, ..Default::default() });
        }
        if spot.is_some() && remove(ui) {
            *spot = None;
        }
    });
    let Some(g) = spot else { return };
    widgets::field(ui, "Price", Some("In rupees. A child's first purse holds 99, the biggest 500"), |ui| {
        let mut p = price(here, g);
        if ui.add(egui::DragValue::new(&mut p).range(0..=HIGHEST_PRICE).speed(0.5)).changed() {
            g.price = (Some(p) != usual(here, &g.item)).then_some(p);
        }
    });
    widgets::field(ui, "Runs out", Some("How many there are to sell. After that there's a sold-out sign, for good"), |ui| {
        ui.horizontal(|ui| {
            let mut runs = g.left.is_some();
            let shown = if runs { "after" } else { "never" };
            if widgets::toggle(ui, &mut runs, shown).changed() {
                g.left = runs.then_some(1);
            }
            if let Some(n) = &mut g.left {
                ui.add(egui::DragValue::new(n).range(1..=999).speed(0.05));
            }
        });
    });
    widgets::field(ui, "On sale", Some("When it's on the shelf"), |ui| condition(ui, "when", here, &mut g.when, "always"));
    widgets::field(ui, "Called", Some("What the shop calls it"), |ui| {
        let mut name = g.name.clone().unwrap_or_default();
        if ui.add(egui::TextEdit::singleline(&mut name).desired_width(ui.available_width()).hint_text(RichText::new("as in the original").color(FAINT))).changed() {
            g.name = (!name.is_empty()).then_some(name);
        }
    });
    let mut says = g.says.clone().unwrap_or_default();
    if words_field(ui, &mut says, "What the shop says of it: as in the original").changed() {
        g.says = (!says.is_empty()).then(|| says.clone());
    }
    if !says.is_empty() {
        boxes(ui, tb, kit_world::things::message(&says).map_err(|e| e.what), Board::Talk);
    }
}

/// What `item` costs in the original, if a shop there sells it.
fn usual(here: &Here, item: &str) -> Option<i16> {
    here.world.kinds.sells.iter().find(|s| s.0 == item).and_then(|s| s.1)
}

fn price(here: &Here, g: &Good) -> i16 {
    g.price.or_else(|| usual(here, &g.item)).unwrap_or_default()
}

/// The story's facts, to choose one that's changed.
pub fn story_fact(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, shown: &str, w: f32, facts: &std::collections::BTreeMap<String, FactInfo>) -> Option<Picked> {
    pick(ui, id, shown, false, w, Some("fact"), || facts.keys().map(|f| Opt::plain(f)).collect())
}

impl super::super::App {
    /// What the original has to name, read once.
    pub(super) fn original(&mut self) -> Arc<Original> {
        if let Some(o) = &self.wui.original {
            return o.clone();
        }
        let o = Arc::new(Original::read().unwrap_or_else(|e| {
            self.status = e;
            Original::default()
        }));
        self.wui.original = Some(o.clone());
        o
    }
}
