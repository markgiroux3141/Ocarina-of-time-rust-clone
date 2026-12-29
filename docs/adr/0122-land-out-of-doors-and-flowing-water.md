# 0122: Land out of doors, and water that flows

- **Status:** accepted (2026-12-28), built
- **Date:** 2026-12-28
- **Builds on:** [ADR 0120](0120-the-workshop.md) (worlds made by code)
- **In the files:** [workshop/README.md](../../workshop/README.md#land-out-of-doors), [workshop/underfield](../../workshop/underfield/README.md)

## Context

The workshop painted rooms: flat faces, each with a picture, lit by lamps. Underfield is a village in a pit in the middle of a plain, 11,800 units
across, under one sun. Its ground is one uneven surface where grass, paths, sand, mud and rock meet, and its rock goes round corners.
Its brook, river and waterfall have to move. A place's own model could not do that: only the original's scenes had moving pictures.

## Decision

1. **Land is one net of points with one picture over it.** `craft/land.py` paints it from what it measures at each texel: slope, how much sun
   and sky it gets, how near water, a path, a wall or a tree it is, what hangs over it. Rock and noise are worked out in the
   world's own space, so they carry on round a corner and from one picture to the next.
2. **The light is traced and painted in,** sun, sky and what the ground throws back, in pictures for the land and in the corners' colours for
   what stands on it. So Underfield has one time of day. `craft/rays.py` does it, with numba.
3. **A material may flow.** In `level.json`, `"scroll": [u, v]` is how far a picture moves an update, in 256ths of it, right and down. A place
   may have 8 different ones. That is an addition to the engine: `place_model.rs` and `scene_table.rs`. Places without it are as they were.

## Consequences

- Day and night in such a place need a second set of pictures, or a tint over all of it. Neither is there yet.
- The original's limit of 8192 points for what's walked on still holds for a place. Underfield uses 7,644 of them.
- A changed hill paints the whole land again, a minute or two. `DRAFT=1` keeps the last pictures while shapes and scripts are tried.
