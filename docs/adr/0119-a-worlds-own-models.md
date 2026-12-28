# 0119: A world's own models, a room's own walls, and what a machine needs of a script

- **Status:** accepted (2026-12-28), built
- **Date:** 2026-12-28
- **Builds on:** [ADR 0116](0116-doorways-reaches-and-dungeon-pieces.md) (pieces), [ADR 0118](0118-colours-growth-and-a-worlds-own-textures.md) (own textures),
  [SCRIPTS.md](../engine/SCRIPTS.md)
- **In the files:** [MODELS.md](../engine/MODELS.md), `overworld/src/models.rs`, `kit_play/src/scripted.rs`

## Context

The Weighhouse ([worlds/README.md](../../worlds/README.md#the-weighhouse)) is the first dungeon here that isn't made of the original's parts. Its heart is a pair
of scales as high as the hall, and the original has none. Pieces cut from its places can't be taken apart, a thing with a
script could only look like something of the original's, and one place had one kind of wall for all its rooms.

## Decision

1. **A model is a text file of simple solids:** boxes, outlines turned round, crossed pictures for chains. That's how most of the original's
   furniture is made, it can be written by hand and compared line by line, and nothing in it is anyone else's. It isn't a
   modelling program: a model made in one has no way in yet.
2. **One file, two uses.** As `own:<name>` it's a piece like the kit's and becomes part of the place's mesh. As `own/<name>` it's a model and a
   collision that a thing with a script has.
3. **Its light is painted on when it's made,** with one fixed light. The room's shade isn't laid over it.
4. **Its materials are the places' own:** any style of any theme, in any theme's colours, and the world's textures. A colour over it makes light and
   dark wood of one picture.
5. **A picture can be made for a face.** The first version laid tiling materials over everything, and after the first playtest
   the furniture was found to look generic, rightly: the original paints each thing. So a part says how often its picture goes over a face
   (`fit`), each face can have its own (`faces`), half or a quarter can be mirrored, and a model gets darker towards its foot
   (`grounded`). There's no free unwrapping: with a picture for each face of simple solids there's nothing it would add but work.
6. **A room can say what its walls and its ceiling are** (`outline.walls`, `outline.ceiling_of`). Its regions' edges still say their own.
7. **Scripts got what a machine needs:** where another thing is, leaning, dust and fire, a shaken picture, a look from elsewhere, and what a blow was
   struck with. A script with `world.watch` goes on while the picture is elsewhere, since what's shown is what it does.
8. **A new game says what Link has:** `start.hearts` and `start.has`. `all_items` was the only other way to start with a bow, and it's the original's
   debug save, with eight keys for every dungeon. It gives no keys, maps or compasses any more.

## Consequences

- The great scales are four scripts of 20 to 60 lines that only know facts and each other's places. The rest of the dungeon asks
  `pan_w.count = -1` in a door's condition.
- What's made of a model holds the ROM's textures, so `worlds/*/models/*/` isn't in the repository, like a place's `model/`.
- The editor shows own models as pieces, but not yet on things (BACKLOG #122).
- There's no editing of models in the editor: a text file, saved, is seen within a second.
- `kit play --picture` takes `--from` and `--towards`, to look at a room from anywhere without a window.
