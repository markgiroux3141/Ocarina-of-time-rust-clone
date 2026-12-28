# Making a world

How to make a world of your own in the editor: draw a place, put things in it, say what they do, and play it. The files
it writes are described in [PROJECT-FORMAT.md](PROJECT-FORMAT.md), but you don't need to open them.

`scripts\run\editor.bat` (menu 147) opens the editor. `scripts\run\editor.bat yard` opens the world `yard` in
`out\worlds`, and `scripts\run\editor.bat showcase` [the showcase](../../worlds/README.md): a valley and its dungeon made with these
tools alone, to play (menu 221), look into and take apart.

## A yard, from nothing

1. **File > New world…** and name it. It has one place, `start`: an open field with somewhere for Link to start.
2. **Draw a wall.** Press R, click its corners, press Enter. PgUp raises it by 20: five times is as high as a gate. Do it
   twice, side by side with 100 between them, and there's a gateway.
3. **Put a gate in it.** Press C, choose *Small bars* and click in the gateway, in the plan or in 3D. The editor warns that
   a gate needs to know when it opens.
4. **Put a floor switch** somewhere in front.
5. **Join them.** Select the gate (V, then click it). Under *Opens when*, choose `switch.on`.
6. **Put Dampé down.** Under *Talks*, type a name for a new conversation and press Enter. Its window opens: write what he
   says, with the message box drawn under it as the game shows it.
7. **Play.** It saves, and Link starts here. Leave the game open and go on editing: it follows.

## The parts of the screen

| Where | What |
|---|---|
| The world's place, at the top (`start ⏷`) | The place being edited, the others to go to, and adding one: a blank one, one of your level files, or one of the original's |
| **World…** | The world's name, and where, when and as whom a new game starts |
| **Story…** | Every fact, who sets it and who asks for it; the conversations and scripts |
| **Place…** | The place's name, light, sky, music, and how it's drawn |
| The warning sign, at the top | What's wrong, with a click to go there |
| ⏷ beside **Play** | Start here or as a new game, as a child or an adult, at what time, with every item |

## Tools for a world

They're beside the ones that draw the ground.

| Key | Tool | What it does |
|---|---|---|
| C | Things | Puts down what's chosen in the list: chests, doors, enemies, people |
| X | Starts | Puts down somewhere Link can start, or come in from another place |
| L | Walk | Draws a path for somebody to walk: click its points, and double-click the last |
| V | Select | Picks any of them. Drag it to move it and drag its handle to turn it. Q and E turn, PgUp and PgDn raise, Ctrl+D duplicates, Del deletes |

- **What stands on the ground stays on it** when you move it, or change the ground under it.
- **Whatever has a name can be renamed**, and everything that names it follows: conditions, doors, conversations. Scripts are
  the one exception, and the editor says which to look at.
- **Undo** goes back through everything, in every place, and past a save.
- **How far something gets is drawn while it's selected,** in light blue: where a ladder comes down to, how far a gate opens, how near
  Link has to come to a spot. *Placement* says how big the thing itself is.

## Saying when

Wherever something depends on something (*Is there*, *Opens when*, *Appears when*, a line's *When*), you choose from a list:
a thing's fact (`switch.on`), one of the story's, day or night, child or adult, what Link has or wears. *and…* and *or…*
add another, and *not* turns one round. The line under it is the same condition as it's written in the file. You can type
there instead.

## Going from place to place

A door's *Leads to*, or an exit's *To*, is a start in another place. Add the place, give it a start where Link should come
in, and turn on *Walking* there if he comes in through a door. A way back is a door of its own.

**A house has a doorway for it.** Select the house and click *Put a door in it*: the door stands where the original's did, and a start
stands before it for the way back. A door, an exit or a start you put near a doorway goes into it by itself, facing out. Hold Alt while you
drag to leave it anywhere else. When you move or turn the house, they go along.

In a place of the original's the ground itself leads out, as it did. *Place…* lists each such piece of ground under *Where
its ground leads*: *Show* finds it, the list says where it goes. Add the place it names, and the way there works, both ways.

## Rooms

A dungeon is a place of several rooms, of which Link is in one at a time. The original's have theirs. In a place you draw:

1. **Start with a room.** Click the place's name at the top, then *Add a place*, and choose *A room*: a closed one with four walls and a
   ceiling. Draw it as you like. (A new world begins outdoors, without one.)
2. **Add another.** Press M and drag out its corners beside the first. It lines up with the rooms that are there and leaves
   the 40 units between them that a door needs.
3. **Put a door between them.** Press C, choose a sliding door or a passage, and click near the wall they share. It goes into
   the wall, turns to face through it, and both walls open for it. Move it and its opening moves along.
4. **Go from room to room** by clicking its number in the plan, or by double-clicking in it. You draw in one at a time; the
   others stay in sight, fainter. Drag a room's number to move the room with everything in it. Right-click the room in the bar at
   the side to name it, change its floor's height or delete it. The others keep their numbers when one is deleted.

If a door can't open the wall (it's too near a corner, or the wall is too low), the warning sign says why.

What you put down belongs to the room whose floor it's on; its *Room* says which, and can be changed. A sliding door or a
passage joins two, *Behind it* and *Before it*. If you turn or move one so that they no longer fit, a button offers the ones it
stands between now.

For a door that opens when everything in a room is beaten, choose `room_3.cleared` as its *Opens when*.

## What it's made of

