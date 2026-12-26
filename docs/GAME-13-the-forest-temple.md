# GAME-13: The Forest Temple

**Goal:** Phase 14 of the [roadmap](ROADMAP.md): adult Link gets the hookshot from Dampé's race,
crosses the Lost Woods past Mido and the meadow's Moblins, learns the Minuet of Forest from Sheik,
and clears the Forest Temple: the bow, the Poe sisters, the twisted corridors, Phantom Ganon. The
blue warp gives the Forest Medallion (Saria in the Chamber), and Kokiri Forest's Deku Sprout follows.
Exit (ROADMAP's outline): the Forest Medallion.

**Status:** surveyed, proposed and decided (2026-10-27: the user took the breakdown and every
recommendation: the calls' section). The phase starts from the `epona-won` preset (Phase 13's exit
review).

| # | Milestone | Status |
|---|---|---|
| 1 | The hookshot and Dampé's race | done (2026-10-27) |
| 2 | The Lost Woods, the meadow and the Minuet | done (2026-10-29) |
| 3 | The temple's front and the bow | built (2026-12-25), the hand test owed |
| 4 | The courtyards and the twisted corridors | built (2026-12-25), the hand test owed |
| 5 | The Poe sisters | built (2026-12-25), the hand test owed |
| 6 | Phantom Ganon and the Forest Medallion (the exit) | built (2026-12-25), the hand test owed |

## The survey

> **The temple is the original's since 2026-12-25 ([ADR 0099](adr/0099-the-original-game.md)).** The
> rooms' table, the route and the milestones' temple parts below were redone for it from the
> original's pack (`ootx scene-info --scene Bmori1`). Milestones 1 and 2 don't touch a dungeon.

Checked against the decomp (52a510f) and the pack (`out/data28`). `ootx scene-info` was run on every
layer of `Bmori1` and `moribossroom` (one setup each), `kenjyanoma` (0 to 6), and the adult layers
of `spot04`, `link_home`, the Kokiri houses and shop, `spot10`, `spot05`, `spot02` and
`hakasitarelay`. Two read-only helpers read the scenes and the C; their key claims were checked
against it: the Kokiri Forest layer rule, the Minuet's trigger, Mido's flag, Dampé's 60 seconds, the
bow's and the hookshot's chests, `Bg_Mori_Bigst`'s flag, `Door_Warp1`'s Forest branch, Phantom
Ganon's texture decay, and the sizes.

### The start: `epona-won`

Phase 13's exit review read it: adult, the Master Sword, the Hylian Shield, the Kokiri Tunic; sticks,
bombs, the slingshot, the Ocarina of Time, the boomerang, an empty bottle; five songs (Saria's among
them); six hearts; 50 rupees (a debug start's); Epona his. **No hookshot, no bow.** Link is in
Hyrule Field by day.

### The scenes and their layers

| Scene | Layer | Who's there (unported in **bold**) | Notes |
|---|---|---|---|
| `spot04` (Kokiri Forest) | 2 (an adult before the temple) | 10 `En_Dekubaba`, 2 `En_Okuta`, 3 `En_Dekunuts`, `En_Sw`, 3 `En_Gs`, `Obj_Bean` 0x0009, **`Obj_Mure3`** (a rupee ring by the bean's lift) | `Play_Init` picks 3 for an adult once `EVENTCHKINF_48` is set, else 2, whatever the time (`z_play.c:434-436`; ported). No Kokiri, no Mido for an adult before the medallion |
| | 3 (after the temple) | 7 `En_Ko` back, **`Obj_Dekujr`** (the Deku Sprout: killed without the Forest Medallion) | |
| | 12, 13 | the Sprout's cutscenes (`gKokiriForestDekuSproutPart1Cs`, `Part3Cs`) | after the Chamber (`CS_DEST_KOKIRI_FOREST_FROM_CHAMBER_OF_SAGES`) |
| Kokiri houses, Link's house, the shop | 2, 3 | the Know-It-All brothers' 5 `En_Ko`, `En_Md` and `En_Sa` killed for an adult | all ported; `en_ko.rs` has the adult texts |
| `spot10` (Lost Woods) | 2, 3 | **adult Mido** (`En_Md`, room 3: blocks the meadow until Saria's Song, `EVENTCHKINF_0A`; ported), 3 `En_Skj`, Fado, **`En_Hs`** (Grog, room 9), **`En_Mm2`** (the running man, killed unless the marathon's on) | the `epona-won` chain never set 0x0A: Mido blocks, as the C |
| `spot05` (Sacred Forest Meadow) | 2, 3 | **6 `En_Mb`** (5 spear Moblins on paths, 1 club Moblin), `En_Xc` 6 (Sheik: a placeholder), `Bg_Mjin`, `Door_Warp1` 6 | `En_Xc` 6 starts `gMeadowMinuetCs` once Link's z < -2225 (`z_en_xc.c:325-332`): `EVENTCHKINF_50`, the Minuet. Exit 2: `ENTR_FOREST_TEMPLE_0` (the ledge, by the hookshot) |
| `spot02` (graveyard) | 2, 3 | 3 `En_Poh`, `Bg_Spot02_Objects` (the grave's stone gone for an adult) | all ported |
| `hakasitarelay` (Dampé's grave) | 2, 3 | **`En_Po_Relay`** (Dampé's ghost), 4 `En_Rd`, the doors `Bg_Relay_Objects`, room 4's **hookshot chest** (`En_Box` 0x1100: `GI_HOOKSHOT`, room-clear) | the race: Dampé opens doors (switches 0x35-0x37) and drops fire (**`En_Honotrap`** flame drop). The first race `Flags_SetTempClear(4)` brings out the chest; later ones, 60 seconds or less, the heart piece (`z_en_po_relay.c:366-384`) |
| `Bmori1` (the Forest Temple) | one setup | 23 rooms: the table below | |
| `moribossroom` | one setup | **`Boss_Ganondrof`** | exit to `ENTR_FOREST_TEMPLE_1` (room 17) |
| `kenjyanoma` (the Chamber) | 0 to 3 | `Demo_Sa` 0 (Saria's Forest Medallion: a log only, BACKLOG #110) | |

**The Forest Temple's rooms** (the original; chests decoded with `ENBOX_GET_*`):

| Room | Unported | Key contents |
|---|---|---|
| 0 entrance | | 2 `En_Wf`; up the vines a chest with a **small key** (3), a Gold Skulltula |
| 1 corridor | | `En_St` |
| 2 lobby | `Bg_Po_Syokudai` ×4 (the sisters' torches), `Bg_Mori_Elevator` | the eye switch (0x25) over the east courtyard's door (`Door_Shutter` 16); a Song of Time block by the west courtyard's; a Gold Skulltula; the hole to the basement |
| 3 east corridor | | `En_St`, `En_Light` ×4 |
| 4 north corridor | `En_Bb` (Blue) | |
| 5 west corridor | | the locked door from the lobby; `En_St`, `En_Light` ×4 |
| 6 the Stalfos' room | 2 `En_Test`, `Bg_Mori_Bigst` | below: two Stalfos, then a **small key** (0). Up top (from rooms 12 and 13): the falling platform and its Stalfos, then **the bow** (chest 12, `GI_BOW`), flag 0x15 |
| 7 east courtyard | `Bg_Mori_Idomizu` (the well's water, flag 0x26) | the switch that drains the well (0x26) on the balcony; 2 `Obj_Hsblock`, `En_Kakasi2`, `En_Okuta`, 2 `En_Dekubaba`; a heart's chest; a Gold Skulltula |
| 8 west courtyard | `Bg_Mori_Idomizu` | `En_Okuta`, 2 `En_Dekubaba`, 3 `En_Sw` on the vines; a Gold Skulltula |
| 9 the well | `Bg_Mori_Idomizu` | drained, a **small key** (9) |
| 10 the walkway over the courtyards | `En_Bb` (Blue) | the dungeon map |
| 11 the block room | 3 `En_Bb` (Blue), 2 `Obj_Blockstop`, `Bg_Mori_Hineri` | 4 `Obj_Oshihiki` up the storeys; the eye switch (0x20) that twists the west corridor; arrows |
| 12 the first painting (Joelle) | `Bg_Po_Event`, `Bg_Po_Syokudai` | cleared, a **small key** (13) |
| 13 the second painting (Beth) | `Bg_Po_Event`, `Bg_Po_Syokudai` | cleared, the compass |
| 14 the frozen eye's room | `Bg_Mori_Hashira4` (rotating pillars), `Bg_Mori_Hineri` | the eye switch (0x21, frozen: it spawns **`Obj_Ice_Poly`**; a torch for a lit arrow) that twists the east corridor |
| 15 the falling ceiling | `Bg_Mori_Rakkatenjo` | 3 `En_St`, a floor switch (0x2B) for the door on; arrows |
| 16 Amy's room | 3 `Bg_Po_Event` (her timed block puzzle), `Bg_Po_Syokudai` | |
| 17 the basement | `Bg_Mori_Kaitenkabe` (the rotating wall), `Bg_Mori_Hashira4` gates ×3, `Bg_Mori_Elevator` | switches 0x10 to 0x12, one a gate; a Gold Skulltula; the boss door (flag 0x14) |
| 18 | `En_Floormas` | then a **small key** (2) |
| 19, 20 the twisted corridors | 2 `En_Wallmas`, 2 `En_Bb` (Green), 2 `Bg_Mori_Hineri` | 19, straightened (0x20), has **the boss key** (chest 14, spawned by `Bg_Mori_Hineri`) |
| 21 | 2 `En_Bb` (Blue) | |
| 22 the boss's antechamber | | to `moribossroom` |

Five small keys for five locked doors (door 14 from the lobby, shutters 5, 25, 26 and 27), five Gold Skulltulas. Spawned, not placed: **`En_Po_Sisters`**
(Meg, Joelle, Beth, Amy), **`En_fHG`** (Phantom Ganon's horse and intro), **`En_Fhg_Fire`** (his
lightning and energy balls), **`Arms_Hook`** (the hookshot), **`En_Honotrap`** (Dampé's fire),
**`Obj_Ice_Poly`** (by room 14's switch).

**Coverage:** COVERAGE's Phase 14 row is right (22 placed, 1 ported). Proposed correction: `En_Hs`
(Grog: the adult trade) and `En_Mm2` (the marathon) to Phase 20 (the user's call 2).

### The route

1. **To Dampé's grave** (Sheik at the pedestal says "Head to Kakariko Village!", 0x700F): the field
   to Kakariko (`ENTR_KAKARIKO_VILLAGE_0`), the graveyard (`ENTR_GRAVEYARD_0`), Dampé's grave
   (`ENTR_WINDMILL_AND_DAMPES_GRAVE_0`: the race's start beside Dampé).
2. **The race**, rooms 0 to 4, behind Dampé, his fire and the closing doors: the hookshot's chest.
   Out by the Song of Time blocks and the windmill to Kakariko (`ENTR_KAKARIKO_VILLAGE_8`).
3. **To the meadow:** the field to the Lost Woods' bridge (`ENTR_LOST_WOODS_8`), Kokiri Forest's
   layer 2 (Deku Babas), the Lost Woods (`ENTR_LOST_WOODS_0`): Mido in room 3, Saria's Song, the
   meadow (`ENTR_SACRED_FOREST_MEADOW_0`).
4. **The meadow's maze** past the Moblins' patrols to the top: Sheik and the Minuet; the hookshot to
   the ledge; the temple (`ENTR_FOREST_TEMPLE_0`).
5. **The temple** (from the rooms' doors and flags; parts to settle at their milestones): the front
   and the lobby (the sisters steal the flames); north to the two Stalfos' key; the courtyards, the
   well drained for its key; west by the locked door to the block room, up it and along the twisted
   corridor to Joelle's stairs, the upper Stalfos and the bow; with the bow the paintings (Joelle,
   Beth), the eye switches that twist the corridors, the boss key; east through the frozen eye's
   room and the falling ceiling to Amy's blocks; Meg; the elevator down; the rotating wall, the
   gates; the boss door.
6. **Phantom Ganon**, the blue warp: `EVENTCHKINF_48`, the Forest Medallion, the Chamber
   (`CHAMBER_CS_FOREST`: Saria), then Kokiri Forest's Sprout cutscenes (`CS_INDEX_8`) and its layer 3.

### What's already ported and reused

- **Player:** the bow is mostly there through the slingshot's code (`Player_InitBowOrSlingshotIA`,
  the arrow types with `ARROW_NORMAL_HORSE`, `CAM_MODE_AIM_ADULT`, the bowstring, the ammo on the
  C buttons); `En_Arrow` whole (not the magic arrows, BACKLOG #85). The hookshot's shared upper
  actions and animations are in (`player.rs:8033-8200`), and `Obj_Hsblock` is whole.
- **Grabs and hazards:** every Player cutscene action, `Play_TriggerRespawn`, `grabPlayer` (the
  ReDead's), crushing, the electrified knockback, `EffectSsFhgFlash`.
- **Dungeon systems:** small keys and locked doors, the boss door (the Forest texture),
  `Obj_Oshihiki`, `Obj_Timeblock`, `Obj_Switch`, the room timer, `Obj_Syokudai` (lit arrows), the HUD
  timers, `Door_Shutter`, `En_Box`'s room-clear and switch chests, the boss title cards' table
  (Phantom Ganon's is a row to add).
- **The ranch's and earlier enemies:** `En_St`, `En_Sw`, `En_Wf`, `En_Rd`, `En_Dekubaba`, `En_Okuta`,
  `En_Dekunuts`, `En_Poh`; Mido's ocarina check; `Door_Warp1`'s child warp and its sages' setup;
  `Demo_Effect`; the Prelude's warp (the Minuet's goes to `ENTR_SACRED_FOREST_MEADOW_2`, already in
  `sWarpSongEntrances`).

### The systems needed

| System | C | The port has | Missing |
|---|---|---|---|
| **The hookshot** | `ovl_Arms_Hook` (376); Player's spawn, `Player_UpperAction` fly start, `Player_Action_HookshotFly`, `Player_DestroyHookshot`, the reticle and its draw; `Camera_Special5`; `Actor_SwapHookshotAttachment`; `SurfaceType_CanHookshot` | the shared upper actions, the targets' flags, `Obj_Hsblock` | about 620 |
| **The bow** | Player's (shared with the slingshot), `En_Arrow` | nearly all | tests (adult, first person, from horseback) |
| **Dampé's race** | `En_Po_Relay` (458), `En_Honotrap`'s flame drop (about 250 of 559) | the doors, timers, `HS_DAMPE_RACE`, the room-clear chest | about 700 |
| **The meadow** | `En_Mb` (1,630: the spear patrols' sight, the club's shockwave), `En_Xc` 6 (about 225) | the effects `En_Mb` uses; `En_Xc`'s song half (types 2's actions) | about 1,850 |
| **The twisted corridors** | `Bg_Mori_Hineri` (288): the corridor's mesh rolled by Link's z, swapped on flags 0x20 and 0x21 with one-points 3260 and 3261 | `CAM_SET_CS_C`, dynapoly | the actor and its one-points |
| **The temple's set pieces** | `Bg_Mori_Elevator` (282), `_Bigst` (269), `_Rakkatenjo` (256), `_Idomizu` (194), `_Kaitenkabe` (187), `_Hashira4` (186), `Obj_Blockstop` (69), `SDC_FOREST_TEMPLE` (about 30) | water boxes, crushing, the push state | about 1,750 |
| **The Poe sisters** | `En_Po_Sisters` (1,433), `Bg_Po_Event` (647: the paintings, Amy's timed blocks), `Bg_Po_Syokudai` (197) | the intro's one-point 3140, the HUD timer | about 2,280 |
| **The temple's enemies** | `En_Test` (2,080, whole: shared code), `En_Bb` (about 1,180 of 1,377: Blue and Green; Red and White later), `En_Floormas` (1,155), `En_Wallmas` (677) | the grabs, respawn | about 5,100 |
| **One-points** | 3150 to 3240, 3260, 3261, 6010, 9704 | 3140 and earlier phases' | about 300 |
| **Phantom Ganon** | `Boss_Ganondrof` (1,549), `En_fHG` (748: the horse, the intro cutscene), `En_Fhg_Fire` (770: lightning, the energy ball sent back by the sword, a bottle or a spin) | the electrified knockback, the flash | about 3,070, plus **textures changed at run time** (his death's decay writes limb textures each frame: no precedent in the renderer) |
| **The medallion** | `Door_Warp1`'s adult warp (about 260), `Demo_Sa` 0 and 1's Forest part and `gForestMedallionCs` (about 320), `Obj_Dekujr` (193) and the Sprout's cutscenes | the child warp, the Chamber's `chamberCutsceneNum`, `Demo_Effect` | about 770 |
| **Optional** | `Obj_Mure3` (205: Kokiri Forest's rupee ring), `Obj_Ice_Poly` (220: room 14's frozen switch, now a placeholder that flips at once), `Obj_Bean`'s adult lift (#29) | | about 425 plus #29 |

### Sizes

| Part | Lines of C (about) |
|---|---|
| The hookshot and Dampé's race | 620 + 700 = 1,320 |
| The Lost Woods and the meadow (Moblins, the Minuet, `Obj_Mure3`) | 1,850 + 205 = 2,055 |
| The temple's front and the bow (`En_Test`, `Bg_Mori_Bigst`, `_Elevator`, the scene's draw) | 2,080 + 269 + 282 + 30 = 2,660 |
| The courtyards and the corridors (`Bg_Mori_Hineri`, `_Idomizu`, `_Hashira4`, `_Rakkatenjo`, `_Kaitenkabe`, `Obj_Blockstop`, `Obj_Ice_Poly`, `En_Bb`, `En_Wallmas`, `En_Floormas`, one-points) | 288 + 194 + 186 + 256 + 187 + 69 + 220 + 1,180 + 677 + 1,155 + 300 = 4,710 |
| The Poe sisters | 2,280 |
| Phantom Ganon and the medallion (the exit) | 3,070 + 770 = 3,840 |
| Not this phase (proposed): `En_Hs`, `En_Mm2` (Phase 20); `En_Bb`'s Red and White | (674 + 195) |

**About 16,900 lines:** more than twice Phase 13 (7,100), the largest phase yet. The temple alone
is about 13,500.

### Things to check (for the user, or at a milestone's start)

- **Fights everywhere.** Dampé's race, the Moblins, two Wolfos, the Stalfos (two below, more on the
  bow's platform), four Poe sisters (Meg with her fakes), Bubbles, two Wallmasters, a Floormaster,
  Phantom Ganon. By the standing rule none is scripted: the runs start past them on debug presets with the
  flags set (0x15 for the bow's chest, 0x1D to 0x1F for Meg, the boss key), and the fights are the
  hand test's.
- **The temple is long:** 23 rooms, five keys. Runs per area from debug starts, never end to end.
- **`Rand`:** the paintings' order (`Bg_Po_Event`) and Meg's fakes. Their cases' sequences depend on
  the call order.
- **Mido needs Saria's Song** (`EVENTCHKINF_0A` isn't set by the story so far): a Lost Woods run
  plays it, as GAME-08's `Route::Meadow` start does for a child.
- **To settle at the temple's milestones:** in which order the
  corridors' twists (0x20, 0x21) are wanted, and what `Bg_Mori_Hineri`'s params (0x7F20, 0x0320,
  0xFF21, 0x8521) pick.
- **Goldens:** adult Kokiri Forest cases (`spot04_*`, `golden.py:47-60`) may move with `Obj_Mure3`
  (its ring is within about 840 of spawns 4 and 11); `blue_warp*` share `Door_Warp1`'s draw with the
  adult crystal; hookshot edits to the shared upper actions could touch the slingshot cases. Child
  cases elsewhere shouldn't move. `temple_of_time_runs.rs:178` relies on the save's default
  `chamberCutsceneNum` (`CHAMBER_CS_FOREST`): once `Demo_Sa` 0 acts, the Chamber's layers 0 to 3
  play Saria's scene.
- **The pack:** `object_mori_objects` with `object_mori_tex`, the corridors' four meshes and
  collision, the Poe sisters, the Stalfos, the Bubbles, the Wall- and Floormasters, Phantom Ganon
  (with the decay's textures), his horse (a skin, like Epona's), the warp crystal, Saria's Chamber
  model: bakes and a format bump per milestone that adds them.

## The proposal

Six milestones in the story's order; the exit at 6.

| # | Milestone | What | Run (short debug starts; no fights) |
|---|---|---|---|
| 1 | **The hookshot and Dampé's race** | `Arms_Hook` and Player's hookshot whole (aim, fire, pull, the reticle, `Camera_Special5`, the attachments), `En_Po_Relay`, `En_Honotrap` (whole, or its flame drop and the rest a placeholder: a call), the race's chest | (a) Dampé's grave from `epona-won` at its start: talk, the race begins, the first door. (b) A debug `hookshot` preset at the chest: hookshot an `Obj_Hsblock` and a wall target, pulled across. The race is the hand test's |
| 2 | **The Lost Woods, the meadow and the Minuet** | `En_Mb` whole, `En_Xc` 6 (the Minuet's teaching), `Obj_Mure3`; the Minuet's warp; the hookshot to the temple's ledge | (a) The Lost Woods from `hookshot`: Mido, Saria's Song, the meadow. (b) A debug start at the meadow's top: Sheik's Minuet (`EVENTCHKINF_50`). (c) The Minuet's warp. (d) The hookshot up to the temple's door, into it. The maze past the Moblins is the hand test's |
| 3 | **The temple's front and the bow** | `En_Test` whole, `Bg_Mori_Bigst`, `Bg_Mori_Elevator`, `SDC_FOREST_TEMPLE`, the scene's one-points; the bow tested (on foot, first person, from horseback) | (a) The entrance to the lobby (the sisters' intro, ported). (b) A debug start in room 6 with flag 0x15: the bow's chest; arrows at a target, an eye switch |
| 4 | **The courtyards and the twisted corridors** | `Bg_Mori_Hineri`, `_Idomizu`, `_Hashira4`, `_Rakkatenjo`, `_Kaitenkabe`, `Obj_Blockstop`, `Obj_Ice_Poly`, `En_Bb` (Blue, Green), `En_Wallmas`, `En_Floormas`, their one-points | (a) The well drained. (b) Room 11's blocks and the corridor straightened (one-point 3260), the boss key's chest. (c) The basement's rotating wall and a gate. The grabs and the fights are the hand test's |
| 5 | **The Poe sisters** | `En_Po_Sisters`, `Bg_Po_Event`, `Bg_Po_Syokudai` whole; the elevator's Meg state | (a) A painting shot with arrows (Joelle appears). (b) Amy's block puzzle under its timer. (c) With 0x1D to 0x1F, Meg appears at the lobby's torches. The sisters' fights are the hand test's |
| 6 | **Phantom Ganon and the Forest Medallion (the exit)** | `Boss_Ganondrof`, `En_fHG`, `En_Fhg_Fire` whole (the death's texture decay: a call); `Door_Warp1`'s adult warp; `Demo_Sa` 0 and 1's Forest part (BACKLOG #110 in part); `Obj_Dekujr` and the Sprout's cutscenes | (a) The boss room: his intro and title card. (b) A debug start with him beaten: the blue warp, the Chamber (Saria, the medallion: `EVENTCHKINF_48`), Kokiri Forest's Sprout: **the exit**. The fight is the hand test's |

The scope rule is as before: every actor whole, except the parts another phase's init chooses
(their init's checks, then a placeholder): `En_Bb`'s Red and White, `En_Honotrap`'s types placed in
the Shadow Temple (if the user's call 3 says so), `En_Hs` and `En_Mm2` (Phase 20).

**The helpers' share** (at most two at once): milestone 1's Player and camera side stays in the main
session (Player is one system); `En_Po_Relay` and `En_Honotrap` to a helper. Then one helper per
enemy family (`En_Mb`; `En_Test`; `En_Bb` with `En_Wallmas` and `En_Floormas`; the Poe sisters;
Phantom Ganon), the `Bg_Mori_*` set pieces to another, the main session keeping the runs, presets,
goldens, docs, the one-points and the renderer.

**Presets**, chained (debug starts marked):
- `hookshot`: `epona-won` with the race's chest opened (`ITEM_HOOKSHOT`).
- `minuet`: `hookshot` with Mido past (`EVENTCHKINF_0A`) and the Minuet (`EVENTCHKINF_50`).
- `forest-bow` (debug): inside the temple with the bow and the flags to room 6.
- `forest-boss` (debug): the boss key and the boss door's flags.
- `forest-medallion`: the medallion (`EVENTCHKINF_48`); **Phase 15's start**. It replaces the debug
  `prelude`'s stand-in flag.

## The user's calls

2026-10-27: the user took the breakdown and every recommendation below:
- **The split:** six milestones in this order, the exit at 6.
- **`En_Hs` and `En_Mm2`:** Phase 20's, placeholders here; COVERAGE corrected.
- **`En_Honotrap`:** whole now.
- **Phantom Ganon's decay:** as the C, the renderer updating a texture at run time.
- **Dampé's race and the meadow's maze:** their starts and ends in runs, the rest the hand test's.
- **`Obj_Bean`'s adult lift (#29):** later.

The calls as proposed:

1. **The split:** six milestones as proposed, the exit at 6. Recommended. Or: four (fold 4 and 5
   into one temple milestone, and 1 into 2), each larger.
2. **`En_Hs` and `En_Mm2` to Phase 20** (Grog's trade, the marathon), placeholders here; COVERAGE
   corrected. Recommended. Or: port them now (674 lines) as Phase 14's breadth.
3. **`En_Honotrap`:** whole now (559: its other types are placed in the Shadow Temple, Phase 17).
   Recommended, as `En_Test`'s and `En_Floormas`' shared code. Or: the flame drop only, the rest a
   placeholder until Phase 17.
4. **Phantom Ganon's death decay** (textures rewritten each frame): ported as the C does, with the
   renderer updating a texture at run time. Recommended (follow the original). Or: a fade standing
   in, logged in BACKLOG.
5. **Dampé's race and the meadow's maze in the runs:** their starts and ends in runs, the race and
   the maze the hand test's (as Ingo's race). Recommended.
6. **`Obj_Bean`'s adult lift (BACKLOG #29):** later (Phase 20's breadth: its rupees are optional).
   Recommended. Or: in milestone 2 with Kokiri Forest's bean.

## Milestone 1: The hookshot and Dampé's race

**Status:** done: built and hand-tested 2026-10-27 ("these all work"), committed and pushed on the
user's ask. The hand tests ran on the window's DirectX 12 fix (ADR 0097).

**The answer:**
- **Dampé's race:** in his grave Dampé's ghost greets Link and races him through the rooms behind
  the doors he opens as he passes (switches 0x35 to 0x37), dropping fire on the way; lag behind and a
  door shuts. The first race won: room 4's chest, the hookshot. Later races, under 60 seconds: a
  piece of heart; the best time kept (`HS_DAMPE_RACE`).
- **The hookshot:** C raises it in first person, the red reticle where its line meets a surface.
  Let go, the hook flies 13 frames at 20, its chain from the hand. It holds in a surface that takes
  it (a target's band, a wall) and pulls Link there on the hookshot's camera; a moving platform
  carries it. It catches what takes it (a hookable enemy, an item: dragged back). Anything else
  throws it back with a spark.
- **The eyes** (`En_Honotrap`, whole: the Shadow Temple's flame eyes, Phase 17's scene) and Dampé's
  falling fire.

ADR 0096. Scripts: `scripts\run\game-hookshot.bat` (menu 190: empty, `post`, `eyes`),
`test-hookshot.bat` (191), `sandbox-hookshot.bat` (192).

### What was built

- **`Arms_Hook`** whole: its wait on the hookshot, the shot, the hit on an actor (attached, pulling
  Link or dragged back) or a surface (`SurfaceType_CanHookshot`: attached to its bg actor if any,
  pulling Link; else the spark and the reflect sound), the return, the cancel, its draw (the tip, the
  chain stretched to the hand) and its quad at draw time.
- **Player's hookshot:** `Player_InitHookshotIA`'s spawn (`PlayRequest::SpawnHeldHook`),
  `Player_DestroyHookshot`, the flight's start in `Player_UpdateUpperBody`,
  `Player_Action_HookshotFly` and its landing, `CAM_MODE_HOOKSHOT_FLY` on the hook,
  `func_8008F128` (the hookshot with no hook), the right hand's post-limb part (`unk_3C8`, the hook
  at the tip) and the reticle (`Player_DrawHookshotReticle`).
- **The camera, collision and draw:** `Camera_Special5`, `SurfaceType_CanHookshot`,
  `BgCheck_AnyLineTest3`, `SETUPDL_7`; bakes for the tip, the chain and the reticle (billboarded:
  its list's segment-1 matrix). Pack format 37 (`out/data29`).
- **`En_Po_Relay`** and **`En_Honotrap`** (the helper's) whole; `Item_DropCollectible2`.
- **The runs** (`playthrough.rs`; tests in `hookshot_run.rs`): `Route::DampeRace` and
  `Route::Hookshot`; `Who::DampeGhost`; the aiming tasks find the hookshot's button
  (`slingshot_button`). The preset **`hookshot`** (`epona-won`, Dampé's chest opened, the hookshot on
  C-Left: the story leaves the buttons to the player).
- **Names:** the editor's "Hookshot's hook", "Dampé's ghost", "Fire eye trap"; `ootx`'s "Dampe
  (ghost)".

### Results

- The runs (frames):
  - Dampé's race (`dampe-race`): 1,002. The race on 361 (his greeting read, `EnPoRelay_Race`, the
    timer counting up), the first door 1,002 (switch 0x35 at his eighth point, Link standing on the
    landing);
  - the hookshot (`hookshot`): 77. Raised in first person 32, pulled 46 (the hook in the post's
    upper band), caught on its top edge 52, up onto it 77; `CAM_MODE_HOOKSHOT_FLY` while he flies.
- The texts: Dampé's greeting 0x5041.
- Tests: `hookshot_run` (2); `hookshot` (2: the pull to the post, the lower band throwing it back);
  `en_po_relay` (9) and `en_honotrap` (6), the helper's. 1,882 tests pass, 3 ignored (two the level
  editor session's); `cargo test -p layering` passes; no warnings.
- Goldens: all 400 of `out/golden_base47`'s hashes the same (no earlier case uses the hookshot or
  enters Dampé's grave; the slingshot's cases, which share the aiming code, unchanged). 5 new cases
  (7 hashes): 407 hashes, 297 cases, the same over two runs (`out/golden_base48`).

### Corrections and findings

- **The stone post's band:** only its upper polys (from about 550, 70 above its base) take the
  hookshot; the lower ones throw it back, as in the original.
- **After the flight Link catches the post's top edge** (`func_80837B9C`'s ledge check, as the C)
  rather than landing beside it; the run climbs up.
- **Dampé's offer is auto-accepted** within 250 of him: no A to start the talk.
- **Dampé reaches the first door 641 frames after the race starts** with Link standing still; the
  door stays open 160 frames.
- **Three `@bug (game)`s** (the helper's): Dampé's speed follows Link's (the decomp's note); after his
  last point the race reads `sPathPoints[28]`, past the array; an eye's angle check doesn't wrap, so
  an eye facing -0x8000 never sees Link just east of ahead.
- **The helper's share went as proposed** (`En_Po_Relay` and `En_Honotrap`, in parallel with the
  hookshot).

### Known gaps

- The race itself (to the chest, the heart piece) is the hand test's (the user's call 5).
- The reticle draws in the XLU list with `SETUPDL_7`'s mode, not in `OVERLAY_DISP` (the same: no
  depth compare, after the opaque list).
- `Actor_SwapHookshotAttachment` waits for `En_Fd` (Phase 15). No rumble.

### How to check

```
scripts\run\test-hookshot.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-hookshot.bat
```

### By hand

`scripts\run\game-hookshot.bat` (menu 190). WASD the stick (Shift walks), Space A, E B, Q Z, J/K/L
the C buttons, I C-Up, Enter Start.

1. **Empty** (Dampé's grave, `epona-won`): walk down to Dampé; his greeting opens. Race him: follow
   through the doors he opens before they shut, past the fire he drops. At the end, the chest: the
   hookshot. Race again (talk to him at the start): under 60 seconds, a piece of heart.
2. **`post`** (Goron City, the hookshot on C-Left, on the ledge by the stone post): J raises the
   hookshot in first person; the stick aims (the red reticle); let go of J: the hook flies, its chain
   behind it. At the post's top band Link is pulled and catches its edge; lower down the hook sparks
   and comes back. Try walls, a pot, a rupee, an enemy.
3. **`eyes`** (the Shadow Temple's first room, with the hookshot): the eyes open as Link nears and
   shoot fire at him; hit one to break it.

## Milestone 2: The Lost Woods, the meadow and the Minuet

**Status:** done: built 2026-10-27, hand-tested 2026-10-29 (the adult maze's camera fixed on the
way: "that works"), committed and pushed on the user's ask.

**The answer:**
- **The Lost Woods as an adult:** Mido stands in room 3's way north and won't let Link by
  (0x1060, 0x1061) until he hears Saria's Song: "That melody?!" (0x1067); he steps aside
  (`EVENTCHKINF_0A`) and the way through rooms 4, 7 and 8 leads to the meadow.
- **The meadow's Moblins** (`En_Mb`, whole): five spear Moblins walk the maze's corridors (paths 0
  to 4) and charge Link once he's in their corridor (`EnMb_IsPlayerInCorridor`: 37 across, 400
  along), carrying him along on the spear; the club Moblin on the ramp strikes the ground, the
  quake and the shock wave running at Link. Hit, a spear Moblin falls; the club Moblin kneels after
  its strike and stands again. The Spirit Temple's Moblin (room 13) is the club type.
- **Sheik's Minuet** (`En_Xc` type 6): past z -2225 at the meadow's top her script starts
  (`gMeadowMinuetCs`); she drops from the sky, walks to Link, plays the Minuet of Forest on her harp
  and Link plays it back; then she walks back and throws her nut. The song is his
  (`EVENTCHKINF_50`, `ITEM_SONG_MINUET`); played anywhere, it warps to the meadow's pad.
- **The temple's ledge:** the tree at the meadow's top takes the hookshot all over; shot into its
  branch, Link is pulled up and drops onto the ledge under it, 200 over the top, and walks into
  the temple.
- **Kokiri Forest's ring of rupees** (`Obj_Mure3`, whole): six green rupees round a red one, 240
  over the bean's spot, out while the camera's within 1,150; the hookshot drags them in.

ADR 0098. Scripts: `scripts\run\game-minuet.bat` (menu 193: empty, `meadow`, `club`, `top`,
`warp`, `rupees`), `test-minuet.bat` (194), `sandbox-minuet.bat` (195).

### The survey's open points

- **The meadow tree's hookshot poly:** 73 of the meadow's 768 collision polys take the hookshot
  (surface word 1, bit 17): the whole tree at the top (polys 232 to 271 and 297 to 300: its trunk
  at x -145 to -250, z -3022 to -3091, from 480 to 792; its branch east to x 18 at 760 to 820), a
  stump by the Minuet's platform (272 to 296), and the maze's four target faces. The ledge is a
  floor at 680 (x -100 to 100 from about z -3025, then a walkway at x 0 to exit 2's polys 447 to
  450, z -3206 to -3406), under the branch. From z about -2850 the branch's face is about 340
  away, in the hookshot's reach (13 frames at 20 × 1.5: about 390).
- **`En_Mb`'s Spirit Temple placement:** room 13, params 0x0000 at (1569, -130, -1453): the club
  type, as the meadow's. The spear guard (-1) is placed nowhere (ported whole all the same).
- **How Link reaches the ledge in the original:** by the branch, from the meadow's top; the run
  does the same.

### What was built

- **`En_Mb`** whole (the helper's, `en_mb.rs`): every function of `z_en_mb.c` (gc-eu-mq-dbg's
  version branches); `func_800358DC` (the shock wave: `En_Part` -1, action 2) and `func_8002DDE4`
  as local copies. Two bakes (`En_Mb/spear`, `En_Mb/club`) and two `ootx` characters ("Moblin
  (spear)", "Moblin (club)"); the editor's "Moblin".
- **`En_Xc` type 6:** `func_80B3CA38`, `EnXc_MinuetCS`, `EnXc_BoleroCS` (its pass for the other
  types), `func_80B3D118`, `EnXc_SetLandingSFX`, `func_80B3D48C`, `func_80B3D750`,
  `EnXc_SetupFallFromSkyAction`, `func_80B3D8A4`, `EnXc_SetupWalkAction`, `_SetupHaltAction`,
  `_SetupStoppedAction`, `func_80B3C8CC`, `func_80B3C964`, `func_80B3C9DC` and actions 0 to 5;
  her root's motion as `En_Ru1`'s (`AnimTask_ActorMovement` in `animation_update`).
- **`Obj_Mure3`** whole; `Item_DropCollectible2` moved from `en_po_relay.rs` to `en_item00.rs`.
  The editor's "Rupee set".
- **The runs** (`playthrough.rs`; tests in `minuet_runs.rs`): `Route::LostWoodsAdult`,
  `Route::Minuet`, `Route::MinuetWarp`, `Route::ForestTemple`. The preset **`minuet`** (`hookshot`
  with `EVENTCHKINF_0A`, `EVENTCHKINF_50` and the Minuet). Pack format 38 (`out/data30`).

### Results

- The runs (frames):
  - the Lost Woods (`lost-woods-adult`): 1,577. The ocarina out by Mido 555, Saria's Song 603, his
    text read and he's off (`EVENTCHKINF_0A`) 976, the meadow 1,577;
  - the Minuet (`minuet`): 1,845. The script on 56, the song played back 1,154, the script over
    and Link free 1,845;
  - the warp (`minuet-warp`): 430. Played 77, "warp?" 231, on the meadow's pad 430;
  - the temple (`forest-temple`): 193. Raised 45, pulled 74, landed on the ledge 86, settled 107,
    in the temple 193; `CAM_MODE_HOOKSHOT_FLY` while he flies.
- The texts: Mido 0x1067, 0x106F, 0x1068; the Minuet 0x106C, 0x0870, 0x086D, 0x0073, 0x106D; the
  warp 0x0893, 0x088D.
- Tests: `minuet_runs` (5: the four runs and the maze's camera by age); `en_xc` (13, one new: type 6's trigger, fall and walk; the placeholder
  test now expects her ported); `obj_mure3` (1); `en_mb` (6, the helper's). 1,895 tests pass, 3
  ignored (two the level editor session's); `cargo test -p layering` passes; no warnings.
- Goldens: all 407 of `out/golden_base48`'s hashes the same, checked before recording (no earlier
  case enters the adult Lost Woods' room 3 or the adult meadow; the adult Kokiri Forest cases'
  8 frames don't bring the ring into view). 10 new cases (14 hashes): 421 hashes, 307 cases, the
  same over two runs (`out/golden_base49`). The hand test's camera fix moved one: `meadow_patrols/shot.png` (behind
  Link, not from above; the rest the same), re-recorded (`out/golden_base50`).

### Corrections and findings

- **The meadow maze's overhead camera is a child's** (the user's hand test, 2026-10-28: the adult
  maze showed it): its floor asks for bg camera 5 (`CAM_SET_MEADOW_BIRDS_EYE`), which
  `Camera_RequestSettingImpl` refuses (-5) to an adult in `SCENE_SACRED_FOREST_MEADOW`, so he keeps
  the camera behind him. The port had left that check out (noted as not modelled since GAME-08's
  child meadow); now the camera reads the scene and Link's age as the C does. Test:
  `the_maze_looks_down_on_a_child_only`.
- **The flight ends on the ledge:** after the pull into the branch's face Link drops straight onto
  the ledge below (680), as in the original; no climb onto the branch.
- **Mido's reach for the ocarina is 66** (30 plus his cylinder's 36) from where he stands, 60 from
  his home towards Link: the run stops 75 short of his home. Played farther off, Saria's Song is
  Navi's call to Saria (0x00E0).
- **`Obj_Mure3`'s switch flag is 0x3F in every placement:** a temporary switch, so the set comes
  back each visit; it's only set when a rupee is carried off (`Actor_HasParent`).
- **`En_Xc`'s `EnXc_BgCheck`** checks the floor (`UPDBGCHECKINFO_FLAG_2`), not the walls (the
  module's comment corrected).
- **Four `@bug (game)`s:** a spear Moblin killed from behind still falls on its back (the unused
  `gEnMbSpearFallFaceDownAnim` was likely meant); a charge's end lets Link go whoever holds him
  (only `PLAYER_STATE2_7` checked); the club Moblin's front triangles are registered but never
  placed (left at the origin); `Obj_Mure3`'s types 3 to 7 call past `spawnFuncs` (none placed).
- **The helper's share went as proposed** (`En_Mb`, in parallel with `En_Xc` 6 and `Obj_Mure3`).

### Known gaps

- The maze past the Moblins and the fights are the hand test's (the user's call 5).
- `En_Mb`'s `Rumble_Request` (BACKLOG #60). The club Moblin's shock wave starts from its club's
  place set at draw time (`EnMb_PostLimbDraw`), as in the C: a club Moblin not drawn doesn't strike.
- `Obj_Mure3`'s Kokiri Forest ring is the hookshot's for now; the adult bean lift is BACKLOG #29.

### How to check

```
scripts\run\test-minuet.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-minuet.bat
```

### By hand

`scripts\run\game-minuet.bat` (menu 193). WASD the stick (Shift walks), Space A, E B, Q Z, J/K/L
the C buttons, I C-Up, Enter Start.

1. **Empty** (the Lost Woods from Kokiri Forest, `hookshot`): right, north, right to Mido, who
   blocks the way north. L (C-Right) the ocarina, Saria's Song: his text, and he steps aside. North,
   left, north: the meadow.
2. **`meadow`** (the meadow's entrance, `hookshot`): through the maze past the spear Moblins (in a
   Moblin's corridor it charges; caught, Link is carried), up the ramp past the club Moblin (its
   strike's shock wave runs along the ground), to the top: Sheik drops in and teaches the Minuet.
3. **`club`** (below the club Moblin on the ramp): its strike, the quake and the shock wave; fight
   it (it kneels after a strike).
4. **`top`** (under the temple's ledge, `minuet`): J (C-Left) the hookshot, aim at the tree's
   branch over the ledge, let go: pulled up, Link drops onto the ledge; walk north into the temple.
5. **`warp`** (Hyrule Field, `minuet`): the ocarina, the Minuet of Forest, "warp?" yes: the meadow's
   pad.
6. **`rupees`** (Kokiri Forest's spawn 11, `hookshot`): the ring of rupees hanging over the
   bean's spot north-west of where Link starts; hookshot them in.

## Milestones 3 and 4: Inside the Forest Temple, to the boss key

**Status:** built 2026-12-25, the hand test owed ([HAND-TESTS-OWED](HAND-TESTS-OWED.md)). Built together: they share one object, one
scene draw and the same rooms.

**The answer** (the original's temple; its rooms' numbers in brackets):
- **The Stalfos** (6): two rise from the ground as Link comes near. Both beaten, the key's chest;
  Link up on the ledge over the room meets one more, the ceiling falls to be the upper floor, and a
  pair drops on it, each getting up again as long as the other stands. Then the bow's chest.
- **The lift** (2, 17) carries Link down to the basement and back. It sinks into the lobby's floor
  when the Poe sisters steal the flames (milestone 5) and rises once the four torches burn.
- **The courtyards** (7, 8) and the **well** (9): the east balcony's floor switch drains the water.
- **The block tower** (11): two blocks pushed onto their marks, Blue Bubbles on the ledges, and an
  eye switch at the top. **Shot, the corridor beyond (19) turns straight**, seen from inside it for
  80 frames; with it straight the boss key's chest is on the floor instead of the wall.
- **The other side** (14, 20): the eye is frozen; an arrow through the torch's flame melts the ice
  and the second corridor turns.
- **The falling ceiling** (15): it crushes Link unless he's under one of its holes.
- **The Wallmasters** (19, 20) and **the Floormaster** (18).
- **The basement** (17): the ring of walls turns an eighth at a push; behind it floor switches open
  its gates, the boss door's the last.

ADR 0100. Scripts: `scripts\run\game-forest.bat` (menu 196: its 13 starts below),
`test-forest.bat` (197), `sandbox-forest.bat` (198).

### What was built

- **The set pieces**, whole: `bg_mori_bigst.rs`, `_elevator`, `_hashigo` (placed nowhere: for the
  editor), `_hashira4`, `_hineri`, `_idomizu`, `_kaitenkabe`, `_rakkatenjo`, with `bg_mori.rs` for
  what they share; `obj_blockstop.rs`, `obj_ice_poly.rs`.
- **The enemies**, whole: `en_test.rs`; `en_bb.rs` (blue, green, big green, red with its flames,
  white with its streak); `en_wallmas.rs`; `en_floormas.rs`. `En_Part`'s pieces for them. Bakes,
  `ootx` characters and the editor's rows for each.
- **The scene:** `SDC_FOREST_TEMPLE`; one-points 3150 to 3240, 3260, 3261, 5120 and 6010;
  `CAM_SET_FOREST_BIRDS_EYE`.
- **The preset `forest-bow`**: `minuet` with the bow, room 6 cleared and its flags.
- **The runs** (`forest_runs.rs`), each from a debug start: `forest-lift`, `forest-bow`,
  `forest-twist`, `forest-well`, `forest-basement`.
- **The sandbox's `--switch` and `--clear`**, as the game's.

### Results

- The runs (frames):
  - `forest-lift`: aboard 77, in the basement 207;
  - `forest-bow`: the bow 456;
  - `forest-twist`: the bow drawn 50, the eye shot 64, the corridor straight 184;
  - `forest-well`: the switch 72, the well drained 225;
  - `forest-basement`: the walls turned 236, the switch 425, the gate open 468.
- Tests: `forest_objects` 13, `forest_runs` 5, `bow` 4, `en_test` 17, `en_bb` 12, `en_floormas` 11,
  `en_wallmas` 10.
- Goldens: all 421 of the last whole record the same (with the blue warp's, the sages' and the
  Sprout's changes for milestone 6 in as well). 17 new cases (23 hashes): 444 hashes, 324 cases.

### Corrections and findings

- **The survey was Master Quest's:** in the original the bow's room is 6 and the blocks' tower 11
  has two marks; the well's switch is a floor switch on the east balcony.
- **A debug start's switches come before its room** (and after it again): an actor that reads its
  switch at init saw it clear (`game-forest.bat straight`).
- **`@bug (game)`s kept:** a Wallmaster killed drops its item twice; the white Bubble's streak keeps
  its slot until the scene ends; the Stalfos' right foot is taken from its ankle, and at a facing of exactly 0x6000 it
  picks nothing.
- **`Bg_Mori_Hineri`** reads a second flag at init and does nothing with the answer, and checks for
  a camera setting nothing sets.

### Known gaps

- The invisible Stalfos and Floormasters (the Shadow and Spirit Temples') aren't drawn: the Lens of
  Truth, Phase 17 (BACKLOG #60). No rumble (#60).
- The lobby's flames, the paintings and Amy's blocks: milestone 5.

### How to check

```
scripts\run\test-forest.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-forest.bat
```

### By hand

`scripts\run\game-forest.bat` (menu 196). WASD the stick (Shift walks), Space A, E B, Q Z, R R, J
C-Left (the hookshot), K C-Down (the bow, in the `forest-bow` starts), L C-Right (the ocarina), I
C-Up, Enter Start.

1. **Empty** (the temple's door): the Wolfos, the first hall's Skulltula, the lobby.
2. **`stalfos`**: the two Stalfos: Z to lock on, R the shield; the music, their blocks and jump
   slashes, how they fall apart. The key's chest after.
3. **`upper`** (the floor over them): one Stalfos; beaten, the ceiling comes down; then the pair:
   one beaten alone puts itself together again.
4. **`bow`**: the bow's chest. Then the bow with K: arrows, on foot and in first person.
5. **`lift`**: step on, ride down, step off and on again to ride up.
6. **`blocks`** (the tower's foot): the two blocks to their marks (a chime each), the ladders, the
   Blue Bubbles (the shield puts out their flame, then the sword).
7. **`eye`** (its top): an arrow in the eye over the door: the corridor turning, from inside it.
8. **`hall`** (the corridor still twisted): it rolls as Link walks in. Wait on the spot: the shadow
   grows, step aside, fight the Wallmaster; or let it take you (back to the temple's door).
9. **`straight`** (the corridor straight): the boss key's chest at the end.
10. **`well`**: the floor switch: the water goes down; climb down into the well.
11. **`ice`**: aim at the eye through the torch's flame: the arrow lights, the ice melts; a second
    arrow for the eye. Touching the ice freezes Link.
12. **`ceiling`**: walk under it and stand in a hole; the camera from above.
13. **`basement`**: push the walls round to each alcove, the floor switches, the gates.
14. **`floormaster`**: it runs, rises and flies; cut down it's three; let one cling to Link; leave
    them and they grow together.

## Milestones 5 and 6: The Poe sisters, Phantom Ganon and the Forest Medallion (the exit)

**Status:** built 2026-12-25; the hand test owed ([HAND-TESTS-OWED](HAND-TESTS-OWED.md)).

**The answer:**
- **The lobby** (2): as Link comes in the four flames open into the Poe sisters, who carry them
  off; the lift sinks (switch 0x1B) and the room dims.
- **Joelle and Beth** (12, 13): each stair has three paintings and a Poe in one of them. She leaves
  when Link comes within 150 or aims at her from near, so she's shot from a distance. An arrow burns
  her painting; the last one lets her out.
- **Amy** (16): an arrow in her painting drops five blocks. Link has 60 seconds to push four of them
  into her picture; out of time they rise, turn a quarter and fall again, with 10 seconds more.
- **Meg** (2): the other three beaten, she cries where the lift stood. She and three fakes ring
  Link; the real one spins on her axis.
- Each beaten sister's flame goes back to her torch. With Meg's the lift rises, down to the
  basement and the boss's door.
- **Phantom Ganon** (`moribossroom`): to the middle of the room, then back towards the way in, and
  his intro starts. On horseback he comes out of one of six paintings, with a false one in another:
  arrows or the hookshot as he crosses. Then on foot in the air: his energy balls go back to him by
  the sword (or a bottle), he bats them, and the one he misses stuns him for the sword.
- **After him** the heart container, the adult's blue warp and its crystal, the Chamber of the
  Sages (Saria, the Forest Medallion), and Kokiri Forest with the Deku Tree Sprout.

ADR 0102. Scripts: `game-forest.bat` (menu 196: seven more starts below), `test-forest.bat` (197),
`sandbox-forest.bat` (198).

### What was built

- **`En_Po_Sisters`, `Bg_Po_Event`, `Bg_Po_Syokudai`** whole; one-points 3140 to 3190;
  `prim_lod_frac` as a draw value (the torches' and the title's flames).
- **`Boss_Ganondrof`, `En_fHG`, `En_Fhg_Fire`** whole, his body eaten away at the death texel by
  texel as the C writes it, `Effect_Ss_Fhg_Flash`, the custom lens flare (the Temple of Time's
  window has it too on layer 5), his title card.
- **`Door_Warp1`'s adult warp, `Demo_Sa` and `Obj_Dekujr`** whole (built with milestones 3 and 4).
- **An actor's init now puts what it spawns ahead of it** in its category's list, as
  `Actor_AddToCategory` before `Actor_Init` does.
- **The presets** `forest-boss-beaten` and `forest-medallion`; **the runs** `forest-boss` (his intro,
  to the first frame of the fight) and `forest-medallion` (the heart to the Sprout).

### Results

- `forest-boss`: the intro on 317, over 982. `forest-medallion`: the heart 640, into the warp 731,
  the Chamber 938, the Sprout 2,446, free again 5,155. Its texts: 0xC6, 0x106A, 0x108F, 0x1090,
  0x3E, 0x106B, 0x1062 to 0x1066.
- Tests: `po_sisters` 19, `boss_ganondrof` 15, `forest_medallion` 8, `forest_runs` 7.
- Goldens: 11 new cases; 4 earlier ones changed, each explained in `golden/README.md`.

### Corrections and findings

- **The first medallion was given and then lost its scene** (found by the `forest-medallion` run):
  the warp chose its way out twice. The C stops the second choice by setting `nextCutsceneIndex` to
  `CS_INDEX_NONE`, which is 0; the port had 0xFFEF (`NEXT_CS_INDEX_NONE`), so a frame later, the
  medallion's flag set, Link was sent to the meadow. The child's warps had the same constant.
- **The buttons' status in a cutscene:** `Interface_Update` leaves `func_80083108` out of cutscene
  layers. The port ran it always, which cleared the flag a skipped demo leaves for the title's logo
  and showed the buttons in the Sapphire's scene.
- **`@bug (game)`s kept:** `En_Fhg_Fire`'s profile has id 0 (the Player's); the body's decay
  runs one texel past each mask; the charge waits for a timer that never comes, so its spear isn't
  heard; the horse's fog is red in all three channels after a painting; the heart container is 200
  south after the fight and 200 east when the room is entered again.

### Known gaps

- No rumble (BACKLOG #60). The decay's writes over the face's own textures aren't made: the face is
  drawn in the intro alone.

### How to check

```
scripts\run\test-forest.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-forest.bat
```

### By hand

`scripts\run\game-forest.bat` (menu 196), the keys as in milestones 3 and 4.

1. **`flames`**: the lobby's intro: the four sisters, their laugh, the lift sinking.
2. **`joelle`**, **`beth`**: the paintings from a distance with the bow (K); walk near one and she
   leaves it, laughing. All three burnt, the fight: she spins at Link (hard then), falls back,
   vanishes when targeted for long, flees when hurt. Her flame to the lobby's torch.
3. **`amy`**: her painting with an arrow, the blocks fall. The picture in 60 seconds; or let the
   time run out once.
4. **`meg`**: walk to her in the middle of the lobby. The ring of four: which is real, the fakes'
   laugh; beaten, the flame, the chime, the lift rising.
5. **`boss`**: to the middle, then back towards the way in: the intro (his own face, then the mask).
   The paintings: which one he comes from; an arrow, the hookshot. In the air: the volley with the
   sword, a spin attack and an empty bottle; the hookshot on him while he's stunned; his charge once
   he's nearly beaten. Is the white-out when the lightning bursts near the camera as strong in the
   real game? The hoofs, the laughs, the warps by ear. His death and his words.
6. **`beaten`**: the heart, the blue warp and its crystal, Saria in the Chamber, the medallion, the
   Sprout. Then talk to the Sprout again.

## Phase 14's end (the exit review, 2026-12-25)

- **Exit met, headless:** the Forest Medallion (`forest-medallion`), Link free in Kokiri Forest.
- **Owed:** the hand tests of milestones 3 to 6.
- **Phase 15** (the Fire Temple) starts from the preset `forest-medallion`.
