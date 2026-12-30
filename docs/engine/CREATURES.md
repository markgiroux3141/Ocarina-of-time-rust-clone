# People, creatures and bosses of your own

For someone the original never had. It takes two or three files in the world's folder and one entry in a place:

```text
my_world/
  models/mawk.glb          how it looks and moves
  scripts/hunt.luau        what it does
  places/cave/place.json   where it is
```

```json
{ "id": "mawk", "prefab": "scripted/enemy", "at": [0, 0, -400], "facing": 180,
  "settings": { "model": "own/mawk", "script": "hunt", "health": 3, "hurts": 0.5, "radius": 20, "height": 26 } }
```

- **`scripted/figure`** is for people, animals and whatever else can't be beaten. Link can talk to it if its script has `on_talk`.
- **`scripted/enemy`** can be fought. Link can aim at it, a room counts as cleared once it's beaten, and `mawk.beaten` opens a gate as
  with any other enemy.

[THINGS.md](THINGS.md#scriptedenemy) has all their settings, [SCRIPTS.md](SCRIPTS.md) what a script can do.
[workshop/creatures](../../workshop/creatures/README.md) has 199 to take, with their scripts.

## The file

`models/<name>.glb` is glTF Binary, which Blender writes (*File, Export, glTF 2.0*) and most modelling programs do too. The thing
has it as `"model": "own/<name>"`, at the usual `scale` of 0.01.

| In the file | In the game |
|---|---|
| One unit | One of the game's. An adult Link is about 60 tall; more than 320 from its middle is too large |
| Up is +y, and it looks towards +z | As the standard has it, so Blender's exporter does it by itself |
| Bones | The same bones. A corner goes with the one bone that has most of it, as in the original: joints bend sharply |
| Animations | Its movements, by their names in small letters: `Armature\|Walk` is `walk`. `idle` plays by itself |
| A material's picture and colour | As they are. Pictures must be inside the file. What's cut out of a picture stays cut out, but nothing is half see-through |
| Colours on corners | Darken the picture under the light: shade painted into armpits and folds |
| An unlit material | Always bright: eyes, flames |

It's read when the place is, and again when you save it. `kit check` says what's wrong with it, and what the game can't show: bones that
stretch, corners with two bones.

**How many triangles?** The original's people have 500 to 1000. These may have twenty times that; each one that's near is worked out
anew every picture, so keep it to eight or so in one place, or make them simpler.

## An enemy

It says in its script when it does what. The rest goes as with the original's enemies: it turns red and goes back a step when it's struck,
can't be struck again for half a second, and the game holds its breath for the last blow. Then its script's `on_beaten` runs. If there
is none, its movement `die` plays, if it has one. It burns away and leaves what it `drops`.

| Written | Does |
|---|---|
| `on_hit(me, by, cost)` | Runs when Link strikes it. `cost` is what it lost: 0 if it was guarding, or if that weapon does nothing to it |
| `on_beaten(me)` | Runs once it has lost the last of its health. It's gone when that ends |
| `me:strike(60, 40, 0.3, 1.5, "knock")` | Its blow: reaches 60 before it, 40 wide, for 0.3 seconds; costs one and a half hearts, and knocks Link down. Waits, and gives back `"hit"`, `"blocked"` (Link's shield) or `"missed"`. All but the first can be left out: 40, 0.2, its setting `hurts`, nothing besides. The last is `"knock"`, `"fire"`, `"ice"` or `"shock"` |
| `me:strike(46, 42, 0.4, 1, "knock", function() me:step_to(there, 160, 0) end)` | The same with something to do in every update until it's known how it ended, so that it can throw itself at Link. The blow goes along with it |
| `me:guard(true)` | Weapons bounce off it, until `me:guard(false)` |
| `me:lie_low(true)` | Nobody notices it and nothing touches it: buried, asleep, up on the ceiling. Until `me:lie_low(false)` |
| `me:health()`, `me:heal(2)` | What it has left, and that much more |

Its setting `touch` makes it hurt to walk into, `steady` keeps blows from pushing it.

It comes nearer, lifts its arm for long enough to see it coming, strikes, and has to catch its breath:

```lua
function on_start(me)
	while true do
		if me:link_distance() < 60 then
			me:play_once("raise")
			me:begin("blow")
			me:strike(65, 40)
			me:play("idle")
			wait(1)
		elseif me:near_link(400) and me:sees_link() then
			me:play("walk")
			me:step_to(link:pos(), 50)
			wait()
		else
			me:play("idle")
			wait(0.2)
		end
	end
end
```

What makes a fight a good one is in that example: the blow is announced, it can be blocked or walked away from, and afterwards there's a
moment to strike back.

## Light

People and creatures are lit by the place's light, as Link is, and by what burns near them. Where a room has its light painted on its
walls, that leaves them too dark. Put a **`lights/lamp`** at each candle: it shines on whoever comes near, in its own colour, and Link's
shadow turns with it. There's room for some thirty in a place, the torches included.
