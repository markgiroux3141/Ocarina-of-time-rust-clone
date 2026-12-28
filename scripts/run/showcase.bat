@echo off
rem Plays the showcase, a small world made with the editor's tools alone (worlds\README.md).
rem Extra arguments go to the game, e.g.: showcase.bat --place barrow --child --all-items, or --continue
call "%~dp0world.bat" showcase %*
exit /b %errorlevel%
