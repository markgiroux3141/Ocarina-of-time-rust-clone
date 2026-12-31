# Places to come

One composed scene of each area the field could lead to, to choose from. They're pictures made in the game, not places to play: one can walk about in them, but nothing happens,
and there's nothing behind the camera.

```
python workshop/concepts/scenes.py                  all of them, three at a time, about twenty minutes
python workshop/concepts/scenes.py kettles          one. DRAFT=1: blurred and quicker. ONLY_SHOT=1: only its picture again
python workshop/concepts/page.py                    out/workshop/concepts/areas.html, to choose from
```

| File | What |
|---|---|
| `vale.py` | Wide country for one picture: a net that's fine in the middle and coarse far off, `at` and `many` for buildings, objects and trees at any size, `cards` for wheat and grass, `mist`, `smoke`, `water`, `folk` |
| `scenes.py` | The scenes |
| `areas.py` | Name, idea, people, trouble and dungeon of each. All of it proposals |
| `page.py` | The page |

## The mountain of the Tor

Where the people of stone live: a road up from the forest through bare rock into the snow, two ideas for the way in, three for the city inside, and the mines. Pictures to choose from, like the others.

```
python workshop/concepts/mountain.py tor_shaft      one scene, two to eight minutes. DRAFT=1: blurred. NO_SHOT=1, ONLY_SHOT=1: only the one half of it
python workshop/concepts/mountain_page.py           out/workshop/concepts/mountain.html, to choose from
scripts\run\world.bat mountain --place tor_shaft    to stand in one
```

Three calls side by side, a scene each, is quickest. The statues are the Tor's own models, so `workshop/creatures` must have been made.

| File | What |
|---|---|
| `heights.py` | A road with a height of its own (`Road`), slopes that go from green to rock to snow (`heights`), rock lit from below (`deep`), falling fire (`pour`), statues out of creatures (`statue`), and what the Tor build: `hold`, `scaffold`, `crane`, `chain`, `furnace`, `wheel`, `bridge` |
| `mountain.py` | The scenes: `tor_foot`, `tor_wood`, `tor_crags`, `tor_mouth`, `tor_gate`, `tor_shaft`, `tor_hung`, `tor_street`, `tor_mines` |
| `mountain_page.py` | The page, with the mountain cut through |
