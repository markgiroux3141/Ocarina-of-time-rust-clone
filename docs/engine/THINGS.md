# Things to place

Everything a project can place, as `kit things` prints it (written by the test
`crates/apps/kit_app/tests/things_page.rs`; change the kit, not this page). How they're written in a place's file is
in [PROJECT-FORMAT.md](PROJECT-FORMAT.md).

## switches/floor

- `switches/floor`: a switch in the floor that Link steps on

Its fact `on`: it's on.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `works` | `"once"`, `"toggle"`, `"held"` | `"once"` | Once: it stays on; toggle: each step turns it on or off; held: on while something stands on it |
| `lasts` | a number from 0.5 to 600 | none | Seconds until it goes off by itself, ticking (with "works": "once") |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's worked |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## switches/rusty

- `switches/rusty`: a rusty switch in the floor that the hammer works

Its fact `on`: it's on.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `lasts` | a number from 0.5 to 600 | none | Seconds until it goes off by itself, ticking (with "works": "once") |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's worked |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## switches/eye

- `switches/eye`: an eye that an arrow or a seed closes

Its fact `on`: it's on.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `works` | `"once"`, `"toggle"` | `"once"` | Once: it stays on; toggle: each time turns it on or off |
| `lasts` | a number from 0.5 to 600 | none | Seconds until it goes off by itself, ticking (with "works": "once") |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's worked |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## switches/crystal

- `switches/crystal`: a crystal that any blow works

Its fact `on`: it's on.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `works` | `"once"`, `"toggle"` | `"once"` | Once: it stays on; toggle: each time turns it on or off |
| `target` | `true` or `false` | `false` | Link can target it |
| `lasts` | a number from 0.5 to 600 | none | Seconds until it goes off by itself, ticking (with "works": "once") |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's worked |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Gates

- `gates/bars_small`: bars that rise 100
- `gates/bars_large`: bars that rise 140
- `gates/great`: a fortress's great gate, which rises 200
- `gates/fence_slanted`: a metal fence with a slanted side, which slides 120 to its left
- `gates/fence`: a metal fence, which slides 150 to its right
- `gates/fence_tall`: another metal fence, which slides 150 to its right

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `opens_when` | a condition | needed | It's open while this holds, such as "switch.on" |
| `camera` | `true` or `false` | `true` | The camera looks at it as it opens |

## gates/slab

- `gates/slab`: a stone slab, which falls 140 out of nowhere: a boss's, to shut the way in behind Link

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `opens_when` | a condition | needed | It's open while this holds, such as "switch.on" |
| `camera` | `true` or `false` | `true` | The camera looks at it as it opens |
| `quiet_when` | a condition | none | It lands without a sound or a shake if this holds, such as "gohma.met" |

## Chests

- `chests/small`: a small chest
- `chests/big`: a big chest
- `chests/boss`: the ornate chest a boss's key is in

Its fact `opened`: Link has opened it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `holds` | an item | needed | What Link finds in it |
| `appears_when` | a condition | none | It isn't there until this holds |
| `appears` | `"rising"`, `"falling"` | `"rising"` | How it comes, with "appears_when": rising out of the ground with a light, or falling from where it's placed |
| `lens` | `true` or `false` | `false` | Only the Lens of Truth shows it until it's opened |
| `secret` | `true` or `false` | `false` | The Stone of Agony feels it while it isn't there yet |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Doors

- `doors/plain`: a wooden door with a handle, as in houses and dungeons
- `doors/field`: a wooden door with a handle, as on the houses outside
- `doors/fire`: the Fire Temple's iron door with a handle
- `doors/water`: the Water Temple's door with a handle
- `doors/shadow`: the Shadow Temple's iron door with a handle

