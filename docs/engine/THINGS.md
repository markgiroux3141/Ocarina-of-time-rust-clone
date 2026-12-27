# Things to place

Everything a project can place, as `kit things` prints it (written by the test
`crates/apps/kit_app/tests/things_page.rs`; change the kit, not this page). How they're written in a place's file is
in [PROJECT-FORMAT.md](PROJECT-FORMAT.md).

## switches/floor

- `switches/floor`: a switch in the floor that Link steps on

Its fact `on`: it's on.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `works` | `"once"`, `"toggle"`, `"held"` | `"once"` | Once: it stays on; toggle: each step turns it on or off; held: on while something stands on it |
| `lasts` | a number from 0.5 to 600 | none | Seconds until it goes off by itself, ticking (with "works": "once") |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's worked |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## switches/rusty

- `switches/rusty`: a rusty switch in the floor that the hammer works

Its fact `on`: it's on.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `lasts` | a number from 0.5 to 600 | none | Seconds until it goes off by itself, ticking (with "works": "once") |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's worked |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## switches/eye

- `switches/eye`: an eye that an arrow or a seed closes

Its fact `on`: it's on.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `works` | `"once"`, `"toggle"` | `"once"` | Once: it stays on; toggle: each time turns it on or off |
| `lasts` | a number from 0.5 to 600 | none | Seconds until it goes off by itself, ticking (with "works": "once") |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's worked |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## switches/crystal

- `switches/crystal`: a crystal that any blow works

Its fact `on`: it's on.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `works` | `"once"`, `"toggle"` | `"once"` | Once: it stays on; toggle: each time turns it on or off |
| `target` | `true` or `false` | `false` | Link can target it |
| `lasts` | a number from 0.5 to 600 | none | Seconds until it goes off by itself, ticking (with "works": "once") |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's worked |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Gates

- `gates/bars_small`: bars that rise 100
- `gates/bars_large`: bars that rise 140
- `gates/great`: a fortress's great gate, which rises 200
- `gates/fence_slanted`: a metal fence with a slanted side, which slides 120 to its left
- `gates/fence`: a metal fence, which slides 150 to its right
- `gates/fence_tall`: another metal fence, which slides 150 to its right

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `opens_when` | a condition | needed | It's open while this holds, such as "switch.on" |
| `camera` | `true` or `false` | `true` | The camera looks at it as it opens |

## Chests

- `chests/small`: a small chest
- `chests/big`: a big chest
- `chests/boss`: the ornate chest a boss's key is in

Its fact `opened`: Link has opened it.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `holds` | an item | needed | What Link finds in it |
| `appears_when` | a condition | none | It isn't there until this holds |
| `appears` | `"rising"`, `"falling"` | `"rising"` | How it comes, with "appears_when": rising out of the ground with a light, or falling from where it's placed |
| `lens` | `true` or `false` | `false` | Only the Lens of Truth shows it until it's opened |
| `secret` | `true` or `false` | `false` | The Stone of Agony feels it while it isn't there yet |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Doors

- `doors/plain`: a wooden door with a handle, as in houses and dungeons
- `doors/field`: a wooden door with a handle, as on the houses outside
- `doors/fire`: the Fire Temple's iron door with a handle
- `doors/water`: the Water Temple's door with a handle
- `doors/shadow`: the Shadow Temple's iron door with a handle

Its fact `unlocked`: Link has opened its lock.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `leads_to` | a place, or `place.spawn` | nowhere | The place behind it: a place, or place.spawn (left out: only its other side) |
| `needs_key` | `true` or `false` | `false` | It's chained until Link opens it with a small key |
| `opens_when` | a condition | none | It opens only while this holds |
| `says` | words | nothing | What Link reads while it doesn't open (one that says something and has no "opens_when" never opens) |
| `double` | `true` or `false` | `false` | Two doors side by side, their middle on its spot |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Torches

- `torches/golden`: a torch on a golden stand
- `torches/timed`: a torch on a low stand, as the ones that burn for a while
- `torches/wooden`: a wooden torch

Its fact `lit`: it's burning.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `lit` | `true` or `false` | `false` | It always burns |
| `by_fire` | `true` or `false` | `true` | Fire lights it: a burning Deku Stick, a fire arrow, Din's Fire |
| `lasts` | a number from 1 to 600 | none | Seconds until it goes out by itself, lit by fire |
| `lit_when` | a condition | none | It burns while this holds, however it was lit. Torches that name each other stay lit once they all burn |
| `camera` | `true` or `false` | `true` | The camera looks at it as it's lit |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## Pots

- `pots/dungeon`: a dungeon's pot
- `pots/clay`: a pot as outside and in houses

Its fact `taken`: Link has taken what it held, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `holds` | something to drop | nothing | What's in it |
| `once` | `true` or `false` | `false` | It's there only until Link has taken it (keys, heart pieces and heart containers always are) |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## signs/square

