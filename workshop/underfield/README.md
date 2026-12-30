# Underfield

A sketch of a game's beginning: a village deep in a hole in the middle of a plain, and the Coil, the way that climbs out of it through three more
hollows, two caves and a chimney. A new game starts in Link's bed, in the old tree.

```
python workshop/make.py underfield              makes all of it, some five minutes the first time
python workshop/make.py underfield hollow       only the village and the plain; scale_cave and boots_cave are the two under the pond, insides the houses, whorl the dungeon, spall the stone people's village
scripts\run\world.bat underfield                plays it
scripts\run\world.bat underfield --spawn ridge  starts elsewhere
```

`--all-items` gives Link everything. Iron boots are for grown-ups, as in the original, so for the lower door add `--adult` too and put them on in the menu.

## The hollows

| | Where | What's there |
|---|---|---|
| The green | The middle | The village, the brook, the old tree |
| The quarry | East, through an arch | Broken pillars, the start of the Coil |
| The falls | North, through an arch | The river comes down; a way behind it |
| The deep | West, through an arch | The pond, a shore, Nobb's jetty |
| The howe | South, through an arch | A farm, a windmill, and a hill with a manor on it |

The plain lies 1,700 over the village.

## The houses

Thirteen, and one can go into every one. Each has a start of its own name, in front of its door.

| Start | What it is |
|---|---|
| `home` | Link's: high up in the old tree, at the end of the winding stair |
| `stump` | Saria's: a hollow stump |
| `lamp` | The shop, by the washing, with a shield hanging out over the path. Grubb sells the Deku shield (40 rupees), nuts, sticks and a piece of heart |
| `smith` | A crooked thatch, and a shed with a forge |
| `fisher` | A hollow boulder. Orlo is in |
| `baker` | A toadstool. Dunstan is in |
| `elder`, `mole` | A crooked house, a burrow |
| `mill` | A watermill on the brook |
| `treehut` | Up in a tree at the falls |
| `farm`, `tower` | In the howe, before the hill: a cottage and a windmill |
| `manor` | See below. Four storeys, and five people in it |

Seven Kokiri live among the villagers: Mido, Saria, Fado, two boys and two girls. What they say changes with what has been opened.

## The manor

It stands on a hill at the bottom of the pit, in the howe, its front to whoever comes through the south arch: bare trees, a leaning fence, graves. Nearer to it the colours go, the sky turns, and it rains and thunders
(`air/storm`). The farm and the windmill below it stay in the sun. `south` is before the arch, `drive` at the foot of its road, `gate` at its gate, `manor` at its door. 

Inside it's one place of three storeys, an attic and a cellar, with the sword in a cage at the bottom. Its clock has stopped at one minute to twelve, and making it strike is the
village's first errand: [MANOR.md](MANOR.md) has the rooms, the errand step by step, and the starts inside.

## The way up

In order. Each start is just before what's described.

| Start | What's there | What it takes |
|---|---|---|
| `den` | The mole's burrow, under the smith's shed. A small chest at its end, for the shield | Nothing |
| `tree`, `home` | Fungi round the old tree up to Link's own door, and a walk with a rail all the way round it | Nothing |
| `quarry`, `draw` | A ramp up the quarry's wall. A rope holds a bridge up | **Sword**: cut the rope, the bridge falls |
| `pillars` | Three broken pillars to jump along | Nothing |
| `spall` | The ledge where the drawbridge comes down, and in the wall behind it the carved door of [Spall](../spall/PLAN.md), the village of the stone people who cut this quarry a thousand years ago. `from_spall`: out of that door again | Nothing |
| `ivy` | A wall of ivy | Nothing |
| `boulder` | A cave mouth full of rubble. A boulder lies above it on a wooden prop with a red rag | **Slingshot**: the prop goes, the boulder smashes the rubble |
| `hall` | Pillars across a pit in the dark | Nothing; one can climb back out |
| `fungus`, `behind` | A fungus over the falls' hollow, a walkway, then a ledge behind the water. The walkway hangs down the rock until the hoist under the falls gets water enough to haul it up | **The Whorl beaten** ([DUNGEON.md](DUNGEON.md)) |
| `ridge` | The rock over the north arch. A rolled ladder leads home to the green | **Sword**, for the short way |
| `ridge` | A rope bridge right over the village, its near end hanging down the cliff. A great stone in a net can haul it up over a beam, and two ties hold the stone | **Both**: one tie is knotted to a post, one hangs high on a mast |
| `perch`, `dive` | Over the west arch to the deep. A plank to dive from | Nothing |
| `planks` | Three timber stands, each higher | Nothing |
| `ladder` | A rolled ladder, 270 long | **Slingshot** |
| `high`, `chimney`, `twist` | Two more stands, a cave, and a chimney to climb round and round | Nothing |
| `plain` | A gate of carved stone, and the plain. A switch at the rim (`basket`) wakes the basket, the short way down and up | Nothing |

