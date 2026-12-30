# Assets of our own: how they're kept and used

**Proposed 2026-12-28, not decided.** Creatures already work this way ([ADR 0121](../adr/0121-creatures-of-ones-own.md)). The trial buildings
([workshop/buildings](../../workshop/buildings/README.md)) follow it as well, so it can be judged on something that runs.

## In short

- **The recipe is the asset.** What's kept in the repo is the code that makes it and one entry on a sheet. The models and pictures it
  makes are written to `out/` and can always be made again.
- **A world gets a copy.** Once an asset is put into a world, that world holds all it needs. Changing the recipe later changes no
  finished world until it's made again.
- **Assets are sorted by what they do, not by theme.** What an asset does decides which files it needs and how the game treats it. Themes are tags, and
  one asset can have several.
- **A house is two places.** The outside becomes part of the land it stands on. Each house that's put down gets an inside of its own.

## The kinds

| Kind | For example | Kept as | In a world it becomes | Now |
|---|---|---|---|---|
| **Scenery** | tree, rock, well, stall | recipe | part of the place's shape | built (trial) |
| **Object** | table, bookcase, bed, cart | recipe; what of it moves is a part with a script | part of the place's shape; the moving parts as machines are | built: 185 ([workshop/objects](../../workshop/objects/README.md)) |
| **Building** | cottage, tree house | recipe, with doorways, lamps and moving parts, and a recipe for each inside | part of the place's shape, a door for each doorway, and a place for each inside | built (trial) |
| **Machine** | windmill sails, lift, gate, drawbridge | recipe and a script | a model in `models/`, a script, a thing in `place.json` | built; sails, chains, cages |
| **Character, enemy, boss** | the 153 | recipe, a script shared by many, numbers on a sheet | `models/<name>.glb`, a script, a thing | built |
| **Thing to use** | pot, crate, chest, wardrobe with a look of its own | recipe and a script: open, break, ring | a model, a script, a thing | built, by script: lids, doors, pots, barrels, a gong |
| **Thing to use, as the original's** | a chest Link opens with the original's movements, a pot he lifts and throws, a torch he can light | recipe, and which of the game's things it behaves as | a thing of the original's kind with a model of ours | **missing in the engine** |
| **Door** | a round door, a tent flap | the same | the same | **missing in the engine**: a door has one of the original's five looks |
| **Pickup, item** | a key or a coin of our own | recipe, and what it gives | the same | **missing in the engine** |
| **Material** | bark, thatch, snow | a function | nothing of its own: it's painted onto the others | built |

What's missing needs the same change: let a thing of the original's take `"model": "own/…"` as scripted things already do. It
could be done once for doors, pots, crates, chests, signs and torches. Until then a script does the part that matters most: our chests open and give, our pots break and drop.

## A building

**Outside.** Its walls are merged into the place's shape instead of being a model that's set down on it. That's what lets the sun, the shade of the next
tree, the moss and the dirt at its foot be painted across house and ground together. It's also why two cottages never look the same: the
stains are worked out from where each one stands.

**Weather is the site's, not the house's.** Moss, sand, snow and damp are said for the place. The cottage in the mountain village is the same
recipe as the one in the green village.

**Doorways.** The recipe marks where each one is. When the house is put down, the workshop makes the hollow behind it, the door, the place to come out at
and the way back. Two kinds: a *door* that opens, as in Kakariko, or an *open doorway* one walks through, as in the Kokiri's houses.

**Inside.** A place of its own, as in the original, so it can be larger than the outside. Two cottages have two insides,
`mill_cottage_inside` and `smith_cottage_inside`, made from the same recipe unless one is asked for. What's said, opened or
taken in one is therefore not so in the other.

