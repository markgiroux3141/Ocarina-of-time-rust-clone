@echo off
rem GAME-18, Gerudo Valley, the fortress, the desert and the Spirit Temple, for the hand test.
rem Empty: Gerudo Valley, the bridge out and the carpenters missing (gerudo-valley: the bow on C-Left, the
rem Longshot on C-Down, the ocarina on C-Right). "fortress", "captured" (the cell), "cells", "cell2",
rem "cell3", "cell4" (the hideout's four carpenters).
rem With the Membership Card (gerudo-card: the Lens on C-Left, the bow on C-Down, the ocarina on C-Right):
rem "bridge" (mended), "tent" (the carpenters, the Running Man), "archery" (on Epona), "gate" (the desert's), "training" (the Training Ground),
rem "stalfos", "boulders", "wolfos", "eye", "torches", "lizalfos", "maze", "pool", "likelikes",
rem "wasteland", "carpet", "colossus", "requiem" (Sheik).
rem A child (spirit-child): "child" (the temple), "armos", "childanubis", "sunblock", "statue", "beamos",
rem "knuckle1" (the Iron Knuckle, the Silver Gauntlets), "nabooru" (on the hand, after it).
rem The adult's side (spirit-temple): "temple", "rollers", "cobra", "anubis", "beam", "knuckle2". With the
rem Mirror Shield and keys (spirit-mirror): "slidewall", "topmirror", "lift", "bossdoor", "naknuckle"
rem (Nabooru's armour), "boss" (Twinrova). "beaten": the room after them: the heart, the warp, the medallion.
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left, K C-Down, L C-Right, I C-Up, Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "age=--adult"
set "args=--preset gerudo-valley"
set "door=ENTR_GERUDO_VALLEY_0"
if /i "%~1"=="fortress" (
    set "door=ENTR_GERUDOS_FORTRESS_0"
    set "args=--preset gerudo-valley"
    shift
) else if /i "%~1"=="captured" (
    set "door=ENTR_GERUDOS_FORTRESS_17"
    set "args=--preset gerudo-valley"
    shift
) else if /i "%~1"=="cells" (
    set "door=ENTR_THIEVES_HIDEOUT_0"
    set "args=--preset gerudo-valley"
    shift
) else if /i "%~1"=="cell2" (
    set "door=ENTR_THIEVES_HIDEOUT_5"
    set "args=--preset gerudo-valley"
    shift
) else if /i "%~1"=="cell3" (
    set "door=ENTR_THIEVES_HIDEOUT_6"
    set "args=--preset gerudo-valley"
    shift
) else if /i "%~1"=="cell4" (
    set "door=ENTR_THIEVES_HIDEOUT_12"
    set "args=--preset gerudo-valley"
    shift
) else if /i "%~1"=="bridge" (
    set "door=ENTR_GERUDO_VALLEY_0"
    set "args=--preset gerudo-card"
    shift
) else if /i "%~1"=="archery" (
    set "door=ENTR_GERUDOS_FORTRESS_16"
    set "args=--preset gerudo-card"
    shift
) else if /i "%~1"=="gate" (
    set "door=ENTR_GERUDOS_FORTRESS_0"
    set "args=--preset gerudo-card --room 0 --at=-857,112,-2950,-32768"
    shift
) else if /i "%~1"=="training" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card"
    shift
) else if /i "%~1"=="stalfos" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card --room 1 --at=-1100,-80,-180,-16384"
    shift
) else if /i "%~1"=="boulders" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card --room 2 --at=-1580,-80,-740,-32768"
    shift
) else if /i "%~1"=="wolfos" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card --room 3 --at=-1579,160,-2290,-32768"
    shift
) else if /i "%~1"=="eye" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card --room 4 --at=-700,239,-2747,16384"
    shift
) else if /i "%~1"=="torches" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card --room 5 --at=950,-81,-2748,16384"
    shift
) else if /i "%~1"=="lizalfos" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card --room 7 --at=980,-80,-180,16384"
    shift
) else if /i "%~1"=="maze" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card --room 8 --at=-60,-80,-1220,-32768"
    shift
) else if /i "%~1"=="pool" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card --room 9 --at=2050,-240,-1464,16384"
    shift
) else if /i "%~1"=="likelikes" (
    set "door=ENTR_GERUDO_TRAINING_GROUND_0"
    set "args=--preset gerudo-card --room 10 --at=-1577,159,-3620,-32768"
    shift
) else if /i "%~1"=="tent" (
    set "door=ENTR_CARPENTERS_TENT_0"
    set "args=--preset gerudo-card"
    shift
) else if /i "%~1"=="wasteland" (
    set "door=ENTR_HAUNTED_WASTELAND_0"
    set "args=--preset gerudo-card"
    shift
) else if /i "%~1"=="carpet" (
    set "door=ENTR_HAUNTED_WASTELAND_0"
    set "args=--preset gerudo-card --room 1 --at=1506,-300,3420,0"
    shift
) else if /i "%~1"=="colossus" (
    set "door=ENTR_DESERT_COLOSSUS_0"
    set "args=--preset gerudo-card"
    shift
) else if /i "%~1"=="requiem" (
    set "door=ENTR_DESERT_COLOSSUS_1"
    set "args=--preset gerudo-card"
    shift
) else if /i "%~1"=="child" (
    set "age="
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-child"
    shift
) else if /i "%~1"=="armos" (
    set "age="
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-child --room 2 --at=-748,30,-640,-32768"
    shift
) else if /i "%~1"=="childanubis" (
    set "age="
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-child --room 27 --at=-1055,30,-1460,-32768"
    shift
) else if /i "%~1"=="sunblock" (
    set "age="
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-child --room 4 --at=-1000,480,-700,-32768"
    shift
) else if /i "%~1"=="statue" (
    set "age="
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-child --room 5 --at=-600,480,-850,16384"
    shift
) else if /i "%~1"=="beamos" (
    set "age="
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-child --room 8 --at=-1600,843,-180,16384"
    shift
) else if /i "%~1"=="knuckle1" (
    set "age="
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-child --room 10 --at=-1800,1003,1474,16384"
    shift
) else if /i "%~1"=="nabooru" (
    set "age="
    set "door=ENTR_DESERT_COLOSSUS_2"
    set "args=--preset spirit-child"
    shift
) else if /i "%~1"=="temple" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-temple"
    shift
) else if /i "%~1"=="rollers" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-temple --room 13 --at=1390,30,-600,28672"
    shift
) else if /i "%~1"=="cobra" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-temple --room 15 --at=1300,480,-700,-24576"
    shift
) else if /i "%~1"=="anubis" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-temple --room 17 --at=1389,843,-112,-16384"
    shift
) else if /i "%~1"=="beam" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-temple --room 18 --at=2045,843,-100,-32768"
    shift
) else if /i "%~1"=="knuckle2" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-temple --room 20 --at=2100,1003,1474,-16384"
    shift
) else if /i "%~1"=="slidewall" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-mirror --room 23 --at=680,843,200,-32768"
    shift
) else if /i "%~1"=="topmirror" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-mirror --room 26 --at=-100,1743,-830,-16384"
    shift
) else if /i "%~1"=="lift" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-mirror --room 25 --at=60,1633,-1090,-32768"
    shift
) else if /i "%~1"=="bossdoor" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spirit-mirror --room 5 --switch 4 --switch 0x17 --at=60,1017,-1740,-32768"
    shift
) else if /i "%~1"=="naknuckle" (
    set "door=ENTR_SPIRIT_TEMPLE_BOSS_0"
    set "args=--preset spirit-mirror"
    shift
) else if /i "%~1"=="boss" (
    set "door=ENTR_SPIRIT_TEMPLE_BOSS_2"
    set "args=--preset spirit-mirror"
    shift
) else if /i "%~1"=="beaten" (
    set "door=ENTR_SPIRIT_TEMPLE_BOSS_2"
    set "args=--preset spirit-boss-beaten"
    shift
)
"%BIN%\oot.exe" %age% --entrance %door% %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
