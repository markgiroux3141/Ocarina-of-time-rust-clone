# 0123: Rock carved from a rule

- **Status:** accepted (2026-12-28), built
- **Date:** 2026-12-28
- **Builds on:** [ADR 0122](0122-land-out-of-doors-and-flowing-water.md) (land out of doors), whose first way of making a pit's wall it replaces
- **In the files:** [craft/carve.py](../../workshop/craft/carve.py), [craft/charts.py](../../workshop/craft/charts.py), [workshop/underfield/shape.py](../../workshop/underfield/shape.py)

## Context

Underfield's first pit was one wall, a sheet with a height and a way round for every point. That can't have an arch, a cave, a roof or a ledge with
something under it. Its wall also had dark blotches: it was painted from the fine shape, while what was drawn were large triangles in front of and
behind it. Painted points behind a triangle lay in that triangle's shade.

## Decision

1. **The rock is a rule:** a function that says how deep in the rock any point lies. Hollows, arches, tunnels, ledges and the pond are cut from it
   one after another, and noise makes it uneven. `carve.mesh` finds its surface (dual contouring, on a grid of 38), and `carve.thin` leaves as many
   triangles as wanted, more where it bends.
2. **It's painted piece by piece.** `charts.Charts` cuts the surface into nearly flat pieces and packs them into large pictures. Each texel's place, slope, sun and
   sky are taken from **the triangles that are drawn**, so nothing shades itself. Rock and noise are worked out in the world's space as before, so pieces meet without a
   seam.
3. **One rule paints all of it:** floors, walls, caves and what's under water, by how open a spot is, what hangs over it and how near water or a way it lies.
4. **What Link jumps from is made, not carved.** Thinned rock has round edges. Planks and pillars with sharp edges lie where he jumps or catches hold.

## Consequences

- Caves, arches and overhangs cost nothing extra, and moving one is a number in `shape.py`.
- The original's 8,192 points for what's walked on were the limit when this was written: the four hollows, the caves and the plain used about 7,900.
  [ADR 0124](0124-larger-places-storms-and-events-shown.md) lifted it to 65,536.
- `fast-simplification` is a new requirement of the workshop.
