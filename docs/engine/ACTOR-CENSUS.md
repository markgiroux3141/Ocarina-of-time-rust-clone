# The actor census: the original's 429 actors, sorted for the general engine

Written by `scripts/actor_census.py`; don't edit it by hand. The sorting is by hand, in
[actor-census.txt](actor-census.txt) (change it there and run the script); the sizes, places and
ties are read from the code and from `out/census.json`. What it's for:
[ARCHITECTURE.md](ARCHITECTURE.md).

**Lines** are lines of code without comments. **Tied** actors are those whose code names something
of the original's world: a scene, a story flag, the time, Link's age, an entrance, a text by its
number, or a place by its coordinates. It's a text scan, a guide to the work and not a proof.

## The kinds

| Kind | Actors | Lines | Tied | What it is, and what becomes of it |
|---|---|---|---|---|
| [Parts](#parts) | 186 | 44,619 | 65 | What a place is built from: doors, lifts, switches, pots, signs. Each becomes settings of a shared behaviour |
| [The hero](#the-hero) | 17 | 20,623 | 5 | Link, his items and spells, Navi, Epona. Moved over with their tests, not rewritten |
| [Enemies](#enemies) | 51 | 42,224 | 16 | Creatures that fight. Each keeps its own behaviour, moved over one by one, with settings |
| [Critters](#critters) | 9 | 5,479 | 5 | Creatures that don't. As the enemies |
| [People](#people) | 59 | 39,351 | 57 | A model with animations, ready-made behaviours (stand, walk a path, watch, sell, trade), and words and conditions that belong to the project |
| [Bosses](#bosses) | 29 | 37,975 | 15 | Bosses and mini-bosses with their parts. A script each, in the project |
| [Minigames](#minigames) | 21 | 12,674 | 16 | A script each, in the project |
| [Cutscenes](#cutscenes) | 27 | 16,564 | 16 | The cast, sets and lights of cutscenes. Cues on a timeline that moves ordinary characters and props |
| [One-off pieces](#one-off-pieces) | 7 | 1,580 | 4 | One place's own set piece. A script each, in the project |
| [Effects](#effects) | 8 | 1,329 | 0 | Particles and song visuals. Part of the engine's effects |
| [Unused](#unused) | 15 | 2,784 | 1 | Placed nowhere in the game, or broken in the original. Left out |
| **All** | **429** | **225,202** | **200** | |

## What they're tied to

| Kind | scene | story | time | age | exit | text | place |
|---|---|---|---|---|---|---|---|
| Parts | 22 | 32 | 8 | 31 | 5 | 6 | 8 |
| The hero | 4 | 2 | 1 | 4 | 2 | 1 | 1 |
| Enemies | - | 2 | 3 | 6 | - | 2 | 7 |
| Critters | 5 | 5 | 2 | 2 | 1 | 1 | 2 |
| People | 20 | 49 | 18 | 30 | 11 | 39 | 3 |
| Bosses | - | 11 | - | 4 | 2 | 3 | 12 |
| Minigames | 1 | 11 | 1 | 4 | 1 | 9 | 8 |
| Cutscenes | 7 | 9 | - | 4 | 3 | 5 | 9 |
| One-off pieces | - | 2 | - | 1 | - | - | 2 |
| Effects | - | - | - | - | - | - | - |
| Unused | 1 | 1 | - | 1 | - | 1 | - |

## The behaviours the parts come down to

186 actors, 26 behaviours. "Placed" counts them over the game's scenes (each scene by
the layer that has the most).

| Behaviour | Actors | Lines | Placed | |
|---|---|---|---|---|
| breaks | 27 | 6,408 | 978 | `Bg_Bombwall`, `Bg_Breakwall`, `Bg_Gnd_Soulmeiro`, `Bg_Haka_Tubo`, `Bg_Haka_Zou`, `Bg_Hidan_Kowarerukabe`, `Bg_Ice_Shelter`, `Bg_Jya_Bombchuiwa`, `Bg_Jya_Bombiwa`, `Bg_Jya_Haheniron`, `Bg_Jya_Ironobj`, `Bg_Mizu_Bwall`, `Bg_Spot08_Bakudankabe`, `Bg_Spot11_Bakudankabe`, `Bg_Spot16_Bombstone`, `Bg_Spot17_Bakudankabe`, `Bg_Ydan_Sp`, `En_Bombf`, `En_Ishi`, `En_Kusa`, `Obj_Bombiwa`, `Obj_Comb`, `Obj_Hamishi`, `Obj_Ice_Poly`, `Obj_Kibako`, `Obj_Kibako2`, `Obj_Tsubo` |
| moves | 24 | 4,135 | 98 | `Bg_Ddan_Jd`, `Bg_Ddan_Kd`, `Bg_Gnd_Firemeiro`, `Bg_Haka_MeganeBG`, `Bg_Haka_Ship`, `Bg_Hidan_Dalm`, `Bg_Hidan_Fslift`, `Bg_Hidan_Hamstep`, `Bg_Hidan_Hrock`, `Bg_Hidan_Rock`, `Bg_Hidan_Sima`, `Bg_Hidan_Syoku`, `Bg_Jya_1flift`, `Bg_Jya_Lift`, `Bg_Jya_Zurerukabe`, `Bg_Menkuri_Kaiten`, `Bg_Mizu_Movebg`, `Bg_Mori_Elevator`, `Bg_Mori_Hashira4`, `Bg_Spot08_Iceblock`, `Bg_Vb_Sima`, `Bg_Ydan_Hasi`, `Obj_Elevator`, `Obj_Lift` |
| opens | 22 | 3,535 | 81 | `Bg_Gate_Shutter`, `Bg_Gjyo_Bridge`, `Bg_Haka_Huta`, `Bg_Hidan_Kousi`, `Bg_Ice_Shutter`, `Bg_Ingate`, `Bg_Jya_Amishutter`, `Bg_Jya_Kanaami`, `Bg_Mizu_Shutter`, `Bg_Relay_Objects`, `Bg_Spot00_Hanebasi`, `Bg_Spot02_Objects`, `Bg_Spot03_Taki`, `Bg_Spot05_Soko`, `Bg_Spot12_Gate`, `Bg_Spot12_Saku`, `Bg_Spot15_Saku`, `Bg_Spot18_Futa`, `Bg_Treemouth`, `Bg_Zg`, `Demo_Kekkai`, `Door_Toki` |
| hazard | 21 | 5,392 | 362 | `Bg_Haka_Sgami`, `Bg_Haka_Trap`, `Bg_Hidan_Curtain`, `Bg_Hidan_Firewall`, `Bg_Hidan_Fwbig`, `Bg_Hidan_Rsekizou`, `Bg_Hidan_Sekizou`, `Bg_Ice_Turara`, `Bg_Jya_Goroiwa`, `Bg_Mizu_Uzu`, `Bg_Mori_Bigst`, `Bg_Mori_Rakkatenjo`, `Bg_Ydan_Maruta`, `Door_Killer`, `En_Fire_Rock`, `En_Goroiwa`, `En_Honotrap`, `En_Stream`, `En_Trap`, `En_Tubo_Trap`, `En_Yukabyun` |
| scenery | 16 | 2,220 | 166 | `Bg_Jya_Block`, `Bg_Spot00_Break`, `Bg_Spot01_Fusya`, `Bg_Spot01_Idohashira`, `Bg_Spot01_Idosoko`, `Bg_Spot01_Objects2`, `Bg_Spot07_Taki`, `Bg_Spot09_Obj`, `Bg_Spot16_Doughnut`, `Bg_Spot17_Funen`, `Bg_Toki_Hikari`, `Bg_Umajump`, `En_Hata`, `En_Tana`, `En_Wood02`, `Obj_Hana` |
| pushed | 10 | 2,748 | 81 | `Bg_Gnd_Iceblock`, `Bg_Haka`, `Bg_Haka_Gate`, `Bg_Ice_Objects`, `Bg_Jya_Cobra`, `Bg_Mori_Kaitenkabe`, `Bg_Spot15_Rrbox`, `Bg_Spot18_Obj`, `Obj_Makeoshihiki`, `Obj_Oshihiki` |
| switch | 10 | 3,353 | 374 | `Bg_Bdan_Switch`, `Bg_Jya_Megami`, `Bg_Menkuri_Eye`, `Bg_Po_Syokudai`, `En_G_Switch`, `Obj_Blockstop`, `Obj_Lightswitch`, `Obj_Roomtimer`, `Obj_Switch`, `Obj_Syokudai` |
| pickup | 8 | 2,585 | 310 | `En_Ex_Ruppy`, `En_Item00`, `En_Si`, `En_Wonder_Item`, `Item_B_Heart`, `Item_Etcetera`, `Item_Shield`, `Obj_Mure3` |
| spawner | 6 | 1,331 | 85 | `En_Anubice_Tag`, `En_Encount1`, `En_Encount2`, `Obj_Makekinsuta`, `Obj_Mure`, `Obj_Mure2` |
| water level | 6 | 1,158 | 21 | `Bg_Haka_Water`, `Bg_Mizu_Water`, `Bg_Mori_Idomizu`, `Bg_Spot01_Idomizu`, `Bg_Spot06_Objects`, `Bg_Spot11_Oasis` |
| sign | 5 | 2,338 | 187 | `En_A_Obj`, `En_Gs`, `En_Kanban`, `En_Wonder_Talk`, `En_Wonder_Talk2` |
| ambience | 4 | 1,551 | 340 | `En_Light`, `En_River_Sound`, `En_Weather_Tag`, `Object_Kankyo` |
| door | 4 | 1,651 | 308 | `Bg_Spot18_Shutter`, `Door_Gerudo`, `Door_Shutter`, `En_Door` |
| lens | 4 | 490 | 45 | `Bg_Gnd_Darkmeiro`, `Bg_Gnd_Nisekabe`, `Bg_Haka_Megane`, `Bg_Menkuri_Nisekabe` |
| chest | 3 | 774 | 196 | `Demo_Tre_Lgt`, `En_Box`, `En_Torch` |
| hookshot target | 3 | 607 | 52 | `Bg_Mori_Hashigo`, `En_Kakasi2`, `Obj_Hsblock` |
| companion hint | 2 | 332 | 78 | `Elf_Msg`, `Elf_Msg2` |
| song block | 2 | 625 | 30 | `Obj_Timeblock`, `Obj_Warp2block` |
| song spot | 2 | 544 | 36 | `En_Okarina_Tag`, `Shot_Sun` |
| exit | 1 | 231 | 33 | `Door_Ana` |
| lifted | 1 | 352 | 3 | `Bg_Heavy_Block` |
| light beam | 1 | 363 | 5 | `Mir_Ray` |
| room link | 1 | 309 | 98 | `En_Holl` |
| warp | 1 | 1,027 | 10 | `Door_Warp1` |
| warp pad | 1 | 171 | 7 | `Bg_Mjin` |
| water spout | 1 | 389 | 6 | `En_Siofuki` |

## Parts

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`En_Light`](../../crates/game/oot_actors/src/en_light.rs) | ambience | 222 | 234 |  | a flame |
| [`En_River_Sound`](../../crates/game/oot_actors/src/en_river_sound.rs) | ambience | 268 | 68 | scene | a sound by place or along a path |
| [`En_Weather_Tag`](../../crates/game/oot_actors/src/en_weather_tag.rs) | ambience | 350 | 20 | story, time | weather by nearness, by the story |
| [`Object_Kankyo`](../../crates/game/oot_actors/src/object_kankyo.rs) | ambience | 711 | 18 | scene, exit | dust, snow, sparks, by type and scene |
| [`Bg_Bombwall`](../../crates/game/oot_actors/src/bg_bombwall.rs) | breaks | 205 | 5 |  | bombable wall |
| [`Bg_Breakwall`](../../crates/game/oot_actors/src/bg_breakwall.rs) | breaks | 331 | 24 | story, place | bombable wall |
| [`Bg_Gnd_Soulmeiro`](../../crates/game/oot_actors/src/bg_gnd_soulmeiro.rs) | breaks | 154 | 3 |  | a web: by fire; lets the light in |
| [`Bg_Haka_Tubo`](../../crates/game/oot_actors/src/bg_haka_tubo.rs) | breaks | 195 | 4 |  | also a burning rim |
| [`Bg_Haka_Zou`](../../crates/game/oot_actors/src/bg_haka_zou.rs) | breaks | 327 | 5 |  | also a statue that falls into a bridge |
| [`Bg_Hidan_Kowarerukabe`](../../crates/game/oot_actors/src/bg_hidan_kowarerukabe.rs) | breaks | 146 | 4 |  | bombable wall |
| [`Bg_Ice_Shelter`](../../crates/game/oot_actors/src/bg_ice_shelter.rs) | breaks | 303 | 16 |  | red ice: by blue fire |
| [`Bg_Jya_Bombchuiwa`](../../crates/game/oot_actors/src/bg_jya_bombchuiwa.rs) | breaks | 169 | 1 |  | bombable rock that lets the light in |
| [`Bg_Jya_Bombiwa`](../../crates/game/oot_actors/src/bg_jya_bombiwa.rs) | breaks | 90 | 1 |  | bombable rock |
| [`Bg_Jya_Haheniron`](../../crates/game/oot_actors/src/bg_jya_haheniron.rs) | breaks | 136 | - |  | its pieces |
| [`Bg_Jya_Ironobj`](../../crates/game/oot_actors/src/bg_jya_ironobj.rs) | breaks | 144 | 21 |  | by the Iron Knuckle's axe |
| [`Bg_Mizu_Bwall`](../../crates/game/oot_actors/src/bg_mizu_bwall.rs) | breaks | 173 | 4 |  | bombable wall |
| [`Bg_Spot08_Bakudankabe`](../../crates/game/oot_actors/src/bg_spot08_bakudankabe.rs) | breaks | 153 | 1 |  | bombable wall |
| [`Bg_Spot11_Bakudankabe`](../../crates/game/oot_actors/src/bg_spot11_bakudankabe.rs) | breaks | 111 | 2 |  | bombable wall |
| [`Bg_Spot16_Bombstone`](../../crates/game/oot_actors/src/bg_spot16_bombstone.rs) | breaks | 487 | 1 | story | bombable boulder |
| [`Bg_Spot17_Bakudankabe`](../../crates/game/oot_actors/src/bg_spot17_bakudankabe.rs) | breaks | 105 | 1 |  | bombable wall |
| [`Bg_Ydan_Sp`](../../crates/game/oot_actors/src/bg_ydan_sp.rs) | breaks | 454 | 10 |  | webs: by fire, or a fall |
| [`En_Bombf`](../../crates/game/oot_actors/src/en_bombf.rs) | breaks | 443 | 60 |  | the Bomb Flower: lifted, grows back |
| [`En_Ishi`](../../crates/game/oot_actors/src/en_ishi.rs) | breaks | 402 | 80 |  | rocks, lifted and thrown |
| [`En_Kusa`](../../crates/game/oot_actors/src/en_kusa.rs) | breaks | 408 | 119 |  | bushes, lifted and thrown |
| [`Obj_Bombiwa`](../../crates/game/oot_actors/src/obj_bombiwa.rs) | breaks | 135 | 125 |  | bombable boulder |
| [`Obj_Comb`](../../crates/game/oot_actors/src/obj_comb.rs) | breaks | 196 | 10 |  | beehives |
| [`Obj_Hamishi`](../../crates/game/oot_actors/src/obj_hamishi.rs) | breaks | 180 | 35 |  | the hammer's boulder |
| [`Obj_Ice_Poly`](../../crates/game/oot_actors/src/obj_ice_poly.rs) | breaks | 198 | - |  | ice round a switch: by fire |
| [`Obj_Kibako`](../../crates/game/oot_actors/src/obj_kibako.rs) | breaks | 259 | 6 |  | small crates, lifted and thrown |
| [`Obj_Kibako2`](../../crates/game/oot_actors/src/obj_kibako2.rs) | breaks | 185 | 78 |  | large crates |
| [`Obj_Tsubo`](../../crates/game/oot_actors/src/obj_tsubo.rs) | breaks | 319 | 362 |  | pots, lifted and thrown |
| [`Demo_Tre_Lgt`](../../crates/game/oot_actors/src/demo_tre_lgt.rs) | chest | 158 | - | age | its light |
| [`En_Box`](../../crates/game/oot_actors/src/en_box.rs) | chest | 586 | 195 | age |  |
| [`En_Torch`](../../crates/game/oot_actors/src/en_torch.rs) | chest | 30 | 1 |  | a grotto's: what it holds comes from the hole |
| [`Elf_Msg`](../../crates/game/oot_actors/src/elf_msg.rs) | companion hint | 187 | 43 |  | called out |
| [`Elf_Msg2`](../../crates/game/oot_actors/src/elf_msg2.rs) | companion hint | 145 | 35 |  | asked for |
| [`Bg_Spot18_Shutter`](../../crates/game/oot_actors/src/bg_spot18_shutter.rs) | door | 174 | 2 | story, age | Darunia's |
| [`Door_Gerudo`](../../crates/game/oot_actors/src/door_gerudo.rs) | door | 140 | 4 |  | barred, a small key |
| [`Door_Shutter`](../../crates/game/oot_actors/src/door_shutter.rs) | door | 914 | 182 | scene, story | the model and lock by dungeon, from the scene |
| [`En_Door`](../../crates/game/oot_actors/src/en_door.rs) | door | 423 | 120 | scene, story, time | the model by scene |
| [`Door_Ana`](../../crates/game/oot_actors/src/door_ana.rs) | exit | 231 | 33 | exit | a hole in the ground; a table of fifteen fixed destinations |
| [`Bg_Haka_Sgami`](../../crates/game/oot_actors/src/bg_haka_sgami.rs) | hazard | 247 | 3 | place | spinning blades |
| [`Bg_Haka_Trap`](../../crates/game/oot_actors/src/bg_haka_trap.rs) | hazard | 414 | 20 |  | guillotines, crushers, a fan |
| [`Bg_Hidan_Curtain`](../../crates/game/oot_actors/src/bg_hidan_curtain.rs) | hazard | 333 | 19 |  | a ring of fire |
| [`Bg_Hidan_Firewall`](../../crates/game/oot_actors/src/bg_hidan_firewall.rs) | hazard | 126 | 44 |  | a wall of fire, by nearness |
| [`Bg_Hidan_Fwbig`](../../crates/game/oot_actors/src/bg_hidan_fwbig.rs) | hazard | 263 | 4 |  | a big wall of fire; one chases |
| [`Bg_Hidan_Rsekizou`](../../crates/game/oot_actors/src/bg_hidan_rsekizou.rs) | hazard | 89 | 3 |  | a turning flamethrower |
| [`Bg_Hidan_Sekizou`](../../crates/game/oot_actors/src/bg_hidan_sekizou.rs) | hazard | 199 | 2 |  | a flamethrower |
| [`Bg_Ice_Turara`](../../crates/game/oot_actors/src/bg_ice_turara.rs) | hazard | 166 | 90 |  | icicles, by nearness |
| [`Bg_Jya_Goroiwa`](../../crates/game/oot_actors/src/bg_jya_goroiwa.rs) | hazard | 153 | 3 |  | a boulder in a trough |
| [`Bg_Mizu_Uzu`](../../crates/game/oot_actors/src/bg_mizu_uzu.rs) | hazard | 38 | 2 |  | a whirl solid without the iron boots |
| [`Bg_Mori_Bigst`](../../crates/game/oot_actors/src/bg_mori_bigst.rs) | hazard | 192 | 1 |  | the ceiling that falls with the Stalfos fight |
| [`Bg_Mori_Rakkatenjo`](../../crates/game/oot_actors/src/bg_mori_rakkatenjo.rs) | hazard | 171 | 1 |  | the ceiling that falls |
| [`Bg_Ydan_Maruta`](../../crates/game/oot_actors/src/bg_ydan_maruta.rs) | hazard | 225 | 2 |  | a rolling log; also a falling ladder |
| [`Door_Killer`](../../crates/game/oot_actors/src/door_killer.rs) | hazard | 443 | 10 |  | a false door that falls |
| [`En_Fire_Rock`](../../crates/game/oot_actors/src/en_fire_rock.rs) | hazard | 414 | 50 |  | falling burning rocks |
| [`En_Goroiwa`](../../crates/game/oot_actors/src/en_goroiwa.rs) | hazard | 605 | 20 | scene | a boulder along a path |
| [`En_Honotrap`](../../crates/game/oot_actors/src/en_honotrap.rs) | hazard | 515 | 1 |  | a false eye that shoots fire |
| [`En_Stream`](../../crates/game/oot_actors/src/en_stream.rs) | hazard | 106 | 8 |  | an underwater whirlpool |
| [`En_Trap`](../../crates/game/oot_actors/src/en_trap.rs) | hazard | 317 | 35 |  | blade traps |
| [`En_Tubo_Trap`](../../crates/game/oot_actors/src/en_tubo_trap.rs) | hazard | 215 | 23 | age | flying pots |
| [`En_Yukabyun`](../../crates/game/oot_actors/src/en_yukabyun.rs) | hazard | 161 | 21 |  | flying floor tiles |
| [`Bg_Mori_Hashigo`](../../crates/game/oot_actors/src/bg_mori_hashigo.rs) | hookshot target | 193 | - |  | a ladder let down by a shot |
| [`En_Kakasi2`](../../crates/game/oot_actors/src/en_kakasi2.rs) | hookshot target | 243 | 17 | story | the scarecrow, by his song |
| [`Obj_Hsblock`](../../crates/game/oot_actors/src/obj_hsblock.rs) | hookshot target | 171 | 35 | scene | its colour by scene |
| [`Bg_Gnd_Darkmeiro`](../../crates/game/oot_actors/src/bg_gnd_darkmeiro.rs) | lens | 276 | 22 |  | a hidden path; also timed clear blocks |
| [`Bg_Gnd_Nisekabe`](../../crates/game/oot_actors/src/bg_gnd_nisekabe.rs) | lens | 40 | 2 |  | a false wall |
| [`Bg_Haka_Megane`](../../crates/game/oot_actors/src/bg_haka_megane.rs) | lens | 136 | 19 |  | false walls and hidden floors |
| [`Bg_Menkuri_Nisekabe`](../../crates/game/oot_actors/src/bg_menkuri_nisekabe.rs) | lens | 38 | 2 |  | a false wall |
| [`Bg_Heavy_Block`](../../crates/game/oot_actors/src/bg_heavy_block.rs) | lifted | 352 | 3 | scene, place | the Golden Gauntlets' pillars |
| [`Mir_Ray`](../../crates/game/oot_actors/src/mir_ray.rs) | light beam | 363 | 5 |  | ten beams in its table |
| [`Bg_Ddan_Jd`](../../crates/game/oot_actors/src/bg_ddan_jd.rs) | moves | 189 | 3 |  |  |
| [`Bg_Ddan_Kd`](../../crates/game/oot_actors/src/bg_ddan_kd.rs) | moves | 216 | 1 |  | drops once, by two explosions |
| [`Bg_Gnd_Firemeiro`](../../crates/game/oot_actors/src/bg_gnd_firemeiro.rs) | moves | 107 | 1 |  | sinks under weight |
| [`Bg_Haka_MeganeBG`](../../crates/game/oot_actors/src/bg_haka_meganebg.rs) | moves | 184 | 6 |  | one seen only by the Lens; also a gate |
| [`Bg_Haka_Ship`](../../crates/game/oot_actors/src/bg_haka_ship.rs) | moves | 207 | 1 | place | the ferry, along a course in its code |
| [`Bg_Hidan_Dalm`](../../crates/game/oot_actors/src/bg_hidan_dalm.rs) | moves | 136 | 19 | place | knocked out by the hammer |
| [`Bg_Hidan_Fslift`](../../crates/game/oot_actors/src/bg_hidan_fslift.rs) | moves | 108 | 1 |  |  |
| [`Bg_Hidan_Hamstep`](../../crates/game/oot_actors/src/bg_hidan_hamstep.rs) | moves | 288 | 1 |  | by the hammer |
| [`Bg_Hidan_Hrock`](../../crates/game/oot_actors/src/bg_hidan_hrock.rs) | moves | 142 | 4 |  | by the hammer |
| [`Bg_Hidan_Rock`](../../crates/game/oot_actors/src/bg_hidan_rock.rs) | moves | 291 | 3 |  | rides a flame; one is pushed |
| [`Bg_Hidan_Sima`](../../crates/game/oot_actors/src/bg_hidan_sima.rs) | moves | 180 | 10 |  | sinks under weight; also a flamethrower raft |
| [`Bg_Hidan_Syoku`](../../crates/game/oot_actors/src/bg_hidan_syoku.rs) | moves | 80 | 1 |  |  |
| [`Bg_Jya_1flift`](../../crates/game/oot_actors/src/bg_jya_1flift.rs) | moves | 163 | 2 | age |  |
| [`Bg_Jya_Lift`](../../crates/game/oot_actors/src/bg_jya_lift.rs) | moves | 124 | 2 |  |  |
| [`Bg_Jya_Zurerukabe`](../../crates/game/oot_actors/src/bg_jya_zurerukabe.rs) | moves | 108 | 4 |  | a wall climbed as it slides |
| [`Bg_Menkuri_Kaiten`](../../crates/game/oot_actors/src/bg_menkuri_kaiten.rs) | moves | 48 | 1 |  | turns |
| [`Bg_Mizu_Movebg`](../../crates/game/oot_actors/src/bg_mizu_movebg.rs) | moves | 249 | 17 |  | floats on the water; also a statue with a target |
| [`Bg_Mori_Elevator`](../../crates/game/oot_actors/src/bg_mori_elevator.rs) | moves | 215 | 2 |  |  |
| [`Bg_Mori_Hashira4`](../../crates/game/oot_actors/src/bg_mori_hashira4.rs) | moves | 130 | 4 |  | turns; also a gate |
| [`Bg_Spot08_Iceblock`](../../crates/game/oot_actors/src/bg_spot08_iceblock.rs) | moves | 226 | 10 | age | floes that bob and tip |
| [`Bg_Vb_Sima`](../../crates/game/oot_actors/src/bg_vb_sima.rs) | moves | 94 | - |  | told by Volvagia |
| [`Bg_Ydan_Hasi`](../../crates/game/oot_actors/src/bg_ydan_hasi.rs) | moves | 304 | 4 |  | also the room's water |
| [`Obj_Elevator`](../../crates/game/oot_actors/src/obj_elevator.rs) | moves | 129 | - |  |  |
| [`Obj_Lift`](../../crates/game/oot_actors/src/obj_lift.rs) | moves | 217 | 1 |  | collapses under Link |
| [`Bg_Gate_Shutter`](../../crates/game/oot_actors/src/bg_gate_shutter.rs) | opens | 149 | 1 | scene, story | set by its guard |
| [`Bg_Gjyo_Bridge`](../../crates/game/oot_actors/src/bg_gjyo_bridge.rs) | opens | 113 | 1 | story | the rainbow bridge; by the medallions |
| [`Bg_Haka_Huta`](../../crates/game/oot_actors/src/bg_haka_huta.rs) | opens | 155 | 5 |  | a coffin's lid |
| [`Bg_Hidan_Kousi`](../../crates/game/oot_actors/src/bg_hidan_kousi.rs) | opens | 115 | 11 |  |  |
| [`Bg_Ice_Shutter`](../../crates/game/oot_actors/src/bg_ice_shutter.rs) | opens | 120 | 4 |  |  |
| [`Bg_Ingate`](../../crates/game/oot_actors/src/bg_ingate.rs) | opens | 125 | 4 | scene, story, age | Ingo's gates; by the story |
| [`Bg_Jya_Amishutter`](../../crates/game/oot_actors/src/bg_jya_amishutter.rs) | opens | 69 | 1 |  | by Link's nearness |
| [`Bg_Jya_Kanaami`](../../crates/game/oot_actors/src/bg_jya_kanaami.rs) | opens | 88 | 2 |  | falls into a bridge |
| [`Bg_Mizu_Shutter`](../../crates/game/oot_actors/src/bg_mizu_shutter.rs) | opens | 146 | 6 |  |  |
| [`Bg_Relay_Objects`](../../crates/game/oot_actors/src/bg_relay_objects.rs) | opens | 232 | 6 | story | the race's doors; also the windmill's gear |
| [`Bg_Spot00_Hanebasi`](../../crates/game/oot_actors/src/bg_spot00_hanebasi.rs) | opens | 337 | 1 | scene, story, time, age, exit, place | the drawbridge; by the time of day |
| [`Bg_Spot02_Objects`](../../crates/game/oot_actors/src/bg_spot02_objects.rs) | opens | 408 | 11 | scene, story, age | also a tomb's explosion and the graveyard's scenery |
| [`Bg_Spot03_Taki`](../../crates/game/oot_actors/src/bg_spot03_taki.rs) | opens | 238 | 1 |  | Zora's River's waterfall |
| [`Bg_Spot05_Soko`](../../crates/game/oot_actors/src/bg_spot05_soko.rs) | opens | 112 | 5 | age | also a block only a child meets |
| [`Bg_Spot12_Gate`](../../crates/game/oot_actors/src/bg_spot12_gate.rs) | opens | 102 | 1 |  |  |
| [`Bg_Spot12_Saku`](../../crates/game/oot_actors/src/bg_spot12_saku.rs) | opens | 97 | 1 |  |  |
| [`Bg_Spot15_Saku`](../../crates/game/oot_actors/src/bg_spot15_saku.rs) | opens | 115 | 1 | story | set by its guard |
| [`Bg_Spot18_Futa`](../../crates/game/oot_actors/src/bg_spot18_futa.rs) | opens | 72 | - |  | the urn's lid |
| [`Bg_Treemouth`](../../crates/game/oot_actors/src/bg_treemouth.rs) | opens | 283 | 1 | story, age, text | the Deku Tree's mouth; by the story |
| [`Bg_Zg`](../../crates/game/oot_actors/src/bg_zg.rs) | opens | 84 | 11 |  |  |
| [`Demo_Kekkai`](../../crates/game/oot_actors/src/demo_kekkai.rs) | opens | 307 | 7 |  | the barriers of the six trials |
| [`Door_Toki`](../../crates/game/oot_actors/src/door_toki.rs) | opens | 68 | - | story | the Door of Time's solid half |
| [`En_Ex_Ruppy`](../../crates/game/oot_actors/src/en_ex_ruppy.rs) | pickup | 347 | - | story | rupees others spawn |
| [`En_Item00`](../../crates/game/oot_actors/src/en_item00.rs) | pickup | 865 | 164 | age | rupees, hearts, ammo, keys |
| [`En_Si`](../../crates/game/oot_actors/src/en_si.rs) | pickup | 176 | - |  | the Skulltula token |
| [`En_Wonder_Item`](../../crates/game/oot_actors/src/en_wonder_item.rs) | pickup | 409 | 133 |  | unseen, by nearness, a hit or tag points |
| [`Item_B_Heart`](../../crates/game/oot_actors/src/item_b_heart.rs) | pickup | 82 | - |  | a boss's heart container |
| [`Item_Etcetera`](../../crates/game/oot_actors/src/item_etcetera.rs) | pickup | 313 | 7 | story | one item lying in the world; some with their story |
| [`Item_Shield`](../../crates/game/oot_actors/src/item_shield.rs) | pickup | 215 | 3 |  | also the shield burning |
| [`Obj_Mure3`](../../crates/game/oot_actors/src/obj_mure3.rs) | pickup | 178 | 3 |  | rupees in a pattern |
| [`Bg_Gnd_Iceblock`](../../crates/game/oot_actors/src/bg_gnd_iceblock.rs) | pushed | 206 | 2 |  | slides until something stops it; its room's grid in its code |
| [`Bg_Haka`](../../crates/game/oot_actors/src/bg_haka.rs) | pushed | 178 | 22 | scene, time, age | gravestones; by the time and the scene |
| [`Bg_Haka_Gate`](../../crates/game/oot_actors/src/bg_haka_gate.rs) | pushed | 332 | 8 |  | turns; the eye of truth's riddle in its code |
| [`Bg_Ice_Objects`](../../crates/game/oot_actors/src/bg_ice_objects.rs) | pushed | 142 | 1 |  | slides until something stops it; its room's grid in its code |
| [`Bg_Jya_Cobra`](../../crates/game/oot_actors/src/bg_jya_cobra.rs) | pushed | 412 | 1 |  | turns, and throws light |
| [`Bg_Mori_Kaitenkabe`](../../crates/game/oot_actors/src/bg_mori_kaitenkabe.rs) | pushed | 145 | 1 |  | turns |
| [`Bg_Spot15_Rrbox`](../../crates/game/oot_actors/src/bg_spot15_rrbox.rs) | pushed | 318 | 11 | scene, story |  |
| [`Bg_Spot18_Obj`](../../crates/game/oot_actors/src/bg_spot18_obj.rs) | pushed | 239 | 2 | age | once, along a course |
| [`Obj_Makeoshihiki`](../../crates/game/oot_actors/src/obj_makeoshihiki.rs) | pushed | 143 | 2 | place | a block that remembers which of three places it was left |
| [`Obj_Oshihiki`](../../crates/game/oot_actors/src/obj_oshihiki.rs) | pushed | 633 | 31 | scene | its colour by scene |
| [`En_Holl`](../../crates/game/oot_actors/src/en_holl.rs) | room link | 309 | 98 | scene, exit | its fade and size by type, some by scene |
| [`Bg_Jya_Block`](../../crates/game/oot_actors/src/bg_jya_block.rs) | scenery | 55 | 3 | age | a child's |
| [`Bg_Spot00_Break`](../../crates/game/oot_actors/src/bg_spot00_break.rs) | scenery | 75 | 4 | age |  |
| [`Bg_Spot01_Fusya`](../../crates/game/oot_actors/src/bg_spot01_fusya.rs) | scenery | 77 | 2 | story | turns |
| [`Bg_Spot01_Idohashira`](../../crates/game/oot_actors/src/bg_spot01_idohashira.rs) | scenery | 235 | 1 | story, age | breaks in a cutscene |
| [`Bg_Spot01_Idosoko`](../../crates/game/oot_actors/src/bg_spot01_idosoko.rs) | scenery | 36 | 1 | age | an adult's |
| [`Bg_Spot01_Objects2`](../../crates/game/oot_actors/src/bg_spot01_objects2.rs) | scenery | 184 | 4 | time | posters by day |
| [`Bg_Spot07_Taki`](../../crates/game/oot_actors/src/bg_spot07_taki.rs) | scenery | 147 | 2 | age | falls, frozen for an adult |
| [`Bg_Spot09_Obj`](../../crates/game/oot_actors/src/bg_spot09_obj.rs) | scenery | 147 | 6 | story, age | bridges and a tent, by the story |
| [`Bg_Spot16_Doughnut`](../../crates/game/oot_actors/src/bg_spot16_doughnut.rs) | scenery | 163 | 5 | scene, story, age | the ring of cloud |
| [`Bg_Spot17_Funen`](../../crates/game/oot_actors/src/bg_spot17_funen.rs) | scenery | 62 | 9 |  | smoke |
| [`Bg_Toki_Hikari`](../../crates/game/oot_actors/src/bg_toki_hikari.rs) | scenery | 171 | 2 | story, age | windows and their light |
| [`Bg_Umajump`](../../crates/game/oot_actors/src/bg_umajump.rs) | scenery | 82 | 11 | story | a fence horses jump |
| [`En_Hata`](../../crates/game/oot_actors/src/en_hata.rs) | scenery | 172 | 37 |  | a flag in the wind |
| [`En_Tana`](../../crates/game/oot_actors/src/en_tana.rs) | scenery | 70 | 8 |  | shelves |
| [`En_Wood02`](../../crates/game/oot_actors/src/en_wood02.rs) | scenery | 443 | 56 |  | trees and bushes that drop things |
| [`Obj_Hana`](../../crates/game/oot_actors/src/obj_hana.rs) | scenery | 101 | 15 | story |  |
| [`En_A_Obj`](../../crates/game/oot_actors/src/en_a_obj.rs) | sign | 368 | 31 |  | also a handful of plain props |
| [`En_Gs`](../../crates/game/oot_actors/src/en_gs.rs) | sign | 648 | 40 | text | gossip stones: hints, songs, and a rocket |
| [`En_Kanban`](../../crates/game/oot_actors/src/en_kanban.rs) | sign | 864 | 36 | time, age | cut and pieced back |
| [`En_Wonder_Talk`](../../crates/game/oot_actors/src/en_wonder_talk.rs) | sign | 253 | 5 | story, age, text | unseen; four fixed places |
| [`En_Wonder_Talk2`](../../crates/game/oot_actors/src/en_wonder_talk2.rs) | sign | 205 | 75 | scene, text | unseen |
| [`Obj_Timeblock`](../../crates/game/oot_actors/src/obj_timeblock.rs) | song block | 396 | 24 | age |  |
| [`Obj_Warp2block`](../../crates/game/oot_actors/src/obj_warp2block.rs) | song block | 229 | 6 |  | changes places |
| [`En_Okarina_Tag`](../../crates/game/oot_actors/src/en_okarina_tag.rs) | song spot | 352 | 17 | scene, story, age, text | ten kinds, several one place's own |
| [`Shot_Sun`](../../crates/game/oot_actors/src/shot_sun.rs) | song spot | 192 | 19 | time, place | also the sun over Lake Hylia |
| [`En_Anubice_Tag`](../../crates/game/oot_actors/src/en_anubice_tag.rs) | spawner | 67 | 4 |  | an Anubis kept opposite Link |
| [`En_Encount1`](../../crates/game/oot_actors/src/en_encount1.rs) | spawner | 306 | 4 | scene, time | enemies round Link; by scene and time |
| [`En_Encount2`](../../crates/game/oot_actors/src/en_encount2.rs) | spawner | 347 | 2 | scene, story, age | falling rocks; by scene and story |
| [`Obj_Makekinsuta`](../../crates/game/oot_actors/src/obj_makekinsuta.rs) | spawner | 87 | 9 |  | a Gold Skulltula, by bugs |
| [`Obj_Mure`](../../crates/game/oot_actors/src/obj_mure.rs) | spawner | 355 | 25 |  | groups of critters |
| [`Obj_Mure2`](../../crates/game/oot_actors/src/obj_mure2.rs) | spawner | 169 | 41 |  | groups of bushes and rocks |
| [`Bg_Bdan_Switch`](../../crates/game/oot_actors/src/bg_bdan_switch.rs) | switch | 539 | 7 |  | floor and tall, Jabu-Jabu's |
| [`Bg_Jya_Megami`](../../crates/game/oot_actors/src/bg_jya_megami.rs) | switch | 220 | 1 |  | by light, then breaks apart |
| [`Bg_Menkuri_Eye`](../../crates/game/oot_actors/src/bg_menkuri_eye.rs) | switch | 121 | 4 |  | four shot together |
| [`Bg_Po_Syokudai`](../../crates/game/oot_actors/src/bg_po_syokudai.rs) | switch | 129 | 7 |  | torches in four colours, each for a Poe sister |
| [`En_G_Switch`](../../crates/game/oot_actors/src/en_g_switch.rs) | switch | 582 | 109 | scene, age | by silver rupees; also two minigames' targets |
| [`Obj_Blockstop`](../../crates/game/oot_actors/src/obj_blockstop.rs) | switch | 46 | 8 |  | by a pushed block |
| [`Obj_Lightswitch`](../../crates/game/oot_actors/src/obj_lightswitch.rs) | switch | 421 | 13 |  | by the mirror shield's light |
| [`Obj_Roomtimer`](../../crates/game/oot_actors/src/obj_roomtimer.rs) | switch | 108 | 9 |  | by the room's enemies, against a clock |
| [`Obj_Switch`](../../crates/game/oot_actors/src/obj_switch.rs) | switch | 828 | 76 |  | floor, rusty, eye, crystal |
| [`Obj_Syokudai`](../../crates/game/oot_actors/src/obj_syokudai.rs) | switch | 359 | 140 |  | torches |
| [`Door_Warp1`](../../crates/game/oot_actors/src/door_warp1.rs) | warp | 1,027 | 10 | scene, story, age, exit, text | the boss's blue warp; where it leads and its cutscenes are by scene |
| [`Bg_Mjin`](../../crates/game/oot_actors/src/bg_mjin.rs) | warp pad | 171 | 7 |  |  |
| [`Bg_Haka_Water`](../../crates/game/oot_actors/src/bg_haka_water.rs) | water level | 121 | 1 |  | by a switch |
| [`Bg_Mizu_Water`](../../crates/game/oot_actors/src/bg_mizu_water.rs) | water level | 224 | 11 |  | by a song at three places |
| [`Bg_Mori_Idomizu`](../../crates/game/oot_actors/src/bg_mori_idomizu.rs) | water level | 158 | 3 |  | by a switch |
| [`Bg_Spot01_Idomizu`](../../crates/game/oot_actors/src/bg_spot01_idomizu.rs) | water level | 94 | 1 | story, age | by the story |
| [`Bg_Spot06_Objects`](../../crates/game/oot_actors/src/bg_spot06_objects.rs) | water level | 435 | 4 | story, age | Lake Hylia's, by the story; also a gate and a lock |
| [`Bg_Spot11_Oasis`](../../crates/game/oot_actors/src/bg_spot11_oasis.rs) | water level | 126 | 1 |  | by a song |
| [`En_Siofuki`](../../crates/game/oot_actors/src/en_siofuki.rs) | water spout | 389 | 6 |  | lifts Link |

## The hero

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`En_Elf`](../../crates/game/oot_actors/src/en_elf.rs) | companion | 1,354 | 3 | scene | Navi; also the healing fairies (a critter) |
| [`Arms_Hook`](../../crates/game/oot_actors/src/arms_hook.rs) | item | 415 | - |  | hookshot, longshot |
| [`Arrow_Fire`](../../crates/game/oot_actors/src/arrow_fire.rs) | item | 28 | - |  |  |
| [`Arrow_Ice`](../../crates/game/oot_actors/src/arrow_ice.rs) | item | 28 | - |  |  |
| [`Arrow_Light`](../../crates/game/oot_actors/src/arrow_light.rs) | item | 28 | - |  |  |
| [`En_Arrow`](../../crates/game/oot_actors/src/en_arrow.rs) | item | 581 | - |  | arrows, seeds, thrown nuts |
| [`En_Bom`](../../crates/game/oot_actors/src/en_bom.rs) | item | 339 | - |  | bomb |
| [`En_Bom_Chu`](../../crates/game/oot_actors/src/en_bom_chu.rs) | item | 378 | - |  | Bombchu |
| [`En_Boom`](../../crates/game/oot_actors/src/en_boom.rs) | item | 234 | - |  | boomerang |
| [`En_M_Fire1`](../../crates/game/oot_actors/src/en_m_fire1.rs) | item | 65 | - |  | the Deku Nut's stun |
| [`En_M_Thunder`](../../crates/game/oot_actors/src/en_m_thunder.rs) | item | 467 | - |  | the spin attack |
| [`Obj_Bean`](../../crates/game/oot_actors/src/obj_bean.rs) | item | 723 | 11 | scene, age | the magic bean's soil, seedling and ride |
| [`Player`](../../crates/game/oot_actors/src/player.rs) | link | 12,397 | - | scene, story, age, exit, text, place | his scene and entrance checks move to the project |
| [`En_Horse`](../../crates/game/oot_actors/src/en_horse.rs) | mount | 2,940 | 2 | scene, story, time, age, exit | Epona and the rental horse; where she may be ridden is by scene |
| [`Magic_Dark`](../../crates/game/oot_actors/src/magic_dark.rs) | spell | 224 | - | age | Nayru's Love |
| [`Magic_Fire`](../../crates/game/oot_actors/src/magic_fire.rs) | spell | 253 | - |  | Din's Fire |
| [`Magic_Wind`](../../crates/game/oot_actors/src/magic_wind.rs) | spell | 169 | - |  | Farore's Wind |

## Enemies

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`En_GeldB`](../../crates/game/oot_actors/src/en_geldb.rs) | fights | 1,475 | 4 | text, place | Gerudo thief |
| [`En_Ik`](../../crates/game/oot_actors/src/en_ik.rs) | fights | 1,202 | 5 | story, place | Iron Knuckle; also Nabooru's scene |
| [`En_Test`](../../crates/game/oot_actors/src/en_test.rs) | fights | 1,774 | 10 |  | Stalfos |
| [`En_Wf`](../../crates/game/oot_actors/src/en_wf.rs) | fights | 1,332 | 12 |  | Wolfos |
| [`En_Zf`](../../crates/game/oot_actors/src/en_zf.rs) | fights | 2,204 | 12 | place | Lizalfos, Dinolfos; one room's platforms in its code |
| [`En_Anubice`](../../crates/game/oot_actors/src/en_anubice.rs) | flies | 460 | - |  | Anubis |
| [`En_Attack_Niw`](../../crates/game/oot_actors/src/en_attack_niw.rs) | flies | 470 | - |  | the cuccos' revenge |
| [`En_Bb`](../../crates/game/oot_actors/src/en_bb.rs) | flies | 1,410 | 41 |  | Bubble |
| [`En_Bili`](../../crates/game/oot_actors/src/en_bili.rs) | flies | 814 | 19 |  | Biri |
| [`En_Bubble`](../../crates/game/oot_actors/src/en_bubble.rs) | flies | 433 | 18 |  | Shabom |
| [`En_Crow`](../../crates/game/oot_actors/src/en_crow.rs) | flies | 601 | 24 |  | Guay |
| [`En_Firefly`](../../crates/game/oot_actors/src/en_firefly.rs) | flies | 835 | 95 |  | Keese |
| [`En_Peehat`](../../crates/game/oot_actors/src/en_peehat.rs) | flies | 1,140 | 7 | time | Peahat, and its larvae; by day and night |
| [`En_Po_Field`](../../crates/game/oot_actors/src/en_po_field.rs) | flies | 1,235 | 10 |  | the field's Poes: ten fixed places share one |
| [`En_Poh`](../../crates/game/oot_actors/src/en_poh.rs) | flies | 1,427 | 3 |  | Poe; also the composer brothers |
| [`En_Vali`](../../crates/game/oot_actors/src/en_vali.rs) | flies | 836 | 5 |  | Bari |
| [`En_Floormas`](../../crates/game/oot_actors/src/en_floormas.rs) | grabs | 1,043 | 5 | age | Floormaster |
| [`En_Rd`](../../crates/game/oot_actors/src/en_rd.rs) | grabs | 1,110 | 33 | age | ReDead, Gibdo |
| [`En_Rr`](../../crates/game/oot_actors/src/en_rr.rs) | grabs | 963 | 11 | text | Like Like |
| [`En_Wallmas`](../../crates/game/oot_actors/src/en_wallmas.rs) | grabs | 686 | 14 | age, place | Wallmaster |
| [`En_St`](../../crates/game/oot_actors/src/en_st.rs) | hangs | 992 | 32 |  | Skulltula |
| [`En_Sw`](../../crates/game/oot_actors/src/en_sw.rs) | hangs | 972 | 96 | time, place | Skullwalltula, Gold Skulltula |
| [`En_Dekunuts`](../../crates/game/oot_actors/src/en_dekunuts.rs) | hides | 620 | 9 |  | Mad Scrub |
| [`En_Dodojr`](../../crates/game/oot_actors/src/en_dodojr.rs) | hides | 700 | 9 | place | Baby Dodongo |
| [`En_Eiyer`](../../crates/game/oot_actors/src/en_eiyer.rs) | hides | 780 | 7 |  | Stinger on the ground |
| [`En_Hintnuts`](../../crates/game/oot_actors/src/en_hintnuts.rs) | hides | 603 | 5 |  | also a puzzle: three in order |
| [`En_Okuta`](../../crates/game/oot_actors/src/en_okuta.rs) | hides | 797 | 35 |  | Octorok, and its rock |
| [`En_Reeba`](../../crates/game/oot_actors/src/en_reeba.rs) | hides | 620 | - |  | Leever |
| [`En_Sb`](../../crates/game/oot_actors/src/en_sb.rs) | hides | 483 | 13 |  | Shell Blade |
| [`En_Shopnuts`](../../crates/game/oot_actors/src/en_shopnuts.rs) | hides | 345 | 21 | story | Business Scrub, before he sells |
| [`En_Mb`](../../crates/game/oot_actors/src/en_mb.rs) | patrols | 1,445 | 6 | place | Moblins |
| [`En_Ba`](../../crates/game/oot_actors/src/en_ba.rs) | rooted | 597 | 3 |  | tentacle |
| [`En_Brob`](../../crates/game/oot_actors/src/en_brob.rs) | rooted | 385 | 4 |  | Flobbery |
| [`En_Bx`](../../crates/game/oot_actors/src/en_bx.rs) | rooted | 292 | 5 |  | electric tentacle |
| [`En_Dekubaba`](../../crates/game/oot_actors/src/en_dekubaba.rs) | rooted | 1,081 | 24 | age | Deku Baba |
| [`En_Dha`](../../crates/game/oot_actors/src/en_dha.rs) | rooted | 407 | 10 | age | Dead Hand's hands |
| [`En_Fz`](../../crates/game/oot_actors/src/en_fz.rs) | rooted | 683 | 12 |  | Freezard |
| [`En_Karebaba`](../../crates/game/oot_actors/src/en_karebaba.rs) | rooted | 562 | 10 | age | withered Deku Baba |
| [`En_Vm`](../../crates/game/oot_actors/src/en_vm.rs) | rooted | 597 | 22 |  | Beamos |
| [`En_Anubice_Fire`](../../crates/game/oot_actors/src/en_anubice_fire.rs) | shot | 189 | - |  | Anubis's |
| [`En_Nutsball`](../../crates/game/oot_actors/src/en_nutsball.rs) | shot | 197 | - |  | the scrubs' |
| [`En_Skjneedle`](../../crates/game/oot_actors/src/en_skjneedle.rs) | shot | 95 | - |  | the Skull Kid's |
| [`En_Tp`](../../crates/game/oot_actors/src/en_tp.rs) | swims | 755 | 5 |  | Tailpasaran |
| [`En_Weiyer`](../../crates/game/oot_actors/src/en_weiyer.rs) | swims | 598 | 9 |  | Stinger in water |
| [`En_Am`](../../crates/game/oot_actors/src/en_am.rs) | walks | 929 | 23 |  | Armos; also a pushed statue |
| [`En_Bw`](../../crates/game/oot_actors/src/en_bw.rs) | walks | 939 | 18 |  | Torch Slug |
| [`En_Dodongo`](../../crates/game/oot_actors/src/en_dodongo.rs) | walks | 962 | 3 |  | Dodongo |
| [`En_Goma`](../../crates/game/oot_actors/src/en_goma.rs) | walks | 982 | 3 |  | Gohma's larvae and eggs |
| [`En_Ny`](../../crates/game/oot_actors/src/en_ny.rs) | walks | 558 | 11 |  | Spike |
| [`En_Skb`](../../crates/game/oot_actors/src/en_skb.rs) | walks | 638 | - | time | Stalchild |
| [`En_Tite`](../../crates/game/oot_actors/src/en_tite.rs) | walks | 971 | 37 |  | Tektite |

## Critters

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`En_Ice_Hono`](../../crates/game/oot_actors/src/en_ice_hono.rs) | bottled | 291 | 4 |  | blue fire |
| [`En_Cow`](../../crates/game/oot_actors/src/en_cow.rs) | cow | 426 | 11 | scene, story, age, text | milk by a song; four kept by scene |
| [`En_Insect`](../../crates/game/oot_actors/src/en_insect.rs) | crawls | 746 | - |  | caught in a bottle |
| [`En_Niw`](../../crates/game/oot_actors/src/en_niw.rs) | cucco | 1,204 | 26 | scene, story, time, place | thirteen kinds, most for one place in the story |
| [`En_Dog`](../../crates/game/oot_actors/src/en_dog.rs) | dog | 449 | 14 | scene, story | follows Link, along paths |
| [`En_Butte`](../../crates/game/oot_actors/src/en_butte.rs) | flutters | 424 | - |  | becomes a fairy |
| [`En_Horse_Link_Child`](../../crates/game/oot_actors/src/en_horse_link_child.rs) | horse | 588 | 1 | scene, story, exit | young Epona; by the story |
| [`En_Horse_Normal`](../../crates/game/oot_actors/src/en_horse_normal.rs) | horse | 677 | 13 | scene, story, time, age, place | not ridden; by scene and time |
| [`En_Fish`](../../crates/game/oot_actors/src/en_fish.rs) | swims | 674 | 7 |  | caught in a bottle |

## People

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`En_Po_Desert`](../../crates/game/oot_actors/src/en_po_desert.rs) | leads | 289 | 1 |  | the wasteland's guide, along a path |
| [`En_Ge2`](../../crates/game/oot_actors/src/en_ge2.rs) | patrols | 591 | 12 | scene, time, text | Gerudo patrols: sees Link and jails him |
| [`En_Heishi1`](../../crates/game/oot_actors/src/en_heishi1.rs) | patrols | 481 | 12 | story, time, exit, text | the courtyard's guards: see Link and throw him out |
| [`En_Heishi3`](../../crates/game/oot_actors/src/en_heishi3.rs) | patrols | 262 | 9 | story, time, exit, text | the castle's sentries |
| [`En_Dns`](../../crates/game/oot_actors/src/en_dns.rs) | sells | 559 | - | story, age | the Business Scrub, once caught |
| [`En_GirlA`](../../crates/game/oot_actors/src/en_girla.rs) | sells | 1,004 | - | story, text | an item on a shelf: fifty, in a table |
| [`En_Js`](../../crates/game/oot_actors/src/en_js.rs) | sells | 262 | 2 | text | the carpet merchant |
| [`En_Jsjutan`](../../crates/game/oot_actors/src/en_jsjutan.rs) | sells | 336 | - | time, exit | his carpet, a cloth |
| [`En_Ms`](../../crates/game/oot_actors/src/en_ms.rs) | sells | 227 | 2 | age, exit | the bean seller |
| [`En_Ossan`](../../crates/game/oot_actors/src/en_ossan.rs) | sells | 1,973 | 8 | story, age, exit | every shopkeeper |
| [`Bg_Dy_Yoseizo`](../../crates/game/oot_actors/src/bg_dy_yoseizo.rs) | story | 982 | 2 | scene, story, age, text | the Great Fairies |
| [`En_Du`](../../crates/game/oot_actors/src/en_du.rs) | story | 692 | 2 | scene, story, age, text | Darunia |
| [`En_Dy_Extra`](../../crates/game/oot_actors/src/en_dy_extra.rs) | story | 157 | - |  | their beam |
| [`En_In`](../../crates/game/oot_actors/src/en_in.rs) | story | 1,206 | 9 | scene, story, time, age, exit, text, place | Ingo |
| [`En_Jj`](../../crates/game/oot_actors/src/en_jj.rs) | story | 393 | 2 | story | Jabu-Jabu, who swallows Link |
| [`En_Kz`](../../crates/game/oot_actors/src/en_kz.rs) | story | 577 | 1 | story, age, text | King Zora |
| [`En_Ma1`](../../crates/game/oot_actors/src/en_ma1.rs) | story | 534 | 4 | scene, story, time, age, exit, text | Malon, a child |
| [`En_Ma2`](../../crates/game/oot_actors/src/en_ma2.rs) | story | 554 | 3 | scene, story, time | Malon, grown up |
| [`En_Ma3`](../../crates/game/oot_actors/src/en_ma3.rs) | story | 348 | 1 | story, exit | Malon, with her course |
| [`En_Md`](../../crates/game/oot_actors/src/en_md.rs) | story | 765 | 3 | scene, story, age, text | Mido |
| [`En_Owl`](../../crates/game/oot_actors/src/en_owl.rs) | story | 1,323 | 14 | scene, story | the owl |
| [`En_Ru1`](../../crates/game/oot_actors/src/en_ru1.rs) | story | 2,056 | 6 | story, age, text | Ruto, carried through Jabu-Jabu |
| [`En_Sa`](../../crates/game/oot_actors/src/en_sa.rs) | story | 857 | 3 | scene, story | Saria |
| [`En_Skj`](../../crates/game/oot_actors/src/en_skj.rs) | story | 1,660 | 5 | story, text, place | the Skull Kids; also an enemy to an adult |
| [`En_Ta`](../../crates/game/oot_actors/src/en_ta.rs) | story | 1,343 | 5 | scene, story, time, age, exit, text | Talon |
| [`En_Zl4`](../../crates/game/oot_actors/src/en_zl4.rs) | story | 1,783 | 1 | story, exit, text | Zelda, in her courtyard |
| [`En_Ani`](../../crates/game/oot_actors/src/en_ani.rs) | talks | 370 | 1 | story, time, age |  |
| [`En_Daiku`](../../crates/game/oot_actors/src/en_daiku.rs) | talks | 509 | 8 | scene, story | the jailed carpenters |
| [`En_Ge1`](../../crates/game/oot_actors/src/en_ge1.rs) | talks | 856 | 7 | scene, story, age, exit, text | Gerudo guards; also the archery's host |
| [`En_Ge3`](../../crates/game/oot_actors/src/en_ge3.rs) | talks | 245 | - | text |  |
| [`En_Guest`](../../crates/game/oot_actors/src/en_guest.rs) | talks | 191 | 1 | story, age, text |  |
| [`En_Heishi4`](../../crates/game/oot_actors/src/en_heishi4.rs) | talks | 460 | 9 | scene, story, time, age, text | the guards who talk |
| [`En_Hs2`](../../crates/game/oot_actors/src/en_hs2.rs) | talks | 199 | 1 | text |  |
| [`En_Ko`](../../crates/game/oot_actors/src/en_ko.rs) | talks | 1,132 | 21 | scene, story, age, text | the Kokiri |
| [`En_Mm2`](../../crates/game/oot_actors/src/en_mm2.rs) | talks | 395 | 2 | story, age, text | the running man, his race |
| [`En_Mu`](../../crates/game/oot_actors/src/en_mu.rs) | talks | 247 | 5 | story |  |
| [`En_Ssh`](../../crates/game/oot_actors/src/en_ssh.rs) | talks | 870 | 6 | story | the cursed family |
| [`En_Sth`](../../crates/game/oot_actors/src/en_sth.rs) | talks | 492 | 6 | story, text | the cured family |
| [`En_Tg`](../../crates/game/oot_actors/src/en_tg.rs) | talks | 195 | 4 | scene |  |
| [`En_Zo`](../../crates/game/oot_actors/src/en_zo.rs) | talks | 804 | 9 | story, age | the Zoras |
| [`Obj_Dekujr`](../../crates/game/oot_actors/src/obj_dekujr.rs) | talks | 207 | 1 | story, age | the Deku Tree Sprout |
| [`En_Gm`](../../crates/game/oot_actors/src/en_gm.rs) | talks, sells | 388 | 1 | story, text | Medigoron |
| [`En_Fu`](../../crates/game/oot_actors/src/en_fu.rs) | talks, song | 379 | 1 | story, age, text | the windmill man |
| [`En_Kakasi`](../../crates/game/oot_actors/src/en_kakasi.rs) | talks, song | 424 | 1 | age, text | Pierre |
| [`En_Kakasi3`](../../crates/game/oot_actors/src/en_kakasi3.rs) | talks, song | 347 | 2 | story, age, text | Bonooru |
| [`En_Ds`](../../crates/game/oot_actors/src/en_ds.rs) | talks, trades | 345 | 2 | story, text | the potion shop's granny |
| [`En_Go2`](../../crates/game/oot_actors/src/en_go2.rs) | talks, trades | 2,112 | 20 | story, age, text | Gorons, Biggoron |
| [`En_Heishi2`](../../crates/game/oot_actors/src/en_heishi2.rs) | talks, trades | 848 | 4 | story, time, text, place | the guards with gates |
| [`En_Hs`](../../crates/game/oot_actors/src/en_hs.rs) | talks, trades | 279 | 1 | story, age, text | Grog |
| [`En_Mk`](../../crates/game/oot_actors/src/en_mk.rs) | talks, trades | 480 | 2 | story, text | the lakeside professor |
| [`En_Niw_Lady`](../../crates/game/oot_actors/src/en_niw_lady.rs) | talks, trades | 733 | 2 | scene, story, time, age, text | Anju; her pen is a box in Kakariko |
| [`En_Toryo`](../../crates/game/oot_actors/src/en_toryo.rs) | talks, trades | 396 | 3 | scene, story, time, age, text | the boss carpenter |
| [`En_Gb`](../../crates/game/oot_actors/src/en_gb.rs) | trades | 434 | 1 | story, text | the Poe collector |
| [`En_Daiku_Kakariko`](../../crates/game/oot_actors/src/en_daiku_kakariko.rs) | walks, talks | 581 | 6 | scene, story, time, age | the carpenters at work |
| [`En_Hy`](../../crates/game/oot_actors/src/en_hy.rs) | walks, talks | 1,324 | 39 | scene, story, time, age, text | twenty-one townsfolk |
| [`En_Niw_Girl`](../../crates/game/oot_actors/src/en_niw_girl.rs) | walks, talks | 347 | 1 | story, age, text |  |
| [`En_Tk`](../../crates/game/oot_actors/src/en_tk.rs) | walks, talks | 630 | 1 | scene, story, time, age, text | Dampé; also his digging tour |
| [`En_Cs`](../../crates/game/oot_actors/src/en_cs.rs) | walks, talks, trades | 493 | 1 | story, time, text | the graveyard's boy |
| [`En_Mm`](../../crates/game/oot_actors/src/en_mm.rs) | walks, talks, trades | 425 | 2 | story, time | the running man |

## Bosses

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`Boss_Va`](../../crates/game/oot_actors/src/boss_va.rs) | barinade | 3,698 | 1 | story, place |  |
| [`Bg_Bdan_Objects`](../../crates/game/oot_actors/src/bg_bdan_objects.rs) | big octo | 532 | 4 | story, place | his platform; also Jabu-Jabu's lifts and water |
| [`En_Bigokuta`](../../crates/game/oot_actors/src/en_bigokuta.rs) | big octo | 985 | - | story |  |
| [`Bg_Sst_Floor`](../../crates/game/oot_actors/src/bg_sst_floor.rs) | bongo bongo | 144 | - |  | the drum |
| [`Boss_Sst`](../../crates/game/oot_actors/src/boss_sst.rs) | bongo bongo | 3,177 | 1 | story, age, place |  |
| [`En_Torch2`](../../crates/game/oot_actors/src/en_torch2.rs) | dark link | 757 | 1 | age | Link's own code, played by the game |
| [`En_Dh`](../../crates/game/oot_actors/src/en_dh.rs) | dead hand | 701 | 2 | age |  |
| [`En_Fd`](../../crates/game/oot_actors/src/en_fd.rs) | flare dancer | 674 | 2 |  |  |
| [`En_Fd_Fire`](../../crates/game/oot_actors/src/en_fd_fire.rs) | flare dancer | 247 | - |  | its flames |
| [`En_Fw`](../../crates/game/oot_actors/src/en_fw.rs) | flare dancer | 539 | - |  | its core |
| [`Boss_Ganon2`](../../crates/game/oot_actors/src/boss_ganon2.rs) | ganon | 2,571 | 1 | age, exit, text, place |  |
| [`Demo_Gj`](../../crates/game/oot_actors/src/demo_gj.rs) | ganon | 352 | 15 |  | the arena's rubble |
| [`Bg_Ganon_Otyuka`](../../crates/game/oot_actors/src/bg_ganon_otyuka.rs) | ganondorf | 306 | 45 |  | the floor's tiles |
| [`Boss_Ganon`](../../crates/game/oot_actors/src/boss_ganon.rs) | ganondorf | 3,911 | 2 | story, exit, text, place |  |
| [`En_Ganon_Mant`](../../crates/game/oot_actors/src/en_ganon_mant.rs) | ganondorf | 392 | - |  | his cape; a cloth others can wear |
| [`En_Ganon_Organ`](../../crates/game/oot_actors/src/en_ganon_organ.rs) | ganondorf | 80 | - |  |  |
| [`Boss_Dodongo`](../../crates/game/oot_actors/src/boss_dodongo.rs) | king dodongo | 1,711 | 1 | story, place |  |
| [`En_Bdfire`](../../crates/game/oot_actors/src/en_bdfire.rs) | king dodongo | 267 | - |  | his breath |
| [`Boss_Mo`](../../crates/game/oot_actors/src/boss_mo.rs) | morpha | 2,742 | 1 | story, place |  |
| [`Boss_Ganondrof`](../../crates/game/oot_actors/src/boss_ganondrof.rs) | phantom ganon | 1,513 | 1 |  |  |
| [`En_Fhg_Fire`](../../crates/game/oot_actors/src/en_fhg_fire.rs) | phantom ganon | 697 | - |  | his lightning |
| [`En_fHG`](../../crates/game/oot_actors/src/en_fhg.rs) | phantom ganon | 825 | - | story, place | his horse |
| [`Bg_Po_Event`](../../crates/game/oot_actors/src/bg_po_event.rs) | poe sisters | 607 | 5 |  | the paintings and the blocks |
| [`En_Po_Sisters`](../../crates/game/oot_actors/src/en_po_sisters.rs) | poe sisters | 1,378 | - |  |  |
| [`Boss_Goma`](../../crates/game/oot_actors/src/boss_goma.rs) | queen gohma | 1,905 | 1 | story, place |  |
| [`Boss_Tw`](../../crates/game/oot_actors/src/boss_tw.rs) | twinrova | 4,077 | 1 | story, text, place |  |
| [`Boss_Fd`](../../crates/game/oot_actors/src/boss_fd.rs) | volvagia | 1,974 | 1 | story, place |  |
| [`Boss_Fd2`](../../crates/game/oot_actors/src/boss_fd2.rs) | volvagia | 990 | - | place |  |
| [`En_Vb_Ball`](../../crates/game/oot_actors/src/en_vb_ball.rs) | volvagia | 223 | - |  | what falls |

## Minigames

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`Bg_Bom_Guard`](../../crates/game/oot_actors/src/bg_bom_guard.rs) | bombchu bowling | 65 | 1 |  |  |
| [`Bg_Bowl_Wall`](../../crates/game/oot_actors/src/bg_bowl_wall.rs) | bombchu bowling | 208 | 2 |  |  |
| [`En_Bom_Bowl_Man`](../../crates/game/oot_actors/src/en_bom_bowl_man.rs) | bombchu bowling | 563 | 2 | story, text |  |
| [`En_Bom_Bowl_Pit`](../../crates/game/oot_actors/src/en_bom_bowl_pit.rs) | bombchu bowling | 258 | - | story, text |  |
| [`En_Syateki_Niw`](../../crates/game/oot_actors/src/en_syateki_niw.rs) | bombchu bowling | 677 | 1 | place |  |
| [`En_Wall_Tubo`](../../crates/game/oot_actors/src/en_wall_tubo.rs) | bombchu bowling | 110 | - |  |  |
| [`En_Po_Relay`](../../crates/game/oot_actors/src/en_po_relay.rs) | dampe's race | 553 | 1 |  |  |
| [`En_Diving_Game`](../../crates/game/oot_actors/src/en_diving_game.rs) | diving | 703 | 2 | story, text |  |
| [`Fishing`](../../crates/game/oot_actors/src/fishing.rs) | fishing | 4,240 | 1 | time, age, text, place |  |
| [`En_Dnt_Demo`](../../crates/game/oot_actors/src/en_dnt_demo.rs) | forest stage | 266 | 1 | story, place |  |
| [`En_Dnt_Jiji`](../../crates/game/oot_actors/src/en_dnt_jiji.rs) | forest stage | 451 | - | story, text |  |
| [`En_Dnt_Nomal`](../../crates/game/oot_actors/src/en_dnt_nomal.rs) | forest stage | 997 | 1 | story, age, text |  |
| [`En_Fr`](../../crates/game/oot_actors/src/en_fr.rs) | frogs | 1,093 | 6 | story, text |  |
| [`En_It`](../../crates/game/oot_actors/src/en_it.rs) | gravedigging | 60 | 8 |  | a dig spot |
| [`En_Horse_Game_Check`](../../crates/game/oot_actors/src/en_horse_game_check.rs) | horse races | 461 | 2 | scene, story, exit, place |  |
| [`En_Yabusame_Mark`](../../crates/game/oot_actors/src/en_yabusame_mark.rs) | horseback archery | 105 | 5 | place |  |
| [`En_Ex_Item`](../../crates/game/oot_actors/src/en_ex_item.rs) | prizes | 552 | - | story |  |
| [`En_Syateki_Itm`](../../crates/game/oot_actors/src/en_syateki_itm.rs) | shooting gallery | 314 | 1 | age, place |  |
| [`En_Syateki_Man`](../../crates/game/oot_actors/src/en_syateki_man.rs) | shooting gallery | 459 | - | story, age, text |  |
| [`En_Changer`](../../crates/game/oot_actors/src/en_changer.rs) | treasure box shop | 220 | 6 | story, place |  |
| [`En_Takara_Man`](../../crates/game/oot_actors/src/en_takara_man.rs) | treasure box shop | 319 | 1 | text, place |  |

## Cutscenes

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`Demo_Du`](../../crates/game/oot_actors/src/demo_du.rs) | cast | 845 | 3 |  | Darunia |
| [`Demo_Ec`](../../crates/game/oot_actors/src/demo_ec.rs) | cast | 413 | 20 |  | the ending's feast |
| [`Demo_Go`](../../crates/game/oot_actors/src/demo_go.rs) | cast | 319 | 3 |  |  |
| [`Demo_Ik`](../../crates/game/oot_actors/src/demo_ik.rs) | cast | 284 | 7 |  |  |
| [`Demo_Im`](../../crates/game/oot_actors/src/demo_im.rs) | cast | 988 | 5 | story, exit, text | Impa; also in the courtyard |
| [`Demo_Sa`](../../crates/game/oot_actors/src/demo_sa.rs) | cast | 677 | 4 |  | Saria |
| [`En_Nb`](../../crates/game/oot_actors/src/en_nb.rs) | cast | 903 | 6 | story, age, text | Nabooru; also her talk in the Spirit Temple |
| [`En_Rl`](../../crates/game/oot_actors/src/en_rl.rs) | cast | 415 | 2 | scene | Rauru |
| [`En_Ru2`](../../crates/game/oot_actors/src/en_ru2.rs) | cast | 601 | 4 | text, place | Ruto, grown up |
| [`En_Tr`](../../crates/game/oot_actors/src/en_tr.rs) | cast | 421 | 4 | place | Koume and Kotake |
| [`En_Viewer`](../../crates/game/oot_actors/src/en_viewer.rs) | cast | 974 | 9 | scene | the riders |
| [`En_Xc`](../../crates/game/oot_actors/src/en_xc.rs) | cast | 1,705 | 7 | scene, story, age, place | Sheik, each time with a song |
| [`En_Zl1`](../../crates/game/oot_actors/src/en_zl1.rs) | cast | 588 | 1 | story, text |  |
| [`En_Zl2`](../../crates/game/oot_actors/src/en_zl2.rs) | cast | 686 | 3 |  | Zelda, grown up |
| [`En_Zl3`](../../crates/game/oot_actors/src/en_zl3.rs) | cast | 1,363 | 11 | scene, story, text, place | Zelda; also led out of the falling tower |
| [`Demo_6K`](../../crates/game/oot_actors/src/demo_6k.rs) | lights | 628 | 14 | scene, place |  |
| [`Demo_Effect`](../../crates/game/oot_actors/src/demo_effect.rs) | lights | 1,770 | 18 | scene, story, age, exit | twenty-six kinds; also the spiritual stones |
| [`Demo_Ext`](../../crates/game/oot_actors/src/demo_ext.rs) | lights | 144 | 1 |  |  |
| [`Demo_Kankyo`](../../crates/game/oot_actors/src/demo_kankyo.rs) | lights | 957 | 21 | scene, story, age, exit, place | eighteen kinds; also the Door of Time and warp songs |
| [`Demo_Shd`](../../crates/game/oot_actors/src/demo_shd.rs) | lights | 114 | 1 |  |  |
| [`Efc_Erupc`](../../crates/game/oot_actors/src/efc_erupc.rs) | lights | 189 | 1 | story |  |
| [`Eff_Dust`](../../crates/game/oot_actors/src/eff_dust.rs) | lights | 278 | - | place | also the hammer's and Biggoron's sparkles |
| [`Demo_Geff`](../../crates/game/oot_actors/src/demo_geff.rs) | set | 110 | 19 |  |  |
| [`Demo_Gt`](../../crates/game/oot_actors/src/demo_gt.rs) | set | 511 | 11 | place | Ganon's Tower falling |
| [`Item_Ocarina`](../../crates/game/oot_actors/src/item_ocarina.rs) | set | 201 | 2 | story, place | the ocarina, thrown and found |
| [`En_Mag`](../../crates/game/oot_actors/src/en_mag.rs) | titles | 367 | 1 |  | the title screen |
| [`End_Title`](../../crates/game/oot_actors/src/end_title.rs) | titles | 113 | 2 |  |  |

## One-off pieces

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`Bg_Dodoago`](../../crates/game/oot_actors/src/bg_dodoago.rs) | dodongo's skull | 331 | 1 | story | bomb both eyes and it opens |
| [`En_Eg`](../../crates/game/oot_actors/src/en_eg.rs) | escape clock | 47 | 7 |  | Ganon's Tower |
| [`Bg_Jya_Bigmirror`](../../crates/game/oot_actors/src/bg_jya_bigmirror.rs) | light puzzle | 195 | 3 | place | the Spirit Temple's |
| [`Bg_Toki_Swd`](../../crates/game/oot_actors/src/bg_toki_swd.rs) | master sword | 189 | 1 | story, age | pulls Link seven years |
| [`En_Blkobj`](../../crates/game/oot_actors/src/en_blkobj.rs) | room change | 164 | 1 |  | Dark Link's room of illusions |
| [`Bg_Spot18_Basket`](../../crates/game/oot_actors/src/bg_spot18_basket.rs) | spinning urn | 402 | 1 |  | Goron City's, with its prizes |
| [`Bg_Mori_Hineri`](../../crates/game/oot_actors/src/bg_mori_hineri.rs) | twisted corridor | 252 | 4 | place | swaps a whole hall |

## Effects

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`En_Part`](../../crates/game/oot_actors/src/en_part.rs) | pieces | 418 | - |  | a dead enemy's |
| [`En_Okarina_Effect`](../../crates/game/oot_actors/src/en_okarina_effect.rs) | song | 130 | - |  | the storm itself |
| [`Oceff_Spot`](../../crates/game/oot_actors/src/oceff_spot.rs) | song | 150 | - |  |  |
| [`Oceff_Storm`](../../crates/game/oot_actors/src/oceff_storm.rs) | song | 219 | - |  |  |
| [`Oceff_Wipe`](../../crates/game/oot_actors/src/oceff_wipe.rs) | song | 141 | - |  |  |
| [`Oceff_Wipe2`](../../crates/game/oot_actors/src/oceff_wipe2.rs) | song | 90 | - |  |  |
| [`Oceff_Wipe3`](../../crates/game/oot_actors/src/oceff_wipe3.rs) | song | 90 | - |  |  |
| [`Oceff_Wipe4`](../../crates/game/oot_actors/src/oceff_wipe4.rs) | song | 91 | - |  |  |

