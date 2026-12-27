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
  .deleted/                  places you deleted in the editor, in case you want one back
```

The game doesn't read `shape.json`. When the editor saves a place that has one, it makes `model/` anew, so change such a
place's shape there and not in `model/`.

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
| `kit play FOLDER` | Plays it. `--place`, `--spawn`, `--at x,y,z,facing`, `--child`, `--adult`, `--time 18:30` and `--all-items` start it another way without changing the files. `--continue` carries on with the saved game |
| `kit things` | Says what there is to place, with its settings. `kit things doors` says only the doors |
| `kit looks FOLDER` | Draws the pictures the editor shows of things into a folder; the editor runs it by itself |
| `kit find NAME` | The original's models, animations, shapes and sounds with that in their name, for [scripts](SCRIPTS.md) |

`kit play` follows the files as they change. Save one and the place is there again within a second, with Link where
he stood. If the ground moved, he moves with it. A file with a mistake in it is named on the screen, and the game
goes on as it was until you put it right.

F6 copies where Link stands as a line for `spawns`.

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
| `start.all_items` | Every item, upgrade and song, for trying things out | no |
| `facts` | What the story remembers ([below](#facts)) | none |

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
| `spawns` | Where Link can start, by name | one, `start`, where the builder put it |
| `paths` | Ways to walk, by name: points in order, `"round": [[0, 0, 0], [200, 0, 0], [200, 0, 300]]` | none |
| `things` | What's placed here ([below](#things)) | nothing |

- **The original's places** go by their name, such as `kokiri_forest` or `death_mountain_crater`, or by their
  scene file, such as `spot04`.
- **`like` settles everything it covers.** With it, the settings made for the level in the builder (its theme, its
  music) aren't looked at. Without it they hold, except where `place.json` says otherwise.
- **`at`** is x east, y up, z south, in the game's units. An adult Link is about 60 tall.
- **`facing`** is as on a map, in degrees: 0 north, 90 east, 180 south, 270 west.
- **`walks_in`**: Link comes in walking the way he looks, as through a door or along a road, rather than standing.
- **`room`**, for a spawn in a place of the original's that has several rooms, says which one it's in: 0 (left out) is the first.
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
| `settings` | What it does. A setting it doesn't have, or a value that doesn't fit, is said by `kit check` | each has its own |

- **Any thing works in any place,** and as many as you like.
- **A door that leads somewhere stands against a solid wall,** like the original's houses. In an open doorway
  the camera backs into the gap behind it when Link comes out.
- **An enemy** stays beaten until Link leaves the place, or for good with `"remembered": true`. Its fact `beaten` can
  open a gate either way. `drops` is what it leaves: something by name, `nothing`, or left out, what the original leaves by
  chance. `health` is in hits of the Kokiri Sword, `hurts` in hearts.
- **Torches** burn, or are lit by fire, for good or for so many seconds. Those that name each other
  (`"lit_when": "left.lit and right.lit"`) stay lit once they all burn: the original's puzzle.
- **What no setting says** is a script's: [SCRIPTS.md](SCRIPTS.md).
- **Words** (`says`): `\n` starts a new line, and an empty line starts a new box.

## Facts

What the world remembers is its facts, each a whole number with a name. 0 is no, anything else is yes.

- **A thing brings its own.** Every switch has `on`, every chest `opened`. In its own place it's called
  `switch.on`, from another place `yard.switch.on`.
- **They're remembered for good,** saved with the game, unless the thing says `"remembered": false`. Then they're
  forgotten when Link leaves the place.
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
| `gives` | An item Link gets |
| `does` | What the person does then, one of what [THINGS.md](THINGS.md) says they can be told to |
| `then` | The line that's said next. Without one the talk is over |
| `aside` | Only by the way: hearing it doesn't count as having talked |

- **`me`** is whoever is speaking: `me.talked`, `me.found`. So two people can share a conversation and each remember
  their own.
- **What comes of a line happens in this order:** `sets`, then `does` or `gives`, then `then`.

## Conditions

One small language says when something holds: a thing's `when`, a gate's `opens_when`, a chest's `appears_when`.

| Written | Holds |
|---|---|
| `switch.on` | The fact isn't 0 |
| `eggs >= 3` | It compares so with a number: `=`, `!=`, `<`, `<=`, `>`, `>=` |
| `child`, `adult` | Link is |
| `day`, `night` | It is |
| `time from 18:00 to 21:00` | From the first time up to the second, over midnight if the second is earlier |
| `has hookshot` | Link has it, by the names in [THINGS.md](THINGS.md) |
| `wears bunny_hood` | Link has that mask on |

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

Take out the `when`, and he's there at noon. The file has the original's positions in it, so keep a converted place in a
folder of your own.

## What isn't there yet

- A place of the original's: its ways out lead nowhere, and Link can't go from one of its rooms to another.
- People and moving things well out of the camera's view stand still until it comes back, as in the original.
- Actors and texts placed in a level file for the port aren't read, and stay behind when the editor adds the level to a world.
- Small keys are counted for the whole project, not by dungeon.
- Switches of ice and ones that tilt; chests that wait for a song or for a room's enemies; doors that stand ajar.
- People other than Dampé, and enemies other than Keese.
- Scripts for a place or a conversation ([SCRIPTS.md](SCRIPTS.md#what-isnt-there-yet)).
