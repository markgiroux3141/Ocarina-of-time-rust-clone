//! Conditions: the one small language used wherever something depends on something.
//!
//! ```text
//! yard_switch.on
//! child and time from 18:00 to 21:00
//! has bow and not (gate_guard.paid or eggs_delivered < 3)
//! ```

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::values::{Age, TimeOfDay};

/// Something that holds or doesn't.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Condition {
    Not(Box<Condition>),
    /// Every one of them.
    All(Vec<Condition>),
    /// Any of them.
    Any(Vec<Condition>),
    /// Link's age.
    Link(Age),
    Day,
    Night,
    /// From the first time up to the second, over midnight if that's earlier.
    Time(TimeOfDay, TimeOfDay),
    /// Link has this item.
    Has(String),
    /// Link has this mask on.
    Wears(String),
    /// A fact isn't 0 (`gate.open`), or compares so with a number (`eggs >= 3`).
    Fact(String, Option<(Compare, i32)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compare {
    Is,
    IsNot,
    Less,
    AtMost,
    More,
    AtLeast,
}

impl Compare {
    pub const ALL: [(Compare, &'static str); 6] = [(Compare::Is, "="), (Compare::IsNot, "!="), (Compare::AtMost, "<="), (Compare::AtLeast, ">="), (Compare::Less, "<"), (Compare::More, ">")];

    pub fn holds(self, a: i32, b: i32) -> bool {
        match self {
            Compare::Is => a == b,
            Compare::IsNot => a != b,
            Compare::Less => a < b,
            Compare::AtMost => a <= b,
            Compare::More => a > b,
            Compare::AtLeast => a >= b,
        }
    }

    pub fn sign(self) -> &'static str {
        Compare::ALL.iter().find(|c| c.0 == self).map_or("", |c| c.1)
    }
}

/// The words a fact can't be called.
pub const WORDS: &[&str] = &["and", "or", "not", "child", "adult", "day", "night", "time", "from", "to", "has", "wears"];

/// What a condition asks about.
pub trait Asked {
    fn link(&self) -> Age;
    fn night(&self) -> bool;
    /// The time, on the game's clock (`TimeOfDay::game_clock`).
    fn clock(&self) -> u16;
    fn has(&self, item: &str) -> bool;
    fn wears(&self, mask: &str) -> bool;
    fn fact(&self, name: &str) -> i32;
}

impl Condition {
    pub fn holds(&self, w: &impl Asked) -> bool {
        match self {
            Condition::Not(c) => !c.holds(w),
            Condition::All(v) => v.iter().all(|c| c.holds(w)),
            Condition::Any(v) => v.iter().any(|c| c.holds(w)),
            Condition::Link(a) => w.link() == *a,
            Condition::Day => !w.night(),
            Condition::Night => w.night(),
            Condition::Time(from, to) => {
                let (now, from, to) = (w.clock(), from.game_clock(), to.game_clock());
                if from <= to { (from..to).contains(&now) } else { now >= from || now < to }
            }
            Condition::Has(i) => w.has(i),
            Condition::Wears(m) => w.wears(m),
            Condition::Fact(f, None) => w.fact(f) != 0,
            Condition::Fact(f, Some((c, n))) => c.holds(w.fact(f), *n),
        }
    }

    /// Hands every fact's name to `f`, which may change it.
    pub fn facts_mut(&mut self, f: &mut impl FnMut(&mut String)) {
        match self {
            Condition::Not(c) => c.facts_mut(f),
            Condition::All(v) | Condition::Any(v) => v.iter_mut().for_each(|c| c.facts_mut(f)),
            Condition::Fact(n, _) => f(n),
            _ => {}
        }
    }

    /// Hands every question in it to `f`.
    pub fn asks(&self, f: &mut impl FnMut(&Condition)) {
        match self {
            Condition::Not(c) => c.asks(f),
            Condition::All(v) | Condition::Any(v) => v.iter().for_each(|c| c.asks(f)),
            _ => f(self),
        }
    }

    /// How tightly it's written: `or` is loosest, then `and`, then `not` and the rest.
    fn rank(&self) -> u8 {
        match self {
            Condition::Any(_) => 0,
            Condition::All(_) => 1,
            _ => 2,
        }
    }
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let inside = |c: &Condition, rank: u8| if c.rank() <= rank { format!("({c})") } else { c.to_string() };
        let list = |v: &[Condition], rank: u8, word: &str| v.iter().map(|c| inside(c, rank)).collect::<Vec<_>>().join(word);
        match self {
            Condition::Not(c) => write!(f, "not {}", inside(c, 1)),
            Condition::All(v) => f.write_str(&list(v, 1, " and ")),
            Condition::Any(v) => f.write_str(&list(v, 0, " or ")),
            Condition::Link(Age::Child) => f.write_str("child"),
            Condition::Link(Age::Adult) => f.write_str("adult"),
            Condition::Day => f.write_str("day"),
            Condition::Night => f.write_str("night"),
            Condition::Time(a, b) => write!(f, "time from {a} to {b}"),
            Condition::Has(i) => write!(f, "has {i}"),
            Condition::Wears(m) => write!(f, "wears {m}"),
            Condition::Fact(n, None) => f.write_str(n),
            Condition::Fact(n, Some((c, v))) => write!(f, "{n} {} {v}", c.sign()),
        }
    }
}

impl FromStr for Condition {
    type Err = String;

    fn from_str(s: &str) -> Result<Condition, String> {
        let mut p = Parser { words: words(s)?, at: 0 };
        let c = p.any()?;
        match p.peek() {
            None => Ok(c),
            Some(w) => Err(format!("\"{w}\" doesn't belong {}: join conditions with \"and\" or \"or\"", p.after())),
        }
    }
}

impl Serialize for Condition {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Condition {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        s.parse().map_err(|e| serde::de::Error::custom(format!("the condition \"{s}\": {e}")))
    }
}

fn words(s: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = s.trim_start();
    while let Some(c) = rest.chars().next() {
        let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':');
        let sign = Compare::ALL.iter().find(|x| rest.starts_with(x.1)).map(|x| x.1.len());
        let n = if c == '(' || c == ')' {
            1
        } else if let Some(n) = sign {
            n
        } else {
            let minus = (c == '-') as usize;
            minus + rest[minus..].find(|c| !word(c)).unwrap_or(rest.len() - minus)
        };
        if n == 0 || &rest[..n] == "-" {
            return Err(format!("\"{c}\" can't be in a condition"));
        }
        out.push(rest[..n].to_string());
        rest = rest[n..].trim_start();
    }
    Ok(out)
}

