# 0130: A grid for floors and walls, smaller pictures for afar, and a speed check

Date: 2026-12-30. Status: accepted. The user chose the smaller pictures the same day: they're the default since [ADR 0131](0131-for-weaker-machines.md).

## Context

After [ADR 0129](0129-creatures-posed-on-the-card-and-flames-in-one-draw.md) the search for floors and walls went through every surface of a place:
up to 16 ms an update in the field's Steps, a whole picture's time. The user asked what else an engine of today has that ours lacks (levels of
detail, mipmaps, resting animations, culling), and for what's worth it to be done before more places are built.

## Decision

1. **A grid over a place's surfaces** (`eng_collision::grid`). It only says which surfaces can be left out; those that remain are gone through in the
   lists' own order, and where the order or an early end could make a difference the whole list is taken. So the answers are the same as before.
2. **Smaller copies of our own pictures for afar** (`eng_render::mips`), made as they go to the card; no place has to be made again. Materials of our own
   carry `G_AFAR`; the original's never get any. Averaged as light; large pictures of many pieces stop after three halvings; what's cut out keeps its
   share. It began as a trial, off unless F7 was pressed: the original glitters too, so it was a matter of taste.
3. **`python workshop/craft/speed.py WORLD`** (`kit speed`) for every new place, as `flicker.py`.

## Result

On the RTX 3080, at 1920x1440. The game's own work at its slowest: the field 16 -> 0.4 ms. A whole picture, the one that 95 of 100 are quicker than:
the field 2.7 ms, Underfield 5.7, the Whorl 6.8, the Gullet's supper 9.2, the Winding 9 to 11; 60 a second leaves 16.7. 33,000 searches in 11 places of ours
find the same with the grid as without (`kit_app/tests/grid_search.rs`), and Link's movement in six of the original's scenes is the same to the last digit.

With the smaller pictures a slowly moving view glitters 12 to 25% less by the numbers; a large place takes 0.2 to 0.5 s longer to open.

## Left out, having measured

- **Drawing only the part of a place in view:** without the Winding's or Underfield's own shape a picture takes as long as with it.
- **Resting animations far off:** all of them together take 0.03 ms (figures far off already rest, ADR 0128).
- **Hiding people far off:** one would see them come and go, and nothing needs it.
- **Simpler people for afar, compressed pictures:** what's left in the Winding is its people. Only worth it for weaker machines; simpler people were then made for those (ADR 0131).
