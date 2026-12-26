# 0100: Inside the Forest Temple: its set pieces, its enemies and the bow

- **Status:** accepted, built in GAME-13 milestones 3 and 4 (2026-12-25)
- **Date:** 2026-12-25
- **Builds on:** [ADR 0098](0098-the-lost-woods-the-meadow-and-the-minuet.md) (the way to the
  temple's door, the `minuet` preset), [ADR 0099](0099-the-original-game.md) (the original's rooms),
  [ADR 0096](0096-the-hookshot-and-dampes-race.md) (the hookshot).

## Context

Phase 14's third and fourth milestones (GAME-13): the Forest Temple from its door to the boss key,
without the Poe sisters (milestone 5) and Phantom Ganon (milestone 6). The survey was made of Master
Quest's temple; the original's rooms were surveyed again after ADR 0099. The two milestones share
one object (`object_mori_objects`), one scene draw and most of the runs' starts, so they were built
together, the enemies by two helpers.

## Decision

1. **The ten `Bg_Mori_*` overlays whole**, `Bg_Mori_Hashigo` with them, which no room places: the
   editor can. What they share (the object, `object_mori_tex` through segment 8, the wait for it) is
   in `bg_mori.rs`. The two that outlive their room (the lift, the courtyards' water) are in room -1
   and keep the C's `sIsSpawned` in the play state's overlay data.
2. **`Obj_Blockstop` and `Obj_Ice_Poly` whole**; `Obj_Switch`'s and `Obj_Hsblock`'s frozen types
   spawn the ice instead of standing in for it.
3. **The enemies whole:** `En_Test` (the Stalfos, all its types), `En_Bb` (all five Bubbles, not just
   the temple's blue and green), `En_Wallmas`, `En_Floormas`. `En_Part`'s pieces for them. The types
   seen through the Lens of Truth are ported and stay unseen until Phase 17's lens pass.
4. **The scene's draw config** (`SDC_FOREST_TEMPLE`) and its one-points (3150 to 3261, 5120, 6010).
5. **The bow** needed no new Player code: tests cover it on foot, in first person and on Epona.
6. **The presets:** `minuet` starts milestone 3's runs; **`forest-bow`** (the bow, room 6 and its
   flags) starts milestone 4's.
7. **Runs from debug starts**, one a set piece: `forest-lift`, `forest-bow`, `forest-twist`,
   `forest-well`, `forest-basement`. No fight and no block puzzle is scripted: the hand test's.
8. **The sandbox takes the game's `--switch` and `--clear`**, so that every start of a `game-*.bat`
   can be looked at headless. Both set the switches before the room change as well as after it:
   actors that read a switch at init (the halls' chest) saw it clear.
9. **Pack format 39** (`out/data32`).

## Consequences

- The temple can be played from its door to the boss key but for the lobby's flames (milestone 5).
- The Stalfos, Bubbles, Wallmasters and Floormasters of the later dungeons are in for Phases 15 to
  19.
