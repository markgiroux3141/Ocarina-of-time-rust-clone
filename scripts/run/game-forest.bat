@echo off
rem GAME-13 milestones 3 to 6, inside the Forest Temple, for the hand test.
rem Empty: the temple's door (minuet): the Wolfos, the first Skulltula, the lobby.
rem "stalfos": room 6's two Stalfos (minuet). "upper": its upper floor, cleared below: one Stalfos,
rem the platform falls, then a pair that get up again unless both are down. "bow": the bow's chest.
rem "lift": the lobby's lift, down to the basement and back.
rem "blocks": the block tower from its foot (minuet): the two blocks on their marks, the ladders.
rem "eye": its top (forest-bow): an arrow in the eye, the corridor beyond shown twisting straight.
rem "hall": the corridor still twisted: it rolls as Link walks in; the Wallmaster. "straight": the
rem same corridor straightened: the boss key's chest.
rem "well": the east courtyard's switch: the well drains. "ice": room 14's frozen eye: an arrow lit
rem at the torch melts it. "ceiling": the falling ceiling: stand under its holes.
rem "basement": the turning walls: push them round to each alcove; the switches and the gates.
rem "floormaster": room 18's Floormaster.
rem The Poe sisters: "flames": the lobby's intro, the flames stolen (minuet). "joelle" and "beth":
rem the stairs with their paintings: shoot them from a distance. "amy": her painting, then the block
rem puzzle (60 s). "meg": the other three beaten: she's in the lobby.
rem "boss": Phantom Ganon: walk to the middle, then back towards the way in. "beaten": his room
rem after him: the heart, the blue warp, the Chamber, the Sprout.
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left (the hookshot), K C-Down (the
rem bow, in forest-bow), L C-Right (the ocarina), I C-Up, Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "args=--preset minuet"
set "door=ENTR_FOREST_TEMPLE_0"
if /i "%~1"=="stalfos" (
    set "args=--preset minuet --room 6 --at=129,467,-3130,32768"
    shift
) else if /i "%~1"=="upper" (
    set "args=--preset minuet --room 6 --clear 6 --at=129,827,-3550,0"
    shift
) else if /i "%~1"=="bow" (
    set "args=--preset minuet --room 6 --clear 6 --switch 0x15 --at=129,827,-3500,0"
    shift
) else if /i "%~1"=="lift" (
    set "args=--preset minuet --room 2 --at=119,233,-1330,32768"
    shift
) else if /i "%~1"=="blocks" (
    set "args=--preset minuet --room 11 --at=-1420,383,-1440,-16384"
    shift
) else if /i "%~1"=="eye" (
    set "args=--preset forest-bow --room 11 --at=-1761,1228,-1670,32768"
    shift
) else if /i "%~1"=="hall" (
    set "args=--preset forest-bow --room 19 --at=-1761,1228,-1900,32768"
    shift
) else if /i "%~1"=="straight" (
    set "args=--preset forest-bow --room 19 --switch 0x20 --at=-1761,1228,-1900,32768"
    shift
) else if /i "%~1"=="well" (
    set "args=--preset forest-bow --room 7 --at=913,800,-3010,32768"
    shift
) else if /i "%~1"=="ice" (
    set "args=--preset forest-bow --room 14 --at=1999,1228,-1750,0"
    shift
) else if /i "%~1"=="ceiling" (
    set "args=--preset forest-bow --room 15 --at=1991,403,-3420,0"
    shift
) else if /i "%~1"=="basement" (
    set "args=--preset forest-bow --room 17 --at=-200,-779,-1740,0"
    shift
) else if /i "%~1"=="floormaster" (
    set "args=--preset forest-bow --room 18 --at=-2040,503,-1800,-32768"
    shift
) else if /i "%~1"=="flames" (
    set "args=--preset minuet --room 2 --at=119,372,-1100,32768"
    shift
) else if /i "%~1"=="joelle" (
    set "args=--preset forest-bow --room 12 --at=-1000,1088,-3384,-16384"
    shift
) else if /i "%~1"=="beth" (
    set "args=--preset forest-bow --room 13 --at=1118,1088,-3384,16384"
    shift
) else if /i "%~1"=="amy" (
    set "args=--preset forest-bow --room 16 --at=1760,463,-1700,16384"
    shift
) else if /i "%~1"=="meg" (
    set "args=--preset forest-bow --room 2 --switch 0x1D --switch 0x1E --switch 0x1F --at=119,372,-1100,32768"
    shift
) else if /i "%~1"=="boss" (
    set "door=ENTR_FOREST_TEMPLE_BOSS_0"
    set "args=--preset forest-bow"
    shift
) else if /i "%~1"=="beaten" (
    set "door=ENTR_FOREST_TEMPLE_BOSS_0"
    set "args=--preset forest-boss-beaten"
    shift
)
"%BIN%\oot.exe" --adult --entrance %door% %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
