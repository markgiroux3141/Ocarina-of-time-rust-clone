@echo off
rem The game editor (crates\tools\overworld_editor): builds it, the game and the kit (release) into
rem the scripts' target, then opens it with the scripts' pack, so the actors palette reads how the
rem game places its actors and Play runs the game built beside it (docs\EDITOR-ACTORS.md).
rem The first argument is what to open: a world's name in out\worlds (yard) or in worlds (showcase),
rem a world's folder, or a level file. Extra arguments go to the editor: --select actor:N.
setlocal
call "%~dp0_env.bat"
cargo build --release -p oot -p kit_app -p overworld_editor || exit /b 1
if "%~1"=="" goto plain
set "world=out\worlds\%~1"
if not exist "%world%\project.json" set "world=worlds\%~1"
if not exist "%world%\project.json" goto plain
set "rest="
for /f "tokens=1,*" %%A in ("%*") do set "rest=%%B"
start "" "%BIN%\overworld_editor.exe" "%world%" %rest%
exit /b 0
:plain
start "" "%BIN%\overworld_editor.exe" %*
exit /b 0
