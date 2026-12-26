@echo off
rem GAME-14: the game from its title screen, as the console starts it, on your save file
rem (out\saves): Start twice for the file select. Leave the title alone for its demos.
rem "reset": the save file's own copy in out\run instead, made new: empty files to play with.
rem WASD the stick, Space A, E B, Q Z, R R, I/J/K/L the C buttons, Enter Start. F5 the console's
rem reset: back to the title.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
if /i not "%~1"=="reset" goto run
shift
if not exist out\run\title-saves mkdir out\run\title-saves
del /q out\run\title-saves\*.sra 2>nul
set "OOT_SAVE_DIR=%REPO%\out\run\title-saves"
:run
"%BIN%\oot.exe" --title %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
