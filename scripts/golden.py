"""Render regression for the spike behaviour: runs every headless case, hashes the output,
and records or checks the hashes.

    python scripts/golden.py record [--bin-dir target/<you>/release]
    python scripts/golden.py check  [--bin-dir target/<you>/release] [--only substr]

Images and traces are written to the git-ignored out/golden/ and stay local. Only the hashes
(golden/renders.sha256) are committed. PNGs are hashed on their decoded RGBA pixels and size,
so encoder settings don't matter; JSON traces and SRAM images ({sram}) are hashed as bytes.

The sandbox binary is `oot_sandbox` (spike 03-04's `oot_play` before the restructure); pass
--sandbox oot_play to run the old one.
"""

import argparse
import concurrent.futures as cf
import hashlib
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "out" / "golden"
HASHES = ROOT / "golden" / "renders.sha256"

# (case name, program, args). {sheet}, {trace}, {shot} expand to paths under out/golden/<case>.
# M is the sandbox with --mq-fixture (ADR 0099): the tests' Master Quest pack (`oot import
# --mq-fixture` writes it) and the preset's flags as its rooms have them. Its routes and places
# were made in those rooms.
S, V, M = "sandbox", "viewer", "mq"
CASES = [
    # Spike 03 course scripts.
    *[(f"course_{s}", S, ["--script", s, "--sheet", "{sheet}", "--trace", "{trace}"])
      for s in ["run-roll", "ledge", "pit", "stairs", "walls", "turn", "idle"]],
    ("course_run-roll_follow", S, ["--script", "run-roll", "--follow-camera", "--sheet", "{sheet}"]),
    ("course_run-roll_child", S, ["--script", "run-roll", "--child", "--sheet", "{sheet}", "--trace", "{trace}"]),
    ("course_wire", S, ["--script", "still", "--wire", "--screenshot", "{shot}"]),
    # Spike 04 milestones 3-7 on the course.
    *[(f"course_{s}", S, ["--script", s, "--sheet", "{sheet}", "--trace", "{trace}"])
      for s in ["climb50", "climb70", "climb100", "hang", "target", "parallel", "sword"]],
    ("course_hang_side", S, ["--script", "hang", "--view=-540,160,-420,-540,120,-700", "--sheet", "{sheet}"]),
    ("course_sword_child", S, ["--script", "sword", "--child", "--sheet", "{sheet}", "--trace", "{trace}"]),
    ("course_swim", S, ["--script", "swim", "--step", "8", "--sheet", "{sheet}", "--trace", "{trace}"]),
    ("course_platform", S, ["--script", "platform", "--step", "4", "--sheet", "{sheet}", "--trace", "{trace}"]),
    ("course_ik_on", S, ["--script", "ramp-stand", "--screenshot", "{shot}", "--trace", "{trace}"]),
    ("course_ik_off", S, ["--script", "ramp-stand", "--no-foot-ik", "--screenshot", "{shot}", "--trace", "{trace}"]),
    ("course_target_locked", S, ["--script", "target", "--frames", "10", "--screenshot", "{shot}"]),
    # Spike 04 milestone 1-2: Kokiri Forest and other scenes.
    ("spot04_forward", S, ["--scene", "spot04", "--script", "forward", "--sheet", "{sheet}", "--trace", "{trace}"]),
    ("spot04_tour", S, ["--scene", "spot04", "--script", "tour", "--sheet", "{sheet}", "--trace", "{trace}"]),
    ("spot04_child_forward", S, ["--scene", "spot04", "--child", "--script", "forward", "--sheet", "{sheet}", "--trace", "{trace}"]),
    ("spot04_tread", S, ["--scene", "spot04", "--child", "--at", "1230,-12,-130,0", "--script", "tread", "--step", "10",
                         "--sheet", "{sheet}", "--trace", "{trace}"]),
    *[(f"spot04_spawn{i}", S, ["--scene", "spot04", "--spawn", str(i), "--script", "still", "--width", "640", "--height", "360",
                               "--screenshot", "{shot}"]) for i in range(12)],
    ("spot04_follow_spawn0", S, ["--scene", "spot04", "--follow-camera", "--script", "still", "--screenshot", "{shot}"]),
    ("spot04_evening_target", S, ["--scene", "spot04", "--time", "19:00", "--target", "200", "--script", "still", "--screenshot", "{shot}"]),
    ("spot04_dawn", S, ["--scene", "spot04", "--time", "07:00", "--script", "still", "--screenshot", "{shot}"]),
    ("spot04_water_f8", S, ["--scene", "spot04", "--script", "idle", "--frames", "8", "--screenshot", "{shot}"]),
    ("spot04_water_f12", S, ["--scene", "spot04", "--script", "idle", "--frames", "12", "--screenshot", "{shot}"]),
    ("spot04_collision", S, ["--scene", "spot04", "--collision", "--script", "still", "--screenshot", "{shot}"]),
    ("spot04_view", S, ["--scene", "spot04", "--view", "400,300,1200,0,0,0", "--script", "still", "--screenshot", "{shot}"]),
    ("spot00_adult", S, ["--scene", "spot00", "--script", "still", "--screenshot", "{shot}"]),
    ("ydan_adult", S, ["--scene", "ydan", "--script", "still", "--screenshot", "{shot}"]),
    # GAME-02 milestone 4: the Deku Tree's mouth held open (EVENTCHKINF_05), and the Kokiri Forest
    # playthrough from Link's bed into the Deku Tree (entered by Play_Init: the HUD, the texts).
    ("spot04_treemouth_open", S, ["--scene", "spot04", "--spawn", "1", "--entrance", "--child", "--preset", "deku-tree-open",
                                  "--script", "idle", "--frames", "40", "--width", "640", "--height", "360", "--screenshot", "{shot}"]),
    ("playthrough", S, ["--entrance", "ENTR_LINKS_HOUSE_0", "--child", "--preset", "deku-tree-open", "--script", "playthrough",
                        "--trace", "{trace}"]),
    # GAME-03 milestone 2: a new save from Link's bed through the crawlspace, past the boulder,
    # to the Kokiri Sword's chest, opened.
    ("sword_chest", S, ["--entrance", "ENTR_LINKS_HOUSE_0", "--child", "--script", "sword-chest", "--trace", "{trace}"]),
    # GAME-03 milestone 3: a new save from Link's bed to the sword, 42 rupees, the Deku Shield
    # bought in the Kokiri shop, both worn, Mido's talk, and past him.
    ("mido_shop", S, ["--entrance", "ENTR_LINKS_HOUSE_0", "--child", "--script", "mido-shop", "--trace", "{trace}"]),
    # GAME-05 milestone 2: a Deku Baba's bite, then its stem cut, inside the Deku Tree.
    ("deku_baba", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-inside", "--script", "deku-baba", "--trace", "{trace}"]),
    # GAME-05 milestone 3a: a withered Deku Baba slashed and its stick taken, a Keese's dive
    # blocked with the shield and the Keese slashed, with the battle camera, inside the Deku Tree.
    ("combat", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-inside", "--script", "combat", "--trace", "{trace}"]),
    # GAME-05 milestone 3b: from a debug start in room 4, a Mad Scrub's nut bounced back off the
    # Deku Shield knocks it out of its flower, and it's caught and slashed, inside the Deku Tree.
    ("scrub", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-inside", "--script", "scrub", "--trace", "{trace}"]),
    # GAME-05 milestone 4a: from a debug start on room 0's top floor, the floor switch burns the
    # web over room 10's door, and Link goes through the sliding door, which bars behind him.
    ("shutter", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-inside", "--script", "shutter", "--trace", "{trace}"]),
    # GAME-05 milestone 4b: from a debug start by room 0's middle-floor golden torch (ten Deku
    # Sticks on C-Left, the torches lit), a stick lit at the torch burns the web over room 1's
    # door, and Link goes through the door into room 1.
    ("stick", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-sticks", "--script", "stick", "--trace", "{trace}"]),
    # GAME-05 milestone 4c: from a debug start on room 3's upper floor behind its push block, Link
    # pushes the block along the floor's channel and off its end into the pit (flag 0x10, the
    # chime), then goes down into the pit beside it and climbs onto it.
    ("push", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-inside", "--script", "push", "--trace", "{trace}"]),
    # GAME-05 milestone 5a: from a debug start in room 1 250 in front of its eye switch (the
    # slingshot on C-Right), Link takes the Fairy Slingshot out, aims in first person and shoots a
    # seed into the eye (flag 0x0C): the door to room 2 unbars, and he goes through it.
    ("slingshot", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-slingshot", "--script", "slingshot", "--trace", "{trace}"]),
    # GAME-05 milestone 5b-1: inside the Deku Tree with the slingshot owned but on no button,
    # Start opens the pause menu, the item page's cursor goes to the slingshot, C-Right equips it
    # (its icon flying to the button), R turns to the map page, Start closes the menu: the
    # trace and the game resumed with the slingshot on C-Right; then the run cut at frame 60
    # (the item page, the icon in flight) and at 82 (the map page).
    ("pause", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-slingshot-owned", "--script", "pause", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("pause_item", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-slingshot-owned", "--script", "pause", "--frames", "60", "--screenshot", "{shot}"]),
    ("pause_map", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-slingshot-owned", "--script", "pause", "--frames", "82", "--screenshot", "{shot}"]),
    # GAME-05 milestone 5b-2: inside the Deku Tree with the compass and 3F to 1F visited, Start, R
    # to the dungeon map page, the stick right onto the floors and up to 2F, Start: the trace and
    # the game resumed; then the run cut at frame 70 (1F: Link's head, room 0 pulsing, chest 3's
    # mark) and at 72 (2F, chest 1's mark).
    ("dungeon_map", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-compass", "--script", "dungeon-map", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("dungeon_map_1f", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-compass", "--script", "dungeon-map", "--frames", "70", "--screenshot", "{shot}"]),
    ("dungeon_map_2f", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-compass", "--script", "dungeon-map", "--frames", "72", "--screenshot", "{shot}"]),
    # GAME-05 milestone 5b-2: inside the Deku Tree with a quarter heart, the top floor's Deku
    # Baba's bite kills Link: the game over, No at "Would you like to save?", Yes at "Continue
    # playing?", the respawn: the trace and the game resumed; then the run cut at frame 170
    # ("GAME OVER" drawn), 191 (the save prompt) and 193 (the continue prompt).
    ("game_over", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-quarter-heart", "--script", "game-over", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("game_over_message", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-quarter-heart", "--script", "game-over", "--frames", "170", "--screenshot", "{shot}"]),
    ("game_over_save", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-quarter-heart", "--script", "game-over", "--frames", "191", "--screenshot", "{shot}"]),
    ("game_over_continue", M, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-quarter-heart", "--script", "game-over", "--frames", "193", "--screenshot", "{shot}"]),
    # GAME-05 milestone 5c: inside the Deku Tree, the slingshot onto C-Left from the pause menu,
    # B's save prompt, "Yes" (the save written to file 2 of an SRAM in memory, the menu closed),
    # then the console's reset loading file 2 back; the final SRAM image hashed ({sram}). The
    # prompt halfway in (69) and waiting on Yes (73).
    ("save", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-save", "--script", "save", "--trace", "{trace}", "--screenshot", "{shot}", "--sram", "{sram}"]),
    ("save_prompt_turn", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-save", "--script", "save", "--frames", "69", "--screenshot", "{shot}"]),
    ("save_prompt", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-save", "--script", "save", "--frames", "73", "--screenshot", "{shot}"]),
    # GAME-05 milestone 6a: Queen Gohma's room from its entrance's spawn: in, her intro, looked at
    # with the slingshot, the fight (a seed into her red eye, jump slashes, a seed on the ceiling),
    # her death and the heart container taken: the trace and the end; then the run cut at frame
    # 560 (her drop: the boss's title card) and 1430 (her death: her textures half erased, her
    # pieces, the room flashing blue).
    ("gohma", S, ["--entrance", "ENTR_DEKU_TREE_BOSS_0", "--child", "--preset", "deku-tree-gohma", "--script", "gohma", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("gohma_title", S, ["--entrance", "ENTR_DEKU_TREE_BOSS_0", "--child", "--preset", "deku-tree-gohma", "--script", "gohma", "--frames", "560", "--screenshot", "{shot}"]),
    ("gohma_decay", S, ["--entrance", "ENTR_DEKU_TREE_BOSS_0", "--child", "--preset", "deku-tree-gohma", "--script", "gohma", "--frames", "1419", "--screenshot", "{shot}"]),
    # GAME-05 milestone 6b: Queen Gohma's cleared room, before the blue warp she leaves: into it,
    # the float, the white fade out with the Kokiri Emerald, Kokiri Forest by blue warp and the
    # Deku Tree's emerald cutscene, part 1, to its terminator: the trace and the end; then the run
    # cut at frame 200 (Link in the warp's rays) and 700 (the Deku Tree's text).
    ("blue_warp", S, ["--entrance", "ENTR_DEKU_TREE_BOSS_0", "--child", "--preset", "deku-tree-gohma-cleared", "--script", "blue-warp", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("blue_warp_float", S, ["--entrance", "ENTR_DEKU_TREE_BOSS_0", "--child", "--preset", "deku-tree-gohma-cleared", "--script", "blue-warp", "--frames", "200", "--screenshot", "{shot}"]),
    ("blue_warp_forest", S, ["--entrance", "ENTR_DEKU_TREE_BOSS_0", "--child", "--preset", "deku-tree-gohma-cleared", "--script", "blue-warp", "--frames", "700", "--screenshot", "{shot}"]),
    # GAME-05 milestone 6c: room 9's debug start, the room cleared (its door to room 11 open):
    # through the door, onto room 11's floor (exit 2) and into Queen Gohma's room, standing in its
    # corridor: the trace and the end; then the run cut at frame 265 (Link through the door into
    # room 11).
    ("boss_room", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-slingshot", "--script", "boss-room", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("boss_room_door", S, ["--entrance", "ENTR_DEKU_TREE_0", "--child", "--preset", "deku-tree-slingshot", "--script", "boss-room", "--frames", "265", "--screenshot", "{shot}"]),
    # GAME-06 milestone 1a: Demo_Effect, Kokiri Forest's cutscene layers 6 (the emerald) and 4 (Farore).
    ("emerald", S, ["--entrance", "ENTR_KOKIRI_FOREST_0", "--child", "--preset", "deku-tree-dead", "--cutscene", "0xFFF2", "--script", "emerald", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("emerald_light", S, ["--entrance", "ENTR_KOKIRI_FOREST_0", "--child", "--preset", "deku-tree-dead", "--cutscene", "0xFFF2", "--script", "emerald", "--frames", "885", "--screenshot", "{shot}"]),
    ("emerald_floats", S, ["--entrance", "ENTR_KOKIRI_FOREST_0", "--child", "--preset", "deku-tree-dead", "--cutscene", "0xFFF2", "--script", "emerald", "--frames", "1100", "--screenshot", "{shot}"]),
    ("farore", S, ["--entrance", "ENTR_KOKIRI_FOREST_0", "--child", "--preset", "deku-tree-dead", "--cutscene", "0xFFF0", "--script", "idle", "--frames", "30", "--screenshot", "{shot}"]),
    # GAME-06 milestone 1b: the creation, the chain's parts 2 to 9 from the cutscene map's layer 5
    # to Kokiri Forest's entrance 11: the trace and the end; then three parts from their debug
    # starts: the goddesses' blue rain (the cutscene map's layer 4, frame 210), Din's rocks
    # (Gerudo Valley's layer 5, frame 75), Nayru's light rings (Death Mountain Trail's layer 4,
    # frame 107).
    ("creation", S, ["--entrance", "ENTR_CUTSCENE_MAP_0", "--child", "--preset", "deku-tree-dead", "--cutscene", "0xFFF1", "--script", "creation", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("creation_rain", S, ["--entrance", "ENTR_CUTSCENE_MAP_0", "--child", "--preset", "deku-tree-dead", "--cutscene", "0xFFF0", "--script", "idle", "--frames", "210", "--screenshot", "{shot}"]),
    ("creation_rocks", S, ["--entrance", "ENTR_GERUDO_VALLEY_0", "--child", "--preset", "deku-tree-dead", "--cutscene", "0xFFF1", "--script", "idle", "--frames", "75", "--screenshot", "{shot}"]),
    ("creation_nayru", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_0", "--child", "--preset", "deku-tree-dead", "--cutscene", "0xFFF0", "--script", "idle", "--frames", "107", "--screenshot", "{shot}"]),
    # GAME-06 milestone 2: out of the forest, from ENTR_KOKIRI_FOREST_11 (where the chain leaves
    # Link): Mido's talk, the Lost Woods' bridge (Saria, the Fairy Ocarina), Hyrule Field's intro,
    # the owl's talk and flight: the trace and the end; then the run cut at frame 1800 (Saria and
    # Link on the bridge), 2000 (the ocarina held out) and 3800 (the owl talking).
    ("farewell", S, ["--entrance", "ENTR_KOKIRI_FOREST_11", "--child", "--preset", "deku-tree-dead", "--script", "farewell", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("farewell_bridge", S, ["--entrance", "ENTR_KOKIRI_FOREST_11", "--child", "--preset", "deku-tree-dead", "--script", "farewell", "--frames", "1800", "--screenshot", "{shot}"]),
    ("farewell_ocarina", S, ["--entrance", "ENTR_KOKIRI_FOREST_11", "--child", "--preset", "deku-tree-dead", "--script", "farewell", "--frames", "2000", "--screenshot", "{shot}"]),
    ("farewell_owl", S, ["--entrance", "ENTR_KOKIRI_FOREST_11", "--child", "--preset", "deku-tree-dead", "--script", "farewell", "--frames", "3800", "--screenshot", "{shot}"]),
    # GAME-06 milestone 3: the clock, Hyrule Field from 17:00 to the night.
    ("dusk", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "deku-tree-dead", "--time", "17:00", "--script", "dusk", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("dusk_sunset", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "deku-tree-dead", "--time", "17:00", "--script", "dusk", "--frames", "150", "--screenshot", "{shot}"]),
    ("dusk_bridge", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "deku-tree-dead", "--time", "17:00", "--script", "dusk", "--frames", "350", "--screenshot", "{shot}"]),
    # GAME-06 milestone 4: Hyrule Field by day (a Peahat fought, Castle Town's entrance) and at
    # 20:00 (Stalchildren fought, the owl at Kakariko's stairs, the village).
    ("field", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "deku-tree-dead", "--script", "field", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("field_peahat", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "deku-tree-dead", "--script", "field", "--frames", "330", "--screenshot", "{shot}"]),
    ("field_night", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "deku-tree-dead", "--time", "20:00", "--script", "field-night", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("field_night_fight", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "deku-tree-dead", "--time", "20:00", "--script", "field-night", "--frames", "80", "--screenshot", "{shot}"]),
    # GAME-07 milestone 1: Castle Town by day, from its entrance into the market, a townsman's
    # and Malon's talks, out to the castle's road and its intro (gHyruleCastleIntroCs): the trace
    # and the end; then the run cut at frame 380 (the townsman's text), 860 (Malon's) and 1120
    # (the castle's intro).
    ("market", S, ["--entrance", "ENTR_MARKET_ENTRANCE_DAY_0", "--child", "--preset", "deku-tree-dead", "--script", "market", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("market_townsman", S, ["--entrance", "ENTR_MARKET_ENTRANCE_DAY_0", "--child", "--preset", "deku-tree-dead", "--script", "market", "--frames", "380", "--screenshot", "{shot}"]),
    ("market_malon", S, ["--entrance", "ENTR_MARKET_ENTRANCE_DAY_0", "--child", "--preset", "deku-tree-dead", "--script", "market", "--frames", "860", "--screenshot", "{shot}"]),
    ("market_castle", S, ["--entrance", "ENTR_MARKET_ENTRANCE_DAY_0", "--child", "--preset", "deku-tree-dead", "--script", "market", "--frames", "1120", "--screenshot", "{shot}"]),
    # GAME-07 milestone 2: Hyrule Castle's grounds with the Cucco (castle-cucco): Talon shown it and
    # run home (by night now), two crates pushed into the moat, up them and through the drain into
    # the guards' courtyard (its circle, CIRCLE(WAVE, BLACK, FAST), opening).
    ("castle", S, ["--entrance", "ENTR_HYRULE_CASTLE_0", "--child", "--preset", "castle-cucco", "--script", "castle", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("castle_talon", S, ["--entrance", "ENTR_HYRULE_CASTLE_0", "--child", "--preset", "castle-cucco", "--script", "castle", "--frames", "3267", "--screenshot", "{shot}"]),
    ("castle_crate", S, ["--entrance", "ENTR_HYRULE_CASTLE_0", "--child", "--preset", "castle-cucco", "--script", "castle", "--frames", "4378", "--screenshot", "{shot}"]),
    ("castle_drain", S, ["--entrance", "ENTR_HYRULE_CASTLE_0", "--child", "--preset", "castle-cucco", "--script", "castle", "--frames", "4997", "--screenshot", "{shot}"]),
    ("castle_wave", S, ["--entrance", "ENTR_HYRULE_CASTLE_0", "--child", "--preset", "castle-cucco", "--script", "castle", "--frames", "5074", "--screenshot", "{shot}"]),
    # The same, caught (castle-egg): "Hey you!" (0x702D), the starburst circle shutting and the
    # throw-out by the gate (ENTR_HYRULE_CASTLE_4) opening.
    ("castle_caught", S, ["--entrance", "ENTR_HYRULE_CASTLE_0", "--child", "--preset", "castle-egg", "--script", "castle-caught", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("castle_caught_shut", S, ["--entrance", "ENTR_HYRULE_CASTLE_0", "--child", "--preset", "castle-egg", "--script", "castle-caught", "--frames", "1439", "--screenshot", "{shot}"]),
    ("castle_caught_open", S, ["--entrance", "ENTR_HYRULE_CASTLE_0", "--child", "--preset", "castle-egg", "--script", "castle-caught", "--frames", "1465", "--screenshot", "{shot}"]),
    # GAME-07 milestone 3: the ocarina in Hyrule Field at 18:30 (ocarina-songs): Saria's Song (Navi
    # calls, Saria talks), the Sun's Song (the clock run to dawn), and the Song of Storms at the
    # fairy spot (Shot_Sun's fairy); then the run cut at frame 95 (the staff's notes), 140 (Saria's
    # Song's leaves, "You played"), 560 (the Sun's Song's light) and 880 (the storm's rain).
    ("ocarina", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "ocarina-songs", "--time", "18:30", "--script", "ocarina", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ocarina_staff", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "ocarina-songs", "--time", "18:30", "--script", "ocarina", "--frames", "95", "--screenshot", "{shot}"]),
    ("ocarina_saria", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "ocarina-songs", "--time", "18:30", "--script", "ocarina", "--frames", "140", "--screenshot", "{shot}"]),
    ("ocarina_sun", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "ocarina-songs", "--time", "18:30", "--script", "ocarina", "--frames", "560", "--screenshot", "{shot}"]),
    ("ocarina_storm", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "ocarina-songs", "--time", "18:30", "--script", "ocarina", "--frames", "880", "--screenshot", "{shot}"]),
    # GAME-07 milestone 4: from the castle's drain into the guards' courtyard (castle-courtyard), past
    # the patrols unseen, Zelda's talk through the legend and the window to her letter, Impa's
    # lullaby (a wrong note, then right) and her goodbye in Hyrule Field (ENTR_HYRULE_FIELD_17); then
    # the run cut at frame 900 (the patrols), 7100 (Zelda's talk), 10600 (Ganondorf at the window),
    # 12200 (the letter), 13300 (Impa's lesson) and 14200 (Impa in the field).
    ("zelda", S, ["--entrance", "ENTR_CASTLE_COURTYARD_GUARDS_DAY_0", "--child", "--preset", "castle-courtyard", "--script", "zelda", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("zelda_patrols", S, ["--entrance", "ENTR_CASTLE_COURTYARD_GUARDS_DAY_0", "--child", "--preset", "castle-courtyard", "--script", "zelda", "--frames", "900", "--screenshot", "{shot}"]),
    ("zelda_talk", S, ["--entrance", "ENTR_CASTLE_COURTYARD_GUARDS_DAY_0", "--child", "--preset", "castle-courtyard", "--script", "zelda", "--frames", "4204", "--screenshot", "{shot}"]),
    ("zelda_ganondorf", S, ["--entrance", "ENTR_CASTLE_COURTYARD_GUARDS_DAY_0", "--child", "--preset", "castle-courtyard", "--script", "zelda", "--frames", "7704", "--screenshot", "{shot}"]),
    ("zelda_letter", S, ["--entrance", "ENTR_CASTLE_COURTYARD_GUARDS_DAY_0", "--child", "--preset", "castle-courtyard", "--script", "zelda", "--frames", "9304", "--screenshot", "{shot}"]),
    ("zelda_lullaby", S, ["--entrance", "ENTR_CASTLE_COURTYARD_GUARDS_DAY_0", "--child", "--preset", "castle-courtyard", "--script", "zelda", "--frames", "10404", "--screenshot", "{shot}"]),
    ("zelda_impa", S, ["--entrance", "ENTR_CASTLE_COURTYARD_GUARDS_DAY_0", "--child", "--preset", "castle-courtyard", "--script", "zelda", "--frames", "11304", "--screenshot", "{shot}"]),
    # GAME-07 milestone 5: Kakariko (Route::Kakariko): its intro, three cuccos carried to Anju's pen
    # (the third glided off the low roof), the letter shown to the gate guard and the gate opened.
    ("kakariko", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "kakariko-letter", "--script", "kakariko", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("kakariko_carry", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "kakariko-letter", "--script", "kakariko", "--frames", "569", "--screenshot", "{shot}"]),
    ("kakariko_throw", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "kakariko-letter", "--script", "kakariko", "--frames", "891", "--screenshot", "{shot}"]),
    ("kakariko_glide", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "kakariko-letter", "--script", "kakariko", "--frames", "2261", "--screenshot", "{shot}"]),
    ("kakariko_gate", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "kakariko-letter", "--script", "kakariko", "--frames", "4123", "--screenshot", "{shot}"]),
    # GAME-07 milestone 6: the graveyard (Route::Graveyard) at 18:30: its intro, a dig with Dampé, the
    # lullaby at the royal tomb (its gravestone blown up), the tomb's Keese and door, past the ReDeads
    # to the wall, the Sun's Song taught and its chain back, the song at the ReDeads.
    ("graveyard", S, ["--entrance", "ENTR_GRAVEYARD_0", "--child", "--preset", "graveyard-lullaby", "--time", "18:30", "--script", "graveyard", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("graveyard_dig", S, ["--entrance", "ENTR_GRAVEYARD_0", "--child", "--preset", "graveyard-lullaby", "--time", "18:30", "--script", "graveyard", "--frames", "858", "--screenshot", "{shot}"]),
    ("graveyard_tomb", S, ["--entrance", "ENTR_GRAVEYARD_0", "--child", "--preset", "graveyard-lullaby", "--time", "18:30", "--script", "graveyard", "--frames", "1920", "--screenshot", "{shot}"]),
    ("graveyard_keese", S, ["--entrance", "ENTR_GRAVEYARD_0", "--child", "--preset", "graveyard-lullaby", "--time", "18:30", "--script", "graveyard", "--frames", "3405", "--screenshot", "{shot}"]),
    ("graveyard_lesson", S, ["--entrance", "ENTR_GRAVEYARD_0", "--child", "--preset", "graveyard-lullaby", "--time", "18:30", "--script", "graveyard", "--frames", "6060", "--screenshot", "{shot}"]),
    # GAME-08 milestone 1: the meadow (Route::Meadow) from the Lost Woods' entrance with the letter: the
    # owl, the woods' right turns, the Wolfos killed and its gate sunk, three Mad Scrubs bounced and
    # killed, the maze and the ramp, Saria's lesson and Saria's Song.
    ("meadow", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "graveyard-sun", "--script", "meadow", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("meadow_woods", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "graveyard-sun", "--script", "meadow", "--frames", "1300", "--screenshot", "{shot}"]),
    ("meadow_wolfos", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "graveyard-sun", "--script", "meadow", "--frames", "2601", "--screenshot", "{shot}"]),
    ("meadow_scrub", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "graveyard-sun", "--script", "meadow", "--frames", "3446", "--screenshot", "{shot}"]),
    ("meadow_saria", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "graveyard-sun", "--script", "meadow", "--frames", "4949", "--screenshot", "{shot}"]),
    # GAME-08 milestone 2: the Lost Woods' Skull Kids and target scrub (Route::LostWoods) with Saria's
    # Song and the slingshot: Saria's Song on room 9's stump (his "You know Saria's Song"), the
    # target's bullseye (the score's 100), the target scrub up in its camera (4140), the memory
    # game's staff with the two Skull Kids on their stumps, and the third round's heart piece.
    ("lost_woods", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "meadow-saria", "--script", "lost-woods", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("lost_woods_stump", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "meadow-saria", "--script", "lost-woods", "--frames", "480", "--screenshot", "{shot}"]),
    ("lost_woods_target", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "meadow-saria", "--script", "lost-woods", "--frames", "1089", "--screenshot", "{shot}"]),
    ("lost_woods_scrub", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "meadow-saria", "--script", "lost-woods", "--frames", "1319", "--screenshot", "{shot}"]),
    ("lost_woods_game", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "meadow-saria", "--script", "lost-woods", "--frames", "1999", "--screenshot", "{shot}"]),
    # GAME-08 milestone 3, step (a): Lon Lon Ranch.
    ("ranch", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "lost-woods-games", "--script", "ranch", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ranch_malon", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "lost-woods-games", "--script", "ranch", "--frames", "880", "--screenshot", "{shot}"]),
    ("ranch_song", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "lost-woods-games", "--script", "ranch", "--frames", "2000", "--screenshot", "{shot}"]),
    ("ranch_foal", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "lost-woods-games", "--script", "ranch", "--frames", "2290", "--screenshot", "{shot}"]),
    # GAME-08 milestone 3, step (b): Talon's house.
    ("ranch_cucco_game", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "lost-woods-games", "--script", "ranch", "--frames", "4743", "--screenshot", "{shot}"]),
    ("ranch_milk", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "lost-woods-games", "--script", "ranch", "--frames", "5623", "--screenshot", "{shot}"]),
    # GAME-09 milestone 1: Dodongo's Cavern's entrance with the bracelet and bombs (cavern-bombs):
    # the west Bomb Flower carried to the entrance wall, its blast, the cavern's opening; a bomb
    # out of the bag by the east flower.
    ("bombs", S, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-bombs", "--script", "bombs", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("bombs_carry", S, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-bombs", "--script", "bombs", "--frames", "150", "--screenshot", "{shot}"]),
    ("bombs_blast", S, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-bombs", "--script", "bombs", "--frames", "250", "--screenshot", "{shot}"]),
    ("bombs_opening", S, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-bombs", "--script", "bombs", "--frames", "330", "--screenshot", "{shot}"]),
    ("bombs_bomb", S, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-bombs", "--script", "bombs", "--frames", "505", "--screenshot", "{shot}"]),
    # GAME-09 milestone 2: Darunia (ranch-epona, Goron City's bottom floor): the lullaby at his
    # door, the door rising, Saria's Song and his dance, the bracelet; the boulder (goron-bracelet,
    # a debug start on the cliff above Dodongo's Cavern): the Bomb Flower thrown down onto it
    # (one-point 4180), its blast.
    ("darunia", S, ["--entrance", "ENTR_GORON_CITY_2", "--child", "--preset", "ranch-epona", "--script", "darunia", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("darunia_door", S, ["--entrance", "ENTR_GORON_CITY_2", "--child", "--preset", "ranch-epona", "--script", "darunia", "--frames", "300", "--screenshot", "{shot}"]),
    ("darunia_dance", S, ["--entrance", "ENTR_GORON_CITY_2", "--child", "--preset", "ranch-epona", "--script", "darunia", "--frames", "1300", "--screenshot", "{shot}"]),
    ("boulder", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_1", "--child", "--preset", "goron-bracelet", "--script", "boulder", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("boulder_throw", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_1", "--child", "--preset", "goron-bracelet", "--script", "boulder", "--frames", "118", "--screenshot", "{shot}"]),
    ("boulder_blast", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_1", "--child", "--preset", "goron-bracelet", "--script", "boulder", "--frames", "208", "--screenshot", "{shot}"]),
    # GAME-09 milestone 3: Dodongo's Cavern's runs, each a debug start. The island's flower, the pit's boulder and the
    # shortcut pillar to the upper level (cavern-lobby), the ride; the bomb bag's chest
    # (cavern-loop); the skull's eyes and jaw from the bridge (cavern-bomb-bag), the jaw opening;
    # the gravestone, door 20 and the fall to King Dodongo (cavern-jaw), the pull. And the sword's
    # trail (EffectBlure) mid-slash on the course.
    ("cavern_pillar", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-lobby", "--script", "pillar", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("cavern_pillar_ride", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-lobby", "--script", "pillar", "--frames", "709", "--screenshot", "{shot}"]),
    ("cavern_bomb_bag", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-loop", "--script", "bomb-bag", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("cavern_skull", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-bomb-bag", "--script", "skull", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("cavern_skull_jaw", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "cavern-bomb-bag", "--script", "skull", "--frames", "360", "--screenshot", "{shot}"]),
    ("cavern_gravestone", M, ["--entrance", "ENTR_DODONGOS_CAVERN_1", "--child", "--preset", "cavern-jaw", "--script", "gravestone", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("cavern_gravestone_pull", M, ["--entrance", "ENTR_DODONGOS_CAVERN_1", "--child", "--preset", "cavern-jaw", "--script", "gravestone", "--frames", "100", "--screenshot", "{shot}"]),
    ("course_sword_trail", S, ["--script", "sword", "--frames", "8", "--screenshot", "{shot}"]),
    # GAME-09 milestone 4: King Dodongo's room. The floor bombed, the drop and his intro (the trace;
    # his roar with the title card); after his defeat the heart, the warp and the Goron's Ruby's
    # cutscene to the trail's spawn 5 (the trace; the cleared room with the warp; Darunia giving
    # the Ruby).
    ("kingdodongo", S, ["--entrance", "ENTR_DODONGOS_CAVERN_BOSS_0", "--child", "--preset", "cavern-boss", "--script", "kingdodongo", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("kingdodongo_title", S, ["--entrance", "ENTR_DODONGOS_CAVERN_BOSS_0", "--child", "--preset", "cavern-boss", "--script", "kingdodongo", "--frames", "680", "--screenshot", "{shot}"]),
    ("ruby", S, ["--entrance", "ENTR_DODONGOS_CAVERN_BOSS_0", "--child", "--preset", "cavern-boss-beaten", "--script", "ruby", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ruby_warp", S, ["--entrance", "ENTR_DODONGOS_CAVERN_BOSS_0", "--child", "--preset", "cavern-boss-beaten", "--script", "ruby", "--frames", "30", "--screenshot", "{shot}"]),
    ("ruby_jewel", S, ["--entrance", "ENTR_DODONGOS_CAVERN_BOSS_0", "--child", "--preset", "cavern-boss-beaten", "--script", "ruby", "--frames", "2400", "--screenshot", "{shot}"]),
    # GAME-09 milestone 6: the summit, the Great Fairy and magic.
    ("fairy_wall", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_4", "--child", "--preset", "goron-ruby", "--script", "fairy-wall", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("fairy_wall_blast", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_4", "--child", "--preset", "goron-ruby", "--script", "fairy-wall", "--frames", "108", "--screenshot", "{shot}"]),
    ("great_fairy", S, ["--entrance", "ENTR_GREAT_FAIRYS_FOUNTAIN_MAGIC_0", "--child", "--preset", "fairy-fountain", "--script", "great-fairy", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("great_fairy_appear", S, ["--entrance", "ENTR_GREAT_FAIRYS_FOUNTAIN_MAGIC_0", "--child", "--preset", "fairy-fountain", "--script", "great-fairy", "--frames", "650", "--screenshot", "{shot}"]),
    ("great_fairy_warp", S, ["--entrance", "ENTR_GREAT_FAIRYS_FOUNTAIN_MAGIC_0", "--child", "--preset", "fairy-fountain", "--script", "great-fairy", "--frames", "1250", "--screenshot", "{shot}"]),
    ("great_fairy_meter", S, ["--entrance", "ENTR_GREAT_FAIRYS_FOUNTAIN_MAGIC_0", "--child", "--preset", "fairy-fountain", "--script", "great-fairy", "--frames", "1950", "--screenshot", "{shot}"]),
    ("summit_owl", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_4", "--child", "--preset", "fairy-magic", "--script", "summit-owl", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("summit_owl_flight", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_4", "--child", "--preset", "fairy-magic", "--script", "summit-owl", "--frames", "800", "--screenshot", "{shot}"]),
    ("summit_spin", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_4", "--child", "--preset", "fairy-magic", "--at=-179,3314,-4365,5097", "--script", "spin", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("summit_spin_charge", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_4", "--child", "--preset", "fairy-magic", "--at=-179,3314,-4365,5097", "--script", "spin", "--frames", "70", "--screenshot", "{shot}"]),
    ("summit_spin_trail", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_4", "--child", "--preset", "fairy-magic", "--at=-179,3314,-4365,5097", "--script", "spin", "--frames", "82", "--screenshot", "{shot}"]),
    # GAME-09 milestone 5: the rest of Dodongo's Cavern.
    ("falling_stairs", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "fairy-magic", "--script", "falling-stairs", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("falling_stairs_chain", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "fairy-magic", "--script", "falling-stairs", "--frames", "150", "--screenshot", "{shot}"]),
    ("falling_stairs_fall", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "fairy-magic", "--script", "falling-stairs", "--frames", "300", "--screenshot", "{shot}"]),
    ("silver_rupees", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "fairy-magic", "--script", "silver-rupees", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("silver_rupees_door", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "fairy-magic", "--script", "silver-rupees", "--frames", "160", "--screenshot", "{shot}"]),
    ("shield_chest", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "mq:cavern-stairs", "--script", "shield-chest", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("shield_chest_pulled", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "mq:cavern-stairs", "--script", "shield-chest", "--frames", "160", "--screenshot", "{shot}"]),
    ("time_blocks", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "mq:cavern-song-of-time", "--script", "time-blocks", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("time_blocks_warp", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "mq:cavern-song-of-time", "--script", "time-blocks", "--frames", "222", "--screenshot", "{shot}"]),
    # GAME-10 milestone 1: the bottle run (Zora's Domain's shallows): the milk drunk, a fish caught, let out.
    ("bottle", S, ["--entrance", "ENTR_ZORAS_DOMAIN_0", "--child", "--preset", "zora-bottle", "--script", "bottle", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("bottle_drink", S, ["--entrance", "ENTR_ZORAS_DOMAIN_0", "--child", "--preset", "zora-bottle", "--script", "bottle", "--frames", "90", "--screenshot", "{shot}"]),
    ("bottle_catch", S, ["--entrance", "ENTR_ZORAS_DOMAIN_0", "--child", "--preset", "zora-bottle", "--script", "bottle", "--frames", "577", "--screenshot", "{shot}"]),
    # GAME-10 milestones 2 and 3: the lullaby at Zora's River's falls into the Domain; Ruto's letter
    # to King Zora; a fish for Lord Jabu-Jabu.
    ("zoras_river", S, ["--entrance", "ENTR_ZORAS_RIVER_2", "--child", "--preset", "fairy-magic", "--script", "zoras-river", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("zoras_river_falls", S, ["--entrance", "ENTR_ZORAS_RIVER_2", "--child", "--preset", "fairy-magic", "--script", "zoras-river", "--frames", "320", "--screenshot", "{shot}"]),
    ("zoras_river_jump", S, ["--entrance", "ENTR_ZORAS_RIVER_2", "--child", "--preset", "fairy-magic", "--script", "zoras-river", "--frames", "406", "--screenshot", "{shot}"]),
    ("king_zora", S, ["--entrance", "ENTR_ZORAS_DOMAIN_1", "--child", "--preset", "zora-letter", "--script", "king-zora", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("king_zora_mweep", S, ["--entrance", "ENTR_ZORAS_DOMAIN_1", "--child", "--preset", "zora-letter", "--script", "king-zora", "--frames", "1000", "--screenshot", "{shot}"]),
    ("jabu_fish", S, ["--entrance", "ENTR_ZORAS_FOUNTAIN_2", "--child", "--preset", "jabu-fish", "--script", "jabu-fish", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_fish_inhale", S, ["--entrance", "ENTR_ZORAS_FOUNTAIN_2", "--child", "--preset", "jabu-fish", "--script", "jabu-fish", "--frames", "500", "--screenshot", "{shot}"]),
    # GAME-10 milestone 4: Jabu-Jabu's Belly (Master Quest): room 0's cow (the slingshot equipped,
    # the shot, door 1), room 1's elevator (on it, down, under the wall, the yellow switch), room
    # 14's chest, door 14 after it; room 2's walls on their own bones (SDC_JABU_JABU's segment 0x0D).
    ("jabu_cow", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-jabu", "--script", "jabu-cow", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_cow_shot", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-jabu", "--script", "jabu-cow", "--frames", "175", "--screenshot", "{shot}"]),
    ("jabu_elevator", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-room-1", "--script", "jabu-elevator", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_elevator_ride", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-room-1", "--script", "jabu-elevator", "--frames", "300", "--screenshot", "{shot}"]),
    ("jabu_boomerang", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "mq:jabu-room-14", "--script", "jabu-boomerang", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_door_14", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-boomerang", "--script", "jabu-door-14", "--trace", "{trace}"]),
    ("jabu_room2_walls", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "mq:jabu-room-14", "--room", "2", "--at=0,-340,-2560,-32768", "--script", "still", "--frames", "45", "--screenshot", "{shot}"]),
    ("jabu_ruto", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-boomerang", "--script", "jabu-ruto", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_ruto_meeting", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-boomerang", "--script", "jabu-ruto", "--frames", "400", "--screenshot", "{shot}"]),
    ("jabu_web", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-room-7", "--script", "jabu-web", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_crystal", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-crystal", "--script", "jabu-crystal", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_tentacle_gray", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "mq:jabu-web", "--room", "9", "--at=1120,-340,-4683,16384", "--script", "still", "--frames", "60", "--screenshot", "{shot}"]),
    # GAME-10 milestone 6: Barinade's intro (the run, and a shot mid-intro), his fight's start re-entered,
    # and the Sapphire's run (the run, a shot in Ruto's warp, one in the fountain's cutscene).
    ("barinade", S, ["--entrance", "ENTR_JABU_JABU_BOSS_0", "--child", "--preset", "jabu-barinade", "--script", "barinade", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("barinade_intro", S, ["--entrance", "ENTR_JABU_JABU_BOSS_0", "--child", "--preset", "jabu-barinade", "--script", "barinade", "--frames", "300", "--screenshot", "{shot}"]),
    ("barinade_fight", S, ["--entrance", "ENTR_JABU_JABU_BOSS_0", "--child", "--preset", "barinade-fight", "--script", "still", "--frames", "240", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("sapphire", S, ["--entrance", "ENTR_JABU_JABU_BOSS_0", "--child", "--preset", "barinade-beaten", "--script", "sapphire", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("sapphire_ruto", S, ["--entrance", "ENTR_JABU_JABU_BOSS_0", "--child", "--preset", "barinade-beaten", "--script", "sapphire", "--frames", "700", "--screenshot", "{shot}"]),
    ("sapphire_fountain", S, ["--entrance", "ENTR_JABU_JABU_BOSS_0", "--child", "--preset", "barinade-beaten", "--script", "sapphire", "--frames", "1600", "--screenshot", "{shot}"]),
    # GAME-10 milestone 7: Zelda's escape (the run; shots of Zelda and Impa riding out and of the
    # ocarina sinking in the moat) and the Ocarina of Time (the run; shots of the dive and of the
    # Temple of Time's lesson).
    ("zelda_escape", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "zora-sapphire", "--script", "zelda-escape", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("zelda_escape_riders", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "zora-sapphire", "--script", "zelda-escape", "--frames", "900", "--screenshot", "{shot}"]),
    ("zelda_escape_moat", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "zora-sapphire", "--script", "zelda-escape", "--frames", "1000", "--screenshot", "{shot}"]),
    ("ocarina_of_time", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "zelda-fled", "--script", "ocarina-of-time", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ocarina_of_time_dive", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "zelda-fled", "--script", "ocarina-of-time", "--frames", "250", "--screenshot", "{shot}"]),
    ("ocarina_of_time_temple", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "zelda-fled", "--script", "ocarina-of-time", "--frames", "1300", "--screenshot", "{shot}"]),
    # GAME-10 milestone 8: Ruto carried onto room 3's blue switch (the run), carried to room 6 and
    # thrown onto Big Octo's platform (the run; a shot of the descent with Big Octo), Big Octo's
    # fight's start re-entered, room 6's Bari dropped and room 12's Tailpasarans risen (Link near).
    ("jabu_switch", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-room-7", "--script", "jabu-switch", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_octo", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-room-7", "--script", "jabu-octo", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_octo_platform", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-room-7", "--script", "jabu-octo", "--frames", "2160", "--screenshot", "{shot}"]),
    ("jabu_big_octo", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "jabu-big-octo", "--room", "6", "--at=-1130,-1025,-3500,-10136", "--script", "still", "--frames", "120", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("jabu_bari", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "mq:jabu-web", "--room", "6", "--at=-1360,80,-2560,0", "--script", "still", "--frames", "150", "--screenshot", "{shot}"]),
    ("jabu_tailpasaran", M, ["--entrance", "ENTR_JABU_JABU_0", "--child", "--preset", "mq:jabu-web", "--room", "12", "--at=-660,-340,-5450,-32768", "--script", "still", "--frames", "150", "--screenshot", "{shot}"]),
    ("frogs", S, ["--entrance", "ENTR_ZORAS_RIVER_0", "--child", "--preset", "ocarina-c", "--script", "frogs", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("frogs_game", S, ["--entrance", "ENTR_ZORAS_RIVER_0", "--child", "--preset", "ocarina-c", "--script", "frogs", "--frames", "3650", "--screenshot", "{shot}"]),
    ("bonooru", S, ["--entrance", "ENTR_LAKE_HYLIA_0", "--child", "--preset", "ocarina-c", "--script", "bonooru", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("bonooru_recording", S, ["--entrance", "ENTR_LAKE_HYLIA_0", "--child", "--preset", "ocarina-c", "--script", "bonooru", "--frames", "250", "--screenshot", "{shot}"]),
    # GAME-11 milestone 1: the Master Sword pulled (the child holding it in the cutscene, the adult's
    # arrival) and put back (the adult on the pedestal, the child's arrival).
    ("master_sword_pull", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "master-sword", "--script", "master-sword-pull", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("master_sword_pull_cs", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "master-sword", "--script", "master-sword-pull", "--frames", "142", "--screenshot", "{shot}"]),
    ("master_sword_back", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_2", "--child", "--preset", "master-sword-adult", "--script", "master-sword-back", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("master_sword_back_adult", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_2", "--child", "--preset", "master-sword-adult", "--script", "master-sword-back", "--frames", "112", "--screenshot", "{shot}"]),
    # GAME-11 milestone 2: the Door of Time to the Chamber of the Sages and out (five runs chained by
    # presets; the stones over the altar, Ganondorf, the Chamber, Sheik, the ruined market), and
    # Rauru fading in on the Chamber's layer 6 (type 2, translucent).
    ("door_of_time", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "ocarina-of-time", "--script", "door-of-time", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("door_of_time_stones", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "ocarina-of-time", "--script", "door-of-time", "--frames", "1000", "--screenshot", "{shot}"]),
    ("first_pull", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "door-of-time", "--script", "first-pull", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("first_pull_ganondorf", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "door-of-time", "--script", "first-pull", "--frames", "1500", "--screenshot", "{shot}"]),
    ("first_pull_chamber", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "door-of-time", "--script", "first-pull", "--frames", "4400", "--screenshot", "{shot}"]),
    ("awakening", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_4", "--child", "--preset", "light-medallion", "--script", "awakening", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("awakening_sheik", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_4", "--child", "--preset", "light-medallion", "--script", "awakening", "--frames", "1100", "--screenshot", "{shot}"]),
    ("temple_exit", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "adult-awake", "--script", "temple-exit", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ruins", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_EXTERIOR_DAY_1", "--child", "--preset", "adult-awake", "--script", "ruins", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ruins_market", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_EXTERIOR_DAY_1", "--child", "--preset", "adult-awake", "--script", "ruins", "--frames", "600", "--screenshot", "{shot}"]),
    ("chamber_rauru_fade", S, ["--entrance", "ENTR_CHAMBER_OF_THE_SAGES_0", "--child", "--preset", "adult-awake", "--cutscene", "0xFFF2", "--script", "still", "--frames", "25", "--screenshot", "{shot}"]),
    # GAME-11 milestone 3: Sheik's Prelude (a debug start with EVENTCHKINF_48), the sword put back and
    # pulled again in the story, the Prelude's warp (Link gone in its white-out).
    ("prelude", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "prelude", "--script", "prelude", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("prelude_sheik", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "prelude", "--script", "prelude", "--frames", "1300", "--screenshot", "{shot}"]),
    ("sword_back", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "prelude-learned", "--script", "sword-back", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("sword_again", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_2", "--child", "--preset", "child-again", "--script", "sword-again", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("prelude_warp", S, ["--entrance", "ENTR_HYRULE_FIELD_7", "--child", "--preset", "prelude-learned", "--script", "prelude-warp", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("prelude_warp_white", S, ["--entrance", "ENTR_HYRULE_FIELD_7", "--child", "--preset", "prelude-learned", "--script", "prelude-warp", "--frames", "240", "--screenshot", "{shot}"]),
    # GAME-12 milestone 1: riding Epona.
    ("ride_epona", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "adult-awake", "--script", "ride-epona", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ride_epona_jump", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "adult-awake", "--script", "ride-epona", "--frames", "583", "--screenshot", "{shot}"]),
    ("field_ride", S, ["--entrance", "ENTR_HYRULE_FIELD_6", "--child", "--preset", "epona", "--script", "field-ride", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("field_ride_ramp", S, ["--entrance", "ENTR_HYRULE_FIELD_6", "--child", "--preset", "epona", "--script", "field-ride", "--frames", "480", "--screenshot", "{shot}"]),
    # GAME-12 milestone 2: Ingo, the rental and the races.
    ("ingo_rental", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "adult-awake", "--script", "ingo-rental", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ingo_race", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "ingo-rental", "--script", "ingo-race", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ingo_race_intro", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "ingo-rental", "--script", "ingo-race", "--frames", "978", "--screenshot", "{shot}"]),
    ("ingo_lost", S, ["--entrance", "ENTR_LON_LON_RANCH_8", "--child", "--preset", "ingo-race-lost", "--script", "ingo-lost", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ingo_won", S, ["--entrance", "ENTR_LON_LON_RANCH_7", "--child", "--preset", "ingo-first-win", "--script", "ingo-won", "--trace", "{trace}", "--screenshot", "{shot}"]),
    # GAME-12 milestone 3: Epona won and out.
    ("epona_won", S, ["--entrance", "ENTR_LON_LON_RANCH_7", "--child", "--preset", "ingo-second-win", "--script", "epona-won", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("epona_won_gate_shut", S, ["--entrance", "ENTR_LON_LON_RANCH_7", "--child", "--preset", "ingo-second-win", "--script", "epona-won", "--frames", "383", "--screenshot", "{shot}"]),
    ("epona_won_over_the_gate", S, ["--entrance", "ENTR_LON_LON_RANCH_7", "--child", "--preset", "ingo-second-win", "--script", "epona-won", "--frames", "683", "--screenshot", "{shot}"]),
    ("epona_won_leap", S, ["--entrance", "ENTR_LON_LON_RANCH_7", "--child", "--preset", "ingo-second-win", "--script", "epona-won", "--frames", "720", "--screenshot", "{shot}"]),
    ("fence_jump_south", S, ["--entrance", "ENTR_HYRULE_FIELD_11", "--child", "--preset", "ingo-second-win", "--script", "still", "--frames", "120", "--screenshot", "{shot}"]),
    # GAME-12 milestone 4: the ranch after Epona and the field's Poes. Malon's course offered and
    # started, its record, Malon by night, the field's Big Poe.
    ("malon_course", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "epona-won", "--script", "malon-course", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("malon_course_offer", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "epona-won", "--script", "malon-course", "--frames", "1700", "--screenshot", "{shot}"]),
    ("malon_record", S, ["--entrance", "ENTR_LON_LON_RANCH_7", "--child", "--preset", "malon-record", "--script", "malon-record", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("malon_song", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "adult-awake", "--time", "22:00", "--script", "malon-song", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("malon_song_talk", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "adult-awake", "--time", "22:00", "--script", "malon-song", "--frames", "400", "--screenshot", "{shot}"]),
    ("big_poe", S, ["--entrance", "ENTR_HYRULE_FIELD_6", "--child", "--preset", "epona-won", "--script", "big-poe", "--trace", "{trace}", "--screenshot", "{shot}"]),
    # GAME-13 milestone 1: Dampé's race's start, the hookshot (its aim and reticle, the flight).
    ("dampe_race", S, ["--entrance", "ENTR_WINDMILL_AND_DAMPES_GRAVE_0", "--child", "--preset", "epona-won", "--script", "dampe-race", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("dampe_race_greeting", S, ["--entrance", "ENTR_WINDMILL_AND_DAMPES_GRAVE_0", "--child", "--preset", "epona-won", "--script", "dampe-race", "--frames", "200", "--screenshot", "{shot}"]),
    ("hookshot", S, ["--entrance", "ENTR_GORON_CITY_2", "--child", "--preset", "hookshot", "--script", "hookshot", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("hookshot_aim", S, ["--entrance", "ENTR_GORON_CITY_2", "--child", "--preset", "hookshot", "--script", "hookshot", "--frames", "36", "--screenshot", "{shot}"]),
    ("hookshot_fly", S, ["--entrance", "ENTR_GORON_CITY_2", "--child", "--preset", "hookshot", "--script", "hookshot", "--frames", "48", "--screenshot", "{shot}"]),
    # GAME-13 milestone 2: the Lost Woods past adult Mido, the meadow's Moblins, Sheik's Minuet, its
    # warp, the hookshot up to the Forest Temple.
    ("lost_woods_adult", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "hookshot", "--script", "lost-woods-adult", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("lost_woods_mido", S, ["--entrance", "ENTR_LOST_WOODS_0", "--child", "--preset", "hookshot", "--script", "lost-woods-adult", "--frames", "660", "--screenshot", "{shot}"]),
    ("meadow_patrols", S, ["--entrance", "ENTR_SACRED_FOREST_MEADOW_0", "--child", "--preset", "hookshot", "--at", "300,0,1475,49152", "--script", "idle", "--frames", "60", "--screenshot", "{shot}"]),
    ("meadow_club", S, ["--entrance", "ENTR_SACRED_FOREST_MEADOW_0", "--child", "--preset", "hookshot", "--at", "0,160,-1000,32768", "--script", "idle", "--frames", "60", "--screenshot", "{shot}"]),
    ("minuet", S, ["--entrance", "ENTR_SACRED_FOREST_MEADOW_0", "--child", "--preset", "hookshot", "--script", "minuet", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("minuet_sheik", S, ["--entrance", "ENTR_SACRED_FOREST_MEADOW_0", "--child", "--preset", "hookshot", "--script", "minuet", "--frames", "440", "--screenshot", "{shot}"]),
    ("minuet_lesson", S, ["--entrance", "ENTR_SACRED_FOREST_MEADOW_0", "--child", "--preset", "hookshot", "--script", "minuet", "--frames", "760", "--screenshot", "{shot}"]),
    ("minuet_warp", S, ["--entrance", "ENTR_HYRULE_FIELD_7", "--child", "--preset", "minuet", "--script", "minuet-warp", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("forest_temple", S, ["--entrance", "ENTR_SACRED_FOREST_MEADOW_0", "--child", "--preset", "minuet", "--script", "forest-temple", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("forest_temple_branch", S, ["--entrance", "ENTR_SACRED_FOREST_MEADOW_0", "--child", "--preset", "minuet", "--script", "forest-temple", "--frames", "80", "--screenshot", "{shot}"]),
    # GAME-13 milestones 3 and 4: the lift, the bow's chest, the eye that straightens the corridor, the
    # well, the basement; the Stalfos, a Bubble and the frozen eye.
    ("forest_lift", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "minuet", "--script", "forest-lift", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("forest_lift_down", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "minuet", "--script", "forest-lift", "--frames", "130", "--screenshot", "{shot}"]),
    ("forest_bow", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "minuet", "--script", "forest-bow", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("forest_bow_chest", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "minuet", "--script", "forest-bow", "--frames", "220", "--screenshot", "{shot}"]),
    ("forest_twist", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--script", "forest-twist", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("forest_twist_turning", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--script", "forest-twist", "--frames", "90", "--screenshot", "{shot}"]),
    ("forest_well", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--script", "forest-well", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("forest_well_drains", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--script", "forest-well", "--frames", "110", "--screenshot", "{shot}"]),
    ("forest_basement", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--script", "forest-basement", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("forest_basement_walls", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--script", "forest-basement", "--frames", "180", "--screenshot", "{shot}"]),
    ("forest_stalfos", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "minuet", "--room", "6", "--at=129,467,-3130,32768", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("forest_bubble", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "minuet", "--room", "11", "--at=-1420,383,-1440,-16384", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("forest_ice", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--room", "14", "--at=1999,1228,-1750,0", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("forest_hall_twisted", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--room", "19", "--at=-1761,1228,-1900,32768", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("forest_ceiling", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--room", "15", "--at=1991,403,-3420,0", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("forest_floormaster", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--room", "18", "--at=-2040,503,-1800,-32768", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    # GAME-13 milestone 5: the Poe sisters: the lobby's intro, Joelle's stair, Meg crying in the lobby
    # and her ring of four.
    ("forest_flames_stolen", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "minuet", "--room", "2", "--at=119,372,-1100,32768", "--script", "still", "--frames", "190", "--screenshot", "{shot}"]),
    ("forest_flames_lift", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "minuet", "--room", "2", "--at=119,372,-1100,32768", "--script", "still", "--frames", "340", "--screenshot", "{shot}"]),
    ("forest_paintings", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--room", "12", "--at=-1000,1088,-3384,-16384", "--script", "still", "--frames", "160", "--screenshot", "{shot}"]),
    ("forest_meg", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--room", "2", "--switch", "0x1B", "--switch", "0x1D", "--switch", "0x1E", "--switch", "0x1F", "--at=119,372,-1100,32768", "--script", "still", "--frames", "150", "--screenshot", "{shot}"]),
    ("forest_meg_ring", S, ["--entrance", "ENTR_FOREST_TEMPLE_0", "--child", "--preset", "forest-bow", "--room", "2", "--switch", "0x1B", "--switch", "0x1D", "--switch", "0x1E", "--switch", "0x1F", "--at=119,372,-1450,32768", "--script", "still", "--frames", "180", "--screenshot", "{shot}"]),
    # GAME-13 milestone 6: Phantom Ganon's intro (the fight is the hand test's), and his room after him,
    # the Chamber of the Sages and the Deku Tree Sprout.
    ("forest_boss", S, ["--entrance", "ENTR_FOREST_TEMPLE_BOSS_0", "--child", "--preset", "forest-bow", "--script", "forest-boss", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("forest_boss_mask", S, ["--entrance", "ENTR_FOREST_TEMPLE_BOSS_0", "--child", "--preset", "forest-bow", "--script", "forest-boss", "--frames", "700", "--screenshot", "{shot}"]),
    ("forest_medallion", S, ["--entrance", "ENTR_FOREST_TEMPLE_BOSS_0", "--child", "--preset", "forest-boss-beaten", "--script", "forest-medallion", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("forest_medallion_crystal", S, ["--entrance", "ENTR_FOREST_TEMPLE_BOSS_0", "--child", "--preset", "forest-boss-beaten", "--script", "forest-medallion", "--frames", "860", "--screenshot", "{shot}"]),
    ("forest_medallion_given", S, ["--entrance", "ENTR_FOREST_TEMPLE_BOSS_0", "--child", "--preset", "forest-boss-beaten", "--script", "forest-medallion", "--frames", "2000", "--screenshot", "{shot}"]),
    ("forest_sprout", S, ["--entrance", "ENTR_FOREST_TEMPLE_BOSS_0", "--child", "--preset", "forest-boss-beaten", "--script", "forest-medallion", "--frames", "3200", "--screenshot", "{shot}"]),
    # GAME-14: the title screen and the file select: the walk from the logo into a new file, and a
    # picture on the way at the logo, the name, the options, the copy and the erase; the title left
    # alone to its first demo.
    ("title", S, ["--title", "--script", "title", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("title_logo", S, ["--title", "--script", "title", "--frames", "60", "--screenshot", "{shot}"]),
    ("title_name", S, ["--title", "--script", "title", "--frames", "212", "--screenshot", "{shot}"]),
    ("title_options", S, ["--title", "--script", "title", "--frames", "270", "--screenshot", "{shot}"]),
    ("title_copy", S, ["--title", "--script", "title", "--frames", "400", "--screenshot", "{shot}"]),
    ("title_erase", S, ["--title", "--script", "title", "--frames", "528", "--screenshot", "{shot}"]),
    ("title_demo", S, ["--title", "--script", "still", "--frames", "1500", "--screenshot", "{shot}"]),
    # GAME-13 milestone 6: the Chamber of the Sages after the Forest Temple, the Deku Tree Sprout.
    ("forest_medallion_chamber", S, ["--entrance", "ENTR_CHAMBER_OF_THE_SAGES_0", "--child", "--preset", "forest-medallion", "--script", "still", "--frames", "300", "--trace", "{trace}", "--screenshot", "{shot}"]),
    # GAME-15 milestone 1: the crater as an adult and the Bolero of Fire, its warp, the temple's door.
    ("bolero", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_CRATER_0", "--child", "--preset", "forest-medallion", "--script", "bolero", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("bolero_sheik", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_CRATER_0", "--child", "--preset", "forest-medallion", "--script", "bolero", "--frames", "420", "--screenshot", "{shot}"]),
    ("bolero_duet", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_CRATER_0", "--child", "--preset", "forest-medallion", "--script", "bolero", "--frames", "700", "--screenshot", "{shot}"]),
    ("bolero_warp", S, ["--entrance", "ENTR_HYRULE_FIELD_7", "--child", "--preset", "fire-temple", "--script", "bolero-warp", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("fire_temple", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_CRATER_2", "--child", "--preset", "fire-temple", "--script", "fire-temple", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("trail_biggoron", S, ["--entrance", "ENTR_DEATH_MOUNTAIN_TRAIL_0", "--child", "--preset", "forest-medallion", "--at=820,3090,-3600,-32768", "--script", "still", "--frames", "60", "--screenshot", "{shot}"]),
    # Milestones 2 and 3: the Fire Temple: Darunia at the boss's door, the hammer on the totem, and stills.
    ("fire_darunia", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-temple", "--script", "fire-darunia", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("fire_darunia_talk", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-temple", "--script", "fire-darunia", "--frames", "120", "--screenshot", "{shot}"]),
    ("fire_hammer", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-hammer", "--script", "fire-hammer", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("fire_hammer_blow", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-hammer", "--script", "fire-hammer", "--frames", "47", "--screenshot", "{shot}"]),
    ("fire_lobby", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-temple", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("fire_lava", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-temple", "--room", "1", "--at=560,200,0,16384", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("fire_dancer", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-hammer", "--room", "3", "--at=-250,0,-1200,-28000", "--script", "still", "--frames", "260", "--screenshot", "{shot}"]),
    ("fire_slugs", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-hammer", "--room", "15", "--at=180,0,-250,-32768", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("fire_tiles", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-hammer", "--room", "19", "--at=930,232,-1740,16384", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("fire_maze", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-hammer", "--room", "10", "--at=-1100,2800,-120,-20000", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("fire_statue", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-hammer", "--room", "10", "--at=-2100,2800,700,-16384", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("fire_false_door", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-hammer", "--room", "10", "--at=-1530,2800,-240,8192", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("fire_goron", S, ["--entrance", "ENTR_FIRE_TEMPLE_0", "--child", "--preset", "fire-hammer", "--room", "17", "--at=-280,0,-700,0", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    # Milestone 4: Volvagia's intro (the fight is the hand test's), and the way out to the Fire Medallion.
    ("fire_boss", S, ["--entrance", "ENTR_FIRE_TEMPLE_BOSS_0", "--child", "--preset", "fire-hammer", "--script", "fire-boss", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("fire_boss_room", S, ["--entrance", "ENTR_FIRE_TEMPLE_BOSS_0", "--child", "--preset", "fire-hammer", "--script", "fire-boss", "--frames", "250", "--screenshot", "{shot}"]),
    ("fire_boss_volvagia", S, ["--entrance", "ENTR_FIRE_TEMPLE_BOSS_0", "--child", "--preset", "fire-hammer", "--script", "fire-boss", "--frames", "600", "--screenshot", "{shot}"]),
    ("fire_medallion", S, ["--entrance", "ENTR_FIRE_TEMPLE_BOSS_0", "--child", "--preset", "fire-boss-beaten", "--script", "fire-medallion", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("fire_medallion_crystal", S, ["--entrance", "ENTR_FIRE_TEMPLE_BOSS_0", "--child", "--preset", "fire-boss-beaten", "--script", "fire-medallion", "--frames", "900", "--screenshot", "{shot}"]),
    ("fire_medallion_kakariko", S, ["--entrance", "ENTR_FIRE_TEMPLE_BOSS_0", "--child", "--preset", "fire-boss-beaten", "--script", "fire-medallion", "--frames", "1100", "--screenshot", "{shot}"]),
    ("fire_medallion_given", S, ["--entrance", "ENTR_FIRE_TEMPLE_BOSS_0", "--child", "--preset", "fire-boss-beaten", "--script", "fire-medallion", "--frames", "2000", "--screenshot", "{shot}"]),
    # GAME-16: the Ice Cavern and the Water Temple.
    ("serenade", S, ["--entrance", "ENTR_ICE_CAVERN_0", "--child", "--preset", "ice-cavern", "--script", "serenade", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("serenade_sheik", S, ["--entrance", "ENTR_ICE_CAVERN_0", "--child", "--preset", "ice-cavern", "--script", "serenade", "--frames", "702", "--screenshot", "{shot}"]),
    ("serenade_duet", S, ["--entrance", "ENTR_ICE_CAVERN_0", "--child", "--preset", "ice-cavern", "--script", "serenade", "--frames", "2102", "--screenshot", "{shot}"]),
    ("serenade_warp", S, ["--entrance", "ENTR_HYRULE_FIELD_7", "--child", "--preset", "water-temple", "--script", "serenade-warp", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ice_entrance", S, ["--entrance", "ENTR_ICE_CAVERN_0", "--child", "--preset", "ice-cavern", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("ice_freezards", S, ["--entrance", "ENTR_ICE_CAVERN_0", "--child", "--preset", "ice-cavern", "--room", "1", "--at=0,-10,1400,-32768", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("ice_scythe", S, ["--entrance", "ENTR_ICE_CAVERN_0", "--child", "--preset", "ice-cavern", "--room", "3", "--at=293,0,-60,-32768", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("ice_block", S, ["--entrance", "ENTR_ICE_CAVERN_0", "--child", "--preset", "ice-cavern", "--room", "5", "--at=-1060,0,-700,-32768", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("ice_king_zora", S, ["--entrance", "ENTR_ZORAS_DOMAIN_3", "--child", "--preset", "ice-cavern", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("water_platforms", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-temple", "--room", "5", "--at=-1050,780,-180,-16384", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("water_dragons", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-temple", "--room", "6", "--at=-2950,760,-180,-16384", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("water_boulders", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-longshot", "--room", "12", "--at=-180,0,-1950,-32768", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("water_ramp", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-longshot", "--room", "11", "--at=-180,820,-1330,-32768", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("water_river", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-longshot", "--room", "21", "--at=-3120,820,-4300,16384", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("water_lobby", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-temple", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("water_ruto", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-temple", "--script", "water-ruto", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("water_ruto_talk", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-temple", "--script", "water-ruto", "--frames", "300", "--screenshot", "{shot}"]),
    ("water_level", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-temple", "--script", "water-level", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("water_dark_link", S, ["--entrance", "ENTR_WATER_TEMPLE_0", "--child", "--preset", "water-temple", "--room", "13", "--at=-3100,1040,-2800,0", "--script", "pad:n10,u75,n10,d6,n4,z1,n5,u28,n30,u10,z2,n2,zu400", "--frames", "200", "--screenshot", "{shot}"]),
    ("water_boss", S, ["--entrance", "ENTR_WATER_TEMPLE_BOSS_0", "--child", "--preset", "water-longshot", "--script", "water-boss", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("water_boss_morpha", S, ["--entrance", "ENTR_WATER_TEMPLE_BOSS_0", "--child", "--preset", "water-longshot", "--script", "water-boss", "--frames", "700", "--screenshot", "{shot}"]),
    ("water_medallion", S, ["--entrance", "ENTR_WATER_TEMPLE_BOSS_0", "--child", "--preset", "water-boss-beaten", "--script", "water-medallion", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("water_medallion_heart", S, ["--entrance", "ENTR_WATER_TEMPLE_BOSS_0", "--child", "--preset", "water-boss-beaten", "--script", "water-medallion", "--frames", "300", "--screenshot", "{shot}"]),
    ("water_medallion_ruto", S, ["--entrance", "ENTR_WATER_TEMPLE_BOSS_0", "--child", "--preset", "water-boss-beaten", "--script", "water-medallion", "--frames", "1000", "--screenshot", "{shot}"]),
    ("water_medallion_given", S, ["--entrance", "ENTR_WATER_TEMPLE_BOSS_0", "--child", "--preset", "water-boss-beaten", "--script", "water-medallion", "--frames", "2000", "--screenshot", "{shot}"]),
    ("water_medallion_sheik", S, ["--entrance", "ENTR_WATER_TEMPLE_BOSS_0", "--child", "--preset", "water-boss-beaten", "--script", "water-medallion", "--frames", "3200", "--screenshot", "{shot}"]),
    # GAME-17: Kakariko's Nocturne and its warp, the Lens of Truth's two room modes, the Shadow
    # Temple's set pieces, Bongo Bongo's intro and the Shadow Medallion.
    ("nocturne", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "nocturne", "--script", "nocturne", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("nocturne_fires", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "nocturne", "--frames", "290", "--script", "nocturne", "--screenshot", "{shot}"]),
    ("nocturne_well", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "nocturne", "--frames", "870", "--script", "nocturne", "--screenshot", "{shot}"]),
    ("nocturne_shadow", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "nocturne", "--frames", "1100", "--script", "nocturne", "--screenshot", "{shot}"]),
    ("nocturne_sheik", S, ["--entrance", "ENTR_KAKARIKO_VILLAGE_0", "--child", "--preset", "nocturne", "--frames", "1740", "--script", "nocturne", "--screenshot", "{shot}"]),
    ("nocturne_warp", S, ["--entrance", "ENTR_HYRULE_FIELD_7", "--child", "--preset", "shadow-temple", "--script", "nocturne-warp", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("shadow_lens_off", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "0", "--at=-600,-63,-185,16384", "--frames", "100", "--script", "still", "--screenshot", "{shot}"]),
    ("shadow_lens_on", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "0", "--at=-600,-63,-185,16384", "--frames", "100", "--script", "pad:n40,c1,n80", "--screenshot", "{shot}"]),
    ("shadow_lens_maze", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "15", "--at=-4000,-1363,-1586,-16384", "--script", "pad:n40,c1,n80", "--frames", "100", "--screenshot", "{shot}"]),
    ("shadow_guillotine", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "14", "--at=1880,-1343,1084,-16384", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("shadow_spikes_lens", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "11", "--at=2478,-1343,1500,-32768", "--frames", "100", "--script", "pad:n40,c1,n80", "--screenshot", "{shot}"]),
    ("shadow_ship", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "21", "--at=4388,-1363,-1500,24576", "--switch", "0x38", "--frames", "230", "--script", "still", "--screenshot", "{shot}"]),
    ("shadow_ship_sunk", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "21", "--at=4388,-1363,-1500,24576", "--switch", "0x38", "--frames", "500", "--script", "still", "--screenshot", "{shot}"]),
    ("shadow_statue", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "21", "--at=-2315,-1343,-1470,0", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("shadow_coffins", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "12", "--at=-5150,-1363,-1586,-16384", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("shadow_dead_hand", S, ["--entrance", "ENTR_SHADOW_TEMPLE_0", "--child", "--preset", "shadow-temple", "--room", "4", "--at=-2424,-63,-150,-32768", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("well_lens_off", S, ["--entrance", "ENTR_BOTTOM_OF_THE_WELL_0", "--child", "--preset", "well-lens", "--at=0,0,100,-32768", "--frames", "100", "--script", "still", "--screenshot", "{shot}"]),
    ("well_lens_on", S, ["--entrance", "ENTR_BOTTOM_OF_THE_WELL_0", "--child", "--preset", "well-lens", "--at=0,0,100,-32768", "--frames", "100", "--script", "pad:n40,c1,n80", "--screenshot", "{shot}"]),
    ("shadow_boss", S, ["--entrance", "ENTR_SHADOW_TEMPLE_BOSS_0", "--child", "--preset", "shadow-hover", "--script", "shadow-boss", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("shadow_boss_hand", S, ["--entrance", "ENTR_SHADOW_TEMPLE_BOSS_0", "--child", "--preset", "shadow-hover", "--frames", "300", "--script", "shadow-boss", "--screenshot", "{shot}"]),
    ("shadow_boss_bongo", S, ["--entrance", "ENTR_SHADOW_TEMPLE_BOSS_0", "--child", "--preset", "shadow-hover", "--frames", "500", "--script", "shadow-boss", "--screenshot", "{shot}"]),
    ("shadow_medallion", S, ["--entrance", "ENTR_SHADOW_TEMPLE_BOSS_0", "--child", "--preset", "shadow-boss-beaten", "--script", "shadow-medallion", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("shadow_medallion_heart", S, ["--entrance", "ENTR_SHADOW_TEMPLE_BOSS_0", "--child", "--preset", "shadow-boss-beaten", "--frames", "300", "--script", "shadow-medallion", "--screenshot", "{shot}"]),
    ("shadow_medallion_warp", S, ["--entrance", "ENTR_SHADOW_TEMPLE_BOSS_0", "--child", "--preset", "shadow-boss-beaten", "--frames", "700", "--script", "shadow-medallion", "--screenshot", "{shot}"]),
    ("shadow_medallion_impa", S, ["--entrance", "ENTR_SHADOW_TEMPLE_BOSS_0", "--child", "--preset", "shadow-boss-beaten", "--frames", "1800", "--script", "shadow-medallion", "--screenshot", "{shot}"]),
    # GAME-18: the Gerudos' capture, the Requiem and its warp, Nabooru's capture, Twinrova's intro, the
    # Spirit Medallion; the desert's sandstorm, the archery's HUD and the Spirit Temple's set pieces.
    ("gerudo_capture", S, ["--entrance", "ENTR_GERUDOS_FORTRESS_17", "--child", "--preset", "gerudo-valley", "--script", "gerudo-capture", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("requiem", S, ["--entrance", "ENTR_DESERT_COLOSSUS_1", "--child", "--preset", "gerudo-card", "--script", "requiem", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("requiem_sheik", S, ["--entrance", "ENTR_DESERT_COLOSSUS_1", "--child", "--preset", "gerudo-card", "--frames", "1000", "--script", "requiem", "--screenshot", "{shot}"]),
    ("requiem_warp", S, ["--entrance", "ENTR_HYRULE_FIELD_7", "--child", "--preset", "spirit-temple", "--script", "requiem-warp", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("nabooru_captured", S, ["--entrance", "ENTR_DESERT_COLOSSUS_2", "--child", "--preset", "spirit-child", "--script", "nabooru-captured", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("nabooru_captured_sinking", S, ["--entrance", "ENTR_DESERT_COLOSSUS_2", "--child", "--preset", "spirit-child", "--frames", "900", "--script", "nabooru-captured", "--screenshot", "{shot}"]),
    ("spirit_boss", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_BOSS_2", "--child", "--preset", "spirit-mirror", "--script", "spirit-boss", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("spirit_boss_twinrova", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_BOSS_2", "--child", "--preset", "spirit-mirror", "--frames", "900", "--script", "spirit-boss", "--screenshot", "{shot}"]),
    ("spirit_medallion", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_BOSS_2", "--child", "--preset", "spirit-boss-beaten", "--script", "spirit-medallion", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("spirit_medallion_nabooru", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_BOSS_2", "--child", "--preset", "spirit-boss-beaten", "--frames", "1000", "--script", "spirit-medallion", "--screenshot", "{shot}"]),
    ("spirit_medallion_given", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_BOSS_2", "--child", "--preset", "spirit-boss-beaten", "--frames", "1500", "--script", "spirit-medallion", "--screenshot", "{shot}"]),
    ("wasteland_storm", S, ["--entrance", "ENTR_HAUNTED_WASTELAND_0", "--child", "--preset", "gerudo-card", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("wasteland_carpet", S, ["--entrance", "ENTR_HAUNTED_WASTELAND_0", "--child", "--preset", "gerudo-card", "--room", "1", "--at=1506,-300,3420,0", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("colossus_storm", S, ["--entrance", "ENTR_DESERT_COLOSSUS_0", "--child", "--preset", "gerudo-card", "--frames", "90", "--script", "still", "--screenshot", "{shot}"]),
    ("colossus_oasis", S, ["--entrance", "ENTR_DESERT_COLOSSUS_0", "--child", "--preset", "gerudo-card", "--at=700,50,2000,8192", "--view=600,250,1800,814,0,2207", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("fortress_archery", S, ["--entrance", "ENTR_GERUDOS_FORTRESS_0", "--child", "--preset", "gerudo-card", "--cutscene", "0xFFF0", "--frames", "600", "--script", "still", "--screenshot", "{shot}"]),
    ("fortress_gate", S, ["--entrance", "ENTR_GERUDOS_FORTRESS_0", "--child", "--preset", "gerudo-card", "--at=-1134,200,-2800,-32768", "--view=-1000,300,-2600,-1134,180,-3075", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("hideout", S, ["--entrance", "ENTR_THIEVES_HIDEOUT_0", "--child", "--preset", "gerudo-card", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("training_ground", S, ["--entrance", "ENTR_GERUDO_TRAINING_GROUND_0", "--child", "--preset", "gerudo-card", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("training_eye", S, ["--entrance", "ENTR_GERUDO_TRAINING_GROUND_0", "--child", "--preset", "gerudo-card", "--room", "4", "--at=-700,239,-2747,16384", "--view=-400,260,-2747,-77,0,-2747", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_megami", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-mirror", "--room", "5", "--at=60,993,-1040,-32768", "--switch", "0x17", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_mirrors", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-mirror", "--room", "26", "--at=-100,1743,-830,24576", "--switch", "0x29", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_mirror_beam", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-mirror", "--room", "25", "--at=60,1633,-1090,-32768", "--switch", "0x29", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_cobra", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-mirror", "--room", "18", "--at=2045,843,-100,-32768", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_goroiwa", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-mirror", "--room", "8", "--at=-1600,843,-180,16384", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_iron_knuckle", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-mirror", "--room", "10", "--at=-1800,1003,1474,16384", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_anubis", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-mirror", "--room", "17", "--at=1389,843,-112,-16384", "--frames", "120", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_sun", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-child", "--room", "4", "--at=-1000,480,-700,-32768", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_sun_lit", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-child", "--room", "4", "--at=-1000,480,-700,-32768", "--switch", "0x23", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("spirit_lift", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spirit-child", "--room", "6", "--at=0,463,-61,-32768", "--switch", "9", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("colossus_leevers", S, ["--entrance", "ENTR_DESERT_COLOSSUS_0", "--child", "--preset", "gerudo-card", "--frames", "730", "--script", "still", "--screenshot", "{shot}"]),
    ("tent_running_man", S, ["--entrance", "ENTR_CARPENTERS_TENT_0", "--child", "--preset", "gerudo-card", "--at=-60,0,-80,-30000", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("training_ice_trap", S, ["--entrance", "ENTR_GERUDO_TRAINING_GROUND_0", "--child", "--preset", "gerudo-card", "--room", "10", "--at=-1652,209,-3994,-27671", "--frames", "110", "--script", "pad:n20,a1,n400", "--screenshot", "{shot}"]),
    ("lake_drained", S, ["--entrance", "ENTR_LAKE_HYLIA_0", "--child", "--preset", "water-temple", "--at=-1500,-1100,3500,0", "--view=-1700,-900,3500,-918,-1900,6000", "--frames", "90", "--script", "still", "--screenshot", "{shot}"]),
    ("lake_drained_gate", S, ["--entrance", "ENTR_LAKE_HYLIA_0", "--child", "--preset", "water-longshot", "--at=-918,-2250,6120,0", "--frames", "600", "--script", "still", "--screenshot", "{shot}"]),
    # GAME-19: the Light Arrows, the spells, the castle's bridge and trials, the tower, Ganondorf, the escape, Ganon, the ending.
    ("light_arrows", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "spirit-medallion", "--script", "light-arrows", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("light_arrows_sheik", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "spirit-medallion", "--frames", "1500", "--script", "light-arrows", "--screenshot", "{shot}"]),
    ("light_arrows_zelda", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "spirit-medallion", "--frames", "6000", "--script", "light-arrows", "--screenshot", "{shot}"]),
    ("light_arrows_given", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "spirit-medallion", "--frames", "6600", "--script", "light-arrows", "--screenshot", "{shot}"]),
    ("light_arrows_crystal", S, ["--entrance", "ENTR_TEMPLE_OF_TIME_0", "--child", "--preset", "spirit-medallion", "--frames", "7300", "--script", "light-arrows", "--screenshot", "{shot}"]),
    ("ending", S, ["--entrance", "ENTR_CHAMBER_OF_THE_SAGES_0", "--child", "--preset", "ganon", "--cutscene", "0xFFF2", "--script", "ending", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ending_ganondorf", S, ["--entrance", "ENTR_CHAMBER_OF_THE_SAGES_0", "--child", "--preset", "ganon", "--cutscene", "0xFFF2", "--frames", "1500", "--script", "ending", "--screenshot", "{shot}"]),
    ("ending_zelda", S, ["--entrance", "ENTR_CHAMBER_OF_THE_SAGES_0", "--child", "--preset", "ganon", "--cutscene", "0xFFF2", "--frames", "2600", "--script", "ending", "--screenshot", "{shot}"]),
    ("ending_credits", S, ["--entrance", "ENTR_CHAMBER_OF_THE_SAGES_0", "--child", "--preset", "ganon", "--cutscene", "0xFFF2", "--frames", "4600", "--script", "ending", "--screenshot", "{shot}"]),
    ("ending_dance", S, ["--entrance", "ENTR_CHAMBER_OF_THE_SAGES_0", "--child", "--preset", "ganon", "--cutscene", "0xFFF2", "--frames", "8000", "--script", "ending", "--screenshot", "{shot}"]),
    ("ending_sepia", S, ["--entrance", "ENTR_CHAMBER_OF_THE_SAGES_0", "--child", "--preset", "ganon", "--cutscene", "0xFFF2", "--frames", "11980", "--script", "ending", "--screenshot", "{shot}"]),
    ("spell_din", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spells", "--frames", "120", "--script", "pad:n30,v3,n400", "--screenshot", "{shot}"]),
    ("spell_nayru", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spells", "--frames", "170", "--script", "pad:n30,x3,n200", "--screenshot", "{shot}"]),
    ("spell_farore", S, ["--entrance", "ENTR_SPIRIT_TEMPLE_0", "--child", "--preset", "spells", "--frames", "170", "--script", "pad:n30,c3,n200", "--screenshot", "{shot}"]),
    ("castle_bridge", S, ["--entrance", "ENTR_HYRULE_CASTLE_2", "--child", "--preset", "magic-arrows", "--at=89,1420,1464,-32768", "--frames", "720", "--script", "pad:n100,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45,a1,n45", "--screenshot", "{shot}"]),
    ("castle_lobby", S, ["--entrance", "ENTR_INSIDE_GANONS_CASTLE_0", "--child", "--preset", "castle", "--frames", "90", "--script", "still", "--screenshot", "{shot}"]),
    ("castle_water", S, ["--entrance", "ENTR_INSIDE_GANONS_CASTLE_0", "--child", "--preset", "castle", "--room", "3", "--at=2462,-245,-840,16384", "--frames", "90", "--script", "still", "--screenshot", "{shot}"]),
    ("castle_forest", S, ["--entrance", "ENTR_INSIDE_GANONS_CASTLE_0", "--child", "--preset", "castle", "--room", "7", "--at=1834,115,2336,5461", "--frames", "90", "--script", "still", "--screenshot", "{shot}"]),
    ("castle_light", S, ["--entrance", "ENTR_INSIDE_GANONS_CASTLE_0", "--child", "--preset", "castle", "--room", "8", "--at=-2367,-235,-840,-16384", "--frames", "90", "--script", "still", "--screenshot", "{shot}"]),
    ("castle_fire", S, ["--entrance", "ENTR_INSIDE_GANONS_CASTLE_0", "--child", "--preset", "castle", "--room", "14", "--at=-671,155,-2002,-27307", "--frames", "90", "--script", "still", "--screenshot", "{shot}"]),
    ("castle_shadow", S, ["--entrance", "ENTR_INSIDE_GANONS_CASTLE_0", "--child", "--preset", "castle", "--room", "12", "--at=671,155,-2002,27307", "--frames", "90", "--script", "still", "--screenshot", "{shot}"]),
    ("castle_spirit", S, ["--entrance", "ENTR_INSIDE_GANONS_CASTLE_0", "--child", "--preset", "castle", "--room", "17", "--at=-671,155,322,-5461", "--frames", "90", "--script", "still", "--screenshot", "{shot}"]),
    ("castle_tower", S, ["--entrance", "ENTR_GANONS_TOWER_0", "--child", "--preset", "castle-tower", "--frames", "60", "--script", "still", "--screenshot", "{shot}"]),
    ("ganondorf_organ", S, ["--entrance", "ENTR_GANONDORF_BOSS_0", "--child", "--preset", "castle-tower", "--frames", "300", "--script", "still", "--screenshot", "{shot}"]),
    ("ganondorf_intro", S, ["--entrance", "ENTR_GANONDORF_BOSS_0", "--child", "--preset", "castle-tower", "--frames", "1100", "--script", "still", "--screenshot", "{shot}"]),
    ("tower_escape", S, ["--entrance", "ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0", "--child", "--preset", "castle-escape", "--frames", "300", "--script", "still", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("tower_falls", S, ["--entrance", "ENTR_GANON_BOSS_0", "--child", "--preset", "spirit-medallion", "--cutscene", "0xFFF0", "--frames", "950", "--script", "still", "--screenshot", "{shot}"]),
    ("ganon_after", S, ["--entrance", "ENTR_GANON_BOSS_0", "--child", "--preset", "ganon", "--frames", "300", "--script", "still", "--screenshot", "{shot}"]),
    ("cavern_dodongos", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "fairy-magic", "--room", "5", "--at=-1960,531,-650,0", "--script", "still", "--frames", "120", "--screenshot", "{shot}"]),
    ("cavern_beamos", M, ["--entrance", "ENTR_DODONGOS_CAVERN_0", "--child", "--preset", "fairy-magic", "--room", "2", "--at=-1645,0,-1242,-32768", "--script", "still", "--frames", "54", "--screenshot", "{shot}"]),
    ("ranch_guays", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "lost-woods-games", "--time", "22:00", "--at=-727,0,550,0", "--script", "still", "--frames", "420", "--trace", "{trace}", "--screenshot", "{shot}"]),
    ("ranch_ingo", S, ["--entrance", "ENTR_LON_LON_RANCH_0", "--child", "--preset", "castle-egg", "--at=760,0,-2040,-12000", "--script", "still", "--frames", "300", "--screenshot", "{shot}"]),
    ("stable_night", S, ["--entrance", "ENTR_STABLE_0", "--child", "--preset", "lost-woods-games", "--time", "22:00", "--at=300,0,60,-32768", "--script", "still", "--frames", "90", "--screenshot", "{shot}"]),
    # GAME-03 milestone 4: a new save on past Mido into the meadow, the Deku Tree's talk
    # (cutscenes gDekuTreeMeetingCs, gDekuTreeMouthOpeningCs) answered yes, and into his mouth and the Deku Tree's
    # intro (gDekuTreeIntroCs). No preset.
    ("new_save_deku_tree", S, ["--entrance", "ENTR_LINKS_HOUSE_0", "--child", "--script", "new-save-deku-tree", "--trace", "{trace}"]),
    # GAME-03 milestone 5, Phase 4's exit: the file select's new file from its first frame, the
    # opening's four scripts (Link's house's layer 5, the nightmare, Navi sent, the wake-up),
    # then the new save's run with C-Up to Navi, into the Deku Tree.
    ("new_file_deku_tree", S, ["--new-file", "--child", "--script", "new-file-deku-tree", "--trace", "{trace}"]),
    # GAME-04 milestone 3, Phase 5's exit: the Mido and shop run's audio log (the game's sound
    # effect requests with where they are, its sequence commands and the library commands),
    # the audio offline beside it.
    ("mido_shop_audio", S, ["--entrance", "ENTR_LINKS_HOUSE_0", "--child", "--script", "mido-shop", "--audio-log", "{trace}"]),
    # Spike 02 viewer.
    ("viewer_link_sheet", V, ["--sheet", "{shot}"]),
    ("viewer_link_sheet_child", V, ["--age", "child", "--sheet", "{shot}"]),
    ("viewer_link_sword", V, ["--sheet", "{shot}", "--group", "SWORD_AND_SHIELD", "--shield", "HYLIAN",
                              "--anims", "link_fighter_normal_kiru,link_fighter_defense_wait"]),
    ("viewer_link_walk6", V, ["--screenshot", "{shot}", "--anim", "link_normal_walk", "--frame", "6"]),
    ("viewer_tock_sheet", V, ["--subject", "tock", "--sheet", "{shot}"]),
    # GAME-20: breadth (stills): the town's games, the masks, the shops, the side quests, the beans, the pond.
    ("town_bowling", S, ["--entrance", "ENTR_BOMBCHU_BOWLING_ALLEY_0", "--child", "--preset", "town-games", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("town_gallery", S, ["--entrance", "ENTR_SHOOTING_GALLERY_0", "--child", "--preset", "town-games", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("town_gallery_adult", S, ["--entrance", "ENTR_SHOOTING_GALLERY_1", "--child", "--preset", "adult-gallery", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("town_treasure_shop", S, ["--entrance", "ENTR_TREASURE_BOX_SHOP_0", "--child", "--preset", "town-games", "--time", "20:30", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("mask_shop", S, ["--entrance", "ENTR_HAPPY_MASK_SHOP_0", "--child", "--preset", "mask-shop", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("mask_shop_sold", S, ["--entrance", "ENTR_HAPPY_MASK_SHOP_0", "--child", "--preset", "mask-sold", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("mask_field_night", S, ["--entrance", "ENTR_HYRULE_FIELD_0", "--child", "--preset", "masks", "--time", "20:30", "--script", "still", "--frames", "70", "--screenshot", "{shot}"]),
    ("forest_stage", S, ["--entrance", "ENTR_GROTTOS_12", "--child", "--preset", "masks", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("shop_bazaar", S, ["--entrance", "ENTR_BAZAAR_0", "--child", "--preset", "town-games", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("shop_potion", S, ["--entrance", "ENTR_POTION_SHOP_MARKET_0", "--child", "--preset", "town-games", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("shop_bombchu", S, ["--entrance", "ENTR_BOMBCHU_SHOP_0", "--child", "--preset", "town-games", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("shop_goron", S, ["--entrance", "ENTR_GORON_SHOP_0", "--child", "--preset", "town-games", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("shop_zora", S, ["--entrance", "ENTR_ZORA_SHOP_0", "--child", "--preset", "town-games", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("quest_grog", S, ["--entrance", "ENTR_LOST_WOODS_2", "--child", "--preset", "side-quests", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("quest_poes", S, ["--entrance", "ENTR_MARKET_GUARD_HOUSE_0", "--child", "--preset", "side-quests", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("beans_river", S, ["--entrance", "ENTR_ZORAS_RIVER_0", "--child", "--preset", "beans", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("beans_woods", S, ["--entrance", "ENTR_LOST_WOODS_2", "--child", "--preset", "beanstalks", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("pond_child", S, ["--entrance", "ENTR_FISHING_POND_0", "--child", "--preset", "fishing", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
    ("pond_adult", S, ["--entrance", "ENTR_FISHING_POND_0", "--child", "--preset", "fishing-adult", "--script", "still", "--frames", "110", "--screenshot", "{shot}"]),
]


def pixel_hash(path: Path) -> str:
    from PIL import Image
    with Image.open(path) as im:
        im = im.convert("RGBA")
        h = hashlib.sha256(f"{im.width}x{im.height}:".encode())
        h.update(im.tobytes())
    return h.hexdigest()


def file_hash(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def all_names():
    return {line.split(None, 1)[1].split("/")[0] for line in HASHES.read_text(encoding="utf-8").splitlines()}


def group_cases(cases):
    """Cases that are the same run stopped at different frames, together: one run takes all their
    screenshots (`--shots-at`). Each group is (the run's own case, [(case name, frame)])."""
    groups = {}
    for c in cases:
        name, prog, args = c
        rest, frames = list(args), None
        if prog != V and "--frames" in rest:
            i = rest.index("--frames")
            frames = int(rest[i + 1])
            del rest[i:i + 2]
        what = {rest[i + 1] for i in range(len(rest) - 1) if rest[i].startswith("--")}
        key = (prog, *[x for x in rest if x not in ("--trace", "{trace}", "--screenshot", "{shot}")])
        only_shot = "{shot}" in what and not what & {"{trace}", "{sheet}", "{sram}"}
        groups.setdefault(key, []).append((c, frames, only_shot))
    out = []
    for members in groups.values():
        # The run goes to the script's end if a case does, else to the last frame asked for.
        lead = max(members, key=lambda m: float("inf") if m[1] is None else m[1])
        shots = [m for m in members if m is not lead and m[2] and m[1] is not None]
        out.append((lead[0], [(m[0][0], m[1]) for m in shots]))
        out.extend((m[0], []) for m in members if m is not lead and m not in shots)
    return out


def run_group(group, bins):
    """[(case name, its hashes or None, its error or None)] of a group's cases."""
    (name, prog, args), shots = group
    paths = {}
    for n in [name] + [n for n, _ in shots]:
        d = OUT / n
        d.mkdir(parents=True, exist_ok=True)
        paths[n] = {"sheet": d / "sheet.png", "trace": d / "trace.json", "shot": d / "shot.png", "sram": d / "sram.sra"}
        for p in paths[n].values():
            if p.exists():
                p.unlink()
    own = paths[name]
    argv = [str(bins[prog])] + [a.format(**{k: str(v) for k, v in own.items()}) for a in args]
    extra_shot = bool(shots) and "--screenshot" not in argv
    if shots:
        if extra_shot:
            argv += ["--screenshot", str(own["shot"])]
        argv += ["--shots-at", ",".join(str(f) for _, f in shots)]
    if prog == M:
        argv.append("--mq-fixture")
    r = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
    if r.returncode != 0:
        return [(n, None, f"exit {r.returncode}: {r.stderr.strip()[-2000:]}") for n in paths]
    late = {}
    for n, f in shots:
        p = own["shot"].with_name(f"shot_{f}.png")
        if p.exists():
            p.replace(paths[n]["shot"])
        else:
            late[n] = f"the run was over before frame {f}"
    if extra_shot:
        own["shot"].unlink(missing_ok=True)
    out = []
    for n, files in paths.items():
        if n in late:
            out.append((n, None, late[n]))
            continue
        got = {f"{n}/{p.name}": pixel_hash(p) if p.suffix == ".png" else file_hash(p) for p in files.values() if p.exists()}
        out.append((n, got, None))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("mode", choices=["record", "check"])
    ap.add_argument("--bin-dir", default=os.environ.get("GOLDEN_BIN_DIR", "target/game01/release"))
    ap.add_argument("--sandbox", default="oot_sandbox")
    ap.add_argument("--viewer", default="oot_viewer")
    ap.add_argument("--only", default=None, help="only cases whose name contains this")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--shard", default=None, help="i/n: only every n-th case from the i-th (0/3, 1/3, 2/3), for check")
    ap.add_argument("--times", action="store_true", help="print each case as it finishes, with its seconds")
    a = ap.parse_args()
    exe = ".exe" if sys.platform == "win32" else ""
    bins = {S: ROOT / a.bin_dir / (a.sandbox + exe), M: ROOT / a.bin_dir / (a.sandbox + exe),
            V: ROOT / a.bin_dir / (a.viewer + exe)}
    for b in bins.values():
        if not b.exists():
            sys.exit(f"missing binary {b} (build it with cargo build --release)")
    cases = [c for c in CASES if a.only is None or a.only in c[0]]
    if a.shard:
        if a.mode == "record":
            sys.exit("record writes every hash: no --shard")
        i, n = map(int, a.shard.split("/"))
        if not 0 <= i < n:
            sys.exit(f"--shard {a.shard}: the first is 0/{n}, the last {n - 1}/{n}")
        cases = [c for g in group_cases(cases)[i::n] for c in cases if c[0] == g[0][0] or c[0] in [s[0] for s in g[1]]]
    got, errors = {}, []

    def timed(g):
        t = time.monotonic()
        r = run_group(g, bins)
        if a.times:
            print(f"{time.monotonic() - t:7.1f} s  {g[0][0]} (+{len(g[1])})", flush=True)
        return r

    with cf.ThreadPoolExecutor(a.jobs) as ex:
        for results in ex.map(timed, group_cases(cases)):
            for name, out, err in results:
                if err:
                    errors.append(f"{name}: {err}")
                else:
                    got.update(out)
    for e in errors:
        print("ERROR", e)
    if a.mode == "record":
        if errors:
            sys.exit("not recording: some cases failed")
        HASHES.parent.mkdir(parents=True, exist_ok=True)
        if a.only:
            # The cases not asked for keep their hashes.
            names = {c[0] for c in cases}
            kept = (line.split(None, 1) for line in HASHES.read_text(encoding="utf-8").splitlines())
            got = {k: h for h, k in kept if k.split("/")[0] not in names} | got
        lines = [f"{h}  {k}" for k, h in sorted(got.items())]
        HASHES.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
        print(f"recorded {len(got)} hashes from {len(cases)} cases to {HASHES.relative_to(ROOT)}")
        return
    # A hash whose case is gone from CASES counts as missing on a whole check.
    names = {c[0] for c in cases} | ({n for n in all_names() if n not in {c[0] for c in CASES}} if not (a.only or a.shard) else set())
    want = {}
    for line in HASHES.read_text(encoding="utf-8").splitlines():
        h, k = line.split(None, 1)
        if k.split("/")[0] in names:
            want[k] = h
    same = [k for k in want if got.get(k) == want[k]]
    diff = [k for k in want if k in got and got[k] != want[k]]
    missing = [k for k in want if k not in got]
    extra = [k for k in got if k not in want]
    for k in diff:
        print("DIFFERS", k)
    for k in missing:
        print("MISSING", k)
    for k in extra:
        print("NEW    ", k)
    print(f"{len(same)}/{len(want)} identical, {len(diff)} differ, {len(missing)} missing, {len(extra)} new, {len(errors)} errors")
    sys.exit(0 if not diff and not missing and not errors else 1)


if __name__ == "__main__":
    main()
