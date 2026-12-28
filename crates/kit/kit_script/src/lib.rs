//! Runs a project's scripts (docs/adr/0110-scripts-are-luau.md): Luau, one machine to a script.
//!
//! - **Its functions are called on what happens** (`on_start`, `on_talk`), each on its own thread of
//!   the script's, which can wait in the middle and go on some updates later.
//! - **A script never reaches the game by itself.** What it asks (`me:pos()`) stops it there with the
//!   question's name; `Script::update`'s caller answers, and it goes on in the same update.
//! - **It's shut in:** no files, no network, no other scripts; only so much memory; and one that
//!   goes on and on without waiting is stopped.
//! - **It remembers nothing.** What's to last is a fact.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;
use std::time::{Duration, Instant};

use mlua::thread::ThreadStatus;
use mlua::{Function, Lua, LuaOptions, MultiValue, StdLib, Table, Thread, VmState};

const PRELUDE: &str = include_str!("prelude.luau");
const MEMORY: usize = 32 << 20;
/// How many loops and calls one function may make before it waits, and how long it may take over
/// them.
const PATIENCE: u32 = 1_000_000;
const LONGEST: Duration = Duration::from_secs(1);
/// The clock is looked at once in so many.
const LOOK: u32 = 64;

/// What scripts and the game tell each other.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Nothing,
    YesNo(bool),
    Number(f64),
    Text(String),
    /// A place or a direction: Luau's own `vector`.
    Vector([f32; 3]),
    List(Vec<Value>),
}

/// The game's side: told a question's name and what came with it, it answers, or says what's wrong.
pub type Answer<'a> = dyn FnMut(&str, &[Value]) -> Result<Value, String> + 'a;

/// What went wrong, and on which line of the script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub line: Option<u32>,
    pub what: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.line {
            Some(n) => write!(f, "line {n}: {}", self.what),
            None => write!(f, "{}", self.what),
        }
    }
}

impl std::error::Error for Error {}

/// One of a script's functions, under way.
struct Run {
    of: &'static str,
    thread: Thread,
    /// What it's called with, after `me`.
    with: Vec<Value>,
    /// Updates left to wait.
    waits: u32,
}

/// A script being run.
pub struct Script {
    lua: Lua,
    /// Its name in what Luau says is wrong.
    name: String,
    left: Rc<Cell<(u32, Instant)>>,
    functions: BTreeMap<&'static str, Function>,
    runs: Vec<Run>,
}

