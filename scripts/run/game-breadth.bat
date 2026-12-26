@echo off
rem GAME-20, the games, the masks, the shops and the side quests, for the hand test.
rem Castle Town's games: empty or "bowling", "gallery", "chests" (the Lens of Truth on C-Down); Kakariko's as an
rem adult "adultgallery" (the bow on C-Left).
rem The masks: "maskshop" (the first one to borrow), "masksold" (its price owed), "masks" (Kakariko, three masks
rem on the C buttons), "runningman" (the Bunny Hood, the field after dark), "stage" and "stage2" (the Forest Stage).
rem The shops: "bazaar", "potions", "bombchus", "goronshop", "zorashop".
rem The side quests: "grog" (Cojiro on C-Left), "poes" (a Poe and a Big Poe, 900 points), "beans" (ten to plant),
rem "beanstalks" (all grown).
rem The pond: "fishing", "adultfishing", "latefishing" (murky, a loach, the sinking lure). "snow": Zora's Domain.
rem WASD the stick (Shift walks), Space A, E B, Q Z, R R, J C-Left, K C-Down, L C-Right, I C-Up, Enter Start.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot || exit /b 1
set "age=--child"
set "door=ENTR_BOMBCHU_BOWLING_ALLEY_0"
set "args=--preset town-games"
if /i "%~1"=="bowling" (
    set "age=--child"
    set "door=ENTR_BOMBCHU_BOWLING_ALLEY_0"
    set "args=--preset town-games"
    shift
) else if /i "%~1"=="gallery" (
    set "age=--child"
    set "door=ENTR_SHOOTING_GALLERY_0"
    set "args=--preset town-games"
    shift
) else if /i "%~1"=="adultgallery" (
    set "age=--adult"
    set "door=ENTR_SHOOTING_GALLERY_1"
    set "args=--preset adult-gallery"
    shift
) else if /i "%~1"=="chests" (
    set "age=--child"
    set "door=ENTR_TREASURE_BOX_SHOP_0"
    set "args=--preset town-games --time 20:30"
    shift
) else if /i "%~1"=="maskshop" (
    set "age=--child"
    set "door=ENTR_HAPPY_MASK_SHOP_0"
    set "args=--preset mask-shop"
    shift
) else if /i "%~1"=="masksold" (
    set "age=--child"
    set "door=ENTR_HAPPY_MASK_SHOP_0"
    set "args=--preset mask-sold"
    shift
) else if /i "%~1"=="masks" (
    set "age=--child"
    set "door=ENTR_KAKARIKO_VILLAGE_0"
    set "args=--preset masks"
    shift
) else if /i "%~1"=="runningman" (
    set "age=--child"
    set "door=ENTR_HYRULE_FIELD_0"
    set "args=--preset masks --time 20:30"
    shift
) else if /i "%~1"=="stage" (
    set "age=--child"
    set "door=ENTR_GROTTOS_12"
    set "args=--preset masks"
    shift
) else if /i "%~1"=="stage2" (
    set "age=--child"
    set "door=ENTR_GROTTOS_12"
    set "args=--preset masks-2"
    shift
) else if /i "%~1"=="bazaar" (
    set "age=--child"
    set "door=ENTR_BAZAAR_0"
    set "args=--preset town-games"
    shift
) else if /i "%~1"=="potions" (
    set "age=--child"
    set "door=ENTR_POTION_SHOP_MARKET_0"
    set "args=--preset town-games"
    shift
) else if /i "%~1"=="bombchus" (
    set "age=--child"
    set "door=ENTR_BOMBCHU_SHOP_0"
    set "args=--preset town-games"
    shift
) else if /i "%~1"=="goronshop" (
    set "age=--child"
    set "door=ENTR_GORON_SHOP_0"
    set "args=--preset town-games"
    shift
) else if /i "%~1"=="zorashop" (
    set "age=--child"
    set "door=ENTR_ZORA_SHOP_0"
    set "args=--preset town-games"
    shift
) else if /i "%~1"=="grog" (
    set "age=--adult"
    set "door=ENTR_LOST_WOODS_2"
    set "args=--preset side-quests"
    shift
) else if /i "%~1"=="poes" (
    set "age=--adult"
    set "door=ENTR_MARKET_GUARD_HOUSE_0"
    set "args=--preset side-quests"
    shift
) else if /i "%~1"=="beans" (
    set "age=--child"
    set "door=ENTR_ZORAS_RIVER_0"
    set "args=--preset beans"
    shift
) else if /i "%~1"=="beanstalks" (
    set "age=--adult"
    set "door=ENTR_LOST_WOODS_2"
    set "args=--preset beanstalks"
    shift
) else if /i "%~1"=="fishing" (
    set "age=--child"
    set "door=ENTR_FISHING_POND_0"
    set "args=--preset fishing"
    shift
) else if /i "%~1"=="adultfishing" (
    set "age=--adult"
    set "door=ENTR_FISHING_POND_0"
    set "args=--preset fishing-adult"
    shift
) else if /i "%~1"=="latefishing" (
    set "age=--adult"
    set "door=ENTR_FISHING_POND_0"
    set "args=--preset fishing-late"
    shift
) else if /i "%~1"=="snow" (
    set "age=--adult"
    set "door=ENTR_ZORAS_DOMAIN_0"
    set "args=--preset fire-medallion"
    shift
)
"%BIN%\oot.exe" %age% --entrance %door% %args% %1 %2 %3 %4 %5 %6 %7 %8 %9
exit /b %errorlevel%
