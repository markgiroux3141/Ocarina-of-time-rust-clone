# Spall: the village under the quarry

A small cave village of the stone people (the Tor) in Underfield, with their amethyst mine at the back of it.

**Decided by the user:** Underfield is a quarry the rock people cut a thousand years ago. They have a proper city in the mountains, still to be
made. This village is what's left of them here: blacksmiths, miners and the like, and an amethyst mine near the back, dug by those who look like
amethyst. **Everything else below is a proposal**, names and all.

## What happened here

A hill stood where Underfield is. The Tor took it away, block by block, over a hundred years, and built their city out of it: **the Hold**, in the
mountains. The five hollows are five workings. The pillars in the quarry, the ring round the Whorl's lid and the standing stones on the plain are
theirs too. Then they struck water. The quarry began to fill, most of them went after the stone, and long afterwards small soft people moved into the hole.

A few stayed. They had seen something shine. They call the place **Spall**: the chip that comes off when you strike the block, and that nobody picks up.

Four carved tablets in the way in tell this in order: *cut*, *haul*, *flood*, *stay*. The people tell the rest, each a piece of it.

## Where it is

In the east wall of the quarry hollow, behind the ledge where the drawbridge comes down. So:

- One passes it on the only way up, and can't miss it: a front carved in the rock, 370 high, with two seated kings.
- It opens once the drawbridge's rope is cut, which takes the sword.
- The ledge was a dead stop between a bridge and the pillars. Now it's a place.

One of the kings has a fire in his lap, which somebody has just fed. The other has lost the top of his head to the frost.

## What it looks like

The inverse of a village: nothing was built up, everything round it was taken away. Square cut walls in courses, the pick's strokes still on them;
pillars of hill left standing because the roof lies on them. Warm sandstone by firelight at the front, going over into violet slate towards the mine.
One shaft of daylight falls in the middle.

From the balcony where one comes out, all of it is in one line: stairs, square, hoist, cart, rails, and at the far end the mine, glowing.

```
                      King's Head (north, on a terrace)        Lintel (north-east)
 way in    balcony    ------------------ square -------------------    tunnel    mine
 (west) →  (130 up)   stairs    daylight, hoist, cart, stone table      →→→     (east, 44 down)
                      Drums (south-west)    forge (south)      Geode (south-east)
```

## The houses

None of them is a house that somebody put up. Each is a thing that was lying there.

| | What it was | Who lives there |
|---|---|---|
| **The King's Head** | A statue meant to be a hundred feet high, for the gate of the Hold. They got as far as the chin. One goes in at the mouth. His left side is still in the block. | Burin, who's still working on the cheek, on a scaffold one can climb |
| **The Drums** | Three pieces of a fallen pillar, set on each other again | Haul and Pebble. Two beds, a toy cart with a stone in it |
| **The Lintel** | Stones on end and stones across | The miners. Three beds of gravel, one with a hollow in it |
| **The Geode** | The first great find. It wouldn't go through the door, so they made it the house. The other half of it lies beside it. | Lode |
| **The forge** | An alcove under an old flue | Dunt and Clinker |

## Who lives there

Eleven. Seven were made before (workshop/creatures, the Tor); four are new (`designs/spall_folk.py`).

| | What they do all day |
|---|---|
| Halfmend | Keeps the door, and says halt |
| Dunt, Clinker | The forge: picks for people who hit stones with them |
| Haul | Carries, from his door to the forge and back |
| Pebble | Walks in the hoist's wheel. One way the load goes up, the other way it comes down |
| Quarry | Is learning. Has lunch |
| Lode | Hears what's in the rock |
| **Burin** (new) | Carves: chalk white, spectacles, a beard dressed square |
| **Vug** (new) | Digs. The hill broke his belly open, and it was full of amethyst |
| **Druse** (new) | Taps at the vein with a chisel. Crystals have settled on her like frost |
| **Tumble** (new) | Rolled in the brook for a hundred years. Banded and polished. Carries the basket from the mine to the hoist |

Those who work do it with blows one hears, stop when they're spoken to, and go on again.

## What's to find

- A piece of heart, in a chest in the pocket high in the mine's wall, up a ladder.
- Five rupees behind things, and a few pots.

## What could follow

**Decided by the user (2026-12-30):** something in the game will have to be done here. What it is waits until more of the world is there. It could be:

- **A piece of amethyst** as something to fetch or to trade. Druse finds the edge; somebody has to hold the light.
- **The way to the Hold.** What the hoist takes up goes there. Halfmend, Haul and Quarry all speak of it.
- **Burin's cheek**, which might at last be right.

## How it's made

`python workshop/make.py spall`, then `scripts\run\world.bat spall`. It's joined to Underfield by `python workshop/make.py underfield spall`
(`underfield/dungeon.py`). About a minute and a half; `DRAFT=1` is coarser.

| File | |
|---|---|
| `shape.py` | The cave and the houses, as one function each |
| `clay.py` | Both in grey, without the game |
| `paint.py`, `skins.py` | The rock's pictures, and those of what stands in it |
| `props.py` | The furniture, the hoist, the forge, the crystals |
| `folk.py`, `scripts/` | Who, what they say, what moves, what's to find |
| `gate.py` | The front in the quarry's wall. `underfield/gate.py` puts it there |
| `room.py` | A map of where there's room to stand |
