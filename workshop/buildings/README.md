# Buildings by code

Twenty-eight buildings one can go into, from a gravedigger's hut to a castle, and what stands between them: trees, wells, graves, coral, falling water.
All of it is made out of numbers in Python and reads nothing of the original's. The first twelve were kept as they are (2026-12-28). How assets like these could be kept is in [ASSETS.md](../../docs/engine/ASSETS.md).

```
python workshop/buildings/world.py                 makes out/worlds/buildings: nine countries, twenty-nine insides. About ten minutes
python workshop/buildings/world.py marsh           one place of it, about a minute
scripts\run\world.bat buildings                    walks through it, --place forest starts elsewhere
python workshop/buildings/page.py                  out/workshop/buildings/gallery.html, to pick from
python workshop/buildings/snap.py s.png cottage cottage_in      one or more by themselves, from the game, without a window
```

`village`, `city`, `forest`, `marsh`, `mire`, `graveyard`, `mountain`, `falls` and `desert` lead to each other in a ring. The cottage in the mountains is the one in the village.

## Using one

```python
from buildings.site import Site
from buildings.sheet import make
s = Site('village', sun=(.45, .85, .55), weather=dict(moss=.3))      # moss, sand, snow, damp, grime, green: 0 to 1
s.put(make('cottage'), (0, 0, -300), turn=15, name='mill')           # its door leads to mill_inside.door
s.write('out/worlds/mine', like='kakariko_village')
i = Site('mill_inside', inside=True, sun=None)
i.put(make('cottage_in'), name='door', to='village.mill'); i.write('out/worlds/mine', like='links_house')
```

[lands.py](lands.py) makes ground to stand on: ways, hills, a pond, gaps to other places, and `scatter` for trees.

## Making one

A building is a function that gives a `Build`. It stands on y = 0 and its front looks to +z.

```python
def hut():
    b = Build(1)
    b.wall((-60, 60), (60, 60), 0, 110, 'plaster', holes=[(30, 0, 60, 100)])     # as one looks at it, left to right
    b.doorway((0, 0, 60))                                                        # 60 wide, 100 high, as the game's doors are
    chimney(b, ...); lantern(b, (40, 90, 66)); return b
```

| File | What |
|---|---|
| [form.py](form.py) | Walls, roofs, beams, tubes, turned shapes, doorways. Each is a *chart*: one piece of surface with a picture of its own |
| [skins.py](skins.py) | What they're made of: bark, thatch, shingles, plaster, rubble, cloth … A function from a point to a colour and a height |
| [skins2.py](skins2.py) | More of them: marble, pearl, shell, coral, stained glass, flesh, and water that falls |
| [parts.py](parts.py), [rooms.py](rooms.py) | Windows, chimneys, steps, barrels; hearths, beds, tables |
| [great.py](great.py) | What large buildings need: towers, battlements, arches, tall windows, banners, waterfalls |
| [designs/](designs) | The buildings by country, `insides.py` and `halls.py` for their rooms, `nature.py`, `yard.py` |
| [sheet.py](sheet.py) | Name, kind and tags of each |
| [site.py](site.py) | Puts them together, works out light, dirt and moss, and writes the place |

- A place holds at most 8,192 solid points; `site.py` says how many there are.
- `make('castle').low()` leaves out what's too high to be bumped into: a castle costs 430 points in place of 1,440.
- `falls(b, a, c, y0, y1)` is water that moves. `flow=(right, down)` on any chart does the same.
- `b.mover(name, build, at, script)` is for what moves, as the windmill's sails do.
- Seen from inside, a turned shape's outline goes from the wall inwards. If a ceiling isn't there, it's the wrong way round.
