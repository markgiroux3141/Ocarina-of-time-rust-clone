@echo off
rem Plays a project, a world of your own (docs\engine\PROJECT-FORMAT.md): its folder's name in out\worlds,
rem or a path. With no arguments, the village.
rem Extra arguments go to the game, e.g.: world.bat village --place hills --adult --time 18:30
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" kit || exit /b 1
set "world=%~1"
if not defined world set "world=village"
if exist "out\worlds\%world%\project.json" set "world=out\worlds\%world%"
rem Everything after the first argument, as it was typed.
for /f "tokens=1,*" %%A in ("%*") do set "rest=%%B"
"%BIN%\kit.exe" play "%world%" %rest%
exit /b %errorlevel%
