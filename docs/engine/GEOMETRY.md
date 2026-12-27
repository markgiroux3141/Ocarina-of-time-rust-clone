# The shape of a place: a toolset for it

- **Status:** a proposal (2026-12-27). Nothing here is built or decided. It's to be spliced into the order of work
  ([ARCHITECTURE.md](ARCHITECTURE.md), section 8).
- **Asked for:** tools that could make every place in the original, easier than Blender and freer than placing modules. The
  test is to make the original's places with them.

## What the original's places are like

Measured from the asset pack on 2026-12-27: every room with a shape of its own, without the test scenes, the prerendered
places and the second copies for night and ruins. That's 354 rooms, 40 of them outdoors.

| | Outdoors | Indoors |
|---|---|---|
| Triangles in a room, middle value (largest) | 457 (1,468) | 310 (1,462) |
| Rooms where at least 90% of the surface is level or upright | 5 of 40 | 132 of 314 |
| Rooms where at least 70% is | 18 of 40 | 259 of 314 |
| Rooms with one floor over any spot, for at least 80% of their ground | 38 of 40 | 284 of 314 |
| Rooms with three floors or more over a tenth of their ground | 0 | 6 |

By scene, for the 20 outdoor ones and 14 dungeons:

| | Outdoors | Dungeons |
|---|---|---|
| Upright walls that run along the axes, or at 45° | 38% | 73% |
| Different materials in a room | 32 | 8 |
| Ground whose texture is laid flat from above | 61% | 81% |
| Walls whose texture stands upright | 73% | 86% |
| Corners with painted shade in them | 16% | 80% |
| Triangles in a separate shape that's there more than once | 6% | 11% |

- **Rooms are tiny.** Three hundred triangles is a floor, its walls and ceiling, and a few details. What's hard about them isn't
  how much there is.
- **They aren't modules.** Hardly any shape is repeated, though a repeat that's joined to its surroundings isn't counted here.
  Each room was made for itself.
- **Indoors is mostly a plan with heights.** Outdoors is mostly ground that slopes, with cliffs round it.
- **A few are neither:** Jabu-Jabu, the grottos, the Ice Cavern, Death Mountain's trail and crater, the Deku Tree's main room.
- **A dungeon's look is in its corners.** Four in five have shade painted in by hand. Without that, the right shape looks wrong.

## The idea

Blender isn't hard because it can make any shape. It's hard because it asks about everything at once: corners, seams,
texture coordinates, what's solid, what's slippery, which way a face looks. So the tool shouldn't limit the shapes much. It
should limit what you have to think about.

1. **Draw the plan** (built, to be reused). Outlines with heights and ceilings, walls that follow from them, paths, stairs,
   ramps, tunnels, storeys. This gets most rooms most of the way.
2. **Push and cut faces, in 3D** (new). Pick a face, an edge or a corner: move it, cut across it, slope it, set a panel into
   it, open a hole through to the next. The shape stays closed. No loose corners, no modifiers.
3. **Ground** (partly built). Slopes and cliffs between lines at different heights, with few triangles, not a smooth brush.
4. **Pieces** (built, to be extended). Doors, pillars, fences, houses. Any selection can become one, and be mirrored or set round
   in a ring.
5. **Surfaces** (partly built). A place's materials say what is a floor, a wall, a trim: a new face gets its texture, its
   scale and what it's like to walk on by itself. You paint over what you want otherwise.
6. **Shade** (new). The corners are darkened by a pass that finds where light doesn't reach, and by lamps you place. Then a
   brush over it.
7. **A way in for the rest.** A model from Blender as a piece or a whole room, and any of the original's rooms to start from.

**The hard question** is what happens when a plan changes under faces cut by hand. The proposal: a room, or a part of one, is
*drawn* or *carved*. Drawn, it follows its plan. Carving it is one way (but for undo), and from then on it's faces. Tools that promise both
usually lose your work.

## The test

Making all of the original exactly is the wrong finish line. Matching corner for corner would need Blender's freedom and
hundreds of rooms of tracing, and it would prove patience more than the tools. Instead:

- **Twelve rooms, chosen to hurt:** Link's house; a dungeon corridor; the Forest Temple's twisted corridor; a room of the
  Fire Temple; the Water Temple's main room; the Deku Tree's main room; a room of Jabu-Jabu; a grotto; Kakariko; Goron
  City; Zora's Domain; Death Mountain's trail.
- **Each is measured, not judged by eye alone:**
  - the ground and walls lie within a set distance of the original's;
  - Link, given the same pad in both, ends up in the same places (`kit_compare` does this already);
  - pictures from the same spots, side by side;
  - how long it took, and how much of it needed carving or Blender.
- **A room that fails says which tool is missing.** One that only works in Blender is an answer too, if there are few.
- The original's other rooms don't have to be made again: they're already in the kit as they are, and can be opened and changed once
  carving exists.

## Where it fits

1. **With the next slice,** a small world of your own: rooms and doors in a place you build, which only the original's places
   have now. It's the first thing any dungeon needs.
2. **Then a trial:** three of the twelve rooms with today's tools plus a first version of carving, before the rest is designed.
3. **Then the rest,** in the order your own world asks for it.

Until then, one rule for other work: nothing may assume that a place's shape comes from a plan.