struct Parser {
    words: Vec<String>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&str> {
        self.words.get(self.at).map(String::as_str)
    }

    fn take(&mut self, w: &str) -> bool {
        let found = self.peek() == Some(w);
        self.at += found as usize;
        found
    }

    /// Where the parser is, for a message.
    fn after(&self) -> String {
        match self.at {
            0 => "at the start".into(),
            n => format!("after \"{}\"", self.words[n - 1]),
        }
    }

    fn wants<T>(&self, what: &str) -> Result<T, String> {
        Err(match self.peek() {
            Some(w) => format!("{what} should come {}, not \"{w}\"", self.after()),
            None => format!("{what} should come {}", self.after()),
        })
    }

    fn any(&mut self) -> Result<Condition, String> {
        let mut v = vec![self.all()?];
        while self.take("or") {
            v.push(self.all()?);
        }
        Ok(if v.len() == 1 { v.remove(0) } else { Condition::Any(v) })
    }

    fn all(&mut self) -> Result<Condition, String> {
        let mut v = vec![self.one()?];
        while self.take("and") {
            v.push(self.one()?);
        }
        Ok(if v.len() == 1 { v.remove(0) } else { Condition::All(v) })
    }

    fn time(&mut self) -> Result<TimeOfDay, String> {
        match self.peek().map(str::parse::<TimeOfDay>) {
            Some(Ok(t)) => {
                self.at += 1;
                Ok(t)
            }
            _ => self.wants("a time such as 18:30"),
        }
    }

