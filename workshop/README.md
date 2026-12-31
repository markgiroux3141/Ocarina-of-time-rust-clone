# The workshop

Worlds made by code: rooms, statues, machines and every texture on them come out of Python, from numbers and seeds. None of
it reads a picture of the original's (but for the trial in `wardrobe/`). The editor makes worlds [its own way](../docs/engine/MAKING-A-WORLD.md); a world from here can do
things the editor can't show, and doesn't have to open in it ([ADR 0120](../docs/adr/0120-the-workshop.md)). Both are played by
the same game.

It needs Python 3.12 or later with [requirements.txt](requirements.txt) (`pip install -r workshop/requirements.txt`).

## What's here

| Folder | What |
|---|---|
| `craft/` | What every world can use: materials, the room painter, meshes, soft bodies, writing it all for the game |
| `example/` | One cell in thirty lines: a room, a bench, a candle, a pot, a hook that sways. The one to copy from |
| `gullet/` | The Gullet, four places, with statues, machines and chases |
| `underfield/` | A village deep in a hole in a plain, with hollows, arches, caves and a pond, out of doors ([README](underfield/README.md)) |
| `field/` | The field above Underfield: three outlines, of which `steps` was chosen, with Ringstead and the way to the Tor in it ([README](field/README.md)) |
| `concepts/` | One scene of each area the field could lead to, for pictures to choose from ([README](concepts/README.md)) |
| `ringstead/` | The castle town in the field: a worn-out village and keep in the rain, a moat, a drawbridge, six insides, and the catacombs with the Piper and the fairy ocarina ([README](ringstead/README.md)) |
| `trees/` | Trees grown from a seed, with lighter ones for afar; they stand in every place out of doors ([README](trees/README.md)) |
| `spall/` | The village of the stone people in the wall of Underfield's quarry: houses that were left standing when everything round them was cut away, a forge, a hoist somebody walks in, and an amethyst mine ([PLAN](spall/PLAN.md)) |
| `hold/` | The mountain city of the Tor: its shaft, with rings of houses, forges and scaffolding round a pit of fire, eight insides, and Gorons on chains. The road up through wood, rock and snow and the carved face one goes in at and the five halls inside the column, with their shops, are painted too, and so are the mines under it ([BACKLOG](hold/BACKLOG.md)) |
| `creatures/` | People, creatures and bosses with bones and movements, to put into any world ([README](creatures/README.md)) |
| `wardrobe/` | A trial: other clothes for one of the original's people, Saria. Alone here, it reads the original's model, out of your own ROM ([README](wardrobe/README.md)) |
| `races/` | A page of pictures for a whole people, to choose from ([README](races/README.md)) |
| `shoal/` | A hall with the 17 people of the river out of `creatures`, to walk round and talk to |
| `menagerie/` | Where those that are kept can be seen, talked to and fought |
| `weighhouse/` | What writes `worlds/weighhouse` (an editor world), its painted furniture, and its plan with a checker |
| `textures/` | A hundred small repeating textures, for things or for the editor. `python workshop/textures/write.py` puts them in `out/workshop/textures` |

What's made goes to `out/worlds/<world>`, and what needn't be worked out twice to `out/workshop/<world>`. Neither is in the repo: the
Gullet is 180 MB. Both can be deleted and made again.

## Making and looking

```
python workshop/make.py gullet                  all its places, one after the other
python workshop/make.py gullet supper           one place: 3 to 5 minutes for a large one the first time
python workshop/make.py gullet supper things    only what moves, its models and scripts: seconds
python workshop/look.py gullet/supper s.png start:112 weaver:60:n4,u40
scripts\run\gullet.bat --place supper --spawn weaver
```

- Only faces that changed, or whose light or neighbours did, are painted again.
- `look.py` takes pictures from the game itself without a window: from where Link stands, holding buttons, or from anywhere (`:x,y,z:x,y,z` at the end).
- `kit check out/worlds/<world>` finds mistakes in things, facts and scripts.

`python workshop/weighhouse/real.py worlds/weighhouse` **rewrites** the Weighhouse. Look at `git diff` first if it was changed in the editor.

## A new world

Copy `example/` and change it. What it needs:

