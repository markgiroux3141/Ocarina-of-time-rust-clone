@echo off
rem GAME-19, Ganon's Castle and the ending, for the hand test.
rem Empty: the Temple of Time with all six medallions (spirit-medallion): Sheik, Zelda, the Light Arrows.
rem "spells" (Farore's Wind on C-Left, Nayru's Love on C-Down, Din's Fire on C-Right), "torches" (Din's Fire
rem before the Shadow Temple), "arrows" (the Fire, Ice and Light Arrows on C-Left, C-Down, C-Right).
rem Outside the castle: "bridge" (magic-arrows), "pillar" (the Golden Gauntlets, by the Great Fairy).
rem The castle (castle: the Lens on C-Left, the Longshot on C-Down, the Light Arrows on C-Right): "castle", then
rem the trials' rooms "water", "water2", "water3", "forest", "forest2", "forest3", "light", "light2", "light3",
rem "fire", "fire2", "shadow", "shadow2", "spirit", "spirit2", "spirit3". "tower" (the trials done), "ganondorf".
rem The way down with Zelda: "escape", "stalfos" (two of them), "lastdoor" (out of the castle).
rem "ganon": the last fight (the hammer on C-Down, the Light Arrows on C-Right). "ending": from Ganon sealed to
rem The End; "credits", "dance" and "theend" start it further on.
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left, K C-Down, L C-Right, I C-Up, Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "args=--preset spirit-medallion"
set "door=ENTR_TEMPLE_OF_TIME_0"
if /i "%~1"=="arrows" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset magic-arrows"
    shift
) else if /i "%~1"=="spells" (
    set "door=ENTR_SPIRIT_TEMPLE_0"
    set "args=--preset spells"
    shift
) else if /i "%~1"=="torches" (
    set "door=ENTR_GRAVEYARD_7"
    set "args=--preset spells"
    shift
) else if /i "%~1"=="bridge" (
    set "door=ENTR_HYRULE_CASTLE_0"
    set "args=--preset magic-arrows"
    shift
) else if /i "%~1"=="pillar" (
    set "door=ENTR_HYRULE_CASTLE_2"
    set "args=--preset castle"
    shift
) else if /i "%~1"=="castle" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle"
    shift
) else if /i "%~1"=="water" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 2 --at=1342,-235,-840,16384"
    shift
) else if /i "%~1"=="water2" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 3 --at=2462,-245,-840,16384"
    shift
) else if /i "%~1"=="water3" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 4 --at=3602,-235,-840,16384"
    shift
) else if /i "%~1"=="forest" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 5 --at=671,155,322,5461"
    shift
) else if /i "%~1"=="forest2" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 6 --at=1214,115,1262,5461"
    shift
) else if /i "%~1"=="forest3" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 7 --at=1834,115,2336,5461"
    shift
) else if /i "%~1"=="light" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 9 --at=-1429,-235,-840,-16384"
    shift
) else if /i "%~1"=="light2" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 8 --at=-2367,-235,-840,-16384"
    shift
) else if /i "%~1"=="light3" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 10 --at=-3029,-235,-840,-16384"
    shift
) else if /i "%~1"=="fire" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 14 --at=-671,155,-2002,-27307"
    shift
) else if /i "%~1"=="fire2" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 15 --at=-2007,158,-3956,-27307"
    shift
) else if /i "%~1"=="shadow" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 12 --at=671,155,-2002,27307"
    shift
) else if /i "%~1"=="shadow2" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 13 --at=2171,215,-4600,27307"
    shift
) else if /i "%~1"=="spirit" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 17 --at=-671,155,322,-5461"
    shift
) else if /i "%~1"=="spirit2" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 18 --at=-1348,155,636,-21845"
    shift
) else if /i "%~1"=="spirit3" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_0"
    set "args=--preset castle --room 19 --at=-1303,155,1515,-627"
    shift
) else if /i "%~1"=="tower" (
    set "door=ENTR_GANONS_TOWER_0"
    set "args=--preset castle-tower"
    shift
) else if /i "%~1"=="ganondorf" (
    set "door=ENTR_GANONDORF_BOSS_0"
    set "args=--preset castle-tower"
    shift
) else if /i "%~1"=="escape" (
    set "door=ENTR_GANONS_TOWER_COLLAPSE_EXTERIOR_0"
    set "args=--preset castle-escape"
    shift
) else if /i "%~1"=="stalfos" (
    set "door=ENTR_GANONS_TOWER_COLLAPSE_INTERIOR_4"
    set "args=--preset castle-escape"
    shift
) else if /i "%~1"=="lastdoor" (
    set "door=ENTR_INSIDE_GANONS_CASTLE_COLLAPSE_0"
    set "args=--preset castle-escape"
    shift
) else if /i "%~1"=="ganon" (
    set "door=ENTR_GANON_BOSS_0"
    set "args=--preset ganon"
    shift
) else if /i "%~1"=="ending" (
    set "door=ENTR_CHAMBER_OF_THE_SAGES_0"
    set "args=--preset ganon --cutscene 0xFFF2"
    shift
) else if /i "%~1"=="credits" (
    set "door=ENTR_GERUDO_VALLEY_0"
    set "args=--preset ganon --cutscene 0xFFF2"
    shift
) else if /i "%~1"=="dance" (
    set "door=ENTR_LON_LON_RANCH_0"
    set "args=--preset ganon --cutscene 0xFFF2"
    shift
) else if /i "%~1"=="theend" (
    set "door=ENTR_CASTLE_COURTYARD_ZELDA_0"
    set "args=--preset ganon --cutscene 0xFFF0"
    shift
)
"%BIN%\oot.exe" --adult --entrance %door% %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
