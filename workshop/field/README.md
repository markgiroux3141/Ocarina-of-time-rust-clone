# The field above Underfield: three sketches

Which outline the field should have, before any of it is really built. Each is a place to walk through, with the finished pit in its middle; people, doors and
events of Underfield aren't in them. The landmarks are stand-ins of the right size in the right place, some borrowed from [workshop/buildings](../buildings/README.md).

```
python workshop/make.py field                 makes all three (after Underfield itself). DRAFT=1 in under a minute, blurred
scripts\run\world.bat field --place wheel     or crook, or steps
python workshop/field/map.py MAP.png wheel    its map, after make.py
```

| Place | Outline |
|---|---|
| `wheel` | A round bowl with the pit as its hub. Every landmark can be seen from nearly everywhere |
| `crook` | Two arms bent round a ridge. The mountains stand over the ridge from the start, but the way to them goes round |
| `steps` | Three shelves, 900 apart, from the mountains down to the sea. The river falls from one to the next, goes into the pit, and comes out warm under the lowest |

Starts, with `--spawn`: `gate` (out of Underfield), `turn` (just past it, facing the mountains), `ring`, and one near the end of each road: `mountains`, `town`,
`wood`, `sea`, `marsh`, `desert`.

## Ringstead in the Steps

**`steps` is the field's outline** (decided 2026-12-29); the other two stay as sketches. In it the town is the real one: [Ringstead](../ringstead/README.md) stands on the lower step and one walks up to it, over its bridge and in at its doors. The colour goes and the rain comes by degrees
on the way (`air/storm`, its reach in `seat.py`). `above` starts at the top of the step, looking down on it; `ringstead` on its road.

It's taken from `out/worlds/ringstead` as it was last made, so after changing the town: `python workshop/ringstead/place.py`, then `python workshop/make.py field steps`. If only people or words changed,
`python workshop/make.py field steps things` is enough. For the town to stand elsewhere, or in another outline, give that outline a `seat` in `lands.py`, room of 4,100 by 5,100 round it, and roads that lead to it.

What lies [under the church](../ringstead/README.md#under-the-church) comes with it: the open grave leads down, and once the King sleeps the rain here thins too.

What's walked on there is coarser than what's seen (`firm`), and the pit's houses and the trees are only outlines to bump into: a place can have 65,536 solid triangles at most.

The names, and where everything lies but the pit, its gate, its river and the stone ring, are proposals.

## The Tor in the Steps

The north road ends at a stone gate, and behind it lies all of [the Hold](../hold/BACKLOG.md): the mile, the shelf, the snow, the Grin and the city. One walks there and back. `--spawn mountains` starts on the road before the gate, `tor` just out of it.

The Hold's places are copied from `out/worlds/hold` as they were last made, so after changing one of them: `python workshop/make.py field steps things`. Where a script there has the name of another one here, it's brought in as `hold_...`.

| File | What |
|---|---|
| `lands.py` | The three outlines, roads, rivers and neighbours, and `ground(x, z)`, how high it is anywhere |
| `net.py` | The triangles. It keeps a copy of the pit in `out/workshop/field/pit`; delete that to take a newer one |
| `coat.py` | The ground's two pictures: a finer one for the field, a coarser one for the rest |
| `marks.py` | Landmarks, trees, grass and water |
| `seat.py` | Ringstead in the field: the land that comes down to it, the ground's picture going over into the field's, its people and doors, the weather |
| `north.py` | The Tor: the hill cut for the tunnel, the gate (painted by `workshop/hold/fieldgate.py`), the Hold's places, and the Grin on the mountain |
| `grin.py` | The Grin as one picture, from straight ahead |
| `place.py` | Puts it together. `sees` and `haze` in its place.json are what lets one see 32,000 far |
| `map.py` | The maps |