1. `workshop/<world>/place.py`, with `PLACES = (...)` in one line, and a `build.PLACE = Place(...)` for each. `where.PART` says which is being
   made. `Place`, at the top of [build.py](craft/build.py), lists what can be said.
2. The rooms, before that: they fill lists as they're read (below), so the module that has them must be imported by `place.py`.
3. A `write` function, which calls `begin()`, makes the models of what moves with `model` and `solid_model`, and writes `place.json`. One place
   also writes `project.json` ([PROJECT-FORMAT.md](../docs/engine/PROJECT-FORMAT.md)).
4. `scripts/*.luau`, which are copied along ([SCRIPTS.md](../docs/engine/SCRIPTS.md)).

### Rooms

`x` is right as one walks in, `y` up, `z` on. **The game's x is minus this one**; `look.py` and `kit` take the game's.

| Word | Does |
|---|---|
| `room(name, amb=…, damp=…, …)` | A room's mood. `amb` is its light without lamps; `damp`, `grime`, `mold`, `blood`, `crack`, `worn`, `gone` (missing stones) go from 0 to about 1; `gain` is how bright all of it is, `dens` texels a unit (0.5), `walk` the path feet have worn, `water` how high it stands, `flesh` how much of it is flesh, `seed` |
| `hall(room, x0, x1, y0, y1, z0, z1, wall, floor, ceiling, holes=[('z', a0, a1, y0, y1)])` | Four walls, a floor and a ceiling, with doorways |
| `box(room, name, material, x0, y0, z0, x1, y1, z1)` | Anything square. It's painted, throws shade, and is bumped into |
| `solidbox(…)` | What's only bumped into |
| `lamp(x, y, z, colour, reach, power)`, `candle(x, y, z, size)` | Light |
| `wmark(room, side, at, …)`, `fmark(room, y, …)` | On a wall or a floor: `text`, `hand`, `tally`, `claw`, `splat`, `drag`, `feet`, `pool`, … |

Materials are the names in `MAT` in [mats.py](craft/mats.py): `stone`, `stonebig`, `blackstone`, `slab`, `flags`, `tile`, `tilefloor`, `boards`, `plaster`,
`damask`, `linen`, `earth`, `iron`, `bone`, `skulls`, `bonefloor`, `flesh`, `wax`. A new one is a function that gives a colour and a height for each point; dirt, damp, cracks, light and
shade come over it by themselves. They depend on what the painter measures at each point: how open it is, how near a corner, an edge or
the floor, what's above it, where feet go.

### Meshes and bodies

[mesh.py](craft/mesh.py) has `tube`, `block`, `card`, `chain`, `cage`, `candle_`, `tooth`, `gumline` and more; a mesh is a list, so they add up with `+`, and `move` puts
them somewhere. [clay.py](craft/clay.py) is for what's soft: shapes that melt into each other. `gullet/bearers.py` and `gullet/diners.py` are made with it.
What they wear is in [pics.py](craft/pics.py).

### Land out of doors

**Faces in the same place flicker.** When two faces share a plane, which one is in front changes as one walks. [flicker.py](craft/flicker.py) finds them (`python workshop/craft/flicker.py WORLD`: whose they are, where,
how large) and mends them (`--fix`): the one in front, or the smaller, keeps the spot, and the covered part of the other goes one unit back. Whatever saves a place through `craft/` is mended by itself, so a world
only needs it by hand if it was made before 2026-12-29. A large area in the list is a mistake in the shape, not a detail: look at it before mending (Ringstead's moat had its bed exactly at the water's height).

