# 0110: Scripts are Luau, and ask rather than reach

- **Status:** accepted (2026-12-26), built
- **Date:** 2026-12-26
- **Builds on:** [ADR 0109](0109-a-general-engine-beside-the-port.md), decision 4: Luau, to be proven in the first
  slice before anything depends on it.
- **For whoever writes one:** [docs/engine/SCRIPTS.md](../engine/SCRIPTS.md)

## Context

Settings say what the original's things do. What they don't say needs a language that can wait in the middle of
something, that's safe to run when somebody else wrote it (projects are meant to be shared), and that says what's wrong
on the line it's wrong on.

## Decision

1. **Luau through `mlua`** (0.12, built from the source it brings; it needs the C++ compiler Rust on Windows needs
   anyway). A crate of its own, `kit_script`, knows the language and nothing of the game.
2. **A script never calls into the game. It asks.** Everything it can do is a function written in Luau
   (`prelude.luau`) that stops the script there with a question; the game answers and it goes on, in the same update.
   A question that's a number is a wait. So waiting and asking are one mechanism, the game's state is never lent to the
   language, and there's no unsafe code between the two.
3. **One machine to a thing,** so that no script can spoil another's variables, and all of it goes with the thing.
4. **Shut in:** no files, no network, no loading of other code; 32 MB; a million loops or calls, or one second, without
   waiting and it's stopped. After a mistake the thing does nothing more, and the screen says the file, the line and
   what.
5. **It has the names the rest of a project has:** the conditions, the facts, the items, checked the same way.
6. **Nothing of a script is saved.** When Link comes back it begins again and looks at the facts.
7. **A figure and a piece of ground** are what a script is given to for now, not every thing: a script and a ready-made
   behaviour moving one body would need rules for who wins.
8. **Its words go into the box as the original's people speak to him:** Link is made to listen first (a talk accepted
   for him), and let go once the script has done talking.

## Consequences

- `coroutine` is not there for scripts: a question asked inside one of their own would have nobody to answer it.
  Nor can one be asked inside `table.sort`'s comparison.
- What a script can do grows by a line in `prelude.luau`, an answer in `kit_play::scripted` and a line in SCRIPTS.md; a
  test runs that page's examples.
- A model the original gives its textures as it draws it comes out black ([BACKLOG](../BACKLOG.md) #121).
