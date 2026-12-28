# 0115: Materials for dungeons and houses, and a showcase

- **Status:** accepted (2026-12-27), built
- **Date:** 2026-12-27
- **Builds on:** [ADR 0114](0114-carved-rooms-and-painted-shade.md) (carved rooms and painted shade)
- **In the files:** the builder's [README](../../crates/tools/overworld/README.md) (Regions, Themes),
  [GEOMETRY.md](../engine/GEOMETRY.md) (what the trial found missing), [worlds/README.md](../../worlds/README.md)

## Context

The trial of three rooms ended with the right shapes in the wrong clothes: only outdoor materials existed. Its list of what was
missing began with themes for dungeons and houses, then walls with a base and a trim.

And nothing showed what the tools can do together. Each was tried on a yard, or on the original's own places.

## Decision

1. **Each dungeon is a region like the outdoor ones:** a manifest that says which of its textures are used and for what, a library
   made from the user's own ROM, and a theme that's part of the program. There are 17: ten dungeons and Ganon's Castle, the well and
   other small ones, the grottos, the Temple of Time, a fairy's fountain, and Lon Lon Ranch's buildings for houses. The
   texture's names are in the repository, the textures aren't.
2. **A theme has several floors by name,** and the ground or a region says which it's `Made of`. They can be another theme's
   (`spirit_temple:mosaic`), as walls could already.
3. **A wall can have a foot and a trim,** a strip of another style with a height of its own. The builder adds them in rooms with a
   ceiling, where the wall is at least twice as tall as both. They're part of the style: nobody cuts and paints them.
4. **A theme has a tint,** the colour its rooms are lightest in. A dungeon's scene has no lights, and the shade in its corners has a
   hue. It was measured from the original's corners. Water isn't shaded: it would be too dark to see.
5. **In a carved room a wall, its foot and its trim are picked together,** by the first click. When the place's theme changes, the
   carved faces that were the old theme's own become the new one's.
6. **`like` doesn't bring painted walls.** The original's houses are pictures. A place with a model of its own that's like one of
   them gets its light, music and sounds, and is drawn as it was built.
7. **A world's models can be made without a window:** `overworld_editor --build FOLDER`. So a world can be kept, or passed on, as
   its sources alone, and whoever has a ROM can make the rest. Opening a world makes the ones that are missing too.
8. **A showcase world is kept in the repository** (`worlds/showcase`), made with the tools and nothing else. It gets what each
   step adds. A test builds it and has Link go along its trickier ways.

## Consequences

- What a world of one's own can look like went from 19 themes to 36.
- The showcase found faults that the tests hadn't: a texture's seam in the middle of a wall, water nobody could see, a wall's
  grass growing over a doorway, and that a pillar couldn't reach a ceiling. All are mended. The last became an operation, *Take it
  across*.
- The dungeons have no pieces yet (pillars, statues, grates), only materials.

## Not chosen

- **One theme for all dungeons,** with everything in it. A list of 300 materials helps nobody. Any theme can borrow from any other.
- **Keeping the showcase's models in the repository.** They hold the original's textures.