**What it costs.** A place holds at most 65,536 points one can bump into (8,192 until 2026-12-29, [ADR 0124](../adr/0124-larger-places-storms-and-events-shown.md)). The buildings take 360 to 1,440 each (a castle whose roofs can't be bumped into, 430), a tree 10 to 100,
the ground about 2,000. A whole town fits in one place now.
The light is painted in, so such a place stays at one time of day.

## Where it is

```
workshop/
  buildings/   sheet.py      name, kind, tags, inside: one line per asset
               designs/      the recipes
  objects/     sheet.py, designs/, scripts/               the same, for what stands in and around them
  creatures/   craft/sheet.py, designs/, scripts/        as it is now
out/worlds/<world>/          what the game reads; whole without the workshop
  places/  models/  scripts/  textures/
```

A sheet says only what can't be measured on the thing: what it's called, what it suits, what's inside, how an enemy fights. Size, door
positions and lamps come from the recipe.

## To add an asset

1. Several are made and shown in a gallery page with numbers.
2. Those that are picked get a line on the sheet. The others are deleted, or kept without one.
3. Anything that moves or opens is tried in the game before it counts as done.

## What would be good to have

Themes are looks, and each needs about the same set: three to five buildings, its trees and plants, its rock and ground, one large landmark, a bridge or a
way up, and a few small things lying about. **Bold** is made. The user kept the first twenty-nine as they are and wants the set to keep growing.

| Theme | Buildings | Grows and lies there | Landmark, machine or way through |
|---|---|---|---|
| Forest | **stump, toadstool, tree house**, a shop in a hollow log, an elder's house in the roots | **oak, bush, fern, toadstools**, giant leaves, vines to climb | rope bridges between trees, a gate of roots |
| Village, field | **cottage, inn, windmill**, smithy, barn, watermill, bakery | **well, stall, signpost, lamp post**, fences, hay, carts, gardens | bell tower, town wall with a gate, stone bridge |
| Mountain, snow | **hall, boulder house**, forge in a cave, watch tower, shrine | **pine, rocks, standing stones**, icicles, snowdrifts | cable lift, rope ladder, frozen fall |
| Desert | **mud-brick house, tent**, bath house, guard tower, market hall | **palm, cactus**, bones, pots, half-buried statues | aqueduct, sand ship, temple front |
| Swamp | **witch's house**, huts on stilts, a fishing hut | **dead tree, reeds, lilies**, rotten boats | plank walks, a ferry on a chain |
| Shore | **boat house**, lighthouse, harbour inn, net loft | **jetty**, boats, nets, shells, driftwood | lighthouse lamp, harbour crane, a ship to board |
| Black swamp | **skull house, the growth, sunken house**, a hive on legs, a ferryman's hut | **eyestalks, eggs, roots, gibbet**, bubbles, webs, hanging sacs | **a walk through ribs**, a bridge of bones, a pit that breathes |
| Water people | **pearl palace, shell, clam, waterfall and lotus house**, a shop in a coral, a hall under water | **coral, shells, pearl lamps, waterfall**, seaweed, stepping stones | an ice slide, a lift of water, a gate of falling water |
| Graveyard, ruins | **mausoleum, chapel, gravedigger's hut, haunted mansion**, catacombs, a bell tower | **graves, coffins, iron fence and gate, statue**, broken arches and columns | mausoleum door, a clock that stopped |
| Castle town | **castle, manor, town hall, temple**, terraced houses, guild hall, barracks | **fountain, statue, hedges, town wall**, awnings, carts | **clock tower**, drawbridge, portcullis |

**For every theme at once,** and the most useful next, since every place needs them: doors with a look of their own,
fences and walls that follow a line, larger bridges, stairs and ladders. Chests, pots, furniture and lights for each look are made (`suits` on the objects' sheet). After those, dungeon pieces in each look: door frames,
pillars, torches, switches, blocks and platforms.

## What's open

1. **Editor worlds.** A world made in the editor has no painted light to merge a house into. There a house could be set down as one model
   with its own light baked in, plus its door. That isn't built.
2. **Night.** Painted light doesn't change. Painting each place twice, by day and by night, would double its size and the time it takes.
