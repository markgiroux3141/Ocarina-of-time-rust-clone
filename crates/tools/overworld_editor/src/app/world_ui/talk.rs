//! The conversations' window: each line with when it's said, its words as the box shows them, the
//! answers to choose from, and what comes of it.

use std::collections::BTreeMap;

use eframe::egui::{self, Margin, RichText, Stroke, Vec2};
use kit_project::conversation::{Choice, Conversation, Gesture, Line, original_text};
use kit_project::names::free_id;
use kit_project::{Board, FactInfo, Named, Prefab};

use super::super::App;
use super::super::icons::Icon;
use super::super::style::{self, ACCENT, FAINT, MUTED, WARN};
use super::super::widgets::{self, field, hint};
use super::controls::{self, Here, Opt, Picked, boxes, condition, name_field, original_boxes, pick, remove, words_field};
use super::still_named;

/// The names and lists a conversation's controls choose from.
struct Lists<'a> {
    here: Here<'a>,
    facts: BTreeMap<String, FactInfo>,
    /// Each line, for a `then`: the name it has, or `#3`, and its words.
    lines: Vec<Opt>,
}

/// What a control wanted that's outside the line it's in.
#[derive(Default)]
struct Wants {
    /// Story facts to make.
    facts: Vec<String>,
    /// Lines to make.
    lines: Vec<String>,
    /// Lines to name, by their order: what `then` calls them.
    names: Vec<(usize, String)>,
}

/// What's left of a value that's not there if it's empty.
fn optional(ui: &mut egui::Ui, id: &str, none: &str, make: Option<&str>, v: &mut Option<String>, options: impl FnOnce() -> Vec<Opt>) -> Option<Picked> {
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let w = ui.available_width() - if v.is_some() { 24.0 } else { 0.0 };
        out = pick(ui, id, v.as_deref().unwrap_or(none), v.is_none(), w, make, options);
        if v.is_some() && remove(ui) {
            *v = None;
        }
    });
    out
}

/// The line that follows.
fn next_line(ui: &mut egui::Ui, id: &str, none: &str, lists: &Lists, v: &mut Option<String>, wants: &mut Wants) {
    let options = || lists.lines.iter().map(|o| Opt { value: o.value.clone(), text: o.text.clone(), about: o.about.clone() }).collect();
    match optional(ui, id, none, Some("line"), v, options) {
        Some(Picked::One(n)) => match n.strip_prefix('#').and_then(|n| n.parse::<usize>().ok()) {
            // it has no name yet: it's given one
            Some(i) => {
                let name = free_id(&format!("line_{}", i + 1), |s| lists.lines.iter().any(|l| l.value == s));
                wants.names.push((i, name.clone()));
                *v = Some(name);
            }
            None => *v = Some(n),
        },
        Some(Picked::New(n)) => {
            wants.lines.push(n.clone());
            *v = Some(n);
        }
        None => {}
    }
}

