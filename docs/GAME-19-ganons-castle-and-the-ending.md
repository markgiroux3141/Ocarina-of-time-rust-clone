# GAME-19: Ganon's Castle and the ending

**Goal:** Phase 19 of the [roadmap](ROADMAP.md): Zelda unveiled in the Temple of Time and the Light
Arrows, the Great Fairies' spells and the magic arrows, the rainbow bridge, the castle's six trials and
its tower, Ganondorf, the way down as it falls, Ganon, the sages, the flashback, the credits. Exit
(ROADMAP's outline): the credits.

**Status:** built whole 2026-12-26; the hand test owed ([HAND-TESTS-OWED](HAND-TESTS-OWED.md)). The
phase starts from the preset `spirit-medallion` (Phase 18's exit). Surveyed and decided under the
standing order ("just keep working through this list"): the recommended call taken on each point.

| # | Milestone | Status |
|---|---|---|
| 1 | The spells and the magic arrows | built (2026-12-26), the hand test owed |
| 2 | The castle: the bridge, the six trials, the barriers, the pillars | built (2026-12-26), the hand test owed |
| 3 | The tower's top: Ganondorf | built (2026-12-26), the hand test owed |
| 4 | The escape with Zelda, the tower's fall | built (2026-12-26), the hand test owed |
| 5 | Ganon, the ending and the credits (the exit), and the Light Arrows' scene | built (2026-12-26), the hand test owed |

Scripts: `scripts\run\game-ganon.bat` (menu 214), `test-ganon.bat` (215), `sandbox-ganon.bat` (216).
[ADR 0107](adr/0107-ganons-castle-and-the-ending.md).

## The survey

Checked against the decomp and the original's pack: `ootx scene-info` on the scenes below, every layer,
and the cutscene scripts' destinations (`CS_DEST_*`) from the Chamber to "The End".

| Scene | What was missing | Notes |
|---|---|---|
| `tokinoma` (the Temple of Time) | `En_Zl2`, `En_Xc` type 4, `Demo_6K`'s light | layers 12 to 14: Sheik unveiled, the arrows, the crystal |
| `ganon_tou` (outside) | `Bg_Gjyo_Bridge`, `Bg_Heavy_Block`, `Object_Kankyo`'s sparks | the way to the third Great Fairy's fountain under the pillar |
| `ganontika` (the castle) | the `Bg_Gnd_*`, `Demo_Kekkai` | rooms 2 to 4 water, 5 to 7 forest, 9, 8, 10 and 11 light, 14 and 15 fire, 12 and 13 shadow, 17 to 19 spirit |
| `ganon` (the tower), `ganon_boss` | `En_Ganon_Organ`, `Boss_Ganon`, `Bg_Ganon_Otyuka`, a written `En_Ganon_Mant` | |
| `ganon_final`, `ganon_sonogo`, `ganontikasonogo` (the fall) | `En_Zl3`, `Bg_Zg`, `En_Eg`, `Demo_Gt` | layer 4 of the first is the collapse itself |
| `ganon_demo` (the last arena) | `Boss_Ganon2`, `Demo_Gj` | |
| the Chamber, `hiral_demo`, `spot00`, twelve credits stops, `nakaniwa` | `Demo_Ec` (31 dancers), `En_Zl1`'s last scene, `Demo_Geff`, `End_Title`, `En_Horse_Zelda`, `En_Horse_Ganon`'s credits, the staff's own texts, the tint | |
| Link | the three spells, the three magic arrows and what they cost | |

About 26,100 lines of C; Ganondorf 5,100 of them, Ganon 3,400.

### The calls

- **Five milestones;** the escape, the last cutscenes and Ganon by helpers in worktrees of their own.
- **No fight is scripted,** nor the castle's route: a start in each room.
- **The ending is one run,** from Ganon sealed to "The End", A pressed only where a box waits: the
  scripts lead from one to the next by themselves.
- **Granny's shop with it** (`En_Ds`): the last of the trade sequence's people but Fado.

## What was built

**Milestone 1**
- **Farore's Wind, Nayru's Love, Din's Fire:** their casting, their costs, the point set and the
  question to go back, the shield carried from room to room and given back after a song.
- **The Fire, Ice and Light Arrows,** from the pause menu's equipping to what they do where they land.

**Milestone 2**
- **The bridge of light** the six sages make, with Rauru's words.
- **The trials:** the ice blocks pushed and the wind, the lamps, the boulders of the light trial, the
  sinking platforms over the lava, the web of the spirit trial, the invisible walls; each one's
  barrier broken by a Light Arrow; the tower's barrier gone after the sixth.
- **The black pillars** the Golden Gauntlets lift and throw, in the castle and outside it.

**Milestone 3**
- **Ganondorf:** the organ and the cape, his light ball struck back with the sword or
  an empty bottle, the great one, the floor's tiles, his death, the tower beginning to fall. The cape
  is written point by point, as dim as the C's short normals make it.

**Milestone 4**
- **The way down:** Zelda running ahead and opening the bars, the 180 seconds over seven scenes, the
  rocks and the fire, the two Stalfos, the ReDeads; the collapse, piece by piece.

**Milestone 5**
- **Ganon:** the sword knocked away, the ring of fire, the walls he breaks, the tail, the Master Sword
  given back, the last blow.
- **The ending:** the sages' seal, Ganondorf's oath, the ocarina given back, twelve places of Hyrule
  under the staff roll, the dance at Lon Lon Ranch, the statues' farewell, the Master Sword asleep, the
  courtyard, the picture turning to sepia, "The End".
- **The Light Arrows' scene** in the Temple of Time.

**Shared:** the frame in shades of one colour (`eng_render::vis_mono`, `VisMono_Draw`), the staff roll's
own table of texts, a draw's normals shorter than full, textures of the scene's file written as the
game runs (the tower's windows), lists that cull the front (Link's reflection), the scenes' shaking
draw configs, the last overlays' one-points.

**The presets** `spells`, `magic-arrows`, `castle`, `castle-tower`, `castle-escape`, `ganon`. **The runs**
`light-arrows`, `ending`.

## Results

- `light-arrows`: 8,173 frames from the temple's door to Link free, the Light Arrows his. `ending`:
  12,100 frames through 22 scenes and layers, 47 texts, to "The End".
- Tests: `spells` 6, `arrows` 10, `ganons_castle` 16, `boss_ganon` 19, `en_ganon_mant` 11, `escape` 12,
  `boss_ganon2` 11, `last_cutscenes` 8, `en_xc` 18, `credits` 2, `ending_runs` 2, `demo_6k` 3,
  `demo_du` 7, `demo_gt` 3, `en_horse_zelda` 1, `en_ds` 3.
- Goldens: 28 new cases. 6 of the 600 earlier hashes changed, each proved
  ([golden/README.md](../golden/README.md)).
- Every actor placed or spawned in the phase's scenes is ported.

## Corrections and findings

Mistakes of earlier phases, found here and put right:

- **Seven kinds of broken things threw no pieces:** small crates, beehives, the Fire Temple's walls, the
  bombed rocks (`Obj_Bombiwa`), the Spirit Temple's goddess, its pillars. Their fragments were
  asked for, but their lists weren't among those the effect draws (`KAKERA_DLISTS`). A list that isn't
  there is an error in the log now.
- **A dead Link's feet still followed the floor.** The C stops that when he's dead, or casting.
- **Two of the cutscenes' commands were only logged:** the picture in black and white, and in sepia.
- **The Master Sword's shine in the model viewer** was recorded with a viewer older than Phase 16's
  change: its picture is what the game's has been since.

From the C:

- **`@bug (game)`s kept,** each in its module's docs. Ganon's intro never ends without Navi; the
  sword-giving step runs on every frame; Zelda looks for the falling rocks' maker in the wrong list; a
  warp song leaves Nayru's Love off; one dancer's eyes are drawn from a segment her head doesn't read.
- **Choices where the C's behaviour is memory's:** 25 frames in which Ganondorf's animation drives
  Ganon's skeleton leave the joints at zero.

## Known gaps

- **No sound of the phase has been listened to,** nor anything compared with the console side by side.
- **Not seen in a picture yet:** Ganon's second swing of the pair, a wall he breaks, Link burning in the
  ring, a Light Arrow's hit on either; the web of the spirit trial burning.
- **No rumble** (BACKLOG #115), no combiner noise (#116).
- **Fado's part of the trade,** and masks (#39): Phase 20.

## How to check

```
scripts\run\test-ganon.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-ganon.bat
```

## By hand

`scripts\run\game-ganon.bat` (menu 214). WASD the stick (Shift walks), Space A, E B, Q Z, R R, J
C-Left, K C-Down, L C-Right, I C-Up, Enter Start; what's on the C buttons is at the top of the script.

**Before the castle**

1. **Empty**: the scene plays through: Sheik, the three who hold the Triforce, Zelda, the Light Arrows,
   the crystal. Go out and in again: it doesn't come back.
2. **`spells`**: Farore's Wind set, then used again (return, or let it go); Nayru's Love, a hit taken in
   it, a song played in it; Din's Fire. **`torches`**: Din's Fire on the ring of torches: the Shadow
   Temple opens.
3. **`arrows`**: each one shot, and changed on the pause menu; the magic they take.

**The castle**

4. **`bridge`**: over the intro, to the edge: the six lights, the bridge, across it. **`pillar`**: the
   black pillar by the fountain, lifted and thrown.
5. **`water`**, **`water2`**, **`water3`**: blue fire, the ice blocks pushed into the holes in time, the
   barrier and a Light Arrow.
6. **`forest`** to **`forest3`**; **`light`** (the pillar at its door), **`light2`** (the boulders, on a
   clock), **`light3`** (the wall that isn't there: the Lens).
7. **`fire`** (the platforms sink; the rupees; the pillar), **`fire2`**; **`shadow`** (the invisible
   ways), **`shadow2`**; **`spirit`** (the statues), **`spirit2`** (the web and the light: the Mirror
   Shield), **`spirit3`**.
8. After the sixth barrier: the tower's goes. **`tower`**: up through its fights.

**Ganondorf and the way down**

9. **`ganondorf`**: his words; the ball sent back with the sword, the spin attack, an empty bottle; the
   great one sent back with the spin attack or the Mirror Shield; stunned, a Light Arrow, across with the
   Longshot, the sword; the tiles that fall, and the way back up; to die and come back; his end.
10. **`escape`**: after Zelda, all the way down; speak to her; the clock over each door.
    **`stalfos`**: the two. **`lastdoor`**: out of the castle. Once, let the clock run out.

**Ganon and the ending**

11. **`ganon`**: to the middle: he rises, the sword is lost. The hammer or Biggoron's Sword on his tail,
    between his legs, a Light Arrow to stun him; the walls he breaks, and a bomb on one; the ring of
    fire. Down once: the Master Sword by Zelda, or wait until he's up again. Another weapon can't end
    him; the Master Sword's last blow does.
12. **Then watch it all** to "The End" (or **`ending`**, from the sages; **`credits`**, **`dance`**,
    **`theend`** start further on). Listen, too: nobody has heard it yet.

**Earlier places, changed here**

13. **Things that break** throw their pieces: small crates, beehives, the Fire Temple's bombed walls,
    the Spirit Temple's statue and pillars.
14. **Granny's shop** behind Kakariko's potion shop (`ENTR_POTION_SHOP_GRANNY_0`): the Odd Mushroom
    brewed, and the Blue Potion for 100 rupees.
15. **The game over:** Link's legs as he lies.

## Phase 19's end (the exit review, 2026-12-26)

- **Exit met, headless:** the credits, to "The End" (`ending`).
- **The story can now be played from its first scene to its last.**
- **Owed:** the whole phase's hand test.
- **Phase 20** (breadth) has the games and people left: the masks, the shooting gallery and the bowling
  alley, the treasure box shop, fishing, the gossip of the trade sequence, the minimap and the pause
  menu's missing pages.
