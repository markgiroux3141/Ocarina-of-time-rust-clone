# Races to choose from

A page for a whole people, a dozen or two of them, to choose from. They themselves are in [creatures/](../creatures/README.md).

| Race | What | Where it stands |
|---|---|---|
| `stonefolk` | The Tor: 16 smiths, soldiers and suits of armour, of rock | Kept. They're in `creatures/designs/tors.py` now; only the page is made from here |
| `shoal` | The Shoal: 17 river people, a court, workers, a guard and two from the deep | Kept. They're in `creatures/designs/shoals.py` now; only the pages are made from here |

```
python workshop/races/see.py shoal one gar thermidor       a still of each, in out/workshop/shoal/_look
python workshop/races/see.py shoal two gar                 standing, walking and what it does
python workshop/races/see.py shoal face gar                its face, from two sides
python workshop/races/page.py shoal pictures [gar ...]     the moving pictures; all 17 take a few minutes
python workshop/races/page.py shoal line                   each group beside Link
python workshop/races/page.py shoal page                   out/workshop/shoal/shoal.html
```

**Kinds of face**: `creatures/craft/shoal_faces.py` has each kind as a function that says a design's face differently, and `WHOSE` says who has which:
`river` (dark slanting eyes), `hooded` (the head's colour down over shining eyes) or `shaded` (both in one). Change a name there and make the world again.
`cold`, `gaunt` and `pike` were passed over, but still work. `FACE=cold python workshop/races/see.py shoal face gar` draws one (`FACE=plain`: the first,
smiling ones), and `python workshop/races/choose.py shoal pictures` the three on everybody, on `out/workshop/shoal/faces.html`.

Don't run `pictures` twice at once: each run writes the same list at its end.

**A new race** goes straight into [creatures/](../creatures/README.md), its craft files and its designs both; a name in `FILES` of `craft/roster.py`, and
its voices, words and blows in `craft/sheet.py`. `<race>_page.py` here holds the page's words, groups and colours. The other creatures aren't made again
for it. `python workshop/make.py shoal` makes a hall with one people in it ([shoal/place.py](../shoal/place.py)).
