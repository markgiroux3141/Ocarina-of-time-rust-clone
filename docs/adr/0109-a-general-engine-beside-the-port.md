# 0109: A general engine beside the port

- **Status:** accepted (2026-12-26), being built: slice 1
- **Date:** 2026-12-26
- **Builds on:** [ADR 0002](0002-crate-layout.md) (the layers, a new one here).
- **The whole plan:** [docs/engine/ARCHITECTURE.md](../engine/ARCHITECTURE.md), with its evidence in
  [ACTOR-CENSUS.md](../engine/ACTOR-CENSUS.md).

## Context

The port plays all of the original (429 of 429 actors). The aim was always to make worlds of one's own, and the
original's code gets in the way of that: Dampé deletes himself anywhere but the graveyard between 18:00 and 21:00,
a chest's memory is a number from 0 to 31 picked by hand, a person's words are ids in a table.

## Decision

1. **A second game program beside the port, started from copies of its code.** The port is frozen (but for real
   porting mistakes), because it's what the new one is checked against. This replaces the refactoring of the ported
   actors ([EDITOR-ACTORS.md](../EDITOR-ACTORS.md), Decisions, 2).
2. **Things made of behaviours with named settings;** named facts in place of flags; one condition language.
3. **Gates read, switches don't push.** State is described by conditions; actions are for one-time happenings.
4. **Luau for scripts,** proven in the first slice before anything depends on it. The original's bosses stay Rust.
5. **Projects are folders of JSON and script files.** They name the original's assets and never contain them, so
   one can be shared: whoever plays it brings their own ROM.
6. **20 updates a second, 4:3, the N64 renderer,** unchanged.
7. **The original's bugs are fixed by default,** and each fix is listed.

A new layer, `crates/kit/`, holds it. It depends on the engine only, never on the port, and names no place, person
or story event of the original.

## Consequences

- A fault found in code both have is fixed twice.
- The kit must match the port update by update for Link alone, and a tool compares them.
- For a while the kit's copies still name the original's places. A test lists what's left, and the list only shrinks.