impl Script {
    /// Reads `source` and runs what's outside its functions. `on` are the functions the game calls;
    /// `values` is what the script finds in `me.values`.
    pub fn new(name: &str, source: &str, on: &[&'static str], values: &serde_json::Map<String, serde_json::Value>) -> Result<Script, Error> {
        let name = name.to_string();
        let wrong = |e| error(&name, e);
        let libs = StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::BIT | StdLib::UTF8 | StdLib::VECTOR | StdLib::COROUTINE;
        let lua = Lua::new_with(libs, LuaOptions::default()).map_err(wrong)?;
        let left = Rc::new(Cell::new((PATIENCE, Instant::now())));
        (|| {
            let g = lua.globals();
            g.set("VALUES", table(&lua, values)?)?;
            let whose = name.clone();
            g.set(
                "print",
                lua.create_function(move |lua, said: MultiValue| {
                    let said: Vec<String> = said.into_iter().map(|v| lua.coerce_string(v.clone())?.map_or_else(|| v.to_string(), |s| Ok(s.to_string_lossy()))).collect::<mlua::Result<_>>()?;
                    println!("{whose}: {}", said.join(" "));
                    Ok(())
                })?,
            )?;
            lua.load(PRELUDE).set_name("=the kit").exec()?;
            for shut in ["require", "loadstring", "getfenv", "setfenv", "newproxy", "collectgarbage"] {
                g.set(shut, mlua::Nil)?;
            }
            lua.sandbox(true)?;
            lua.set_memory_limit(MEMORY)?;
            let count = left.clone();
            lua.set_interrupt(move |lua| {
                let (n, since) = count.get();
                if n == 0 || n % LOOK == 0 && since.elapsed() > LONGEST {
                    count.set((0, since));
                    // With where it is, which Luau doesn't add to an error from outside.
                    return Err(mlua::Error::runtime(lua.traceback(Some("it went on and on without waiting: a loop needs a wait() in it"), 0)?.to_string_lossy()));
                }
                count.set((n - 1, since));
                Ok(VmState::Continue)
            });
            Ok(())
        })()
        .map_err(wrong)?;
        let main = lua.load(source).set_name(format!("={name}")).into_function().and_then(|f| lua.create_thread(f)).map_err(wrong)?;
        main.resume::<()>(()).map_err(wrong)?;
        if main.status() == ThreadStatus::Resumable {
            return Err(Error { line: None, what: format!("only its functions can ask or wait: put that in one, such as {}", on.first().unwrap_or(&"on_start")) });
        }
        let mut functions = BTreeMap::new();
        for pair in lua.globals().pairs::<String, mlua::Value>() {
            let (called, v) = pair.map_err(wrong)?;
            match (on.iter().find(|o| **o == called), v) {
                (Some(on), mlua::Value::Function(f)) => {
                    functions.insert(*on, f);
                }
                (None, mlua::Value::Function(f)) if called.starts_with("on_") => {
                    return Err(Error { line: f.info().line_defined.map(|n| n as u32), what: format!("nothing calls {called}: there are {}", on.join(", ")) });
                }
                _ => {}
            }
        }
        if functions.is_empty() {
            return Err(Error { line: None, what: format!("it does nothing: it has none of {}", on.join(", ")) });
        }
        Ok(Script { lua, name, left, functions, runs: Vec::new() })
    }

    pub fn has(&self, function: &str) -> bool {
        self.functions.contains_key(function)
    }

    /// `function` has begun and isn't done.
    pub fn running(&self, function: &str) -> bool {
        self.runs.iter().any(|r| r.of == function)
    }

    /// Begins `function` with the next `update`, unless it's still under way or the script hasn't
    /// got it.
    pub fn start(&mut self, function: &str) -> Result<bool, Error> {
        self.start_with(function, Vec::new())
    }

    /// The same, with something to tell it besides `me`.
    pub fn start_with(&mut self, function: &str, with: Vec<Value>) -> Result<bool, Error> {
        let Some((of, f)) = self.functions.get_key_value(function) else { return Ok(false) };
        if self.running(function) {
            return Ok(false);
        }
        let thread = self.lua.create_thread(f.clone()).map_err(|e| error(&self.name, e))?;
        self.runs.push(Run { of, thread, with, waits: 0 });
        Ok(true)
    }

    /// Stops every function under way, wherever it is.
    pub fn leave_off(&mut self) {
        self.runs.clear();
    }

    /// One update: every function under way goes on until it waits or ends. `answer` is asked what
    /// they ask, and says what's wrong with a question that makes no sense.
    pub fn update(&mut self, answer: &mut Answer) -> Result<(), Error> {
        for run in std::mem::take(&mut self.runs) {
            if let Some(r) = self.go_on(run, answer).map_err(|e| error(&self.name, e))? {
                self.runs.push(r);
            }
        }
        Ok(())
    }

    fn go_on(&self, mut run: Run, answer: &mut Answer) -> mlua::Result<Option<Run>> {
        if run.waits > 1 {
            run.waits -= 1;
            return Ok(Some(run));
        }
        self.left.set((PATIENCE, Instant::now()));
        let me: Table = self.lua.globals().get("me")?;
        let mut with = MultiValue::new();
        with.push_back(mlua::Value::Table(me));
        for v in std::mem::take(&mut run.with) {
            with.push_back(to_lua(&self.lua, &v)?);
        }
        let mut said: MultiValue = run.thread.resume(with)?;
        while run.thread.status() == ThreadStatus::Resumable {
            let asked = said.pop_front();
            if let Some(n) = asked.as_ref().and_then(number) {
                run.waits = n as u32;
                return Ok(Some(run));
            }
            let name = asked.and_then(|v| v.as_string().map(|s| s.to_string_lossy())).unwrap_or_default();
            let args = said.iter().map(from_lua).collect::<Result<Vec<_>, _>>();
            said = match args.and_then(|a| answer(&name, &a)) {
                Ok(v) => run.thread.resume((true, to_lua(&self.lua, &v)?))?,
                Err(e) => run.thread.resume((false, e))?,
            };
        }
        Ok(None)
    }
}

fn number(v: &mlua::Value) -> Option<f64> {
    match v {
        mlua::Value::Integer(n) => Some(*n as f64),
        mlua::Value::Number(n) => Some(*n),
        _ => None,
    }
}

fn from_lua(v: &mlua::Value) -> Result<Value, String> {
    Ok(match v {
        mlua::Value::Nil => Value::Nothing,
        mlua::Value::Boolean(b) => Value::YesNo(*b),
        mlua::Value::Integer(_) | mlua::Value::Number(_) => Value::Number(number(v).unwrap_or_default()),
        mlua::Value::String(s) => Value::Text(s.to_string_lossy()),
        mlua::Value::Vector(v) => Value::Vector([v.x(), v.y(), v.z()]),
        mlua::Value::Table(t) => Value::List(t.sequence_values().map(|v| v.map_err(|e| e.to_string()).and_then(|v| from_lua(&v))).collect::<Result<_, _>>()?),
        other => return Err(format!("the game has no use for a {}", other.type_name())),
    })
}

fn to_lua(lua: &Lua, v: &Value) -> mlua::Result<mlua::Value> {
    Ok(match v {
        Value::Nothing => mlua::Value::Nil,
        Value::YesNo(b) => mlua::Value::Boolean(*b),
        Value::Number(n) => mlua::Value::Number(*n),
        Value::Text(s) => mlua::Value::String(lua.create_string(s)?),
        Value::Vector([x, y, z]) => mlua::Value::Vector(mlua::Vector::new(*x, *y, *z)),
        Value::List(l) => mlua::Value::Table(lua.create_sequence_from(l.iter().map(|v| to_lua(lua, v)).collect::<mlua::Result<Vec<_>>>()?)?),
    })
}

/// A setting's values as the script reads them.
fn table(lua: &Lua, values: &serde_json::Map<String, serde_json::Value>) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    for (k, v) in values {
        t.set(k.as_str(), json(lua, v)?)?;
    }
    Ok(t)
}

