@echo off
rem Inside the Deku Tree (the deku-tree-inside preset: the Kokiri Sword and the Deku Shield worn),
rem from a debug start by one of its enemies (--room, --at):
rem   scrub      room 1, by its Deku Scrub (the default): bounce its nut back with the shield, run
rem              it down and it tells
rem   hint       room 9, by the three hint scrubs (knock them out in order: 2, 3, 1)
rem   skulltula  room 5, in front of a Skulltula on its thread
rem   walltula   room 0's middle floor, under the Skullwalltulas on the vines
rem   gold       room 3, by the Gold Skulltula on the bars
rem   larva      room 7, under the three eggs on the ceiling
rem   withered   room 6, by the withered Deku Babas
rem WASD the stick, Q is Z, E is B, R is R (the shield), Space is A.
rem   game-enemies.bat hint
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "WHERE=%~1"
if "%WHERE%"=="" set "WHERE=scrub"
set "START="
if /i "%WHERE%"=="scrub" set "START=--room 1 --at=-560,400,560,55400"
if /i "%WHERE%"=="hint" set "START=--room 9 --at=-660,-1880,-620,32768"
if /i "%WHERE%"=="skulltula" set "START=--room 5 --at=-1197,-880,1079,49152"
if /i "%WHERE%"=="walltula" set "START=--at=290,360,310,7000"
if /i "%WHERE%"=="gold" set "START=--room 3 --at=-281,-905,-360,32768"
if /i "%WHERE%"=="larva" set "START=--room 7 --at=-1950,-760,250,32768"
if /i "%WHERE%"=="withered" set "START=--room 6 --at=-1990,-760,1190,57344"
if not defined START (
    echo Which: scrub, hint, skulltula, walltula, gold, larva or withered, not %WHERE%.
    exit /b 1
)
"%BIN%\oot.exe" --entrance ENTR_DEKU_TREE_0 --preset deku-tree-inside %START%
exit /b %errorlevel%
