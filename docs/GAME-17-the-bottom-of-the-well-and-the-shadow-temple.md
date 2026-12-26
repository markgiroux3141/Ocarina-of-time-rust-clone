# GAME-17: The Bottom of the Well and the Shadow Temple

**Goal:** Phase 17 of the [roadmap](ROADMAP.md): with the Forest, Fire and Water Medallions, Kakariko
burns, Sheik teaches the Nocturne of Shadow; the child brings the Lens of Truth out of the Bottom of
the Well; the adult clears the Shadow Temple: Dead Hand and the Hover Boots, the invisible walls and
floors, the ship, Bongo Bongo. The blue warp gives the Shadow Medallion. Exit (ROADMAP's outline): the
Shadow Medallion.

**Status:** built whole 2026-12-26; the hand test owed ([HAND-TESTS-OWED](HAND-TESTS-OWED.md)). The
phase starts from the preset `water-medallion` (Phase 16's exit). Surveyed and decided under the
standing order ("just keep working through this list"): the recommended call taken on each point.

| # | Milestone | Status |
|---|---|---|
| 1 | The Nocturne: Kakariko burning, the shadow out of the well, Sheik | built (2026-12-26), the hand test owed |
| 2 | The Lens of Truth, the Bottom of the Well, Dead Hand | built (2026-12-26), the hand test owed |
| 3 | The Shadow Temple's set pieces, the ship | built (2026-12-26), the hand test owed |
| 4 | Bongo Bongo and the Shadow Medallion (the exit) | built (2026-12-26), the hand test owed |

Scripts: `scripts\run\game-shadow.bat` (menu 208), `test-shadow.bat` (209), `sandbox-shadow.bat` (210).
[ADR 0105](adr/0105-the-bottom-of-the-well-and-the-shadow-temple.md).

## The survey

Checked against the decomp and the original's pack: `ootx scene-info` on `HAKAdan` (23 rooms),
`HAKAdanCH` (7 rooms), `HAKAdan_bs`, and the layers of `spot01` and `spot02` an adult meets.

| Scene | What was missing | Notes |
|---|---|---|
| `spot01` (Kakariko), layer 4 | `En_Xc` type 5, `Demo_Shd`, `En_Syateki_Niw` | the first part of the Nocturne; the fires and smoke are Phase 15's `Bg_Hidan_*` and `Bg_Spot17_Funen` |
| `spot01`, the child's | `Bg_Spot01_Idosoko` | the stone at the bottom of the dry well |
| `HAKAdanCH` (the Well) | `Bg_Haka_Megane`, `_Water`, `_Huta`, `_Zou`, `En_Dh`, `En_Dha` | the water let out (room 0), the coffins (2), the Lens behind Dead Hand (4) |
| `HAKAdan` (the temple) | `Bg_Haka_Gate`, `_Ship`, `_Trap`, `_Tubo`, `_MeganeBG`, and the Well's | the riddle of the bird (2), Dead Hand and the Hover Boots (4), the ship and the statue (21) |
| `HAKAdan_bs` | `Boss_Sst`, `Bg_Sst_Floor` | one overlay, 3,600 lines with its collision tables |
| `kenjyanoma` (the Chamber) | `Demo_Im` 0 (BACKLOG #53, #110) | `CHAMBER_CS_SHADOW` |
| Everywhere | the Lens of Truth, the rooms' lens mode | `Actor_DrawLensActors`; six rooms of the temple and three of the Well hide with it, the others show |

About 9,900 lines of C; Bongo Bongo 3,620 of them.

### The calls

- **Four milestones,** Dead Hand with the Nocturne's actors, and Bongo Bongo, by helpers in worktrees
  of their own.
- **`Demo_Im` whole:** Impa's sealing (type 2, the trial's too) and ending (6) come with her medallion;
  the scenes that call them are Phase 19's.
- **`En_Syateki_Niw` whole,** its gallery and bowling halves too; `En_Bom_Bowl_Man` who sets it up is
  Phase 20's.
- **Din's Fire stays out:** the temple's door on the graveyard needs it. The spells are a piece of
  their own (the roadmap's cross-cutting gaps). The starts go inside.
- **No fight is scripted,** nor the temple's route: a start in each room.

## What was built

**Milestone 1**
- **The Nocturne:** the village burning, the well's cover thrown off, what flies out of it over the
  roofs (`Demo_Shd`), Sheik thrown, the lesson and the farewell (`En_Xc` type 5). The warp to the
  graveyard.

**Milestone 2**
- **The Lens of Truth** (`oot_game::lens`): its circle and its red tint, the actors it shows or takes
  away by the room's lens mode, now imported with each room. With it, everything built earlier for the
  Lens is seen: the invisible ReDead, the invisible Stalfos and Floormaster, the scythe.
- **The Bottom of the Well:** the false walls and floors, the water let out, the coffins and what's in
  them, the rubble.
- **Dead Hand** and its hands, for the Well and the temple.

**Milestone 3**
- **The Shadow Temple's overlays** (`Bg_Haka_*`), whole: the bird's riddle, the guillotines, the
  spiked crushers, the closing walls, the fans, the platforms seen only through the Lens, the elevator,
  the skull pots, the bird statue that falls into a bridge, the ship and its bells.

**Milestone 4**
- **Bongo Bongo:** the head, the hands, the drum that bounces Link, the ice, his shadow, his title card.
- **The way out:** the graveyard by the blue warp, Impa's medallion.

**Shared:** one-points 3390, 3400, 6001; the Shadow Temple's and the Well's draw config.

**The presets** `nocturne`, `shadow-temple`, `shadow-hover`, `shadow-boss-beaten`, `shadow-medallion`,
`well`, `well-lens`. **The runs** `nocturne`, `nocturne-warp`, `shadow-boss`, `shadow-medallion`.

## Results

- `nocturne`: 3,885 frames, the village burning to the song learned. `shadow-medallion`: 3,216 frames
  from the heart to Link free in the graveyard.
- Tests: `shadow_runs` 4, `lens` 4, `haka_objects` 15, `en_dh` 12, `boss_sst` 17, `en_xc` 16,
  `demo_im` 4, `demo_shd` 3, `en_syateki_niw` 7, `bg_haka_sgami` 3.
- Goldens: 25 new cases. 3 of the 530 earlier hashes changed, each proved
  ([golden/README.md](../golden/README.md)).
- Every actor of the Well, the Shadow Temple and Bongo Bongo's room is ported.

## Corrections and findings

- **The sun was drawn as a grid of small stars** since GAME-06, and is now one star. Its display list
  turns off the texture's perspective correction (`G_TP_NONE`), and the console's RDP then takes the
  texture coordinates at half. The interpreter in `eng_gbi` halves them now, for every list.
- **The room's lens mode was never imported,** nor whether a room forbids the warp songs.
- **Two bakes needed the bit put back:** the 2D sprites, the Lens's mask and the Song of Storms'
  screen, which we draw as quads where the console draws texture rectangles.
- **`@bug (game)`s kept,** each in its module's docs: cutting the hand that holds Link doesn't free
  him; Dead Hand's blocked bite answers only in its first frames; its hands' shadows fall at the
  scene's origin; the hidden platform jumps to the side on its first trip; a burnt spiked wall still
  counts; the skull wall's pieces fall through the floor; Bongo Bongo's short intro needs an early
  second bounce; Kakariko's cucco in the Nocturne has a size of 0, heard and never seen.

## Known gaps

- **Din's Fire** isn't in: the temple's own door in the graveyard can't be opened by hand yet, nor the
  spiked walls and the torches lit with it. Fire arrows wait with the magic arrows.
- **No combiner noise** (BACKLOG #116): the shadow over Kakariko is a flat dark brown; the console's
  shimmers towards blue.
- **No rumble** (BACKLOG #115): Bongo Bongo's drum, the ship, the crushers.
- **Bongo Bongo's highlights** turn with the view.
- **Not seen in a picture yet:** Bongo Bongo's sweep, punch, clap and grab.

## How to check

```
scripts\run\test-shadow.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-shadow.bat
```

## By hand

`scripts\run\game-shadow.bat` (menu 208). WASD the stick (Shift walks), Space A, E B, Q Z, R R, J
C-Left (the ocarina), K C-Down (**the Lens**), L C-Right (the longshot; bombs as a child), I C-Up,
Enter Start (the Hover Boots are on the equipment page).

**Kakariko and the graveyard**
1. **`nocturne`**: the fires, the well's cover, the shadow over the roofs and its two sounds, Sheik
   thrown, the lesson. Then the Nocturne anywhere. **`graveyard`**: the pad and the closed door.

**The Bottom of the Well (a child)**

2. **`well`**: without the Lens: the false walls to walk through, the holes in the floor. Zelda's
   Lullaby at the triforce: the water goes down. **`welllens`**: the same with the Lens: its circle,
   the magic it uses, on and off, off as the magic ends.
3. **`welldeadhand`**: a hand takes Link: mash free; the head comes down: hit it; it digs in and comes
   up; four hands cut bring it up; a bomb over it; its death; its music; its mark through the Lens
   while it's buried. The Lens of Truth's chest.
4. **`coffins`**: the torches lit (a Deku Stick) and the lids off: Fire Keese, a Gibdo.
   **`basement`**: the rooms under the holes, the invisible paths.

**The Shadow Temple**

5. **Empty**: the temple's door: the false wall ahead. **`lens`**: another beside it. **`beamos`**: the bird to turn to the
   true skull (seen with the Lens), and the floor that opens under a wrong one.
6. **`deadhand`**: as in the Well, stronger; the Hover Boots. Then the boots across a gap.
7. **`scythe`**, **`guillotine`**, **`platforms`** (the falling blades and the platforms seen only
   through the Lens), **`umbrella`** (the crushers; the block pushed under one), **`spikes`**.
8. **`pots`**: a bomb in a great skull pot: the key. **`likelike`**: the scythe seen only through the
   Lens, the silver rupees, the gate. **`fans`**: blown back, blown across, held by the Iron Boots.
9. **`ship`**: Zelda's Lullaby on the triforce: the bells, the river, the Stalfos on board, the text, and
   off before it sinks. **`statue`**: a bomb flower shot across the river: the bridge.
10. **`maze`**: the invisible walls. **`walls`**: the spiked walls closing (crushed at the end).
    **`skull`**: the three pots going round. **`door`**: the boss's door, the platforms before it.
11. **`boss`**: down the hole; his long intro, and the short one on a second try; the bounces, the
    items hopping; the hands' slam, sweep, punch, clap and grab, and control back after each; both
    hands hit, the Lens on, an arrow in the eye as he charges; an ice arrow isn't in yet; the head
    stunned, the sword and the longshot; his death.
12. **`beaten`**: the heart, the warp, Impa and the medallion, the graveyard; his room entered again.
13. **The sun,** in Hyrule Field at any hour, and its glare at dawn and dusk: one star.

## Phase 17's end (the exit review, 2026-12-26)

- **Exit met, headless:** the Shadow Medallion (`shadow-medallion`), Link free in the graveyard.
- **Owed:** the whole phase's hand test.
- **Phase 18** (Gerudo Valley, the fortress, the Spirit Temple) starts from the preset
  `shadow-medallion`.
