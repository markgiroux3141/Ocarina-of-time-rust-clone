# 0106: The desert and the Spirit Temple

- **Status:** accepted, built in GAME-18 (2026-12-26)
- **Date:** 2026-12-26
- **Builds on:** [ADR 0105](0105-the-bottom-of-the-well-and-the-shadow-temple.md) (how a temple is
  built), [ADR 0091](0091-riding-epona.md) (Epona),
  [ADR 0104](0104-the-ice-cavern-and-the-water-temple.md) (the lake, corrected here).

## Context

Phase 18 (GAME-18), the whole of it: Gerudo Valley, the fortress and the hideout, the Training Ground,
the wasteland and the colossus, the Spirit Temple both ways, Twinrova, the Spirit Medallion. Its light
puzzles read where turning bg actors are on this very frame, which showed that ours were read as they
first stood.

## Decision

1. **Every overlay whole:** the `Bg_Jya_*`, `Mir_Ray`, `Obj_Lightswitch`, the Gerudos, the carpenters,
   Anubis, the Iron Knuckles, Nabooru, Twinrova, the Leevers, the desert's people. Of `Demo_6K`, the
   types these scenes use (3 to 11).
2. **The collision reads a bg actor's transform as it is this frame** (`PlayState::sync_dyna_sources`,
   after the bg actors' updates), for every one of them, in place of each one passing it on.
3. **The sandstorm is the C's** (`oot_game::sandstorm`, `Environment_DrawSandstorm`): drawn over the
   scene from the play state's `sandstormState`, not an actor's or an effect's.
4. **A dynamic colour can carry a LOD fraction** (`BakeSegment::dynamic_color_lod`), for the lists whose
   combiner reads `PRIM_LOD_FRAC`.
5. **The mirror's beams are the C's:** `Mir_Ray` tests its own cone against the shield; the reflection
   is one more light and one more list, nothing in the renderer.
6. **No fight is scripted** (as ADR 0102).
7. **Pack format 44** (`out/data37`).

## Consequences

- The game can be played from the valley to the Spirit Medallion, with a start in each room. All five
  sages' medallions of the adult's story can now be won.
- An adult's Lake Hylia is dry until Morpha is beaten, and the Water Temple is reached as in the game.
- The HUD on horseback changed in ten goldens, the rain in one, the lake in two.
- `spirit-medallion` is Phase 19's start.
