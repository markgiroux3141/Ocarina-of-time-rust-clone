@echo off
rem GAME-16, Zora's Domain frozen, the Ice Cavern and the Water Temple, for the hand test.
rem Empty: the Water Temple's door (water-temple: the Zora Tunic worn, the Iron Boots owned: put them
rem on and off on the pause menu's equipment page).
rem With two bottles of blue fire (ice-cavern): "domain", "king" (King Zora in red ice), "fountain"
rem (its ice floes, the iceberg, the cavern's door), "cavern", "freezards", "scythe" (the silver
rem rupees), "block" (the ice block to push), "map" (blue fire to bottle), "boots" (the White Wolfos,
rem the Iron Boots, Sheik).
rem "lake": Lake Hylia dried up. "ruto": Ruto at the temple's bottom. "triforce": Zelda's Lullaby
rem moves the water. "platforms": the waterfall's hookshot platforms. "dragons": the statues' room.
rem "darklink": Dark Link. With the Longshot and the boss key (water-longshot): "river", "whirl",
rem "boulders", "blocks", "jets", "ramp" (the way up to Morpha), "boss" (Morpha).
rem "beaten": the room after him: the heart, the blue warp, Ruto's medallion, the lake filling.
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left (blue fire, or the ocarina),
rem K C-Down (the hammer), L C-Right (the ocarina; the longshot in water-longshot), I C-Up, Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "args=--preset water-temple"
set "door=ENTR_WATER_TEMPLE_0"
if /i "%~1"=="domain" (
    set "door=ENTR_ZORAS_DOMAIN_0"
    set "args=--preset ice-cavern"
    shift
) else if /i "%~1"=="king" (
    set "door=ENTR_ZORAS_DOMAIN_3"
    set "args=--preset ice-cavern"
    shift
) else if /i "%~1"=="fountain" (
    set "door=ENTR_ZORAS_FOUNTAIN_3"
    set "args=--preset ice-cavern"
    shift
) else if /i "%~1"=="cavern" (
    set "door=ENTR_ICE_CAVERN_0"
    set "args=--preset ice-cavern"
    shift
) else if /i "%~1"=="freezards" (
    set "door=ENTR_ICE_CAVERN_0"
    set "args=--preset ice-cavern --room 1 --at=0,-10,1400,-32768"
    shift
) else if /i "%~1"=="scythe" (
    set "door=ENTR_ICE_CAVERN_0"
    set "args=--preset ice-cavern --room 3 --at=293,0,-60,-32768"
    shift
) else if /i "%~1"=="block" (
    set "door=ENTR_ICE_CAVERN_0"
    set "args=--preset ice-cavern --room 5 --at=-1060,0,-700,-32768"
    shift
) else if /i "%~1"=="map" (
    set "door=ENTR_ICE_CAVERN_0"
    set "args=--preset ice-cavern --room 9 --at=800,22,-2300,-16384"
    shift
) else if /i "%~1"=="boots" (
    set "door=ENTR_ICE_CAVERN_0"
    set "args=--preset ice-cavern --room 7 --at=-1060,280,1010,-32768"
    shift
) else if /i "%~1"=="lake" (
    set "door=ENTR_LAKE_HYLIA_0"
    set "args=--preset water-temple"
    shift
) else if /i "%~1"=="ruto" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-temple --room 17 --at=780,0,180,16384"
    shift
) else if /i "%~1"=="triforce" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-temple --room 0 --at=-690,860,250,0"
    shift
) else if /i "%~1"=="platforms" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-temple --room 5 --at=-1050,780,-180,-16384"
    shift
) else if /i "%~1"=="dragons" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-temple --room 6 --at=-2950,760,-180,-16384"
    shift
) else if /i "%~1"=="darklink" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-temple --room 13 --at=-3100,1040,-2800,0"
    shift
) else if /i "%~1"=="river" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-longshot --room 21 --at=-3120,820,-4300,16384"
    shift
) else if /i "%~1"=="whirl" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-longshot --room 8 --at=-1300,60,-1950,-16384"
    shift
) else if /i "%~1"=="boulders" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-longshot --room 12 --at=-180,0,-1950,-32768"
    shift
) else if /i "%~1"=="blocks" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-longshot --room 14 --at=-180,0,-3250,-32768"
    shift
) else if /i "%~1"=="jets" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-longshot --room 15 --at=-800,120,-3600,-16384"
    shift
) else if /i "%~1"=="ramp" (
    set "door=ENTR_WATER_TEMPLE_0"
    set "args=--preset water-longshot --room 11 --at=-180,820,-1330,-32768"
    shift
) else if /i "%~1"=="boss" (
    set "door=ENTR_WATER_TEMPLE_BOSS_0"
    set "args=--preset water-longshot"
    shift
) else if /i "%~1"=="beaten" (
    set "door=ENTR_WATER_TEMPLE_BOSS_0"
    set "args=--preset water-boss-beaten"
    shift
)
"%BIN%\oot.exe" --adult --entrance %door% %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