/// What comes of a line or an answer.
#[allow(clippy::too_many_arguments)]
fn after(ui: &mut egui::Ui, id: &str, lists: &Lists, sets: &mut BTreeMap<String, i32>, gives: &mut Option<String>, does: &mut Option<String>, then: &mut Option<String>, wants: &mut Wants) {
    let kinds = &lists.here.world.kinds;
    field(ui, "Sets", Some("Facts of the story's it changes: anything's \"when\" can ask for them. Things' own facts are theirs to change."), |ui| {
        ui.vertical(|ui| {
            for (f, n) in sets.clone() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let mut v = n;
                    let rest = Vec2::new(ui.available_width(), 24.0);
                    let (gone, to) = ui
                        .allocate_ui_with_layout(rest, egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let gone = remove(ui);
                            ui.add(egui::DragValue::new(&mut v).speed(0.1));
                            ui.label("=");
                            (gone, controls::story_fact(ui, (id, "sets", &f), &f, ui.available_width(), &lists.facts))
                        })
                        .inner;
                    let name = fact_named(to, wants).unwrap_or(f.clone());
                    if gone || name != f || v != n {
                        sets.remove(&f);
                        if !gone {
                            sets.insert(name, v);
                        }
                    }
                });
            }
            let to = pick(ui, (id, "one more"), if sets.is_empty() { "nothing" } else { "+ one more" }, true, ui.available_width(), Some("fact"), || {
                lists.facts.keys().filter(|f| !sets.contains_key(*f)).map(|f| Opt::plain(f)).collect()
            });
            if let Some(f) = fact_named(to, wants) {
                sets.insert(f, 1);
            }
        });
    });
    field(ui, "Gives", Some("What Link is given, held up as from a chest"), |ui| {
        if let Some(Picked::One(i)) = optional(ui, &format!("{id} gives"), "nothing", None, gives, || kinds.items.iter().map(|i| Opt::plain(i)).collect()) {
            *gives = Some(i);
        }
    });
    let acts: Vec<Opt> = lists.here.me.iter().flat_map(|k: &&'static Prefab| k.acts).filter(|a| !a.gesture).map(|a| Opt::about(a.name, a.about)).collect();
    if does.is_some() || !acts.is_empty() {
        field(ui, "Does", Some("What they do then, of what their kind can"), |ui| {
            if let Some(Picked::One(i)) = optional(ui, &format!("{id} does"), "nothing", None, does, || acts) {
                *does = Some(i);
            }
        });
    }
    field(ui, "Then", Some("The line that's said next. Without one the talk is over"), |ui| next_line(ui, &format!("{id} then"), "the end", lists, then, wants));
}

/// What they do as they speak, box by box.
fn gestures(ui: &mut egui::Ui, lists: &Lists, all: &mut Vec<Gesture>) {
    let can = || lists.here.me.iter().flat_map(|k: &&'static Prefab| k.acts).filter(|a| a.gesture).map(|a| Opt::about(a.name, a.about)).collect::<Vec<_>>();
    if all.is_empty() && can().is_empty() {
        return;
    }
    field(ui, "Gestures", Some("What they do as a box of the line comes up"), |ui| {
        ui.vertical(|ui| {
            let mut gone = None;
            for (i, g) in all.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new("box").size(12.0).color(MUTED));
                    ui.add(egui::DragValue::new(&mut g.at).range(1..=99).speed(0.05));
                    if let Some(Picked::One(n)) = pick(ui, ("gesture", i), &g.does, false, ui.available_width() - 24.0, None, can) {
                        g.does = n;
                    }
                    if remove(ui) {
                        gone = Some(i);
                    }
                });
            }
            if let Some(i) = gone {
                all.remove(i);
            }
            if let Some(Picked::One(does)) = pick(ui, "one more gesture", if all.is_empty() { "none" } else { "+ one more" }, true, ui.available_width(), None, can) {
                all.push(Gesture { at: all.last().map_or(1, |g| g.at), does });
            }
        });
    });
}

fn fact_named(p: Option<Picked>, wants: &mut Wants) -> Option<String> {
    match p? {
        Picked::One(f) => Some(f),
        Picked::New(f) => {
            wants.facts.push(f.clone());
            Some(f)
        }
    }
}

fn first_words(says: &str) -> String {
    let s: String = says.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(44).collect();
    if s.is_empty() { "(no words)".into() } else { s }
}

impl App {
    /// Opens a conversation, made if there's none of that name.
    pub(super) fn open_talk(&mut self, name: &str) {
        if let Some(w) = &mut self.world {
            let hello = || Conversation { lines: vec![Line { says: "Hello!".into(), ..Default::default() }] };
            w.project.conversations.entry(name.into()).or_insert_with(hello);
        }
        self.wui.talk = Some(name.into());
    }

