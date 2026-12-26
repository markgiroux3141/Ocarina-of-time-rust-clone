@echo off
rem GAME-17, the Nocturne, the Bottom of the Well and the Shadow Temple, for the hand test.
rem Empty: the Shadow Temple's door (shadow-temple: the Lens of Truth on C-Down, the ocarina on C-Left,
rem the longshot on C-Right).
rem "nocturne": Kakariko burning and Sheik's Nocturne. "graveyard": the warp's pad by the temple.
rem On shadow-temple: "lens" (a false wall), "beamos" (the bird to turn), "deadhand" (Dead Hand, the
rem Hover Boots). With the Hover Boots on, the keys and the map (shadow-hover): "scythe", "guillotine",
rem "platforms", "umbrella", "spikes", "pots", "likelike" (the timed room), "fans", "ship", "statue",
rem "maze" (the invisible walls), "walls" (the wooden spikes), "skull", "door" (the boss's), "boss"
rem (Bongo Bongo). "beaten": the room after him: the heart, the blue warp, Impa's medallion.
rem A child: "well" (the Well without the Lens), "welldeadhand" (Dead Hand, the Lens), and with the
rem Lens on C-Down "welllens", "coffins", "basement".
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left (the ocarina), K C-Down (the Lens),
rem L C-Right (the longshot; bombs as a child), I C-Up, Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "age=--adult"
set "args=--preset shadow-temple"
set "door=ENTR_SHADOW_TEMPLE_0"
if /i "%~1"=="nocturne" (
    set "door=ENTR_KAKARIKO_VILLAGE_0"
    set "args=--preset nocturne"
    shift
) else if /i "%~1"=="graveyard" (
    set "door=ENTR_GRAVEYARD_7"
    set "args=--preset shadow-temple"
    shift
) else if /i "%~1"=="beamos" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-temple --room 2 --at=850,-63,300,-24576"
    shift
) else if /i "%~1"=="lens" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-temple --room 0 --at=-600,-63,-185,16384"
    shift
) else if /i "%~1"=="deadhand" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-temple --room 4 --at=-2424,-63,-150,-32768"
    shift
) else if /i "%~1"=="scythe" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 6 --at=3358,-543,-520,-32768"
    shift
) else if /i "%~1"=="guillotine" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 8 --at=3960,-543,55,16384"
    shift
) else if /i "%~1"=="platforms" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 9 --at=3767,-1123,2800,-32768"
    shift
) else if /i "%~1"=="umbrella" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 10 --at=700,-1343,3657,16384"
    shift
) else if /i "%~1"=="spikes" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 11 --at=2478,-1343,1400,-32768"
    shift
) else if /i "%~1"=="pots" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 14 --at=1880,-1343,1084,-16384"
    shift
) else if /i "%~1"=="likelike" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 16 --at=4678,-1143,2430,-32768"
    shift
) else if /i "%~1"=="fans" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 18 --at=2478,-1203,720,-32768"
    shift
) else if /i "%~1"=="ship" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 21 --at=4388,-1363,-1500,24576"
    shift
) else if /i "%~1"=="statue" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 21 --at=-2315,-1343,-1470,0"
    shift
) else if /i "%~1"=="maze" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 15 --at=-4000,-1363,-1586,-16384"
    shift
) else if /i "%~1"=="walls" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 13 --at=-4306,-1363,-2420,-32768"
    shift
) else if /i "%~1"=="skull" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 12 --at=-5100,-1363,-1586,-16384"
    shift
) else if /i "%~1"=="door" (
    set "door=ENTR_SHADOW_TEMPLE_0"
    set "args=--preset shadow-hover --room 3 --at=-2742,-1363,-120,0"
    shift
) else if /i "%~1"=="boss" (
    set "door=ENTR_SHADOW_TEMPLE_BOSS_0"
    set "args=--preset shadow-hover"
    shift
) else if /i "%~1"=="beaten" (
    set "door=ENTR_SHADOW_TEMPLE_BOSS_0"
    set "args=--preset shadow-boss-beaten --room 1 --at=-50,0,100,-32768"
    shift
) else if /i "%~1"=="well" (
    set "age="
    set "door=ENTR_BOTTOM_OF_THE_WELL_0"
    set "args=--preset well"
    shift
) else if /i "%~1"=="welllens" (
    set "age="
    set "door=ENTR_BOTTOM_OF_THE_WELL_0"
    set "args=--preset well-lens"
    shift
) else if /i "%~1"=="welldeadhand" (
    set "age="
    set "door=ENTR_BOTTOM_OF_THE_WELL_0"
    set "args=--preset well --room 4 --at=1000,-20,210,16384"
    shift
) else if /i "%~1"=="coffins" (
    set "age="
    set "door=ENTR_BOTTOM_OF_THE_WELL_0"
    set "args=--preset well-lens --room 2 --at=-1680,0,-740,-16384"
    shift
) else if /i "%~1"=="basement" (
    set "age="
    set "door=ENTR_BOTTOM_OF_THE_WELL_0"
    set "args=--preset well-lens --room 1 --at=640,-720,120,0"
    shift
)
"%BIN%\oot.exe" %age% --entrance %door% %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
