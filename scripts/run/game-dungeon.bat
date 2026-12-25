@echo off
rem Inside the Deku Tree (the deku-tree-inside preset: the Kokiri Sword and the Deku Shield worn),
rem from a debug start (--room, --at):
rem   top        room 0's top floor, by room 10's door (the default): run off the edge over the
rem              middle and land on the web on the ground floor, which stretches, then breaks
rem   lobby      room 0's ground floor, by the web
rem   slingshot  room 2, in front of the chest with the Fairy Slingshot
rem   room1 .. room10   each room's own start (room 11 is the drop to Gohma)
rem WASD the stick, Q is Z, E is B, R is R (the shield), Space is A, I is C-Up (Navi).
rem   game-dungeon.bat room4
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "WHERE=%~1"
if "%WHERE%"=="" set "WHERE=top"
set "START="
if /i "%WHERE%"=="top" set "START=--at=-420,800,60,49152"
if /i "%WHERE%"=="lobby" set "START=--at=0,0,480,32768"
if /i "%WHERE%"=="slingshot" set "START=--room 2 --at=-1349,480,1349,57344"
if /i "%WHERE%"=="room1" set "START=--room 1 --at=-560,400,560,55400"
if /i "%WHERE%"=="room2" set "START=--room 2 --at=-1100,280,1150,0"
if /i "%WHERE%"=="room3" set "START=--room 3 --at=-718,-810,-177,8202"
if /i "%WHERE%"=="room4" set "START=--room 4 --at=-74,-880,796,0"
if /i "%WHERE%"=="room5" set "START=--room 5 --at=-1197,-880,1079,49152"
if /i "%WHERE%"=="room6" set "START=--room 6 --at=-1860,-760,900,0"
if /i "%WHERE%"=="room7" set "START=--room 7 --at=-1855,-760,700,32768"
if /i "%WHERE%"=="room8" set "START=--room 8 --at=-2550,-760,-480,0"
if /i "%WHERE%"=="room9" set "START=--room 9 --at=-660,-1880,-620,32768"
if /i "%WHERE%"=="room10" set "START=--room 10 --at=-700,800,100,0"
if not defined START (
    echo Where: top, lobby, slingshot, room1, room2, room3, room4, room5, room6, room7, room8, room9 or room10, not %WHERE%.
    exit /b 1
)
"%BIN%\oot.exe" --entrance ENTR_DEKU_TREE_0 --preset deku-tree-inside %START%
exit /b %errorlevel%
