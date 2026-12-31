# The project format

A project is a world as a folder of text files. The editor makes and changes them
([MAKING-A-WORLD.md](MAKING-A-WORLD.md)); so can you, by hand. `kit` makes, checks and plays them
([ADR 0109](../adr/0109-a-general-engine-beside-the-port.md), [ARCHITECTURE.md](ARCHITECTURE.md)). This page
says what the files hold today: places, the things, people and enemies in them, what people say, what the world
remembers, and where a new game starts.
Every thing there is to place, with its settings, is in [THINGS.md](THINGS.md).

```text
my_world/
  project.json               its name, and where a new game starts, the story's facts
  places/
    yard/
      place.json             what the place is like, where Link can start, the things in it
      shape.json             the drawing its shape is made from, if the editor draws it
      model/                 its shape, as the level builder exports it
        level.json
        textures/
  conversations/
    yard_tour.json           what someone says
  scripts/
    giant.luau               what something does that no setting says
  textures/                  pictures of your own, or how to draw them; items' icons
  models/
    pan.json                 a model of your own, from simple solids (MODELS.md)
    pan/                     what's made of it, as a place's model/
    mawk.glb                 a creature of your own, with its movements (CREATURES.md)
  .deleted/                  places you deleted in the editor, in case you want one back
```

The game doesn't read `shape.json`. When the editor saves a place that has one, it makes `model/` anew, so change such a
place's shape there and not in `model/`. A model that's missing or older than its `shape.json` or `place.json` is made when the editor
opens the world, or by `overworld_editor --build FOLDER` without a window. So a world can be kept or passed on without its models, which
hold the original's textures. The same goes for the folders in `models/` ([MODELS.md](MODELS.md)), but not for its `.glb` files: those are the creatures themselves.

A project names the original's assets (`"like": "spot04"`) and never contains them. They come from the pack made
of each player's own ROM.

## Making and playing one

```text
kit new out/worlds/my_world --level out/overworld/my_level --place yard
kit play out/worlds/my_world
```

