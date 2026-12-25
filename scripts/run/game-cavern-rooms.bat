@echo off
rem Dodongo's Cavern's side rooms as a child with magic and bombs (fairy-magic). Empty or "beamos":
rem the lobby by a Beamos. "scrub": the lobby by the Business Scrub in its west corner. "keese": room
rem 11 inside door 12 (three Keese, the torch, the Gold Skulltula). "compass": room 15 inside door 15
rem (the Armos, the compass's chest). "scrubs": room 6 inside door 16 (two Business Scrubs). "shield":
rem room 13 inside door 14 (the Business Scrub with the Deku Shield). "blocks": room 8 by its push
rem blocks (two Keese, the bombable wall). "gold": room 14 inside door 13 (the Armos, the Gold
rem Skulltula behind it).
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left, K C-Down, L C-Right, I C-Up,
rem Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset fairy-magic --at -694,0,-380,-32768"
if /i "%~1"=="beamos" (
    shift
) else if /i "%~1"=="scrub" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset fairy-magic --at -800,0,-318,-16384"
    shift
) else if /i "%~1"=="keese" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset fairy-magic --room 11 --at 2556,0,220,0"
    shift
) else if /i "%~1"=="compass" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset fairy-magic --room 15 --at -1958,0,-650,0"
    shift
) else if /i "%~1"=="scrubs" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset fairy-magic --room 6 --at 1840,411,-1550,-32768"
    shift
) else if /i "%~1"=="shield" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset fairy-magic --room 13 --at 2433,100,-2960,-32768"
    shift
) else if /i "%~1"=="blocks" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset fairy-magic --room 8 --at 760,76,-3800,16384"
    shift
) else if /i "%~1"=="gold" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset fairy-magic --room 14 --at 1473,76,-4300,-32768"
    shift
)
"%BIN%\oot.exe" %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