**Things stand on the ground, and walkers have room.** [stands.py](craft/stands.py) (`python workshop/craft/stands.py WORLD PLACE...`) lists feet in the air, which happens easily on a slope, and people whose path is
narrower than they look: their `radius` is smaller than their model, so they walk through posts or get stuck. A path is a loop: from its last point they go straight back to its first. Some of the feet it lists hang on purpose
(a lantern, a pine's branches), so look at each; the walkers must all have room.

**Every new place is timed before it's handed over.** `python workshop/craft/speed.py WORLD [PLACE]`, with nothing else running, says how long a picture takes there and what takes it. TOO SLOW has to be
mended; HEAVY means that a machine half as fast wouldn't keep up. People cost the most by far, though those far off are drawn lighter ([ADR 0131](../docs/adr/0131-for-weaker-machines.md)); a place's own shape costs next to nothing.

[land.py](craft/land.py) paints ground and rock, [rays.py](craft/rays.py) finds out what's in the sun ([ADR 0122](../docs/adr/0122-land-out-of-doors-and-flowing-water.md)). `underfield/` is made with
them, by a function of its own (`Place(make=…)`) in place of rooms. **Here x is east and z south, as in the game;** nothing is mirrored.

| Word | Does |
|---|---|
| `Sheet(points, light)` | A piece of ground or wall: for each texel its place, slope, sun and sky. `show(colour, height, wet)` gives the picture |
| `lay`, `over(a, b, mask)`, `swatches` | Grass, moss, litter, dirt, sand, gravel, cobbles, … and one over another, by their heights, so grass stands up between stones |
| `noise`, `cells`, `along`, `curve` | Chance and cracks in the world's own space; how far it is to a way or a brook |
| `Light(solid, leaves, sun=…)` | The sun and the sky, and what stands in their way. `at(points, normals)` for the corners of a thing |
| `Level(folder)` | Writes it. `mat(…, scroll=(0, 6))` makes a picture flow |

Hollows, arches, caves and ledges in one go: say how deep in the rock any point lies, and [carve.py](craft/carve.py) makes the rock from that
([ADR 0123](../docs/adr/0123-rock-carved-from-a-rule.md)). `underfield/shape.py` is the example.

| Word | Does |
|---|---|
| `put`, `cut`, `path`, `burrow`, `cavern` | More rock, less rock, a ledge along a line, a tunnel along a line, a round cave |
| `mesh(rule, low, high, step)`, `pieces`, `thin(points, corners, n)` | The rock's surface, without floating crumbs, in about `n` triangles |
| `rim`, `force` | Its open edge, and a net over the land round it that keeps to that edge |
| `Charts(points, corners, dens)` in [charts.py](craft/charts.py) | Cuts any such surface into nearly flat pieces and gives each its room in some large pictures. `piece(i, light)` is a `Sheet` of one of them |

### Painting over a room from the editor

[over.py](craft/over.py) takes a place the editor built and gives chosen rooms pictures of their own. The shape, what's bumped into, the doors and the things stay as
they are; furniture keeps the pictures it had and gets wear, dust and the room's light. `python workshop/weighhouse/painted.py` does it for
the Weighhouse's five rooms, into `out/worlds/weighhouse_painted` (`scripts\run\world.bat weighhouse_painted`). Name rooms after it (`porch hall count
sort shaft`) to paint only those; the others are then as the editor made them. What has been painted is kept, so changing one room's mood paints
only that room again; changing a material paints everything again, which takes about twenty minutes. Its materials are the ones to start from for a house: limewash, marble
squares, a carpet, joists, planks, brick, wet flags, and dark water.

### Learned the hard way

- A running jump carries Link about 160. Platforms 200 apart and 110 wide work.
- What Link can strike begins at a figure's own height. For something that hangs, put an invisible figure on the floor under it.
- A model on a figure is drawn half a turn round; `model` and `solid_model` see to it.
- Link only climbs what stands upright, to about one degree, whatever its surface. On rock that leans, put ivy or a ladder in front of it.
- Rock that was carved and thinned has round edges, and off those Link slides instead of jumping. Lay planks or a slab with a sharp edge where he's to jump.
- Over a hole he's meant to go down, running, he jumps across. Give the ground round it the surface `brink`: he drops in.
- The game makes one box of each patch of water that hangs together, down to the bottom of the world. A moat all round a town also fills every hole in the town: lay it in several patches that don't touch.
- To catch hold of a platform he needs an upright side some 40 deep under its edge, not the thickness of a plank. Brushing a wall as he runs, he doesn't jump.
- Paint from the triangles that are drawn, not from the finer shape they came from: points behind the drawn wall lie in its own shade, and come out as dark blotches.
- In a script `me:get("on")` is 1 or 0, and 0 counts as true in Luau: write `me:get("on") == 1`.
- `kit play … --pad` can shoot, talk and climb without a window, and a script's `print` says where Link is. That finds what a picture doesn't.
- Ask of every room whether Link can be seen in it and what he can do there. The first try is always too dark, too bright or too full.
- Try each jump and each door with `look.py` and buttons, and give every room a start of its own to test it from.
