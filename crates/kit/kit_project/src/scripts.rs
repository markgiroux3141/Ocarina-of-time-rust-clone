//! What can be told of a script without running it: the names it says outright, as in
//! `link:go_to("cave.mouth")`. One it puts together as it runs is looked at then.

use crate::things::Catalogue;
use crate::{Problem, Project, SCRIPT};

/// Each call of `function` in `source` whose first argument is words in quotes: its line, and those.
fn calls<'a>(source: &'a str, function: &str) -> Vec<(usize, &'a str)> {
    let mut out = Vec::new();
    let b = source.as_bytes();
    // Past the next `end`, or everything.
    let past = |from: usize, end: &str| source[from..].find(end).map_or(b.len(), |n| from + n + end.len());
    // The closing quote of the string that opens at `from`; none if its line ends first.
    let closes = |from: usize| {
        let mut i = from + 1;
        while i < b.len() && b[i] != b[from] && b[i] != b'\n' {
            i += if b[i] == b'\\' { 2 } else { 1 };
        }
        (i < b.len() && b[i] == b[from]).then_some(i)
    };
    let blank = |mut i: usize| {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        i
    };
    let mut i = 0;
    while i < b.len() {
        let rest = &b[i..];
        if rest.starts_with(b"--[[") || rest.starts_with(b"[[") {
            i = past(i, "]]");
        } else if rest.starts_with(b"--") {
            i = past(i, "\n");
        } else if matches!(b[i], b'"' | b'\'' | b'`') {
            i = closes(i).map_or(i, |c| c) + 1;
        } else if rest.starts_with(function.as_bytes()) && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || matches!(b[i - 1], b'_' | b'.' | b':'))) {
            let line = 1 + b[..i].iter().filter(|c| **c == b'\n').count();
            i = blank(i + function.len());
            if b.get(i) != Some(&b'(') {
                continue;
            }
            i = blank(i + 1);
            if let Some(end) = b.get(i).filter(|q| matches!(q, b'"' | b'\'')).and_then(|_| closes(i)) {
                let said = &source[i + 1..end];
                // (`"cave." .. name` isn't all of it)
                if matches!(b.get(blank(end + 1)), Some(b',' | b')')) && !said.contains('\\') {
                    out.push((line, said));
                }
                i = end + 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

impl Project {
    /// A place and its spawn as `cave.mouth` says them, or `cave` for its first; or what's wrong.
    pub fn way(&self, s: &str) -> Result<(String, String), String> {
        use crate::nearest;
        let (to, spawn) = s.split_once('.').map_or((s, None), |(p, s)| (p, Some(s)));
        let p = self.places.get(to).ok_or_else(|| format!("there's no place \"{to}\"{}", nearest(to, self.places.keys())))?;
        let spawn = spawn.unwrap_or_else(|| p.first_spawn());
        if !p.has_spawn(spawn) {
            return Err(format!("\"{to}\" has no spawn \"{spawn}\"{}", nearest(spawn, p.spawns.keys())));
        }
        Ok((to.into(), spawn.into()))
    }

    /// The names scripts say outright that there aren't.
    pub(crate) fn check_scripts(&self, kinds: &Catalogue) -> Vec<Problem> {
        let mut out = Vec::new();
        for (id, source) in &self.scripts {
            let mut look = |function: &str, wrong: &dyn Fn(&str) -> Option<String>| {
                for (line, said) in calls(source, function) {
                    out.extend(wrong(said).map(|e| Problem { file: format!("scripts/{id}.{SCRIPT}"), what: format!("line {line}: {function}: {e}") }));
                }
            };
            look("link:go_to", &|s| self.way(s).err());
            look("link:take", &|s| self.cant_take(kinds, s));
            look("me:give", &|s| (!kinds.items.contains(&s) && !self.info.items.contains_key(s)).then(|| self.unknown_item(s, &kinds.items)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_are_found_where_they_are_calls() {
        let source = "-- link:go_to(\"no\")\n--[[ link:go_to(\"no\")\n]]\nlink:go_to(\"cave.mouth\")\nlink:go_to ( 'yard' , \"white\")\nme:say(\"link:go_to('no')\")\n\
            link:go_to(\"cave.\" .. name)\nlink:go_to(where)\nmy_link:go_to(\"no\") me:say('it\\'s') link:go_to(\"é\")\nlink:go_to(\"open";
        assert_eq!(calls(source, "link:go_to"), [(4, "cave.mouth"), (5, "yard"), (9, "é")]);
    }
}
