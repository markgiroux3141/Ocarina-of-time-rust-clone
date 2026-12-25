@echo off
rem Inside the Deku Tree with ten Deku Sticks on C-Left (the deku-tree-sticks preset: also the
rem Kokiri Sword and the Deku Shield worn), from a debug start (--room, --at, --switch):
rem   room3    room 3 by its golden torch, lit (0x02, as if its floor switch were pressed): the
rem            default. Light a stick and carry the fire over the water to the web on room 4's door
rem   room5    room 5: the spiked log, the platform in the water
rem   room6    room 6 by its lit torch: light the other two and both doors open
rem   room7    room 7 by its lit torch: burn the web over the crawlspace back to room 3, and the one
rem            in front of the bombable wall
rem   room10   room 10 by its wooden torch (always lit) and the timed one that drops a chest
rem   room2    room 2 on the lift that shakes and falls
rem J is C-Left: the stick out, J again to swing it. A while standing puts it away. E (B) takes
rem out the sword. WASD the stick, Q is Z, R the shield, Space A, I is C-Up (Navi).
rem   game-sticks.bat room6
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "WHERE=%~1"
if "%WHERE%"=="" set "WHERE=room3"
set "START="
if /i "%WHERE%"=="room3" set "START=--room 3 --at=-40,-845,-290,16384 --switch 0x02"
if /i "%WHERE%"=="room5" set "START=--room 5 --at=-1197,-880,1079,49152"
if /i "%WHERE%"=="room6" set "START=--room 6 --at=-1855,-760,1140,0"
if /i "%WHERE%"=="room7" set "START=--room 7 --at=-2240,-760,140,32768"
if /i "%WHERE%"=="room10" set "START=--room 10 --at=-700,800,-60,25100"
if /i "%WHERE%"=="room2" set "START=--room 2 --at=-1214,408,1208,0"
if not defined START (
    echo Where: room3, room5, room6, room7, room10 or room2, not %WHERE%.
    exit /b 1
)
"%BIN%\oot.exe" --entrance ENTR_DEKU_TREE_0 --preset deku-tree-sticks %START%
exit /b %errorlevel%
