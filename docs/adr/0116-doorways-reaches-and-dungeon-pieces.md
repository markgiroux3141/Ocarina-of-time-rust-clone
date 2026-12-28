# 0116: Doorways that take a door, how far things reach, and pieces of the dungeons

- **Status:** accepted (2026-12-27), built
- **Date:** 2026-12-27
- **Builds on:** [ADR 0115](0115-dungeon-and-house-materials.md) (the showcase, and what it showed was in the way)
- **In the files:** the builder's [README](../../crates/tools/overworld/README.md) (Regions), the editor's
  [README](../../crates/tools/overworld_editor/README.md), [MAKING-A-WORLD.md](../engine/MAKING-A-WORLD.md)

## Context

Building the showcase left a list of what got in the way. Three things were on top: doors had to be put into houses by eye, nothing said how
far a ladder falls or what a cracked wall covers, and a dungeon's rooms had nothing to put in them.

## Decision

1. **A doorway's spot comes from the original's scene.** Where the scene had a door in a house, that's where the piece's door stands
   (`Piece.door.front`, found when the pieces are cut). An open doorway, as the Kokiri's, has its front at the outer edge of its
   floor. Nobody types a position in.
2. **What's put near a doorway goes into it:** a door, a way out that fills it, a start before it with *Walking* on, as far off as the
   original's. Alt leaves it where it's put. A mouth wider than 90 takes a way out but no door.
3. **It isn't tied to the house in the files.** A thing within 2 of its spot counts as in the doorway, and when the house is built
   somewhere else, it goes along. So a file stays what it was: things with places. An older world's doors that were put by eye
   stay where they are.
4. **What a thing reaches is said by the kit** (`kit_play::reach`), from the same numbers and settings the game uses, and only drawn by the
   editor. A new kind of thing says it there.
5. **A dungeon's pieces are what stands free in its scenes,** cut like the outdoor ones: 92 of them from 16 places. Only actors can't be
   cut: they aren't in the scenes.
6. **What stood against a wall is finished:** a pillar's missing side is the one across from it, turned half round, and a flat grate is seen
   from behind too. What has no collision in the scene can collide as it's drawn.
7. **What hangs is a kind of its own.** It hangs from the lowest ceiling over its spot, and says so if there's none.
8. **A piece keeps the light its scene painted on it,** as those of Goron City do. Most are bright enough for any room.

## Consequences

- A house with a way in is two clicks: the house, then *Put a door in it*.
- Two rooms' stalactites, pillars and coffins cost triangles and collision like anything else. The largest piece, the stone faces, has 389
  triangles.
- A house set on a slope or turned later keeps its door, but a script or a path that was placed by it doesn't follow.