fn json(lua: &Lua, v: &serde_json::Value) -> mlua::Result<mlua::Value> {
    use serde_json::Value as J;
    Ok(match v {
        J::Null => mlua::Value::Nil,
        J::Bool(b) => mlua::Value::Boolean(*b),
        J::Number(n) => mlua::Value::Number(n.as_f64().unwrap_or_default()),
        J::String(s) => mlua::Value::String(lua.create_string(s)?),
        J::Array(l) => mlua::Value::Table(lua.create_sequence_from(l.iter().map(|v| json(lua, v)).collect::<mlua::Result<Vec<_>>>()?)?),
        J::Object(o) => mlua::Value::Table(table(lua, o)?),
    })
}

/// What Luau says is wrong, as `name:12: what` with where it was called from under it: the first
/// line that's the script's own.
fn error(name: &str, e: mlua::Error) -> Error {
    let all = match e {
        mlua::Error::SyntaxError { message, .. } | mlua::Error::RuntimeError(message) => message,
        mlua::Error::MemoryError(_) => return Error { line: None, what: "it has used up its memory".into() },
        // Said by the game's side, so without a line of its own.
        mlua::Error::CallbackError { traceback, cause } => format!("{cause}\n{traceback}"),
        e => e.to_string(),
    };
    let first = all.lines().next().unwrap_or_default();
    let at = |l: &str| -> Option<(u32, usize)> {
        let from = l.find(&format!("{name}:"))? + name.len() + 1;
        let n: String = l[from..].chars().take_while(char::is_ascii_digit).collect();
        Some((n.parse().ok()?, from + n.len()))
    };
    let what = match at(first) {
        Some((_, end)) => first[end..].trim_start_matches(':').trim(),
        None => first.trim_start_matches("runtime error: ").strip_prefix("the kit:").and_then(|r| r.split_once(": ")).map_or(first, |(_, w)| w),
    };
    Error { line: all.lines().find_map(at).map(|(n, _)| n), what: what.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ON: [&str; 2] = ["on_start", "on_talk"];

    fn script(source: &str) -> Result<Script, Error> {
        Script::new("scripts/test.luau", source, &ON, &serde_json::Map::new())
    }

    fn wrong(source: &str) -> String {
        script(source).err().expect("nothing wrong").to_string()
    }

    /// `source` run for `updates`, with what it asked: `near_link` holds from the third time on.
    fn run(source: &str, updates: usize) -> (Vec<String>, Result<(), Error>) {
        let mut s = script(source).unwrap();
        s.start("on_start").unwrap();
        let (mut asked, mut near) = (Vec::new(), 0);
        for _ in 0..updates {
            let r = s.update(&mut |name, args| {
                let args: Vec<String> = args.iter().map(|a| format!("{a:?}")).collect();
                asked.push(format!("{name}({})", args.join(", ")));
                match name {
                    "near_link" => {
                        near += 1;
                        Ok(Value::YesNo(near == 3))
                    }
                    "pos" => Ok(Value::Vector([1.0, 2.0, 3.0])),
                    "world_get" => Err("there's no fact \"gaint\"".into()),
                    _ => Ok(Value::Nothing),
                }
            });
            if r.is_err() {
                return (asked, r);
            }
        }
        (asked, Ok(()))
    }

    #[test]
    fn a_script_waits_in_the_middle() {
        let (asked, r) = run("function on_start(me) wait(0.1) wait_until(function() return me:near_link(100) end) me:put(me:pos() + vector.create(0, 1, 0)) end", 20);
        assert_eq!(r, Ok(()));
        assert_eq!(asked, ["near_link(Number(100.0))", "near_link(Number(100.0))", "near_link(Number(100.0))", "pos()", "put(Vector([1.0, 3.0, 3.0]))"]);
        // Two updates for the tenth of a second, then once each.
        assert_eq!(run("function on_start(me) wait(0.1) me:pos() end", 2).0.len(), 0);
        assert_eq!(run("function on_start(me) wait(0.1) me:pos() end", 3).0.len(), 1);
        assert_eq!(run("function on_start(me) while true do me:pos() wait() end end", 5).0.len(), 5);
    }

    #[test]
    fn whats_wrong_is_on_its_line() {
        assert!(wrong("function on_start(me)\n  x = = 1\nend").starts_with("line 2: "), "{}", wrong("function on_start(me)\n  x = = 1\nend"));
        assert_eq!(wrong("-- nothing"), "it does nothing: it has none of on_start, on_talk");
        assert_eq!(wrong("\nfunction on_strat(me) end"), "line 2: nothing calls on_strat: there are on_start, on_talk");
        assert_eq!(wrong("function on_start(me) end\nme:pos()"), "only its functions can ask or wait: put that in one, such as on_start");
        let line = |source: &str| run(source, 3).1.unwrap_err().to_string();
        assert_eq!(line("function on_start(me)\n\n  world.get(\"gaint\")\nend"), "line 3: there's no fact \"gaint\"");
        assert_eq!(line("function on_start(me)\n  local n = nil + 1\nend"), "line 2: attempt to perform arithmetic (add) on nil and number");
        assert_eq!(line("function on_start(me)\n  me.pos()\nend"), "line 2: write me:pos(...), with a colon");
        assert_eq!(line("function on_start(me)\n  world:get(\"x\")\nend"), "line 2: write world.get(...), with a dot");
        assert_eq!(line("function on_start(me)\n  while true do end\nend"), "line 2: it went on and on without waiting: a loop needs a wait() in it");
        assert_eq!(line("function on_start(me)\n  while true do pcall(function() while true do end end) end\nend"), "line 2: it went on and on without waiting: a loop needs a wait() in it");
        assert_eq!(line("function on_start(me)\n  local t = {} while true do table.insert(t, string.rep(\"x\", 100000) .. #t) end\nend"), "it has used up its memory");
        // Few loops, but slow ones.
        assert!(line("function on_start(me)\n  while true do string.rep(\"x\", 1000000) end\nend").ends_with("needs a wait() in it"));
        // What a script catches itself is its own business.
        assert_eq!(run("function on_start(me) if not pcall(world.get, \"gaint\") then me:pos() end end", 3).0.len(), 2);
    }

    #[test]
    fn a_script_is_shut_in() {
        for name in ["io", "require", "loadstring", "getfenv", "setfenv", "debug", "coroutine", "collectgarbage", "os", "package", "VALUES"] {
            let source = format!("function on_start(me) if {name} ~= nil then me:sound(\"{name}\") end end");
            assert_eq!(run(&source, 2), (vec![], Ok(())), "{name}");
        }
        // Nor can it spoil what it's given.
        assert!(run("function on_start(me) me.pos = nil end", 2).1.is_err());
        assert!(run("function on_start(me) string.rep = nil end", 2).1.is_err());
    }

    #[test]
    fn a_script_reads_its_values() {
        let values = json!({ "speed": 3.5, "names": ["a", "b"], "loud": true });
        let mut s = Script::new("x", "local n = me.values.names\nfunction on_start(me) me:play(n[2], me.values.speed, me.values.loud) end", &ON, values.as_object().unwrap()).unwrap();
        s.start("on_start").unwrap();
        assert!(!s.start("on_start").unwrap(), "it's under way");
        let mut asked = Vec::new();
        s.update(&mut |_, a| {
            asked.extend(a.to_vec());
            Ok(Value::Nothing)
        })
        .unwrap();
        assert_eq!(asked, [Value::Text("b".into()), Value::Number(3.5), Value::YesNo(true)]);
        assert!(!s.running("on_start") && s.start("on_start").unwrap());
    }
}