- **The theme** says what the ground, the walls and the ceiling are, and gives the place its fog. Choose it in *Place…*: the
  outdoor ones first, then *Dungeons, caves and houses*. It holds for every room of the place.
- **Another floor or wall:** select the ground, a ledge or a pool. *Made of* is its floor and *Wall* its own walls. The walls of a
  room are under its ceiling, as *Walls*. The lists have this theme's first, then every other theme's, so a dungeon can have one room of another's.
- **What runs along a wall:** *Edge* is what lies along its top, *Foot* along its bottom: the grass of any of the original's cliffs, moss, a
  frieze, or *none*. They go on every kind of wall, keep their size and follow slopes. Set them for the whole place on its outline
  (under *Walls*), or on one region.
- **One room unlike the others:** select the room's ground. *Style* under *Walls* is what all its walls are, *Made of* under *Ceiling* its
  ceiling: a plastered hall over a brick cellar, in one place.
- **Tall walls:** with *Walls* on *Parts*, as new places are, rock looks the same at any height. The other choices are the older ways.
- **Other colours:** the spots of paint beside a floor's or a wall's name draw it in another place's colours, and *Colours* in the level
  settings does it for the whole place.
- **What grows here:** select the ground, then *Grow something*: sand round the water, moss up the walls, dead grass here and there. *Where* is
  where it starts, *How far* how soon it's gone. With *Paint it*, the brush puts it on and Ctrl takes it off. Where two meet, the
  first in the list wins. Each costs triangles, patches the most.
- **Grow the ground** (level settings, on in new places) lays plain ground in larger pieces, so that it repeats less.
- **Trims come by themselves.** Some walls have a foot or a frieze, which go all round a room with a ceiling.
- **Light and music** are a different matter: those are what the place is *Like*, under *Place…*.

### Your own textures

*Textures…* in the top bar has the world's own. *Draw one…* makes bricks, blocks, planks, layers or cobbles, which you then change. *Bring a
PNG…* copies a picture into the world's `textures` folder; you can also put it there yourself. It's shown at the console's size
and colours, so paint at 32 or 64 pixels a side if you want to say where each one goes.

- Each is a floor and a wall, under *Your own* in the lists. A picture with see-through parts is an *Edge* or a *Foot* instead.
- **Across** is how many units one repeat takes. *Underfoot* is how it sounds and feels to walk on.
- Paint it in another program and save: the editor sees it within a second and makes the places again that use it.
- Deleting one moves its file into the world's `.deleted`. Wherever it was used, the editor says so.

### Your own models

A counter, a bell, a pair of scales: a text file in the world's `models` folder puts it together from boxes and turned outlines
([MODELS.md](MODELS.md)). It's then under K (Props) with the other pieces, and things with a script can have it.

## What to put in it

Press K (Props) for pieces cut from the original's places: houses, trees and bridges, and from its dungeons pillars, statues,
arches, grates, coffins, crystals. A piece of any place can stand in any other.

- **Posts and platforms** stand on the floor, and most can be made larger or smaller. A pillar can be made taller by itself.
- **On walls** (ladders, a lamp, a skeleton) go onto the nearest wall. A ladder or vines reach its top by themselves. A lamp, a
  skeleton or a winged face keeps its size, and PgUp / PgDn raise and lower it.
- **Hanging** ones, as stalactites, hang from the ceiling over the spot you click.
- They only stand there. For bars that open, a torch that burns or a block to push, use Things.

## Carving a room

A drawn room follows its plan. For what a plan can't say (an alcove halfway up a wall, a block with a sloping top, a ceiling that
draws in), carve it: from then on it's its faces, and you shape those in 3D. The plan's tools leave it alone, and only undo
brings the drawing back. So draw what you can first.

1. **Carve it.** Press I and click *Carve this room*. It needs a ceiling.
2. **Push** (1). Drag a wall, the floor or the ceiling in or out. Shift-click picks several, and they go together, joined at the
   corners. With Ctrl a face leaves its neighbours alone and gets new sides.
3. **Draw a panel** (3). Drag a rectangle on a face, or click its corners and press Enter. It's picked and ready to push: into the room
   it's a block or a pillar, back into the wall an alcove. *Open it through* goes all the way to the face behind it, and *Take it across* to the
   one before it: a pillar from the floor to the ceiling.
4. **Move** (2) an edge or a corner to make a slope. It goes level, or up and down with Ctrl. Drop it on another corner to join them.
5. **Cut** (4) a face in two with a click, level or upright. *All the way round* cuts every wall at that height, for a ledge
   round a room.
6. **Paint.** What a picked face is made of is in the panel on the right, with how its texture lies. *From* chooses whose materials
   the list has. A wall is picked with its foot and trim; click it again for the one face.

7. **Edge, foot and growth.** With no face picked, the panel has the room's *Edge* and *Foot* and what grows in it, as for a drawn room.

Everything goes in tens, or in ones with Shift. Turn the view with Alt-drag or the middle button; it goes under the floor too, to see the
ceiling. What would tear the room open isn't done, and the pointer says why.

Doors, passages and everything you put down work in a carved room as in any other.

## What to know

- **A place of the original's** can be looked at and filled, but its ground can't be redrawn. The same goes for a place whose
  model was made outside the editor.
- **Deleting a place** moves its folder into the world's `.deleted` when you save. Nothing is thrown away.
- **Another program changing the files** (VS Code, say) is noticed within a second, and what it wrote is read as a step
  you can undo. If you have unsaved changes too, saving asks which to keep.
- **While the game runs,** what you change is saved as you go.
