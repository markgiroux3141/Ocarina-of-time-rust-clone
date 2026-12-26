# 0108: Breadth and the last gaps

- **Status:** accepted, built in GAME-20 (2026-12-26)
- **Date:** 2026-12-26
- **Builds on:** [ADR 0107](0107-ganons-castle-and-the-ending.md) (how a phase is built),
  [ADR 0047](0047-the-pause-menu.md) (the pause menu, amended), [ADR 0056](0056-the-clock.md) (the depth
  probe, amended here), [ADR 0012](0012-actor-bakes.md) (the actors' bakes, amended here).

## Context

Phase 20 (GAME-20), the whole of it: the games, the masks, the shops, the side quests, fishing, the
actors no phase had claimed, and the cross-cutting gaps. With it nothing in the game is a placeholder.

## Decision

1. **Every overlay of the actor table is whole,** the unused ones too: 429 of 429.
2. **The random numbers are the clock's when the game is played** and a fixed number everywhere else:
   `SaveContext::play_seed` (`PlaySeed::Clock` or `Fixed`), read by each scene load as `Play_Init`'s
   `Rand_Seed(osGetTime())`. The save carries it because it crosses the loads; it's never written to a
   file. A scripted route that depends on luck names its number (`Route::rand_seed`).
3. **The depth probe takes a list of pixels** (33): the sun's one, and one for each light that glows
   (`Lights_GlowCheck`). Amends ADR 0056.
4. **A mask texture is read with its own index size** (`U16Mask`) for the signs' cut shadows, and a
   skeleton's limb lists can be baked as meshes of their own, for the fragments that ask for them.
   Amends ADR 0012.
5. **The combiner's noise** is a hash of the game's pixel (320 by 240) and the frame: the same frame
   gives the same picture, so the reference images hold.
6. **The rumble is the game's** (`oot_game::rumble`: the requests, their strength by distance, the
   motor's pattern); the host only turns a pad's motor on and off, once a displayed frame.
7. **`RAD_TO_BINANG` is one helper** (`eng_math::rad_to_binang`), a float's product cut off.
8. **Navi's search goes by the categories in the C's order** (`target::CATEGORY_SEARCH_ORDER`).
9. **No game is scripted** (as ADR 0102): starts and tests from the C.
10. **Pack format 46** (`out/data38`).

## Consequences

- The editor can show any actor of the game as the game has it.
- The same place no longer plays the same way twice; a fault that depends on luck may not come back
  when asked. `--script` and the tests are where it does.
