//! How the files are laid out: as someone writes them by hand, a thing or a spawn to a line.

/// The longest line something is put on whole.
const WIDTH: usize = 150;

/// `json` (without spaces) with what's short on one line, and what isn't an entry to a line. What a
/// file holds at the top is always an entry to a line.
pub fn lay_out(json: &str) -> String {
    let mut out = String::new();
    put(json, 0, &mut out);
    out.push('\n');
    out
}

fn put(v: &str, depth: usize, out: &mut String) {
    let line = one_line(v);
    if !v.starts_with(['{', '[']) || v.len() == 2 || (depth > 0 && depth * 2 + line.len() <= WIDTH && !lists_objects(v)) {
        out.push_str(&line);
        return;
    }
    let open = &v[..1];
    out.push_str(open);
    for (i, e) in entries(v).into_iter().enumerate() {
        out.push_str(if i == 0 { "\n" } else { ",\n" });
        out.push_str(&"  ".repeat(depth + 1));
        let value = if open == "{" { after_key(e) } else { 0 };
        if value > 0 {
            out.push_str(&e[..value]);
            out.push(' ');
        }
        put(&e[value..], depth + 1, out);
    }
    out.push('\n');
    out.push_str(&"  ".repeat(depth));
    out.push_str(&v[v.len() - 1..]);
}

/// A list of things, or things by name: each has its line, however short.
fn lists_objects(v: &str) -> bool {
    entries(v).iter().any(|e| e[if v.starts_with('{') { after_key(e) } else { 0 }..].starts_with('{') && (v.starts_with('[') || entries(v).len() > 1))
}

fn one_line(v: &str) -> String {
    let mut out = String::new();
    for (i, c) in outside_strings(v) {
        let next = v[i + c.len_utf8()..].chars().next();
        match c {
            Char::In(c) => out.push(c),
            Char::Out('{') if next != Some('}') => out.push_str("{ "),
            Char::Out('}') if !out.ends_with('{') => out.push_str(" }"),
            Char::Out(',') => out.push_str(", "),
            Char::Out(':') => out.push_str(": "),
            // 100.0 is 100.
            Char::Out('.') if whole(&v[i + 1..]) => {}
            Char::Out('0') if v[..i].ends_with('.') && whole(&v[i..]) => {}
            Char::Out(c) => out.push(c),
        }
    }
    out
}

/// What's after a number's point is only `0`.
fn whole(v: &str) -> bool {
    v.strip_prefix('0').is_some_and(|v| !v.starts_with(|c: char| c.is_ascii_digit() || c == 'e'))
}

/// What's between the brackets of `v`, split at its own commas.
fn entries(v: &str) -> Vec<&str> {
    let (mut depth, mut from, mut out) = (0, 1, Vec::new());
    for (i, c) in outside_strings(v) {
        match c {
            Char::Out('{' | '[') => depth += 1,
            Char::Out('}' | ']') => depth -= 1,
            Char::Out(',') if depth == 1 => {
                out.push(&v[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    if v.len() > 2 {
        out.push(&v[from..v.len() - 1]);
    }
    out
}

/// Where the value starts in `"key":value`.
fn after_key(e: &str) -> usize {
    outside_strings(e).find(|(_, c)| matches!(c, Char::Out(':'))).map_or(0, |(i, _)| i + 1)
}

/// A letter of a string (with its quotes), or one of the marks between them.
#[derive(Clone, Copy)]
enum Char {
    In(char),
    Out(char),
}

impl Char {
    fn len_utf8(self) -> usize {
        let (Char::In(c) | Char::Out(c)) = self;
        c.len_utf8()
    }
}

fn outside_strings(v: &str) -> impl Iterator<Item = (usize, Char)> + '_ {
    let (mut inside, mut escaped) = (false, false);
    v.char_indices().map(move |(i, c)| {
        let was = inside;
        match c {
            _ if escaped => escaped = false,
            '\\' if inside => escaped = true,
            '"' => inside = !inside,
            _ => {}
        }
        (i, if was || inside { Char::In(c) } else { Char::Out(c) })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_read_as_if_written_by_hand() {
        let j = r#"{"format":1,"none":{},"spawns":{"gate":{"at":[120.0,0.0,-340.05]},"well":{"at":[-60,25,900]}},"lines":[{"says":"A, \"b\": {c}\\"}],"facts":{"a":{}},"path":[[1,2,3],[4,5,6]]}"#;
        let is = r#"{
  "format": 1,
  "none": {},
  "spawns": {
    "gate": { "at": [120, 0, -340.05] },
    "well": { "at": [-60, 25, 900] }
  },
  "lines": [
    { "says": "A, \"b\": {c}\\" }
  ],
  "facts": { "a": {} },
  "path": [[1, 2, 3], [4, 5, 6]]
}
"#;
        assert_eq!(lay_out(j), is);
        let back: serde_json::Value = serde_json::from_str(is).unwrap();
        assert_eq!(back, serde_json::from_str::<serde_json::Value>(&j.replace("120.0,0.0", "120,0")).unwrap());
        let long = format!(r#"{{"a":[{}]}}"#, vec!["[100,200,300]"; 40].join(","));
        assert_eq!(lay_out(&long).lines().count(), 44);
    }
}
