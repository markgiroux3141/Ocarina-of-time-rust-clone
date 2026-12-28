# 0120: Worlds made by code, beside the editor

- **Status:** accepted (2026-12-28), built
- **Date:** 2026-12-28
- **Builds on:** [ADR 0109](0109-a-general-engine-beside-the-port.md) (the engine), [ADR 0118](0118-colours-growth-and-a-worlds-own-textures.md) (own textures),
  [ADR 0119](0119-a-worlds-own-models.md) (own models)
- **In the files:** [workshop/README.md](../../workshop/README.md)

## Context

Four trials on 2026-12-28 made textures from numbers alone: first small repeating ones, then a picture for each face of a room that knows the
room's shape (corners, damp, wear, lamps), then a whole level made that way, the Gullet, with statues, machines and enemies' faces out
of the same code. The user played it and wants to build with it: they describe, Claude builds. The code lay in `out/`, which isn't in the
repository, and a good part of it knew only the Gullet.

[TEXTURES.md](../engine/TEXTURES.md) kept to the console's limits, and its tools are the editor's. Neither holds here: only our own engine plays these worlds.

## Decision

1. **Such worlds are made by Python in `workshop/`, not by the editor.** The editor stays, and grows on its own. It doesn't have to open,
   show or change what the workshop makes, and the workshop doesn't wait for it.
2. **The game doesn't know the difference.** The workshop writes the files the game already reads: `level.json` with its textures, `place.json`,
   models and scripts. No engine code came with it.
3. **What any world can use is apart from what one world is:** `craft/` and `<world>/`. A world says what's special about its places in one
   object, `Place`.
4. **Every face has its own picture, with its light in it.** Repeating textures can't have damp in one corner. It costs memory: 5 to 12 MB of
   PNGs a place. The texels stay about as large as the original's (two units), and the picture stays in its style.
5. **What's made isn't kept in the repository,** only what makes it. The same code gives the same world, to the byte.
6. **None of the original's pictures go into it,** so what's painted here could be shared. Things that borrow the original's models or
   sounds still need the player's ROM.

## Consequences

- Whoever wants the Gullet from a fresh copy needs Python, and a quarter of an hour.
- The Weighhouse is an editor world today. Whether its rooms get painted here too is to be judged on one of them.
- Faces must be flat and square to the axes to be painted this way. Everything else is a mesh with light at its corners.
- Moving `craft/` was checked by making the Gullet again from nothing and comparing it with the one that was played.
- A change in `core.py` or `mats.py` paints everything again.
