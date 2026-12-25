@echo off
rem Jabu-Jabu's Belly as a child, along the way to Barinade, for the hand tests a script can't do
rem well (the fights). Empty or "cow": room 0's entrance (the Octoroks and the Shaboms; the bombs are
rem on C-Right: put the slingshot there and shoot the switch on the ceiling: door 1 opens).
rem "elevator": room 1 at the end of door 1's corridor. "pit": room 1's bottom. "ruto": room 2 inside
rem door 2 (the Biris, the holes; walk towards Ruto: her first meeting, her drop). "carry": room 3 by
rem Ruto after it (talk, lift her with A, carry, throw, set her on switches). "room13": room 13 inside
rem door 13. "room14": room 14 inside door 12 (the Stingers, the Shaboms, the water that rises).
rem "room7": room 7 inside door 4 (the Tailpasarans). "switches": room 7 by the blue switch (Ruto on
rem it holds door 10 open). "boomerang": room 9 inside door 11 (four Stingers, the boomerang's chest).
rem "tentacle1", "tentacle2", "tentacle3": rooms 10, 11 and 8 facing their tentacles in turn (the
rem boomerang on C-Down: four hits). "bubbles": room 12 inside door 5 (the Shaboms, the timer, the
rem map). "octo": room 3 by Ruto, the barrier over the hole gone (carry her through door 21 into room
rem 6). "sapphire": room 6 with the Sapphire hers (she waits on the platform; walk near: it rises, Big
rem Octo comes). "bigocto": Big Octo's fight (beside him). "room4": room 4 after him. "platform": room
rem 1's top walkway by the falling platform (step on it: the camera goes under it). "door9": room 1 in
rem door 9's corridor by its blue switch (it needs a weight: the crates are on the walkway). "room5":
rem room 5 inside door 9 (the Biris, the switch on the ceiling). "door0": room 5 in front of door 0,
rem open (room 15's floor drops you into Barinade's room).
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left, K C-Down, L C-Right, I C-Up,
rem Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-jabu"
if /i "%~1"=="cow" (
    shift
) else if /i "%~1"=="elevator" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-room-1 --room 1 --at 0,-320,-1500,-32768"
    shift
) else if /i "%~1"=="pit" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-room-1 --room 1 --at 160,-1233,-1703,-16384"
    shift
) else if /i "%~1"=="ruto" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-room-1 --room 2 --at 0,-340,-2560,-32768"
    shift
) else if /i "%~1"=="carry" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-room-7 --room 3 --at 140,-1113,-3270,16384"
    shift
) else if /i "%~1"=="room13" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-room-7 --room 13 --at -680,-1113,-2640,-8920"
    shift
) else if /i "%~1"=="room14" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-room-7 --room 14 --at 560,-1113,-3223,16384"
    shift
) else if /i "%~1"=="room7" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-room-7 --room 7 --at 0,-340,-4080,-32768"
    shift
) else if /i "%~1"=="switches" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-room-7 --room 7 --at -600,-340,-4790,-19000"
    shift
) else if /i "%~1"=="boomerang" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-room-7 --room 9 --switch 0x1C --at 1120,-340,-4683,16384"
    shift
) else if /i "%~1"=="tentacle1" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-boomerang --room 10 --at -1120,-340,-4683,-16384"
    shift
) else if /i "%~1"=="tentacle2" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-boomerang --room 11 --switch 0x0B --at 660,-340,-5260,-32768"
    shift
) else if /i "%~1"=="tentacle3" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-boomerang --room 8 --switch 0x0B,0x0C --at 0,-340,-5370,-32768"
    shift
) else if /i "%~1"=="bubbles" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-crystal --room 12 --at -660,-340,-5300,-32768"
    shift
) else if /i "%~1"=="octo" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-crystal --room 3 --at 140,-1113,-3270,16384"
    shift
) else if /i "%~1"=="sapphire" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-sapphire --room 6 --at -1080,-1025,-3343,-16384"
    shift
) else if /i "%~1"=="bigocto" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-big-octo --room 6 --at -1130,-1025,-3500,-10136"
    shift
) else if /i "%~1"=="room4" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-barinade --room 4 --at -800,80,-1703,-16384"
    shift
) else if /i "%~1"=="platform" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-big-octo --room 1 --at 0,80,-1700,16384"
    shift
) else if /i "%~1"=="door9" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-big-octo --room 1 --at 390,-320,-1703,16384"
    shift
) else if /i "%~1"=="room5" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-big-octo --room 5 --at 700,-320,-1703,16384"
    shift
) else if /i "%~1"=="door0" (
    set "args=--entrance ENTR_JABU_JABU_0 --preset jabu-barinade --room 5 --switch 0x3D --at 1360,-320,-2040,-32768"
    shift
)
"%BIN%\oot.exe" %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
