# 0117: Both of a texture's layers, and walls in three parts

- **Status:** accepted (2026-12-27), built
- **Date:** 2026-12-27
- **Builds on:** [TEXTURES.md](../engine/TEXTURES.md) (the proposal; these are its first two items)
- **In the files:** the builder's [README](../../crates/tools/overworld/README.md) (Wall texture, Region kits), the editor's
  [README](../../crates/tools/overworld_editor/README.md), [MAKING-A-WORLD.md](../engine/MAKING-A-WORLD.md)

## Context

The original draws about 45% of its surface outdoors with two textures mixed, and our kit had the second one for three materials.
And a cliff's picture is an edge of grass, rock and a foot in one, so rock could only grow taller by turning over or stretching.

## Decision

1. **The second layer is mixed in when the textures are exported,** not drawn as a layer of its own. Everything that reads the library
   (the game, the port, the editor's views, the thumbnails) then has it at once. The mix is fixed in the original too, so nothing is lost.
   The Water Temple's walls are the exception: the game changes their mix, and ours stay as they are at rest.
2. **How the second lies on the first is measured** from the scene's own triangles: how many times finer, and where it starts. Nothing is typed in.
3. **A picture may cover several repeats** of its texture, up to 16, where the second layer is the larger. Texture coordinates still count
   the first layer's repeats, and are fitted to the picture only when a level is exported or drawn.
4. **A wall in parts is one band of rock with strips lying on it.** The rock counts its height from zero, so it has one grain everywhere
   and walls side by side agree. The strips are decals: they keep their size and follow the wall's top and foot on slopes.
5. **The strips are cut out of the original's cliffs** along the line where they look most like the rock. The rock is grown from its own
   texels (image quilting). What's laid in courses (`laid` in a theme) repeats its rows as they are, since growing would scramble it.
6. **Any edge on any wall.** A choice is a wall style's name or `none`, for the ground and for each region. A region that doesn't say has
   what's round it. Choosing one takes that wall apart, whatever the level's *Walls* says.
7. **Levels already made stay as they are.** New ones start with walls in parts. This changes the earlier default, *Stretched*.

## Consequences

- A wall in parts costs about as many triangles as a tiled one, and as little collision as a stretched one.
- The scenes have to be extracted afresh once (`ootx extract --only scenes`): older extracts don't say which second texture a material has.
  The export says so if it's needed. Materials are numbered differently in a fresh extract, and nine region lists follow that now.
- Carving a room leaves its strips behind (no longer, since [ADR 0118](0118-colours-growth-and-a-worlds-own-textures.md)). A carved face can be painted with any style's rock alone (*(plain)*).
- Rocks, arches and the rock under bridges aren't taken apart: they're textured as tiled.
