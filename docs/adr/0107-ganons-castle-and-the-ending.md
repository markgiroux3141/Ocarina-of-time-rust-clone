# 0107: Ganon's Castle and the ending

- **Status:** accepted, built in GAME-19 (2026-12-26)
- **Date:** 2026-12-26
- **Builds on:** [ADR 0106](0106-the-desert-and-the-spirit-temple.md) (how a phase is built),
  [ADR 0076](0076-the-magic-meter-the-great-fairy-the-spin-attack-and-the-return-entrances.md) (the magic meter),
  [ADR 0022](0022-cutscenes.md) (the scripts and their destinations).

## Context

Phase 19 (GAME-19), the whole of it: the spells and the magic arrows, the castle, Ganondorf, the
escape, Ganon, the ending and the credits. The ending is the first part of the game that nobody plays:
22 scenes and layers, each script leading to the next. It also needs what no scene before it did: a
picture turned to one colour, a second table of texts, a cape whose points the game writes itself.

## Decision

1. **Every overlay whole:** the `Magic_*` and `Arrow_*`, the `Bg_Gnd_*`, `Demo_Kekkai`, `Boss_Ganon`,
   `Boss_Ganon2`, `En_Zl1` to `En_Zl3`, `Demo_Gt`, `Demo_Ec`, `End_Title`, and `En_Ds`. Of `Demo_6K`,
   `Demo_Du`, `En_Xc` and `En_Viewer`, what was left.
2. **The tint is the renderer's** (`eng_render::vis_mono`): the pass is split after the screen's fill,
   the frame so far copied and blended over itself in shades of the script's colour. The HUD and the
   texts go over it, as `VisMono_Draw` has them. The C does it in place on the frame buffer, strip by
   strip; the picture is the same, not the steps.
3. **The staff roll has its own table of texts** (`MessageTable::staff`, `sStaffMessageEntryTable`),
   chosen by the text's number as `Message_OpenText` does, with its own size and spacing.
4. **A draw can say how long its normals are** (`DrawParams::normal_length`): the RSP doesn't normalise
   them, and the cape's are 30 of 127 long. Baked meshes' stay full.
5. **The scene's textures can be written while it runs,** as a room's already could
   (`SceneRegion`): the windows of the tower's top, broken.
6. **A fragment list that isn't baked is an error in the log,** no longer nothing: seven kinds had
   been missing since they were ported.
7. **The ending is one scripted run** (`Route::Ending`), and its order of scenes is a test. No fight is
   scripted (as ADR 0102).
8. **Pack format 45** (`out/data38`): the staff's texts, and vertices written on segment 0.

## Consequences

- The story can be played from its first scene to "The End", with a start in each room of the castle.
- Any later scene that asks for the tint gets it; the debug tint of the C's map select would too.
- Of the 600 earlier goldens six changed, each explained in
  [golden/README.md](../../golden/README.md).
- What is left of the game is breadth (Phase 20): games, people, masks, fishing, the maps.
