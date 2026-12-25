# GAME-10: Zora's River, Zora's Domain, Lake Hylia, Zora's Fountain and Jabu-Jabu's Belly

> **Since [ADR 0099](adr/0099-the-original-game.md) (2026-12-25) the game is the original, not Master
> Quest.** The dungeon rooms, flags and routes below are Master Quest's, as this was built.

**Goal:** Phase 11 of the [roadmap](ROADMAP.md): child Link with the Kokiri Emerald and the Goron's
Ruby up Zora's River (the waterfall opened by Zelda's Lullaby) into Zora's Domain, the silver scale
from the diving game, Ruto's letter from the bottom of Lake Hylia, King Zora moved aside, a fish
for Lord Jabu-Jabu, Jabu-Jabu's Belly (Master Quest) and its boomerang, Barinade, Ruto's warp and
the Zora's Sapphire; then, with the three stones, Zelda's escape, the Ocarina of Time in the moat
and the Song of Time. Exit (ROADMAP's outline): the Zora's Sapphire, then the Ocarina of Time.

**Status:** surveyed, proposed and decided (2026-10-20; the user took every recommendation: the
calls' section). The phase starts from the `fairy-magic` preset (GAME-09's exit review). **Done**
(2026-10-23): its nine milestones built (the ninth's hand test deferred, the user's call:
[HAND-TESTS-OWED.md](HAND-TESTS-OWED.md)) and its exit review (the last section): Phase 12 starts
from `ocarina-of-time`.

| # | Milestone | Status |
|---|---|---|
| 1 | Water and bottles | done (2026-10-20) |
| 2 | Zora's River and Zora's Domain to the silver scale | done (2026-10-21) |
| 3 | Ruto's letter, King Zora and Lord Jabu-Jabu | done (2026-10-21) |
| 4 | Jabu-Jabu to the boomerang | done (2026-10-21) |
| 5 | Jabu-Jabu to Barinade | done (2026-10-22, hand-tested) |
| 6 | Barinade and the Zora's Sapphire (the exit's first part) | done (2026-10-22, hand-tested) |
| 7 | The Ocarina of Time and the Song of Time (the exit's second part) | done (2026-10-22, hand-tested) |
| 8 | The rest of Jabu-Jabu | done (2026-10-22, hand-tested) |
| 9 | The frogs and the scarecrows | done (2026-10-23, the hand test deferred) |

## The survey

Checked against the decomp (52a510f) and the pack (`out/data26`), not against earlier notes. Line
numbers are the decomp's; `ootx scene-info` was run on every layer of the phase's scenes (and
Hyrule Field's and the Temple of Time's for the moat), `ootx cutscene` on the scripts named.
`baseroms/gc-eu-mq-dbg/config.yml` uses `bdan_mq.xml` for the dungeon and `bdan_boss.xml` for
Barinade's room.

### The scenes and their layers

The entrance intros (`sEntranceCutsceneTable`, `z_demo.c:122-157`) play on whatever layer is loaded:
`ENTR_ZORAS_DOMAIN_0` (`EVENTCHKINF_A4`, `gZorasDomainIntroCs`), `ENTR_LAKE_HYLIA_0` (`_B1`,
`gLakeHyliaIntroCs`), `ENTR_ZORAS_FOUNTAIN_2` (`_B7`, `gZorasFountainIntroCs`), `ENTR_JABU_JABU_0`
(`_B5`, `gJabuIntroCs`: 300 frames, camera only, the title card at 10), all for both ages;
`ENTR_HYRULE_FIELD_16` (`_A9`, `gHyruleFieldGetOoTCs`) a child's only. Zora's River has none.

| Scene | Layer | Cutscene | Who meets it |
|---|---|---|---|
| `spot03` (Zora's River) | 0, 1 | | a child (layer 1's header is 0: layer 0) |
| | 2, 3 | | an adult (Phase 16) |
| `spot07` (Zora's Domain) | 0, 1 | | a child (layer 1 = layer 0) |
| | 2, 3 | | an adult (Phase 16) |
| | 4 | `gZorasDomainCreditsCs` | the credits (Phase 19; `gLakeHyliaCreditsCs`' terminator 61 sets `CS_INDEX_0`, `z_demo.c:1057-1061`) |
| `spot08` (Zora's Fountain) | 0 | | a child by day |
| | 1 | | a child by night: its own header (0x4550), layer 0's actors plus `En_Sw` 0xB204 |
| | 2, 3 | | an adult (Phase 16) |
| | 4 | `gZorasFountainSapphireCs` | **this phase**: Ruto's blue warp (`z_door_warp1.c:622-629`, `CS_INDEX_0`) |
| | 5 | `gZorasFountainUnusedJabuCs` | nobody: nothing sets `CS_INDEX_1` for the fountain (the map select only) |
| | 6 | `gZorasFountainCreditsUnusedCs` | nobody: `CS_DEST_ZORAS_FOUNTAIN_CREDITS` ends no script |
| `spot06` (Lake Hylia) | 0, 1 | | a child (layer 1 = layer 0) |
| | 2, 3 | | an adult (Phase 16) |
| | 4 | `gLakeHyliaRestoredCs` | Phase 16 (`gWaterMedallionCs`' terminator 21, `z_demo.c:792-797`) |
| | 5 | `gLakeHyliaCreditsCs` | the credits (Phase 19; `gGoronCityCreditsCs`' terminator 59, `z_demo.c:1043-1048`) |
| `hylia_labo` (the lab) | 0 to 3 | | everyone (one set of placements) |
| `bdan` (Jabu-Jabu, MQ) | 0 to 3 | | everyone (one set) |
| | 4 | `gJabuRutoObtainingSapphireUnusedCs` | nobody: an unused layer shaped like the original game's |
| `bdan_boss` (Barinade) | 0 to 3 | | everyone (one set) |
| `spot00` (Hyrule Field) | 1 | | **a child with the three stones** (`z_play.c:426-434` forces layer 1 by day and night; layer 0 otherwise): adds `Item_Ocarina` 0x0003 and `En_Mm`, drops the four owls |
| | 5 | `gHyruleFieldZeldaEscapeCs` | **this phase**: the drawbridge sets `CS_INDEX_1` (`z_bg_spot00_hanebasi.c:231-236`) |
| `tokinoma` (Temple of Time) | 11 | `gTempleOfTimeSongOfTimeCs` | **this phase**: `CS_INDEX_7` from `gHyruleFieldZeldaSongOfTimeCs`' terminator 52 (`z_demo.c:990-995`) |

**Corrections to `scripts/coverage.py` (proposed):**
- `SCENES`: `spot07` gains `{4: 19}`; `spot06` `{5: 19}` (4 stays 16); `spot08` `{5: None, 6: None}`;
  `tokinoma` `{11: 11}`; `spot00` becomes `{1: 11, 5: 11, 6: 19, 7: 20, 8: None, 9: 19, 10: 13, 11:
  19, 12: 8}`, and its comment is wrong: 8 is `gHyruleFieldGetOoTCs` (the map select's only: in
  play it runs on layer 1 by the entrance table), 9 the credits, 11 before the credits.
- `ACTORS`: `"Bg_Spot08_Iceblock": 16` (placed in the fountain's child layers as 0x0214 but killed
  for a child, `z_bg_spot08_iceblock.c:325-328`): **the only actor whose first phase moves.**
  `"Item_Ocarina": 11` becomes redundant with `spot00`'s layer 1 (harmless).
- Side effect: with `spot08`'s 5 and 6 at `None`, **`En_Fish` loses its only placements** and moves
  to "only spawned" (`Obj_Mure` type 2 and Player's bottle spawn it). It's still this phase's
  (Lord Jabu-Jabu's bait).

### The route a child takes

From `fairy-magic` (in Kakariko after the owl's flight). What the save lacks for it, the route
gives: the silver scale, Ruto's letter (in its own bottle), the empty bottle (King Zora's), the
fish, the boomerang. **The diving game costs 20 rupees; the save has 16.**

1. **Hyrule Field to Zora's River:** field exit 3, `ENTR_ZORAS_RIVER_0`, spawn 0 in room 0; no
   intro. Two Octoroks (`En_Okuta` 0xFF00), two blue Tektites (`En_Tite` 0xFFFE, ported). Optional:
   the owl (`En_Owl` 0x01BF, ported: 0x4031 within 360 with Saria's Song and the lullaby, killed
   once `EVENTCHKINF_39`, `z_en_owl.c:204-212, 581-599`), the bean seller (`En_Ms`, a child's
   only, `z_en_ms.c:92-95`) by the soft soil, the boulders over a grotto, gossip stones, cuccos,
   a Skullwalltula in room 1.
2. **The waterfall** (room 1): the song spot `En_Okarina_Tag` 0x07F8 (type 1, switch 0x38, ported)
   asks for Zelda's Lullaby (`z_en_okarina_tag.c:205-228`) and sets switch 0x38 and
   `EVENTCHKINF_39` (`:249-263`); `Bg_Spot03_Taki` 0x0038 sees the switch, starts one-point **4100**,
   fades its vertices out and drops its collision for 400 frames, then closes and clears the
   switch (`z_bg_spot03_taki.c:60, 79-116`): the song is played on every visit. Behind it, exit 3,
   `ENTR_ZORAS_DOMAIN_0`.
3. **The frogs** (`En_Fr`, room 0's log; params 0 the invisible song spot, 1 to 5 the frogs,
   `z_en_fr.c:261-290`): Zelda's Lullaby, Epona's, Saria's, the Sun's Song and the Song of Time give
   a purple rupee the first time each (`EVENTCHKINF_SONGS_FOR_FROGS_*` 0xD1 to 0xD5,
   `save.h:705-712`), the Song of Storms a piece of heart (0xD6), all six their song game (0x40AB,
   `OCARINA_ACTION_FROGS`, a piece of heart, 0xD0). **Not the story's** (BACKLOG #47): this save has
   four of the songs.
4. **Zora's Domain** (spawn 0, room 1; its intro): **King Zora** (`En_Kz` 0x0100, path 1) blocks
   exit 2 (`ENTR_ZORAS_FOUNTAIN_2`): his child text 0x401A sets `player->exchangeItemId =
   EXCH_ITEM_BOTTLE_RUTOS_LETTER`; after the letter 0x401C, with the Sapphire 0x402B
   (`z_en_kz.c:86-97`). Six Zoras (`En_Zo` 0xFFC0 to 0xFFC5, texts; the first talk sets
   `EVENTCHKINF_30`, `z_en_zo.c:379-480`); Ruto beside the king (`En_Ru1` type 5) only after the
   Sapphire (`z_en_ru1.c:2269-2279`); three beehives (`Obj_Comb`), a torch-lit chest (`En_Box`
   0xB7C0, four `Obj_Syokudai`), the fish (`Obj_Mure` 0x5322, type 2, room 1), the waterfalls
   (`Bg_Spot07_Taki` 0, 1).
5. **The diving game** (`En_Diving_Game` at the top of the falls, placed in both rooms, the second
   killed, `z_en_diving_game.c:105-118`): 20 rupees (`:252-256`); the Zora throws `En_Ex_Ruppy`
   (ported) into the pool; five caught before the timer (`Interface_SetTimer`) win the first time
   (ten after, `:160-197`); he gives **`GI_SCALE_SILVER`** and sets `EVENTCHKINF_OBTAINED_SILVER_SCALE`
   0x38 (`:483-497`). Player is held in `PLAYER_CSACTION_8` through it.
6. **Ruto's letter** (Lake Hylia: `Item_Etcetera` 0x0001, `ITEM_ETC_LETTER`, at (-916, -1580,
   4297)): killed once `EVENTCHKINF_31`; offers `GI_BOTTLE_RUTOS_LETTER` within 30 across and 50 up
   or down; taken, it sets `EVENTCHKINF_31` and switch 0x0B (`z_item_etcetera.c:117-151, 175-188`).
   A child's lake is at `WATER_LEVEL_RAISED`, -1313 (`z_bg_spot06_objects.c:43`): the letter lies
   267 below the surface. Player dives to `D_80854784[CUR_UPG_VALUE(UPG_SCALE)]` = 120, 240, 360
   (`z_player.c:10889`, used at `:13636-13640`): with the silver scale he reaches 27 above it,
   within the offer's 50; without it 147 above. **The silver scale is required.** The ways in:
   Hyrule Field (exits 5 and 9, `ENTR_LAKE_HYLIA_0`, its intro), or the Domain's underwater
   tunnel (spot07 exit 4, `ENTR_LAKE_HYLIA_7`, its spawn 231 below the surface: the scale too);
   back by spot06 exit 7, `ENTR_ZORAS_DOMAIN_4`. The lake's other child actors: the scarecrows
   (`En_Kakasi`, `En_Kakasi3`, #47), two Zoras, three Octoroks, three blue Tektites,
   `Bg_Spot06_Objects` (0x02FF **the lake's water surface**: without it a child's lake draws no
   water; 0x001F and 0x011F the Water Temple's gate and lock), Navi's `Elf_Msg2` 0x3B00 by the
   letter, the owl 0x01CA (`OWL_HYLIA_SHORTCUT`, ported: `gLakeHyliaOwlCs` to
   `ENTR_HYRULE_FIELD_9`), `Shot_Sun` 0xFF40, the lab (`En_Mk`: texts for a child).
7. **Showing the letter:** the bottle at King Zora: Player's exchange (text 0x4005, ported),
   `func_80A9CB18` swaps in 0x401B (`z_en_kz.c:291-318`); at its end `EnKz_SetupMweep` (`:426-454`):
   his own sub camera (no script), `PLAYER_CSACTION_8`; `EnKz_Mweep` walks path 1, then
   **`Inventory_ReplaceItem(ITEM_BOTTLE_RUTOS_LETTER, ITEM_BOTTLE_EMPTY)`** and
   **`EVENTCHKINF_GAVE_LETTER_TO_KING_ZORA` 0x33** (`:456-477`). **That's the story's empty
   bottle** (the milk needn't be drunk).
8. **The fish:** no child layer places `En_Fish`: `Obj_Mure` type 2 spawns it (the Domain's 0x5322,
   the fountain's 0x5322 and 0xA322, the lake's 0x2322 and 0x3322); a bottle swing catches it
   (`sBottleCatchInfo`: `ITEM_BOTTLE_FISH`, `z_player.c:14059-14061, 14099-14117`).
9. **Zora's Fountain** (exit 2 past the king, its intro): **Lord Jabu-Jabu** (`En_Jj` -1,
   `JABUJABU_MAIN`) waits for Link within 300 of (-1589, 53, -43) while `play->isPlayerDroppingFish`
   (`Player_IsDroppingFish`: the release action with `PLAYER_IA_BOTTLE_FISH`, `z_player.c:16075-16079`;
   the release spawns `EN_FISH_TYPE_DROPPED` on its frame 76 and empties the bottle, `:14152-14177`);
   100 frames on, `gJabuInhalingCs` (the fish on cue 1, Jabu on cue 2), his body's collision off,
   **`EVENTCHKINF_OPENED_JABU_JABU` 0x3A** (`z_en_jj.c:208-237`); terminator 24 to `ENTR_JABU_JABU_0`
   (the port's table has the row). Later, with 0x3A, he opens his mouth for Link within 300. The
   fountain's other child actors: the bombable wall `Bg_Spot08_Bakudankabe` 0x0003 in front of
   exit 5, Farore's Wind's Great Fairy (`yousei_izumi_yoko`, Phase 20; `Bg_Dy_Yoseizo` is ported
   whole), two gossip stones, pots, butterflies, the fish.
10. **Jabu-Jabu's Belly** (below), **Barinade** (below).
11. **The Sapphire:** Barinade's death spawns `En_Ru1` type 0 at one of three `sWarpPos`, away
    from Link (not the nearest: milestone 6's corrections; `z_boss_va.c:1675-1682`), unconditionally; she spawns `Door_Warp1` **`WARP_BLUE_RUTO`**
    (`z_en_ru1.c:1089-1105`); `DoorWarp1_RutoWarpOut` sets **`EVENTCHKINF_37`**, **`Item_Give(ITEM_ZORA_SAPPHIRE)`**
    and goes to `ENTR_ZORAS_FOUNTAIN_0` with `CS_INDEX_0` (`z_door_warp1.c:558-641`; the port logs
    `RutoWarpIdle`, `door_warp1.rs:351-352`): spot08 layer 4, **`gZorasFountainSapphireCs`** (2,452
    frames: Ruto, `En_Ru1` type 1, on cue 3; `Demo_Effect`'s jewel and light (ported); Navi; texts
    0x4025 with its choice, 0x0082, `CS_TEXT_ZORA_SAPPHIRE` (0x4035 with the Ruby held, ported),
    0x4028); terminator 13 to `ENTR_ZORAS_FOUNTAIN_0` (the port's row). **The phase's exit, part 1.**
12. **The moat** (the exit's part 2): with the three stones a child's Hyrule Field is layer 1; the
    drawbridge (`Bg_Spot00_Hanebasi`, ported) is up and stormy while `EVENTCHKINF_ZELDA_FLED_CASTLE`
    0x80 isn't set; Link at its foot sets 0x80 and `EVENTCHKINF_82` and `CS_INDEX_1`
    (`:220-238`): **`gHyruleFieldZeldaEscapeCs`** (layer 5: `En_Viewer` types 0 to 4, ported; Impa
    throws `Item_Ocarina` type 0 at frame 845, `z_en_viewer.c:378-383`; Ganondorf's cape `En_Ganon_Mant`
    a placeholder, as in the nightmare); terminator 33 back to layer 1. There **`Item_Ocarina`
    0x0003** at (299, -136, 884) in the moat (killed without 0x80 or with `EVENTCHKINF_43`; spawns
    `Elf_Msg2` 0x3800) offers `GI_OCARINA_OF_TIME` within 30 across and 50 up or down, sets 0x43
    and switch 3, and on the box's close starts `gHyruleFieldZeldaSongOfTimeCs`
    (`z_item_ocarina.c:68-76, 179-199`): its terminator 52 to the Temple of Time, `CS_INDEX_7`,
    `gTempleOfTimeSongOfTimeCs` (Zelda `En_Viewer` 0x0202, the jewels, `OCARINA_ACTION_TEACH_TIME`
    and `PLAYBACK_TIME`: the Song of Time given by the message system, `z_message.c:3628`); its
    terminator 53 to `ENTR_HYRULE_FIELD_16`, where `gHyruleFieldGetOoTCs` plays. Ported already:
    the drawbridge's trigger, `En_Viewer`'s escape, terminators 33, 52 and 53, the three-stones
    layer, the cutscenes' ocarina actions, every actor of `tokinoma` layer 11. Missing:
    **`Item_Ocarina`** (213) and `En_Ganon_Mant` (505, an old gap).

### Jabu-Jabu's Belly, Master Quest

16 rooms (0 to 15), 22 transition actors (16 `Door_Shutter`, 6 `En_Holl`), the title card on every
entry (`entrance_table.h:72`), **no small keys, no boss key and no boss door**. Exit 1 back to the
fountain, exit 2 to Barinade (`ENTR_JABU_JABU_BOSS_0`, from room 15).

**The main finding: in MQ neither Ruto nor Big Octo is on the way to Barinade.** The flags give
the way room 5 → door 0 → room 15, and room 5 is reached once the red tentacle is killed with
the boomerang; Barinade spawns his Ruto with no condition.

- **The cows** (`En_Cow`, ported, 14 on the walls) are targets: an `En_Wonder_Item` on each (mode 3,
  `WONDERITEM_INTERACT_SWITCH`, slingshot) drops an item and sets a flag: room 0's west cow 0x15
  opens door 1; room 2's cow 0x13 (inside boulders: bombs) door 4; room 6's 0x20 door 3; others
  chests (nuts, a heart, Bombchus, the Deku Shield) and hookshot posts' risers (`Obj_Hsblock`).
- **The tentacles:** `En_Ba` (red 0x0B00 room 8, gray 0x0A02 room 9, green 0x0C01 room 10) take only
  `DMG_BOOMERANG`, four hits (`z_en_ba.c:62, 133`), and set their flag; each room's `Obj_Roomtimer`
  shares it. `En_Bx`, the electric barriers (indestructible, a barrier quad: 4 damage and a
  knock-back, `z_en_bx.c:150-176`), go with their colour's flag: red 0x0B in rooms 1 (in front of
  door 9 to room 5) and 3, green 0x0C in room 3 (to room 6), gray 0x0A ×2 in room 7.
- **The switches** (`Bg_Bdan_Switch`): blue (held while pressed by anything with
  `ACTOR_FLAG_CAN_PRESS_SWITCHES`: Link, Ruto, a crate `Obj_Kibako`), yellow (stepped on, stays),
  a tall yellow one (hit). No heavy one (the original's Ruto switch): room 7's Ruto (0x0206) never
  appears.
- **`Bg_Bdan_Objects`**: type 0 the octo platform (room 6: waits for Ruto, rises with 3070,
  spawns `En_Bigokuta`, `INFTABLE_RUTO_ABDUCTED`, descends with 3080, the fight, lifts with 3090);
  type 1 room 1's elevator (±471 round y -771 over 512 frames); type 2 room 14's water switch
  (`waterBoxes[7]` +75 for 100 frames); type 3 room 1's falling platform (3100).
- **The spouts** (`En_Siofuki`): lifts; room 3's and 12's rise on yellow switches; room 1's and
  room 14's two drop for good when the boomerang's chest opens (treasure 0x06).
- **The chests:** room 0 the map (a yellow switch under a boulder: bombs); room 1 the compass (the
  tall switch); **room 14 the boomerang** (`En_Box` 0x10C6, `ROOM_CLEAR_BIG`, treasure 0x06: two
  stingers `En_Eiyer`, a Like Like `En_Rr`, a Lizalfos `En_Zf`); room 11 one Deku Stick
  (`ROOM_CLEAR_SMALL`: two caged Like Likes; the save's only stick); the others nuts, a heart,
  Bombchus (10), the Deku Shield.
- **Ruto** (`En_Ru1`): room 2's first meeting (`gRutoFirstMeetingCs`, texts 0x404B, 0x401E; she
  drops through a hole; `INFTABLE_RUTO_MET_FIRST_TIME`); room 3's, carried (0x404C to 0x404E,
  `INFTABLE_RUTO_LET_LINK_CARRY`; thrown she bounces, in water she bobs and sinks, left behind she
  goes); she weighs down room 3's blue 0x3C (door 12, one of two ways to room 14); carried to room
  6 (behind the green barrier), `gRutoFoundSapphireCs`, thrown onto the platform
  `gRutoObtainingSapphireCs`, `INFTABLE_RUTO_HAS_SAPPHIRE`, Big Octo takes her. Player's three
  Ruto checks: a door opened while carrying her (`z_player.c:5382-5384`, missing), her cry on his
  falls (`:9472-9478`, missing), the do-action (ported).
- **The way the flags give** (no Song of Time): room 0 (the west cow, door 1) → room 1 (the
  elevator down, yellow 0x19, door 14) → **room 14 cleared: the boomerang** → room 1, door 2 →
  room 2 (Ruto's meeting; the cow bombed free and shot, door 4) → room 7 → room 11 cleared: the
  stick, lit at the golden torch (lit by the room's clear) → room 7's web (`Bg_Ydan_Sp` 0x1FD6,
  fire) → room 9's gray tentacle (room 7's gray barriers go) → room 7's blue 0x0D under two
  boulders (bombs, a crate on it) → room 8's red tentacle (the red barriers go) → room 1, door 9 →
  room 5: the crystal (`Obj_Switch` 0x1403, flag 0x14) → door 0 → room 15 → exit 2. The slingshot,
  bombs, the boomerang and room 11's stick; Ruto, Big Octo, the map and compass optional.
- **The enemies on that way**, none ported: Octorok (room 0), Shabom (`En_Bubble`: 0, 3, 12), Biri
  (`En_Bili`: 1, 2, 3), Flobbery (`En_Brob`: 1, 2, 4), Stinger (`En_Weiyer`: 1, 13; `En_Eiyer`: 14),
  Like Like (`En_Rr`: 5, 11, 14). Off it: Tailpasaran (`En_Tp`, room 12), Bari (`En_Vali`, room 6),
  Big Octo. Ported: `En_Zf`, `En_Sw` (a Skullwalltula, four Gold Skulltulas), `En_Firefly` 0x8003
  ×3 (room 13, lens-only), `Obj_Hsblock`, `Obj_Timeblock` (room 14's over a Gold Skulltula),
  `Bg_Ydan_Sp`, `Obj_Bombiwa`, `Elf_Msg`, `Elf_Msg2`, `En_Holl`, `Demo_Effect`'s jewel.
- **The draw config** (`Scene_DrawConfigJabuJabu`, `z_scene_table.c:1585-1661`, 77 lines): scrolls
  on 8 and 0x0B, **the view's breathing distortion** every frame (`View_SetDistortion*`, not
  ported), the walls' pulsing matrix on segment 0x0D (y by `sin × 0.8`, room 2 differs), and
  `drawParams[0..1]`'s blue blood on a `FLOOR_TYPE_8` hit (`func_8002F9EC`, `z_actor.c:2120-2128`:
  `En_Arrow`'s seeds, `En_Boom`, Player). No room-RAM or vertex writes.

### Barinade, the warp and the Sapphire

- **`Boss_Va`** (4,011 lines, one file; twice `Boss_Dodongo`): one actor typed by params: the body
  (-1), three supports, three zappers, ten Bari, three stumps, the door's eight pieces; fight
  phases at 3, 9, 15, 18. **The boomerang is the fight:** the supports and the body take only
  `DMG_BOOMERANG` (`z_boss_va.c:229-262`), the stunned body the sword, boomerang and stick
  (`:1161, 1171`). Gohma's pattern for the intro and death (`Cutscene_StartManual`, a sub camera,
  Player's cutscene actions 1, 2, 7, 8), the title card before `EVENTCHKINF_BEGAN_BARINADE_BATTLE`
  0x76 (`:1005-1007, 1047`), `NA_BGM_BOSS`, `Flags_SetClear`, `Item_B_Heart`; **no `Door_Warp1`
  child**: Ruto (above). Re-entered cleared: Ruto, or with `EVENTCHKINF_37` a plain warp, and the
  heart (`:651-663`). New: his own 400-particle effect system (sparks, spark balls, the zappers'
  charge, blood, tumours, gore with a floor raycast, `:3304-3973`), the environment's light and
  fog overrides, `envCtx.screenFillColor`, `EffectSsDtBubble`. His room: six pots of hearts.
- **`Door_Warp1`'s Ruto warp** (`DoorWarp1_RutoWarpIdle`, `_RutoWarpOut`, about 84 lines), and the
  plain warp's later visits (`:536-539`).

### What's already ported and reused

`En_Owl` (the river's and the lake's), `En_Okarina_Tag`, `En_Tite` (blue, on the water), `En_Ishi`,
`En_Kusa`, `Obj_Tsubo`, `En_Wonder_Item`, `En_Wonder_Talk2`, `En_Item00`, `En_A_Obj`, `En_Kanban`,
`En_Gs`, `Door_Ana`, `En_Holl`, `En_Door`, `Door_Shutter`, `En_Box`, `Obj_Switch`, `Obj_Syokudai`,
`Obj_Timeblock`, `Obj_Hsblock`, `Obj_Bombiwa`, `Obj_Bean`, `Obj_Makekinsuta`, `Obj_Mure`, `Obj_Mure2`,
`Obj_Hana`, `Obj_Kibako2`, `En_Wood02`, `En_Niw`, `En_River_Sound`, `Elf_Msg`, `Elf_Msg2`, `En_Sw`,
`En_Firefly`, `En_Zf`, `En_Cow`, `Bg_Ydan_Sp`, `Bg_Haka`, `Bg_Mjin`, `Shot_Sun`, `Demo_Effect`,
`Door_Warp1` (but Ruto's warp), `Item_B_Heart`, `En_Ex_Ruppy`, `En_Butte`, `Eff_Dust`, `En_Elf` (the
bottled fairy), `En_Viewer` and `Bg_Spot00_Hanebasi` (Zelda's escape), `Bg_Dy_Yoseizo`. Player's
lift, carry and throw (ADR 0064: Ruto), the exchange item (Ruto's letter shown, 0x4005), `Item_Give`
for the scale, the letter, the boomerang and the Sapphire, the bottles' contents and half milk;
the HUD timers (the diving game's); the cutscene destinations 13, 24, 33, 52, 53; the entrance
intros; `EffectBlure` (the boomerang's trail); the effects `Kakera`, `KiraKira`, `Hahen`, `EnIce`,
`EnFire`, `DeadDb`, `DeadSound`, `Dust`, `Hitmark`.

### The systems

From Player (`player.rs`, 12,535 lines) and the framework:

| System | C | The port has | Missing |
|---|---|---|---|
| **Swimming** | `z_player.c:6821-6991, 12396-12487, 13440-13785` (~600) | tread, swim, swim to a target, dive, surface, buoyancy, climbing out (`player.rs:8274-8675, 2579-2640`), the in-water item lock, the camera's water settings | **the dive by the scale** (hard-coded 120: `:8630, 11022`); **picking up from the bottom** and surfacing with it (`:13637, 13734-13755`: Ruto's letter); `Player_Action_8084D7C4` (a scene entered in deep water); the cutscene holds in water (`func_80851368`, `func_808513BC`: the diving game's `PLAYER_CSACTION_8`); treading's talk check; `func_8083D6EC`'s water half (ripples, the wading splash, bubbles; ~85) |
| **Currents** | `:11170-11183, 11883-11906` (~40) | the surface's speed read | the conveyor push: Zora's River has 116 water-conveyor polygons, Jabu 106 floor-conveyor ones |
| **Water boxes** | `z_bgcheck.c:4281-4410` | `water_surface` | Zora's Domain's finite box (`sZorasDomainWaterBox`) for actors and Player; `FindWaterBox`, the light index |
| **The underwater view** (#43) | `Camera_UpdateWater`'s half, `Environment_Enable/DisableUnderwaterLights`, `Camera_UpdateDistortion` (84), the view's distortion (`z_view.c:210-305`, ~95) | the settings, `QUAKE_TYPE_5`, the filters | the lights, the quake request, **the distortion** (Jabu's breathing uses the same) |
| **The boomerang** | `Player_InitBoomerangIA`, `func_80835800` to `func_80835C08` (`:3316-3422`, ~120), the hand's model; `En_Boom` (286) | the state flags, the camera modes, the z-target checks, the raise animation | the aim, throw (an `En_Boom` on frame 6 at the focus actor), catch; `En_Boom` (its quad, fetching `En_Item00` and Skulltula tokens, `func_8002F9EC`, through `Bg_Bdan_Objects`, its trail) |
| **Bottles** (#45) | swing and catch (`sBottleCatchInfo`), drink, the fairy's release, a fish's or bug's release, `Player_IsDroppingFish`, the bottle's draw (~290) | the exchange (shown), `Player_UpdateBottleHeld`, `Inventory_UpdateBottleItem`, `Item_Give` | all the actions; **`En_Fish`** (723) and `En_Insect` (816) placeholders (#38) |
| **Ruto carried** | three checks | the generic carry, the do-action | the door while carrying her, her fall cry |
| **The frogs' and scarecrows' ocarina** (#47) | `MSGMODE_FROGS_*` (`z_message.c:3882-3903`, 22); the recording (`general.c:1928-2187`, ~210; `MSGMODE_SCARECROW_*` ~143) | the frogs' mode's start, the recording's constants and state | the frogs' modes' update; the recording |
| **Effects** | `G_Ripple` (137, #74), `G_Splash` (144, #40), `Bubble` (93), `Dt_Bubble` (117), `Lightning` (155) | none of them | all five |
| **Draw configs** | `SDC_ZORAS_RIVER` (24), `_ZORAS_DOMAIN` (27), `_ZORAS_FOUNTAIN` (23), `_LAKE_HYLIA` (22), `_LAKESIDE_LABORATORY` (23), `_JABU_JABU` (77) | none | all six |
| **One-points** | 4100 (68), 4110 (45, the frogs), 3070, 3080, 3090, 3100 (~250) | 5010 (the spouts') | the rest |

### Things to check (for the user, or at a milestone's start)

- **Jabu's climbs** aren't settled (`ootx` dumps no collision): room 1's elevator against its
  ledges and the 1,000 drop, room 14's spouts to the boomerang's ledge (-1073), room 3's spout,
  room 5's posts up to door 0, room 6's lift, room 2's holes. The collision search (GAME-09
  milestone 3's) settles them at the Jabu milestone's start, as far as the way needs.
- **Water boxes aren't dumped either:** the letter's depth (from -1313), the tunnel's, the diving
  game's pool (do its rupees sink below 120?), the moat's depth under `Item_Ocarina` (y -136),
  room 14's `waterBoxes[7]`, room 1's water.
- **Room 11's stick** to room 7's web: about 520 units from the torch; whether a lit stick lasts.
- Room 13's clear: invisible Keese without the Lens (off the way).
- Barinade's title card's size in this ROM (King Dodongo's differed from the XML).
- Where a child's bottle swing reaches a fish (the Domain's group at y -10).
- Jabu's 106 floor-conveyor polygons (a surprise: worth a look).

### Sizes

| Part | Lines of C (about) |
|---|---|
| Water and bottles: Player's dive, bottom pick-up, the holds, the water half, the currents, the bottles; `En_Fish`, `En_Insect`; `G_Ripple`, `G_Splash`, `Bubble`; Zora's Domain's box | 450 + 290 + 723 + 816 + 374 + 45 = 2,700 |
| Zora's River and Zora's Domain: `Bg_Spot03_Taki`, one-point 4100, `En_Okuta`, `En_Zo`, `En_Kz`, `En_Diving_Game`, `Bg_Spot07_Taki`, `Obj_Comb`, `SDC_ZORAS_RIVER`, `_DOMAIN`, the underwater view | 169 + 68 + 738 + 828 + 594 + 595 + 136 + 238 + 51 + 210 = 3,630 |
| The letter, King Zora and Jabu-Jabu's mouth: `Item_Etcetera`, `Bg_Spot06_Objects`, `En_Mk`, `En_Jj`, `Bg_Spot08_Bakudankabe`, `SDC_LAKE_HYLIA`, `_LAKESIDE_LABORATORY`, `_ZORAS_FOUNTAIN` | 261 + 524 + 383 + 492 + 213 + 68 = 1,940 |
| Jabu-Jabu to the boomerang: `SDC_JABU_JABU`, `En_Boom` and Player's boomerang, `Bg_Bdan_Switch`, `Bg_Bdan_Objects`, `En_Siofuki`, `En_Bubble`, `En_Bili`, `En_Brob`, `En_Weiyer`, `En_Eiyer`, `En_Rr`, `Dt_Bubble`, `Lightning`, one-point 3100 | 77 + 406 + 556 + 503 + 328 + 448 + 706 + 342 + 664 + 738 + 942 + 272 + 60 = 6,040 |
| Jabu-Jabu to Barinade: `En_Ru1` (whole, with its scripts), `En_Ba`, `En_Bx`, `Obj_Kibako`, `Obj_Roomtimer`, Player's Ruto checks | 2,766 + 541 + 262 + 299 + 88 + 15 = 3,970 |
| Barinade and the Sapphire: `Boss_Va`, Ruto's warp | 4,011 + 84 = 4,100 |
| The moat: `Item_Ocarina`, `En_Ganon_Mant` | 213 + 505 = 720 |
| The rest of Jabu-Jabu: `En_Bigokuta`, `En_Vali`, `En_Tp`, one-points 3070, 3080, 3090 | 921 + 768 + 729 + 190 = 2,610 |
| The frogs and the scarecrows (#47): `En_Fr`, one-point 4110, `En_Ms`, `En_Kakasi`, `En_Kakasi3`, the frogs' modes, the recording | 1,118 + 45 + 204 + 365 + 457 + 375 = 2,560 |
| Not this phase: `Bg_Spot08_Iceblock`, `Bg_Ice_Shelter` (Phase 16) | (977) |

About 28,000 lines whole (GAME-09's was about 23,000; without the frogs and scarecrows about
25,700). Jabu-Jabu's inside alone is about 12,600, and `Boss_Va` is the largest single overlay yet.

## The proposal

Nine milestones in the story's order. As in GAME-09 the exit can't come first: the Sapphire needs
the scale, the letter, the fish and Jabu-Jabu's way. So the systems first (as bombs were), the
critical path to the Sapphire (milestones 1 to 6, the exit's first part at 6), the moat at once
after (7, the exit's second part), then the breadth (8, 9).

| # | Milestone | What | Run (short debug starts; fights are the hand test's) |
|---|---|---|---|
| 1 | Water and bottles | Player: the dive by the scale, the bottom pick-up and surfacing with an item, `Player_Action_8084D7C4`, the cutscene holds in water, treading's talk check, `func_8083D6EC`'s water half, the currents; the bottles' actions whole (swing and catch, drink, release, `Player_IsDroppingFish`, the draw); `En_Fish`, `En_Insect` (#38, #45); `G_Ripple`, `G_Splash`, `Bubble` (#40, #74); Zora's Domain's water box | Zora's Domain's pool on a debug start with an empty bottle: a fish caught with a swing, the milk drunk; a dive test by scale |
| 2 | Zora's River and Zora's Domain to the silver scale | `Bg_Spot03_Taki` and 4100, `En_Okuta`, `En_Zo`, `En_Kz` (the child's: the adult's ice a placeholder), `En_Diving_Game`, `Bg_Spot07_Taki`, `Obj_Comb`, `SDC_ZORAS_RIVER`, `SDC_ZORAS_DOMAIN`, the underwater view (#43) | The lullaby at the waterfall (the song spot, 4100), through into the Domain (its intro); the diving game won (20 rupees, five caught), the silver scale |
| 3 | Ruto's letter, King Zora and Lord Jabu-Jabu | `Item_Etcetera` (the letter; the fire arrows' and treasure game's types placeholders), `Bg_Spot06_Objects` (the child's water, gate and lock; the adult's parts placeholders), `En_Mk`, `En_Jj`, `Bg_Spot08_Bakudankabe`, `SDC_LAKE_HYLIA`, `_LAKESIDE_LABORATORY`, `_ZORAS_FOUNTAIN` | The letter dived for (the lake over it, with the scale); the letter shown, the king moved, the bottle empty; a fish caught, carried to the fountain, dropped by Jabu-Jabu, `gJabuInhalingCs`, inside (the intro) |
| 4 | Jabu-Jabu to the boomerang | `SDC_JABU_JABU` and the view's distortion, `En_Boom` and Player's boomerang, `Bg_Bdan_Switch`, `Bg_Bdan_Objects` (whole: the octo platform's Big Octo a placeholder until 8), `En_Siofuki`, the enemies on the way (`En_Bubble`, `En_Bili`, `En_Brob`, `En_Weiyer`, `En_Eiyer`, `En_Rr`), `Dt_Bubble`, `Lightning`, one-point 3100; the climbs settled by the collision search | Room 0's cow (door 1); room 1's elevator, yellow 0x19, door 14; room 14 cleared (a debug start): the boomerang's chest |
| 5 | Jabu-Jabu to Barinade | `En_Ru1` whole (Jabu's, the fountain's, the throne room's), Player's Ruto checks, `En_Ba`, `En_Bx`, `Obj_Kibako`, `Obj_Roomtimer` | Ruto's first meeting (room 2) and the cow freed (door 4); room 11's stick lit, room 7's web burned; room 5's crystal (the tentacles' flags a debug start's), door 0, room 15, the fall to Barinade |
| 6 | Barinade and the Zora's Sapphire (the exit's first part) | `Boss_Va` whole, his effects, the environment's overrides; `Door_Warp1`'s Ruto warp | His intro to the fight's start; after his defeat (a debug start) the heart, Ruto, her warp, `gZorasFountainSapphireCs` to the fountain: **the Sapphire** |
| 7 | The Ocarina of Time and the Song of Time (the exit's second part) | `Item_Ocarina` (every type), `En_Ganon_Mant` | From the field with the three stones: the drawbridge, Zelda's escape, the ocarina from the moat, the Temple of Time's Song of Time, back in the field: Phase 12's start |
| 8 | The rest of Jabu-Jabu | `En_Bigokuta`, `En_Vali`, `En_Tp`, one-points 3070, 3080, 3090; rooms 3, 4, 6, 10, 12, 13 whole | Ruto carried onto room 3's blue switch (door 12); carried to room 6 and thrown onto the platform: her two scripts, the platform, Big Octo's arrival (the fight the hand test's) |
| 9 | The frogs and the scarecrows (#47) | `En_Fr` and 4110, the frogs' modes, `En_Ms`, `En_Kakasi`, `En_Kakasi3`, the ocarina's recording | The four songs on the frogs' log (purple rupees); Bonooru records a song |

The scope rule as before: every actor whole, except those a child's init kills (their init's
checks, then a placeholder) and the adult's parts chosen at init.

## The user's calls

2026-10-20: the user took the recommendation on every call below ("our goal is full coverage of
the game's dynamics; don't worry about small details of playability"): the nine milestones in
this order, the moat in (7), the frogs and scarecrows in (9), the adult's parts placeholders chosen
at init with `En_Mk` whole, the view's distortion in, Queen Gohma's heart container fixed at
milestone 1's start, the coverage corrections with milestone 1, Ruto whole in 5 and Big Octo in 8,
the diving game's run from a debug start with the rupees. The milestones are built one after
another; the hand tests come as `game-*.bat` debug starts for what's hard to automate.

The calls as proposed:

1. **The split and its order** as proposed: nine milestones, the systems first, the Sapphire at 6
   and the Ocarina of Time at once after (7), the breadth (8, 9) last. Recommended.
2. **The moat in this phase** (the outline's "then the Ocarina of Time"): `Item_Ocarina` is small
   and the escape is ported; its end, the Ocarina of Time and the Song of Time, is Phase 12's start
   (the Door of Time). Recommended: in, as milestone 7. Or: Phase 12's first milestone.
3. **The frogs and the scarecrows** (#47, 2,560 lines): placed in this phase's scenes (the outline
   names them for Phase 11; Phase 20's row names the scarecrows' songs). Recommended: here, as
   milestone 9 (every actor the phase places). Or: Phase 20, leaving them placeholders.
4. **The adult's parts, placeholders chosen at init** (as `En_Go2`'s): `En_Kz`'s ice
   (`Bg_Ice_Shelter`), `Bg_Spot07_Taki`'s frozen falls, `Bg_Spot06_Objects`' adult branches and its
   ice block (killed for a child), `Item_Etcetera`'s fire arrows (type 7, Phase 16) and the treasure
   game's types (8 to 13, Phase 20). `En_Mk` whole (383: his dive's heart piece and the adult's
   frog trade are small). Recommended.
5. **The view's distortion** (Jabu-Jabu's breathing and the underwater wobble, about 210 lines with
   the underwater lights, #43): recommended in, with milestone 2 (the underwater view) and 4
   (Jabu's draw config), since Jabu's look depends on it. Or: logged, as now.
6. **Queen Gohma's heart container** in the story's presets (GAME-09's exit review): the presets
   from the castle on lack it (four hearts where the game has five here). Recommended: fixed at
   milestone 1's start, the goldens it moves proven and re-recorded on their own. Or: left.
7. **The coverage table's corrections** (above) applied with milestone 1's coverage refresh.
   Recommended.
8. **Ruto and Big Octo off the way** (MQ): Ruto whole in milestone 5 anyway (she's met on the way,
   and her types 0 and 1 make the exit's warp and the Sapphire's cutscene); Big Octo and the
   sapphire's room with the breadth (8). Recommended.
9. **The diving game's 20 rupees:** `fairy-magic` has 16. The story picks rupees up on the way
   (the hand test's); milestone 2's run starts with 20 or more (a debug start).

## Milestone 1: Water and bottles

**The answer:** Player's water and bottles whole for a child, the fish and the bugs, the five
effects water and Jabu-Jabu need, the currents, Zora's Domain's finite water box and the eye under
water. One short scripted run from a debug start, no enemies: **the bottle** (`Route::Bottle`, Zora's
Domain's shallows on `zora-bottle`, the milk on C-Left): the milk drunk twice (half, then the bottle
empty), the empty bottle out and a fish caught with a swing (its text 0x47), and let out again.
The milestone's start also put Queen Gohma's heart container into the story's presets (the user's
call) and applied the coverage table's corrections. Scripts: `scripts\run\test-water.bat`,
`game-water.bat`, `sandbox-water.bat` (menu 152 to 154).

### What was built

- **Player's water** (ADR 0081): the dive by the scale (`D_80854784`: 120, 240, 360), the bottom's
  item picked up in the dive (`Player_ActionHandler_2`) and held up surfacing
  (`Player_Action_8084E1EC`'s `PLAYER_STATE1_10`: frame 10, the turn-around camera's
  `CAM_ITEM_TYPE_8`, then `func_8084DFF4`'s text), the dive's C-button items
  (`Player_ActionHandler_13`), swimming in from an entrance in deep water (`Player_Action_8084D7C4`),
  the cutscene holds in water (`func_80851368`, `func_808513BC`), treading's `Player_IsTalking`,
  `func_8083D6EC` whole (sinking in sand and quicksand, the ripples wading, the splash running
  through water, the bubbles under it) and `func_8083CFA8`'s splash.
- **The currents:** `sConveyorSpeed`, `sConveyorYaw`, `sIsFloorConveyor` read in the collision, the
  water's (`sWaterConveyorSpeeds`) and the conveyor floors' (`sFloorConveyorSpeeds`) push on
  `pushedSpeed`, an exit's walk along its conveyor floor's direction;
  `SurfaceType_GetConveyorDirection` and `_IsFloorConveyor`.
- **Zora's Domain's finite water box:** `CollisionContext::special_water_box` and
  `water_surface_all_hack` (`BgCheck_GetWaterSurfaceAllHack`), set for the Domain; actors, Player
  and the effects ask through it.
- **The bottles:** `Player_Action_SwingBottle` (`sBottleSwingInfo`, `sBottleCatchInfo`: a fairy, a
  fish, blue fire, bugs), `Player_Action_8084EAC0` (drinking: `D_808549FC`, a Poe's
  `Rand_S16Offset`, half the milk), `8084EED8` (a fairy let out), `8084EFC0` (a fish, blue fire or
  bugs let out: `D_80854A28`), their choice in `Player_ActionHandler_13`, the swing from the item's
  button (`func_8083C6B8`), `Player_IsDroppingFish` (`PlayerIface::is_dropping_fish`), the bottle
  drawn in the left hand (`sBottleDLists`, `sBottleColors`, the shield's teal `@bug (game)`).
- **`En_Fish`** whole (by a helper): every type and state, the Jabu-Jabu cutscene fish, the catch
  and the drop; `eng_math::step_to_angle_s` (`Math_StepToAngleS`).
- **`En_Insect`** whole (by a helper): every type, the soil's Gold Skulltula, the water, the catch
  and the drop.
- **`Effect_Ss_G_Ripple`, `G_Splash`, `Bubble`, `Dt_Bubble`, `Lightning`** whole (by a helper), with
  every ported caller wired (actors entering water, `En_Tite`, `En_Ishi`, `En_Kusa`, `Obj_Tsubo`,
  the cuccos, `En_Goroiwa`, the signs, `En_Door`, `En_Part`, the bugs, Player);
  `BgCheck_FindWaterBox`.
- **The underwater view:** `Camera_UpdateWater`'s camera half (`Environment_EnableUnderwaterLights`
  and `_Disable`, `Audio_SetExtraFilter`, the `QUAKE_TYPE_5` sway, the distortion's kind),
  `Camera_UpdateHotRoom`, `Camera_UpdateDistortion`, and `oot_game::view` (`View_SetDistortion*`,
  `View_StepDistortion` on the projection once per `Play_Draw`: `play->viewProjectionMtxF` and the
  renderer's, `DrawLists::distortion`).
- **The presets:** `deku_tree_dead` (Queen Gohma's heart container and her room's flags, which the
  castle's chain and `ocarina-songs` build on); the debug starts `zora-bottle` and `lake-dive`.
- **The run:** `Route::Bottle`, the tasks `Task::UseItem` and `Task::CatchInBottle`, the steps
  `MilkDrunk`, `FishCaught`, `FishLetOut`.
- **Coverage:** the survey's corrections; Phase 11 holds 35 actors (`En_Fish` held there).

### Results

- Tests: `tests/water_bottles.rs` (9: the dive's turn at 120, and at 240 with the silver scale, the
  eye under water, swimming in for 20 frames, milk drunk by halves, a fairy let out, the swing, the
  river's current, Zora's Domain's box, the run), `en_fish.rs` (9), `en_insect.rs` (10), the effects'
  own (18) and `oot_game/tests/effects_water.rs` (6), `oot_game`'s `view` (1); older tests corrected
  (below).
- The run: 667 frames (the milk at 131 and 230, the fish caught at 546, let out at 667). No hit.
- 1,481 tests (one ignored) pass; `cargo test -p layering` passes; no warnings. The pack is still
  format 29 (`out/data26`), re-imported for the new bakes.
- Goldens: against `out/golden_base30`, 181 the same and 92 differ, each proved by run-time
  switches in a proof build (`golden/README.md`): the heart container (69 images, `graveyard`'s
  trace), the currents and the exit floors' conveyor (14 traces, `castle_wave`), the water's
  effects (`meadow`, `spot04_tread`), the scale (`course_swim`'s trace), pairs of them (the castle's
  three, `course_swim`'s sheet, `field_night`'s shot), and `field_night`'s trace by the route alone
  (`step` at frame 1299). The milestone 2 and 3 actors merged since changed no hash. 3 new cases
  (`bottle`, `bottle_drink`, `bottle_catch`): 277 hashes, 210 cases (`out/golden_base31`).

### Decisions

- `Player_UpdateBottleHeld`: Player's half at once, the inventory's as a request
  (`PlayRequest::UpdateBottleItem`), the C's order within the frame (ADR 0081).
- The view's distortion multiplies the projection where the C's does: both the play state's view
  projection (culling, `projectedPos`) and the renderer's.
- Zora's Domain's box lives in the engine's collision context as a general special water box, set
  by the game for that scene only: the engine keeps no scene ids.
- An actor's ripples on entering water are spawned right after its update (the bg check has no
  play state; only the slot order in that frame differs).
- `Route::FieldNight` no longer fights the Stalchildren round the owl's tree: the stream's current
  moved the run and the scripted fight there became a matter of luck (fights are the hand test's).

### Corrections to the survey

- The course's dive (the spikes' debug save) has the silver scale (`Sram_InitDebugSave`'s
  upgrades), so it goes down to the pool's floor; the old test assumed 120.
- An exit's floor is a conveyor: the exit's walk takes its direction (`sConveyorYaw`, a whole 64th
  of a turn); every run's walk out of an exit shows it.
- A diving child's camera stays above the water (`CAM_SET_PIVOT_WATER_SURFACE`); the test puts the
  eye under to check the underwater view.

### Known gaps

- The fishing rod's cast (Phase 20), blue fire's catch (`En_Ice_Hono`, Phase 16), the iron boots.
- Ruto carried (the door and the fall cry: milestone 5); the pick-up from the bottom is run with
  Ruto's letter in milestone 3.

### Fixes found while building

- `tests/en_wf.rs` asserted three hearts (four now); `tests/water.rs`'s dive assumed no scale;
  `tests/camera.rs`'s `CamRoom` (its environment type).

### How to check

```
scripts\run\test-water.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-water.bat
```

### By hand

1. `game-water` (Zora's Domain's shallows, `zora-bottle`): C-Left drinks the milk (Link drinks, the
   hearts fill); again: the last half, the bottle's empty. C-Left takes the empty bottle out (in his
   left hand); walk slowly at a fish in the water and press C-Left again: the swing (in water, the
   scoop's sound); caught, its text, and the bottle shows it (blue). C-Left with the fish: Link pours
   it out, it flaps and swims off.
2. Wading: ripples spread round Link's legs; running through shallow water, splashes; swimming
   under, bubbles rise.
3. `game-water lake` (Lake Hylia, `lake-dive`: the silver scale): A at the surface dives; held, Link
   goes 240 down (the dive count on the A button counts down); without the scale only 120.
4. `game-water river` (Zora's River): swim in the river: the current carries Link downstream.
5. `game-water tunnel` (Lake Hylia from Zora's Domain's tunnel): Link swims in from under water.
6. Anything that looks off: the bottle in hand, the ripples, splashes and bubbles, the fish and the
   bugs (lift a rock in Kakariko or cut grass for bugs: catch them with a bottle too).

## Milestones 2 and 3: Zora's River, Zora's Domain, the letter, King Zora and Jabu-Jabu's mouth

**The answer:** every actor the river, the Domain, the lake, the lab and the fountain place for a
child, ported by helpers and merged (2026-10-20), hand-tested by the user (2026-10-21), and three
short scripted runs from debug starts, no fights:

- **The river** (`Route::ZorasRiver`, on the song ledge in front of the falls on `fairy-magic`):
  Zelda's Lullaby at the song spot, the falls open (one-point 4100), the run-off jump over the
  falls' gap into the tunnel and Zora's Domain with its intro. 633 frames.
- **King Zora** (`Route::KingZora`, 300 in front of the throne on `zora-letter`): Ruto's letter
  shown (0x401B, 0x401C), his mweep aside, the bottle empty. 1,300 frames.
- **Jabu-Jabu** (`Route::JabuFish`, Zora's Fountain on `jabu-fish`): the fish let out by Lord
  Jabu-Jabu, `gJabuInhalingCs`, inside (`SCENE_JABU_JABU`). 843 frames.

The diving game's run was left out by the user's call (2026-10-21): its tests play the whole game
frame by frame, and the user played it. Scripts: `scripts\run\game-zora.bat` (menu 155: the diving
game, `shop`, `king`, `jabu`, `lake`, `lab`, `river`, `boomerang`), `sandbox-zora-runs.bat` (156).

### What was built

- **Zora's River:** `En_Okuta` (every state, its rock), `Bg_Spot03_Taki` and one-point 4100,
  `SDC_ZORAS_RIVER`, `En_Ms` (the bean seller, from milestone 9).
- **Zora's Domain:** `En_Kz` (the child's whole; the adult's a placeholder until `Bg_Ice_Shelter`),
  `En_Zo` (types 0 to 8), `Obj_Comb`, `Bg_Spot07_Taki`, `En_Diving_Game` and `En_Ex_Ruppy`'s
  game, `En_Ossan`'s Zora shopkeeper (his shelves through `EnOssan_SpawnItemsOnShelves`),
  `SDC_ZORAS_DOMAIN`.
- **Lake Hylia and the lab:** `Item_Etcetera` (every type: the letter, the fire arrows, the
  treasure game's), `Bg_Spot06_Objects` (the child's parts; the adult's lock and drained lake
  placeholders until Phase 16), `En_Mk`, `SDC_LAKE_HYLIA`, `SDC_LAKESIDE_LABORATORY`.
- **Zora's Fountain:** `En_Jj` (all three types), `Bg_Spot08_Bakudankabe`, `SDC_ZORAS_FOUNTAIN`.
- **Player:** the dive's jump off a diving board (`Player_Action_80844A44`, `FLOOR_PROPERTY_11`:
  the top of the Domain's falls) into a dive; surfacing with the bottom's item held up
  (`func_8083D12C`: `link_swimer_swim_get`); `PlayerIface::set_yaw` (4100's turn).
- **The presets:** `zoras_domain` (fairy-magic, `EVENTCHKINF_39` and `_A4`) under `zora-bottle`,
  `zora-diving`, `zora-letter`, `jabu-fish` and `boomerang`.
- **The runs:** the three routes, `Who::KingZora`, `Cond::EventChkInf`, their steps.

### Results

- Tests: `tests/zora_runs.rs` (3: the runs, each end checked against the next start's preset),
  `dive_jump.rs`, `zora_shop.rs` (4), `en_ms.rs` (6), and the helpers' (`en_okuta` 12,
  `bg_spot03_taki` 2, `en_kz` 7, `en_zo` 5, `obj_comb` 5, `bg_spot07_taki` 4, `en_diving_game` 7,
  `item_etcetera` 5, `bg_spot06_objects` 4, `en_mk` 3, `en_jj` 5, `bg_spot08_bakudankabe` 3).
- Goldens: all 277 of milestone 1's hashes the same (the presets' new flag changes no run); 7
  new cases: `zoras_river` (the trace, 633 frames), `zoras_river_falls` 320 (one-point 4100, the
  falls parting), `zoras_river_jump` 406 (over the gap), `king_zora` (the trace, 1,300 frames),
  `king_zora_mweep` 1000, `jabu_fish` (the trace, 843 frames), `jabu_fish_inhale` 500. 287
  hashes, 217 cases, the same over two runs (`out/golden_base32`).

### Found by hand (2026-10-21)

- The diving game's dive off the falls was a plain jump (`Player_Action_80844A44` unported);
  surfacing with Ruto's letter didn't hold it up (`func_8083D12C` skipped the carrying flags);
  the bean seller and the Zora shop's keeper and shelves were missing. All fixed.
- The other shops' keepers (the potion shop, the bombchu shop, the bazaar, the Goron shop, the
  Happy Mask shop) are placeholders too: BACKLOG #100.

### Corrections

- Playing Zelda's Lullaby at the falls sets `EVENTCHKINF_39` (`z_en_okarina_tag.c`, type 1; the
  river's owl reads it): the Domain's presets lacked it.
- `ENTR_ZORAS_RIVER_2`'s spawn is in the tunnel behind the falls, across their gap from the song
  ledge: the river run starts on the ledge.
- King Zora's throne faces +z: `ENTR_ZORAS_DOMAIN_1`'s spawn is behind it; the run starts in front.

### By hand

`scripts\run\game-zora.bat` (menu 155), as tested on 2026-10-21; `shop` and the bean seller in
`river` are new since.

## Milestone 4: Jabu-Jabu's Belly to the boomerang

**The answer:** Jabu-Jabu's draw config (the flesh's scrolls, the view's breathing, the walls'
pulse on matrices of their own), its switches, moving parts and spouts, and the six enemies on the
way, all whole; the climbs settled by a search over the floors and the water; four short scripted
runs from debug starts, no fights (the rooms marked cleared):

- **Room 0's cow** (`Route::JabuCow`, the entrance on `jabu-jabu`): the slingshot put on C-Right
  from the item page (the story's save has it on no button), the west cow's target shot (switch
  0x15), door 1 unbarred with its attention camera, through into room 1. 591 frames.
- **Room 1's elevator** (`Route::JabuElevator`, the end of door 1's corridor on `jabu-room-1`):
  the elevator met coming level on its way down by a run-off jump, ridden to the bottom, into the
  pit's water, under the shaft's wall (a dive), out onto the west ledge, the yellow switch 0x19
  (door 2, its attention camera). 728 frames.
- **Room 14's chest** (`Route::JabuBoomerang`, room 14 cleared on `jabu-room-14`, on the chest's
  ledge): the boomerang (`GI_BOOMERANG`, text 0x35, treasure flag 6).
- **Door 14** (`Route::JabuDoor14`, room 1's bottom on `jabu-boomerang`): through door 14 once the
  chest has dropped the spout in front of it.

Scripts: `scripts\run\game-jabu.bat` (menu 157: room 0, `elevator`, `flobbery`, `pit`, `spout`,
`platform`, `room2`, `room14`, `boomerang`, `door14`), `test-jabu.bat` (158),
`sandbox-jabu-runs.bat` (159).

### What was built

- **`SDC_JABU_JABU`** (ADR 0082): the scrolls (segments 8 and 0xB in Jabu-Jabu, 8 in Barinade's
  room), the view's distortion every frame (`View_SetDistortion*`), the pulse quickened by a hit
  on the flesh (`roomCtx.drawParams`, from `func_8002F9EC`: seeds, the boomerang, now the sword),
  and the walls' pulse: segment 0x0D's matrix, which the rooms multiply onto their own before the
  flesh panels' vertices, as a **site matrix** (`eng_gbi::Segment::SiteMatrix`, the pack's
  `DrawList::site_bases`: format 30, `out/data27`) posed by the room draw every frame. Its statics
  carry over a scene change. Added to the importer's draw-config comparison.
- **`Bg_Bdan_Switch`** whole (blue, yellow, heavy, tall, the toggle), **`Bg_Bdan_Objects`** whole
  (Big Octo's platform, its Big Octo a placeholder until milestone 8; the elevator; room 14's
  water box; the falling platform), **`En_Siofuki`** whole (the spouts: the column lifts and pushes
  Link), **one-point 3100** with **`Camera_Special0`**.
- **The enemies** whole, by three helpers: `En_Bubble` (Shabom), `En_Bili` (Biri), `En_Brob`
  (Flobbery), `En_Weiyer` and `En_Eiyer` (Stingers), `En_Rr` (Like Like: the grab, the swallow,
  the theft of the shield or tunic, the drops).
- **Player:** `PlayerIface::player_speed`, `set_player_speed`, `set_pushed` (the spout's writes);
  the sword's `func_8002F9EC` sets `roomCtx.drawParams[0]`.
- **The presets:** `jabu-jabu` (Jabu-Jabu's start: `Route::JabuFish`'s end), `jabu-room-1`,
  `jabu-room-14`, `jabu-boomerang`, each a run's end.
- **The runs:** `Route::JabuCow`, `JabuElevator`, `JabuBoomerang`, `JabuDoor14`; the tasks
  `Task::DiveUnder` (A pressed at the surface and held under it, steering), and the slingshot's
  tasks on whichever C button holds it; `JABU_STARTS` (the hand test's starts, each checked).

### The way, settled

A search over the floors (every floor of each 20-unit cell; walks, climbs to 71, falls; walls by
line tests) and the scene's water boxes settled what the survey left open:

- **Room 1's elevator** (x -60 to 60, z -1650 to -1760; its top -299 to -1242) stops 95 short of
  door 1's corridor (-320) and of door 2's (-340): it's met by a run-off jump as it comes level.
  Its shaft is walled (x about -300) from 62 under the water up. The pit (-1553) is water to -1248
  (`waterBoxes[1]`): the west ledge (-1233, the yellow switch 0x19: door 2) is 160 over the pit's
  ramp, joined to the rest only by the water west of the wall: dive under it. The yellow switch
  opens **door 2** (to room 2), not door 14.
- **Door 14 is shut to Link from room 1 until the boomerang's chest:** room 1's spout 0x15C6 (200
  high, 200 wide) stands across it and pushes him back short of the door (x 257 of the door's
  313). Its switch 0x17 is set by nothing in this ROM's Jabu-Jabu; it drops for good with the
  chest's flag 6 (both room 14's spouts too). So door 14 is room 14's way *out*; the way *in* is
  room 3's door 12 (Ruto on the blue switch 0x3C: milestones 5 and 8).
- **Room 14's chest ledge** (-1073) is joined to nothing a walk, climb or swim reaches: 220 over
  the floor, 135 over the water raised by the yellow switch 0x39 (`waterBoxes[7]`, -1283 to
  -1208). The run starts on it, as the brief planned; how a child gets up there is the hand
  test's (one to look for).
- **Jabu's 106 floor-conveyor polygons** ("Things to check") are room 2's 80 (speed 3, each pointing
  at one of its six holes down to room 3: the floor carries Link into them) and room 7's 26 (speed
  2, drifting its floor to its middle and south door). Milestone 1's currents already push Link
  along them (a test).

### Results

- Tests: `tests/jabu_objects.rs` (10: the yellow, blue and tall switches, the elevator and its
  camera, the falling platform and one-point 3100, room 14's water, Big Octo's platform as far as
  Ruto's part, the lowering and rising spouts, room 2's floor drifting into a hole),
  `tests/jabu_runs.rs` (5: the four runs, each end checked against the next start's preset, and the
  hand test's ten starts standing in their rooms), `oot_game`'s `scene` (2: the config's numbers;
  the rooms' site matrices), the importer's draw-config comparison (Jabu-Jabu and Barinade's room
  added), and the helpers' `en_bubble` (8), `en_bili` (13), `en_brob` (8), `en_weiyer` (5),
  `en_eiyer` (8), `en_rr` (9). `zora_runs`' Jabu-Jabu run now ends as `jabu-jabu`.
- The runs: room 0's cow 591 frames (shot at 181), the elevator 728 (on it at 183, down at 382,
  under the wall at 530), the boomerang's chest 337 (text 0x35), door 14 135.
- 1,632 tests pass, 1 ignored; `cargo test -p layering` passes; no warnings. The pack is format 30
  (`out/data27`).
- Goldens: against `out/golden_base32` 286 of 287 the same; `jabu_fish/shot.png` (its last frame
  inside Jabu-Jabu) differs, proved in `target/game26proof` with run-time switches
  (`out/golden_proof_g10m4.txt`): with Jabu-Jabu's draw config and its new actors both taken out
  it's the base's again; either alone still differs. Its trace is the same. 7 new cases
  (`jabu_cow`, `jabu_cow_shot` 175, `jabu_elevator`, `jabu_elevator_ride` 300, `jabu_boomerang`,
  `jabu_door_14`, `jabu_room2_walls`): 297 hashes, 224 cases (`out/golden_base33`).

### Found by hand (2026-10-21)

- **Link's shadow z-fought on the moving elevator** (the port's): his feet's shadows took their
  floor from a raycast at every drawn frame (60 a second) against the latest game frame's
  collision, while the platform and his feet are drawn blended between game frames: on a platform
  sinking 4 to 5 a frame the shadow fell up to that far under the drawn floor. The floors under the
  feet are now found when each game frame is captured (as the C's `ActorShadow_DrawFeet` finds them
  once a game frame) and blended with the rest (`ShadowRs::feet_floor`); a test. No golden moved.
- **Link stutters slightly up and down on the elevator** (the C's): moving collision is stored as
  whole numbers (`DynaPoly_ExpandSRT`: `BgCheck_Vec3fToVec3s`, `z_bgcheck.c:2963`), so Link stands
  0 to 1 above the drawn platform, a different amount each frame (his steps down 3, 4 or 5 where
  the platform's are 3.6 to 5.3). Left as the game has it (the user's call, 2026-10-21: for now; a draw-only smoothing onto the platform's exact height is the option).

### Corrections to the survey

- Yellow 0x19 opens door 2 (room 2), and door 14 can't be used from room 1 before the chest (above).
- Room 1's pit is water (-1248), the shaft walled: the west ledge is reached under water.
- The story's save has the slingshot on no C button (the bottle, the ocarina, the bombs).
- The story's presets after the diving game (`zora-letter`, `jabu-fish`, `jabu-jabu`) lack the
  silver scale the letter needs (BACKLOG #102): the dive under room 1's wall needs none.

### Known gaps

- Big Octo (`En_Bigokuta`) is a placeholder on its platform until milestone 8; one-points 3070,
  3080, 3090 log until then. Ruto (`En_Ru1`) is milestone 5's.
- The rumble (`Rumble_Request`) isn't modelled.
- `eng_math::rad_to_binang` rounds where the C's `RAD_TO_BINANG` truncates (BACKLOG #101; the spout
  truncates in its own module).

### How to check

```
scripts\run\test-jabu.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-jabu-runs.bat
```

### By hand

`scripts\run\game-jabu.bat` (menu 157):

1. Empty (room 0, `jabu-jabu`): watch the walls breathe and the floor's flesh scroll; the side
   panels' thickness pulses. Fight the Shaboms (they burst on touch: sword them) and the Octorok
   in the water. Put the slingshot on a C button and shoot the west cow's target: door 1 opens with
   a camera on it.
2. `elevator`: run off the corridor's end onto the elevator as it comes down past you, ride it to
   the bottom, swim west, dive under the wall (A at the surface, held), climb out, step on the
   yellow switch (a camera on door 2). The elevator's camera (`CAM_SET_NORMAL2`) while you ride.
3. `flobbery`: the three Flobberies on the west walkway (they rise round you and throw you off;
   the Kokiri Sword stuns them, the boomerang too); the Biris over the shaft (their shock).
4. `pit`: the Stinger in the water (it comes at you swimming, jumps out after you); the tall switch
   on the pit's bottom (the compass's chest).
5. `spout`: walk into the spout across door 14: it lifts you to its top and pushes you back.
6. `platform`: step on the falling platform: the camera under it looking up, the platform drops
   400.
7. `room2`: the Biris, the Flobbery; stand still on the floor: it carries you into a hole (room 3).
8. `room14`: the two Stingers (they come up from the floor), the Like Like (let it swallow you: it
   takes the Deku Shield), the Lizalfos; the yellow switch by the water raises it for 100 frames
   (ticking). Look for a way up to the chest's ledge.
9. `boomerang`: open the chest: the boomerang. `door14` (after it): through door 14.

## Milestone 5: Jabu-Jabu's Belly to Barinade

**Status:** done: committed 2026-10-21, hand-tested 2026-10-22 (the list below under "By hand").

**The answer:** Ruto (`En_Ru1`) whole, every type, with Player's two Ruto checks; the tentacles,
the electric barriers, the crate and the room timers whole; the silver scale in the story's
presets (BACKLOG #102); the way from the boomerang to Barinade's room settled by the search over
the floors and three short scripted runs from debug starts, no fights:

- **Ruto's first meeting and the cow** (`Route::JabuRuto`, room 2 inside door 2 on
  `jabu-boomerang`, the room marked cleared): Link walks within 265 of Ruto, her cutscene
  (`gRutoFirstMeetingCs`, texts 0x404B, 0x401E) and her drop through a hole; the bombs onto C-Down
  from the item page; a bomb held until its fuse is short and thrown at a run, bursting by the
  cow's three boulders; the cow's target shot (switch 0x13); round room 2's holes to door 4, into
  room 7. Ruto met at frame 804, the boulders at 966, the cow at 1066, through door 4 at 1466.
- **Room 11's stick to room 7's web** (`Route::JabuWeb`, room 11 cleared on `jabu-room-7`, inside
  door 7): the chest's Deku Stick put on C-Left, lit at the golden torch, carried through door 7
  at a run to room 7's web, which burns (switch 0x16). Lit at 629, through the door at 701, the web
  burnt at 810: **the stick lasts** (it burns 210 frames; the way takes about 180 at a run).
- **Room 5's crystal and the fall** (`Route::JabuCrystal`, room 1 in door 9's corridor on
  `jabu-crystal`, the tentacles' flags set by the preset): through door 9 (its red barrier gone),
  down into room 5's pool, the crystal shot with the slingshot (switch 0x14), up the pool's south
  ramp, door 0, room 15's floor: Barinade's room. The crystal at 344, door 0 at 653, Barinade's
  room at 683.

Scripts: `scripts\run\game-jabu.bat` (menu 157) gains `ruto`, `carry`, `stick`, `barriers`,
`gray`, `red`, `green`, `crates`, `crystal`, `room5`, `door0`; `test-jabu.bat` (158) and
`sandbox-jabu-runs.bat` (159) gain the new tests and runs.

### What was built

- **The silver scale** (ADR 0083, the user's call on #102): `zora-letter`, `jabu-fish` and
  `jabu-jabu` (and every preset after) apply the diving game's win: `Item_Give(ITEM_SCALE_SILVER)`
  and `EVENTCHKINF_OBTAINED_SILVER_SCALE` (0x38).
- **`En_Ru1`** whole, by a helper: Barinade's room's (rising through the blue warp she spawns as a
  child), the fountain's (`gZorasFountainSapphireCs`' cues), room 2's (her meeting and drop),
  room 3's (talk: 0x404C to 0x404E; sitting, lifted, carried, thrown, bouncing; in water she bobs,
  sinks and fades; on a blue switch she holds it down), room 6's (`gRutoFoundSapphireCs`,
  `gRutoObtainingSapphireCs`, the Sapphire, Big Octo's platform), the throne room's (0x402C and
  the masks' reactions), beside the door switch, the debug type; her draw (opaque or translucent,
  eyes and mouth, head and chest turned to Link). `Door_Warp1` gains the `rutoWarpState` she reads
  and writes (its Ruto states are milestone 6's).
- **Player:** doors open with Ruto carried (`Player_ActionHandler_1`); her cry on Link's falls
  (`func_80843E14`, `PlayerSfx::AtActor`). `PlayerIface::set_invincibility_timer` (`En_Bx`'s).
- **`En_Ba`** (the tentacles: only the boomerang hurts them, four hits; the swing at Link; the
  blobs on death; their flag), **`En_Bx`** (the barriers: gone with their colour's flag; the quad's
  shock and knock-back), **`Obj_Kibako`** (the crate: lifted, thrown, broken into splinters with
  its drop; on a blue switch it holds it down), **`Obj_Roomtimer`** (the room's clear sets its
  flag; a timed one runs the HUD timer and voids Link out at 0), by a second helper.
- **The presets:** `jabu-room-7` (`Route::JabuRuto`'s end), `jabu-web` (`Route::JabuWeb`'s),
  `jabu-crystal` (a debug start: the way's two tentacles killed, gray 0x0A and red 0x0B, and room
  7's boulders on the blue switch, 0x1C), `jabu-barinade` (`Route::JabuCrystal`'s end: milestone
  6's start).
- **The runs** and `JABU_STARTS`' eleven new starts, each checked (with the switch flags a start
  sets: room 11's timer's).

### The way, settled

- **Room 2:** door 4 and Ruto are reached on foot from door 2. Six holes drop to room 3 (x -80 to
  0 at z -3040 to -3120, 180 to 220 at -3200 to -3240, 0 to 80 at -3280 to -3360, -280 to -240 at
  -3400 to -3440, -100 to -60 at -3520 to -3560), and the floor's conveyors carry Link into them.
  The cow is in a niche in the north wall, 156 over the floor, behind three boulders that break
  only to an explosion within 80 (`Actor_FindNearbyExplosive`). Standing still, A puts a carried
  bomb down; so the bomb is held until its fuse is down to 30 and thrown at a run 130 south of the
  niche, and it bursts against the niche's wall 50 under the boulders. The target is shot from 330
  back (nearer, the seed meets the niche's lip). The "rise" in front of door 4 is an arch over the
  floor.
- **Room 11 to room 7's web:** room 11's golden torch is lit by its timer's flag 0x01 (on the
  room's clear). The stick burns 210 frames, enough for the torch, door 7 and room 7 at a run
  (about 180). Room 7's east side is walled at x 740 north to z -4780; the web stands in the
  alcove beyond. The floor's conveyors (speed 2, towards the room's middle) beat a slow walk: the
  web is reached at a run, the stick's tip crossing its plane.
- **Room 5:** door 9's floor (-320) drops 70 to the pool (its floor -440, the water 20 deep). The
  crystal's sphere is small (20 across, at y -30): shot from the pool, aimed 8 over it for the
  seed's fall. The posts (`Obj_Hsblock`) aren't needed. Link didn't take the step the search found
  back up to the south floor (62 at its lowest, 67 to 71 where he met it); the pool's south rim
  is a ramp from x 1700 (-391) up to x 1460 (-320).
- **Room 15** has no actors: its floor is exit 2's (x 1220 to 1500, z -2119 to -2399), straight
  through door 0.
- A room marked cleared on a debug start doesn't spawn its timer (an enemy until its first update),
  so the start also sets the flag a save that beat the room would have (room 11's 0x01).

### Results

- Tests: the helpers' `en_ru1` (9), `en_ba` (5), `en_bx` (5), `obj_kibako` (5), `obj_roomtimer`
  (4); `jabu_runs` (8: the three new runs, each end checked against its preset, and the 21 starts).
- 1,664 tests pass, 1 ignored; `cargo test -p layering` passes; no warnings. The pack is still
  format 30, re-imported into `out/data27` for the new actors' bakes.
- Goldens: against `out/golden_base33` 294 of 297 the same; `jabu_elevator`'s trace and shot (the
  scale) and `king_zora`'s trace (Ruto's type 5 beside the king, killed at init without
  `EVENTCHKINF_37`) differ, proven with run-time switches in `target/game26proof`
  (`out/golden_proof_g10m5.txt`): with both causes out, all 297 are the base's. 8 new
  (`jabu_ruto`, `jabu_ruto_meeting`, `jabu_web`, `jabu_crystal`, `jabu_tentacle_gray`): 305
  hashes, 229 cases (`out/golden_base34`).
- COVERAGE: Phase 11 28 of 35 (`Boss_Va`, `En_Fr`, `En_Kakasi`, `En_Kakasi3`, `En_Tp`, `En_Vali`,
  `Item_Ocarina` left); 211 ported overall.

### Corrections

- The silver scale is `UPG_SCALE` 1 (`Item_Give` adds `item - ITEM_SCALE_SILVER + 1`), not 2.
- In Master Quest Ruto never sets `INFTABLE_RUTO_PLACED_ON_SWITCH`: she sets it only on a blue
  switch with flag 0x38, and room 3's is 0x3C (she still holds it down: door 12 opens). Room 7's
  Ruto (0x0206) wants that flag, and room 7 doesn't load her object: she never appears.
- Ruto's other places: Zora's Fountain's layer 4 (type 1), Zora's Domain's room 0 in layers 0 and
  1 (type 5, beside King Zora); Barinade's room places none (`Boss_Va` spawns her).

### Known gaps

- `Door_Warp1`'s Ruto states and `Boss_Va` (who spawns Barinade's-room Ruto) are milestone 6's;
  Big Octo is still the platform's placeholder (milestone 8).
- Ruto's first step of her walk to the Sapphire jumps 71 (her root motion; BACKLOG #104,
  milestone 8).
- The tentacles' and barriers' draws haven't been looked at on screen (the hand test).

### How to check

```
scripts\run\test-jabu.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-jabu-runs.bat
```

### By hand

`scripts\run\game-jabu.bat` (menu 157):

1. `ruto`: walk towards Ruto (south-east of you): her meeting, her texts, she walks off and drops
   through a hole. Put the bombs on a C button; hold a bomb under the cow's niche (north wall,
   high up) until it flashes fast, then run and throw it up: the boulders go. Shoot the cow's
   target: door 4 opens.
2. `carry`: room 3 by Ruto: talk to her (she explains, then asks to be carried); lift her with A,
   walk, throw her (she bounces, cries), put her in the water (she bobs, sinks and fades out). Carry her through a door; fall a little with her (her cry). Set her
   on the blue switch: door 12 opens.
3. `stick`: open room 11's chest (a Deku Stick), put it on a C button, light it at the golden
   torch, run through door 7 and into room 7's web on the east side: it burns.
4. `barriers`: room 7's gray barriers: touch one (a shock, knock-back).
5. `gray`, `red`, `green`: each tentacle with the boomerang (put it on a C button): sword hits do
   nothing, four boomerang hits kill it, its room clears, its barriers go. Let it swing at you.
6. `crates`: lift a crate, throw it (it breaks); carry the other onto the blue switch between the
   blown boulders: door 6 opens.
7. `crystal`, `room5`: through door 9 into room 5, shoot the crystal over the pool (door 0's
   camera), up the south ramp. `door0`: through door 0, the fall into Barinade's room.

## Milestone 6: Barinade and the Zora's Sapphire

**Status:** done: committed 2026-10-21, hand-tested 2026-10-22 (the list below under "By hand").

**The answer:** Barinade (`Boss_Va`) whole, `Door_Warp1`'s Ruto warp whole, and the fountain's
`gZorasFountainSapphireCs` played through with what was already ported; two short scripted runs
from debug starts, no fights:

- **Barinade's intro** (`Route::Barinade`, from `jabu-barinade`): Link falls into the room and the
  intro takes him at once (`INTRO_START`); the door shut, the Bari called down and attached, the
  title card, until the camera comes back with `EVENTCHKINF_BEGAN_BARINADE_BATTLE` (0x76) set and
  the boss music on: the fight's start, at frame 555.
- **The Sapphire** (`Route::Sapphire`, from `barinade-beaten`, a debug start: the room's clear flag,
  as his death leaves it): his cleared init leaves Ruto (type 0) where he hung and the heart 160
  east; the heart taken (535), Ruto risen through her blue warp, Link into it (590), her words
  (0x4022) read (760), the warp out (913): `EVENTCHKINF_37`, the Zora's Sapphire,
  `ENTR_ZORAS_FOUNTAIN_0` with `CS_INDEX_0`; the fountain's cutscene with its texts (0x4025's choice,
  0x4026, 0x4027, 0x0082, 0x4035 with the Ruby held, 0x4028) to its terminator (2768), and the
  fountain's layer 0, Link treading water by Jabu-Jabu (2812). **The three spiritual stones.**

Scripts: `scripts\run\game-barinade.bat` (menu 160: empty, `fight`, `beaten`, `fountain`,
`sapphire`), `test-barinade.bat` (161), `sandbox-barinade.bat` (162).

### What was built

- **`Boss_Va`** whole, by a helper (ADR 0084): every params type (the body, three supports, three
  zappers, three stumps, ten Bari, the door's eight pieces) and every state; the damage tables
  (the supports and the body only the boomerang; stunned, the sword, boomerang and stick);
  `BossVa_FindBoomerang`; the intro and death on his own sub camera, the title card (`object_bv`
  0x1230, 128 by 40), the boss and clear music, the quake, `Item_B_Heart`, Ruto at his death; the
  cleared room's init (Ruto, or with `EVENTCHKINF_37` a plain warp, and the heart), the begun
  battle's init (the Bari called at once); his 400-particle system (`boss_va_effects.rs`: sparks,
  spark balls, the zappers' charge, blood, tumours, gore with its floor raycast) and its draws;
  the light, fog and screen-fill overrides (`EnvCtx::screen_fill_color`, new); every part's draw
  (six skeletons, also characters in `ootx`'s table). The overlay's statics are
  `PlayState::overlay_statics`.
- **`Door_Warp1`'s Ruto warp** (`DoorWarp1_RutoWarpIdle`, `func_80999EE0`, `func_80999FE4`,
  `DoorWarp1_RutoWarpOut`) and **one-point 9705** (the warp's rise behind Link).
- **The presets:** `barinade-fight` (`Route::Barinade`'s end; for the fight's starts it also puts
  the boomerang on C-Down in place of the bombs), `barinade-beaten` (a debug start: the room
  cleared), `zora-sapphire` (`Route::Sapphire`'s end: the heart container, `EVENTCHKINF_37`, the
  Sapphire; milestone 7's start).
- **`Route::JabuCrystal`** now ends as Barinade's room is entered (`jabu-barinade`): his intro takes
  Link at once, so the standing settle it ended with let the intro set 0x76.

### Results

- Tests: the helper's `boss_va` (11: the parts spawned, a second try at the Bari call, the intro to
  the title card and the battle, a support cut only by the boomerang, phase 2's Bari, the stunned
  body and the sword, his death to the clear, the music and Ruto, the cleared room, the particles,
  the light overrides, the bakes); `ruto_warp` (4: the warp grown in and waiting, Link in it to the
  Sapphire and the fountain, one-point 9705, the fountain's cutscene to its terminator);
  `barinade_runs` (2: the two runs, each end checked against its preset).
- 1,681 tests pass, 1 ignored; `cargo test -p layering` passes; no warnings. The pack is still
  format 30, re-imported into `out/data27` for Barinade's bakes and title card.
- Goldens: against `out/golden_base34` 303 of 305 the same; `jabu_crystal`'s trace and shot differ (the run
  now ends as Barinade's room is entered, and Barinade is there instead of a placeholder), proven with
  run-time switches in `target/game26proof` (`out/golden_proof_g10m6.txt`, `out/handoff_m6/proof_m6.py`):
  with both causes out the two are the base's, with either alone they differ. 6 new cases (`barinade`,
  `barinade_intro`, `barinade_fight`, `sapphire`, `sapphire_ruto`, `sapphire_fountain`): 314 hashes,
  235 cases (`out/golden_base35`).
- COVERAGE: Phase 11 29 of 35 (`En_Fr`, `En_Kakasi`, `En_Kakasi3`, `En_Tp`, `En_Vali`, `Item_Ocarina`
  left); 212 ported overall.

### Corrections

- Barinade's death doesn't put Ruto at the warp spot nearest Link: the loop (`z_boss_va.c:1674-1679`)
  takes spot `i - 1` whenever `i` is nearer than `i - 1`, from 2 down, so she comes up away from
  him (Link at spot 1: spot 0; at spot 0: spot 2 or 1). Ported as written.
- Barinade's title card in this ROM (`object_bv_pal.xml`): an IA8 128 by 120 texture at 0x1230, its
  English block 128 by 40 (the other XMLs say 128 by 80).
- The fountain's `ENTR_ZORAS_FOUNTAIN_0` (the cutscene's way out) puts Link in the water by
  Jabu-Jabu (-1480, -10, 1755): he treads water there, as after the original's cutscene.

### Found by hand (2026-10-22)

- **The blue warp looked cut in the middle** (Ruto's, and the earlier bosses'): `gWarpPortalDL`
  loads its 4 KB texture twice, at TMEM 0 and 2 KB, so tile 0 reads it shifted half its height
  (the load wraps round TMEM) and tile 1 reads it straight; its combiner takes `(TEXEL1 - TEXEL0) x
  LOD_FRACTION + TEXEL0`. The renderer had no `LOD_FRACTION` (0: TEXEL0, the shifted copy). The RDP
  computes it whenever the combiner reads it, and with sharpen and detail off and `gSPTexture`'s
  level 0 every pixel is "distant": 0xFF, TEXEL1. Fixed: materials carry that static fraction
  (`Material::lod_frac`, pack format 31; the per-pixel case is BACKLOG #109).
- **Targeting Barinade, then a C button** (the slingshot): the attention sound repeated about five
  times a second and the screen stuttered. Two of Player's calls (`func_80834D2C`, the item raised,
  and the first-person action) used only the clearing half of `Player_UpdateHostileLockOn`, dropping
  the hostile lock-on: the raise went first person, which the lock ended the next frame, again and
  again (the camera flipping between `CAM_MODE_Z_TARGET_UNFRIENDLY` and `CAM_MODE_AIM_CHILD`, the
  attention sound each time). Fixed (BACKLOG #108; found with the `[target]`, `[camera]` and `[frame]`
  lines at `RUST_LOG=info`, `[sfx]` at debug).
- Otherwise fine: his intro, the fight, his death, Ruto's warp and the Sapphire's cutscene.

### Known gaps

- Approximated in `Boss_Va` (ADR 0084): the fog swaps round a stunned Bari's shadow; a tumour's
  sound position; the blast sparks' setup; the body's translucent pass's segment 8 and
  environment colour. The fight's look hasn't been seen on screen (the hand test).
- Milestones 5's and 6's hand tests are owed ([HAND-TESTS-OWED.md](HAND-TESTS-OWED.md)).

### How to check

```
scripts\run\test-barinade.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-barinade.bat
```

### By hand

`scripts\run\game-barinade.bat` (menu 160):

1. Empty: fall into Barinade's room: the intro (the door shuts, the camera on him, the Bari come
   down and attach, the title card "Barinade"), then the fight's start. Pause and put the
   boomerang on a C button from the item page.
2. `fight` (the boomerang on C-Down; the short intro, the Bari called at once): the boomerang at
   the three supports on the ceiling (Z-target: each cut leaves a stump and drops the body lower;
   sword hits do nothing); the zappers' lightning (stay out of it); the body: boomerang to stun
   him, then the sword or a stick; the Bari spinning round him, sent out, then on their own;
   the body's last phase. His death: the tumours, the zappers' bursts, the white flash, the clear
   music, the heart, and Ruto rising at a warp spot away from you. Watch the sparks, the zappers'
   charge, the blood and the gore.
3. `beaten`: Ruto rises through her blue warp; take the heart container; walk into her warp: she
   turns you to her and talks (0x4022); the warp takes you both up, white out; at Zora's Fountain
   the Sapphire's cutscene (Ruto in the water, the Sapphire, its choice), and the fountain: you
   tread water by Jabu-Jabu.
4. `fountain`: the Sapphire's cutscene alone. `sapphire`: the fountain afterwards (the three stones
   on the pause menu's quest page, if it's drawn).

## Milestone 7: The Ocarina of Time and the Song of Time

**Status:** done: committed 2026-10-21, hand-tested 2026-10-22 (the list below under "By hand").

**The answer:** `Item_Ocarina` whole (every type) and `En_Ganon_Mant` whole (by a helper), and the
cutscenes from the drawbridge to the field after the Song of Time played through with what was
already ported; two scripted runs from debug starts, no fights:

- **Zelda's escape** (`Route::Escape`, from `zora-sapphire` at (160, 0, 1865), short of the
  drawbridge's trigger): Link walks north onto the bridge's way (x within 450, z 1080 to 1700);
  `Bg_Spot00_Hanebasi` sets `EVENTCHKINF_ZELDA_FLED_CASTLE` and `_82` and fades to layer 5, where
  `gHyruleFieldZeldaEscapeCs` runs (frame 91 of the run): Zelda and Impa ride out, Ganondorf
  follows with his cape, Impa throws the Ocarina of Time (`Item_Ocarina` type 0 at the script's
  frame 845) into the moat; its terminator (33) back to layer 1, Link free at spawn 0 (frame 2900).
- **The Ocarina of Time** (`Route::OcarinaOfTime`, from `zelda-fled` on the moat's south bank at
  (299, 0, 1160)): off the bank into the water, the dive to the ocarina (taken at frame 311:
  `EVENTCHKINF_43`, switch 3), its text (0x3A) closed: `gHyruleFieldZeldaSongOfTimeCs` (464), its
  terminator (52) to the Temple of Time's layer 11 (525), `gTempleOfTimeSongOfTimeCs`: Zelda
  teaches the Song of Time and Link plays it back (1488); its terminator (53) to
  `ENTR_HYRULE_FIELD_16`, `gHyruleFieldGetOoTCs`, and Link free in the field (2187). **Phase 11's
  exit, part 2; Phase 12's start.**

Scripts: `scripts\run\game-ocarina-of-time.bat` (menu 163: empty, `escape`, `moat`, `temple`,
`field`), `test-ocarina-of-time.bat` (164), `sandbox-ocarina-of-time.bat` (165).

### What was built

- **`Item_Ocarina`** whole (`item_ocarina.rs`, ADR 0085): type 0 (Impa's throw in the escape: tossed
  up, spun, put at (250, 60, 1075) and thrown at frame 881, into the water at 897 with a ripple, a
  splash and `NA_SE_EV_BOMB_DROP_WATER`, a second ripple at 906, then sinking), type 1 (the other
  layer's throw, re-thrown at frame 220), type 2 (nothing), type 3 (the moat's: killed until Zelda
  has fled and once taken; Navi's `Elf_Msg2` 0x3800; the offer within 30 across and 50 up or down
  with its bubbles; taken, `EVENTCHKINF_43`, switch 3, undrawn; the text's close starts
  `gHyruleFieldZeldaSongOfTimeCs`), any other killed.
- **`En_Ganon_Mant`** whole, by a helper (`en_ganon_mant.rs`): the twelve strands of twelve joints
  (sway, push, gravity, the floor and the minimum distance, the speed clamp but with params 0x23),
  the attach timers' endpoints, the tear on the cape's own copy of `gMantTex`, the double-buffered
  vertices drawn from the overlay's `gMantDL` (each vertex a bone of its own:
  `BakeSegment::BonedVertices`, new). `En_Viewer`'s `EnViewer_UpdateGanondorfCape` (type 5's
  forearms from the neck) ported; types 3, 7, 8 and 9 never write the cape, so in the nightmare and
  the escape it stays a cape of no width at the world's origin, as written (`sGanondorfCape` kept in
  `En_Viewer`'s overlay statics).
- **The runs' tasks:** `Task::WalkUntil` (walking on until a condition holds: the drawbridge's
  trigger halts Link short of any point) and `Task::DiveFor` (the dive held until a condition: the
  ocarina taken from the bottom).
- **The presets:** `zelda-fled` (`Route::Escape`'s end, the ocarina run's start) and
  `ocarina-of-time` (`Route::OcarinaOfTime`'s end: `EVENTCHKINF_43`, Hyrule Field's switch 3, the
  Ocarina of Time in the Fairy Ocarina's slot, the Song of Time, `EVENTCHKINF_A9`; Phase 12's
  start), each checked against its run.

### Results

- Tests: `item_ocarina` (3: the moat's ocarina and its kills, Navi and the bubbles; a dive takes it
  and its text starts the Song of Time's cutscene, the Ocarina of Time given; Impa's throws by the
  cutscene's frames, types 2 and 4); the helper's `en_ganon_mant` (11: the strands under gravity,
  the speed clamp and params 0x23, the minimum distances and the floor, the attach timers, the
  double buffer, the vertices through `sVerticesMap`, the tear, `En_Viewer` type 5's forearms, the
  unwritten cape, the bakes, the draw); `ocarina_of_time_runs` (2: the two runs, each end checked
  against its preset; in the escape the cape spawned and the throw's place at frames 846, 881, 897
  and 906: at 897 it stops at (274, -60, 907), the C's own second ripple's spot).
- 1,699 tests pass, 1 ignored; `cargo test -p layering` passes; no warnings. The pack is still
  format 30, re-imported into `out/data27` for the cape's bakes.
- Goldens: all 314 of `out/golden_base35`'s hashes the same (the nightmare's cape is never written,
  so it draws nothing). 8 new hashes in 6 cases (`zelda_escape`, `zelda_escape_riders`,
  `zelda_escape_moat`, `ocarina_of_time`, `ocarina_of_time_dive`, `ocarina_of_time_temple`): 322
  hashes, 241 cases (`out/golden_base36`).
- COVERAGE: Phase 11 30 of 35 (`En_Fr`, `En_Kakasi`, `En_Kakasi3`, `En_Tp`, `En_Vali` left, the
  milestones 8 and 9); `En_Ganon_Mant` ported; 214 ported overall.

### Corrections

- The moat (`ootx`'s probe): the south bank is at y 0 to about z 1090, the water's surface -60, its
  floor -140; the ocarina lies 4 over the floor, 76 under the surface: any dive reaches it (the
  silver scale isn't needed).
- Entering Hyrule Field at `ENTR_HYRULE_FIELD_0` with the three stones puts Link (spawn 0, (160, 0,
  1415)) inside the drawbridge's trigger: leaving the market starts the escape at once, as in the
  game. The run starts short of it.
- The Temple of Time's playback leaves the Ocarina of Time where the Fairy Ocarina was; no C button
  changes (the save had no ocarina on a C button).

### Known gaps

- `En_Ganon_Mant`'s normals are written 30 long (of 127), dimmer under the N64's lighting; the
  renderer normalises them, so a written cape may look brighter than the game's. No cape this
  milestone shows is written (type 5's is the ending's).

### How to check

```
scripts\run\test-ocarina-of-time.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-ocarina-of-time.bat
```

### By hand

`scripts\run\game-ocarina-of-time.bat` (menu 163):

1. Empty (the field short of the drawbridge, by day, with the three stones): the storm as you face
   the bridge; walk north onto its way: the fade, then Zelda's escape: Zelda and Impa on the white
   horse out over the bridge, Zelda's look back and the ocarina thrown, Ganondorf on his black horse
   (look at his cape: the C never writes it in this scene), the questions, back in the field (the
   bridge down, the rain over).
2. `escape`: the escape's cutscene alone (watch the ocarina's arc into the moat, the splash and the
   ripples).
3. `moat`: walk off the bank into the moat; bubbles rise over the ocarina; C-Up (Navi's message by
   it); dive (A) for it: Link takes it from the bottom, surfaces holding it up, its text; Zelda's
   Song of Time message in the field, then the Temple of Time: Zelda teaches the Song of Time; play
   it back (C-Right, A, C-Down, C-Right, A, C-Down); back to the field.
4. `temple`: the Temple of Time's cutscene alone. `field`: the field afterwards (the Ocarina of Time
   on the item page, the Song of Time on the quest page).

## Milestone 8: The rest of Jabu-Jabu's Belly

**Status:** done: built 2026-10-21, hand-tested 2026-10-22 (the list below under "By hand"; what it found under "Found by hand").

**The answer:** Big Octo (`En_Bigokuta`), the Bari (`En_Vali`) and the Tailpasarans (`En_Tp`) whole
(by two helpers), one-points 3070, 3080 and 3090, and Ruto's way to the Sapphire played through
with what was already ported: every actor Jabu-Jabu's Belly places or spawns is ported. Two
scripted runs from room 3 by Ruto (`jabu-room-7`, the room marked cleared), no fights:

- **Ruto onto the blue switch** (`Route::JabuSwitch`): her two talks (0x404C; 0x404D, she sits and
  asks to be carried, 611), lifted (635), carried off the east floor into the pool and onto the
  yellow switch 0x3A (714): the spout rises under them to about -1000 (802); a run west off its top
  lands on the west ledge; down its south slope to the south floor, Ruto put down on the blue
  switch 0x3C (1049): door 12's flag (1070).
- **Ruto to the Sapphire and Big Octo** (`Route::JabuOcto`, the green tentacle's flag 0x0C a debug
  start's): the same way up the spout, west along the ledge past the green barrier's place, door
  21 (997) into room 6 carrying her: `gRutoFoundSapphireCs` (0x404F, 1175); thrown onto the
  platform (1203): `gRutoObtainingSapphireCs` (0x4050 to 0x4052), the Sapphire hers (1832); Link
  near, the platform rises with her (one-point 3070, 1840); at the top her 0x4048 and Big Octo
  spawned on it (`INFTABLE_RUTO_ABDUCTED`, 2007); down with him (3080), Link put at (-1130, -1025,
  -3500), Big Octo on its rim and the battle on (2217): the fight's start.

Scripts: `scripts\run\game-jabu.bat` (menu 157) gains `octo`, `platform`, `bigocto`, `bari`,
`tailpasaran`, `room4`, `room13`; `test-jabu.bat` (158) and `sandbox-jabu-runs.bat` (159) gain the
new tests and runs.

### What was built

- **`En_Bigokuta`** whole, by a helper (`en_bigokuta.rs`): his params-0 arrival with the platform
  (it writes 1, he jumps to its rim and writes 2: the platform's battle), params 3 (met before:
  spawned at the platform's init, fighting at once); circling the rim (turning the platform
  against him through his parent's `world.rot.y`), the turn about, the stun (a Deku Nut 20 frames,
  else 80), the spin and dizzy frames, a bomb's bounce, hurt, sinking and rising across from Link,
  his death (`Flags_SetClear`, `CAM_SET_DUNGEON0`, drop table 11: the platform sinks); his hard
  front and soft back (only his back is hurt), the knock-back, the mini-boss music,
  `CAM_SET_BIG_OCTO`; his draw in three opaque bakes split where limbs 10 and 15 set the
  environment colour, and a translucent one for his death's fade.
- **`En_Vali`** and **`En_Tp`** whole, by a second helper (`en_vali.rs`, `en_tp.rs`): the Bari's
  drop from above, its spin and tentacles (their quads swept from the limbs in `draw_update`), its
  shock and lightning, its stun, burn, freeze and fast spin, its death into three Biri; the
  Tailpasaran's head and seven segments as a chain, rising, hovering, attacking and diving back to
  its place, killed whole from any segment (each leaving a fading remnant), stunned whole by a nut.
- **One-points 3070, 3080, 3090** (`OnePointCutscene_SetInfo`): their keyframe tables, 3070's quake
  on the sub camera, 3090's Player hold.
- **The runs' tasks:** `Task::LiftWho` (lift an actor by `Who`: `Who::Ruto`); `Task::PutDown` presses
  A again when a switch's camera took the first.
- **The presets:** `jabu-sapphire` (a debug start: the green tentacle's flag, Ruto's flags through
  `INFTABLE_RUTO_HAS_SAPPHIRE` and her switch flag 0x02; in room 6 she waits on the platform) and
  `jabu-big-octo` (`Route::JabuOcto`'s end: `INFTABLE_RUTO_ABDUCTED`; re-entered, Big Octo is
  spawned at once and the battle's on), checked against the run.

### The way, settled

- **Room 3** (the floors probed, then Link driven): Ruto sits on the east floor (-1113), which the
  pool (its floor -1209, 3 deep, its water -1206) cuts off from the rest. Link drops into the pool
  but can't climb the 96 back out. The west ledge (-1015, door 21's, the green barrier on it) and
  the south floor (-1113, the blue switch's) have slopes for sides (20 to 30 up for 10 across) that
  Link slides down, not up. The way up is the yellow switch 0x3A in the pool, over the spout
  `En_Siofuki` 0x0EBF: it rises 400 for 300 frames and holds Link at about -1000 (bobbing 4); a run
  west off its top carries him over the 150 or so to the ledge (as the game's walkthroughs say:
  "step on the yellow switch ... jump over to the highest platform you can reach"). Room 2's six
  holes land on the east floor, the pool, the ledge, the west floor and the south floor.
- **Room 6:** a round basin (its floor -1025, 3 deep) with the platform in its middle (its top 56
  over the floor while it waits) and a walkway at y 80 above, where the Bari floats (door 3 to room
  4). The platform rises only with Link within 250 of it, which a throw from 210 leaves him short
  of: the run steps closer.
- **BACKLOG #104** (Ruto's 71 jump): the C does the same (`Animation_Change` loads the walk's frame
  0, her `prevTransl` still the spawn's zero; she's hidden until that frame). Closed.

### Results

- Tests: the helpers' `en_bigokuta` (12), `en_vali` (12), `en_tp` (10); `jabu_objects` gains one-points
  3070, 3080 and 3090; `jabu_octo_runs` (2: the two runs, `JabuOcto`'s end checked against
  `jabu-big-octo`); `jabu_runs`' starts test covers the seven new starts.
- 1,736 tests pass, 1 ignored; `cargo test -p layering` passes; no warnings.
- Goldens: all 322 of `out/golden_base36`'s hashes the same; 9 new hashes in 6 cases (`jabu_switch`,
  `jabu_octo`, `jabu_octo_platform`, `jabu_big_octo`, `jabu_bari`, `jabu_tailpasaran`): 331 hashes,
  247 cases (`out/golden_base37`). The pack is still format 30, re-imported into `out/data27` for the
  three overlays' bakes.
- COVERAGE: Jabu-Jabu's Belly 37 of 37; Phase 11 32 of 35 (`En_Fr`, `En_Kakasi`, `En_Kakasi3` left:
  milestone 9); 217 ported overall.

### Found by hand (2026-10-22)

- **Room 4's floating Flobbery** (`En_Brob` at y -20, over a floor at -40): walked into after its
  stun, it damages Link and voids him out. The C does the same (its box's walls are skipped under
  Link's dipped wall check, its bottom face is a ceiling over a floor of another mesh: crushed);
  kept as the C, the user's call (BACKLOG #107).
- The blue warp's look and the lock-on stutter: milestone 6's findings.
- Otherwise fine: the `bari` run and the others.

### Known gaps

- Big Octo's, the Bari's and the Tailpasarans' draws and fights haven't been seen on screen (the hand
  test). Their `Rumble_Request`s aren't ported (as elsewhere).
- Milestones 5's, 6's and 7's hand tests are still owed ([HAND-TESTS-OWED.md](HAND-TESTS-OWED.md)).

### How to check

```
scripts\run\test-jabu.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-jabu-runs.bat
```

### By hand

`scripts\run\game-jabu.bat` (menu 157):

1. `octo` (room 3 by Ruto, the green barrier gone): talk to her twice (she sits), lift her (A),
   walk off the edge into the water, onto the yellow switch in the middle (its camera), ride the
   spout up, run west off its top onto the ledge; along it west through door 21 into room 6: her
   cutscene as she sees the Sapphire; throw her onto the platform: she walks to the Sapphire and
   holds it up (her texts); walk towards the platform: it rises with her (the camera on it), at
   the top she cries out and Big Octo takes her, the platform comes down with him; his jump to the
   rim and the fight's start. Also: from the ledge, down its south slope, put her on the blue
   switch (door 12 opens).
2. `platform` (room 6, the Sapphire hers): she stands on the platform; walk towards it: the same
   rise, Big Octo's arrival and the descent.
3. `bigocto` (beside Big Octo, the battle on): his circling (the platform turns against him), his
   front knocks you back; the boomerang or a nut stuns him, then hit his back with the sword (his
   swollen back, the colours); his death and the room's clear: the platform sinks; step on it: it
   lifts you (one-point 3090).
4. `bari` (room 6's upper walkway): walk towards where it hangs: it drops, spins with its tentacles
   out; touch it (the shock); sword it (it shocks you back, then takes damage); boomerang or nut
   (stunned); its death into three Biri.
5. `tailpasaran` (room 12): walk in: the three heads rise, hover and fly at you trailing their
   glowing segments, dive into the floor and come back; a nut stuns a whole one; hit a segment
   with the sword or boomerang: the whole tail dies segment by segment.
6. `room4`, `room13`: rooms 4 and 13 inside their doors (Flobberies, a Lizalfos, crates and hookshot
   posts; Stingers, the lens-only Keese and its timer).

## Milestone 9: The frogs and the scarecrows

**Status:** done: built 2026-10-23, committed and pushed on the user's ask with the hand test
deferred ("not too concerned about these features": the list below under "By hand", a row in
[HAND-TESTS-OWED.md](HAND-TESTS-OWED.md)).

**The answer:** the ocarina's part ADR 0061 left out (BACKLOG #47), and the three overlays that
listen with it: the recording (`AudioOcarina_RecordSong`, `_SetRecordingSong`,
`_SetRecordingState`, `_PlayLongScarecrowSong`) and the message box's scarecrow and frog modes, all
in the main session; `En_Fr` (the frogs, one-point 4110) and `En_Kakasi`, `En_Kakasi3` (Bonooru)
and `En_Kakasi2` (Pierre, the adult's, small enough to port whole; one-points 2260, 2270, 2280) by
two helpers. Every actor Phase 11's scenes place is ported. Two scripted runs on a debug preset
`ocarina-c` (`ocarina-of-time` with the Ocarina of Time back on C-Down and the Song of Storms):

- **The frogs** (`Route::Frogs`, Zora's River on the log's song spot): the log's forced text
  (0x22E, 64), the six songs in turn, each heard (`Task::OcarinaHeard`), danced to and rewarded
  (0x40A9 and a purple rupee for each child song, 0x40AA and a piece of heart for the Song of
  Storms), then with all six the song game (0x40AB; the fourteen notes of `gFrogsSongPtr`, each
  played as the box waits for it, 3793; 0x40AC and the second piece of heart, 4052).
- **Bonooru** (`Route::Bonooru`, Lake Hylia 70 in front of him): the ocarina out, his 0x40A4, eight
  notes recorded (A, C-Down, A, C-Up twice over, 299), his 0x40A5 (the spawn song set, 494); talked
  to, 0x40A0 and his playback (743). The end is the preset `scarecrow-song`.

Scripts: `scripts\run\game-frogs.bat` (menu 166: empty, `choir`, `lake`, `longsong`, `bonooru`,
`pierre`), `test-frogs.bat` (167), `sandbox-frogs.bat` (168).

### What was built

- **The recording** (`oot_game::audio::ocarina`, ADR 0087): the statics in `Ocarina`; a note
  written at each change of pitch, volume, vibrato or bend; the long song into its 108 notes, the
  spawn song into the memory game's song as a buffer, completed (the trailing rests cut, the first
  entry dropped, the buttons mapped) and refused if it holds any of the twelve songs or one note
  eight times; the long song after the credits wired to the cutscenes' misc 35. Tests:
  `the_spawn_recording_keeps_eight_new_notes`, `_refuses_a_song_or_one_note`,
  `recordings_turned_off` (unit tests against the C's arithmetic).
- **The box's modes** (`oot_game::message`): `MSGMODE_SCARECROW_LONG_RECORDING_*`,
  `_LONG_PLAYBACK`, `_SPAWN_RECORDING_*` (`_FAILED`: 0x40AD), `_SPAWN_PLAYBACK` and
  `MSGMODE_FROGS_*`; the songs saved as the C's bytes and copied back into the ocarina where a play
  state starts on a loaded file (`Sram_OpenSave`'s copies; `oot`'s start makes them for a preset's
  song too). Tests in `tests/ocarina.rs`: `the_box_records_the_spawn_song`,
  `_refuses_a_song_for_the_spawn_song`, `_records_the_long_song`,
  `the_frogs_mode_takes_a_note_at_a_time`.
- **`En_Fr`** whole (`en_fr.rs`, 9 tests): the song spot, the frogs out one by one, a note's jump,
  the songs' dance and rewards, the song game and its timers, the draw (the skeleton in each
  frog's colour, its eyes, limbs 7 and 8 facing the camera, the butterfly and its light);
  `sFrogsSongNotes` in the pack (**pack format 32**); one-point 4110.
- **`En_Kakasi`, `En_Kakasi3`, `En_Kakasi2`** whole (15 tests): the long song recorded and played
  back; Bonooru's recording (a child's) and playback, the adult's check (`EVENTCHKINF_9C`); Pierre
  hidden until the spawn song with `EVENTCHKINF_9C` (his switch flag, the attention camera, his
  rise); one-points 2260, 2270, 2280.
- **The runs' tasks:** `Task::OcarinaNotes` (the ocarina out to a listener that opens its own box,
  A through its texts, then notes one at a time while the box is ready), `Task::OcarinaHeard`
  (`Task::Ocarina` done when the song's heard), `Task::TextsFor` (A through texts until a `Cond`).
- **The presets:** `ocarina-c` (the runs' start), `frogs-choir` (the six songs played: the song
  game), `scarecrow-song` (`Route::Bonooru`'s end: the spawn song recorded as a child, the lake's
  intro seen), `scarecrow-pierre` (and played back to Bonooru as an adult: Pierre comes up).

### Results

- Tests: the three files above (24), the box's four, the recording's three; `frogs_runs` (3: the
  two runs, `Route::Bonooru`'s end checked against `scarecrow-song`, and Pierre risen to the song on
  `game-frogs.bat`'s `pierre` start). 1,771 tests pass, 1 ignored; `cargo test -p layering` passes; no
  warnings.
- Goldens: all 331 of `out/golden_base39`'s hashes the same; 6 new hashes in 4 cases (`frogs`,
  `frogs_game`, `bonooru`, `bonooru_recording`): 337 hashes, 251 cases, the same over two runs
  (`out/golden_base40`). The pack is format 32, re-imported into `out/data27`.
- COVERAGE: Phase 11 35 of 35; 221 ported overall (Pierre also counts in the adult scenes'
  phases).

### Corrections to the survey

- The frogs' flags are 0xD1 (Zelda's Lullaby), 0xD2 (Epona's), 0xD3 (the Sun's), 0xD4 (Saria's),
  0xD5 (the Song of Time), 0xD6 (the Song of Storms) and 0xD0 (the song game): `save.h`'s order,
  not the songs'.
- A child never sets `EVENTCHKINF_9C`: Bonooru records a child's song (and plays it back when
  talked to), but only the adult's playback to him (0x40A8, 0x40A7) sets the flag Pierre needs.
- The log has a forced text (`En_Wonder_Talk2` 0x4BBB, 0x22E) beside the song spot, read as Link
  arrives.
- Bonooru offers his recording to a child within 80 (`PLAYER_STATE2_23`), not the 120 of his talk.

### Known gaps

- The frogs', the scarecrows' and Pierre's draws, dances and cameras haven't been seen in a window
  (the hand test); the headless shots look right.
- The credits that would play the long song (`CS_MISC_LONG_SCARECROW_SONG`) aren't ported.

### How to check

```
scripts\run\test-frogs.bat
cargo test --release --workspace
cargo test -p layering
python scripts\golden.py check --bin-dir target\game26\release
scripts\run\sandbox-frogs.bat
```

### By hand

`scripts\run\game-frogs.bat` (menu 166):

1. Empty (Zora's River, on the frogs' log): the text as you arrive. Take the ocarina out (C-Down):
   the camera turns to the log, Link is put on the spot, the five frogs jump out of the water one
   by one onto the log. Single notes: each makes its frog jump (A blue, C-Down yellow, C-Right
   red, C-Left purple, C-Up white), its croak pitched to the note. Zelda's Lullaby, Epona's Song,
   Saria's Song, the Sun's Song, the Song of Time: the frogs jump in turn, one grows, the text and
   a purple rupee (a blue one if played again). The Song of Storms: a piece of heart. B puts it
   away: the frogs dive back in.
2. `choir` (the six songs played before): take the ocarina out on the log: the text and the song
   game. The butterfly sits over the frog whose note is next; play each in time (the first notes
   have longer): each right one moves on, a wrong one does nothing; B or too slow: the error. All
   fourteen: the text and a piece of heart (and random notes next time).
3. `lake` (Lake Hylia in front of Bonooru): take the ocarina out: his camera and text; play eight
   notes that hold none of your songs: he dances to each and remembers it (his text). Talk to
   him: he plays it back. Also: a song inside the eight is refused ("doesn't remember").
4. `longsong` (in front of the other scarecrow): take the ocarina out: he records as long as you
   play, dancing; B ends it. Talk to him: he plays it back.
5. `bonooru` (adult, a song recorded as a child: A, C-Down, A, C-Up, A, C-Down, A, C-Up): take
   the ocarina out in front of him: he asks to hear it; play it: he's glad (`EVENTCHKINF_9C`); a
   wrong one: his other text.
6. `pierre` (adult, after that, by Pierre's spot on the lab's shore): take the ocarina out and play
   the scarecrow's song: Pierre rises out of the ground (the camera on him) and spins.

## Phase 11's end (the exit review, 2026-10-23)

**The exit, met:** the Zora's Sapphire (milestone 6, `Route::Sapphire`: after Barinade the heart,
Ruto's warp, `EVENTCHKINF_37` and the Sapphire, `gZorasFountainSapphireCs`), then the Ocarina of
Time (milestone 7, `Route::Escape` and `Route::OcarinaOfTime`: Zelda's escape, the ocarina from the
moat, the Temple of Time's Song of Time, back in Hyrule Field). The phase's other places are played
through too: the river, the Domain and the diving game (2), the lake's letter, King Zora and the
fountain (3), Jabu-Jabu's way and rooms (4, 5, 8), the frogs and the scarecrows (9). Commits: the
milestones' ("GAME-10: ..."), c686b38 (8) and the frogs and scarecrows' (9).

### What the phase built

- **Actors, whole** (or their child's parts with the adult's placeholders chosen at init, as the
  user's call 4): Player's water and bottles, `En_Fish`, `En_Insect` (1); `Bg_Spot03_Taki`,
  `En_Okuta`, `En_Zo`, `En_Kz`, `En_Diving_Game`, `Bg_Spot07_Taki`, `Obj_Comb`, `En_Ms`,
  `Item_Etcetera`, `Bg_Spot06_Objects`, `En_Mk`, `En_Jj`, `Bg_Spot08_Bakudankabe` (2, 3); the
  boomerang (`En_Boom`), `Bg_Bdan_Switch`, `Bg_Bdan_Objects`, `En_Siofuki`, `En_Bubble`, `En_Bili`,
  `En_Brob`, `En_Weiyer`, `En_Eiyer`, `En_Rr` (4); `En_Ru1`, `En_Ba`, `En_Bx`, `Obj_Kibako`,
  `Obj_Roomtimer` (5); `Boss_Va` (6); `Item_Ocarina`, `En_Ganon_Mant` (7); `En_Bigokuta`, `En_Vali`,
  `En_Tp` (8); `En_Fr`, `En_Kakasi`, `En_Kakasi3`, `En_Kakasi2` (9). Every actor the phase's scenes
  place is ported (COVERAGE: 35 of 35); 181 ported actors at Phase 10's end, 221 at Phase 11's.
- **Systems:** swimming by the scale, the bottom pick-up, the bottles whole, the currents, the
  water's effects, the underwater view and its distortion (ADR 0081); Jabu-Jabu's draw config with
  its pulse as site matrices (pack format 30, ADR 0082); Ruto carried (ADR 0083); the boss's
  environment overrides (ADR 0084); boned rewritten vertices (ADR 0085); the renderer's static
  `LOD_FRACTION` (format 31) and the whole hostile lock-on (ADR 0086); the ocarina's recording and
  the box's scarecrow and frog modes (format 32, ADR 0087); the draw configs `SDC_ZORAS_RIVER`,
  `_ZORAS_DOMAIN`, `_LAKE_HYLIA`, `_LAKESIDE_LABORATORY`, `_ZORAS_FOUNTAIN`, `_JABU_JABU`; the
  one-points 4100, 4110, 3070, 3080, 3090, 3100, 2260, 2270, 2280, 9705.
- **Runs** (each a short debug start, the fights the hand tests'): `Route::Bottle`, `ZorasRiver`,
  `KingZora`, `JabuFish`, `JabuCow`, `JabuElevator`, `JabuBoomerang`, `JabuDoor14`, `JabuRuto`,
  `JabuWeb`, `JabuCrystal`, `Barinade`, `Sapphire`, `Escape`, `OcarinaOfTime`, `JabuSwitch`,
  `JabuOcto`, `Frogs`, `Bonooru`. The story's chain of presets from `fairy-magic` to
  `ocarina-of-time`, each checked against its run.
- **Numbers:** 1,433 tests at the phase's start, 1,771 at its end (one ignored); goldens 273 hashes
  and 207 cases (`out/golden_base30`), then 337 and 251 (`out/golden_base40`). Menu entries 152 to 168. ADRs 0081 to 0087.

### Phase 12's start: the `ocarina-of-time` preset

The story's last run is the Ocarina of Time's (`Route::OcarinaOfTime`, ending in Hyrule Field at
`ENTR_HYRULE_FIELD_16` after `gHyruleFieldGetOoTCs`), checked against `ocarina-of-time`.
Milestones 8 and 9 are off the story (debug starts in Jabu-Jabu's rooms and on `ocarina-c`), so the
story's save is still `ocarina-of-time`. Read from the preset, Link has:

- **Equipment:** the Kokiri Sword on B; the Deku and Hylian Shields; the Kokiri Tunic and Boots;
  the silver scale.
- **Items:** Deku Sticks on C-Left (1), the boomerang on C-Down, the Fairy Slingshot on C-Right (37
  seeds), bombs (15), the Ocarina of Time on no button (the run took it from the moat into the
  Fairy Ocarina's slot), an empty bottle, Zelda's Letter.
- **Quest:** the three spiritual stones; Zelda's Lullaby, Epona's Song, Saria's Song, the Sun's
  Song and the Song of Time (no Song of Storms: the adult's); two pieces of heart; six hearts;
  magic (level 1); 16 rupees.

Phase 12 (the Door of Time and the adult's first steps: ROADMAP) starts there with its survey. A
debug start for the frogs' Song of Storms and the scarecrows' songs is `ocarina-c` (the ocarina on
C-Down and the Song of Storms).

### What's left, and where

- **The hand test of milestone 9**, deferred ([HAND-TESTS-OWED.md](HAND-TESTS-OWED.md)): the list
  above.
- **The adult's parts chosen at init** (the user's call 4): `En_Kz`'s ice (`Bg_Ice_Shelter`),
  `Bg_Spot06_Objects`' adult branches and ice block (`Bg_Spot07_Taki`'s frozen falls are whole:
  corrected in GAME-11),
  `Item_Etcetera`'s fire arrows (Phase 16) and the treasure game's types (Phase 20); `Bg_Spot08_Iceblock` (Phase
  16).
- **BACKLOG from this phase still open:** #100 (the other shops' shopkeepers), #101 (radians
  rounded where the game truncates: a milestone with room for a golden proof), #103 (room 14's
  chest ledge unreached by a child: the runs start on it), #105 (Barinade's approximations), #106
  (a written cape's light), #107 (the Flobbery's void-out: the C's, kept), #109 (`LOD_FRACTION` per
  pixel).
- **The credits** that play the long scarecrow's song (Phase 20's ending).
