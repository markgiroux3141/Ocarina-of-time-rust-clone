# Making a world

How to make a world of your own in the editor: draw a place, put things in it, say what they do, and play it. The files
it writes are described in [PROJECT-FORMAT.md](PROJECT-FORMAT.md), but you don't need to open them.

`scripts\run\editor.bat` (menu 147) opens the editor. `scripts\run\editor.bat yard` opens the world `yard` in
`out\worlds`.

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

## Saying when

Wherever something depends on something (*Is there*, *Opens when*, *Appears when*, a line's *When*), you choose from a list:
a thing's fact (`switch.on`), one of the story's, day or night, child or adult, what Link has or wears. *and…* and *or…*
add another, and *not* turns one round. The line under it is the same condition as it's written in the file. You can type
there instead.

## Going from place to place

A door's *Leads to*, or an exit's *To*, is a start in another place. Add the place, give it a start where Link should come
in, and turn on *Walking* there if he comes in through a door. A way back is a door of its own.

In a place of the original's the ground itself leads out, as it did. *Place…* lists each such piece of ground under *Where
its ground leads*: *Show* finds it, the list says where it goes. Add the place it names, and the way there works, both ways.

## Rooms

A dungeon is a place of several rooms, of which Link is in one at a time. The original's have theirs. In a place you draw:

1. **Start with a room.** Add a place and choose *A room*: a closed one with four walls. Draw it as you like.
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

## What to know

- **A place of the original's** can be looked at and filled, but its ground can't be redrawn. The same goes for a place whose
  model was made outside the editor.
- **Deleting a place** moves its folder into the world's `.deleted` when you save. Nothing is thrown away.
- **Another program changing the files** (VS Code, say) is noticed within a second, and what it wrote is read as a step
  you can undo. If you have unsaved changes too, saving asks which to keep.
- **While the game runs,** what you change is saved as you go.
