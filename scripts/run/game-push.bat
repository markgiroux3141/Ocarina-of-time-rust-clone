@echo off
rem Inside the Deku Tree (the deku-tree-inside preset: the Kokiri Sword and the Deku Shield
rem worn), from a debug start by one of its two push blocks (--room, --at):
rem   room3    room 3's upper floor behind the push block (the default). Walk up to it, hold Space
rem            (A) to grab it, and push the stick towards it to push it a block length at a time;
rem            the stick away from it pulls. Off the floor's end it drops into the pit with a
rem            chime; climb down beside it and back up onto it
rem   room5    room 5 by the block to pull out under the ledge to room 6
rem WASD the stick, Space A, E is B, Q is Z, R the shield, I is C-Up (Navi).
rem   game-push.bat room5
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "WHERE=%~1"
if "%WHERE%"=="" set "WHERE=room3"
set "START="
if /i "%WHERE%"=="room3" set "START=--room 3 --at=-700,-810,-290,16384"
if /i "%WHERE%"=="room5" set "START=--room 5 --at=-1265,-872,1200,49152"
if not defined START (
    echo Where: room3 or room5, not %WHERE%.
    exit /b 1
)
"%BIN%\oot.exe" --entrance ENTR_DEKU_TREE_0 --preset deku-tree-inside %START%
exit /b %errorlevel%
