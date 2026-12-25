@echo off
rem Inside the Deku Tree with the Fairy Slingshot on C-Right (L), ten Deku nuts on C-Down (K) and
rem ten Deku Sticks on C-Left (J) (the deku-tree-slingshot preset: also the Kokiri Sword and the
rem Deku Shield worn), from a debug start (--room, --at):
rem   room2    room 2's floor in front of the ladder that hangs by the door to room 1: the default.
rem            L takes the slingshot out and aims in first person: the stick aims (pushed up aims
rem            down), hold L to keep it drawn, let go to shoot; Space (A) puts it down
rem   room4    room 4, facing the eye switch over the door to room 5 (its flag 0x04)
rem   top      room 0's top floor, the three Skulltulas over the drop
rem K throws a nut (a flash that stuns). I (C-Up) looks around in first person; I again stops.
rem Q (Z) with the slingshot raised aims in third person. WASD the stick, Space A, E is B,
rem R the shield, Enter Start.
rem   game-slingshot.bat room4
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "WHERE=%~1"
if "%WHERE%"=="" set "WHERE=room2"
set "START="
if /i "%WHERE%"=="room2" set "START=--room 2 --at=-1130,280,1360,30533"
if /i "%WHERE%"=="room4" set "START=--room 4 --at=-74,-880,796,55400"
if /i "%WHERE%"=="top" set "START=--at=-420,800,60,16384"
if not defined START (
    echo Where: room2, room4 or top, not %WHERE%.
    exit /b 1
)
"%BIN%\oot.exe" --entrance ENTR_DEKU_TREE_0 --preset deku-tree-slingshot %START%
exit /b %errorlevel%
