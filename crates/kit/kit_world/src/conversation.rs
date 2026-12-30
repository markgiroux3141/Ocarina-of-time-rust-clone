//! A person's conversation as they say it: a project's lines (`kit_project::Conversation`) made into
//! messages once the place is loaded (`Talk`), and where the talk has got to (`Talking`), which any
//! behaviour of a person's holds and asks each update through `Talking::update`.
//!
//! The message box runs as in the original: a line that only leads to another says so in its own
//! codes, a line that something comes of waits for A, and one that nothing does closes itself.

use std::sync::Arc;

use kit_project::Condition;
use kit_project::conversation::{After as Said, Choice, Conversation, Line, original_text};

use crate::actor::{ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED, Actor};
use crate::actor_ctx::PLAYER_STATE1_10;
use crate::get_item::{actor_has_parent, offer_get_item_range};
use crate::item::{ItemTables, rupees_change_by};
use crate::message::*;
use crate::message_text::{BOX_LINES, EncodeError};
use crate::npc::{offer_talk_range, talk_update};
use crate::play::PlayState;
use crate::things::{Thing, lay_out};

/// The fact of a person's that Link has answered them, or heard them out.
pub const TALKED: &str = "talked";

/// A conversation as one person has it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Talk {
    pub lines: Vec<TalkLine>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TalkLine {
    pub text: u16,
    pub when: Option<Condition>,
    pub aside: bool,
    /// It's said a first time only: the fact of the thing's that it has been.
    pub once: Option<String>,
    /// By box, from 1.
    pub gestures: Vec<(u8, &'static str)>,
    pub choices: Vec<TalkChoice>,
    pub after: After,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TalkChoice {
    pub costs: i16,
    pub too_poor: Vec<usize>,
    pub after: After,
}

/// What comes of a line or an answer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct After {
    pub sets: Vec<(String, i32)>,
    /// The project's own item that Link hands over.
    pub takes: Option<String>,
    /// The `GetItemID`.
    pub gives: Option<i16>,
    pub does: Option<&'static str>,
    /// The lines that can be said next: the first whose `when` holds is.
    pub then: Vec<usize>,
}

impl After {
    /// What comes before anything's given or done: the facts, and what Link hands over.
    fn first(&self, play: &mut PlayState) {
        for (f, v) in &self.sets {
            play.set_fact(f, *v);
        }
        if let Some(i) = &self.takes {
            play.take_own_item(i);
        }
    }
}

/// The words of line `i` as the message box wants them, or what's wrong with them. `ids` are the
/// lines' text ids. `None` for one of the original's own texts.
pub fn line_message(c: &Conversation, i: usize, ids: &[u16]) -> Result<Option<Vec<u8>>, EncodeError> {
    let l = &c.lines[i];
    if original_text(&l.says).is_some() {
        return Ok(None);
    }
    let mut boxes = lay_out(&l.says)?;
    let mut end = String::new();
    if !l.choices.is_empty() {
        let n = l.choices.len();
        let room = BOX_LINES - n;
        // The answers are the last lines of a full box, under as many lines as there's room for.
        let last = boxes.pop().unwrap_or_default();
        let mut last = if last.len() > room {
            boxes.push(last[..last.len() - room].to_vec());
            last[last.len() - room..].to_vec()
        } else {
            last
        };
        last.resize(room, String::new());
        let answers: Vec<&str> = l.choices.iter().map(|c| c.says.as_str()).collect();
        let code = if n == 2 { "TWO_CHOICE" } else { "THREE_CHOICE" };
        last.push(format!("{{{code}}}{{COLOR:ADJUSTABLE}}{}{{COLOR:DEFAULT}}", answers.join("\n")));
        boxes.push(last);
    } else {
        let next = l.then.as_deref().and_then(|t| c.called(t).next());
        let plain = l.sets.is_empty() && l.takes.is_none() && l.gives.is_none() && l.does.is_none();
        match next {
            Some(n) if plain && c.lines[n].when.is_none() && !c.lines[n].once => end = format!("{{TEXTID:0x{:04X}}}", ids[n]),
            None if plain => {}
            _ => end = "{EVENT}".into(),
        }
    }
    let words = boxes.iter().map(|b| b.join("\n")).collect::<Vec<_>>().join("{BOX_BREAK}");
    crate::message_text::encode(&(words + &end)).map(Some)
}

/// Words a script says, with the answers to choose from: the box waits for the script once they're
/// read.
pub fn script_message(words: &str, answers: &[String]) -> Result<Vec<u8>, String> {
    if !matches!(answers.len(), 0 | 2 | 3) {
        return Err(format!("the box has room for two or three answers, not {}", answers.len()));
    }
    let choices = answers.iter().map(|a| Choice { says: a.clone(), ..Default::default() }).collect();
    let line = Line { says: words.into(), choices, does: Some(String::new()), ..Default::default() };
    let m = line_message(&Conversation { lines: vec![line] }, 0, &[0]).map_err(|e| e.what)?;
    m.ok_or_else(|| "a script says its own words, not the original's".into())
}

/// `c` as `kinds`' person says it: its lines' text ids and its conditions, by line.
pub fn talk_of(c: &Conversation, ids: &[u16], when: Vec<Option<Condition>>, acts: &[kit_project::Act], items: &ItemTables) -> Talk {
    let called = |n: Option<&str>| n.map(|n| c.called(n).collect()).unwrap_or_default();
    let act = |d: &str| acts.iter().find(|x| x.name == d).map(|x| x.name);
    let after = |a: Said| After {
        sets: a.sets.iter().map(|(f, v)| (f.clone(), *v)).collect(),
        takes: a.takes.map(str::to_string),
        gives: a.gives.and_then(|i| items.given(i)),
        does: a.does.and_then(act),
        then: called(a.then),
    };
    let lines = c.lines.iter().zip(ids).zip(when).enumerate();
    Talk {
        lines: lines
            .map(|(i, ((l, &text), when))| TalkLine {
                text,
                when,
                aside: l.aside,
                once: l.once.then(|| l.id.as_ref().filter(|id| c.called(id).count() == 1).map_or(format!("said_{}", i + 1), |id| format!("said_{id}"))),
                gestures: l.gestures.iter().filter_map(|g| Some((g.at, act(&g.does)?))).collect(),
                choices: l.choices.iter().map(|x| TalkChoice { costs: x.costs.min(i16::MAX as u16) as i16, too_poor: called(x.too_poor.as_deref()), after: after(x.after()) }).collect(),
                after: after(l.after()),
            })
            .collect(),
    }
}

/// Where a person's talk is. The numbers are the original's `NPC_TALK_STATE_*`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(i16)]
pub enum State {
    #[default]
    Idle = 0,
    Talking = 1,
    /// They've been told to do something (`Talking::act`), and the box waits for it.
    Acting = 2,
}

/// What the talk waits for.
#[derive(Debug, Clone, Default, PartialEq)]
enum Waits {
    #[default]
    Words,
    /// Link is to take this (`GetItemID`), then `then`.
    Taking(i16, Vec<usize>),
    /// He has it, and reads what it is.
    Taken(Vec<usize>),
    /// He pocketed it without a word, as he does what he already knows, so they speak to him:
    /// this line, once he can listen.
    Speaking(usize),
}

/// A person's part in a talk.
#[derive(Debug, Clone, Default)]
pub struct Talking {
    pub state: State,
    /// What they've been told to do.
    pub act: Option<&'static str>,
    talk: Option<Arc<Talk>>,
    line: usize,
    waits: Waits,
    /// What's said once `act` is done.
    then: Vec<usize>,
    /// The box waits for `act`: it was told in the middle of a talk rather than at its end.
    held: bool,
    /// The line in the box, how many of its boxes have gone by, and the box's last state
    /// (`EnMd_TrackMessageState`).
    shown: usize,
    boxes: u8,
    was: u8,
}

impl Talking {
    /// With the conversation `thing`'s `setting` names.
    pub fn new(thing: &Thing, setting: &str) -> Talking {
        Talking { talk: thing.talks.get(setting).cloned(), ..Default::default() }
    }

    /// The first of `lines` to be said now.
    fn first(&self, play: &PlayState, thing: &Thing, mut lines: impl Iterator<Item = usize>) -> Option<usize> {
        let talk = self.talk.as_ref()?;
        let new = |l: &TalkLine| l.once.as_ref().is_none_or(|f| !play.thing_fact(thing, f));
        lines.find(|&i| new(&talk.lines[i]) && talk.lines[i].when.as_ref().is_none_or(|w| play.holds(Some(w))))
    }

    /// What they're to do with their hands and face as they say this.
    pub fn gestures(&self) -> impl Iterator<Item = &'static str> {
        let of = self.talk.as_ref().filter(|_| self.state != State::Idle).map_or(&[][..], |t| &t.lines[self.shown].gestures);
        of.iter().filter(|g| g.0 == self.boxes.saturating_add(1)).map(|g| g.1)
    }

    /// Counts the boxes gone by: each time the state leaves waiting for the next box, an event, the
    /// closing, or a box with a next text.
    fn count_boxes(&mut self, play: &PlayState, talk: &Talk) {
        let state = play.message_state();
        if matches!(self.was, TEXT_STATE_AWAITING_NEXT | TEXT_STATE_EVENT | TEXT_STATE_CLOSING | TEXT_STATE_DONE_HAS_NEXT) && self.was != state {
            self.boxes = self.boxes.saturating_add(1);
        }
        self.was = state;
        // On to the next line, if this one leads there. (One of the original's texts may lead to another
        // by itself: its boxes are counted on.)
        let next = talk.lines[self.shown].after.then.first();
        if let Some(&l) = next.filter(|&&l| talk.lines[l].text == play.msg_ctx.text_id) {
            (self.shown, self.boxes) = (l, 0);
        }
    }

    fn begins(&mut self) {
        (self.shown, self.boxes, self.was) = (self.line, 0, TEXT_STATE_NONE);
    }

    /// The line a talk would start with. Without one there's nothing to talk about.
    pub fn starts_with(&self, play: &PlayState, thing: &Thing) -> Option<usize> {
        self.first(play, thing, 0..self.talk.as_ref()?.lines.len())
    }

    /// One update of the person's talk (`Npc_UpdateTalking`): on screen and within `range` they
    /// offer to talk; talking, they go on through the conversation. `State::Acting` says that
    /// they've been told to do `act`: once it's done, call `done`.
    pub fn update(&mut self, play: &mut PlayState, actor: &mut Actor, thing: &Thing, range: f32) {
        if self.state == State::Idle {
            // As it's picked each update until Link asks (`thisx->textId`).
            match self.starts_with(play, thing) {
                Some(l) => self.line = l,
                None => return,
            }
            self.begins();
        }
        let mut state = self.state as i16;
        let text = self.text(self.line);
        let began = talk_update(play, actor, &mut state, range, |_, _| text, |play, a| self.go_on(play, a, thing) as i16);
        if began && let Waits::Speaking(l) = self.waits {
            (self.line, self.waits) = (l, Waits::Words);
            self.begins();
            actor.flags &= !ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
        }
        self.state = [State::Idle, State::Talking, State::Acting][state.clamp(0, 2) as usize];
    }

    /// Begins in a box that's already open and stays so (a shop's, which holds it: `YREG(31)`). False if
    /// there's nothing to say.
    pub fn open(&mut self, play: &mut PlayState, thing: &Thing) -> bool {
        let Some(l) = self.starts_with(play, thing) else { return false };
        (self.line, self.state) = (l, State::Talking);
        self.begins();
        play.continue_textbox(self.text(l));
        true
    }

    /// They're talking in the box that was `open`.
    pub fn is_open(&self) -> bool {
        self.state == State::Talking
    }

    /// An update of such a talk. False once it's over: the box is still open. Whatever each line's words
    /// end in, the next waits until Link has read it. (There's nothing to be given or done there:
    /// `World::talk` says so.)
    pub fn go_on_open(&mut self, play: &mut PlayState, thing: &Thing) -> bool {
        let Some(talk) = self.talk.clone() else { return false };
        self.count_boxes(play, &talk);
        let line = &talk.lines[self.line];
        let nothing = After::default();
        let (after, then) = match play.message_state() {
            TEXT_STATE_CHOICE if play.message_should_advance() => match line.choices.get(play.msg_ctx.choice_index as usize) {
                Some(c) if play.save.rupees < c.costs => (&nothing, &c.too_poor),
                Some(c) => {
                    rupees_change_by(&mut play.save, -c.costs);
                    (&c.after, &c.after.then)
                }
                None => (&nothing, &line.after.then),
            },
            TEXT_STATE_EVENT | TEXT_STATE_DONE | TEXT_STATE_DONE_HAS_NEXT if play.message_should_advance() => (&line.after, &line.after.then),
            _ => return true,
        };
        after.first(play);
        self.talked(play, thing);
        match self.first(play, thing, then.iter().copied()) {
            Some(l) => {
                self.line = l;
                self.begins();
                play.continue_textbox(self.text(l));
            }
            None => self.state = State::Idle,
        }
        self.state == State::Talking
    }

    /// They call Link over as something has just happened: he's spoken to if he's within `range`.
    pub fn call(&mut self, play: &mut PlayState, actor: &mut Actor, thing: &Thing, range: f32) {
        if let Some(l) = self.starts_with(play, thing) {
            self.line = l;
            self.begins();
            actor.text_id = self.text(l);
            offer_talk_range(play, actor, range, range, 0);
        }
    }

    /// Link asked before they offered (`Actor_ProcessTalkRequest`).
    pub fn asked(&mut self) {
        self.state = State::Talking;
    }

    fn text(&self, line: usize) -> u16 {
        self.talk.as_ref().map_or(0, |t| t.lines[line].text)
    }

    fn go_on(&mut self, play: &mut PlayState, actor: &mut Actor, thing: &Thing) -> State {
        let Some(talk) = self.talk.clone() else { return State::Idle };
        self.count_boxes(play, &talk);
        match std::mem::take(&mut self.waits) {
            Waits::Words => {}
            Waits::Taking(item, then) => {
                self.waits = if actor_has_parent(actor) {
                    actor.parent = None;
                    Waits::Taken(then)
                } else {
                    offer_get_item_range(play, actor, item, 10000.0, 1000.0);
                    Waits::Taking(item, then)
                };
                return State::Talking;
            }
            Waits::Taken(then) => {
                if play.message_state() == TEXT_STATE_DONE && !then.is_empty() && play.message_should_advance() {
                    return self.say(play, actor, thing, &then);
                }
                if play.message_state() == TEXT_STATE_CLOSING {
                    return self.over(play, thing);
                }
                let holds_up = play.player_view().is_some_and(|p| p.state1 & PLAYER_STATE1_10 != 0);
                if play.message_state() == TEXT_STATE_NONE && !holds_up {
                    let Some(l) = self.first(play, thing, then.iter().copied()) else { return self.over(play, thing) };
                    self.waits = Waits::Speaking(l);
                    return State::Talking;
                }
                self.waits = Waits::Taken(then);
                return State::Talking;
            }
            Waits::Speaking(l) => {
                actor.text_id = self.text(l);
                actor.flags |= ACTOR_FLAG_TALK_OFFER_AUTO_ACCEPTED;
                offer_talk_range(play, actor, 10000.0, 1000.0, 0);
                self.waits = Waits::Speaking(l);
                return State::Talking;
            }
        }
        match play.message_state() {
            TEXT_STATE_CLOSING => self.closes(play, thing, &talk),
            TEXT_STATE_CHOICE if play.message_should_advance() => {
                self.catch_up(play, thing, &talk);
                let Some(c) = talk.lines[self.line].choices.get(play.msg_ctx.choice_index as usize) else { return self.close(play, thing) };
                if play.save.rupees < c.costs {
                    let said = self.say(play, actor, thing, &c.too_poor);
                    self.talked(play, thing);
                    return said;
                }
                self.comes_of(play, actor, thing, &c.after, c.costs)
            }
            TEXT_STATE_EVENT if play.message_should_advance() => {
                self.catch_up(play, thing, &talk);
                self.comes_of(play, actor, thing, &talk.lines[self.line].after, 0)
            }
            _ => State::Talking,
        }
    }

    /// The line whose words are in the box: the ones before may have led on to it by themselves
    /// (`{TEXTID}`).
    fn catch_up(&mut self, play: &mut PlayState, thing: &Thing, talk: &Talk) {
        let (from, mut l) = (self.line, self.line);
        for _ in 0..talk.lines.len() {
            if talk.lines[l].text == play.msg_ctx.text_id {
                // Those before it have been said.
                self.line = from;
                while self.line != l {
                    self.said(play, thing);
                    self.line = talk.lines[self.line].after.then[0];
                }
                return;
            }
            match talk.lines[l].after.then.first() {
                Some(&next) => l = next,
                None => return,
            }
        }
    }

    /// The box closes by itself, as most of the original's texts do: what's to come of the line comes
    /// now, with nothing in the box.
    fn closes(&mut self, play: &mut PlayState, thing: &Thing, talk: &Talk) -> State {
        self.catch_up(play, thing, talk);
        let a = &talk.lines[self.line].after;
        a.first(play);
        let over = self.over(play, thing);
        if let Some(d) = a.does {
            (self.act, self.held) = (Some(d), false);
            self.then = a.then.clone();
            return State::Acting;
        }
        if let Some(item) = a.gives {
            self.waits = Waits::Taking(item, a.then.clone());
            return State::Talking;
        }
        if let Some(l) = self.first(play, thing, a.then.iter().copied()) {
            self.waits = Waits::Speaking(l);
            return State::Talking;
        }
        over
    }

    fn comes_of(&mut self, play: &mut PlayState, actor: &mut Actor, thing: &Thing, a: &After, costs: i16) -> State {
        if a.does.is_some() {
            play.msg_ctx.msg_mode = MSGMODE_PAUSED;
        }
        if costs != 0 {
            rupees_change_by(&mut play.save, -costs);
        }
        a.first(play);
        if let Some(d) = a.does {
            self.talked(play, thing);
            (self.act, self.held) = (Some(d), true);
            self.then = a.then.clone();
            return State::Acting;
        }
        if let Some(item) = a.gives {
            play.with_msg(|m, f| m.close_textbox(f.audio));
            self.talked(play, thing);
            self.waits = Waits::Taking(item, a.then.clone());
            return State::Talking;
        }
        let said = self.say(play, actor, thing, &a.then);
        self.talked(play, thing);
        said
    }

    /// Says the first of `then` that's to be said now in the open box, or closes it.
    fn say(&mut self, play: &mut PlayState, actor: &mut Actor, thing: &Thing, then: &[usize]) -> State {
        match self.first(play, thing, then.iter().copied()) {
            Some(l) => {
                self.said(play, thing);
                self.line = l;
                self.begins();
                actor.text_id = self.text(l);
                play.continue_textbox(actor.text_id);
                State::Talking
            }
            None => self.close(play, thing),
        }
    }

    fn close(&mut self, play: &mut PlayState, thing: &Thing) -> State {
        play.with_msg(|m, f| m.close_textbox(f.audio));
        self.over(play, thing)
    }

    /// The line has been said.
    fn said(&self, play: &mut PlayState, thing: &Thing) {
        if let Some(f) = self.talk.as_ref().and_then(|t| t.lines[self.line].once.as_ref()) {
            play.set_thing_fact(thing, f, true);
        }
    }

    fn talked(&self, play: &mut PlayState, thing: &Thing) {
        self.said(play, thing);
        if self.talk.as_ref().is_some_and(|t| !t.lines[self.line].aside) {
            play.set_thing_fact(thing, TALKED, true);
        }
    }

    fn over(&mut self, play: &mut PlayState, thing: &Thing) -> State {
        self.talked(play, thing);
        State::Idle
    }

    /// What they were told to do begins: they're not talking meanwhile.
    pub fn begin_act(&mut self) -> Option<&'static str> {
        self.state = State::Idle;
        self.act.take()
    }

    /// It's done: the box that waited says what comes next, or closes.
    pub fn done(&mut self, play: &mut PlayState, thing: &Thing) {
        let then = std::mem::take(&mut self.then);
        let held = std::mem::take(&mut self.held);
        let Some(l) = self.first(play, thing, then.into_iter()) else {
            if !held {
                return;
            }
            return play.with_msg(|m, f| m.close_textbox(f.audio));
        };
        let talk = self.talk.clone().unwrap_or_default();
        play.start_textbox(talk.lines[l].text, None);
        // Words that nothing comes of close by themselves, and they needn't stay for them.
        if !talk.lines[l].choices.is_empty() || talk.lines[l].after != After::default() {
            self.line = l;
            self.begins();
            self.state = State::Talking;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message_text::decode;

    #[test]
    fn lines_end_as_what_comes_of_them_wants() {
        let c: Conversation = serde_json::from_str(
            r#"{ "lines": [
                { "when": "me.talked", "says": "{ORIGINAL:0x5018}", "then": "offer" },
                { "says": "Hello.", "then": "offer" },
                { "id": "offer", "says": "One\ntwo\nthree?", "choices": [{ "says": "Yes", "then": "thanks" }, { "says": "No" }] },
                { "id": "thanks", "when": "day", "says": "Thanks.", "sets": { "paid": 1 } },
                { "id": "end", "says": "Bye." },
                { "says": "Come at noon.", "then": "thanks" },
                { "says": "Who?", "choices": [{ "says": "A" }, { "says": "B" }, { "says": "C" }] }
            ] }"#,
        )
        .unwrap();
        let ids: Vec<u16> = (0..7).map(|i| 0x8000 + i).collect();
        let text = |i| line_message(&c, i, &ids).unwrap().map(|b| decode(&b));
        assert_eq!(text(0), None);
        assert_eq!(text(1).unwrap(), "Hello.{TEXTID:0x8002}");
        assert_eq!(text(2).unwrap(), "One{BOX_BREAK}two\nthree?\n{TWO_CHOICE}{COLOR:ADJUSTABLE}Yes\nNo{COLOR:DEFAULT}");
        assert_eq!(text(3).unwrap(), "Thanks.{EVENT}");
        assert_eq!(text(4).unwrap(), "Bye.");
        // What's next depends, so it's looked at when Link has read it.
        assert_eq!(text(5).unwrap(), "Come at noon.{EVENT}");
        assert_eq!(text(6).unwrap(), "Who?\n{THREE_CHOICE}{COLOR:ADJUSTABLE}A\nB\nC{COLOR:DEFAULT}");
    }
}
