@echo off
rem GAME-15, Death Mountain as an adult and the Fire Temple, for the hand test.
rem Empty: the temple's door (fire-temple: the Goron Tunic worn, the hookshot, the bow).
rem "city": Goron City: stop the rolling Goron. "biggoron": the mountain's top.
rem "bolero": the crater from its top, in the Kokiri Tunic: the heat's timer, then the bridge, Sheik.
rem "crater": outside the temple's door. "darunia": before the boss's door.
rem "lava": the big lava room. "dancer": the first Flare Dancer (fire-hammer from here on: the
rem Megaton Hammer on C-Down). "slugs": the Torch Slugs. "tiles": the flying tiles, the Like Like.
rem "boulders": the boulder maze, its caged Gorons. "wall": the fire wall that follows Link.
rem "maze": the flames that spring up, the statue, the rocks. "doors": the false doors.
rem "pillar": the tower's top, the boulder, the timed chest. "steps": the hammer's stairs.
rem "dancer2": the second Flare Dancer. "totem": the first room's totem, by the hammer.
rem "boss": Volvagia. "beaten": his room after him: the heart, the blue warp, Kakariko, the Chamber.
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left (the hookshot), K C-Down (the
rem bow, or the hammer in fire-hammer), L C-Right (the ocarina), I C-Up, Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "args=--preset fire-temple"
set "door=ENTR_FIRE_TEMPLE_0"
if /i "%~1"=="city" (
    set "door=ENTR_GORON_CITY_0"
    set "args=--preset forest-medallion"
    shift
) else if /i "%~1"=="biggoron" (
    set "door=ENTR_DEATH_MOUNTAIN_TRAIL_0"
    set "args=--preset forest-medallion --at=820,3090,-3600,-32768"
    shift
) else if /i "%~1"=="bolero" (
    set "door=ENTR_DEATH_MOUNTAIN_CRATER_0"
    set "args=--preset forest-medallion"
    shift
) else if /i "%~1"=="crater" (
    set "door=ENTR_DEATH_MOUNTAIN_CRATER_2"
    set "args=--preset fire-temple"
    shift
) else if /i "%~1"=="darunia" (
    set "args=--preset fire-temple --room 2 --at=-700,200,0,-16384"
    shift
) else if /i "%~1"=="lava" (
    set "args=--preset fire-temple --room 1 --at=560,200,0,16384"
    shift
) else if /i "%~1"=="dancer" (
    set "args=--preset fire-hammer --room 3 --at=-361,0,-1000,-32768"
    shift
) else if /i "%~1"=="slugs" (
    set "args=--preset fire-hammer --room 15 --at=180,0,-250,-32768"
    shift
) else if /i "%~1"=="tiles" (
    set "args=--preset fire-hammer --room 19 --at=930,232,-1740,16384"
    shift
) else if /i "%~1"=="boulders" (
    set "args=--preset fire-hammer --room 5 --at=1560,2800,-600,8192"
    shift
) else if /i "%~1"=="wall" (
    set "args=--preset fire-hammer --room 16 --at=603,2960,-190,16384"
    shift
) else if /i "%~1"=="maze" (
    set "args=--preset fire-hammer --room 10 --at=-1100,2800,-120,-20000"
    shift
) else if /i "%~1"=="doors" (
    set "args=--preset fire-hammer --room 10 --at=-1530,2800,-240,8192"
    shift
) else if /i "%~1"=="pillar" (
    set "args=--preset fire-hammer --room 13 --at=-1785,4640,640,-16384"
    shift
) else if /i "%~1"=="steps" (
    set "args=--preset fire-hammer --room 14 --at=-2200,4180,-880,16384"
    shift
) else if /i "%~1"=="dancer2" (
    set "args=--preset fire-hammer --room 24 --at=-2760,2840,139,-16384"
    shift
) else if /i "%~1"=="totem" (
    set "args=--preset fire-hammer --room 0 --at=360,0,190,-16384"
    shift
) else if /i "%~1"=="boss" (
    set "door=ENTR_FIRE_TEMPLE_BOSS_0"
    set "args=--preset fire-hammer"
    shift
) else if /i "%~1"=="beaten" (
    set "door=ENTR_FIRE_TEMPLE_BOSS_0"
    set "args=--preset fire-boss-beaten"
    shift
)
"%BIN%\oot.exe" --adult --entrance %door% %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
