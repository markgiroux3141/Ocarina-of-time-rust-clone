@echo off
rem Dodongo's Cavern as a child, along the way to King Dodongo. Empty: the cavern's entrance with the
rem Goron's Bracelet and no bombs (cavern-open): a Bomb Flower breaks the wall. Then in order:
rem "lobby": the lobby, the wall broken (cavern-lobby). "babies": room 1's corridor, the Baby
rem Dodongos. "lizalfos": room 1's end by door 9, the lower Lizalfos pair beyond it. "dodongos":
rem room 4 inside door 8 (the Dodongos, the torches). "stairs": room 2 south of the Bomb Flowers
rem (put one in the gap in their row: the stairs fall). "armos": room 5 inside door 17. "upper": the
rem lobby's upper level by room 9. "traps": room 9 over its blade traps and push block. "flames":
rem room 10 before its fire wall. "lizalfos2": room 10 by door 10, the upper Lizalfos beyond it.
rem "flames2": room 12 before its two fire walls. "bag": room 9 in front of the bomb bag's chest
rem (cavern-loop). "skull": the bridge over the skull with the bag (cavern-bomb-bag). "block": room
rem 7's alcove behind the block to push onto the switch, the jaw open (cavern-jaw). "boss": King
rem Dodongo's room (cavern-boss).
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left, K C-Down, L C-Right, I C-Up,
rem Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-open"
if /i "%~1"=="lobby" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-lobby --at 0,0,-150,-32768"
    shift
) else if /i "%~1"=="babies" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-lobby --room 1 --at 1600,0,-320,16384"
    shift
) else if /i "%~1"=="lizalfos" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-lobby --room 1 --at 3560,100,-1120,-32768"
    shift
) else if /i "%~1"=="dodongos" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-upper --room 4 --at 2680,100,-2494,-21845"
    shift
) else if /i "%~1"=="stairs" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-upper --room 2 --at -1959,0,-1180,-32768"
    shift
) else if /i "%~1"=="armos" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-upper --room 5 --at -1960,531,-650,0"
    shift
) else if /i "%~1"=="upper" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-upper --at 980,531,-320,16384"
    shift
) else if /i "%~1"=="traps" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-upper --room 9 --at 1340,531,-320,16384"
    shift
) else if /i "%~1"=="flames" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-loop --room 10 --at 2660,531,-320,16384"
    shift
) else if /i "%~1"=="lizalfos2" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-upper --room 10 --at 4339,531,-480,-32768"
    shift
) else if /i "%~1"=="flames2" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-loop --room 12 --at 3600,531,-920,-16384"
    shift
) else if /i "%~1"=="bag" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-loop --room 9 --at 1568,591,-1100,-32768"
    shift
) else if /i "%~1"=="skull" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_0 --preset cavern-bomb-bag --at 0,591,-1535,16384"
    shift
) else if /i "%~1"=="block" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_1 --preset cavern-jaw --at 0,126,-3300,0"
    shift
) else if /i "%~1"=="boss" (
    set "args=--entrance ENTR_DODONGOS_CAVERN_BOSS_0 --preset cavern-boss"
    shift
)
"%BIN%\oot.exe" %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
