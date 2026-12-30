# The general engine: architecture

- **Status:** approved (2026-12-26, [ADR 0109](../adr/0109-a-general-engine-beside-the-port.md)). Slice 1 is built (projects, places, Link the same
  as the port's; facts, conditions, saving, the first things; Dampé, conversations and the original's graveyard converted; Keese, torches and scripts; all of it in the editor:
  [MAKING-A-WORLD.md](MAKING-A-WORLD.md), [PROJECT-FORMAT.md](PROJECT-FORMAT.md), [THINGS.md](THINGS.md), [SCRIPTS.md](SCRIPTS.md)) and waits to be played by hand
  ([HAND-TESTS-OWED.md](../HAND-TESTS-OWED.md)). Slice 2, Kokiri Forest and the Deku Tree with Gohma, is built and waits for the same (section 8).
- **Evidence:** [ACTOR-CENSUS.md](ACTOR-CENSUS.md), every actor of the original sorted by what it is.

The port plays the original, hard-coding and all. This is the plan for a second game program beside it, one
that plays *projects*: worlds made of data in an editor. The original becomes one project. Yours are others.

## 1. What it has to do

1. **Anything works anywhere.** Dampé can stand in a desert at noon. Where and when something appears is a
   setting of its placement, never a rule inside it.
2. **It feels exactly like the original.** Link's moves, the camera, targeting and combat are the port's code,
   moved over with their tests. It looks like the N64: the same renderer, materials, 4:3 picture and 20 updates
   a second with smoothed drawing.
3. **A world is made without touching the engine:** by placing things and choosing settings first, by a script
   when no setting fits.
4. **All of the original can be a project**, opened, changed and played in the editor.
5. **A project can be shared without Nintendo's data in it.** Whoever plays it brings their own ROM.

Not aims: new kinds of hero, modern graphics, or being an engine for other genres.

## 2. What the census says

| Finding | What follows |
|---|---|
| 186 actors (doors, lifts, switches, pots) come down to 26 behaviours; bombable walls alone were written seven times | Write 26 behaviours with settings, not 186 actors |
| None of the 51 enemies looks at which scene it's in; 16 have some smaller tie | Enemies move over one by one, mostly as they are |
| 57 of the 59 people are tied to the original's world: 49 to story flags, 39 to fixed texts, 20 to scenes | People are the real redesign: behaviour, words and conditions have to come apart |
| Link's 12,400 lines name particular places in about ten spots | Link moves over nearly whole |
| 84 actors are bosses, minigames, cutscene casts or one-off pieces | These are scripts and timelines in the project, not engine code |
| 15 are leftovers the game never uses | Left out |

## 3. The layers

```
project     your world: places, things, conversations, scripts          (files, no Rust)
            the original as a project: made from your ROM               (kept in your data folder)
------------------------------------------------------------------------------------------------
kit         Link, camera, targeting, items, menus, behaviours, enemies  (new crates)
engine      rendering, collision, animation, audio, input, packs        (today's eng_* crates)
```

- **The engine** crates are already free of Zelda and stay as they are. The port and the kit share them.
- **The kit** is the genre: what every world made with it has. It names no place, person or story event of the
  original. A test enforces that, as `crates/tools/layering` enforces the layers today.
- **A project** is a folder of text files, plus any models and sounds of its own.