    pub(super) fn talk_window(&mut self, ctx: &egui::Context) {
        let Some(name) = self.wui.talk.clone() else { return };
        // an undo may have taken it away
        if !self.world.as_ref().is_some_and(|w| w.project.conversations.contains_key(&name)) {
            self.wui.talk = None;
            return;
        }
        let mut open = true;
        egui::Window::new(RichText::new("Conversation").font(style::semibold(15.0)))
            .id(egui::Id::new("conversation"))
            .open(&mut open)
            .collapsible(false)
            .default_size([460.0, 640.0])
            .default_pos([330.0, 80.0])
            .show(ctx, |ui| self.talk_ui(ui, &name));
        if !open {
            self.wui.talk = None;
        }
    }

    fn talk_ui(&mut self, ui: &mut egui::Ui, name: &str) {
        let original = self.original();
        let Some(w) = &self.world else { return };
        let speakers = w.project.speakers(&w.kinds, name);
        let mut talk = w.project.conversations[name].clone();
        let was = talk.clone();
        let mut places: Vec<String> = speakers.iter().map(|s| s.0.clone()).collect();
        places.dedup();
        let mut me: Vec<&'static Prefab> = vec![];
        for (p, t) in &speakers {
            let kind = w.project.places[p].things.iter().find(|x| x.id == *t).and_then(|t| w.kinds.prefab(&t.prefab));
            me.extend(kind.filter(|k| !me.contains(k)));
        }
        let lines =
            talk.lines.iter().enumerate().map(|(i, l)| Opt { value: l.id.clone().unwrap_or(format!("#{i}")), text: l.id.clone().unwrap_or(format!("line {}", i + 1)), about: first_words(&l.says) });
        let mut lines: Vec<Opt> = lines.collect();
        // several can share a name
        lines.dedup_by(|a, b| a.value == b.value);
        let lists = Lists { here: Here { world: w, original: &original, places: places.iter().map(String::as_str).collect(), me }, facts: w.project.info.facts.clone(), lines };
        let problems: Vec<String> = w.checks.problems.iter().filter(|p| p.file == format!("conversations/{name}.json")).map(|p| p.what.clone()).collect();
        let tb = &mut self.text_boxes;
        let mut wants = Wants::default();
        let (mut rename, mut delete, mut goto) = (None, false, None);

        ui.horizontal(|ui| {
            rename = name_field(ui, "conversation", name, 170.0);
            if speakers.is_empty() {
                ui.label(RichText::new("nobody says it yet: choose it as somebody's \"talks\"").size(12.0).color(WARN));
            }
            for (p, t) in speakers.iter().take(3) {
                if widgets::chip(ui, &format!("{p}.{t}"), None, false).on_hover_text("Who says it: go to them").clicked() {
                    goto = Some((p.clone(), t.clone()));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| delete = widgets::icon_button(ui, Icon::Trash, 24.0, false).on_hover_text("Delete the conversation").clicked());
        });
        hint(ui, "The first line whose \"when\" holds is said. A line below one without a \"when\" is only said by being named, as another's \"then\".");
        for p in &problems {
            widgets::callout(ui, p, WARN);
        }
        ui.separator();
        let (mut swap, mut gone, mut add) = (None, None, None);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let n = talk.lines.len();
            for i in 0..n {
                // the box shows the line as it stands among the others
                let ids: Vec<u16> = (0..n as u16).collect();
                let l = &mut talk.lines[i];
                egui::Frame::new().fill(style::PANEL).stroke(Stroke::new(1.0, style::LINE)).corner_radius(8.0).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.push_id(i, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{}", i + 1)).font(style::semibold(14.0)).color(ACCENT));
                            let id = l.id.clone().unwrap_or_default();
                            if let Some(to) = name_field(ui, "line", &id, 130.0) {
                                wants.names.push((i, to));
                            }
                            if l.id.is_none() {
                                ui.label(RichText::new("no name").size(11.5).color(FAINT));
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                if remove(ui) {
                                    gone = Some(i);
                                }
                                for (sign, to, on) in [("↓", i + 1, i + 1 < n), ("↑", i.wrapping_sub(1), i > 0)] {
                                    if ui.add_enabled(on, egui::Button::new(sign).frame(false)).clicked() {
                                        swap = Some((i, to));
                                    }
                                }
                                widgets::toggle(ui, &mut l.once, "once").on_hover_text("Said once: they remember having said it");
                                widgets::toggle(ui, &mut l.aside, "aside").on_hover_text("Only by the way: having heard it, Link hasn't talked to them (their fact \"talked\")");
                            });
                        });
                        field(ui, "When", Some("When it can be said. me is whoever says it"), |ui| condition(ui, "when", &lists.here, &mut l.when, "always"));
                        words_field(ui, &mut l.says, "What's said");
                    });
                });
                let text = original_text(&talk.lines[i].says);
                let bytes = kit_world::conversation::line_message(&talk, i, &ids);
                let l = &mut talk.lines[i];
                egui::Frame::new().inner_margin(Margin { left: 12, right: 12, top: 0, bottom: 14 }).show(ui, |ui| {
                    ui.push_id(("after", i), |ui| {
                        match (text, bytes) {
                            (Some(t), _) => original_boxes(ui, tb, t),
                            (None, Ok(Some(b))) if !l.says.is_empty() => boxes(ui, tb, Ok(b), Board::Talk),
                            (None, Err(e)) => boxes(ui, tb, Err(e.what), Board::Talk),
                            _ => {}
                        }
                        gestures(ui, &lists, &mut l.gestures);
                        let mut answers = l.choices.len();
                        field(ui, "Answers", Some("Link chooses one, and something comes of each"), |ui| {
                            if widgets::segmented(ui, &mut answers, &[(0, "None"), (2, "Two"), (3, "Three")]) {
                                choices(l, answers);
                            }
                        });
                        if l.choices.is_empty() {
                            after(ui, "line", &lists, &mut l.sets, &mut l.gives, &mut l.does, &mut l.then, &mut wants);
                        }
                        for (k, c) in l.choices.iter_mut().enumerate() {
                            ui.push_id(k, |ui| {
                                ui.add_space(4.0);
                                field(ui, &format!("Answer {}", k + 1), None, |ui| {
                                    let has = if text.is_some() { "it's in the original's text" } else { "What Link answers" };
                                    ui.add(egui::TextEdit::singleline(&mut c.says).desired_width(ui.available_width()).hint_text(RichText::new(has).color(FAINT)));
                                });
                                egui::Frame::new().inner_margin(Margin { left: 14, ..Default::default() }).show(ui, |ui| {
                                    field(ui, "Costs", Some("Rupees it takes, and the line that's said to a Link who hasn't as many"), |ui| {
                                        ui.add(egui::DragValue::new(&mut c.costs).range(0..=999).speed(0.5));
                                        if c.costs > 0 || c.too_poor.is_some() {
                                            next_line(ui, "poor", "too poor: the end", &lists, &mut c.too_poor, &mut wants);
                                        }
                                    });
                                    after(ui, "answer", &lists, &mut c.sets, &mut c.gives, &mut c.does, &mut c.then, &mut wants);
                                });
                            });
                        }
                    });
                });
            }
            if widgets::button(ui, None, "+ Another line", Some(ui.available_width()), false).clicked() {
                add = Some(());
            }
            ui.add_space(6.0);
            ui.label(RichText::new(controls::CODES).size(11.0).color(FAINT.lerp_to_gamma(MUTED, 0.3)));
        });

        for (i, to) in wants.names {
            name_line(&mut talk, i, to);
        }
        for n in wants.lines {
            talk.lines.push(Line { id: Some(n), ..Default::default() });
        }
        if let Some((a, b)) = swap {
            talk.lines.swap(a, b);
        }
        if let Some(i) = gone {
            talk.lines.remove(i);
        }
        if add.is_some() {
            talk.lines.push(Line::default());
        }
        let Some(w) = &mut self.world else { return };
        for f in wants.facts {
            w.project.info.facts.entry(f).or_default();
        }
        if talk != was {
            w.project.conversations.insert(name.into(), talk);
        }
        if delete {
            let uses = w.project.uses(&w.kinds, &Named::Conversation, name);
            w.project.conversations.remove(name);
            self.wui.talk = None;
            self.status = format!("the conversation {name} deleted{}", still_named(&uses));
        } else if let Some(to) = rename
            && self.rename(&Named::Conversation, name, &to)
        {
            self.wui.talk = Some(to);
        }
        if let Some((place, thing)) = goto {
            self.select_thing(&place, &thing);
        }
    }

    pub(super) fn rename(&mut self, what: &Named, from: &str, to: &str) -> bool {
        let Some(w) = &mut self.world else { return false };
        let done = if *what == Named::Place { w.rename_place(from, to) } else { w.project.rename(&w.kinds, what, from, to) };
        match done {
            Ok(scripts) if scripts.is_empty() => self.status = format!("{from} is {to} now, wherever it's named"),
            Ok(scripts) => self.status = format!("{from} is {to} now. Scripts are yours to change: it may be named in {}", scripts.join(", ")),
            Err(e) => {
                self.status = e;
                return false;
            }
        }
        true
    }
}

