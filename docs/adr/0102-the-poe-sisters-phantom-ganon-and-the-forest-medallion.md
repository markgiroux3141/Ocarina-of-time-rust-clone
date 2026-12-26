# 0102: The Poe sisters, Phantom Ganon and the Forest Medallion

- **Status:** accepted, built in GAME-13 milestones 5 and 6 (2026-12-25)
- **Date:** 2026-12-25
- **Builds on:** [ADR 0100](0100-inside-the-forest-temple.md) (the temple),
  [ADR 0089](0089-the-door-of-time-to-the-chamber-and-out.md) (`chamberCutsceneNum`).

## Context

Phase 14's last two milestones (GAME-13): the four Poe sisters with their paintings, blocks and
torches, then the boss, the blue warp for an adult, and the first of the adult's medallions.

## Decision

1. **The six overlays whole:** `En_Po_Sisters`, `Bg_Po_Event`, `Bg_Po_Syokudai`, `Boss_Ganondrof`,
   `En_fHG`, `En_Fhg_Fire`; with them `Door_Warp1`, `Demo_Sa` and `Obj_Dekujr` whole.
2. **Phantom Ganon's decay as the C does it:** his object's textures are written in RAM
   (`ObjectContext::written`), a random texel at a time through three masks, and uploaded; no
   dissolve shader stands in.
3. **What an init spawns goes ahead of its actor** in the category's list
   (`ActorArena::move_before`): `Actor_Spawn` adds the actor at the list's head before running its
   init. It changes the order of updates and draws, seen in two earlier goldens.
4. **`primLodFrac` is a draw value** beside the primitive and environment colours: flames that fade
   by it (the torches, the title's logo) set it each frame.
5. **No fight is scripted.** `forest-boss` ends as the fight begins; `forest-medallion` starts after
   it (`forest-boss-beaten`). The states of a fight are tested one by one.

## Consequences

- The Forest Temple can be played from its door to the medallion.
- `Door_Warp1`'s ways out for the other adult dungeons are in for Phases 15 to 18, as are the
  Chamber's first rules (BACKLOG #110 has what's left).
- `forest-medallion` is Phase 15's start.
