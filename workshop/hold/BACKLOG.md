# The Hold: backlog

The mountain city of the Tor: the road up, the gate, the shaft, and what's under it. This page keeps track of what's decided, what's next and what's still open.
Pictures it starts from: `out/workshop/concepts/mountain.html` ([how they're made](../concepts/README.md#the-mountain-of-the-tor)).

**Status:** the shaft is finished, with people at work, houses to enter, Gorons on chains and guards on trial. The Grin, the whole road up to it and the inside of the column are finished and approved. The mines, the Takings, are painted and played. The mountain is joined to the field (H8), and that waits for a verdict. **Next:** what Link finds in the mines and what opens their gate, and the king (H10).

Played by `scripts\run\world.bat hold`, or on foot from the field: `scripts\run\world.bat field --spawn mountains`, then up the mile, the shelf and the snow, in at the Grin and down into the Winding.

| Place | Starts, with `--place` and `--spawn` |
|---|---|
| `winding` | `ring1` to `ring4` from the lowest up, `column1` to `column4`, `top`, `lift`; before a house's door: `hearth`, `bunks`, `mill`, `stores`, `boiler`, `seer`, `shack`, `shrine`; before a gate of the column: `column_d1a` and so on |
| `mile`, `shelf` | `start`, `top`; `grotto`, `cairn`, `toll`; `leg1` to `leg4`; `low`, `high`: before the mine's two doors |
| `snow` | `start`, `half`, `pond`, `hut`, `bridge`, `crack`, `ribs`, `top` |
| `post`, `ice` | the guardhouse on the snow road: `door`, `cellar`; the ice cave under it: `cellar`, `mouth` |
| `adit` | the mine behind the shelf: `low`, `high` |
| `grin` | `road`, `ridge`, `mouth`, `hall`, `eyes`, `city` |
| `takings` | `gate`, `balcony`, `floor`; `ropeway`, `west`; `crushers`, `north`; `workings`, `east`; `trestle`; `deep` |
| `column` | `d1a` and so on, as its gates are called: `d1a` leads to the alehouse, `d2a` to the forge, `d3a` to the shops, `d4a` to the armoury; `stairs0` to `stairs3` before the foot of a flight, `top0` to `top3` where it ends |

| To | Command |
|---|---|
| Make it, fully painted | `python workshop/make.py hold` (the Winding and the column take 4 minutes, the Grin, the snow and the shelf 2 to 3) |
| Make the Winding, the Grin, the snow or the shelf blurred, or in plain grey | the same with `DRAFT=1`, or with `GREY=1` |
| Change only who and what stands in it, in seconds | `python workshop/make.py hold winding things` |
| Have Link walk every way there is, in 7 minutes | `python workshop/hold/tried.py`, with part of a name for only those; after every change to `winding.py` |
| Have him walk the column's stairs, and measure the way round each hall, in 3 minutes | `python workshop/hold/halls_tried.py`; after every change to what stands about or who stands where |
| Have him try every way and machine in the mines, in a minute | `python workshop/hold/takings_tried.py` |
| Have him go in and out of every door | `python workshop/hold/ways.py OUT.png` |
| Have him walk out through every tunnel | `python workshop/hold/through.py OUT.png`, or with some places after it |
| Find what hovers, and walkers without room | `python workshop/craft/stands.py hold shelf`; after every change to what stands about or who walks where |
| See all six Gorons | `python workshop/hold/petview.py OUT.png` |

Run these one after another: the three `tried` ones share one copy of the world, and two runs of `look.py` swap pictures.

What Link walks on comes from the sketch, [winding.py](winding.py), whose sizes are all at its top. The painted city lies over it and stops nobody: [city.py](city.py) has the rock, the column and the works, [dwell.py](dwell.py) the kinds of buildings, [paints.py](paints.py) the surfaces, [place.py](place.py) the people, sounds and what moves. The houses' insides are in [within.py](within.py), the Gorons in [pets.py](pets.py). The Grin is done the same way: [grin.py](grin.py) is what one walks on, [front.py](front.py) what one sees. The column too: [column.py](column.py) is what one walks on and who stands there, [halls.py](halls.py) paints what every hall has, and each hall has a file of its own ([hall_foot.py](hall_foot.py), [hall_ale.py](hall_ale.py), [hall_forge.py](hall_forge.py), [hall_shops.py](hall_shops.py), [hall_arms.py](hall_arms.py)). [climb.py](climb.py) is the road up.

## Decided by the user

- The way in is **the Grin**, the carved face.
- The city is **the Winding**, the shaft with a road round it.
- More variety in the buildings round the wall.
- Those buildings are reached from walkways round the edge, and from walkways out of the column in the middle.
- The column is large enough to be a building of its own: shops, forges and so on inside, and winding stairs up it.
- The Tor are fairly hostile to outsiders, unlike the Gorons.
- A few Gorons, chained to walls like sad pets.
- The Grin is always open. To be looked at again if that feels odd.
- Guards throw Link out when they catch him. **On trial:** it may only be annoying in a place one wants to explore, so it's tested before anything is built on it.
- Link can free the Gorons. They might get a small village of their own somewhere, later.
- Built one place at a time, with the user playing each and saying what to change.
- **First a sketch, then finished until it looks good, and only then the next place.**
- Houses to enter have doors of the Tor's own, not the original's.
- The Fire Temple's music.
- Scaffolding all over it, and whatever else makes it a hot, hostile place where people work hard.
- After the column **the mines, then the mountain joined to the field**.

Everything else here is a proposal.

## How each place gets built

1. **Sketch.** The real shape in plain grey, with starts at every corner. The question is only: is it the right size, and is it fun to get round?
2. **Finished.** Paint, light, buildings, furniture, people at work, sound, until it looks good.
3. **Alive.** Guards that act, what opens and what's to find.

The user plays each step. What they find goes into the table at the bottom, and is fixed before the next place is started.

Status words in the tables: `to do`, `sketched`, `finished`, `alive`; `played` once the user has said yes.

## The order

The shaft came first, because it's the largest risk and everything else hangs on its size.

| # | What | Status |
|---|---|---|
| H1 | The Winding in grey: rings, stairs, column, bridges, all kinds of building as blocks | played |
| H3 | The Winding, finished outside: rock, fire, the column, the buildings, the works, who stands there | finished, to be played |
| H2 | The Grin: the snow before it, the face, the throat down to the gate | finished, approved |
| H4 | The column, inside, floor by floor | finished, played |
| H5 | The Winding, alive: guards, workers, Gorons | workers and Gorons done, guards on trial |
| H6 | Houses round the wall that can be entered | finished: eight |
| H7 | The whole road up in grey: three to four minutes without stops, and a short cut once one has been at the top | sketched |
| H7a | The foot and the green mile: forest, brook, stone warriors. Side ways, a grotto, which statues are alive | finished, played |
| H7b | The shelf: ledge, planks on chains, cranes, first mine doors. Jumps, carriers coming down, where one lands after a fall | finished, played |
| H7c | The snow, up to the Grin: wind on the bridge, the first guards' hut, the ice cave under it | finished, played |
| H8 | Joined to the field, at the end of its north road | finished, verdict awaited |
| H9 | The mines: the Takings | finished, played |
| H10 | The Slagway and the king (open) | to do |

## H1, H3: the Winding

**The concept is too long to walk.** Its road goes round nine times, which is about twelve minutes for Link at 165 units a second. So:

- **Four rings** instead of nine turns, each a walkway round the wall. One round takes 60 to 90 seconds, and nobody has to go all the way round.
- **Between rings:** stairs cut in the wall, ladders, scaffolds, one lift, one chain to slide.
- **Column to rings:** two or three bridges a ring, not above each other. Some are up or broken at first, so the way down isn't a straight line.
- **The column** about 1,400 across at its foot (the concept has 800). The shaft gets wider to match.
- **Winding stairs** round the column's outside from ring to ring, and a second one inside.
- **Falling:** into the fire takes a heart and puts Link back at the last door. From ring to ring it only hurts.

**As built in grey:** rings 380 wide and 480 above each other; 124 buildings, eight of which can be entered; the column 1,400 across at its foot, with a gallery at each ring's level and stairs outside from each to the next; nine bridges, one of them broken (a jump); six stairs, three ladders and a scaffold on the wall; two lifts by the column, one going up as the other comes down. The chain to slide isn't there yet. The column's gates open on its inside, with stairs of its own (H4).

**What makes it hot, hostile and at work:**

- **Fire:** the pit, two falls of it down the wall, and light that's redder the lower one goes. Sparks, smoke, soot, cracks that glow.
- **Scaffolding:** up the wall and the column, with ladders, planks and hoists.
- **Work:** open forges with trip hammers that rise and drop, cranes with crucibles, coal and ore in heaps, carts on rails, and buckets that travel on cables from the wall to the column.
- **Hostile:** spikes, chains, tusks, cages, red war cloths, eight stone giants, two guards at the gate, and workers with nothing kind to say. Nobody attacks; two of the watch throw Link out, if one lets them (H5).

Kinds of buildings, so that no two neighbours are alike:

| Kind | What it looks like |
|---|---|
| Cut front | Only a face in the rock: door, windows, a lintel with a name cut in it |
| Slab house | The one in the concept, in three sizes |
| Drum house | Pieces of a pillar set on each other |
| Stilt house | Timber, half of it out over the drop |
| Hanging house | An iron cage with a floor and a stove, on chains under a ring |
| Boiler house | A burst boiler on its side, with a door cut in |
| Wheelhouse | Built round one of the great wheels, which turns |
| Storehouse | Three storeys, a crane at each door |
| Barracks | Long and low, shields on the wall, a yard to fight in |
| Kiln | Round, glowing, too hot to go near |
| Scaffold | A front being built, behind poles and planks |
| Open forge | A roof on posts: hearth, anvil, trough; in one of three a trip hammer |
| Crane | A post with a long jib over the drop, a load on its chain |
| Coal heap | Coal or ore, a barrow, a shovel |

- [x] Paths, bridge heads and the foot of stairs stay clear
- [x] What moves has something that moves it

## H4: the column, inside

Finished, five halls one above the other, joined by stairs along the wall, with eight gates out to the galleries. The great fire hangs in a basket in the middle of the upper four, over a hole one can look down through. From the top down:

| Hall | What | In it |
|---|---|---|
| 4 | The armoury | Racks, suits of armour, two cages. In the open one a chest with a piece of heart |
| 3 | The shops | Six booths round the wall: helmets, blades, stones, lost things, a very small shop, and food. Four of them sell: seeds for the slingshot (40 Rupees), a Deku Shield (80, unless he has one), Bernard (5, once), Deku Nuts (30). The bench is for those who can't make up their minds |
| 2 | The great forge | Four hearths, anvils, trip hammers, bellows, a channel of molten iron and its moulds |
| 1 | The alehouse | A bar, five casks as large as the drinkers, tables, a spit, something to throw axes at. Broth for 25 Rupees gives five hearts |
| 0 | The furnace | The boiler with its six mouths, coal, tracks and carts, and a shut portcullis: the way to the mines (H9) |

- [x] Every hall is painted and lit by its own fires, with people at work in it
- [x] Sellers can be spoken to over the counter and seen over it (`reach`, `link:pay`, `me:drop` at a place are new in the kit)
- [ ] The bell and the lookout on the very top aren't built: from hall 4 one goes out to the highest ring instead
- [ ] A fight in the armoury, once the guards are more than a trial

## H5: who's there, and how hostile

Proposal, by place:

| Who | What they do about Link |
|---|---|
| Gate guards | Fight |
| Patrols on the rings | See him, shout, and throw him out of the gate. Can be slipped past |
| Fighters in the barracks and the armoury | Fight |
| Workers | Go on working, and are rude |
| Shopkeepers | Serve him through a hatch, at a bad price |
| Children | Throw gravel |

- [x] **The trial:** two of the watch walk ring 3. The gate guard on the right, on ring 4, asks whether they should throw Link out; left alone, they don't. They shout first, Link is faster than they are, and whoever is caught is put back at ring 3's stairs, not at the gate. Is it fun, or only annoying?
- [x] A patrol that sees, shouts and throws out: [watch.luau](scripts/watch.luau)
- [ ] The two kinds of Tor told apart at a glance: whoever fights wears plate, whoever works doesn't
- [x] **Gorons on chains**, six: Biscuit (ring 4, near the gate), Dodo and Lump (ring 3), Pudding and Button (ring 2), Crumb (ring 1). Three blows on the ring in the wall free one; he leaves a rupee and rolls away. Whoever frees all six gets a piece of heart
- [x] Workers at work: fourteen new kinds of Tor, small to huge, with hammers, tongs, chisels and winches
- [ ] Fighters, children, shopkeepers with something to sell

## H6: houses

An alehouse, a bunkhouse, a storehouse, a boiler, a wheelhouse, a seer's, a shrine and a shack, each with somebody at home. Their doors are slabs of iron and stone that rise, slide or swing.

- [ ] More of them, if these eight are worth it. A room takes about as long to make as a stretch of ring
- [ ] Something to find in each

## H9: the Takings

Behind the shut gate at the foot of the column. **Not a dungeon** (the user, 2026-12-31): a mine with some moving parts, perhaps a place to finish a quest or to get an item. A proper dungeon is planned separately.

[takings.py](takings.py) has the sizes, what Link walks on, and the machines; [mines.py](mines.py) paints it, with a file for each part (`mine_cavern.py` and so on, `mine_moving.py` for what moves). Each part has a light of its own, so that one knows where one is. Painting all of it takes some minutes, with `DRAFT=1` a quarter as fine one, with `GREY=1` the sketch ten seconds. What it looks like: `out/workshop/hold/takings.png`.

| Part | What | What one does there |
|---|---|---|
| Lamp room, balcony | The way in, 420 over the cavern's floor. A broken trestle leads out over it | Look; then down the ramps |
| The great cavern | A truck on a turntable in the middle, three tracks into the mountain, a cage over a shaft, three great wheels on the wall | Strike the lever to choose a track, stand on the truck, and off it goes |
| West: the spill | A gorge full of rubble with a ropeway across it, in cold daylight and a little snow from a crack in the roof | Ride the buckets over to the far, higher ledge. Whoever falls walks back up a ramp |
| North: the crushers | A belt over a pit, three crushers coming down on it | Run between them. Being caught costs a heart. They have faces |
| East: the old workings | Low and dark, pillars of rock left standing, and falls of stone in the way. What light there is comes from what grows there | Find one's way through |
| The gallery round | From the old workings to the far end of the trestle | A lever there pushes the missing piece across: the short way back to the balcony |
| The deep | The end of the mine: a round hall far below, and in it a hollow violet stone as large as a house, broken open | Nothing yet. In the stone's middle is a place where something can lie |

At the end of each track is a wheel to strike. Each sets one of the great wheels in the cavern going, and with all three the cage runs, down to the deep.

- [x] Truck, turntable, ropeway, crushers, trestle and cage work, and Link gets everywhere and back
- [x] Size and route: kept as sketched
- [x] Painted, with thirteen people at work or in the way
- [ ] The user's verdict on the look
- [ ] Which quest ends here, or what's to be found (Q6)
- [ ] How the gate at the column's foot opens

## H2: the Grin

The road through the snow, a ridge one comes over before one sees the face, the throat with a guards' hall, and stairs up inside the head to a room behind the eyes.
What it's painted after: `out/workshop/concepts/tor_gate.png`.

- [x] The eyes burn low, and flare up as Link comes over the ridge (`scripts/eyes.luau`). The stoker up there says it's him
- [x] Two live guards between the feet of the two stone ones
- [x] A third stone one has fallen: his helm lies in the snow beside the road
- [x] Snow falls outside, and not inside (`air/snow`)
- [x] Wind and fires to hear, no music; the Fire Temple's begins in the city. A proposal
- [x] A reason to climb to the eyes: a chest with a piece of heart. The Hold has four now, a whole container: here, in the shrine, for freeing all six Gorons, and in the ice cave

## H7, H8: the road up

Three places one can walk through from end to end, all finished:

- **The mile:** a wooded valley, broad oaks at the foot and tall pines higher up, with a brook beside the road.
  - The road crosses it three ways: a bridge of slabs, stepping stones, and past the tree that fell across it.
  - Mossy stone Tor stand along it, and at the top by the gate. One further up isn't stone.
  - Off to the right a hollow under a rock: moss, a pool, mushrooms that glow, a chest with a purple rupee. Off to the left Old Cairn.
  - A toll keeper who takes rocks, and his house, where he sorts them.
  - Its lower end leads down into the field. In `world.bat hold` alone, without the field, one comes out again where one went in.
  - The brook is shallow and only looks wet: no world of our own has water to swim in yet.
  - Painted by [greenmile.py](greenmile.py): what grows is painted once and set out by the hundred. The road, the brook and the ground are in [climb.py](climb.py), the two rooms in [greenrooms.py](greenrooms.py).
- **The shelf:** a road cut in a cliff, back and forth four times. Four gaps with planks on chains; whoever falls lands on the leg below and loses half a heart. A hoist at the top takes one down, and from then on up again.
  - Moss and grass at its foot, snow on its last leg, and the wood one came through far below, with its brook.
  - Two of the five mine doors open, before and after the third leg's first gap: a mine along a seam of ore, with people at work and a chest with a purple rupee. So whoever doesn't like the jump can walk round it. The other three are barred, boarded up and caved in.
  - Painted by [cliffroad.py](cliffroad.py), which also makes the rock one bumps into; sizes, planks and hoist are in [climb.py](climb.py), the mine in [adit.py](adit.py).
- **The snow:** fires on poles from one to the next, a frozen pond, a bridge over a crack, a guards' hut.
  - On the bridge the wind comes in gusts and pushes Link towards the side where the wall fell in. Two stones on the other side keep it off, and one sees it coming (`air/gusts`).
  - Whoever goes over falls into the crack, unhurt, and gets out through the ice cave: past a chest and a guard who froze there, up into the guards' cellar and out by their door. There's no other way down but the cellar.
  - The guard in the hut puts up with being spoken to twice. After the third time Link stands outside.
  - Beyond the bridge the road goes through the ribs of something large. One of the four statues isn't one.
  - Painted by [cold.py](cold.py), walked on in [climb.py](climb.py); the cave is [ice.py](ice.py), the guardhouse `post()` in [within.py](within.py), and [frost.py](frost.py) lays snow on a person.

For when they're finished:

- [x] The hut leads somewhere
- [x] The mine doors lead somewhere
- [x] The hollow and the toll house do too
- [x] One statue in the snow is alive
- [x] One in the mile is too
- [x] Wind in the snow. Cold does nothing to Link so far: a blue tunic or a time limit would only be in the way of looking round. A proposal
- [x] The wood below the shelf painted, so that one sees what one has climbed out of
- [x] The road from the field's north end: a stone gate in the mountain's foot ([fieldgate.py](fieldgate.py)), a dark tunnel, and one stands on the mile. Beside it two old ones under moss, two fires, and a child who isn't allowed any further
- [x] The mountain seen from the field is this one: the Grin looks out from it, fire in its eyes. It's the real one, drawn from straight ahead ([grin.py](../field/grin.py))

## What ties in with Spall

The other village of the Tor, in Underfield ([its plan](../spall/PLAN.md), still being made). There they're friendly, and call this city the Hold.

- Its people left the Hold's people behind, or the other way round. That's why these ones are hostile and those aren't.
- Burin's giant head was meant for the gate here. The gate could still be missing it.
- Somebody in Spall could give Link what gets him in.

## Open questions

| # | Question | My suggestion |
|---|---|---|
| Q3 | Can Link ever walk about openly? | Yes, later: a stone mask Burin carves in Spall. The workers fall for it, the guards only from afar |
| Q5 | What's in the deep, under the mines? | No boss: the mines are no dungeon. The hollow stone, for now with nothing in it |
| Q6 | What does Link find in the mines? | Blasting powder: bombs. They'd open the barrier the user is thinking of on the shelf, on a way that isn't the only one up |
| Q7 | How does the gate at the column's foot open? | A miner's lamp or token from somewhere in the city, shown to the guard |

## Later

- A village for the freed Gorons, somewhere else
- Something on the shelf that takes an item to get past, perhaps bombs: the user's idea, to be thought through once the whole region is done

## Limits to build within

- A place holds 65,536 solid triangles. The concept shaft has 27,000, so there's room, but insides are places of their own.
- About 50 people and creatures can be struck or bumped into at once. So guards and workers are there by ring, not all at once.
- A full paint of the concept shaft took some 11 minutes with others beside it, a blurred one about 4. Grey first, then paint.
- Later starts come with sword, shield, slingshot and four hearts.

## Found by playing

| # | Date | Where | What | Status |
|---|---|---|---|---|
| 1 | 2026-12-30 | The Winding, grey | Scale and structures look about right | Kept as they are |
| 2 | 2026-12-30 | The Winding | Make it look good before the next place; scaffolding; hot, hostile, hard at work | Painted, to be played |
| 3 | 2026-12-30 | The Winding, painted | "Looks really good" | Kept |
| 4 | 2026-12-30 | The Winding | The lava runs upwards | Fixed; so did the waterfalls of our buildings, fixed too |
| 5 | 2026-12-30 | Everywhere | Fires stand still, or move like a plain mesh | The engine burns them now ([ADR 0128](../../docs/adr/0128-fire-that-burns-and-air-that-wavers.md)) |
| 6 | 2026-12-30 | The Winding | Heat like Death Mountain Crater's | Embers rise; the wavering air is out again (10) |
| 7 | 2026-12-30 | The Winding | Fire Temple music instead of Hyrule Field | Done |
| 8 | 2026-12-30 | The Winding | People should be doing things, and there should be more kinds, small and huge | Fourteen new ones, at work |
| 9 | 2026-12-30 | The Winding | Houses one can enter, with doors of their own | Eight, to be played |
| 10 | 2026-12-30 | The Winding, column, houses | The wavering air is too chaotic, as if the screen shook | Out everywhere in the Hold |
| 11 | 2026-12-30 | The Winding | How much room is there for more? | There was none (some 50 ms a picture on the rings); now some 6, with 13 to 23 at the slowest ([ADR 0129](../../docs/adr/0129-creatures-posed-on-the-card-and-flames-in-one-draw.md)). Then the search for floors and walls ([ADR 0130](../../docs/adr/0130-a-grid-for-floors-and-walls-and-pictures-for-afar.md)): now 9 to 11 at the slowest, most of it the people. `python workshop/craft/speed.py hold` measures it |
| 12 | 2026-12-30 | Everywhere | Smooth far away, and quick on weaker computers where possible | Smooth is the default; people far off are drawn lighter: 6.5 at the slowest in the Winding ([ADR 0131](../../docs/adr/0131-for-weaker-machines.md)), 2.6 in the Grin |
| 13 | 2026-12-30 | The Grin, painted | "Looks good to me"; finish what's left, then the other areas | A chest behind the eyes; the snow road finished |
| 14 | 2026-12-30 | The snow road, painted | The barrels have no end, the snow round the statue hovers, and behind a house's open door one sees something light: it should be black from both sides. After that, the next area | All three fixed, the doors in the whole Hold; the snow road counts as approved. The shelf is finished |
| 15 | 2026-12-30 | The shelf, painted | Some things hover with their feet above the ground; the carriers get stuck on the timber, for the way is too narrow; spruces look odd on the road, and some grow into the wall | Everything stands on the ground or hangs from brackets; cranes and scaffolds are off the road, and the carriers have a lane of their own. No spruces on the road, only down in the valley. Walkers in the Winding and on the snow road have new lanes too, and [stands.py](../craft/stands.py) finds both faults |
| 16 | 2026-12-30 | The shelf, painted | "Looks good", but ways to another place should be black tunnels, so that Link doesn't seem to walk into a wall. Perhaps, later, something in the way here that takes an item to get past, bombs maybe. Then the other parts of the road | The shelf is approved. Every way between places in the Hold is a tunnel now that gets darker until it's black ([tunnel.py](tunnel.py)); he walks out of the dark on the other side. The mile is painted. The barrier: see Later |
| 17 | 2026-12-30 | The mile, painted | Texture stretched above the hollow; its stalactites' roots show; the valley's steep wall is all triangles; the stream flows uphill; the bridge's left end hovers over the water; one sees into the end of the fallen tree | The valley's sides are a surface of their own that follows the edge, with rock's own bumps, instead of steep squares of the ground (`Valley` in [climb.py](climb.py)). The hollow's mouth is one piece of rock from inside the hole into the hillside, and the stalactites grow out of its lip. The water runs down. The brook passes square under the bridge, which stands on stone in both banks. The tree has a sawn end with rings and, at the other, the earth and roots it tore out |
| 18 | 2026-12-30 | The mile, painted | "Looks good, let's continue to the central column" | The mile is approved. The column's inside is painted |
| 19 | 2026-12-30 | The column's inside, painted | "Everything looks good, we can do the mines first, then join the mountains to the field" | The column is approved. The mines are sketched |
| 20 | 2026-12-31 | The mines, in grey | Where is this in the game? It shouldn't be a dungeon: "just a mine with some moving parts", perhaps with a quest to finish or an item to get. "I'd like to make this look real now" | It's behind the shut gate at the column's foot. No boss, no keys. Painted |
| 21 | 2026-12-31 | The mines, painted | "Looks pretty good", but the faces with their bars for brows are too cartoonish, everywhere: more demonic. Then: also try one like carved rock, misshapen like the statues of Pazuzu | Two faces were made: horned ([demon.py](demon.py)) and carved, lopsided ([idol.py](idol.py)) |
| 22 | 2026-12-31 | Both faces | The misshapen one on the crushers, the horned one everywhere else, doors and city too. The shrine's is too pale; its chest must open clear of the mouth. The big teeth must be rooted in the gums, the stone face's teeth look like stone | Done, and every place painted again. Teeth sit in gums that close round them. Then the mountain was joined to the field (H8) |
