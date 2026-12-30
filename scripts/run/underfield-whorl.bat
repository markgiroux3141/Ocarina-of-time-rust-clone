@echo off
rem Underfield in the cave behind the falls, before the Whorl's shut stone, with the sword and the Deku shield.
rem Extra arguments go to the game. Another start with the same things, by its name first: underfield-whorl.bat shell (outside, by the falls)
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" kit || exit /b 1
set "from=out\worlds\underfield"
set "to=out\worlds\underfield_armed"
if not exist "%from%\project.json" echo Underfield isn't made yet: python workshop/make.py underfield& exit /b 1
rem A world with a start of its own; all the rest is Underfield's own folders (junctions), so it's never out of date.
if not exist "%to%" mkdir "%to%"
for /d %%D in ("%from%\*") do if not exist "%to%\%%~nxD" mklink /J "%to%\%%~nxD" "%%~fD" >nul
powershell -NoProfile -Command "$q = [IO.File]::ReadAllText('%REPO%\%from%\project.json') | ConvertFrom-Json; $q.name = 'Underfield, before the Whorl'; $q.start.place = 'hollow'; $q.start.spawn = 'shell'; $q.start | Add-Member -Force has @('kokiri_sword', 'deku_shield'); [IO.File]::WriteAllText('%REPO%\%to%\project.json', ($q | ConvertTo-Json -Depth 20))" || exit /b 1
set "where=--place hollow --at 300,60,-3130,90"
set "rest=%*"
set "first=%~1"
if not defined first goto play
if "%first:~0,1%"=="-" goto play
set "where=--spawn %first%"
for /f "tokens=1,*" %%A in ("%*") do set "rest=%%B"
:play
"%BIN%\kit.exe" play "%to%" %where% %rest%
exit /b %errorlevel%
