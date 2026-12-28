# 0121: People, creatures and bosses of one's own

- **Status:** accepted (2026-12-28), built
- **Date:** 2026-12-28
- **Builds on:** [ADR 0119](0119-a-worlds-own-models.md) (own models and scripts), [ADR 0120](0120-the-workshop.md) (worlds made by code)
- **In the files:** [CREATURES.md](../engine/CREATURES.md), [workshop/creatures](../../workshop/creatures/README.md)

## Context

A world could have rooms, furniture and textures of its own, but whoever stood in it was the original's. A trial on 2026-12-28 made four
creatures by code and had them fight in a copy of the engine. The user liked them, and asked for as many as could be made, then for deformed
ones for the Gullet, then for all of it in the engine. What was missing there: a file with bones and movements, light that takes
a body's painted shade into account, and an enemy whose behaviour is a script.

## Decision

1. **The file is glTF Binary (`models/<name>.glb`).** Every modelling program writes it, it has all that's needed in one file, and a creature made
   by hand in Blender goes the same way as one made by code. It's read as the place is, with no step in between. The reader is our own,
   some 600 lines: it takes the few things the game can show, and says which others it left out.
2. **In the game it's as one of the original's:** bones that only turn, each corner on one bone, movements at 20 pictures a second,
   three 16-bit angles a bone. So everything that moves the original's people moves these: blending, speeds, waiting for the end.
3. **`scripted/enemy` is a third kind beside figure and ground.** What every enemy of the original's does is the engine's: health, the
   weapons' table, the red flash, the pause for the last blow, burning away, what's left behind, counting for a cleared room. When it does what
   is the script's. `me:strike` gives back whether it hit, was blocked or missed, since that's what a fight hangs on.
4. **Colours on corners darken the light** (`G_PAINTED`). The original has either light or colours on a corner, never both. It's one bit no mode of the
   original's uses, so nothing of its own is drawn differently.
5. **`lights/lamp`: light without a torch.** Rooms from the workshop have their light painted on, and a body between two candles stood there black.
   It's the original's point light, which its torches have.
6. **The generators are in `workshop/creatures/`,** apart from the worlds, and put what's asked for into any world's folder. What they make isn't kept in
   the repository.
7. **The behaviour of many is one script with values,** not a script each. Scripts can't share pieces yet, and three scripts with some twenty
   values are easier to get right than forty.

## Consequences

- They have 10,000 to 20,000 triangles, twenty times the original's. The limits of the console don't count here, but the time a picture takes does. Two
  things in the renderer made room for it: triangles of these models share their corners, and all corners go to the graphics card through one
  buffer that's used again. The second helps everything: the Gullet's table went from 29 to 11 ms a picture, a room with seven creatures
  from 27 to 12.
- Bones don't stretch, and joints bend sharply. A model out of Blender with soft weights looks harder here than there.
- More than eight or so in one place get slow. Coarser versions for those far off would help, and aren't there.
- The Gullet has none of them yet: another session is at work on the painted rooms.
