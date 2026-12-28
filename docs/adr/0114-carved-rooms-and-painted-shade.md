# 0114: Carved rooms, and painted shade

- **Status:** accepted (2026-12-27), built as a first version
- **Date:** 2026-12-27
- **Builds on:** [ADR 0113](0113-rooms-in-places-you-build.md) (rooms in places you build)
- **In the files:** [GEOMETRY.md](../engine/GEOMETRY.md) (why, and what the trial of three rooms showed), the builder's
  [README](../../crates/tools/overworld/README.md)

## Context

A drawn room follows a plan. That makes most of what a dungeon is made of, and it can't make the rest: an alcove halfway up a wall,
a ledge that slopes, a ceiling that draws in. The way out is to shape the finished room by its faces. A program like Blender can
do that, but it asks for corners, seams and texture coordinates while you do.

Shade is the other half. No sun gets into a dungeon, and four in five of the original's have shade painted into their corners.
Without it the right shape looks wrong.

## Decision

1. **A room is drawn or carved, never both.** Carving takes the faces it's built with and drops the plan. There's no way back but
   undo. A tool that kept both would have to guess what a changed plan means for a face that was cut by hand.
2. **A carved room is flat faces that share corners.** A face has any number of corners, and may have holes. It isn't triangles:
   those are made when the room is built.
3. **It stays closed.** An operation that would leave an edge open, turn a face over or run one through another is refused, says why
   and changes nothing. So a carved room can always be played.
4. **Few operations, each of them one idea.** Push faces, move edges and corners, draw on a face, cut across faces, open one through to
   what's behind it, resize, raise a middle. Blocks, alcoves, pillars, ledges and windows are a panel and a push.
5. **Faces that bend are folded** into flat ones, and flat neighbours made alike are joined again.
6. **A texture is laid once** and stays where it is when the face moves. New faces take the theme's floor, wall or ceiling by the way
   they look.
7. **Everything else goes on as it did.** Doors and passages are cut from finished walls, so they work in a carved room. Things, props
   and fences stand in it. Its outline is kept up to date from its faces, for the plan and for lining up other rooms.
8. **Every room with a ceiling is shaded by how open each spot is** to about 120 units round it, as measured in ten of the original's
   rooms. Walls and floors are cut into smaller triangles only where the shade needs them.

## Consequences

- The editor has a Carve tool (I), which works in the 3D view.
- **Rooms with a ceiling that were built before look different now:** darker in the corners. They have more triangles, too, which
  the game's limits have room for (the trial's corridor went from 30 faces to 260 triangles; the original's has 146).
- Only a room with a ceiling can be carved. Outdoors the edge of the world and the ground's slopes come from the plan, and a shape that
  isn't closed needs other rules.
- Nothing may assume a room has a plan. In the code that's `Doc::carved`.
- The original's own rooms can't be opened for carving yet, though the format could hold them.

## Not chosen

- **Keeping a list of the operations** and playing them back on a changed plan. It works until a face that one of them names is gone,
  and then work is lost without anyone having touched it.
- **Solid blocks added and taken away,** as in the level editors of the time. Good for walls and boxes. Slopes that meet at a
  corner are hard in it, and those are what carving is for.
- **Triangles and loose corners.** That's Blender, which already exists.