New crates: `kit/kit_project` (the file format, checks, no graphics), `kit/kit_world` (things, facts, places,
saving), `kit/kit_play` (Link and all the behaviours), `kit/kit_script` (runs the scripts, knows nothing of the game), `import/oot_convert` (your ROM's pack into a project) and
the app that plays a project.

### The port is frozen, and the kit starts from copies of it

Code moves by **copying** a module into the kit and then taking the original's world out of it. The other way,
making the port itself general, would break the one thing we can check against. The cost is that a bug found in
shared behaviour gets fixed twice. The port still gets fixes for real porting mistakes.

## 4. The world

### Things

Everything placed is a **thing**: a stable id, a position, a **prefab** (what it is), its settings, and *when*
it's there.

```json
{ "id": "dampe",
  "prefab": "people/dampe",
  "at": [-476, 61, 434],
  "when": "child and time from 18:00 to 21:00",
  "settings": { "walk.path": "round_the_graves", "talk": "dampe_tour" } }
```

Remove the `when` line and he's always there. That is the whole difference between the original's Dampé and
yours.

A **prefab** is a look (a model with animations) plus behaviours with their settings. Behaviours combine: a pot
*breaks*, is *lifted* and *drops* something; a hidden lift *moves* and is seen through the *lens*. An enemy has
one behaviour of its own, plus shared ones for health and drops. You can make a prefab from another and change
a few settings.

Each behaviour declares its settings in Rust (name, kind, range, default, meaning), and the editor draws its
panel from that. This is [ADR 0066](../adr/0066-the-actor-schema.md)'s schema, with real named values in place
of bits packed into 16.

Inside, things live in one list and update in a fixed order, as the port's actors do
([ADR 0007](../adr/0007-actor-ownership.md)). A general entity system would gain us nothing at a few hundred
things, and the original's behaviour depends on the order.

### Facts

A **fact** is a named value the game remembers. Facts replace every kind of flag the original has.

- **Things bring their own.** A chest has `opened`, a switch `on`, an enemy `beaten`. You never hand out
  numbers, and there is no limit of 64 switches or 32 chests to a scene.
- **You name the story's:** `met_zelda`, `eggs_delivered`.
- **Each lasts as long as it should:** in the save for good, until you leave the place, or until you leave the
  room.

### Conditions

One small language is used everywhere something depends on something: when a thing is there, when a gate is
open, which line a person says, which music plays.

```
yard_switch.on
child and time from 18:00 to 21:00
has bow and not gate_guard.paid
room cleared
```

The editor builds these from menus, and you can also type them.

**A gate says when it is open; the switch doesn't tell it to open.** The gate then comes out right after loading
a save, coming back to the room, or adding a second switch. One-time happenings (give an item, start a scene)
are actions, run by conversations, timelines and scripts.

### Places

A **place** is one or more rooms with their shape, collision, lights, sky, music, water and doors. A room's shape
comes from the level builder we have, or from a mesh: the original's rooms, or one of your own from Blender.
What the original does by scene number becomes a setting of the place: its sky, its title card, whether Epona
may enter, which water flows, what Farore's Wind does.

These limits of the original go: 16-bit settings, a room's 19 loaded objects, 124 saved scenes, and ids handed
out by hand. The original's collision allows 8,192 corners a level; a place of one's own may have
65,536 ([ADR 0124](../adr/0124-larger-places-storms-and-events-shown.md)).

### People and conversations

A person is a prefab with ready-made behaviours: stand, walk a path, patrol and catch, follow, look at Link,
sell, trade. What they say is a **conversation** in the project: entries tried from the top, the first whose
condition holds is said. An entry can offer choices, take or give items and set facts. It's typed in the
original's message box, which the port already draws.

### Scripts

For what settings can't say. A script belongs to a thing, a place or a conversation:

```lua
function on_start(me)
  me:play("gDampeRestAnim")
  wait_until(function() return me:near_link(100) end)
  me:say("Who wakes me?")
  world.set("giant_awake", true)
end
```

The language is **Luau**, a kind of Lua made for games, through the `mlua` crate:

- A script can wait in the middle and go on later, which is how boss and event code wants to be written.
- It's built to run other people's code safely, which matters once projects are shared.
- It reloads while the game runs.

Scripts remember nothing across a save; facts do. The bosses of the original start as Rust behaviours moved over
like the enemies, because rewriting them as scripts would risk their timing for no gain. New bosses are scripts
that can use the same pieces: hit areas, health, cameras, phases.

### Cutscenes

A timeline of cues: camera, moves, animations, words, sounds, facts. The original's scripts convert into it. The
cast is ordinary people and props, so the 27 cutscene-only actors mostly disappear.

## 5. The original as a project

`oot_convert` reads the pack made from your ROM and writes a project: every place, thing, conversation and
timeline. An `Obj_Switch` with params 0x0B00 becomes a floor switch with named settings, and the gate that read
flag 0x0B gets the condition `that_switch.on`.

- **What it writes comes from the ROM,** so it goes to your data folder, never into the repo, like the pack.
- **Your project can build on it.** It holds only what you changed or added, and names the original's models,
  textures and sounds without containing them.

### Sharing

A shared project is your folder. The other person's program makes the rest from their ROM. Before that works:

- **An import without the decomp.** Making the pack needs a decomp checkout today. A player should need only
  the ROM. This was already planned (ROADMAP.md, stage E9).
- **A check before sharing** that looks for the original's data in your folder.

Bringing your own ROM keeps the original's *assets* out of what you share. It doesn't settle the *code*: the
movement, camera and enemies are translated from a decompilation of Nintendo's program. Free fan projects are
commonly shared on that footing, but it isn't a guarantee, and it's worth real advice before anything is
published.

## 6. How we know it's right

The port and the kit run the same pad input over the same place, and a tool compares them update by update: Link's
position, speed and action, the camera, health, each thing's position, and what each thing draws.

- **Link alone** must match exactly. The port's scripted runs give the inputs.
- **One thing at a time** (Dampé walking his round, a Keese attacking) must match exactly, from the same random
  numbers.
- **A whole place** can't match exactly forever. All things draw from one stream of random numbers, so one
  deliberate change shifts everything after it. There we check outcomes: the door opened, the chest gave the bow.

The original's bugs are fixed in the kit by default. Each fix is listed ([DIFFERENCES.md](DIFFERENCES.md)), so that a difference is always either
on the list or a mistake. Glitches that players use on purpose are your call when we meet them.

Phases 14 to 20 of the port are built but not yet played by hand ([HAND-TESTS-OWED.md](../HAND-TESTS-OWED.md)). Each
is tested before its content is converted.

## 7. The editor

It grows from an editor of one level into an editor of a project. The level builder, the 3D view, the captured
models, the message box and Play all stay.

| Part | Before | With a world open ([ADR 0111](../adr/0111-the-editor-edits-worlds.md)) |
|---|---|---|
| Document | one level; actors as the original's packed settings | a project: places, prefabs, conversations, facts, scripts |
| Placing | an actor from the original's list | a prefab, with its settings by name |
| Flags | a number picker | nothing to do for most; a page listing every fact, who sets it and who reads it |
| Conditions | - | built from menus, or typed |
| Words | the original's texts, overridden by number | conversations |
| Rooms and doors | planned | doors and exits between places; rooms within one are still to come |
| Scripts | - | opened in VS Code, reloaded as you save |

Your existing level files keep opening, and can be added to a world as places. Their placed actors stay behind for now;
converting them by the census's table is still to come.

## 8. The order of work

Each step ends with something you can play.

1. **A first slice.**
   1. The project format, the world, Link walking in a level from the builder, compared with the port.
   2. Facts, conditions, and the first behaviours: a switch, a gate, a chest, a door, pots, a sign.
   3. Dampé, with conversations.
   4. One enemy, and one scripted thing.
   5. Placing and setting all of it in the editor.
2. **Kokiri Forest and the Deku Tree with Gohma,** converted, edited and played. *Decided on 2026-12-27: we go on.*
   1. Rooms, the doors and passages between them, and where the original's ground leads
      ([ADR 0112](../adr/0112-rooms-doors-between-them-and-ways-out.md)). *Built.*
   2. What lies about: grass, rocks, rupees, signs, flowers, the boulder, chests, things to check. *Built.*
   3. The Deku Tree's parts: webs, platforms, logs, the lift, blocks to push, switches, torches, the wall to bomb;
      and the original's numbered switches turned into conditions as it's converted. *Built.*
   4. The enemies: Deku Babas, Deku Scrubs, Gohma's larvae, Skulltulas, the Octorok. *Built.*
   5. The people and the shop: the Kokiri with Mido, Saria and Fado, their words as conversations, and shops for any of the
      original's keepers, selling what you like. *Built.*
   6. Gohma, for any room: who meets her where, the slab behind him, the heart container and the blue warp. *Built.*
   7. All of it converted together: every way between the eleven places leads back, and every start of all 110 converted places is
      walked from with a random pad without a fault (`tests/walk.rs`). *Built; to be played through by hand.*
3. **A small world of your own.** *Decided on 2026-12-27, with the toolset for shapes ([GEOMETRY.md](GEOMETRY.md)).*
   1. Rooms, and doors and passages between them, in a place you build
      ([ADR 0113](../adr/0113-rooms-in-places-you-build.md)). *Built.*
   2. A trial of the tools for shapes: three of the original's rooms made again, with a first version of carving
      ([ADR 0114](../adr/0114-carved-rooms-and-painted-shade.md); [what it showed](GEOMETRY.md#the-trial)). *Built.*
   3. Materials for dungeons and houses ([ADR 0115](../adr/0115-dungeon-and-house-materials.md)), and a showcase: a valley and
      its dungeon made with the editor's tools alone ([worlds/README.md](../../worlds/README.md)). It grows with every step from
      here on. *Built.*
   4. Your own world. What gets in your way sets the next work.
4. **The rest of the original,** by kind of actor, most used first; the decomp-free import on the way.

**The first slice is done when:**

- Dampé walks, talks and digs in a yard of your own, at noon, for a child and an adult.
- In the converted graveyard he comes only for a child between 18:00 and 21:00, and his walk matches the port's.
- A switch opens a gate, and it's still open after saving and loading, with no number typed anywhere.
- A place holds 100 chests, and each remembers.
- Link matches the port update by update over the scripted moves: running, rolling, ledges, climbing, swimming,
  targeting, the sword.
- You build a yard like it in the editor without help.

## 9. Decisions

All approved on 2026-12-26 ([ADR 0109](../adr/0109-a-general-engine-beside-the-port.md)).

1. **Beside the port, from copies,** and the port frozen. Replaces the refactoring of the ported actors planned in
   [EDITOR-ACTORS.md](../EDITOR-ACTORS.md) (Decisions, 2).
2. **Things made of behaviours with named settings;** named facts; one condition language.
3. **Gates read, switches don't push:** state is described by conditions, and actions are for one-time happenings.
4. **Luau for scripts,** proven in the first slice before anything depends on it. The original's bosses stay Rust.
5. **Projects are folders of JSON and script files,** which name the original's assets and never contain them.
6. **20 updates a second, 4:3 and the N64 renderer,** unchanged.
7. **The original's bugs are fixed by default** and listed.

## 10. What could go wrong

| Risk | What we do |
|---|---|
| Link depends on the port's play state more than he seems to | He goes first, and must match exactly before anything is built on him |
| The 26 behaviours grow so many settings that they're as confusing as the original | Settings cover what the original's actors do; the rest is a script |
| Conversion loses details nobody notices | The comparison runs, and a report of every setting the converter didn't understand |
| It becomes a year of engine work with nothing to play | Every step ends in something played by hand; your own world comes before the rest of the original |