Its fact `unlocked`: Link has opened its lock.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `leads_to` | a place, or `place.spawn` | nowhere | The place behind it: a place, or place.spawn (left out: only its other side, or where the original's ground behind it leads) |
| `needs_key` | `true` or `false` | `false` | It's chained until Link opens it with a small key |
| `opens_when` | a condition | none | It opens only while this holds |
| `says` | words | nothing | What Link reads while it doesn't open (one that says something and has no "opens_when" never opens) |
| `double` | `true` or `false` | `false` | Two doors side by side, their middle on its spot |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Sliding_doors

- `sliding_doors/plain`: a stone door that slides up, as in the Forest Temple
- `sliding_doors/deku_tree`: the Deku Tree's sliding door
- `sliding_doors/cavern`: Dodongo's Cavern's sliding door
- `sliding_doors/belly`: the living door in Jabu-Jabu's Belly
- `sliding_doors/ice`: the Ice Cavern's sliding door
- `sliding_doors/fire`: the Fire Temple's sliding door
- `sliding_doors/water`: the Water Temple's sliding door
- `sliding_doors/shadow`: the Shadow Temple's sliding door
- `sliding_doors/spirit`: the Spirit Temple's sliding door
- `sliding_doors/tomb`: the sliding door of the royal family's tomb
- `sliding_doors/training`: the Gerudo Training Ground's sliding door
- `sliding_doors/castle`: Ganon's Castle's sliding door
- `sliding_doors/tower`: Ganon's Tower's sliding door

Its fact `unlocked`: Link has opened its lock.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `opens_when` | a condition | none | Seen from the front it's barred until this holds, and again when it stops (left out: never barred) |
| `opens_behind_when` | a condition | none | The same seen from behind |
| `needs_key` | `true` or `false` | `false` | It's chained until Link opens it with a small key |
| `one_way` | `true` or `false` | `false` | It only opens from behind |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## sliding_doors/boss

- `sliding_doors/boss`: the great door before a boss: chained until Link opens it with the boss key, and only from its front

Its fact `unlocked`: Link has opened its lock.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `sign` | `"eye"`, `"fire"`, `"water"`, `"shadow"`, `"ganon"`, `"forest"`, `"spirit"` | `"eye"` | Whose sign is on it |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## passages/open

- `passages/open`: an opening between two rooms with nothing to see in it

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `width` | a number from 20 to 4000 | 400 | How wide it is, across the way through |

## passages/dark

- `passages/dark`: an opening between two rooms, black until Link comes near

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `close` | `true` or `false` | `false` | It clears only when he's twice as near, for a small room |

## passages/blackout

- `passages/blackout`: an opening between two rooms where the screen goes dark as Link goes through

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `width` | a number from 20 to 4000 | 400 | How wide it is, across the way through |
| `works_when` | a condition | none | It works only while this holds (left out: always) |

## Passages

- `passages/shaft`: a hole down to another room, with nothing to see in it
- `passages/shaft_dark`: a hole down to another room, where the screen goes dark
- `passages/pit`: a wide pit down to another room, where the screen goes dark from far off and Link is drawn to its middle

## Torches

- `torches/golden`: a torch on a golden stand
- `torches/timed`: a torch on a low stand, as the ones that burn for a while
- `torches/wooden`: a wooden torch

Its fact `lit`: it's burning.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `lit` | `true` or `false` | `false` | It always burns |
| `by_fire` | `true` or `false` | `true` | Fire lights it: a burning Deku Stick, a fire arrow, Din's Fire |
| `lasts` | a number from 1 to 600 | none | Seconds until it goes out by itself, lit by fire |
| `lit_when` | a condition | none | It burns while this holds, however it was lit. Torches that name each other stay lit once they all burn |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's lit |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## webs/floor

- `webs/floor`: a web across a hole in the floor: it bounces, burns, and breaks under a long fall

Its fact `gone`: it's burnt or broken.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `breaks_from` | a number from 50 to 5000 | 750 | How far Link has to fall onto its middle to go through it |
| `burns_when` | a condition | none | It catches fire by itself once this holds |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## webs/wall

- `webs/wall`: a web across a doorway, which only fire takes away

Its fact `gone`: it's burnt or broken.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `burns_when` | a condition | none | It catches fire by itself once this holds |
| `camera` | `true` or `false` | `true` | The camera shows it catching fire from a Deku Stick |
| `leans` | a number from -180 to 180 | 0 | How far its top leans forward, in degrees |
| `rolls` | a number from -180 to 180 | 0 | How far it's rolled over, against the clock seen from its front, in degrees |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## platforms/floating

- `platforms/floating`: a platform that floats to and fro on the water it's placed in

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `slides` | a number from 0 to 5000 | 165 | How far it goes each way, along its facing |
| `every` | a number from 1 to 600 | 12.8 | Seconds there and back |

## platforms/rising

- `platforms/rising`: three platforms in a row that come up out of nowhere

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `rises_when` | a condition | needed | They're up while this holds, such as "switch.on" |
| `by` | a number from 10 to 5000 | 120 | How far they come up |
| `camera` | `true` or `false` | `true` | The camera shows them coming up |

## water/sinking

- `water/sinking`: a sheet of water that sinks and comes back, and with it the place's water it lies in

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `sinks_when` | a condition | needed | It's low while this holds, such as "switch.on" |
| `by` | a number from 1 to 5000 | 47 | How far it sinks |

## Platforms

- `platforms/collapsing`: a square platform that falls to pieces under Link
- `platforms/collapsing_small`: the same, half as wide

Its fact `broken`: it has fallen.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `holds` | a number from 0 to 60 | 0 | Seconds Link can stand on it before it goes |
| `shakes` | `true` or `false` | `true` | It shakes for a second before it falls |
| `leans` | a number from -180 to 180 | 0 | How far its top leans forward, in degrees |
| `rolls` | a number from -180 to 180 | 0 | How far it's rolled over, against the clock seen from its front, in degrees |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Blocks

- `blocks/small`: a block to push and pull, 60 wide
- `blocks/medium`: a block to push and pull, 100 wide
- `blocks/large`: a block to push and pull, 120 wide, for whoever has the Goron's Bracelet
- `blocks/huge`: a block to push and pull, 200 wide, for whoever has the Silver Gauntlets

Its fact `settled`: it holds a switch down for good, or stays down where it fell.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `color` | a colour | `"#e8d2b0"` | The colour of its stone |
| `stays_on_switch` | `true` or `false` | `false` | Once it holds down a switch (with "works": "held"), it can't be moved off it, and it's still there when Link comes back |
| `stays_down` | `true` or `false` | `false` | Once it has been pushed off an edge and fallen, it can't be moved, and it's still down there when Link comes back |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Walls

- `walls/bombable`: a cracked wall, 160 by 160, that a bomb or the hammer breaks
- `walls/bombable_floor`: a cracked floor that a bomb or the hammer breaks

Its fact `broken`: it's been broken.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `chime` | `true` or `false` | `false` | The chime of a secret found as it breaks |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## traps/spiked_log

- `traps/spiked_log`: a log with spikes, 440 long, that spins where it is

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `hurts` | a number from 0 to 15 | 0.25 | How many hearts its attack costs Link, in quarters |

## ladders/falling

- `ladders/falling`: a ladder that hangs out of reach until a seed from the Slingshot brings it down

Its fact `down`: it's come down.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `falls` | a number from 10 to 2000 | 280 | How far it comes down |
| `falls_when` | a condition | none | It comes down once this holds, too |
| `camera` | `true` or `false` | `true` | The camera shows it coming down |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Pots

- `pots/dungeon`: a dungeon's pot
- `pots/clay`: a pot as outside and in houses

Its fact `taken`: Link has taken what it held, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `holds` | something to drop | nothing | What's in it |
| `once` | `true` or `false` | `false` | It's there only until Link has taken it (keys, heart pieces and heart containers always are) |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## plants/bush

- `plants/bush`: a bush to cut or pull up, gone until Link comes again

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `bugs` | `true` or `false` | `false` | Bugs hide in it, and three come out when it's cut |

## plants/grass

- `plants/grass`: tall grass to cut or pull up

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `grows_back` | `true` or `false` | `true` | It's back a few seconds after it was cut; no: a stump stays |
| `bugs` | `true` or `false` | `false` | Bugs hide in it, and three come out when it's cut |

## Plants

- `plants/flower`: a flower
- `rocks/still`: a small rock that only lies there
- `plants/still_bush`: a bush that only stands there

## Plants

- `plants/bush_ring`: nine bushes, one in the middle of the others
- `plants/bush_patch`: twelve bushes scattered about
- `rocks/ring`: a ring of eight small rocks

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |

## rocks/small

- `rocks/small`: a small rock to lift and throw, or to break

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `bugs` | `true` or `false` | `false` | Bugs are under it, and three come out when it's lifted |
| `floats` | `true` or `false` | `false` | It stays as high as it's placed, rather than on the ground below |

## rocks/silver

- `rocks/silver`: a boulder an adult lifts with the silver gauntlets

Its fact `thrown`: Link has thrown it away.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `bugs` | `true` or `false` | `false` | Bugs are under it, and three come out when it's lifted |
| `floats` | `true` or `false` | `false` | It stays as high as it's placed, rather than on the ground below |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Signs

- `signs/post`: a board on a post, which can't be cut
- `signs/arrow`: a signpost that points the way, read from either side

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `says` | words on wood | needed | What's written on it |

## Plants

- `plants/tuft`: a tuft of grass that only stands there
- `plants/stump`: a tree's stump

## signs/square

- `signs/square`: a square sign on a post

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `says` | words on wood | needed | What's written on it |

## pickups/one

- `pickups/one`: a rupee, a heart or anything else that lies there to be picked up

Its fact `taken`: Link has taken it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `is` | something to drop | needed | What it is |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Pickups

- `pickups/rupee_tower`: five blue rupees one above the other
- `pickups/rupee_row`: five green rupees in a row, the way it faces
- `pickups/rupee_ring`: six green rupees round a red one

## spots/walked_to

- `spots/walked_to`: a spot that can't be seen, found as Link comes to it

Its fact `found`: Link has found it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What's found there (left out: nothing, it only counts as found) |
| `how_many` | a number from 1 to 20 | 1 | How many of it |
| `rolling` | `true` or `false` | `false` | Only when he rolls through it |
| `within` | a number from 10 to 5000 | 50 | How close he has to come |
| `height` | a number from 5 to 5000 | 30 | How far above or below it still counts |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## spots/struck

- `spots/struck`: a spot that can't be seen, found as it's struck

Its fact `found`: Link has found it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What's found there (left out: nothing, it only counts as found) |
| `how_many` | a number from 1 to 20 | 1 | How many of it |
| `by` | `"sword"`, `"arrow"`, `"hammer"`, `"explosion"`, `"slingshot"`, `"boomerang"`, `"hookshot"` | `"sword"` | What it takes (the sword: a stick too) |
| `across` | a number from 5 to 1000 | 40 | How wide it is |
| `height` | a number from 5 to 1000 | 30 | How high it is |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## spots/trail

- `spots/trail`: points that can't be seen, found once Link has been to all of them

Its fact `found`: Link has found it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What's found there (left out: nothing, it only counts as found) |
| `how_many` | a number from 1 to 20 | 1 | How many of it |
| `points` | one of the place's paths | needed | The path whose points they are |
| `in_order` | `true` or `false` | `false` | Only one after the other: a wrong one, and it's over until he comes again |
| `time` | a number from 1 to 600 | 4 | The seconds he has from each to the next |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## spots/to_read

- `spots/to_read`: a spot that can't be seen with something to read, from in front

Its fact `read`: Link has read it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `says` | words | needed | The words |
| `by_itself` | `true` or `false` | `false` | The words come up as Link comes near, from any side; no: he has to ask |
| `within` | a number from 10 to 1000 | 40 | How close he has to be |
| `noticed_from` | a number from 70 to 1000 | 350 | How far off Navi notices it: 70, 100, 170, 280, 350, 700 or 1000, whichever is nearest |
| `once` | `true` or `false` | `false` | It's only read once |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## spots/to_target

- `spots/to_target`: a spot that can't be seen that Navi flies to and Link can target

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `noticed_from` | a number from 70 to 1000 | 350 | How far off Navi notices it: 70, 100, 170, 280, 350, 700 or 1000, whichever is nearest |

## spots/navi_calls

- `spots/navi_calls`: a spot that can't be seen where Navi says something, once

Its fact `said`: Navi has said it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `says` | words | needed | Navi's words |
| `within` | a number from 4 to 5000 | 40 | How near Link has to be |
| `height` | a number from 4 to 5000 | 40 | How far above it he can be |
| `square` | `true` or `false` | `false` | It's square, twice "within" across; no: it's round |
| `hint` | `true` or `false` | `false` | She only calls, and says it when Link asks with C-Up; no: she speaks at once |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## spots/to_ask_navi

- `spots/to_ask_navi`: a spot that can't be seen that Navi flies to, for Link to ask her about with C-Up

Its fact `said`: Navi has said it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `says` | words | needed | Navi's words |
| `noticed_from` | a number from 70 to 1000 | 350 | How far off Navi notices it: 70, 100, 170, 280, 350, 700 or 1000, whichever is nearest |
| `again` | `true` or `false` | `false` | It can be asked again and again |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## stones/gossip

- `stones/gossip`: a stone with one eye that talks to the Mask of Truth and gives a fairy for a song

Its fact `gave_a_fairy`: it has given Link a fairy for a song.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `hint` | words | nothing | What it tells whoever wears the Mask of Truth (left out: no more than it tells anybody) |
| `says` | words | nothing | What it tells anybody (left out: "This statue's one-eyed gaze pierces into your mind...") |
| `remembered` | `true` or `false` | `false` | It gives a fairy only once for good; no: once each time Link comes |

## traps/boulder

- `traps/boulder`: a boulder that rolls along a path and knocks Link down

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `rolls` | one of the place's paths | needed | The path, which it starts at the first point of |
| `at_the_end` | `"starts_again"`, `"breaks"`, `"turns_back"` | `"starts_again"` | At the path's last point: it's at the first again (a path that ends where it starts is a round); the same, breaking; or it goes back the way it came |
| `speed` | a number from 1 to 40 | 10 | How fast it rolls |
| `climbs` | `true` or `false` | `false` | It keeps to the path's heights, straight up and down too; no: it rolls over the ground |
| `relentless` | `true` or `false` | `false` | It can knock Link down again at once; no: it lets him be for a while |

## sounds/here

- `sounds/here`: a sound that comes from where it stands

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `what` | `"waterfall"`, `"large_waterfall"`, `"fountain"`, `"dripping"`, `"bubbles"`, `"torch"`, `"crowd"`, `"cow"`, `"lava"`, `"lava_middling"`, `"lava_large"` | `"waterfall"` | What's heard |

## sounds/river

- `sounds/river`: a river's sound, from wherever on its path is nearest to Link

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `along` | one of the place's paths | needed | The path the river takes |
| `pitch` | `"middling"`, `"low"`, `"high"` | `"middling"` | How high it sounds where the water has no current |

## sounds/everywhere

- `sounds/everywhere`: a sound that comes from everywhere

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `what` | `"sandstorm"`, `"hum"`, `"deep_hum"`, `"rumbling"` | `"sandstorm"` | What's heard |

## sounds/quieter_music

- `sounds/quieter_music`: the place's music is quieter while it's there

## sounds/music_nearby

- `sounds/music_nearby`: music that takes over from the place's the nearer Link comes

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `plays` | `"sarias_song"`, `"great_fairy"` | `"sarias_song"` | Which |

## Sounds

- `sounds/melody`: Saria's melody, clearer the nearer Link comes
- `air/fairies`: lights that drift in the air all over the place, and gather round Link when he stands still

## exits/box

- `exits/box`: a way out: walking into the box leads to another place

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `to` | a place, or `place.spawn` | needed | Where it leads: a place, or place.spawn |
| `size` | `[width, height, depth]` | `[200, 200, 100]` | How wide, high and deep the box is, standing on its spot |

## exits/blue_warp

- `exits/blue_warp`: the blue light a beaten boss leaves: Link steps into it, floats up, and comes down in another place. A boss leaves one of its own: this is one for anywhere else, "when" something has happened

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `leads_to` | a place, or `place.spawn` | needed | Where it takes him: a place, or place.spawn |
| `gives` | `"nothing"`, `"kokiris_emerald"`, `"gorons_ruby"`, `"zoras_sapphire"`, `"forest_medallion"`, `"fire_medallion"`, `"water_medallion"`, `"spirit_medallion"`, `"shadow_medallion"`, `"light_medallion"` | `"nothing"` | What Link has by it: a spiritual stone or a medallion |

## people/dampe

- `people/dampe`: Dampé the gravekeeper, with his shovel

Its fact `talked`: Link has answered him, or heard him out.

Its fact `found`: his last dig found something.

Its fact `treasure_taken`: he has dug up his treasure.

Told to `dig`: he digs where he stands, and finds something if there's a ground/dig_spot.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `walks` | one of the place's paths | none | The path he walks round, resting now and then (left out: he stays where he is) |
| `talks` | a conversation | nothing | What he says |
| `treasure` | something to drop | nothing | What he digs up once, in place of the first purple rupee |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## people/kokiri_boy

- `people/kokiri_boy`: a boy of the Kokiri

Its fact `talked`: Link has heard them out.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `talks` | a conversation | nothing | What they say |
| `pose` | `"idle"`, `"blocking_the_way"`, `"fists_together"`, `"kneeling"`, `"arms_held_out"`, `"lifting_rock"`, `"reclining"`, `"reclining_sitting_up"`, `"punching"`, `"hand_on_chest"`, `"hands_on_hips"`, `"sitting"`, `"sitting_arms_and_legs_crossed"`, `"apprehensive"`, `"leaning_on_arms"`, `"reclining_leaning_back"`, `"cutting_grass"`, `"backflips"`, `"leaning_forward"`, `"right_arm_up"`, `"arms_behind_back"`, `"standing"`, `"sitting_legs_crossed"`, `"sitting_arms_up"`, `"sitting_head_on_hand"`, `"sitting_digging"` | `"idle"` | What they do; lifting_rock, cutting_grass, punching and backflips they leave off to talk |
| `turns` | `"head"`, `"when_talking"`, `"always"` | `"head"` | Head: they look at a Link in front of them, who can talk to them from there; when_talking: he can from any side, and they turn round to him; always: they turn to him wherever he goes. The poses they leave off to talk have ways of their own |
| `looks_from` | a number from -100 to 100 | 0 | How much higher than standing their head is as they look at Link; lower for one who sits, as -30 |
| `tunic` | a colour | `"#008246"` | Their tunic's colour |
| `boots` | a colour | `"#6eaa14"` | Their boots' colour |
| `fairy` | `true` or `false` | `true` | Their fairy is with them |
| `falls` | `true` or `false` | `true` | They come down to the floor; no: they stay at the height they're placed at, as on a chair |
| `up_high` | `true` or `false` | `false` | They're up on something: Link can target them from further away |
| `seen_within` | a number from 0 to 5000 | 0 | They fade away when Link is further than this; 0: they never do |
| `guards` | `true` or `false` | `false` | They keep between Link and what's behind them, 80 from their spot |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## People

- `people/kokiri_girl`: a girl of the Kokiri
- `people/fado`: Fado, the Kokiri girl with the buns

Its fact `talked`: Link has heard them out.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `talks` | a conversation | nothing | What they say |
| `pose` | `"idle"`, `"blocking_the_way"`, `"fists_together"`, `"kneeling"`, `"arms_held_out"`, `"lifting_rock"`, `"reclining"`, `"reclining_sitting_up"`, `"punching"`, `"hand_on_chest"`, `"hands_on_hips"`, `"sitting"`, `"sitting_arms_and_legs_crossed"`, `"apprehensive"`, `"leaning_on_arms"`, `"reclining_leaning_back"`, `"cutting_grass"`, `"backflips"`, `"leaning_forward"`, `"right_arm_up"`, `"arms_behind_back"`, `"standing"`, `"sitting_legs_crossed"`, `"sitting_arms_up"`, `"sitting_head_on_hand"`, `"sitting_digging"` | `"idle"` | What they do; lifting_rock, cutting_grass, punching and backflips they leave off to talk |
| `turns` | `"head"`, `"when_talking"`, `"always"` | `"head"` | Head: they look at a Link in front of them, who can talk to them from there; when_talking: he can from any side, and they turn round to him; always: they turn to him wherever he goes. The poses they leave off to talk have ways of their own |
| `looks_from` | a number from -100 to 100 | 0 | How much higher than standing their head is as they look at Link; lower for one who sits, as -30 |
| `tunic` | a colour | `"#46be3c"` | Their tunic's colour |
| `boots` | a colour | `"#641e00"` | Their boots' colour |
| `fairy` | `true` or `false` | `true` | Their fairy is with them |
| `falls` | `true` or `false` | `true` | They come down to the floor; no: they stay at the height they're placed at, as on a chair |
| `up_high` | `true` or `false` | `false` | They're up on something: Link can target them from further away |
| `seen_within` | a number from 0 to 5000 | 0 | They fade away when Link is further than this; 0: they never do |
| `guards` | `true` or `false` | `false` | They keep between Link and what's behind them, 80 from their spot |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## people/mido

- `people/mido`: Mido, the boss of the Kokiri

Its fact `talked`: Link has heard him out.

Its fact `heard`: Link has played him the song.

Its fact `stepped_aside`: he's let Link by.

Its fact `gone`: he's left.

Told to `step_aside`: he lets Link by: he walks off along his path and stands at its end.

Told to `leave`: he walks off along his path and is gone, what he said staying up until then.

Gestures for its lines: `halt`, his arm up: stop there; `wonder`, from that to a hand at his chin; `get_annoyed`, from that to his hands on his hips; `halt_again`, from that to his arm up; `scold`, his hands on his hips at once; `start`, a start, then his hands on his hips.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `talks` | a conversation | nothing | What he says |
| `guards` | `true` or `false` | `false` | He keeps between Link and what's behind him, 60 from his spot, until he steps aside |
| `walks` | one of the place's paths | none | The path he walks off along, and stands at the end of |
| `hears` | `"nothing"`, `"minuet_of_forest"`, `"bolero_of_fire"`, `"serenade_of_water"`, `"requiem_of_spirit"`, `"nocturne_of_shadow"`, `"prelude_of_light"`, `"sarias_song"`, `"eponas_song"`, `"zeldas_lullaby"`, `"suns_song"`, `"song_of_time"`, `"song_of_storms"` | `"nothing"` | The song Link can play him |
| `seen_within` | a number from 0 to 5000 | 0 | He fades away when Link is further than this; 0: he never does |
| `fairy` | `true` or `false` | `true` | His fairy is with him |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## people/saria

- `people/saria`: Saria

Its fact `talked`: Link has heard her out.

Gestures for its lines: `hand_out`, her right hand held out to Link; `hands_to_face`, her hands to her face, and down; `hands_from_behind`, her hands out from behind her back, if that's where they are; `startled`, the same, with her mouth open in surprise; `hands_on_hips`, her hands on her hips; `hands_off_hips`, from that to her sides; `hand_to_chest`, her hand to her chest; `smile`, her mouth open in a smile; `frown`, her mouth in a frown; `gasp`, her mouth open in surprise; `close_mouth`, her mouth as it is.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `talks` | a conversation | nothing | What she says |
| `turns` | `"always"`, `"now_and_then"` | `"always"` | Always: she turns to Link wherever he goes; now_and_then: she looks at him, and round to him, as she likes |
| `plays` | `true` or `false` | `false` | She plays the ocarina, and stops to talk to a Link in front of her; she stays at the height she's placed at, as on a stump |
| `hands_behind_back` | a condition | none | She stands with her hands behind her back while this holds |
| `seen_within` | a number from 0 to 5000 | 0 | She fades away when Link is further than this; 0: she never does |
| `fairy` | `true` or `false` | `true` | Her fairy is with her |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## people/kokiri_shopkeeper

- `people/kokiri_shopkeeper`: the Kokiri shopkeeper behind their shelves, who sells what they're told to

Its fact `talked`: Link has heard them out.

Its facts `sold_1` to `sold_8`: how many of what's in this spot on the shelves Link has bought.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `sells` | what's sold, spot by spot | empty shelves | What's on the shelves: the upper row from left to right, then the lower; null leaves a spot empty |
| `welcome` | words | nothing | What they say as Link comes to them; left out, the original's welcome |
| `talks` | a conversation | nothing | What they say once he chooses to talk to the owner |
| `counter` | `"wooden"`, `"mossy_stone"`, `"grey_stone"` | `"wooden"` | The shelves |
| `fairy` | `true` or `false` | `true` | Their fairy is with them |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## People

- `people/potion_shopkeeper`: the potion shops' keeper behind their shelves
- `people/bombchu_shopkeeper`: the Bombchu shop's keeper behind their shelves
- `people/bazaar_shopkeeper`: the bazaar's keeper behind their shelves

Its fact `talked`: Link has heard them out.

Its facts `sold_1` to `sold_8`: how many of what's in this spot on the shelves Link has bought.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `sells` | what's sold, spot by spot | empty shelves | What's on the shelves: the upper row from left to right, then the lower; null leaves a spot empty |
| `welcome` | words | nothing | What they say as Link comes to them; left out, the original's welcome |
| `talks` | a conversation | nothing | What they say once he chooses to talk to the owner |
| `counter` | `"wooden"`, `"mossy_stone"`, `"grey_stone"` | `"wooden"` | The shelves |
| `fairy` | `true` or `false` | `false` | A fairy is with them |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## people/zora_shopkeeper

- `people/zora_shopkeeper`: a Zora shopkeeper behind their shelves

Its fact `talked`: Link has heard them out.

Its facts `sold_1` to `sold_8`: how many of what's in this spot on the shelves Link has bought.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `sells` | what's sold, spot by spot | empty shelves | What's on the shelves: the upper row from left to right, then the lower; null leaves a spot empty |
| `welcome` | words | nothing | What they say as Link comes to them; left out, the original's welcome |
| `talks` | a conversation | nothing | What they say once he chooses to talk to the owner |
| `counter` | `"grey_stone"`, `"mossy_stone"`, `"wooden"` | `"grey_stone"` | The shelves |
| `fairy` | `true` or `false` | `false` | A fairy is with them |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## people/goron_shopkeeper

- `people/goron_shopkeeper`: a Goron shopkeeper behind their shelves

Its fact `talked`: Link has heard them out.

Its facts `sold_1` to `sold_8`: how many of what's in this spot on the shelves Link has bought.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `sells` | what's sold, spot by spot | empty shelves | What's on the shelves: the upper row from left to right, then the lower; null leaves a spot empty |
| `welcome` | words | nothing | What they say as Link comes to them; left out, the original's welcome |
| `talks` | a conversation | nothing | What they say once he chooses to talk to the owner |
| `counter` | `"mossy_stone"`, `"grey_stone"`, `"wooden"` | `"mossy_stone"` | The shelves |
| `fairy` | `true` or `false` | `false` | A fairy is with them |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## people/mask_shopkeeper

- `people/mask_shopkeeper`: the Happy Mask Salesman, behind his shelves, who sells like any other

Its fact `talked`: Link has heard them out.

Its facts `sold_1` to `sold_8`: how many of what's in this spot on the shelves Link has bought.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `sells` | what's sold, spot by spot | empty shelves | What's on the shelves: the upper row from left to right, then the lower; null leaves a spot empty |
| `welcome` | words | nothing | What they say as Link comes to them; left out, the original's welcome |
| `talks` | a conversation | nothing | What they say once he chooses to talk to the owner |
| `counter` | `"wooden"`, `"mossy_stone"`, `"grey_stone"` | `"wooden"` | The shelves |
| `fairy` | `true` or `false` | `false` | A fairy is with them |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## animals/cow

- `animals/cow`: a cow, which gives milk to whoever plays it Epona's Song and has an empty bottle

Its fact `milked`: it's given Link milk.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `likes_song` | words | nothing | What it says of the song (left out, as in the original; so with the other two) |
| `offers` | words | nothing | What it says before it gives its milk |
| `no_bottle` | words | nothing | What it says to a Link without an empty bottle |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## ground/dig_spot

- `ground/dig_spot`: a spot where somebody who digs finds something (it can't be seen)

## ground/bug_soil

- `ground/bug_soil`: soil that bugs let out of a bottle within 80 of it dig into: something else can come then, a Gold Skulltula out of the ground, say. There's nothing to see of it

Its fact `fed`: Link's bugs have dug into it since he came.

## Enemies

- `enemies/keese`: a Keese: a bat that flies about and swoops at Link (it catches fire at a lit torch)
- `enemies/fire_keese`: a burning Keese, until it bites
- `enemies/ice_keese`: a Keese that freezes Link

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `perches` | `true` or `false` | `false` | It hangs where it's placed until Link comes near, and goes back there (a burning one once its fire is out) |
| `hidden` | `true` or `false` | `false` | It's seen only with the Lens of Truth |
| `health` | a number from 1 to 250 | 1 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## enemies/deku_baba

- `enemies/deku_baba`: a Deku Baba: a plant that rises out of its leaves and bites (Deku Nuts, or a Deku Stick if it's cut while it lies stretched out)

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `health` | a number from 1 to 250 | 2 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind, in place of what the original's does |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## enemies/big_deku_baba

- `enemies/big_deku_baba`: a Deku Baba two and a half times the size, with more Deku Nuts

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `health` | a number from 1 to 250 | 4 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind, in place of what the original's does |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## enemies/mad_scrub

- `enemies/mad_scrub`: a Mad Scrub: it spits nuts from its leaves, and runs once a hit has it out of them

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `nuts` | a number from 1 to 50 | 1 | How many nuts it spits before it hides |
| `health` | a number from 1 to 250 | 1 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## enemies/deku_scrub

- `enemies/deku_scrub`: a Deku Scrub: only its own nut, bounced back at it, beats it; then it runs, and tells Link something if he catches it

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `says` | words | nothing | What it says when Link catches it; without words it only runs, and comes back |
| `order` | a number from 0 to 50 | 0 | For a puzzle: its turn among the scrubs of its room that have one, which have to be knocked out in that order (the last one runs and talks, and they're all beaten); 0: it's on its own |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind, in place of a recovery heart |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## Enemies

- `enemies/skulltula`: a Skulltula: a big spider on a thread that drops when Link is below it; only its back is soft
- `enemies/big_skulltula`: a Skulltula nearly half as big again

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `hidden` | `true` or `false` | `false` | It's seen only with the Lens of Truth |
| `health` | a number from 1 to 250 | 2 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## enemies/skullwalltula

- `enemies/skullwalltula`: a Skullwalltula: a spider on the wall behind it, which goes for Link when he climbs near it

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `health` | a number from 1 to 250 | 1 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## skulltulas/gold

- `skulltulas/gold`: a Gold Skulltula, on the wall behind it or the ground: it leaves a token, and is gone once Link has that

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has its token.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `comes` | `"by_day_too"`, `"at_night"`, `"out_of_the_ground"`, `"jumping_out"` | `"by_day_too"` | Whether it's always there, or only out at night; or how it comes once its `when` holds: out of the ground with some dust, or jumping out at once |
| `health` | a number from 1 to 250 | 2 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 1 | How many hearts its attack costs Link, in quarters |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## enemies/gohma_egg

- `enemies/gohma_egg`: a Gohma Egg: when Link comes near it falls and hatches, and the larva goes for him

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `hangs` | `true` or `false` | `false` | It hangs from the ceiling where it's placed; no: it lies there |
| `health` | a number from 1 to 250 | 2 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## enemies/octorok

- `enemies/octorok`: an Octorok: it hides under water, and comes up to spit rocks at Link. Out of water it's gone at once

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `rocks` | a number from 1 to 50 | 1 | How many rocks it spits in a row |
| `health` | a number from 1 to 250 | 1 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## enemies/lizalfos

- `enemies/lizalfos`: a Lizalfos: a big lizard with a sword, that goes for Link wherever he is in its room, circles him and dodges arrows

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `drops_in` | `true` or `false` | `false` | It isn't there until Link comes near, then falls in from above |
| `takes_turns` | `true` or `false` | `false` | Of those in its room that do, only one fights; the others keep away from Link, and can't be hit, until it has had enough or is beaten |
| `health` | a number from 1 to 250 | 6 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## enemies/dinolfos

- `enemies/dinolfos`: a Dinolfos: a tougher and faster Lizalfos, that leaps back or at Link when he swings his sword

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `drops_in` | `true` or `false` | `false` | It isn't there until Link comes near, then falls in from above |
| `takes_turns` | `true` or `false` | `false` | Of those in its room that do, only one fights; the others keep away from Link, and can't be hit, until it has had enough or is beaten |
| `health` | a number from 1 to 250 | 12 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## bosses/gohma

- `bosses/gohma`: Queen Gohma: put her in the middle of the floor she fights on. She hangs from the ceiling over it until Link comes, and leaves a heart container and a blue warp

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

Its fact `met`: Link has fought her, or begun to: she isn't introduced again.

Its fact `awake`: she knows Link is there, this time: a gate behind him can shut by it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `hangs` | a number from 150 to 2000 | 320 | How high above the floor she hangs: a little less than the ceiling |
| `meets_at` | one of the place's spawns | none | One of the place's spawns, just inside the way in: Link is stopped as he gets there, and stands there looking the way it faces as she comes down (left out: wherever he is once he's 500 from the middle) |
| `health` | a number from 1 to 120 | 10 | How much she takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What she leaves behind, in place of a heart container (left out: that) |
| `leads_to` | a place, or `place.spawn` | nowhere | Where the blue warp she leaves takes Link: a place, or place.spawn (left out: she leaves none) |
| `gives` | `"nothing"`, `"kokiris_emerald"`, `"gorons_ruby"`, `"zoras_sapphire"`, `"forest_medallion"`, `"fire_medallion"`, `"water_medallion"`, `"spirit_medallion"`, `"shadow_medallion"`, `"light_medallion"` | `"nothing"` | What Link has by it: a spiritual stone or a medallion |
| `light` | a number from 0 to 30 | none | Which of the place's lights she's fought by, counted from 0: 4 with the light of deku_tree_boss (left out: the light stays as it is) |
| `light_as_it_shuts` | a number from 0 to 30 | none | The light from when she's first met until she looks at him: 3 with the light of deku_tree_boss (left out: the light stays as it is) |
| `remembered` | `true` or `false` | `true` | She stays beaten for good; no: she's back when Link comes again |

## bosses/heart_container

- `bosses/heart_container`: the heart container a boss leaves. `bosses/gohma` leaves one of her own: this is one for a boss of yours, "when" it's beaten

Its fact `taken`: Link has taken what it left behind, if that's there only once.

## enemies/withered_deku_baba

- `enemies/withered_deku_baba`: a withered Deku Baba: it springs up when Link comes near, and leaves a Deku Stick

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `grows_back` | `true` or `false` | `true` | It's back after a while where it stood |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind, in place of what the original's does |
| `remembered` | `true` or `false` | `false` | It stays beaten for good, and doesn't grow back |

## scripted/figure

- `scripted/figure`: someone or something that does what its script says

Its fact `on`: whatever its script means by it.

Its fact `count`: a number its script keeps.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `script` | a script | needed | What it does: a file in scripts |
| `model` | a model of the original's | nothing to see | How it looks: the file and the name of any model of the original's, or own/ and the name of one of the world's |
| `animation` | an animation of the original's | stands stiff | How it moves until its script says otherwise, if the model has bones |
| `scale` | a number from 0.0001 to 100 | 0.01 | How big the model is drawn: 0.01 for most, 0.1 for some of the large ones |
| `radius` | a number from 0 to 1000 | 20 | How wide its body is, which Link can't walk through; 0: it has none |
| `height` | a number from 0 to 1000 | 60 | How high its body is |
| `shadow` | a number from 0 to 500 | 20 | How big its round shadow is |
| `stands` | `true` or `false` | `true` | It falls to the ground and stops at walls; no: it stays in the air wherever it's put |
| `reach` | a number from 0 to 1000 | none | How near Link has to be to speak to it, for one behind a counter (left out: 50 from its body) |
| `path` | one of the place's paths | none | A path for the script, as me:path() |
| `values` | names and values of your own | none | For the script, as me.values, so that one script can do for many things |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## scripted/ground

- `scripted/ground`: something to stand on, a lift or a bridge, that does what its script says

Its fact `on`: whatever its script means by it.

Its fact `count`: a number its script keeps.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `script` | a script | needed | What it does: a file in scripts |
| `model` | a model of the original's | needed | How it looks: the file and the name of any model of the original's, or own/ and the name of one of the world's |
| `shape` | a shape of the original's | needed | What Link stands on and bumps into: the file and the name of the model's collision, or own/ and the name of one of the world's |
| `scale` | a number from 0.0001 to 100 | 0.1 | How big the two are: 0.1 for most, 1 for some |
| `path` | one of the place's paths | none | A path for the script, as me:path() |
| `values` | names and values of your own | none | For the script, as me.values, so that one script can do for many things |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## scripted/enemy

- `scripted/enemy`: an enemy of your own: it does what its script says, and can be beaten

Its fact `on`: whatever its script means by it.

Its fact `count`: a number its script keeps.

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `script` | a script | needed | What it does: a file in scripts |
| `model` | a model of the original's | nothing to see | How it looks: the file and the name of any model of the original's, or own/ and the name of one of the world's |
| `animation` | an animation of the original's | stands stiff | How it moves until its script says otherwise, if the model has bones |
| `scale` | a number from 0.0001 to 100 | 0.01 | How big the model is drawn: 0.01 for most, 0.1 for some of the large ones |
| `radius` | a number from 0 to 1000 | 20 | How wide its body is, which Link can't walk through; 0: it has none |
| `height` | a number from 0 to 1000 | 60 | How high its body is |
| `shadow` | a number from 0 to 500 | 20 | How big its round shadow is |
| `stands` | `true` or `false` | `true` | It falls to the ground and stops at walls; no: it stays in the air wherever it's put |
| `health` | a number from 1 to 250 | 4 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `touch` | a number from 0 to 15 | 0 | How many hearts only touching it costs Link, in quarters |
| `steady` | `true` or `false` | `false` | Blows don't push it back |
| `noticed_from` | a number from 70 to 1000 | 350 | How far off Navi notices it: 70, 100, 170, 280, 350, 700 or 1000, whichever is nearest |
| `drops` | something to drop, a mixture, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `path` | one of the place's paths | none | A path for the script, as me:path() |
| `values` | names and values of your own | none | For the script, as me.values, so that one script can do for many things |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## air/embers

- `air/embers`: glowing specks that rise in the air all round, as over a great fire

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `count` | a number from 0 to 600 | 200 | How many there are round whoever looks; a quarter of them can be seen at once |
| `color` | a colour | `"#ff5a14"` | Their colour |
| `reach` | a number from 0 to 32000 | 0 | How far from it they still rise, thinner towards the end; 0: all over the place |

## lights/lamp

- `lights/lamp`: light on Link, people, enemies and things near it, such as a candle's; the room stays as it is. At most some 30 in a place

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `color` | a colour | `"#ffc882"` | Its colour; darker is weaker |
| `reach` | a number from 1 to 3000 | 250 | How far it reaches, weaker towards the end |
| `flickers` | `true` or `false` | `true` | As a flame does; no: it's steady |

## air/snow

- `air/snow`: snow that falls all round

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `count` | a number from 0 to 600 | 240 | How many flakes there are round whoever looks; a quarter of them can be seen at once |
| `size` | `[width, height, depth]` | `[20000, 20000, 20000]` | How wide, high and deep the part of the place is in which it falls, standing on its spot |
| `wind` | a number from 0 to 30 | 3 | How far the wind carries it in an update, the way it faces |

## air/gusts

- `air/gusts`: wind that comes in gusts, and pushes Link the way it faces unless he stands behind something

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `size` | `[width, height, depth]` | `[400, 300, 400]` | How wide, high and deep the part of the place is over which it blows, standing on its spot and turned with it |
| `push` | a number from 0 to 12 | 3 | How far it pushes him in an update at its strongest: he runs about 6 himself |
| `lasts` | a number from 0.5 to 60 | 2 | For how many seconds it's strong |
| `rests` | a number from 0.5 to 60 | 4 | For how many seconds it's still in between |
| `snow` | `true` or `false` | `true` | Whether it carries snow, by which one sees it |

## air/storm

- `air/storm`: a storm over what's round it: colour drains from the picture as Link comes nearer, the sky turns, and it rains

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `reach` | a number from 0 to 30000 | 1000 | How near he has to be for all of it |
| `fades` | a number from 1 to 30000 | 1500 | How much further off it begins |
| `rain` | a number from 0 to 100 | 30 | How many drops: the original has 25 at Lake Hylia. 0: none |
| `thunder` | `true` or `false` | `true` | With lightning |
| `greys` | a number from 0 to 1 | 0.6 | How much of the colour goes: 1 is all |
| `tint` | a colour | `"#96a5be"` | What it goes to: darker is darker |

## What a chest can hold

`bombs_5`, `bombs_10`, `bombs_20`, `bombs_30`, `deku_nuts_5`, `deku_nuts_10`, `bombchus_5`, `bombchus_10`, `bombchus_20`, `deku_stick`, `deku_sticks_5`, `deku_sticks_10`, `arrows_5`, `arrows_10`, `arrows_30`, `deku_seeds_5`, `deku_seeds_30`, `magic_bean`, `bow`, `slingshot`, `boomerang`, `hookshot`, `longshot`, `lens_of_truth`, `hammer`, `fairy_ocarina`, `ocarina_of_time`, `fire_arrows`, `ice_arrows`, `light_arrows`, `dins_fire`, `farores_wind`, `nayrus_love`, `bottle`, `bottle_of_red_potion`, `bottle_of_green_potion`, `bottle_of_blue_potion`, `bottle_of_milk`, `bottle_with_letter`, `zeldas_letter`, `weird_egg`, `cucco`, `keaton_mask`, `skull_mask`, `spooky_mask`, `bunny_hood`, `goron_mask`, `zora_mask`, `gerudo_mask`, `mask_of_truth`, `pocket_egg`, `pocket_cucco`, `cojiro`, `odd_mushroom`, `odd_potion`, `poachers_saw`, `broken_gorons_sword`, `prescription`, `eyeball_frog`, `eye_drops`, `claim_check`, `kokiri_sword`, `giants_knife`, `biggorons_sword`, `deku_shield`, `hylian_shield`, `mirror_shield`, `goron_tunic`, `zora_tunic`, `iron_boots`, `hover_boots`, `quiver_40`, `quiver_50`, `bomb_bag_20`, `bomb_bag_30`, `bomb_bag_40`, `bullet_bag_40`, `bullet_bag_50`, `deku_sticks_up_to_20`, `deku_sticks_up_to_30`, `deku_nuts_up_to_30`, `deku_nuts_up_to_40`, `gorons_bracelet`, `silver_gauntlets`, `golden_gauntlets`, `silver_scale`, `golden_scale`, `adults_wallet`, `giants_wallet`, `stone_of_agony`, `gerudos_card`, `skull_token`, `heart_container`, `heart_piece`, `small_key`, `boss_key`, `dungeon_map`, `compass`, `small_magic_jar`, `large_magic_jar`, `recovery_heart`, `green_rupee`, `blue_rupee`, `red_rupee`, `purple_rupee`, `huge_rupee`, `ice_trap`

## What can be dropped

`green_rupee`, `blue_rupee`, `red_rupee`, `purple_rupee`, `huge_rupee`, `recovery_heart`, `fairy`, `bombs_5`, `arrow`, `arrows_5`, `arrows_10`, `arrows_30`, `deku_nuts_5`, `deku_stick`, `deku_seeds_5`, `small_magic_jar`, `large_magic_jar`, `small_key`, `heart_piece`, `heart_container`

## Mixtures, which something is dropped out of by chance

`mix_rupees`, `mix_magic`, `mix_child`, `mix_nuts`, `mix_bombs`, `mix_hearts`, `mix_arrows`, `mix_adult`, `only_arrows`, `only_magic`, `mostly_bombs`, `three_hearts`, `many_rupees`, `mix_deku`, `mix_life`, `seeds_or_heart`

## What `has` can ask for

`bombs`, `bombchus`, `deku_nuts`, `deku_sticks`, `magic_beans`, `bow`, `slingshot`, `boomerang`, `hookshot`, `longshot`, `lens_of_truth`, `hammer`, `ocarina`, `fairy_ocarina`, `ocarina_of_time`, `fire_arrows`, `ice_arrows`, `light_arrows`, `dins_fire`, `farores_wind`, `nayrus_love`, `bottle`, `empty_bottle`, `bottle_of_red_potion`, `bottle_of_green_potion`, `bottle_of_blue_potion`, `bottle_of_milk`, `bottle_with_letter`, `bottle_with_fairy`, `bottle_with_fish`, `bottle_with_bugs`, `bottle_with_blue_fire`, `bottle_with_poe`, `bottle_with_big_poe`, `weird_egg`, `cucco`, `zeldas_letter`, `keaton_mask`, `skull_mask`, `spooky_mask`, `bunny_hood`, `goron_mask`, `zora_mask`, `gerudo_mask`, `mask_of_truth`, `pocket_egg`, `pocket_cucco`, `cojiro`, `odd_mushroom`, `odd_potion`, `poachers_saw`, `broken_gorons_sword`, `prescription`, `eyeball_frog`, `eye_drops`, `claim_check`, `kokiri_sword`, `master_sword`, `biggorons_sword`, `deku_shield`, `hylian_shield`, `mirror_shield`, `goron_tunic`, `zora_tunic`, `iron_boots`, `hover_boots`, `gorons_bracelet`, `silver_gauntlets`, `golden_gauntlets`, `silver_scale`, `golden_scale`, `adults_wallet`, `giants_wallet`, `bomb_bag`, `forest_medallion`, `fire_medallion`, `water_medallion`, `spirit_medallion`, `shadow_medallion`, `light_medallion`, `minuet_of_forest`, `bolero_of_fire`, `serenade_of_water`, `requiem_of_spirit`, `nocturne_of_shadow`, `prelude_of_light`, `zeldas_lullaby`, `eponas_song`, `sarias_song`, `suns_song`, `song_of_time`, `song_of_storms`, `kokiris_emerald`, `gorons_ruby`, `zoras_sapphire`, `stone_of_agony`, `gerudos_card`, `small_key`, `boss_key`, `dungeon_map`, `compass`

## What `wears` can ask for

`keaton_mask`, `skull_mask`, `spooky_mask`, `bunny_hood`, `goron_mask`, `zora_mask`, `gerudo_mask`, `mask_of_truth`, `kokiri_sword`, `master_sword`, `biggorons_sword`, `deku_shield`, `hylian_shield`, `mirror_shield`, `goron_tunic`, `zora_tunic`, `iron_boots`, `hover_boots`

## What a shop can sell, and its price in the original

`deku_shield` (40), `hylian_shield` (80), `goron_tunic` (200), `zora_tunic` (300), `deku_nuts_5` (15), `deku_nuts_10` (30), `deku_stick` (10), `deku_seeds_30` (30), `arrows_10` (20), `arrows_30` (60), `arrows_50` (90), `bombs_5` (25), `bombs_10` (50), `bombs_20` (80), `bombs_30` (120), `bombchus_10` (100), `bombchus_20` (180), `recovery_heart` (10), `bottle_of_red_potion` (30), `bottle_of_green_potion` (30), `bottle_with_fish` (200), `bottle_with_bugs` (50), `bottle_with_blue_fire` (300), `bottle_with_poe` (30), `bottle_with_fairy` (50), `bombchus_5`, `deku_sticks_5`, `deku_sticks_10`, `arrows_5`, `deku_seeds_5`, `magic_bean`, `bow`, `slingshot`, `boomerang`, `hookshot`, `longshot`, `lens_of_truth`, `hammer`, `fairy_ocarina`, `ocarina_of_time`, `fire_arrows`, `ice_arrows`, `light_arrows`, `dins_fire`, `farores_wind`, `nayrus_love`, `bottle`, `bottle_of_blue_potion`, `bottle_of_milk`, `bottle_with_letter`, `zeldas_letter`, `weird_egg`, `cucco`, `keaton_mask`, `skull_mask`, `spooky_mask`, `bunny_hood`, `goron_mask`, `zora_mask`, `gerudo_mask`, `mask_of_truth`, `pocket_egg`, `pocket_cucco`, `cojiro`, `odd_mushroom`, `odd_potion`, `poachers_saw`, `broken_gorons_sword`, `prescription`, `eyeball_frog`, `eye_drops`, `claim_check`, `kokiri_sword`, `giants_knife`, `biggorons_sword`, `mirror_shield`, `iron_boots`, `hover_boots`, `quiver_40`, `quiver_50`, `bomb_bag_20`, `bomb_bag_30`, `bomb_bag_40`, `bullet_bag_40`, `bullet_bag_50`, `deku_sticks_up_to_20`, `deku_sticks_up_to_30`, `deku_nuts_up_to_30`, `deku_nuts_up_to_40`, `gorons_bracelet`, `silver_gauntlets`, `golden_gauntlets`, `silver_scale`, `golden_scale`, `adults_wallet`, `giants_wallet`, `stone_of_agony`, `gerudos_card`, `skull_token`, `heart_container`, `heart_piece`, `small_key`, `boss_key`, `dungeon_map`, `compass`, `small_magic_jar`, `large_magic_jar`
