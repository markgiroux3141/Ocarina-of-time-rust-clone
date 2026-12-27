# 0111: The editor edits worlds

- **Status:** accepted (2026-12-26), built
- **Date:** 2026-12-26
- **Builds on:** [ADR 0109](0109-a-general-engine-beside-the-port.md) (projects), [ADR 0077](0077-the-actors-tab.md) and
  [ADR 0078](0078-actor-models-captured-from-the-game.md) (the port's actors in the editor)
- **For whoever makes one:** [docs/engine/MAKING-A-WORLD.md](../engine/MAKING-A-WORLD.md)

## Context

The editor drew one level at a time, for the port, with the original's packed actor settings. A project is several places,
with things that name each other across them. The last step of the first slice is that a yard with a gate, a chest and Dampé
can be made without opening a file.

## Decision

1. **The same editor, with a world open or without.** The ground is drawn by the same tools, whoever plays it. Without a
   world it edits level files for the port as before. With one, the actors' tool gives way to Things, Starts and Walk.
   So `overworld_editor` is built on both the port and the kit, the second crate allowed to be.
2. **A place keeps the drawing it's made from** beside its model: `places/<id>/shape.json` is the level builder's document,
   and saving exports `model/` from it, on a thread of its own. A place without one (the original's, or a model made
   elsewhere) can be filled but not redrawn.
3. **The panels are made from the kit's catalogue.** There's a control for each kind of setting and none for any single
   thing, so a new prefab is in the editor without a line written there.
4. **Names are the kit's to change.** `kit_project::names` finds what names something and renames it everywhere; the editor
   and any other tool use the same.
5. **One undo for the whole world:** a step is all of it, shared with the step before where nothing changed. Going to another
   place is not a step.
6. **What stands on a floor stays on it.** The files hold plain heights, so the game has nothing to work out. The editor moves
   what stood on the ground, within one unit, when the ground is built anew, in the same step as the change that moved it.
7. **The things' pictures come from the kit's own drawing** (`kit looks`), as the actors' do from the port's.
8. **The files are shared with other programs.** They're looked at each second; a change is read as a step, unless there's
   something unsaved, and then saving asks. Playing starts the `kit` program on the saved files, which follows them.
9. **A deleted place's folder is moved** to the project's `.deleted`, never removed.

## Consequences

- The editor is tested without a window: its frames run on made-up clicks and keys, found by the words on the screen
  (`app/world_ui/tests.rs`). One test draws the first slice's yard. The same harness writes pictures of the panels
  (`UI_PICTURES`).
- Actors and texts placed in a level file for the port don't come along when the level is added to a world. The editor says
  how many were left out.
- `shape.json` isn't read by the game: a shared world works without it, but can't be redrawn.