| Command | What it does |
|---|---|
| `kit new FOLDER --level EXPORT` | Makes a project out of a level the builder exported. `--name` names it, `--place` names its place |
| `kit place FOLDER ID --level EXPORT` | Adds a place, or gives one its level again after you've changed it |
| `kit place FOLDER ID --original graveyard` | Adds one of the original's places as it is, with what the kit already has of it ([below](#the-originals-places)) |
| `kit check FOLDER` | Says what's wrong, by file, with the nearest name when one is misspelled |
| `kit play FOLDER` | Plays it. `--place`, `--spawn`, `--at x,y,z,facing`, `--child`, `--adult`, `--time 18:30` and `--all-items` start it another way without changing the files; `--spawn` alone also finds one in another place. `--continue` carries on with the saved game |
| `kit speed FOLDER [PLACE]` | How long a picture takes in its places, with nothing else running (`python workshop/craft/speed.py` says what's too slow) |
| `kit things` | Says what there is to place, with its settings. `kit things doors` says only the doors |
| `kit looks FOLDER` | Draws the pictures the editor shows of things into a folder; the editor runs it by itself |
| `kit find NAME` | The original's models, animations, shapes and sounds with that in their name, for [scripts](SCRIPTS.md) |

`kit play` follows the files as they change. Save one and the place is there again within a second, with Link where
he stood. If the ground moved, he moves with it. A file with a mistake in it is named on the screen, and the game
goes on as it was until you put it right.

F6 copies where Link stands as a line for `spawns`. F7 turns off the smoothing of what's far away, and on again (`--sharp`: off from the start).

The program lays its files out like the examples here. A file that says the same already keeps the layout you gave it.

## project.json

```json
{
  "format": 1,
  "name": "My world",
  "start": { "place": "yard", "spawn": "gate", "link": "child", "time": "10:00", "all_items": false }
}
```

| Name | Means | Left out |
|---|---|---|
| `format` | The version of these files, 1 | needed |
| `name` | The world's name, in the window's title | needed |
| `start.place` | The place a new game starts in | needed |
| `start.spawn` | The spawn he starts at there | `start` |
| `start.link` | `child` or `adult` | `child` |
| `start.time` | The time of day | `10:00` |
| `start.hearts` | How many hearts he has | 3 |
| `start.has` | What he has already: `["master_sword", "hylian_shield", "bow"]`, by the names things `give`, your own items too. He wears what can be worn; the first three that go on a C button are on one | nothing |
| `start.all_items` | Every item, upgrade and song, for trying things out. Not keys, maps and compasses: a locked door stays locked | no |
| `facts` | What the story remembers ([below](#facts)) | none |
| `items` | [Items of your own](#items-of-your-own) | none |
| `words` | What's said as Link gets one of the original's items, in place of its own words: `{ "fairy_ocarina": "You took it out of\nhis hands!" }` | the original's |
| `songs` | [Songs of your own](#songs-of-your-own) | the original's |

## place.json

```json
{
  "like": "kokiri_forest",
  "music": "none",
  "time_passes": true,
  "spawns": {
    "gate": { "at": [120, 0, -340], "facing": 180 },
    "well": { "at": [-60, 25, 900], "facing": 90, "walks_in": true }
  },
  "things": [
    { "id": "switch", "prefab": "switches/floor", "at": [200, 0, -100] },
    { "id": "gate", "prefab": "gates/bars_small", "at": [0, 0, -600], "settings": { "opens_when": "switch.on" } }
  ]
}
```

| Name | Means | Left out |
|---|---|---|
| `model` | The folder of its shape, inside the place's own | `model` |
| `original` | The place of the original whose shape it has, in place of a model of its own | its own model |
| `like` | The place of the original whose light, sky, music, sounds, echo and usable buttons it has | what its level says in the builder, else Kokiri Forest |
| `light` | Another's light and sky instead | as `like` |
| `music` | Another's music and sounds of nature instead, or `none` | as `like` |
| `hot` | Too hot to stay in without the red tunic | as `like` |
| `sky` | The sky is drawn | as `like` |
| `time_passes` | Time passes here | as `like` |
| `sees` | How far one sees, up to 32000, for wide country: beyond it nothing is drawn, and the haze begins a fifth of the way there | 12800, with the haze of `like` |
| `haze` | The colour what's far off fades into, at every hour: `"#93a9c4"` | as `like` |
| `shimmers` | `true`: the view wavers in the heat, as in the original's hot places, but Link can stay. With `hot` it does anyway | `false` |
| `spawns` | Where Link can start, by name | one, `start`, where the builder put it |
| `paths` | Ways to walk, by name: points in order, `"round": [[0, 0, 0], [200, 0, 0], [200, 0, 300]]` | none |
| `things` | What's placed here ([below](#things)) | nothing |
| `exits` | Where the original's ground leads, for a place with `original` ([below](#the-originals-places)) | nowhere |

- **The original's places** go by their name, such as `kokiri_forest` or `death_mountain_crater`, or by their
  scene file, such as `spot04`.
- **`like` settles everything it covers.** With it, the settings made for the level in the builder (its theme, its
  music) aren't looked at. Without it they hold, except where `place.json` says otherwise. The painted walls of the original's
  houses and shops don't come with it: a place of your own is drawn as you built it.
- **Navi keeps quiet** in a place with a model of its own: her reminders ("the Great Deku Tree is waiting") belong to the original's
  story, and come only with `original`. What she says in yours is up to `spots/navi_calls`.
- **`at`** is x east, y up, z south, in the game's units. An adult Link is about 60 tall.
- **`facing`** is as on a map, in degrees: 0 north, 90 east, 180 south, 270 west.
- **`walks_in`**: Link comes in walking the way he looks, as through a door or along a road, rather than standing.
- **`room`**, for a spawn in a place that has several rooms, says which one it's in: 0 (left out) is the first.
- **Names you give things** are small letters, digits and `_`, starting with a letter.
- A name these tables don't have is a mistake, not ignored, so a misspelled setting is always found.

## Things

```json
{ "id": "prize", "prefab": "chests/small", "at": [600, 0, -500], "facing": 180, "when": "night",
  "settings": { "holds": "purple_rupee", "appears_when": "crystal.on" } }
```

| Name | Means | Left out |
|---|---|---|
| `id` | Its name, one of a kind in the place | needed |
| `prefab` | What it is, from [THINGS.md](THINGS.md) | needed |
| `at`, `facing` | Where it stands and which way its front looks | needed; 0, north |
| `when` | The condition under which it's there. As that changes, it comes and goes, out of Link's sight | always there |
| `rooms` | In a place of several rooms, the one it's in: `[3]`. For a door or a passage, the two it joins: `[0, 1]`, the one behind it first; for a hole, the one above first | in every room |
| `settings` | What it does. A setting it doesn't have, or a value that doesn't fit, is said by `kit check` | each has its own |

- **Any thing works in any place,** and as many as you like.
- **A door that leads somewhere stands against a solid wall,** like the original's houses. In an open doorway
  the camera backs into the gap behind it when Link comes out.
- **Rooms.** A place has those of the original's shape, or those you draw. Link is in one at a time. What's in the others
  isn't there, and comes back as it was placed when he does, but for what its facts say. A **sliding door** and a
  **passage** take him from one to the other.
- **In a place you draw,** a door or a passage between two rooms makes its own opening in the wall of each, wherever it stands.
  It has to face straight through the wall between them. Both rooms' numbers go in `rooms`.
- **An enemy** stays beaten until Link leaves the place, or for good with `"remembered": true`. Its fact `beaten` can
  open a gate either way. `drops` is what it leaves: something by name, `nothing`, or left out, what the original leaves by
  chance. The original's **mixtures** can be named as well: `mix_nuts` leaves Deku Nuts more often than anything else.
  [THINGS.md](THINGS.md) lists them all. `health` is in hits of the Kokiri Sword, `hurts` in hearts.
- **A boss** is an enemy with a room to itself: [below](#a-boss).
- **What's cut, broken, picked up or found** is there again when Link comes back to the place. Where a thing has
  `"remembered": true`, it's for good.
- **A path** is a list of points. A boulder rolls along one, a river is heard along one, and a trail of hidden Rupees is one.
- **Torches** burn, or are lit by fire, for good or for so many seconds. Those that name each other
  (`"lit_when": "left.lit and right.lit"`) stay lit once they all burn: the original's puzzle.
- **For a while:** a switch with `"lasts": 13` ticks for 13 seconds and goes off, and with it goes all that waits for it:
  platforms sink back, water rises, a gate shuts.
- **A block to push** onto a switch that has to be held down stays there for good with `"stays_on_switch": true`. The
  switch lies in a hollow a little deeper than it is high, for the block to slide over.
  With `"stays_down": true` it stays where it falls, once Link has pushed it off an edge.
- **Colours** are written `"#c08040"`: red, green and blue. **`leans` and `rolls`** tilt the few things that have them, in
  degrees, on top of `facing`.
- **Someone to talk to** has a conversation in `talks`, and a `pose`. A `when` each lets the same person stand here by day and there
  by night, as two things.
- **What no setting says** is a script's: [SCRIPTS.md](SCRIPTS.md).
- **Words** (`says`): `\n` starts a new line, and an empty line starts a new box. You needn't break lines yourself: a line too long for the box goes on in the next.

### Shops

A shopkeeper brings their counter and shelves, wherever you put them. `sells` is what stands there: the upper shelf from left to
right, then the lower, up to eight things.

```json
{ "id": "keeper", "prefab": "people/goron_shopkeeper", "at": [0, 0, -300], "facing": 180,
  "settings": {
    "welcome": "Take your time!",
    "talks": "keepers_gossip",
    "sells": [
      "deku_shield",
      { "item": "bombs_10", "price": 30 },
      { "item": "hookshot", "price": 400, "left": 1, "name": "Hookshot", "says": "It pulls you where you point it." },
      null,
      { "item": "heart_piece", "price": 200, "left": 1, "when": "switch.on" }
    ]
  } }
```

| Name | Means | Left out |
|---|---|---|
| `item` | What it is, by the names in [THINGS.md](THINGS.md#what-a-shop-can-sell-and-its-price-in-the-original). With no more to say, the name alone will do; `null` leaves the spot empty | needed |
| `price` | In Rupees, up to 500 | the original's, if a shop of its sells it |
| `left` | How many there are, for good. Then it's sold out | it never runs out |
| `name`, `says` | What it's called and what's said of it | the original's, or its name |
| `when` | The condition under which it stands there | always |

What Link has bought is counted in the keeper's facts: `keeper.sold_3` is how many of the third spot's.

### A boss

A boss fights anywhere there's a flat floor. Place it in the middle of that. This is Gohma's room in a yard of your own:

```json
{ "id": "gohma", "prefab": "bosses/gohma", "at": [0, 0, -600],
  "settings": { "meets_at": "met", "leads_to": "village.square", "gives": "kokiris_emerald" } },
{ "id": "slab", "prefab": "gates/slab", "at": [0, 0, 120],
  "settings": { "opens_when": "not gohma.awake", "quiet_when": "gohma.met" } }
```

- **`meets_at`** is one of the place's spawns, a little inside the way in. Link is stopped there the first time, and looks the way it
  faces. Without it she wakes wherever he is, once he's near enough.
- **Its facts:** `gohma.awake` while the fight is on, until Link leaves; `gohma.met` once they've met, and then there's no
  introduction the next time; `gohma.beaten` for good, and `gohma.taken` for the heart container.
- **The way in** shuts by any gate that waits for `not gohma.awake`. The slab is the original's.
- **What's left:** a heart container, or what `drops` says, and a blue warp if there's a `leads_to`. Both are still there when Link
  comes back. `exits/blue_warp` is the same light on its own, for anywhere else.
- **`light`** is one of the lights of the place it's fought in, by number. Leave it out in a place of your own.

## Facts

What the world remembers is its facts, each a whole number with a name. 0 is no, anything else is yes.

- **A thing brings its own.** Every switch has `on`, every chest `opened`. In its own place it's called
  `switch.on`, from another place `yard.switch.on`.
- **A room has one too:** `room_3.cleared`, once the last enemy in it is beaten. It's for good, and its enemies don't come
  back. A door with `"opens_when": "room_3.cleared"` is the original's barred door. A room nothing asks about is never
  cleared, and its enemies return with Link. In a place of one room it's `room_0.cleared`.
- **They're remembered for good,** saved with the game, unless the thing says `"remembered": false`. Then they're
  forgotten when Link leaves the place. A few, such as a boss's `awake`, are always for this time only.
- **The story's are listed in `project.json`:**

```json
"facts": {
  "eggs": { "starts": 3 },
  "alarm": { "lasts": "until_you_leave" }
}
```

A conversation sets them (`sets`), and so do [scripts](SCRIPTS.md) (`world.set("eggs", 3)`).

## Conversations

What someone says is a file in `conversations/`, and whoever has it as a setting says it:
`{ "id": "dampe", "prefab": "people/dampe", "at": [350, 0, 400], "settings": { "talks": "yard_tour" } }`.

```json
{
  "lines": [
    { "when": "not me.talked", "says": "I dig here, all day.", "then": "offer" },
    {
      "id": "offer",
      "says": "Shall I dig? 10 Rupees.",
      "choices": [
        { "says": "Yes", "costs": 10, "too_poor": "poor", "does": "dig", "then": "after" },
        { "says": "No", "then": "bye" }
      ]
    },
    { "id": "after", "when": "me.found", "says": "There!", "sets": { "friends": 1 } },
    { "id": "after", "says": "Nothing. Try me somewhere else." },
    { "id": "poor", "says": "You haven't got 10 Rupees." },
    { "id": "bye", "says": "Some nuts for the road.", "gives": "deku_nuts_5" }
  ]
}
```

**Where a talk starts:** the lines are tried from the top, and the first whose `when` holds is said. So the first
time, Dampé introduces himself. After that he goes straight to `offer`. A line below one without a `when` is only
said when a `then` names it.

| Name | Means |
|---|---|
| `says` | The words. `\n` starts a new line, an empty line a new box. `{ORIGINAL:0x5019}` alone is one of the original's texts, from the player's own ROM |
| `id` | What a `then` calls the line. Several can share one: the first of them whose `when` holds is said |
| `when` | The condition under which it's said |
| `choices` | Two or three answers, each with its own `says` and what comes of it |
| `costs`, `too_poor` | Of an answer: the Rupees it takes, and the line said to a Link who hasn't as many |
| `sets` | Story facts it changes, as `{ "friends": 1 }` |
| `takes` | One of [your own items](#items-of-your-own) that Link hands over. If he hasn't got it nothing is taken, so ask first: `"when": "has clock_key"` |
| `gives` | An item Link gets, the original's or your own |
| `does` | What the person does then, one of what [THINGS.md](THINGS.md) says they can be told to |
| `then` | The line that's said next. Without one the talk is over |
| `aside` | Only by the way: hearing it doesn't count as having talked |
| `once` | Said a first time only, by each who says it. After that the lines below have their turn |
| `gestures` | What the person does as they say it: `[{ "does": "halt" }, { "box": 2, "does": "wonder" }]`, by the box it comes with, from 1. [THINGS.md](THINGS.md) lists each one's |

- **`me`** is whoever is speaking: `me.talked`, `me.found`. So two people can share a conversation and each remember
  their own.
- **What comes of a line happens in this order:** `sets`, then `takes`, then `does` or `gives`, then `then`.
- **One of the original's texts** with choices in it has them already: `choices` then only says what comes of each, and leaves
  out `says`.

## Items of your own

A key to a clock, a pie, a letter: what Link is given, carries and hands over. They're listed in `project.json`:

```json
"items": {
  "clock_key": {
    "name": "the clock's key",
    "model": "own/clock_key",
    "says": "You got the clock's key!\nIt's as long as your arm.",
    "icon": "clock_key"
  }
}
```

| Name | Means | Left out |
|---|---|---|
| `name` | What it's called | needed |
| `model` | What Link holds up: a model of your own, `own/<name>`, from solids or out of a `.glb` (at rest) | needed |
| `scale` | How large he holds it. 1 is as large as the original's things are, whatever size the model is | 1 |
| `says` | The words as he gets it, written as in a conversation | "You got the clock's key!", with its `name` |
| `icon` | Its picture on the pause screen: `textures/clock_key.png`, by its name. It's shown 32 by 32 texels | it isn't shown there |

- **He gets it** as he gets the original's things: he turns round, holds it up, and the jingle plays. It comes from a line's `gives`, a
  chest's `holds`, or a script's `me:give("clock_key")`.
- **He has it** when `has clock_key` holds, in any condition. He has one or none: a second makes no difference.
- **It's taken** by a line's `takes` or by a script's `link:take("clock_key")`.
- **It's saved** with the game, and goes with him from place to place.
- **The pause screen** shows a row of them at the bottom of Quest Status, over the staff.
- **Its name** can't be one the original's items have.
- A `pickups/one` can't be one, and a shop can't sell one. For something of your own that lies about, take a `scripted/figure`
  with the model, a radius and `me:give`.

```json
{ "lines": [
  { "when": "has clock_key", "says": "Is that the key?", "choices": [
      { "says": "Here", "takes": "clock_key", "sets": { "mended": 1 }, "gives": "pie" },
      { "says": "No" } ] },
  { "says": "No key, no clock." }
] }
```

## Songs of your own

A song of your own takes the place of one of the original's: its notes, its name in the text box and on the pause screen.

```json
"songs": {
  "lullaby": {
    "name": "the King's Lullaby",
    "notes": [["left", 0.6], ["right", 0.3], ["down", 0.9], ["left", 0.6], ["right", 0.3], ["down", 0.9], ["a", 1.4]],
    "title": "kings_lullaby"
  }
}
```

| Name | Means | Left out |
|---|---|---|
| `notes` | Each note's button (`a`, `down`, `right`, `left`, `up`) and how many seconds it lasts, from 0.05 to 10; `rest` is silence. Four to eight notes to play | needed |
| `name` | What it's called in "You played ..." | needed |
| `title` | Its name on the pause screen: `textures/kings_lullaby.png`, 128 by 16, white letters on nothing | the original's name |

- **Link has it** when the original's own condition holds: `has zeldas_lullaby`.
- **He learns it** by a script's `me:teach("lullaby", 95)`, and **what it does** is up to `on_song` ([SCRIPTS.md](SCRIPTS.md)).
- **What the original does with that song** it still does, where there's something of the original's that listens for it.

## Conditions

One small language says when something holds: a thing's `when`, a gate's `opens_when`, a chest's `appears_when`.

| Written | Holds |
|---|---|
| `switch.on` | The fact isn't 0 |
| `eggs >= 3` | It compares so with a number: `=`, `!=`, `<`, `<=`, `>`, `>=` |
| `child`, `adult` | Link is |
| `day`, `night` | It is |
| `time from 18:00 to 21:00` | From the first time up to the second, over midnight if the second is earlier |
| `has hookshot` | Link has it, by the names in [THINGS.md](THINGS.md) or your own items' |
| `wears bunny_hood` | Link has that mask on, or that sword, shield, tunic or boots |

They join with `not`, `and`, `or` and brackets: `child and not (guard.paid or has gerudos_card)`. `and` binds tighter than
`or`.

A gate reads a condition; a switch doesn't know what it opens. So one switch can work ten gates, and a gate can
need three switches (`"a.on and b.on and c.on"`), without a number typed anywhere.

## Saving

Link saves from the pause menu, as in the original. The project's game goes to
`out/saves/worlds/<the project's folder>.json`: where he is, what he has, and the facts that last. `kit play --continue`
carries on with it, and so does F9 while playing. After "Continue? No" at the end of a lost game it starts again from
there, or from the beginning if nothing is saved: a project has no title screen.

## The original's places

`kit place out/worlds/yard graveyard --original graveyard` adds the graveyard: its shape, light and music, where Link can
start, its paths, and the actors the kit has things for. It names those it has nothing for yet. The rules the
original has inside an actor are written out in the files:

```json
{ "id": "dampe", "prefab": "people/dampe", "at": [-476, 61, 434], "when": "child and time from 18:00 to 21:00",
  "settings": { "talks": "dampe_tour", "treasure": "heart_piece", "walks": "path_0_child_night" } }
```

Take out the `when`, and he's there at noon.

Some of its ground leads elsewhere when Link steps on it: a gate, a cave, a doorstep. `exits` says where, by the number that
ground has, from 1:

```json
"exits": ["", "deku_tree", "lost_woods.entrance_9", "links_house.entrance_1"]
```

`""` is nowhere. A way to a place the project doesn't have leads nowhere until it's added, and `kit check` notes it. What
`kit place` adds under another name (`tree` for `deku_tree`) is found by both sides. A door of the original's without
`leads_to` leads where the ground behind it does.

The file has the original's positions in it, so keep a converted place in a
folder of your own.

## What isn't there yet

- A place of the original's: the ways back out of its shops, fountains and grottos, which lead wherever Link came from,
  lead nowhere.
- People and moving things well out of the camera's view stand still until it comes back, as in the original.
- Actors and texts placed in a level file for the port aren't read, and stay behind when the editor adds the level to a world.
- Small keys, the boss key, the map and the compass are the whole project's, not a dungeon's. The map and the compass show nothing.
- Switches of ice and ones that tilt; chests that wait for a song; doors that stand ajar.
- People other than Dampé, the Kokiri, the shopkeepers and the cow; enemies other than those in the Deku Tree and its forest; bosses
  other than Gohma.
- Cutscenes.
- Scripts for a place or a conversation ([SCRIPTS.md](SCRIPTS.md#what-isnt-there-yet)).
