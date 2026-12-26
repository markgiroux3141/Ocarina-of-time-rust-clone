# 0105: The Bottom of the Well and the Shadow Temple

- **Status:** accepted, built in GAME-17 (2026-12-26)
- **Date:** 2026-12-26
- **Builds on:** [ADR 0104](0104-the-ice-cavern-and-the-water-temple.md) (how a temple is built),
  [ADR 0056](0056-the-clock.md) (the sky and the sun),
  [ADR 0099](0099-the-original-game.md) (the original's rooms).

## Context

Phase 17 (GAME-17), the whole of it: the Nocturne, the Bottom of the Well, the Lens of Truth, the
Shadow Temple, Bongo Bongo, the Shadow Medallion. The Lens is not an actor: it changes how the play
state draws every actor of a room, by a mask in the depth buffer.

## Decision

1. **Every overlay whole:** the nine `Bg_Haka_*` left, `Bg_Spot01_Idosoko`, `En_Dh`, `En_Dha`,
   `Demo_Shd`, `En_Syateki_Niw`, `Boss_Sst`, `Bg_Sst_Floor`; `Demo_Im` finished (types 0, 2, 6) and
   `En_Xc`'s type 5.
2. **The Lens is the C's two passes** (`oot_game::lens`): `Actor_DrawAll` puts the lens actors aside,
   `Actor_DrawLensActors` draws the mask with a primitive's depth, then them. The renderer needs
   nothing new for it: a depth written where the alpha test passes.
3. **The room's lens mode and "no warp songs" are in the pack,** with each room's behaviour.
4. **`G_TP_NONE` halves the texture coordinates,** in the interpreter and so everywhere, as the RDP
   does. What we draw as quads in place of the console's texture rectangles sets the perspective bit.
5. **Bongo Bongo is three actors of one kind,** as in the C; the head reaches its hands by their
   handles, and what the C's draws write for the updates is done after the updates (`draw_update`).
6. **No fight is scripted** (as ADR 0102).
7. **Pack format 43** (`out/data36`).

## Consequences

- The game can be played from the burning village to the Shadow Medallion, with a start in each room,
  but for the temple's door, which waits for Din's Fire.
- Everything built earlier for the Lens (the ReDead, the Stalfos, the Floormaster, the scythe) is seen.
- The sun's picture changed at every hour it's in view: three goldens.
- `shadow-medallion` is Phase 18's start.
