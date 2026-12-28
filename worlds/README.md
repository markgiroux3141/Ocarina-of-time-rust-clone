# Worlds that come with the engine

## The showcase: The barrow

A small world made with what the editor has and nothing else: no code of its own but one short script, and none of the
original's places. It grows as the tools do, so it's also where to see what they can make by now.

`scripts\run\showcase.bat` (menu 221) plays it from the start, `scripts\run\editor.bat showcase` opens it.

Only its sources are here. Its models carry textures from your own ROM, so they're made on your computer the first time it's
played or opened.

### The story

Something scratches under the hill, and Nell can't sleep. A child with nothing finds a sword and a shield, gets the
barrow's gate open, and goes in: one room bites, one burns, one watches, and the fourth lies deeper.

### What's in it

| Place | Made with | Shows |
|---|---|---|
| `vale`, outdoors | Kakariko's materials | A hill with a cave, a bluff, a pond with an island, a ramp, dirt paths, a fence, houses to go into; a switch and a gate; people by day and by night, one who digs for Rupees; walls in parts, with Zora's River's moss along the bluff's brick; a crossing stone run by a script; ground worn bare along the shore and the walls; a chest that only comes once the boss is beaten |
| `home`, `shop` | Lon Lon Ranch's | Rooms with a ceiling; a chest; a hearth of the world's own bricks; a shop whose shelves change with what Link has |
| `barrow` | The Forest Temple's | Six rooms: sliding doors, a small key, a boss door; enemies to clear, torches to light in time, eyes to shoot, a ladder to bring down; a pool; Gohma. The hall and the last room are carved. Skulls, gargoyles, stalactites, coffins and bones from the original's dungeons; grass from Hyrule Castle's cliffs up the walls of the first room and the hall; grass and leaves growing from the walls; the first room's paving, a texture of the world's own |
| `grotto` | The grottos' | A domed cave behind a wall to bomb, in the Ice Cavern's colours |

### The way through (it gives everything away)

1. The sword is in the chest at home, the shield in the shop. Rupees are in the pots and bushes, and in the row up on the ledge.
2. The vines in the west lead up to the ledge with the switch, which opens the gate.
3. In the hall, the door on the right is open. Beat what's behind it for the small key.
4. The key opens the left door. Light all four torches with a Deku Stick before the first goes out: the slingshot.
5. Shoot the ladder over the balcony and climb up. Three eyes to shoot: the boss key.
6. Gohma. Afterwards, talk to Nell: her bombs open the cracked wall in the bluff.

### Changing it

Its own textures are the two files in `textures`: bricks and cobbles, drawn from a few settings.

Open it in the editor like any world. To keep this one as it is, copy its folder into `out\worlds` under another name first.
A test goes through it (`the_showcase_can_be_gone_through` in the editor's `world/walk.rs`), so moving the vines, the gate,
the ramp or the ladder may mean changing that too.
