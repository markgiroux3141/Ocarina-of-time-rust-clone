# Scripts

For what no setting says. A script is a file in the project's `scripts` folder, written in
[Luau](https://luau.org), and a thing has it as its setting `script`:

```json
{ "id": "giant", "prefab": "scripted/figure", "at": [0, 0, -400],
  "settings": { "script": "giant", "model": "object_tk/gDampeSkel", "scale": 0.03, "radius": 60 } }
```

```lua
-- scripts/giant.luau
function on_start(me)
	me:play("gDampeRestAnim")
	wait_until(function() return me:near_link(150) end)
	me:say("Who wakes me?")
	if me:ask("Shall I open the gate?", { "Yes", "No" }) == 1 then
		me:set("on", true)
	end
end
```

Any gate with `"opens_when": "giant.on"` now opens, and stays open in a saved game.

There are three things to give a script to ([THINGS.md](THINGS.md) has their settings):

- **`scripted/figure`**: a person, a statue, a creature. Without a `model` there's nothing to see, for a script that
  only watches something.
- **`scripted/enemy`**: a creature that can be fought and beaten. [CREATURES.md](CREATURES.md) has what only it can do.
- **`scripted/ground`**: something Link can stand on: a lift, a bridge, a wall that moves.

`kit find owl` lists the original's models, animations, shapes and sounds with "owl" in their name. A model can also be one
of your own, `own/<name>`: put together from solids ([MODELS.md](MODELS.md)), with `"scale": 1`, or a creature with bones out of a `.glb`
([CREATURES.md](CREATURES.md)).

## When it runs

| Function | Called |
|---|---|
| `on_start(me)` | Once, when the thing is there: as Link comes into the place, or its `when` begins to hold |
| `on_talk(me)` | When Link talks to it. Without this function he can't |
| `on_hit(me, by)` | When one of Link's weapons strikes it (figures and enemies). `by` says what with: `"sword"`, `"arrow"`, `"fire"`, `"ice"`, `"light"`, `"hammer"`, `"bomb"`, `"hookshot"`, `"slingshot"`, `"boomerang"`, `"stick"`, `"nut"`, or `"something"`. An arrow through a flame is `"fire"` |
| `on_song(me, song)` | When Link has played a song through, wherever he is in the place, and also when he has just learnt it: `"lullaby"`, `"time"`, `"storms"` and so on, by the names in [PROJECT-FORMAT.md](PROJECT-FORMAT.md#songs-of-your-own) |

Each can wait halfway while the others go on. One that hasn't ended isn't called again until it has.

## Waiting

| Written | Does |
|---|---|
| `wait(1.5)` | Waits a second and a half |
| `wait()` | Until the next update; there are 20 a second |
| `wait_until(function() return me:near_link(100) end)` | Until that holds |

A loop that goes on needs a `wait()` in it. One without is stopped after a moment, and the screen says where.

## The thing itself

| Written | Does |
|---|---|
| `me:say("Hello.\nLink!")` | Says it, and waits until Link has read it. Words are as in a conversation: an empty line starts a new box |
| `me:ask("Well?", { "Yes", "No" })` | Says it with two or three answers; gives back which one, from 1 |
| `me:give("bow")` | Gives Link an item, the original's or [your own](PROJECT-FORMAT.md#items-of-your-own), and waits until he has seen it |
| `me:teach("lullaby", 95)` | Once Link takes out an ocarina within 95 of it, he's shown the song and plays it back. Waits until he knows it |
| `me:drop("blue_rupee")` | Drops something where it stands. `me:drop("blue_rupee", p)`: at `p` instead, over a counter for one |
| `me:play("gOwlPerchAnim")` | Moves so, over and over. `me:play("walk", 2)` is twice as fast, 0 stands still in the middle of it. An animation out of another file than its model's is written with the file |
| `me:play_once("gDampeDigAnim")` | Moves so once, and waits until that's done |
| `me:begin("blow")` | Moves so once, and the script goes on meanwhile. It goes over into it from how it stands, within three updates; only one begun as another has just ended follows on at once |
| `me:sound("NA_SE_EN_OWL_FLUTTER")` | Makes a sound |
| `me:body(-110, 0)` | Where its body begins and ends, counted up from its spot, for what doesn't stand on it: this one hangs. Without it, from 0 to its setting `height` |
| `me:hum("NA_SE_EV_BRIDGE_OPEN")` | Makes a sound that goes on, for this update only: call it every update for as long as it's to be heard. The original has some that never end by themselves (a bridge being let down, a block being pushed, rock sliding); with `me:sound` they'd go on for minutes |
| `me:note("left", 260, 0.97)` | Holds a note of the ocarina, named by its button (`a down right left up`): heard as far as 260 off, bent to 0.97 of its pitch. It sounds until the next one. `me:note()` stops |
| `me:pos()`, `me:home()` | Where it is, and where it was placed |
| `me:facing()` | Which way it looks, in degrees as in `place.json` |
| `me:put(there)`, `me:face(90)` | It's there, or looks that way, at once. `me:face(link:pos())` faces a point |
| `me:walk_to(there, 60)` | Goes there, 60 units a second, turning that way, and waits until it's there. Gives back `false` if something is in the way for a second |
| `me:go_to(there, 60)` | The same without turning: for lifts |
| `me:step_to(there, 60, 180)` | Goes and turns that way for one update only, 60 units and 180 degrees a second, and gives back how far it still is. For following Link, with a `wait()` after it |
| `me:turn_to(180, 90)` | Turns that way, 90 degrees a second, and waits until it has. A point will do too |
| `me:near_link(100)`, `me:link_distance()` | Whether Link is nearer than that, and how far he is |
| `me:sees_link()`, `me:seen()` | Whether no wall is between them, and whether any of it is in the picture. So it can move only while nobody looks |
| `me:path()` | The points of its setting `path`, in order |
| `me:show(false)`, `me:scale(0.02)` | Unseen, its shadow too (but still there); another size, or one for each way: `me:scale(vector.create(1, 0.5, 1))` |
| `me:fade(0.5)` | How much there is of what one sees through in a model of your own (its materials whose `alpha` is `blend`), from 0 to 1: water that rises, or clears. What's solid stays as it is |
| `me:look("En_Go2/eye1_mouth0")` | Draws it with that face, for a person of the original's whose eyes and mouth are pictures it swaps (without one they're garbled). The names are those its actor uses: a Goron has `En_Go2/eye0_mouth0` to `eye3_mouth1`, eyes shut, open, half open and shut tight, mouth plain or smiling |
| `me:joint(17)` | Where one of its joints is just now, counted from 1 as the original counts its limbs, if its model has bones. For what it wears or holds: another thing can be put there every update. A Goron's 10 is his chest and 17 his head |
| `me:tilt(0, 10)` | Leans so many degrees forward, and to its right, until told otherwise |
| `me:button("open")` | What the A button says when Link stands before it, in place of "Speak": `"open"`, `"check"`, `"grab"`, `"enter"`, `"climb"`, `"drop"`, `"stop"` or `"speak"` |
| `me:link_on()` | Whether Link stands on it (`scripted/ground`) |
| `me:effect("dust")` | A puff of `"dust"`, a flame (`"fire"`), a `"splash"`, or `"sparks"` as off hot iron. Where and how large if you say: `me:effect("fire", me:pos(), 0.5)` |
| `me:remove()` | It's gone, until Link comes into the place again |
| `me:get("count")`, `me:set("count", 3)` | Its own two facts, `on` and `count`, which mean whatever the script wants. `on` comes back as 1 or 0, and 0 counts as true in Luau, so ask `me:get("on") == 1` |
| `me.values` | What its setting `values` holds: with `"values": { "speed": 80 }`, `me.values.speed` is 80. So one script does for many things. Lists and tables can be inside one another, as deep as you like: `"lines": [{ "says": "One?", "answers": ["Yes", "No"] }]` is `me.values.lines[1].answers[2]` |

## Link and the world

| Written | Does |
|---|---|
| `link:pos()`, `link:facing()` | Where he is and which way he looks |
| `link:shield()` | Which way his shield faces, while he holds it up: he can turn it a little without turning himself. What comes off it goes that way in the original |
| `link:hurt(0.5)` | Takes half a heart and pushes him away from the thing, unless nothing could hurt him just then (as he comes in, or blinks) |
| `link:take("clock_key")` | Takes one of [your own items](PROJECT-FORMAT.md#items-of-your-own) from him. `true` if he had it. The original's can't be taken |
| `link:pay(20)` | Takes 20 Rupees from him, counted down as in a shop. `true` if he had as many; if not, he keeps what he has |
| `link:go_to("cave.mouth")` | Leads him to another place, at that spawn, or `"cave"` for its `start` (or its first). The picture darkens as at an `exits/box`; `link:go_to("cave", "white")` goes through white. The script ends here: nothing after it runs |
| `world.is("night and has bombs")` | Whether a [condition](PROJECT-FORMAT.md#conditions) holds, with everything conditions can ask |
| `world.get("eggs")`, `world.set("eggs", 3)` | A fact, by the name a condition here would use: `eggs`, `switch.on`, `cave.chest.opened`. `true` and `false` are 1 and 0 |
| `world.sound("NA_SE_SY_CORRECT_CHIME")` | A sound that comes from nowhere |
| `world.where("gate")` | Where another thing of this place is, by its id; `nil` if it isn't there now. So a beam can follow two pans. `world.where("goron", 17)` is where that joint of it is (`me:joint`), for a collar round its neck |
| `world.music("boss")` | Plays that instead of the place's own music, and the music of enemies near stays away: `boss`, `fire_boss`, `mini_boss`, `boss_clear` (once, as a boss falls) or `none`. `world.music()` gives the place its own back, and so does coming in again |
| `world.shake(5, 0.5)` | Shakes the picture: how hard, 1 to 10, and for how many seconds |
| `world.watch(from, at, 3)` | Shows the game from one point towards another for 3 seconds, with Link held still. The script goes on meanwhile, so it can make what's to be seen happen. Called again before the time is up, it looks from the new point instead |
| `world.dark(2.5)` | Everything goes dark for so long, as if Link shut his eyes, and light again. What changes meanwhile isn't seen. Words can still be read. In `on_talk` Link is held anyway; elsewhere he can walk on |

Places and directions are Luau's own vectors: `vector.create(0, 100, 0)`, `p.x`, `a + b`, `p * 2`,
`vector.magnitude(p)`. The rest of the language is there too: `math`, `string`, `table`.

A lift that goes up and down:

```lua
function on_start(me)
	local down = me:home()
	local up = down + vector.create(0, 200, 0)
	while true do
		me:go_to(up, 80)
		wait(2)
		me:go_to(down, 80)
		wait(2)
	end
end
```

Someone on a round, who stops when he's struck:

```lua
local cross = false

function on_start(me)
	while not cross do
		for _, point in me:path() do
			me:walk_to(point, 50)
			wait(1)
		end
	end
end

function on_hit(me)
	cross = true
	me:say("That's quite enough!")
end
```

## Good to know

- **Save the file and it runs.** The place starts again with the new script, with Link where he stood.
- **What's wrong is on the screen,** with the script's file and line. `kit check` finds spelling mistakes in the language
  and the functions' names without playing, and the names in quotes in `link:go_to("cave.mouth")`, `link:take` and `me:give`. What a script gets wrong as it runs is said then, and the thing does nothing more.
- **`print(...)`** writes to the window `kit` was started from.
- **A script remembers nothing** once Link leaves the place or closes the game. What's to last is a fact.
- **It can't harm the computer it runs on:** no files, no network, no other programs, so projects can be shared.
- **It runs wherever Link looks,** but not while the game stands still: in the pause menu, or while Link talks to someone else.
- **Some models come out black.** The original gives them their textures as it draws them. Most don't have that.

## What isn't there yet

- Scripts for a place or a conversation, and for things that have a behaviour already.
- Making new things, sharing pieces between scripts.
