# 0104: The Ice Cavern and the Water Temple

- **Status:** accepted, built in GAME-16 (2026-12-25)
- **Date:** 2026-12-25
- **Builds on:** [ADR 0103](0103-the-fire-temple.md) (how a temple is built),
  [ADR 0081](0081-water-bottles-and-the-underwater-view.md) (water and bottles),
  [ADR 0099](0099-the-original-game.md) (the original's rooms).

## Context

Phase 16 (GAME-16), the whole of it: Zora's Domain frozen, the Ice Cavern, the Serenade of Water, the
Iron Boots, the Water Temple, Dark Link, Morpha, the Water Medallion. The temple's water is a set of
water boxes that move, and Dark Link is Player's own code run on another actor: both reach into parts
built for one Link and still water.

## Decision

1. **Every overlay whole:** the four `Bg_Ice_*`, `En_Ice_Hono`, the five `Bg_Mizu_*`, `En_Stream`,
   `En_Blkobj`, `Bg_Spot08_Iceblock`, `En_Ru2`, `En_Fz`, `En_Sb`, `En_Ny`, `En_Tubo_Trap`,
   `Bg_Haka_Sgami`, `En_Torch2`, `Boss_Mo`; `En_Kz`'s adult half and `En_Xc`'s types 3 and 8.
2. **Dark Link runs Player's update** (`player_update_common`, now apart from what only Link does:
   the camera, the save, the interface), on a pad `En_Torch2` presses, as the C calls
   `Player_UpdateCommon`. No second copy of Link's moves.
3. **The boots are Player's register sets** (`Player_SetBootData`): iron, hover, indoors and under
   water choose the row, and `R_RUN_SPEED_LIMIT` with it. This brings the indoor limit (500) in.
4. **Shiny surfaces follow the console:** the texture coordinates of an environment-mapped surface
   take `gSPTexture`'s scale, and `G_TEXTURE_GEN_LINEAR` is its own case, in the shared renderer and
   not in Morpha's draw alone. Every shiny object's picture changed a little; each was proved by
   turning the change off.
5. **A scene's draw parameters** (`roomCtx.drawParams`) are the play state's: Morpha writes them, the
   room's draw config reads them.
6. **No fight is scripted** (as ADR 0102). The sandbox takes a typed pad (`--script pad:u40,n5`) for a
   picture that needs a few steps.
7. **Pack format 42** (`out/data35`).

## Consequences

- Hyrule can be played from the frozen Domain to the full lake, with a start in each room. (The lake
  before it, low and with its gate shut, came with [ADR 0106](0106-the-desert-and-the-spirit-temple.md).)
- The Hover Boots work before their chest is there (Phase 17); the Shadow Temple's scythes are in.
- `En_Ru2`'s Water Trial and credits, and `En_Torch2`'s use of Player, are ready for Phase 19.
- `water-medallion` is Phase 17's start.
