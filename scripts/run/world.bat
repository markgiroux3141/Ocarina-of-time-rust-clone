@echo off
rem Plays a project, a world of your own (docs\engine\PROJECT-FORMAT.md): its folder's name in out\worlds,
rem one in worlds (the showcase), or a path. With no arguments, the village.
rem Extra arguments go to the game, e.g.: world.bat village --place hills --adult --time 18:30
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" kit || exit /b 1
set "world=%~1"
if not defined world set "world=village"
if exist "worlds\%world%\project.json" goto kept
if exist "out\worlds\%world%\project.json" set "world=out\worlds\%world%"
goto play
:kept
rem Its models have the original's textures, so they aren't kept with it: they're made here.
set "world=worlds\%world%"
call "%~dp0_need.bat" overworld_editor || exit /b 1
"%BIN%\overworld_editor.exe" --build "%world%" || exit /b 1
:play
rem Everything after the first argument, as it was typed.
for /f "tokens=1,*" %%A in ("%*") do set "rest=%%B"
"%BIN%\kit.exe" play "%world%" %rest%
exit /b %errorlevel%
