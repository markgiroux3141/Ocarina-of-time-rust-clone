# 0124: Larger places, a storm that comes nearer, and events that are shown

- **Status:** accepted (2026-12-29), built
- **Date:** 2026-12-29
- **Builds on:** [ADR 0123](0123-rock-carved-from-a-rule.md) (rock carved from a rule), [ADR 0120](0120-the-workshop.md) (the workshop)
- **In the files:** [eng_collision/src/collision.rs](../../crates/engine/eng_collision/src/collision.rs), [kit_play/src/storm.rs](../../crates/kit/kit_play/src/storm.rs),
  [kit_play/src/scripted.rs](../../crates/kit/kit_play/src/scripted.rs), [kit_app/src/session.rs](../../crates/apps/kit_app/src/session.rs), [workshop/underfield/built.py](../../workshop/underfield/built.py)

## Context

The user played Underfield's second version and liked it. Their notes: houses with gaps and other things that looked like placeholders; a bridge heard for
two minutes after it fell; ropes and rolls that vanished without one seeing what happened; and a wish for an eerie manor, where it starts to rain and the colours
change as one comes near.

## Decision

1. **A place may have 65,536 points to walk on.** The original's 8,192 come from its 16-bit corners, whose top three bits are flags. In our memory corners
   are 32 bits wide now, with the same three flags on top. Data read from the ROM goes through the same code and comes out the same.
   **In a file** a place with up to 8,192 points is stored byte for byte as before. Above that, one field more follows with the corners' higher bits.
2. **`air/storm`** drains the colour, turns the sky and lets it rain, more the nearer Link is. It's a thing one places, with a reach, not a setting of the whole place.
3. **`me:hum`** makes a sound for one update. Some of the original's sounds never end by themselves; its own actors ask for them again every frame. Scripts had only
   `me:sound`, which starts one and leaves it.
4. **What an event does is shown.** Each thing cut or shot down has a camera of its own (`world.watch`). `movers.eye` finds its spot when the world is made, by sending rays:
   it stands in the open and sees all that moves. `world.watch` may be called again while it runs, and then it looks elsewhere.
   Nothing vanishes: ropes fall, the prop drops and lies below, the boulder's rubble flies apart and stays.
5. **Houses and props come from the kit of [workshop/buildings](../../workshop/buildings/README.md)**: solid parts and a picture painted for each face, not stretched tiles.
   Designs made for this village are kept there, in `designs/hollow.py`, for other places too.

## After the user played it (2026-12-29, the fourth version)

- **The way to the plain isn't where the manor is.** Farm, windmill and manor went from the plain to a fifth hollow, the howe, at the bottom. A pit with more than one hole at the top
  is cut out of the plain by all its edges (`shape.rims`), not by the longest.
- **What moves must be able to.** The rope bridge used to unroll into the air. Now it hangs by its far end and a falling counterweight hauls it up. Its deck keeps its length all the
  while: each piece works out from the stone's `count` where on the hanging curve it is (`span_bit.luau`), and `taut.luau` is any rope pulled straight between two things.
- **A water box reaches all the way down**, as in the original. The river's on the plain put the ledges behind the falls under water, and Link swam in the air. It ends before them now, and the
  river runs a hand deep over that last stretch.
- **`--spawn` without `--place`** looks in the other places too when the one a new game starts in has no such start.

## Consequences

- Underfield's pit has 20,000 points to walk on and 281,000 triangles. How smoothly it runs is a test by hand.
- A world with a larger place needs a game built after this. An older one can't read it.
- A place still has 32 lights at most. Those over that stay dark, so small lamps on houses are painted, not lit.