/// A line with `n` answers: what came of the line itself goes to the first.
fn choices(l: &mut Line, n: usize) {
    if n == 0 {
        if let Some(c) = l.choices.first().cloned() {
            (l.sets, l.takes, l.gives, l.does, l.then) = (c.sets, c.takes, c.gives, c.does, c.then);
        }
        l.choices.clear();
        return;
    }
    let first = l.choices.is_empty();
    let words = ["Yes", "No", "Maybe"];
    while l.choices.len() < n {
        l.choices.push(Choice { says: words[l.choices.len()].into(), ..Default::default() });
    }
    l.choices.truncate(n);
    if first {
        let c = &mut l.choices[0];
        (c.sets, c.takes, c.gives, c.does, c.then) = (std::mem::take(&mut l.sets), l.takes.take(), l.gives.take(), l.does.take(), l.then.take());
    }
}

/// Names line `i`, and what led to it by its old name, unless another has that too.
fn name_line(c: &mut Conversation, i: usize, to: String) {
    let was = c.lines[i].id.replace(to.clone());
    let Some(was) = was.filter(|w| !c.lines.iter().any(|l| l.id.as_ref() == Some(w))) else { return };
    let named = |n: &mut Option<String>| {
        if n.as_ref() == Some(&was) {
            *n = Some(to.clone());
        }
    };
    for l in &mut c.lines {
        named(&mut l.then);
        for c in &mut l.choices {
            named(&mut c.then);
            named(&mut c.too_poor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lines_name_goes_with_it() {
        let line = |id: Option<&str>, then: Option<&str>| Line { id: id.map(Into::into), then: then.map(Into::into), ..Default::default() };
        let mut c = Conversation { lines: vec![line(None, Some("b")), line(Some("b"), None), line(Some("d"), None), line(Some("d"), Some("d"))] };
        name_line(&mut c, 1, "bye".into());
        assert_eq!(c.lines[0].then.as_deref(), Some("bye"));
        // another line has the name too: what leads there still does
        name_line(&mut c, 2, "e".into());
        assert_eq!(c.lines[3].then.as_deref(), Some("d"));
    }

    #[test]
    fn what_comes_of_a_line_goes_to_its_first_answer_and_back() {
        let mut l = Line { takes: Some("pie".into()), gives: Some("bow".into()), then: Some("x".into()), ..Default::default() };
        let was = l.clone();
        choices(&mut l, 2);
        assert_eq!((l.choices.len(), l.gives.as_deref(), l.choices[0].gives.as_deref(), l.choices[0].takes.as_deref()), (2, None, Some("bow"), Some("pie")));
        choices(&mut l, 0);
        assert_eq!(l, was);
    }
}