Everything to be shot or cut has a red rag. When it goes, the picture turns to what happens: the bridge falls, the boulder drops, the stone falls and the rope bridge comes up,
a ladder unrolls. With only one of the stone's two ties gone, it shows the other. Nothing vanishes; ropes and rubble stay where they fall.
 Old planks lie wherever one is meant to jump.

## Behind the falls

Two things. At the foot, a ledge from the east bank leads in behind the water (`shell`) to a cave that ends at a round stone like the lid of a shell: the way into
[the Whorl](../whorl/README.md). Cobb has tied it shut, twice, with red rags in the knots: the **sword** cuts them. After the first the stone gives a little,
after the second it winds round and goes down into the ground. High above, on the Coil, is the stone door with the curl (`behind`).

## Under the pond

| Where | Depth | What it takes |
|---|---|---|
| A stone doorway in the north side | 240 | The silver scale |
| A bigger one on the bottom, in the west side, with a blue light | 630 | The iron boots |

Each leads to a small cave with a shut stone door: places kept free for what's to come. `from_scale` and `from_boots` are where one comes back out.

`--spawn` finds a start in whichever place has it.

**The sword and the slingshot aren't lying about any more.** The sword is in the manor's cellar ([MANOR.md](MANOR.md)). The slingshot is in the Whorl ([DUNGEON.md](DUNGEON.md)). The shield isn't Link's from the start either; there are 45 rupees to find near the village without cutting anything.

Not explained yet, on purpose: the stone door behind the falls, those two below, the ring of stones on the plain (`ring`), and what is warm behind the door with the curl.

## Its files

| File | What |
|---|---|
| `shape.py` | Where everything is, and `solid`, which says of any point how deep in the rock it lies |
| `terrain.py` | The rock as it came out: how high the floor is there, where the wall stands |
| `paint.py` | What the ground and the rock look like, by what's round each spot: one rule for floors, walls, caves and under water |
| `makers.py`, `pictures.py` | Trees, vines and what else grows; their pictures |
| `houses.py`, `insides.py` | Which house of [workshop/buildings](../buildings/README.md) stands where, with its garden and fence; their rooms |
| `manor.py` | The manor's inside, dark and woken |
| `quest.py`, `gifts.py` | The errand with the clock: who says what, who is where, what the manor's things do; the seven things Link carries for it |
| `plan.py` | Draws a map of everything solid with the paths on it, to find what stands in the way: `python workshop/underfield/plan.py OUT.png` |
| `gear.py`, `props.py` | What's put together by hand (jetty, crane, bridges, the tree's stair); which stands where, and what of it is solid |
| `built.py` | Paints all of that in groups, several at once, and only those that changed |
| `movers.py`, `scripts/` | What moves, and where the picture is taken from when it does |
| `folk.py` | Who lives there, what they say, what bars the way, the starts |
| `place.py` | Puts it together. The two small caves are made here too |
| `dungeon.py` | Copies the Whorl in as the place `whorl`, and Spall as `spall`: `python workshop/make.py underfield whorl` makes it and joins it on, `whorl things` only what's placed in it. After any change in `workshop/whorl` or `workshop/spall` |
| `gate.py` | Puts Spall's front (`workshop/spall/gate.py`) into the niche that `shape.py` cuts for it (`GATE`) |

`LOOSE=1` takes the ground's and the rock's pictures as they were last painted, for changing houses, props, people or scripts in a minute and a half; the ground's
shadows then don't follow. Not after `shape.py` has changed: the pictures wouldn't fit. `python workshop/make.py underfield hollow things` writes only the people, scripts and what moves; `insides things` does the same for the errand's part in the houses, in seconds. `ONLY="manor manor_awake"` before `insides` paints only those two. `DRAFT=1` paints everything small, in under a minute, for trying shapes and scripts. `QUICK=1` is between that and the full size.

**The water** is in two layers (`props.waters`). The place's own is as it will be at last, but for the falls, which are thin. Over it lie things that change: `falls_full`, which widens and comes in, and `murk_pond`, `murk_west`, `murk_east`, `murk_north`, which fade.
Their pictures flow in the game (`own_water`; [ADR 0126](../../docs/adr/0126-own-models-that-flow-and-fade.md)).

**No water without a way out.** The banks rise too steeply to walk up (`floor_y` in `shape.py`), so whatever closes off a corner of the water closes Link in. Behind the hoist under the falls the bank is gentle for that reason (`WAY_OUT`),
and only the hoist's frames and its drum are solid: one can swim under the drum. Round stones go through `gear.closed`, which keeps their crowns from being pushed open.

Nothing may hang over the ground. `houses.settled` sees to it for small things: what lies (a boat, a bale, pumpkins; `LIES`) is laid along the slope, the rest is let down until its foot touches. A house's `sill` is a little over the ground
before its door, to keep the grass off its floors, and `rooted` takes its walls down into it; the manor goes as low as the lowest ground under its porch and stair, since its black foot is deep enough for the rest.

Before changing a ledge: a flat running jump reaches some 60 to 90 past the edge, and Link catches hold of what's up to about 50 above him if it has an upright side
at least 40 deep. If he brushes the wall as he runs, he doesn't jump at all, so ledges and stands keep a little away from it.