- `signs/square`: a square sign on a post

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `says` | words on wood | needed | What's written on it |

## exits/box

- `exits/box`: a way out: walking into the box leads to another place

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `to` | a place, or `place.spawn` | needed | Where it leads: a place, or place.spawn |
| `size` | `[width, height, depth]` | `[200, 200, 100]` | How wide, high and deep the box is, standing on its spot |

## people/dampe

- `people/dampe`: Dampé the gravekeeper, with his shovel

Its fact `talked`: Link has answered him, or heard him out.

Its fact `found`: his last dig found something.

Its fact `treasure_taken`: he has dug up his treasure.

Told to `dig`: he digs where he stands, and finds something if there's a ground/dig_spot.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `walks` | one of the place's paths | none | The path he walks round, resting now and then (left out: he stays where he is) |
| `talks` | a conversation | nothing | What he says |
| `treasure` | something to drop | nothing | What he digs up once, in place of the first purple rupee |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## ground/dig_spot

- `ground/dig_spot`: a spot where somebody who digs finds something (it can't be seen)

## Enemies

- `enemies/keese`: a Keese: a bat that flies about and swoops at Link (it catches fire at a lit torch)
- `enemies/fire_keese`: a burning Keese, until it bites
- `enemies/ice_keese`: a Keese that freezes Link

Its fact `beaten`: Link has beaten it.

Its fact `taken`: Link has taken what it left behind, if that's there only once.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `perches` | `true` or `false` | `false` | It hangs where it's placed until Link comes near, and goes back there (a burning one once its fire is out) |
| `hidden` | `true` or `false` | `false` | It's seen only with the Lens of Truth |
| `health` | a number from 1 to 250 | 1 | How much it takes: a cut of the Kokiri Sword takes 1, of the Master Sword 2 |
| `hurts` | a number from 0 to 15 | 0.5 | How many hearts its attack costs Link, in quarters |
| `drops` | something to drop, or `"nothing"` | something by chance | What it leaves behind (a key, a heart piece or a heart container only until Link has taken it) |
| `remembered` | `true` or `false` | `false` | It stays beaten for good; no: it's back when Link comes again |

## scripted/figure

- `scripted/figure`: someone or something that does what its script says

Its fact `on`: whatever its script means by it.

Its fact `count`: a number its script keeps.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `script` | a script | needed | What it does: a file in scripts |
| `model` | a model of the original's | nothing to see | How it looks: the file and the name of any model of the original's |
| `animation` | an animation of the original's | stands stiff | How it moves until its script says otherwise, if the model has bones |
| `scale` | a number from 0.0001 to 100 | 0.01 | How big the model is drawn: 0.01 for most, 0.1 for some of the large ones |
| `radius` | a number from 0 to 1000 | 20 | How wide its body is, which Link can't walk through; 0: it has none |
| `height` | a number from 0 to 1000 | 60 | How high its body is |
| `shadow` | a number from 0 to 500 | 20 | How big its round shadow is |
| `stands` | `true` or `false` | `true` | It falls to the ground and stops at walls; no: it stays in the air wherever it's put |
| `path` | one of the place's paths | none | A path for the script, as me:path() |
| `values` | names and values of your own | none | For the script, as me.values, so that one script can do for many things |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## scripted/ground

- `scripted/ground`: something to stand on, a lift or a bridge, that does what its script says

Its fact `on`: whatever its script means by it.

Its fact `count`: a number its script keeps.

| Setting | Takes | Left out | Means |
|---|---|---|---|
| `script` | a script | needed | What it does: a file in scripts |
| `model` | a model of the original's | needed | How it looks: the file and the name of any model of the original's |
| `shape` | a shape of the original's | needed | What Link stands on and bumps into: the file and the name of the model's collision |
| `scale` | a number from 0.0001 to 100 | 0.1 | How big the two are: 0.1 for most, 1 for some |
| `path` | one of the place's paths | none | A path for the script, as me:path() |
| `values` | names and values of your own | none | For the script, as me.values, so that one script can do for many things |
| `remembered` | `true` or `false` | `true` | It stays so for good; no: only until Link leaves the place |

## What a chest can hold

`bombs_5`, `bombs_10`, `bombs_20`, `bombs_30`, `deku_nuts_5`, `deku_nuts_10`, `bombchus_5`, `bombchus_10`, `bombchus_20`, `deku_stick`, `deku_sticks_5`, `deku_sticks_10`, `arrows_5`, `arrows_10`, `arrows_30`, `deku_seeds_5`, `deku_seeds_30`, `magic_bean`, `bow`, `slingshot`, `boomerang`, `hookshot`, `longshot`, `lens_of_truth`, `hammer`, `fairy_ocarina`, `ocarina_of_time`, `fire_arrows`, `ice_arrows`, `light_arrows`, `dins_fire`, `farores_wind`, `nayrus_love`, `bottle`, `bottle_of_red_potion`, `bottle_of_green_potion`, `bottle_of_blue_potion`, `bottle_of_milk`, `bottle_with_letter`, `zeldas_letter`, `weird_egg`, `cucco`, `keaton_mask`, `skull_mask`, `spooky_mask`, `bunny_hood`, `goron_mask`, `zora_mask`, `gerudo_mask`, `mask_of_truth`, `pocket_egg`, `pocket_cucco`, `cojiro`, `odd_mushroom`, `odd_potion`, `poachers_saw`, `broken_gorons_sword`, `prescription`, `eyeball_frog`, `eye_drops`, `claim_check`, `kokiri_sword`, `giants_knife`, `biggorons_sword`, `deku_shield`, `hylian_shield`, `mirror_shield`, `goron_tunic`, `zora_tunic`, `iron_boots`, `hover_boots`, `quiver_40`, `quiver_50`, `bomb_bag_20`, `bomb_bag_30`, `bomb_bag_40`, `bullet_bag_40`, `bullet_bag_50`, `deku_sticks_up_to_20`, `deku_sticks_up_to_30`, `deku_nuts_up_to_30`, `deku_nuts_up_to_40`, `gorons_bracelet`, `silver_gauntlets`, `golden_gauntlets`, `silver_scale`, `golden_scale`, `adults_wallet`, `giants_wallet`, `stone_of_agony`, `gerudos_card`, `skull_token`, `heart_container`, `heart_piece`, `small_key`, `small_magic_jar`, `large_magic_jar`, `recovery_heart`, `green_rupee`, `blue_rupee`, `red_rupee`, `purple_rupee`, `huge_rupee`, `ice_trap`

## What a pot can hold

`green_rupee`, `blue_rupee`, `red_rupee`, `purple_rupee`, `huge_rupee`, `recovery_heart`, `fairy`, `bombs_5`, `arrow`, `arrows_5`, `arrows_10`, `arrows_30`, `deku_nuts_5`, `deku_stick`, `deku_seeds_5`, `small_magic_jar`, `large_magic_jar`, `small_key`, `heart_piece`, `heart_container`

## What `has` can ask for

`bombs`, `bombchus`, `deku_nuts`, `deku_sticks`, `magic_beans`, `bow`, `slingshot`, `boomerang`, `hookshot`, `longshot`, `lens_of_truth`, `hammer`, `ocarina`, `fairy_ocarina`, `ocarina_of_time`, `fire_arrows`, `ice_arrows`, `light_arrows`, `dins_fire`, `farores_wind`, `nayrus_love`, `bottle`, `empty_bottle`, `bottle_of_red_potion`, `bottle_of_green_potion`, `bottle_of_blue_potion`, `bottle_of_milk`, `bottle_with_letter`, `bottle_with_fairy`, `bottle_with_fish`, `bottle_with_bugs`, `bottle_with_blue_fire`, `bottle_with_poe`, `bottle_with_big_poe`, `weird_egg`, `cucco`, `zeldas_letter`, `keaton_mask`, `skull_mask`, `spooky_mask`, `bunny_hood`, `goron_mask`, `zora_mask`, `gerudo_mask`, `mask_of_truth`, `pocket_egg`, `pocket_cucco`, `cojiro`, `odd_mushroom`, `odd_potion`, `poachers_saw`, `broken_gorons_sword`, `prescription`, `eyeball_frog`, `eye_drops`, `claim_check`, `kokiri_sword`, `master_sword`, `biggorons_sword`, `deku_shield`, `hylian_shield`, `mirror_shield`, `goron_tunic`, `zora_tunic`, `iron_boots`, `hover_boots`, `gorons_bracelet`, `silver_gauntlets`, `golden_gauntlets`, `silver_scale`, `golden_scale`, `adults_wallet`, `giants_wallet`, `bomb_bag`, `forest_medallion`, `fire_medallion`, `water_medallion`, `spirit_medallion`, `shadow_medallion`, `light_medallion`, `minuet_of_forest`, `bolero_of_fire`, `serenade_of_water`, `requiem_of_spirit`, `nocturne_of_shadow`, `prelude_of_light`, `zeldas_lullaby`, `eponas_song`, `sarias_song`, `suns_song`, `song_of_time`, `song_of_storms`, `kokiris_emerald`, `gorons_ruby`, `zoras_sapphire`, `stone_of_agony`, `gerudos_card`, `small_key`

## What `wears` can ask for

`keaton_mask`, `skull_mask`, `spooky_mask`, `bunny_hood`, `goron_mask`, `zora_mask`, `gerudo_mask`, `mask_of_truth`
