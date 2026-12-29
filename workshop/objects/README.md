# Objects by code

185 things to furnish a place with: chests, tables, seats, shelves, beds, lights, tools, instruments and pictures, what stands in a yard, and what one would rather not find.
All of it is made out of numbers in Python and reads nothing of the original's. They're built from the same kit as the [buildings](../buildings/README.md) and take the light, dirt and damp of the place they stand in.

```
python workshop/objects/world.py                   makes out/worlds/objects, the storehouse. About four minutes
python workshop/objects/world.py study             one place of it
scripts\run\world.bat objects                      walks through it, --place crypt starts elsewhere
python workshop/objects/page.py                    out/workshop/objects/gallery.html, to pick from
python workshop/objects/studio.py s.png chest desk one or more by themselves, from the game, without a window (YARD=1: on grass)
python workshop/objects/try_works.py out/worlds/objects w.png store dark      Link uses everything there that works: before and after
```

The yard has a door to a hall for each group (`store`, `tables`, `seats`, `shelves`, `beds`, `lights`, `work`, `play`, `dark`) and to five furnished rooms (`kitchen`, `study`, `den`, `tide`, `crypt`).

## Using one

```python
from objects.roster import make
s.put(make('desk'), (24, 0, -96), turn=180, name='desk')       # s: a Site, as for a building; it may be indoors or out
s.put(make('crystalball'), (-110, 27, 20), name='ball')        # it's for a table: put it as high as the table is
s.put(make('landscape'), (-196, 76, 96), turn=90, name='hills')      # on a wall: its back at the wall
s.put(make('chandelier_'), (0, 146, 20), name='light')         # from a ceiling: it hangs down from there
```

`make(n).on` is `'table'`, `'wall'` or `'ceiling'`; without it, it stands on the floor. Its front looks to +z. [world.py](world.py) has the five rooms as lists of name, place and turn: the quickest way to furnish one.

## What works

A part that moves is a model of its own with a script from [scripts/](scripts). They go into the world with it.

| Script | What it does | On |
|---|---|---|
| `open` | A lid that opens when Link asks it to, gives what's in it once, and stays open | chests, trunk, casket, sarcophagus |
| | The action button says what it is: `me:button("open")` in the script, or `"grab"`, `"check"` ([SCRIPTS.md](../../docs/engine/SCRIPTS.md)). An open lid reaches further back than the chest: `bounds` in [studio.py](studio.py) counts that in, so keep that far from the wall | |
| `door` | Opens and shuts; the other door follows | wardrobe, iron maiden |
| `break` | Goes to pieces when struck, and drops something | barrel, crate, pots |
| `struck`, `rock` | Struck, it sounds and swings, less and less. `rock` alone swings by itself, or when Link's near | gong, bell, training dummy; cradle, rocking chair, washing |
| `pull`, `blade` | A handle, and what falls when it's pulled | guillotine |
| `watch` | Turns to Link, but only while nobody's looking | gargoyle, doll |
| `turn`, `spin`, `roll`, `breathe` | Go round, or breathe, by themselves | globe, orrery, weathervane, spinning wheel, spit, pod |

What a chest gives and a pot drops is in its design: `gives='red_rupee'`, `drops='green_rupee'`, by the names scripts use.
Lids and doors that move cast no painted shade, or the dark they made would stay behind when they're open.

## Making one

```python
def stool3():
    """for milking"""
    b = Thing(1307); b.cyl(0, 12, 0, 9, 2.4, pal='pale'); [b.leg(x, z, 12, pal='oak') for x, z in ((0, 7), (-6, -4), (6, -4))]; b.box(-7, 0, -7, 7, 14, 7); return b
```

`q = b.part('lid', (0, 20, -14), 'open', dict(radius=30, height=30), gives='red_rupee')` gives a second `Thing` about that point, to build the lid in. A part that hangs from high up is hit
only above that point: put a `struck` part at the height of a sword and let the hanging one listen to it (`by='~clapper'`).

| File | What |
|---|---|
| [kit.py](kit.py) | `Thing`: boxes, rods, pipes, legs, cushions, hoops, candles; and small things to lay about: books, bottles, plates, bread, skulls |
| [skins3.py](skins3.py) | What they're made of: metal, carved wood, leather, glass, brocade, pages, pictures, straw … |
| [designs/](designs) | The objects by group |
| [sheet.py](sheet.py) | Name, group, what it suits and a line about each |
