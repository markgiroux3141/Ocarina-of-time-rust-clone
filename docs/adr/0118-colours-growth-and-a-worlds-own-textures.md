# 0118: Other colours, what grows where, grown ground, and a world's own textures

- **Status:** accepted (2026-12-27), built
- **Date:** 2026-12-27
- **Builds on:** [TEXTURES.md](../engine/TEXTURES.md) (items 3 to 6 of the proposal), [ADR 0117](0117-second-layers-and-walls-in-parts.md) (items 1 and 2)
- **In the files:** the builder's [README](../../crates/tools/overworld/README.md) (Colours, growth and a world's own textures), the editor's
  [README](../../crates/tools/overworld_editor/README.md), [MAKING-A-WORLD.md](../engine/MAKING-A-WORLD.md)

## Context

After 0117 a wall fits any height, but a place still had only the colours and the small repeating pictures its theme came with, one
floor met another along a hard line, and a carved room lost its strips. Nothing in a world could be a picture of one's own.

## Decision

1. **Colours are a suffix on a name.** `brick^fire_temple` is this theme's brick in the Fire Temple's colours. It works on any floor, wall or
   strip, and `settings.colours` does it for a whole place. The drawing stays: what was lighter or greener than the rest still is.
2. **What grows where is a list of rules** on a place's or a room's ground (`outline.growth`): which floor, from where (water, the foot of walls, the
   top of drops, patches, or painted by hand), how far, how thick. It's blended in by the corners' weights, as dirt paths are, so
   no more than two textures lie on a surface. Where two meet, the first in the list wins.
3. **Ground is grown from the original's own texels.** A place with `settings.grown` lays a 64 by 64 piece put together from the original's
   small one. Only textures on a list are (`GROWN`, 47 of them, chosen by eye): one with a design is spoiled by it.
4. **A world's own textures are files in its folder,** `textures/<name>.png`, or `<name>.json` with how to draw one (bricks, blocks,
   planks, layers, cobbles). They're used as `own:<name>` wherever a floor or a wall is chosen; one with cut-out parts is a strip.
5. **The limits hold for those too.** A picture is brought to 64 texels at most, sides that are powers of two and the console's colours,
   when it's read. The file itself isn't changed.
6. **Carved rooms have all of it.** Their edge and foot strips lie along the faces, and growth goes by the faces too.
7. **Places already made stay as they are.** New ones start with grown ground.

## Consequences

- A world with its own textures can be shared with them in it: they're yours. Everything else is still a recipe, never a ROM picture.
- A changed picture or setting is noticed within a second, and the models that use it are made again. The library's name for
  it has a hash of what's in it, so an old model can't show a new picture by mistake.
- Growth costs triangles, as the ground is cut finer where it thins out. The showcase's valley went from 4,243 to 7,235 with three rules:
  about 100 for the shore, 900 along the walls, 1,900 for the patches.
- The plan draws both textures of a blend now. Before, it tinted one with the other's colour.
- 0117 says carving a room leaves its strips behind. It doesn't any more.
- An own texture isn't grown and doesn't follow a whole place's colours, as you chose its look. `^` still works on it.