## Unused

| Actor | Behaviour | Lines | Placed | Tied to | |
|---|---|---|---|---|---|
| [`Bg_Pushbox`](../../crates/game/oot_actors/src/bg_pushbox.rs) |  | 36 | - |  |  |
| [`En_Arow_Trap`](../../crates/game/oot_actors/src/en_arow_trap.rs) |  | 42 | - |  |  |
| [`En_Bird`](../../crates/game/oot_actors/src/en_bird.rs) |  | 139 | - |  |  |
| [`En_Clear_Tag`](../../crates/game/oot_actors/src/en_clear_tag.rs) |  | 685 | - |  | the Arwing |
| [`En_Go`](../../crates/game/oot_actors/src/en_go.rs) |  | 944 | - | scene, story, age, text | the Gorons before En_Go2 took their places |
| [`En_Horse_Ganon`](../../crates/game/oot_actors/src/en_horse_ganon.rs) |  | 27 | - |  |  |
| [`En_Horse_Zelda`](../../crates/game/oot_actors/src/en_horse_zelda.rs) |  | 264 | - |  |  |
| [`En_Lightbox`](../../crates/game/oot_actors/src/en_lightbox.rs) |  | 94 | - |  |  |
| [`En_Nwc`](../../crates/game/oot_actors/src/en_nwc.rs) |  | 179 | - |  |  |
| [`En_OE2`](../../crates/game/oot_actors/src/en_oe2.rs) |  | 22 | - |  |  |
| [`En_Pu_box`](../../crates/game/oot_actors/src/en_pu_box.rs) |  | 66 | - |  | pushes freely: worth a setting of `pushed` |
| [`En_Scene_Change`](../../crates/game/oot_actors/src/en_scene_change.rs) |  | 21 | - |  |  |
| [`En_Sda`](../../crates/game/oot_actors/src/en_sda.rs) |  | 196 | - |  | a shadow in Link's shape |
| [`En_Vase`](../../crates/game/oot_actors/src/en_vase.rs) |  | 30 | - |  |  |
| [`Item_Inbox`](../../crates/game/oot_actors/src/item_inbox.rs) |  | 39 | - |  |  |
