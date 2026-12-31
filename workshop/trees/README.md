# Trees

Trees grown from a seed (2026-12-31). They stand in the field's Steps, Underfield, Ringstead, and on the Hold's mile, shelf and snow road.

| File | What |
|---|---|
| `foliage.py` | One picture for each look: its bark and its sprays (leaves, needles, bare twigs) |
| `grow.py` | The trees: `KINDS` has oak, ash, field, spruce, tall, snowy, autumn, dead and pollard. The same seed grows the same tree |
| `stock.py` | Three models of each tree for the game, and `Wood`, which says where they stand |
| `eye.py` | Looks at trees without the game: `python workshop/trees/eye.py OUT.png oak:1 spruce:2` |
| `try_.py` | Makes the trial's world: `python workshop/trees/try_.py`, then `scripts\run\world.bat trees --place field` |
| `feet.py` | Says which trees hang in the air: `python workshop/trees/feet.py field steps` |
| `shots.py` | Pictures of that world in the game, side by side |

## How they're made

- **A crown is sprays, not a ball.** Limbs grow and fork; round each end lie sprays like shingles, their lower ends lifted off. Those that would be
  inside another part of the crown are left out, so its parts run into each other. Inside are a few more, darker.
- **A spruce is single boughs,** each at a height and to a side of its own, hanging down on both sides of its stem. Two that touch reach between each other.
- **Dead trees fork** down to twigs, which are a cut-out picture. The willow by Ringstead's gate (`pollard`) has crooked limbs now, not upright sticks.

## Near and far

Every tree has three models: the whole one, one with about a third of its triangles, and two crossed cards with its portrait. The place's
`level.json` lists where they stand (`copies`, [copies.rs](../../crates/kit/kit_world/src/copies.rs)); the game picks one for each by its distance.
A tree has one material, so all of one kind are drawn in one go. What Link bumps into is in the place's own shape. One gives way
to the next in half a second (`Wood.fade` for another time), a little farther off going away than coming back ([ADR 0132](../../docs/adr/0132-trees-as-copies-that-give-way-to-lighter-ones.md)). To
look at that alone: `scripts\run\world.bat trees --place fade`, or `--spawn near`.

**The light on a tree is painted,** so turn one by no more than some 40 degrees; there are several seeds of each instead.

## In a place

| Place | How |
|---|---|
| One whose light is in its corners or one large picture (the field) | `Wood.plant` for each, `Wood.trunks` for what one bumps into, `level.save(..., **w.k)`. `marks.shaded` paints the shade under them |
| One that's painted chart by chart (Ringstead, `buildings/site.py`) | Also `cast`: the same tree as shapes nobody sees, which throw its shadow and stop Link |
| The Hold's roads | `hold/grown.py` does both, and turns the trees so that their painted light comes from that place's sun |
| Another place that's in this one as well | `Wood.bring` takes its trees along |

**A tree that's something special** (a house, a landmark) has its trunk, limbs, doors and stairs made by hand, as Underfield's old tree has. Only its leaves
come from here: `crown` takes a list of (middle, radius, flatness), the parts of the crown, and `Wood.own` hangs it on.