    fn one(&mut self) -> Result<Condition, String> {
        if self.take("not") {
            return Ok(Condition::Not(Box::new(self.one()?)));
        }
        if self.take("(") {
            let c = self.any()?;
            return if self.take(")") { Ok(c) } else { self.wants("\")\"") };
        }
        for (w, c) in [("child", Condition::Link(Age::Child)), ("adult", Condition::Link(Age::Adult)), ("day", Condition::Day), ("night", Condition::Night)] {
            if self.take(w) {
                return Ok(c);
            }
        }
        if self.take("time") {
            if !self.take("from") {
                return self.wants("\"from\"");
            }
            let from = self.time()?;
            if !self.take("to") {
                return self.wants("\"to\"");
            }
            return Ok(Condition::Time(from, self.time()?));
        }
        for (w, what, of) in [("has", "an item", Condition::Has as fn(String) -> Condition), ("wears", "something to wear", Condition::Wears)] {
            if self.take(w) {
                return match self.peek().filter(|w| crate::is_id(w) && !WORDS.contains(w)).map(str::to_string) {
                    Some(i) => {
                        self.at += 1;
                        Ok(of(i))
                    }
                    None => self.wants(what),
                };
            }
        }
        let Some(name) = self.peek().filter(|w| w.split('.').all(crate::is_id) && !WORDS.contains(w)).map(str::to_string) else {
            return self.wants("a condition");
        };
        self.at += 1;
        let Some(&(c, _)) = self.peek().and_then(|w| Compare::ALL.iter().find(|c| c.1 == w)) else { return Ok(Condition::Fact(name, None)) };
        self.at += 1;
        match self.peek().map(str::parse::<i32>) {
            Some(Ok(n)) => {
                self.at += 1;
                Ok(Condition::Fact(name, Some((c, n))))
            }
            _ => self.wants("a whole number"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct W {
        adult: bool,
        time: &'static str,
    }

    impl Asked for W {
        fn link(&self) -> Age {
            if self.adult { Age::Adult } else { Age::Child }
        }
        fn night(&self) -> bool {
            false
        }
        fn clock(&self) -> u16 {
            self.time.parse::<TimeOfDay>().unwrap().game_clock()
        }
        fn has(&self, item: &str) -> bool {
            item == "bow"
        }
        fn wears(&self, mask: &str) -> bool {
            mask == "bunny_hood"
        }
        fn fact(&self, name: &str) -> i32 {
            match name {
                "yard_switch.on" => 1,
                "eggs" => 3,
                _ => 0,
            }
        }
    }

    fn holds(s: &str, w: &W) -> bool {
        s.parse::<Condition>().unwrap_or_else(|e| panic!("{s}: {e}")).holds(w)
    }

    #[test]
    fn they_hold_or_not() {
        let w = W { adult: false, time: "18:30" };
        for s in [
            "yard_switch.on",
            "child and time from 18:00 to 21:00",
            "has bow and not gate_guard.paid",
            "eggs = 3 and eggs != 2 and eggs >= 3 and eggs <= 3 and eggs > -1 and eggs < 4",
            // "and" before "or", unless in brackets
            "child or adult and night",
            "not (adult or night)",
            "day",
        ] {
            assert!(holds(s, &w), "{s}");
        }
        for s in ["(child or adult) and night", "not child", "time from 19:00 to 18:00", "has hookshot", "hills.door.unlocked"] {
            assert!(!holds(s, &w), "{s}");
        }
        // Up to the end, not at it; and over midnight.
        assert!(!holds("time from 18:00 to 21:00", &W { adult: true, time: "21:00" }));
        assert!(holds("time from 18:00 to 21:00", &W { adult: true, time: "18:00" }));
        for (time, night) in [("23:00", true), ("02:00", true), ("12:00", false)] {
            assert_eq!(holds("time from 21:00 to 6:00", &W { adult: true, time }), night, "{time}");
        }
    }

    #[test]
    fn they_are_written_back_as_they_read() {
        for s in ["not (a.b or c) and d", "(a or b) and (c or d)", "a or b and not c", "time from 18:00 to 21:00", "a.b.c >= -2", "not not a", "has bow", "a and (b and c)"] {
            let c: Condition = s.parse().unwrap();
            assert_eq!(c.to_string(), s);
            assert_eq!(c.to_string().parse::<Condition>().unwrap(), c);
        }
    }

    #[test]
    fn mistakes_say_where() {
        for (s, says) in [
            ("", "a condition should come at the start"),
            ("child and", "a condition should come after \"and\""),
            ("child night", "\"night\" doesn't belong after \"child\""),
            ("time from 18 to 21", "a time such as 18:30 should come after \"from\", not \"18\""),
            ("(child", "\")\" should come after \"child\""),
            ("eggs > many", "a whole number should come after \">\", not \"many\""),
            ("has", "an item should come after \"has\""),
            ("child && adult", "\"&\" can't be in a condition"),
        ] {
            let e = s.parse::<Condition>().unwrap_err();
            assert!(e.contains(says), "{s}: {e}");
        }
    }
}
