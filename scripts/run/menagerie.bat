@echo off
rem Plays the menagerie, where the creatures of our own stand to be looked at, talked to and fought (workshop\creatures\README.md).
rem It isn't kept in the repo: the first time, it's made here, which takes a quarter of an hour and needs Python with
rem workshop\requirements.txt. Extra arguments go to the game, e.g.: menagerie.bat --place dark --spawn almost
setlocal
if exist "%~dp0..\..\out\worlds\menagerie\places\gormag\place.json" goto play
python "%~dp0..\..\workshop\make.py" menagerie || exit /b 1
:play
call "%~dp0world.bat" menagerie %*
exit /b %errorlevel%
