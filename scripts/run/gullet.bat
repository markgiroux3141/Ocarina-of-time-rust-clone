@echo off
rem Plays the Gullet, a world made by code (workshop\README.md). It isn't kept in the repo: the first time, it's made here,
rem which takes a quarter of an hour and needs Python with workshop\requirements.txt.
rem Extra arguments go to the game, e.g.: gullet.bat --place supper --spawn weaver
setlocal
if exist "%~dp0..\..\out\worlds\gullet\places\supper\place.json" goto play
python "%~dp0..\..\workshop\make.py" gullet || exit /b 1
:play
call "%~dp0world.bat" gullet %*
exit /b %errorlevel%
