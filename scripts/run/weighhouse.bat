@echo off
rem Plays the Weighhouse, a dungeon of its own (worlds\README.md).
rem Extra arguments go to the game, e.g.: weighhouse.bat --spawn landing, --all-items (the Iron Boots too), or --continue
call "%~dp0world.bat" weighhouse %*
exit /b %errorlevel%
