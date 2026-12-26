@echo off
rem Headless: GAME-13 milestones 3 to 6's scripted runs in the Forest Temple. forest-lift and
rem forest-bow (minuet), forest-twist, forest-well, forest-basement and forest-boss (forest-bow),
rem forest-medallion (forest-boss-beaten). (--child: the
rem save the presets start from; they make Link an adult.) Writes the traces and screenshots to
rem out\run\.
setlocal
call "%~dp0_env.bat"
call "%~dp0_need.bat" oot_sandbox || exit /b 1
if not exist out\run mkdir out\run
"%BIN%\oot_sandbox.exe" --entrance ENTR_FOREST_TEMPLE_0 --child --preset minuet --script forest-lift ^
    --trace out\run\forest-lift.json --screenshot out\run\forest-lift.png --shots-at 20,100,130,205 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FOREST_TEMPLE_0 --child --preset minuet --script forest-bow ^
    --trace out\run\forest-bow.json --screenshot out\run\forest-bow.png --shots-at 130,220,300 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FOREST_TEMPLE_0 --child --preset forest-bow --script forest-twist ^
    --trace out\run\forest-twist.json --screenshot out\run\forest-twist.png --shots-at 48,66,90,130 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FOREST_TEMPLE_0 --child --preset forest-bow --script forest-well ^
    --trace out\run\forest-well.json --screenshot out\run\forest-well.png --shots-at 60,110,170 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FOREST_TEMPLE_0 --child --preset forest-bow --script forest-basement ^
    --trace out\run\forest-basement.json --screenshot out\run\forest-basement.png --shots-at 90,180,330,440 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FOREST_TEMPLE_BOSS_0 --child --preset forest-bow --script forest-boss ^
    --trace out\run\forest-boss.json --screenshot out\run\forest-boss.png --shots-at 330,470,520,600,700,800,900 %* || exit /b 1
"%BIN%\oot_sandbox.exe" --entrance ENTR_FOREST_TEMPLE_BOSS_0 --child --preset forest-boss-beaten --script forest-medallion ^
    --trace out\run\forest-medallion.json --screenshot out\run\forest-medallion.png --shots-at 560,790,860,1400,2000,2600,3200 %*
exit /b %errorlevel%
