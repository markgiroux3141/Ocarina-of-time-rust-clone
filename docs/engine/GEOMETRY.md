# The shape of a place: a toolset for it

- **Status:** agreed (2026-12-27), with *drawn or carved*. Rooms are built
  ([ADR 0113](../adr/0113-rooms-in-places-you-build.md)), and so is a first version of carving and shade
  ([ADR 0114](../adr/0114-carved-rooms-and-painted-shade.md)). [The trial](#the-trial) of three rooms is done, and the first two
  things it found missing are built ([ADR 0115](../adr/0115-dungeon-and-house-materials.md)). Next is your own world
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
2. **Push and cut faces, in 3D** (first version built). Pick a face, an edge or a corner: move it, cut across it, slope it, set a panel into
   it, open a hole through to the next. The shape stays closed. No loose corners, no modifiers.
3. **Ground** (partly built). Slopes and cliffs between lines at different heights, with few triangles, not a smooth brush.
4. **Pieces** (built, to be extended). Doors, pillars, fences, houses. Any selection can become one, and be mirrored or set round
   in a ring.
5. **Surfaces** (partly built). A place's materials say what is a floor, a wall, a trim: a new face gets its texture, its
   scale and what it's like to walk on by itself. You paint over what you want otherwise.
6. **Shade** (partly built). The corners are darkened by a pass that finds where light doesn't reach (built), and by lamps you
   place. Then a brush over it.
7. **A way in for the rest.** A model from Blender as a piece or a whole room, and any of the original's rooms to start from.

**The hard question** is what happens when a plan changes under faces cut by hand. The answer: a room, or a part of one, is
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

## The trial

Done on 2026-12-27: Link's house, a corridor of the Forest Temple (room 4) and the Deku Tree's main room. They were made with the
operations the Carve tool has, called by a script, not by hand in the editor. So the numbers say what the tools can
make, and not yet how it feels to use them. The rooms and the scripts that make them hold the original's measures, so they stay
out of the repository.

| | Link's house | Corridor | Deku Tree, main room |
|---|---|---|---|
| Operations | 6, all drawing | 17: 1 drawn, 8 panels, 8 pushes | 74: 8 drawn, 24 drags, 20 cuts, 14 pushes, 6 panels, 2 others |
| Faces | 58 | 30 | 184 |
| Triangles (the original's) | 296 (292) | 260 (146) | 862 (928) |
| Of the original's surface, within 2 units of ours | 71% | 97.6% | 69% |
| Within 20 units | 87% | 100% | 82% |

For the house that's its solid surface, since what's seen of it is a painted picture. For the others it's what is drawn; for the
tree, only above the shaft in its floor.

- **The corridor is right.** The tools have what an ordinary dungeon room needs.
- **The house** differs in thin rails, which are pieces, and in its ceiling: ours has one, and the original leaves it out.
- **The tree is right in the large,** and it was picked for being hard. What's missing is trim under ledges, the webs and part of the
  way down. More steps would make it, not other tools.
- **Link agrees.** With the same pad, most runs in the corridor and the tree end within 2 units of where they end in the original. Where they
  don't, it was mostly for a reason we know: the original's pilasters aren't solid, and one of its floors pushes him. Two runs that end
  17 and 25 apart weren't looked into.
- **It looked like another place,** though the shape was right, because only outdoor materials existed then.

What it added to the tools: pushing several faces together, one cut across many of them, making a face smaller or larger, raising
its middle, folding what bends, sliding along slanted neighbours.

What's missing, most useful first:

1. **Themes for dungeons and houses.** This was the largest gap by far. *Built.*
2. **Walls in bands:** a base, a middle and a trim, each with its own texture. By hand it's a cut and a coat of paint each time. *Built.*
3. **Faces you see through, or from both sides:** webs, roots, grates.
4. **A simpler solid shape than what's drawn.** The original does this at pilasters and trim.
5. **Floors that push,** for water and conveyors.
6. **Fewer triangles from shade.**
7. **Lining a whole row of corners up** with one another.

`kit_compare --shape PLACE:ROOM --level MODEL` measures a room that was made again.

## What building the showcase showed

[The showcase](../../worlds/README.md) was made on 2026-12-27 with the tools' own operations, called by a script. What got in the way:

- **Mended on the way:** a ledge drawn against a wall needed points on that wall; a texture's seam came in the middle of a wall; a pillar
  couldn't be pushed all the way up to a ceiling (now *Take it across*); the wall over an opening began again at its foot, grass and all;
  water in a dungeon was too dark to see.
- **Doors on house pieces** had to be put into the doorway by eye. *Built ([ADR 0116](../adr/0116-doorways-reaches-and-dungeon-pieces.md)):* they go
  into it, and so does the start outside.
- **Sizes nobody tells you.** The falling ladder is 140 long, so the balcony has to be 140 high. *Built:* the editor draws where a thing gets
  to and says how big it is. Still to know by heart: the cracked wall hides an opening of 72 by 80 when it stands 32 behind it.
- **Dungeon pieces.** Pillars, statues and grates of the original's would do more for a room than another tool. *Built:* 92 of them.

## Where it fits

1. **With the next slice,** a small world of your own: rooms and doors in a place you build. It's the first thing any dungeon
   needs. *Built.*
2. **Then a trial:** three of the twelve rooms with today's tools plus a first version of carving, before the rest is designed.
   *Done.*
3. **Materials for dungeons and houses,** and a showcase to try everything in. *Built.*
4. **What the showcase found in the way:** doors that go into doorways, how far things reach, pieces of the dungeons. *Built.*
5. **Then the rest,** in the order your own world asks for it.

Until then, one rule for other work: nothing may assume that a place's shape comes from a plan.
